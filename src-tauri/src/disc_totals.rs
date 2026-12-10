//! Device-local Disc Total cache behind the `disc:` search. Music Library's
//! catalog stores Disc# but not Disc Total, so Aurora reads TPOS from the files
//! in the background and keeps the result here, keyed by catalog path.
//!
//! A row with `disc_total = NULL` is a file whose tag was read and has no Disc
//! Total; a file without a row has not been read yet and matches no `disc:` term.
use crate::{device_mode, state_store::StateStore};
use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;
use std::{
    fs::{self, File},
    io::{self, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::Mutex,
    time::{Duration, Instant, UNIX_EPOCH},
};

const FILE_NAME: &str = "aurora-disc-totals.sqlite3";
const SCHEMA_VERSION: i32 = 2;
const BATCH: i64 = 500;
/// How long the catalog walk waits before checking again for new tracks.
const FILL_REST: Duration = Duration::from_secs(10 * 60);
/// How often every cached file is checked for changes made outside Aurora.
const VERIFY_EVERY: Duration = Duration::from_secs(6 * 60 * 60);
/// Aurora's own tag writes are re-read this often while they wait for import.
const PENDING_EVERY: Duration = Duration::from_secs(10);
/// Maximum pending tracks inspected per `refresh_pending` round before resuming
/// on the next slice.
const PENDING_FILE_BUDGET: usize = 2_000;

type PendingKey = (String, Option<String>, i64);

#[derive(Default)]
struct PendingProgress {
    /// Targets fully refreshed at their current `(directory, filename, token)`.
    completed: std::collections::HashSet<PendingKey>,
    /// Last checked filename for a folder target that hit `PENDING_FILE_BUDGET`
    /// or paused partway through, so the next round resumes after it.
    cursors: std::collections::HashMap<PendingKey, String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Activity {
    Starting,
    /// Reading catalog tracks that have no cached Disc Total.
    Reading,
    /// Checking cached files for changes made outside Aurora.
    Checking,
    /// Every catalog track has been looked at; waiting for new ones.
    Resting,
    /// Network or Laptop Mode: files are not read on this device.
    Paused,
}

struct Progress {
    activity: Activity,
    session_reads: u64,
    first_read: Option<Instant>,
    error: Option<String>,
}

static PROGRESS: Mutex<Progress> = Mutex::new(Progress {
    activity: Activity::Starting,
    session_reads: 0,
    first_read: None,
    error: None,
});

fn progress() -> std::sync::MutexGuard<'static, Progress> {
    PROGRESS.lock().unwrap_or_else(|error| error.into_inner())
}

fn set_activity(activity: Activity) {
    progress().activity = activity;
}

fn count_reads(count: usize) {
    if count == 0 {
        return;
    }
    let mut progress = progress();
    progress.first_read.get_or_insert_with(Instant::now);
    progress.session_reads += count as u64;
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ScanStatus {
    pub(crate) activity: Activity,
    /// Files with a cached Disc Total, capped at the catalog's file count.
    pub(crate) read_files: i64,
    pub(crate) catalog_files: i64,
    /// Read rate since Aurora started, once there is enough to measure.
    pub(crate) files_per_minute: Option<f64>,
    pub(crate) error: Option<String>,
}

/// What the scanner is doing and how much of the catalog it has read.
pub(crate) fn status() -> Result<ScanStatus, String> {
    let catalog_path = crate::catalog::default_catalog_path()?;
    let catalog_files = if catalog_path.is_file() {
        crate::catalog::open_catalog_for_lookup(&catalog_path)?
            .query_row(
                "SELECT count(*) FROM tracks WHERE file_path IS NOT NULL AND filename IS NOT NULL",
                [],
                |row| row.get::<_, i64>(0),
            )
            .map_err(|error| format!("Could not count catalog files: {error}"))?
    } else {
        0
    };
    let cached = match cache_path().filter(|path| path.is_file()) {
        Some(path) => open_cache(&path)?
            .query_row("SELECT count(*) FROM disc_totals", [], |row| {
                row.get::<_, i64>(0)
            })
            .map_err(|error| error.to_string())?,
        None => 0,
    };
    let progress = progress();
    let files_per_minute = progress.first_read.and_then(|first| {
        let minutes = first.elapsed().as_secs_f64() / 60.0;
        (minutes >= 1.0 && progress.session_reads >= 50)
            .then(|| progress.session_reads as f64 / minutes)
    });
    Ok(ScanStatus {
        activity: progress.activity,
        read_files: cached.min(catalog_files),
        catalog_files,
        files_per_minute,
        error: progress.error.clone(),
    })
}

pub(crate) fn cache_path() -> Option<PathBuf> {
    #[cfg(test)]
    {
        std::env::var_os("AURORA_PROOF_DISC_CACHE").map(PathBuf::from)
    }
    #[cfg(not(test))]
    {
        crate::mcp::app_data_dir()
            .ok()
            .map(|directory| directory.join(FILE_NAME))
    }
}

fn open_cache(path: &Path) -> Result<Connection, String> {
    let connection = Connection::open(path)
        .map_err(|error| format!("Could not open the Disc Total cache: {error}"))?;
    connection
        .busy_timeout(Duration::from_secs(5))
        .map_err(|error| error.to_string())?;
    let version: i32 = connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(|error| format!("Could not read the Disc Total cache version: {error}"))?;
    if version != SCHEMA_VERSION {
        connection
            .execute_batch(&format!(
                "PRAGMA journal_mode = WAL;
                 CREATE TABLE IF NOT EXISTS disc_totals (
                   directory TEXT NOT NULL, filename TEXT NOT NULL, disc_total INTEGER,
                   size_bytes INTEGER NOT NULL, modified_ns INTEGER NOT NULL,
                   PRIMARY KEY (directory, filename)
                 ) WITHOUT ROWID;
                 CREATE INDEX IF NOT EXISTS disc_totals_value ON disc_totals(disc_total);
                 CREATE TABLE IF NOT EXISTS disc_totals_meta (
                   key TEXT PRIMARY KEY, value TEXT NOT NULL
                 ) WITHOUT ROWID;
                 PRAGMA user_version = {SCHEMA_VERSION};"
            ))
            .map_err(|error| format!("Could not prepare the Disc Total cache: {error}"))?;
    }
    Ok(connection)
}

fn cache_meta(cache: &Connection, key: &str) -> Result<Option<String>, String> {
    cache
        .query_row(
            "SELECT value FROM disc_totals_meta WHERE key = ?1",
            [key],
            |row| row.get(0),
        )
        .optional()
        .map_err(|error| error.to_string())
}

fn set_cache_meta(cache: &Connection, key: &str, value: &str) -> Result<(), String> {
    cache
        .execute(
            "INSERT OR REPLACE INTO disc_totals_meta(key, value) VALUES (?1, ?2)",
            params![key, value],
        )
        .map(|_| ())
        .map_err(|error| error.to_string())
}

/// Updates cached paths when an album folder or track file is renamed in place,
/// so `disc:` searches keep matching without waiting for a full catalog rescan.
pub(crate) fn relocate_tracks(
    moves: &[crate::library_rename::TrackRelocation],
) -> Result<(), String> {
    if moves.is_empty() {
        return Ok(());
    }
    let Some(path) = cache_path().filter(|path| path.is_file()) else {
        return Ok(());
    };
    let mut cache = open_cache(&path)?;
    relocate_tracks_in(&mut cache, moves)
}

fn relocate_tracks_in(
    cache: &mut Connection,
    moves: &[crate::library_rename::TrackRelocation],
) -> Result<(), String> {
    if moves.is_empty() {
        return Ok(());
    }
    let transaction = cache.transaction().map_err(|error| error.to_string())?;
    let mut moved_rows = Vec::new();
    {
        let mut read = transaction
            .prepare(
                "SELECT disc_total, size_bytes, modified_ns FROM disc_totals
                 WHERE directory = ?1 AND filename = ?2",
            )
            .map_err(|error| error.to_string())?;
        for item in moves {
            if let Some((disc_total, size_bytes, modified_ns)) = read
                .query_row(params![item.old_directory, item.old_filename], |row| {
                    Ok((
                        row.get::<_, Option<u32>>(0)?,
                        row.get::<_, i64>(1)?,
                        row.get::<_, i64>(2)?,
                    ))
                })
                .optional()
                .map_err(|error| error.to_string())?
            {
                moved_rows.push((item, disc_total, size_bytes, modified_ns));
            }
        }
    }
    if moved_rows.is_empty() {
        return Ok(());
    }
    {
        let mut delete = transaction
            .prepare("DELETE FROM disc_totals WHERE directory = ?1 AND filename = ?2")
            .map_err(|error| error.to_string())?;
        for (item, _, _, _) in &moved_rows {
            delete
                .execute(params![item.old_directory, item.old_filename])
                .map_err(|error| error.to_string())?;
        }
        let mut insert = transaction
            .prepare(
                "INSERT INTO disc_totals VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(directory, filename) DO UPDATE SET disc_total = excluded.disc_total,
                   size_bytes = excluded.size_bytes, modified_ns = excluded.modified_ns",
            )
            .map_err(|error| error.to_string())?;
        for (item, disc_total, size_bytes, modified_ns) in &moved_rows {
            insert
                .execute(params![
                    item.new_directory,
                    item.new_filename,
                    disc_total,
                    size_bytes,
                    modified_ns
                ])
                .map_err(|error| error.to_string())?;
        }
    }
    transaction.commit().map_err(|error| error.to_string())
}

/// Exposes the cache to searches as `temp.aurora_disc_totals` (by catalog
/// path). Without a cache the table is empty and `disc:` matches nothing.
pub(crate) fn prepare_search(c: &Connection, cache: Option<&Path>) -> Result<(), String> {
    if let Some(path) = cache.filter(|path| path.is_file()) {
        c.execute(
            "ATTACH DATABASE ?1 AS disc_cache",
            [path.to_string_lossy().as_ref()],
        )
        .map_err(|error| format!("Could not open the Disc Total cache: {error}"))?;
        let ready = c
            .query_row(
                "SELECT EXISTS (SELECT 1 FROM disc_cache.sqlite_master WHERE type = 'table' AND name = 'disc_totals')",
                [],
                |row| row.get::<_, bool>(0),
            )
            .map_err(|error| error.to_string())?;
        if ready {
            return c
                .execute_batch(
                    "CREATE TEMP VIEW aurora_disc_totals AS
                     SELECT directory AS file_path, filename, disc_total FROM disc_cache.disc_totals;",
                )
                .map_err(|error| error.to_string());
        }
        c.execute_batch("DETACH DATABASE disc_cache")
            .map_err(|error| error.to_string())?;
    }
    c.execute_batch(
        "CREATE TEMP TABLE aurora_disc_totals (
           file_path TEXT, filename TEXT, disc_total INTEGER, PRIMARY KEY (file_path, filename)
         );",
    )
    .map_err(|error| error.to_string())
}

/// The Disc Total in a TPOS value such as `1/3`; `1` or an empty total is none.
fn parse_total(text: &str) -> Option<u32> {
    let (_, total) = text.split_once(['/', '\0'])?;
    total
        .trim_matches(|c: char| c.is_whitespace() || c == '\0')
        .parse()
        .ok()
}

fn synchsafe(bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .fold(0, |value, byte| (value << 7) | u64::from(byte & 0x7f))
}

fn big_endian(bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .fold(0, |value, byte| (value << 8) | u64::from(*byte))
}

fn decode_text(body: &[u8]) -> Option<String> {
    let (&encoding, text) = body.split_first()?;
    let utf16 = |bytes: &[u8], big: bool| {
        let units = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&pair| {
                if big {
                    u16::from_be_bytes(pair)
                } else {
                    u16::from_le_bytes(pair)
                }
            })
            .collect::<Vec<_>>();
        String::from_utf16(&units).ok()
    };
    match encoding {
        0 => Some(text.iter().map(|&byte| char::from(byte)).collect()),
        1 => match text {
            [0xff, 0xfe, rest @ ..] => utf16(rest, false),
            [0xfe, 0xff, rest @ ..] => utf16(rest, true),
            _ => utf16(text, true),
        },
        2 => utf16(text, true),
        3 => String::from_utf8(text.to_vec()).ok(),
        _ => None,
    }
}

/// Walks the ID3v2 frame headers and decodes only TPOS, so a file's cover art is
/// skipped instead of read. `Ok(None)` asks the full tag reader to decide: the
/// tag is unsynchronised, compressed, or not laid out as its header says.
fn scan_disc_total(file: &mut (impl Read + Seek)) -> io::Result<Option<Option<u32>>> {
    let mut header = [0_u8; 10];
    match file.read_exact(&mut header) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => return Ok(Some(None)),
        Err(error) => return Err(error),
    }
    if &header[..3] != b"ID3" {
        return Ok(Some(None));
    }
    let version = header[3];
    let flags = header[5];
    if !(2..=4).contains(&version) || flags & 0x80 != 0 || (version == 2 && flags & 0x40 != 0) {
        return Ok(None);
    }
    let end = 10 + synchsafe(&header[6..10]);
    let mut position = 10;
    if flags & 0x40 != 0 {
        let mut size = [0_u8; 4];
        file.read_exact(&mut size)?;
        position += if version == 4 {
            synchsafe(&size)
        } else {
            4 + big_endian(&size)
        };
    }
    let (id_length, header_length) = if version == 2 { (3, 6) } else { (4, 10) };
    let wanted: &[u8] = if version == 2 { b"TPA" } else { b"TPOS" };
    while position + header_length <= end {
        file.seek(SeekFrom::Start(position))?;
        let mut frame = [0_u8; 10];
        file.read_exact(&mut frame[..header_length as usize])?;
        let id = &frame[..id_length];
        if id[0] == 0 {
            break;
        }
        if !id
            .iter()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        {
            return Ok(None);
        }
        let size = match version {
            2 => big_endian(&frame[3..6]),
            3 => big_endian(&frame[4..8]),
            _ => synchsafe(&frame[4..8]),
        };
        position += header_length;
        if position + size > end {
            return Ok(None);
        }
        if id == wanted {
            let format = if version == 2 { 0 } else { frame[9] };
            // v2.3 compression/encryption, v2.4 compression/encryption/unsync/length.
            let unusual = if version == 3 { 0xc0 } else { 0x0f };
            if format & unusual != 0 || size > 4096 {
                return Ok(None);
            }
            let mut body = vec![0_u8; size as usize];
            file.read_exact(&mut body)?;
            return Ok(decode_text(&body).map(|text| parse_total(&text)));
        }
        position += size;
    }
    Ok(Some(None))
}

fn read_disc_total(path: &Path) -> io::Result<Option<u32>> {
    let mut file = File::open(path)?;
    if let Some(total) = scan_disc_total(&mut file)? {
        return Ok(total);
    }
    use id3::TagLike;
    match id3::Tag::read_from_path(path) {
        Ok(tag) => Ok(tag
            .get("TPOS")
            .and_then(|frame| frame.content().text())
            .and_then(parse_total)),
        Err(error) if matches!(error.kind, id3::ErrorKind::NoTag) => Ok(None),
        Err(error) => Err(io::Error::other(error.to_string())),
    }
}

fn file_stamp(path: &Path) -> io::Result<(i64, i64)> {
    let metadata = fs::metadata(path)?;
    let modified = metadata
        .modified()?
        .duration_since(UNIX_EPOCH)
        .map(|age| i64::try_from(age.as_nanos()).unwrap_or(i64::MAX))
        .unwrap_or(0);
    Ok((i64::try_from(metadata.len()).unwrap_or(i64::MAX), modified))
}

struct Reading {
    directory: String,
    filename: String,
    disc_total: Option<u32>,
    stamp: (i64, i64),
}

/// Reads one catalog file; `None` when it cannot be read right now.
fn read_catalog_file(directory: &str, filename: &str) -> Option<Reading> {
    let path = device_mode::resolve_device_path(Path::new(directory)).join(filename);
    let stamp = file_stamp(&path).ok()?;
    let disc_total = read_disc_total(&path).ok()?;
    Some(Reading {
        directory: directory.to_owned(),
        filename: filename.to_owned(),
        disc_total,
        stamp,
    })
}

fn save(
    cache: &mut Connection,
    readings: &[Reading],
    gone: &[(String, String)],
) -> Result<(), String> {
    if readings.is_empty() && gone.is_empty() {
        return Ok(());
    }
    let transaction = cache.transaction().map_err(|error| error.to_string())?;
    for reading in readings {
        transaction
            .execute(
                "INSERT INTO disc_totals VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(directory, filename) DO UPDATE SET disc_total = excluded.disc_total,
                   size_bytes = excluded.size_bytes, modified_ns = excluded.modified_ns",
                params![
                    reading.directory,
                    reading.filename,
                    reading.disc_total,
                    reading.stamp.0,
                    reading.stamp.1
                ],
            )
            .map_err(|error| format!("Could not save a Disc Total: {error}"))?;
    }
    for (directory, filename) in gone {
        transaction
            .execute(
                "DELETE FROM disc_totals WHERE directory = ?1 AND filename = ?2",
                params![directory, filename],
            )
            .map_err(|error| error.to_string())?;
    }
    transaction.commit().map_err(|error| error.to_string())
}

fn cached_stamp(
    cache: &Connection,
    directory: &str,
    filename: &str,
) -> Result<Option<(i64, i64)>, String> {
    cache
        .prepare_cached(
            "SELECT size_bytes, modified_ns FROM disc_totals WHERE directory = ?1 AND filename = ?2",
        )
        .and_then(|mut statement| {
            statement
                .query_row(params![directory, filename], |row| {
                    Ok((row.get(0)?, row.get(1)?))
                })
                .optional()
        })
        .map_err(|error| error.to_string())
}

/// Re-reads a file when it changed since it was cached, or was never read.
fn refresh_if_changed(
    cache: &Connection,
    directory: &str,
    filename: &str,
    readings: &mut Vec<Reading>,
    gone: &mut Vec<(String, String)>,
) -> Result<(), String> {
    let cached = cached_stamp(cache, directory, filename)?;
    let path = device_mode::resolve_device_path(Path::new(directory)).join(filename);
    match file_stamp(&path) {
        Ok(stamp) if cached == Some(stamp) => {}
        Ok(_) => readings.extend(read_catalog_file(directory, filename)),
        Err(error) if error.kind() == io::ErrorKind::NotFound && cached.is_some() => {
            gone.push((directory.to_owned(), filename.to_owned()));
        }
        Err(_) => {}
    }
    Ok(())
}

#[derive(Debug)]
enum Phase {
    /// Reading every catalog track that has no cached row, in id order.
    Fill {
        after_id: i64,
    },
    /// Checking every cached file for changes, in key order.
    Verify {
        after: Option<(String, String)>,
    },
    Rest {
        until: Instant,
    },
}

/// Fills and refreshes the cache in short slices on a background thread.
pub(crate) struct Scanner {
    phase: Phase,
    next_verify: Instant,
    next_pending: Instant,
    /// Pending targets already refreshed (or paused mid-folder) at their latest
    /// `(directory, filename, token)`, so blocked folders do not re-stat
    /// external drives every 10 seconds.
    refreshed_pending: PendingProgress,
}

impl Default for Scanner {
    fn default() -> Self {
        let now = Instant::now();
        Self {
            phase: Phase::Fill { after_id: 0 },
            next_verify: now + VERIFY_EVERY,
            next_pending: now,
            refreshed_pending: PendingProgress::default(),
        }
    }
}

impl Scanner {
    /// Does up to `budget` of work, yielding immediately whenever `should_pause`
    /// signals foreground tag edits or Music Library bridge activity. Files on a
    /// share are not read in Network or Laptop Mode; the cache keeps what the
    /// home PC read.
    pub(crate) fn run_slice(
        &mut self,
        store: &StateStore,
        budget: Duration,
        should_pause: impl Fn() -> bool,
    ) -> Result<(), String> {
        if crate::connections::network_mode() || device_mode::laptop_mode_enabled() {
            set_activity(Activity::Paused);
            return Ok(());
        }
        if should_pause() {
            return Ok(());
        }
        let outcome = self.work(store, budget, &should_pause);
        let mut progress = progress();
        progress.activity = match self.phase {
            Phase::Fill { .. } => Activity::Reading,
            Phase::Verify { .. } => Activity::Checking,
            Phase::Rest { .. } => Activity::Resting,
        };
        progress.error = outcome.as_ref().err().cloned();
        outcome
    }

    fn work(
        &mut self,
        store: &StateStore,
        budget: Duration,
        should_pause: &impl Fn() -> bool,
    ) -> Result<(), String> {
        let now = Instant::now();
        let pending_due = now >= self.next_pending;
        if let Phase::Rest { until } = self.phase
            && now < until
            && !pending_due
        {
            return Ok(());
        }
        let Some(cache_path) = cache_path() else {
            return Ok(());
        };
        let catalog_path = crate::catalog::default_catalog_path()?;
        if !catalog_path.is_file() {
            return Ok(());
        }
        let catalog = crate::catalog::open_catalog_for_lookup(&catalog_path)?;
        let mut cache = open_cache(&cache_path)?;
        let deadline = Instant::now() + budget;
        if pending_due {
            let has_more = refresh_pending(
                &catalog,
                &mut cache,
                store,
                &mut self.refreshed_pending,
                should_pause,
            )?;
            self.next_pending = if has_more {
                Instant::now()
            } else {
                Instant::now() + PENDING_EVERY
            };
        }
        while Instant::now() < deadline && !should_pause() {
            match &self.phase {
                Phase::Rest { until } => {
                    if Instant::now() < *until {
                        return Ok(());
                    }
                    self.phase = if Instant::now() >= self.next_verify {
                        Phase::Verify { after: None }
                    } else {
                        Phase::Fill { after_id: 0 }
                    };
                }
                Phase::Fill { after_id } => {
                    let after_id = *after_id;
                    let structural_revision =
                        crate::catalog::structural_import_revision_for_connection(&catalog).ok();
                    if after_id == 0
                        && let Some(revision) = structural_revision.as_deref()
                        && cache_meta(&cache, "filled_revision")?.as_deref() == Some(revision)
                    {
                        self.phase = Phase::Rest {
                            until: Instant::now() + FILL_REST,
                        };
                        return Ok(());
                    }
                    self.phase =
                        match fill_batch(&catalog, &mut cache, after_id, deadline, should_pause)? {
                            Some(last) => Phase::Fill { after_id: last },
                            None => {
                                if let Some(revision) = structural_revision.as_deref() {
                                    let _ = set_cache_meta(&cache, "filled_revision", revision);
                                }
                                Phase::Rest {
                                    until: Instant::now() + FILL_REST,
                                }
                            }
                        };
                }
                Phase::Verify { after } => {
                    let after = after.clone();
                    self.phase = match verify_batch(&mut cache, after, deadline, should_pause)? {
                        Some(last) => Phase::Verify { after: Some(last) },
                        None => {
                            self.next_verify = Instant::now() + VERIFY_EVERY;
                            Phase::Fill { after_id: 0 }
                        }
                    };
                }
            }
        }
        Ok(())
    }
}

/// Reads the catalog tracks after `after_id` that have no cached row. Returns
/// the last id looked at, or `None` once the whole catalog has been walked.
fn fill_batch(
    catalog: &Connection,
    cache: &mut Connection,
    after_id: i64,
    deadline: Instant,
    should_pause: &impl Fn() -> bool,
) -> Result<Option<i64>, String> {
    if should_pause() {
        return Ok(Some(after_id));
    }
    let rows = catalog
        .prepare_cached(
            "SELECT id, file_path, filename FROM tracks
             WHERE id > ?1 AND file_path IS NOT NULL AND filename IS NOT NULL
             ORDER BY id LIMIT ?2",
        )
        .and_then(|mut statement| {
            statement
                .query_map(params![after_id, BATCH], |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                    ))
                })?
                .collect::<Result<Vec<_>, _>>()
        })
        .map_err(|error| format!("Could not read catalog tracks for Disc Total: {error}"))?;
    if rows.is_empty() {
        return Ok(None);
    }
    let mut readings = Vec::new();
    let mut reached = after_id;
    for (id, directory, filename) in rows {
        if (Instant::now() >= deadline || should_pause()) && reached > after_id {
            break;
        }
        reached = id;
        if cached_stamp(cache, &directory, &filename)?.is_none() {
            readings.extend(read_catalog_file(&directory, &filename));
        }
    }
    save(cache, &readings, &[])?;
    count_reads(readings.len());
    Ok(Some(reached))
}

fn verify_batch(
    cache: &mut Connection,
    after: Option<(String, String)>,
    deadline: Instant,
    should_pause: &impl Fn() -> bool,
) -> Result<Option<(String, String)>, String> {
    if should_pause() {
        return Ok(after);
    }
    let (directory, filename) = after.clone().unwrap_or_default();
    let rows = cache
        .prepare_cached(
            "SELECT directory, filename FROM disc_totals
             WHERE ?1 = 0 OR (directory, filename) > (?2, ?3)
             ORDER BY directory, filename LIMIT ?4",
        )
        .and_then(|mut statement| {
            statement
                .query_map(
                    params![after.is_some(), directory, filename, BATCH],
                    |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
                )?
                .collect::<Result<Vec<_>, _>>()
        })
        .map_err(|error| error.to_string())?;
    if rows.is_empty() {
        return Ok(None);
    }
    let mut readings = Vec::new();
    let mut gone = Vec::new();
    let mut reached = None;
    for (directory, filename) in rows {
        if (Instant::now() >= deadline || should_pause()) && reached.is_some() {
            break;
        }
        refresh_if_changed(cache, &directory, &filename, &mut readings, &mut gone)?;
        reached = Some((directory, filename));
    }
    save(cache, &readings, &gone)?;
    Ok(reached)
}

/// Re-reads the files Aurora wrote that wait for Music Library, so a Disc Total
/// edited in Aurora is searchable before the next full pass. Targets whose token
/// has not changed since they finished refreshing (such as blocked folders) are
/// skipped; batches exceeding `PENDING_FILE_BUDGET` resume where they stopped on
/// the next round. Returns `true` when more pending files remain to be checked.
fn refresh_pending(
    catalog: &Connection,
    cache: &mut Connection,
    store: &StateStore,
    progress: &mut PendingProgress,
    should_pause: &impl Fn() -> bool,
) -> Result<bool, String> {
    let targets = store.pending_library_folder_sync_targets(64)?;
    let current_keys: std::collections::HashSet<PendingKey> = targets
        .iter()
        .map(|pending| {
            (
                pending.directory.clone(),
                pending.filename.clone(),
                pending.token,
            )
        })
        .collect();
    progress
        .completed
        .retain(|entry| current_keys.contains(entry));
    progress
        .cursors
        .retain(|entry, _| current_keys.contains(entry));

    let mut remaining = PENDING_FILE_BUDGET;
    let mut readings = Vec::new();
    let mut gone = Vec::new();
    let mut completed_now = Vec::new();
    let mut updated_cursors = Vec::new();
    let mut has_more = false;

    for pending in targets {
        let key = (
            pending.directory.clone(),
            pending.filename.clone(),
            pending.token,
        );
        if progress.completed.contains(&key) {
            continue;
        }
        if remaining == 0 || should_pause() {
            has_more = true;
            break;
        }
        match pending.filename {
            Some(filename) => {
                refresh_if_changed(
                    cache,
                    &pending.directory,
                    &filename,
                    &mut readings,
                    &mut gone,
                )?;
                remaining -= 1;
                completed_now.push(key);
            }
            None => {
                let after = progress.cursors.get(&key).cloned();
                let after_value = after.as_deref().unwrap_or("");
                let limit = i64::try_from(remaining.saturating_add(1)).unwrap_or(i64::MAX);
                let names = catalog
                    .prepare_cached(
                        "SELECT DISTINCT filename FROM tracks
                         WHERE file_path = ?1
                           AND filename IS NOT NULL
                           AND (?2 = 0 OR filename > ?3)
                         ORDER BY filename
                         LIMIT ?4",
                    )
                    .and_then(|mut statement| {
                        statement
                            .query_map(
                                params![&pending.directory, after.is_some(), after_value, limit],
                                |row| row.get::<_, String>(0),
                            )?
                            .collect::<Result<Vec<_>, _>>()
                    })
                    .map_err(|error| error.to_string())?;
                let more_in_folder = names.len() > remaining;
                let mut paused = false;
                let mut last_checked = None;
                for filename in names.into_iter().take(remaining) {
                    if should_pause() {
                        paused = true;
                        break;
                    }
                    refresh_if_changed(
                        cache,
                        &pending.directory,
                        &filename,
                        &mut readings,
                        &mut gone,
                    )?;
                    remaining -= 1;
                    last_checked = Some(filename);
                }
                if paused || more_in_folder {
                    has_more = true;
                    if let Some(last) = last_checked {
                        updated_cursors.push((key, last));
                    }
                    break;
                }
                completed_now.push(key);
            }
        }
    }

    save(cache, &readings, &gone)?;
    for key in completed_now {
        progress.cursors.remove(&key);
        progress.completed.insert(key);
    }
    for (key, cursor) in updated_cursors {
        progress.cursors.insert(key, cursor);
    }
    Ok(has_more)
}

#[cfg(test)]
mod tests {
    use super::*;
    use id3::{Frame, Tag, TagLike, Version, frame::Picture, frame::PictureType};
    use std::io::Cursor;

    fn tagged(version: Version, tpos: Option<&str>) -> Vec<u8> {
        let mut tag = Tag::new();
        tag.set_title("Song");
        tag.add_frame(Picture {
            mime_type: "image/jpeg".to_owned(),
            picture_type: PictureType::CoverFront,
            description: String::new(),
            data: vec![0x55; 300_000],
        });
        if let Some(tpos) = tpos {
            tag.add_frame(Frame::text("TPOS", tpos));
        }
        let mut bytes = Vec::new();
        tag.write_to(&mut bytes, version).unwrap();
        bytes.extend_from_slice(&[0xff, 0xfb, 0x90, 0x00]);
        bytes
    }

    #[test]
    fn reads_disc_total_after_cover_art_without_full_tag_reader() {
        for version in [Version::Id3v23, Version::Id3v24] {
            let scan = |tpos| scan_disc_total(&mut Cursor::new(tagged(version, tpos))).unwrap();
            assert_eq!(scan(Some("2/3")), Some(Some(3)), "{version:?}");
            assert_eq!(scan(Some("1/0")), Some(Some(0)), "{version:?}");
            assert_eq!(scan(Some("1")), Some(None), "{version:?}");
            assert_eq!(scan(Some("1/")), Some(None), "{version:?}");
            assert_eq!(scan(None), Some(None), "{version:?}");
        }
        assert_eq!(
            scan_disc_total(&mut Cursor::new(b"\xff\xfb\x90\x00".to_vec())).unwrap(),
            Some(None)
        );
        assert_eq!(
            scan_disc_total(&mut Cursor::new(Vec::new())).unwrap(),
            Some(None)
        );
    }

    #[test]
    fn unusual_tags_fall_back_to_the_full_reader() {
        let mut bytes = tagged(Version::Id3v23, Some("1/2"));
        bytes[5] |= 0x80;
        assert_eq!(scan_disc_total(&mut Cursor::new(bytes)).unwrap(), None);
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("a.mp3");
        let mut tag = Tag::new();
        tag.add_frame(Frame::text("TPOS", "1/4"));
        fs::write(&path, b"\xff\xfb\x90\x00").unwrap();
        tag.write_to_path(&path, Version::Id3v24).unwrap();
        assert_eq!(read_disc_total(&path).unwrap(), Some(4));
    }

    #[test]
    fn decodes_every_text_encoding() {
        assert_eq!(decode_text(b"\x001/2").as_deref(), Some("1/2"));
        assert_eq!(decode_text(b"\x031/2").as_deref(), Some("1/2"));
        assert_eq!(
            decode_text(b"\x01\xff\xfe1\x00/\x002\x00").as_deref(),
            Some("1/2")
        );
        assert_eq!(decode_text(b"\x02\x001\x00/\x002").as_deref(), Some("1/2"));
        assert_eq!(parse_total("1/2\0"), Some(2));
        assert_eq!(parse_total(" 1 / 2 "), Some(2));
    }

    #[test]
    fn fill_reads_new_tracks_and_verify_rereads_changed_files() {
        let directory = tempfile::tempdir().unwrap();
        let folder = directory.path().to_string_lossy().into_owned();
        let write = |name: &str, tpos: Option<&str>| {
            fs::write(directory.path().join(name), tagged(Version::Id3v24, tpos)).unwrap();
        };
        write("01.mp3", Some("1/2"));
        write("02.mp3", None);
        let catalog = Connection::open_in_memory().unwrap();
        catalog
            .execute_batch(
                "CREATE TABLE tracks (id INTEGER PRIMARY KEY, file_path TEXT, filename TEXT);",
            )
            .unwrap();
        for (id, name) in [(1, "01.mp3"), (2, "02.mp3"), (3, "missing.mp3")] {
            catalog
                .execute(
                    "INSERT INTO tracks VALUES (?1, ?2, ?3)",
                    params![id, folder, name],
                )
                .unwrap();
        }
        let mut cache = open_cache(&directory.path().join(FILE_NAME)).unwrap();
        let far = Instant::now() + Duration::from_secs(60);
        let never_pause = || false;
        assert_eq!(
            fill_batch(&catalog, &mut cache, 0, far, &never_pause).unwrap(),
            Some(3)
        );
        assert_eq!(
            fill_batch(&catalog, &mut cache, 3, far, &never_pause).unwrap(),
            None
        );
        let totals = |cache: &Connection| {
            cache
                .prepare("SELECT filename, disc_total FROM disc_totals ORDER BY filename")
                .unwrap()
                .query_map([], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, Option<u32>>(1)?))
                })
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap()
        };
        assert_eq!(
            totals(&cache),
            [("01.mp3".to_owned(), Some(2)), ("02.mp3".to_owned(), None)]
        );

        write("02.mp3", Some("1/0"));
        fs::remove_file(directory.path().join("01.mp3")).unwrap();
        let mut after = None;
        while let Some(last) = verify_batch(&mut cache, after, far, &never_pause).unwrap() {
            after = Some(last);
        }
        assert_eq!(totals(&cache), [("02.mp3".to_owned(), Some(0))]);
    }

    #[test]
    fn relocate_tracks_moves_cached_disc_totals_to_new_paths() {
        let directory = tempfile::tempdir().unwrap();
        let mut cache = open_cache(&directory.path().join(FILE_NAME)).unwrap();
        save(
            &mut cache,
            &[Reading {
                directory: r"G:\Scores\Old Album".to_owned(),
                filename: "01.mp3".to_owned(),
                disc_total: Some(2),
                stamp: (100, 200),
            }],
            &[],
        )
        .unwrap();
        let moved = crate::library_rename::TrackRelocation::from_paths(
            r"G:\Scores\Old Album\01.mp3",
            r"G:\Scores\New Album\1-01.mp3",
        )
        .unwrap();
        relocate_tracks_in(&mut cache, &[moved]).unwrap();
        assert_eq!(
            cached_stamp(&cache, r"G:\Scores\Old Album", "01.mp3").unwrap(),
            None
        );
        assert_eq!(
            cached_stamp(&cache, r"G:\Scores\New Album", "1-01.mp3").unwrap(),
            Some((100, 200))
        );
    }

    #[test]
    fn fill_batch_pauses_immediately_when_foreground_work_is_active() {
        let directory = tempfile::tempdir().unwrap();
        let folder = directory.path().to_string_lossy().into_owned();
        fs::write(
            directory.path().join("01.mp3"),
            tagged(Version::Id3v24, Some("1/3")),
        )
        .unwrap();
        let catalog = Connection::open_in_memory().unwrap();
        catalog
            .execute_batch(
                "CREATE TABLE tracks (id INTEGER PRIMARY KEY, file_path TEXT, filename TEXT);",
            )
            .unwrap();
        catalog
            .execute(
                "INSERT INTO tracks VALUES (1, ?1, '01.mp3')",
                params![folder],
            )
            .unwrap();
        let mut cache = open_cache(&directory.path().join(FILE_NAME)).unwrap();
        let far = Instant::now() + Duration::from_secs(60);
        let always_pause = || true;
        assert_eq!(
            fill_batch(&catalog, &mut cache, 0, far, &always_pause).unwrap(),
            Some(0)
        );
        assert_eq!(cached_stamp(&cache, &folder, "01.mp3").unwrap(), None);
    }

    #[test]
    fn refresh_pending_skips_unchanged_pending_targets() {
        let directory = tempfile::tempdir().unwrap();
        let folder = directory.path().to_string_lossy().into_owned();
        fs::write(
            directory.path().join("01.mp3"),
            tagged(Version::Id3v24, Some("1/2")),
        )
        .unwrap();
        let catalog = Connection::open_in_memory().unwrap();
        catalog
            .execute_batch(
                "CREATE TABLE tracks (id INTEGER PRIMARY KEY, file_path TEXT, filename TEXT);",
            )
            .unwrap();
        catalog
            .execute(
                "INSERT INTO tracks VALUES (1, ?1, '01.mp3')",
                params![folder],
            )
            .unwrap();
        let store = StateStore::new(directory.path().join("state.sqlite3")).unwrap();
        store
            .queue_library_file_syncs(&[(folder.clone(), "01.mp3".to_owned())])
            .unwrap();
        let mut cache = open_cache(&directory.path().join(FILE_NAME)).unwrap();
        let mut refreshed = PendingProgress::default();
        let never_pause = || false;

        assert!(
            !refresh_pending(&catalog, &mut cache, &store, &mut refreshed, &never_pause).unwrap()
        );
        assert_eq!(refreshed.completed.len(), 1);
        assert!(refreshed.cursors.is_empty());
        assert_eq!(
            cache
                .query_row(
                    "SELECT disc_total FROM disc_totals WHERE directory = ?1 AND filename = '01.mp3'",
                    params![folder],
                    |row| row.get::<_, Option<u32>>(0),
                )
                .unwrap(),
            Some(2)
        );

        // If the file changes outside Aurora without its pending token changing,
        // refresh_pending skips re-reading the unchanged pending entry.
        fs::write(
            directory.path().join("01.mp3"),
            tagged(Version::Id3v24, Some("1/14")),
        )
        .unwrap();
        assert!(
            !refresh_pending(&catalog, &mut cache, &store, &mut refreshed, &never_pause).unwrap()
        );
        assert_eq!(
            cache
                .query_row(
                    "SELECT disc_total FROM disc_totals WHERE directory = ?1 AND filename = '01.mp3'",
                    params![folder],
                    |row| row.get::<_, Option<u32>>(0),
                )
                .unwrap(),
            Some(2)
        );
    }

    #[test]
    fn refresh_pending_resumes_past_2000_tracks_across_folders() {
        let directory = tempfile::tempdir().unwrap();
        let folder_a = directory.path().join("A");
        let folder_b = directory.path().join("B");
        let folder_c = directory.path().join("C");
        fs::create_dir_all(&folder_a).unwrap();
        fs::create_dir_all(&folder_b).unwrap();
        fs::create_dir_all(&folder_c).unwrap();
        let dir_a = folder_a.to_string_lossy().into_owned();
        let dir_b = folder_b.to_string_lossy().into_owned();
        let dir_c = folder_c.to_string_lossy().into_owned();

        // Real files: track #1 in A, track #2001 in B (file #801 of B), and
        // track #2201 in C. Start each cached with no Disc Total, then update.
        let file_a = "0001.mp3";
        let file_b_2001 = "0801.mp3";
        let file_c_2201 = "0001.mp3";
        fs::write(folder_a.join(file_a), tagged(Version::Id3v24, None)).unwrap();
        fs::write(folder_b.join(file_b_2001), tagged(Version::Id3v24, None)).unwrap();
        fs::write(folder_c.join(file_c_2201), tagged(Version::Id3v24, None)).unwrap();

        let catalog = Connection::open_in_memory().unwrap();
        catalog
            .execute_batch(
                "CREATE TABLE tracks (id INTEGER PRIMARY KEY, file_path TEXT, filename TEXT);",
            )
            .unwrap();
        {
            let mut insert = catalog
                .prepare("INSERT INTO tracks VALUES (?1, ?2, ?3)")
                .unwrap();
            let mut id = 1_i64;
            for index in 1..=1_200 {
                insert
                    .execute(params![id, &dir_a, format!("{index:04}.mp3")])
                    .unwrap();
                id += 1;
            }
            for index in 1..=1_000 {
                insert
                    .execute(params![id, &dir_b, format!("{index:04}.mp3")])
                    .unwrap();
                id += 1;
            }
            insert.execute(params![id, &dir_c, file_c_2201]).unwrap();
        }

        let cache_file = directory.path().join(FILE_NAME);
        let mut cache = open_cache(&cache_file).unwrap();
        let initial: Vec<Reading> = [
            (&dir_a, file_a),
            (&dir_b, file_b_2001),
            (&dir_c, file_c_2201),
        ]
        .into_iter()
        .map(|(dir, name)| read_catalog_file(dir, name).unwrap())
        .collect();
        save(&mut cache, &initial, &[]).unwrap();

        // Update the three files on disk with a new Disc Total (changing file size).
        fs::write(folder_a.join(file_a), tagged(Version::Id3v24, Some("1/3"))).unwrap();
        fs::write(
            folder_b.join(file_b_2001),
            tagged(Version::Id3v24, Some("1/12")),
        )
        .unwrap();
        fs::write(
            folder_c.join(file_c_2201),
            tagged(Version::Id3v24, Some("1/7")),
        )
        .unwrap();

        // Queue all three folders as whole-folder pending sync targets, then fix
        // explicit timestamps so `ORDER BY updated_at_ms DESC` is deterministically A, B, C.
        let state_path = directory.path().join("state.sqlite3");
        let store = StateStore::new(state_path.clone()).unwrap();
        store
            .queue_library_file_syncs(&[
                (dir_a.clone(), "0001.mp3".to_owned()),
                (dir_a.clone(), "0002.mp3".to_owned()),
                (dir_b.clone(), "0001.mp3".to_owned()),
                (dir_b.clone(), "0002.mp3".to_owned()),
                (dir_c.clone(), "0001.mp3".to_owned()),
                (dir_c.clone(), "0002.mp3".to_owned()),
            ])
            .unwrap();
        {
            let state_db = Connection::open(&state_path).unwrap();
            for (dir, ts) in [(&dir_a, 300_i64), (&dir_b, 200_i64), (&dir_c, 100_i64)] {
                state_db
                    .execute(
                        "UPDATE pending_library_folder_sync SET updated_at_ms = ?1 WHERE directory = ?2",
                        params![ts, dir],
                    )
                    .unwrap();
            }
        }

        let mut progress = PendingProgress::default();
        let never_pause = || false;
        let cached_total = |cache: &Connection, dir: &str, name: &str| {
            cache
                .query_row(
                    "SELECT disc_total FROM disc_totals WHERE directory = ?1 AND filename = ?2",
                    params![dir, name],
                    |row| row.get::<_, Option<u32>>(0),
                )
                .unwrap()
        };

        // Round 1 inspects the first 2,000 tracks (all 1,200 in A + first 800 in B).
        assert!(
            refresh_pending(&catalog, &mut cache, &store, &mut progress, &never_pause).unwrap()
        );
        assert_eq!(cached_total(&cache, &dir_a, file_a), Some(3));
        assert_eq!(cached_total(&cache, &dir_b, file_b_2001), None);
        assert_eq!(cached_total(&cache, &dir_c, file_c_2201), None);
        assert_eq!(progress.completed.len(), 1);
        assert_eq!(progress.cursors.len(), 1);

        // Round 2 resumes at track 2,001 in B and finishes C.
        assert!(
            !refresh_pending(&catalog, &mut cache, &store, &mut progress, &never_pause).unwrap()
        );
        assert_eq!(cached_total(&cache, &dir_b, file_b_2001), Some(12));
        assert_eq!(cached_total(&cache, &dir_c, file_c_2201), Some(7));
        assert_eq!(progress.completed.len(), 3);
        assert!(progress.cursors.is_empty());

        // Verify `disc:` search sees the updated track 2,001 via `prepare_search`.
        let search_db = Connection::open_in_memory().unwrap();
        prepare_search(&search_db, Some(&cache_file)).unwrap();
        let found: i64 = search_db
            .query_row(
                "SELECT count(*) FROM temp.aurora_disc_totals
                 WHERE file_path = ?1 AND filename = ?2 AND disc_total = 12",
                params![&dir_b, file_b_2001],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(found, 1);
    }

    #[test]
    fn refresh_pending_saves_partial_progress_when_paused() {
        let directory = tempfile::tempdir().unwrap();
        let folder = directory.path().to_string_lossy().into_owned();
        for (name, tpos) in [
            ("01.mp3", Some("1/2")),
            ("02.mp3", Some("1/3")),
            ("03.mp3", Some("1/4")),
        ] {
            fs::write(directory.path().join(name), tagged(Version::Id3v24, tpos)).unwrap();
        }
        let catalog = Connection::open_in_memory().unwrap();
        catalog
            .execute_batch(
                "CREATE TABLE tracks (id INTEGER PRIMARY KEY, file_path TEXT, filename TEXT);",
            )
            .unwrap();
        for (id, name) in [(1, "01.mp3"), (2, "02.mp3"), (3, "03.mp3")] {
            catalog
                .execute(
                    "INSERT INTO tracks VALUES (?1, ?2, ?3)",
                    params![id, &folder, name],
                )
                .unwrap();
        }
        let store = StateStore::new(directory.path().join("state.sqlite3")).unwrap();
        store
            .queue_library_file_syncs(&[
                (folder.clone(), "01.mp3".to_owned()),
                (folder.clone(), "02.mp3".to_owned()),
            ])
            .unwrap();

        let mut cache = open_cache(&directory.path().join(FILE_NAME)).unwrap();
        let mut progress = PendingProgress::default();
        let checks = std::cell::Cell::new(0_u32);
        // Pause before the second track (call 0 = outer check, call 1 = track 1, call 2 = track 2).
        let pause_after_first = || {
            let count = checks.get();
            checks.set(count + 1);
            count >= 2
        };

        assert!(
            refresh_pending(
                &catalog,
                &mut cache,
                &store,
                &mut progress,
                &pause_after_first
            )
            .unwrap()
        );
        assert!(progress.completed.is_empty());
        assert_eq!(progress.cursors.len(), 1);
        assert!(cached_stamp(&cache, &folder, "01.mp3").unwrap().is_some());
        assert!(cached_stamp(&cache, &folder, "02.mp3").unwrap().is_none());

        let never_pause = || false;
        assert!(
            !refresh_pending(&catalog, &mut cache, &store, &mut progress, &never_pause).unwrap()
        );
        assert_eq!(progress.completed.len(), 1);
        assert!(progress.cursors.is_empty());
        assert!(cached_stamp(&cache, &folder, "02.mp3").unwrap().is_some());
        assert!(cached_stamp(&cache, &folder, "03.mp3").unwrap().is_some());
    }

    #[test]
    fn status_serializes_for_the_settings_panel() {
        let status = ScanStatus {
            activity: Activity::Reading,
            read_files: 2,
            catalog_files: 3,
            files_per_minute: None,
            error: None,
        };
        assert_eq!(
            serde_json::to_value(status).unwrap(),
            serde_json::json!({
                "activity": "reading", "readFiles": 2, "catalogFiles": 3,
                "filesPerMinute": null, "error": null
            })
        );
    }

    #[test]
    fn search_sees_the_cache_and_an_absent_cache_matches_nothing() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join(FILE_NAME);
        let mut cache = open_cache(&path).unwrap();
        save(
            &mut cache,
            &[Reading {
                directory: "D:\\Music\\A".to_owned(),
                filename: "01.mp3".to_owned(),
                disc_total: Some(2),
                stamp: (1, 1),
            }],
            &[],
        )
        .unwrap();
        let c = Connection::open_in_memory().unwrap();
        prepare_search(&c, Some(&path)).unwrap();
        let count = |c: &Connection| {
            c.query_row(
                "SELECT count(*) FROM temp.aurora_disc_totals WHERE disc_total = 2",
                [],
                |row| row.get::<_, i64>(0),
            )
            .unwrap()
        };
        assert_eq!(count(&c), 1);
        let empty = Connection::open_in_memory().unwrap();
        prepare_search(&empty, Some(&directory.path().join("missing.sqlite3"))).unwrap();
        assert_eq!(count(&empty), 0);
    }
}
