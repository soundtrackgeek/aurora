//! The catalog side of sound descriptor album rollups: which album each
//! catalog file belongs to.
//!
//! Album rollups join Music Library's analysis (by file path) to the catalog's
//! albums. The descriptors change every minute while Music Library analyzes
//! audio, but the catalog's files change only when an import adds or removes
//! tracks. So the path-to-album map is kept in memory and brought up to date
//! from the catalog only when its structural import revision changes:
//!
//! - `tracks.id` is `AUTOINCREMENT`, so rows added since the last pass are
//!   exactly the ids above the highest one seen, read by primary-key range.
//! - When the row count then differs from the map, rows were removed; the
//!   narrow `idx_tracks_album_id` index (album id and rowid only) gives the
//!   surviving rows and their albums without reading the wide track rows.
//! - Edits that keep a row but rename its file are caught by a full rebuild,
//!   at startup and then once a day.
//!
//! Every catalog read is a short statement over at most [`CHUNK`] rows, so no
//! read holds a catalog snapshot long enough to stop Music Library from
//! checkpointing before a backup. A pass that pauses for foreground work
//! keeps what it has read and resumes from there.
use rusqlite::{Connection, params};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

/// Catalog rows read per statement.
const CHUNK: i64 = 20_000;
/// A complete map is rebuilt from scratch after this long.
const FULL_REBUILD_AFTER: Duration = Duration::from_secs(24 * 60 * 60);
/// The album of a row without a file path or album.
pub(crate) const NO_ALBUM: u32 = u32::MAX;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Entry {
    pub(crate) id: i64,
    /// [`crate::sound_descriptors::path_key`] of the file's directory and name.
    pub(crate) path: [u8; 16],
    /// Index into [`CatalogPaths::albums`], or [`NO_ALBUM`].
    pub(crate) album: u32,
}

pub(crate) struct CatalogPaths {
    catalog: PathBuf,
    started: Instant,
    /// How long a complete map is kept before it is rebuilt from scratch.
    rebuild_after: Duration,
    /// The structural revision the map matches; `None` until a pass completes.
    revision: Option<String>,
    max_id: i64,
    /// Every catalog row, sorted by id.
    entries: Vec<Entry>,
    albums: Vec<String>,
    album_index: HashMap<String, u32>,
}

impl CatalogPaths {
    fn empty(catalog: &Path) -> Self {
        Self {
            catalog: catalog.to_path_buf(),
            started: Instant::now(),
            rebuild_after: FULL_REBUILD_AFTER,
            revision: None,
            max_id: i64::MIN,
            entries: Vec::new(),
            albums: Vec::new(),
            album_index: HashMap::new(),
        }
    }

    pub(crate) fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub(crate) fn albums(&self) -> &[String] {
        &self.albums
    }

    fn intern(&mut self, album: &str) -> u32 {
        if let Some(&index) = self.album_index.get(album) {
            return index;
        }
        let index = self.albums.len() as u32;
        self.albums.push(album.to_owned());
        self.album_index.insert(album.to_owned(), index);
        index
    }

    /// Brings the map up to `revision`. `None` means it paused first.
    fn catch_up(
        &mut self,
        c: &Connection,
        revision: &str,
        should_pause: &impl Fn() -> bool,
    ) -> Result<Option<()>, String> {
        if self.read_new_rows(c, should_pause)?.is_none() {
            return Ok(None);
        }
        let count: i64 = c
            .query_row("SELECT COUNT(*) FROM tracks", [], |row| row.get(0))
            .map_err(|error| error.to_string())?;
        if usize::try_from(count).ok() != Some(self.entries.len())
            && self.drop_removed_rows(c, should_pause)?.is_none()
        {
            return Ok(None);
        }
        self.revision = Some(revision.to_owned());
        Ok(Some(()))
    }

    /// Appends the rows above the highest id seen, a chunk per statement.
    fn read_new_rows(
        &mut self,
        c: &Connection,
        should_pause: &impl Fn() -> bool,
    ) -> Result<Option<()>, String> {
        let mut statement = c
            .prepare(
                "SELECT id, file_path, filename, album_id FROM tracks
                 WHERE id > ?1 ORDER BY id LIMIT ?2",
            )
            .map_err(|error| error.to_string())?;
        loop {
            if should_pause() {
                return Ok(None);
            }
            let mut read: i64 = 0;
            // The rows are dropped before the next chunk, which resets the
            // statement and ends its read transaction.
            let mut rows = statement
                .query(params![self.max_id, CHUNK])
                .map_err(|error| error.to_string())?;
            while let Some(row) = rows.next().map_err(|error| error.to_string())? {
                read += 1;
                let id: i64 = row.get(0).map_err(|error| error.to_string())?;
                let text = |index: usize| {
                    row.get_ref(index)
                        .map_err(|error| error.to_string())
                        .map(|value| value.as_str().ok())
                };
                let (directory, filename, album) = (text(1)?, text(2)?, text(3)?);
                let (path, album) = match (directory, filename, album) {
                    (Some(directory), Some(filename), Some(album)) => (
                        crate::sound_descriptors::path_key(directory, filename),
                        self.intern(album),
                    ),
                    _ => ([0; 16], NO_ALBUM),
                };
                self.entries.push(Entry { id, path, album });
                self.max_id = id;
            }
            if read < CHUNK {
                return Ok(Some(()));
            }
        }
    }

    /// Keeps only the rows still in the catalog, with their current albums.
    fn drop_removed_rows(
        &mut self,
        c: &Connection,
        should_pause: &impl Fn() -> bool,
    ) -> Result<Option<()>, String> {
        let mut live: Vec<(i64, u32)> = Vec::with_capacity(self.entries.len());
        let mut statement = c
            .prepare(
                "SELECT album_id, id FROM tracks WHERE (album_id, id) > (?1, ?2)
                 ORDER BY album_id, id LIMIT ?3",
            )
            .map_err(|error| error.to_string())?;
        let (mut after_album, mut after_id) = (String::new(), i64::MIN);
        loop {
            if should_pause() {
                return Ok(None);
            }
            let mut read: i64 = 0;
            let mut rows = statement
                .query(params![after_album, after_id, CHUNK])
                .map_err(|error| error.to_string())?;
            while let Some(row) = rows.next().map_err(|error| error.to_string())? {
                read += 1;
                let album: String = row.get(0).map_err(|error| error.to_string())?;
                after_id = row.get(1).map_err(|error| error.to_string())?;
                live.push((after_id, self.intern(&album)));
                after_album = album;
            }
            if read < CHUNK {
                break;
            }
        }
        live.sort_unstable_by_key(|(id, _)| *id);
        self.entries.retain_mut(|entry| {
            match live.binary_search_by_key(&entry.id, |(id, _)| *id) {
                Ok(index) => {
                    if entry.album != NO_ALBUM {
                        entry.album = live[index].1;
                    }
                    true
                }
                Err(_) => false,
            }
        });
        Ok(Some(()))
    }
}

/// Runs `use_map` on the catalog's path-to-album map for `revision`, reading
/// only what changed since the last call. `None` means a foreground operation
/// paused the catalog read first; the next call resumes it.
pub(crate) fn with_current<T>(
    catalog: &Path,
    revision: &str,
    should_pause: &impl Fn() -> bool,
    use_map: impl FnOnce(&CatalogPaths) -> T,
) -> Result<Option<T>, String> {
    with_cache(|slot| {
        let stale = slot.as_ref().is_none_or(|paths| {
            paths.catalog != catalog
                || (paths.revision.is_some() && paths.started.elapsed() >= paths.rebuild_after)
        });
        if stale {
            *slot = Some(CatalogPaths::empty(catalog));
        }
        let paths = slot.as_mut().expect("the map was just created");
        if paths.revision.as_deref() != Some(revision) {
            let c = crate::sound_descriptors::open_read_only(catalog)?;
            if paths.catch_up(&c, revision, should_pause)?.is_none() {
                return Ok(None);
            }
        }
        Ok(Some(use_map(paths)))
    })
}

#[cfg(not(test))]
fn with_cache<T>(use_cache: impl FnOnce(&mut Option<CatalogPaths>) -> T) -> T {
    static CACHE: std::sync::Mutex<Option<CatalogPaths>> = std::sync::Mutex::new(None);
    let mut slot = CACHE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    use_cache(&mut slot)
}

/// Tests run in parallel against their own catalogs, so each thread keeps its own map.
#[cfg(test)]
fn with_cache<T>(use_cache: impl FnOnce(&mut Option<CatalogPaths>) -> T) -> T {
    thread_local! {
        static CACHE: std::cell::RefCell<Option<CatalogPaths>> =
            const { std::cell::RefCell::new(None) };
    }
    CACHE.with(|cache| use_cache(&mut cache.borrow_mut()))
}

#[cfg(test)]
pub(crate) fn forget() {
    with_cache(|slot| *slot = None);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog() -> (tempfile::TempDir, PathBuf, Connection) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("music-library.sqlite3");
        let c = Connection::open(&path).unwrap();
        c.execute_batch(
            "CREATE TABLE tracks(id INTEGER PRIMARY KEY AUTOINCREMENT, album_id TEXT, file_path TEXT, filename TEXT);
            CREATE INDEX idx_tracks_album_id ON tracks(album_id);",
        )
        .unwrap();
        (dir, path, c)
    }

    fn add(c: &Connection, album: &str, count: usize) {
        c.execute(
            "INSERT INTO tracks(album_id, file_path, filename)
             WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < ?2)
             SELECT ?1, 'D:\\Music', ?1 || '-' || i || '.mp3' FROM n",
            params![album, count as i64],
        )
        .unwrap();
    }

    /// (album, track count) per album in the map.
    fn summary(catalog: &Path, revision: &str) -> Vec<(String, usize)> {
        with_current(catalog, revision, &|| false, |paths| {
            let mut counts: HashMap<String, usize> = HashMap::new();
            for entry in paths.entries() {
                if entry.album != NO_ALBUM {
                    *counts
                        .entry(paths.albums()[entry.album as usize].clone())
                        .or_default() += 1;
                }
            }
            let mut counts: Vec<_> = counts.into_iter().collect();
            counts.sort();
            counts
        })
        .unwrap()
        .unwrap()
    }

    #[test]
    fn the_map_follows_added_and_removed_rows_across_chunks() {
        let (_dir, path, c) = catalog();
        // More rows than one chunk, so every read spans statements.
        add(&c, "A", CHUNK as usize + 5);
        add(&c, "B", 3);
        assert_eq!(
            summary(&path, "r1"),
            vec![("A".to_owned(), CHUNK as usize + 5), ("B".to_owned(), 3)]
        );

        // The same revision reuses the map without reading the catalog.
        c.execute_batch("ALTER TABLE tracks RENAME TO hidden_tracks;")
            .unwrap();
        assert_eq!(summary(&path, "r1").len(), 2);
        c.execute_batch("ALTER TABLE hidden_tracks RENAME TO tracks;")
            .unwrap();

        // A removed album and an added one are both picked up.
        c.execute("DELETE FROM tracks WHERE album_id = 'B'", [])
            .unwrap();
        add(&c, "C", 2);
        assert_eq!(
            summary(&path, "r2"),
            vec![("A".to_owned(), CHUNK as usize + 5), ("C".to_owned(), 2)]
        );

        // A row moved to another album keeps its path and changes album.
        c.execute_batch(
            "UPDATE tracks SET album_id = 'C' WHERE id = 1; DELETE FROM tracks WHERE id = 2;",
        )
        .unwrap();
        assert_eq!(
            summary(&path, "r3"),
            vec![("A".to_owned(), CHUNK as usize + 3), ("C".to_owned(), 3)]
        );
    }

    #[test]
    fn a_paused_pass_resumes_where_it_stopped() {
        let (_dir, path, c) = catalog();
        add(&c, "A", CHUNK as usize + 1);
        let checks = std::cell::Cell::new(0);
        // Let the first chunk through, then pause.
        let pause = || {
            checks.set(checks.get() + 1);
            checks.get() > 1
        };
        assert!(with_current(&path, "r1", &pause, |_| ()).unwrap().is_none());
        let partial = with_cache(|slot| slot.as_ref().map(|paths| paths.entries.len()));
        assert_eq!(partial, Some(CHUNK as usize));
        assert_eq!(
            summary(&path, "r1"),
            vec![("A".to_owned(), CHUNK as usize + 1)]
        );
    }

    #[test]
    fn another_catalog_or_a_day_old_map_is_rebuilt() {
        let (_dir, path, c) = catalog();
        add(&c, "A", 2);
        assert_eq!(summary(&path, "r1"), vec![("A".to_owned(), 2)]);
        // A rename keeps the row and the revision; only a rebuild sees it.
        c.execute("UPDATE tracks SET album_id = 'Renamed'", [])
            .unwrap();
        assert_eq!(summary(&path, "r1"), vec![("A".to_owned(), 2)]);
        with_cache(|slot| {
            if let Some(paths) = slot.as_mut() {
                paths.rebuild_after = Duration::ZERO;
            }
        });
        assert_eq!(summary(&path, "r1"), vec![("Renamed".to_owned(), 2)]);

        let (_other_dir, other, other_c) = catalog();
        add(&other_c, "Z", 1);
        assert_eq!(summary(&other, "r1"), vec![("Z".to_owned(), 1)]);
    }
}
