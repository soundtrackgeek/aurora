use crate::{
    device_mode,
    state_store::{PendingLibraryFolderSync, StateStore, StoredQueueEntry},
    tag_model::{LoveState, TagSyncState, TagValues},
};
use rusqlite::{
    Connection, OpenFlags, OptionalExtension, Row, functions::FunctionFlags, named_params, params,
    params_from_iter, types::Value,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    path::{Component, Path, PathBuf},
    time::Duration,
};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

pub(crate) const COVER_ROOT: &str = r"C:\_code\music_backup_v5\AlbumCovers";

#[derive(Clone, Debug)]
pub(crate) struct CoverArchiveEntry {
    pub(crate) path: PathBuf,
    pub(crate) mime_type: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LibrarySummary {
    pub(crate) songs: i64,
    pub(crate) albums: i64,
    pub(crate) artists: i64,
    pub(crate) genres: i64,
    pub(crate) loved: i64,
    pub(crate) rated: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ArtistSummary {
    pub(crate) id: String,
    pub(crate) name: String,
    #[serde(default)]
    pub(crate) disambiguation: Option<String>,
    pub(crate) track_count: i64,
    pub(crate) album_count: i64,
    pub(crate) play_count: Option<i64>,
    pub(crate) last_played_at_ms: Option<i64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TrackSummary {
    pub(crate) id: String,
    pub(crate) track_key: String,
    pub(crate) album_id: Option<String>,
    pub(crate) title: String,
    pub(crate) artist: String,
    #[serde(default)]
    pub(crate) artist_id: Option<String>,
    pub(crate) display_artist: Option<String>,
    pub(crate) album: String,
    pub(crate) release_year: Option<i64>,
    pub(crate) original_year: Option<i64>,
    pub(crate) publisher: Option<String>,
    pub(crate) rating: Option<f64>,
    pub(crate) loved: bool,
    pub(crate) love_state: LoveState,
    pub(crate) tag_sync_state: Option<TagSyncState>,
    pub(crate) can_undo_tag_edit: bool,
    pub(crate) duration_seconds: Option<i64>,
    pub(crate) genre: Option<String>,
    /// Last.fm global scrobbles, not the user's own plays.
    pub(crate) play_count: Option<i64>,
    /// The user's registered Aurora plays; only set by the Songs explorer.
    #[serde(default)]
    pub(crate) registered_plays: Option<i64>,
    pub(crate) track_number: Option<u32>,
    pub(crate) track_total: Option<u32>,
    pub(crate) disc_number: Option<u32>,
    pub(crate) disc_total: Option<u32>,
    #[serde(skip)]
    pub(crate) directory: String,
    #[serde(skip)]
    pub(crate) filename: String,
    #[serde(skip)]
    pub(crate) catalog_import_run_id: i64,
}

impl TrackSummary {
    pub(crate) fn catalog_tag_values(&self) -> TagValues {
        TagValues {
            rating: self.rating,
            love_state: self.love_state,
            release_year: self.release_year.and_then(|year| i32::try_from(year).ok()),
        }
    }

    pub(crate) fn apply_tag_values(&mut self, values: &TagValues, pending_import: bool) {
        self.rating = values.rating;
        self.love_state = values.love_state;
        self.loved = values.love_state == LoveState::Loved;
        self.release_year = values.release_year.map(i64::from);
        self.tag_sync_state = pending_import.then_some(TagSyncState::PendingImport);
    }

    pub(crate) fn apply_inline_tag_projection(&mut self, updated: &Self) {
        self.rating = updated.rating;
        self.loved = updated.loved;
        self.love_state = updated.love_state;
        self.release_year = updated.release_year;
        self.tag_sync_state = updated.tag_sync_state;
        self.can_undo_tag_edit = updated.can_undo_tag_edit;
    }

    pub(crate) fn apply_tag_projection(&mut self, updated: &Self) {
        self.apply_inline_tag_projection(updated);
        self.title = updated.title.clone();
        self.artist = updated.artist.clone();
        self.display_artist = updated.display_artist.clone();
        self.album = updated.album.clone();
        self.original_year = updated.original_year;
        self.publisher = updated.publisher.clone();
        self.genre = updated.genre.clone();
        self.track_number = updated.track_number;
        self.track_total = updated.track_total;
        self.disc_number = updated.disc_number;
        self.disc_total = updated.disc_total;
    }
}

#[derive(Clone, Debug)]
pub(crate) struct ResolvedTrack {
    pub(crate) summary: TrackSummary,
    pub(crate) audio_path: PathBuf,
    pub(crate) catalog_values: TagValues,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TrackReference {
    pub(crate) id: String,
    pub(crate) track_key: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LibrarySnapshot {
    pub(crate) source_state: &'static str,
    pub(crate) source_label: &'static str,
    pub(crate) source_path: String,
    pub(crate) catalog_revision: String,
    pub(crate) summary: LibrarySummary,
    pub(crate) artists: Vec<ArtistSummary>,
    pub(crate) tracks: Vec<TrackSummary>,
}

pub(crate) fn default_catalog_path() -> Result<PathBuf, String> {
    crate::connections::native_catalog_path()
}

pub(crate) fn open_catalog(path: &Path) -> Result<Connection, String> {
    if !path.is_file() {
        return Err(format!("Music catalog was not found at {}", path.display()));
    }

    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY
        | OpenFlags::SQLITE_OPEN_URI
        | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let connection = Connection::open_with_flags(path, flags)
        .map_err(|error| format!("Could not open the music catalog read-only: {error}"))?;
    register_catalog_functions(&connection)?;
    crate::sonic::prepare_search(&connection, path)?;
    crate::sound_descriptors::prepare_search(
        &connection,
        crate::sound_descriptors::cache_path().as_deref(),
    )?;
    crate::disc_totals::prepare_search(&connection, crate::disc_totals::cache_path().as_deref())?;
    prepare_single_keys(&connection)?;
    prepare_score_credits(&connection)?;
    connection
        .busy_timeout(Duration::from_secs(2))
        .map_err(|error| format!("Could not configure the read-only catalog: {error}"))?;
    connection
        .pragma_update(None, "query_only", true)
        .map_err(|error| format!("Could not enforce read-only catalog access: {error}"))?;
    Ok(connection)
}

/// Exposes Music Library's confirmed singles as `temp.aurora_single_keys`. An
/// older catalog has no `track_singles` table, so the view is empty and the
/// `single:` search finds nothing instead of failing.
pub(crate) fn prepare_single_keys(connection: &Connection) -> Result<(), String> {
    let present: bool = connection
        .query_row(
            "SELECT EXISTS (SELECT 1 FROM main.sqlite_master WHERE type = 'table' AND name = 'track_singles')",
            [],
            |row| row.get(0),
        )
        .map_err(|error| format!("Could not inspect the singles table: {error}"))?;
    let source = if present {
        "SELECT artist_key, track_key FROM main.track_singles WHERE confidence = 'confirmed'"
    } else {
        "SELECT NULL AS artist_key, NULL AS track_key WHERE 0"
    };
    connection
        .execute_batch(&format!(
            "DROP VIEW IF EXISTS temp.aurora_single_keys; CREATE TEMP VIEW aurora_single_keys AS {source};"
        ))
        .map_err(|error| format!("Could not prepare the singles search: {error}"))
}

/// Exposes Music Library's TMDB score matches and credits as
/// `temp.aurora_score_matches` and `temp.aurora_score_credits`. An older
/// catalog has neither table, so the views are empty and credit searches or
/// groupings find nothing instead of failing.
pub(crate) fn prepare_score_credits(connection: &Connection) -> Result<(), String> {
    let present: bool = connection
        .query_row(
            "SELECT (SELECT COUNT(*) FROM main.sqlite_master WHERE type = 'table' AND name IN ('tmdb_score_matches', 'tmdb_score_credits')) = 2",
            [],
            |row| row.get(0),
        )
        .map_err(|error| format!("Could not inspect the score credits tables: {error}"))?;
    let (matches_source, credits_source) = if present {
        (
            "SELECT album_id, status, based_on_book FROM main.tmdb_score_matches",
            "SELECT c.id, c.album_id, c.person_name, c.role_group, c.job, c.billing_order \
             FROM main.tmdb_score_credits AS c \
             JOIN main.tmdb_score_matches AS m ON m.album_id = c.album_id \
             WHERE m.status = 'matched'",
        )
    } else {
        (
            "SELECT NULL AS album_id, NULL AS status, 0 AS based_on_book WHERE 0",
            "SELECT 0 AS id, NULL AS album_id, NULL AS person_name, NULL AS role_group, NULL AS job, 999 AS billing_order WHERE 0",
        )
    };
    connection
        .execute_batch(&format!(
            "DROP VIEW IF EXISTS temp.aurora_score_matches; \
             CREATE TEMP VIEW aurora_score_matches AS {matches_source}; \
             DROP VIEW IF EXISTS temp.aurora_score_credits; \
             CREATE TEMP VIEW aurora_score_credits AS {credits_source};"
        ))
        .map_err(|error| format!("Could not prepare the score credits search: {error}"))
}

/// Lowercase without accents, so `gunther` finds Günther and `tiesto` Tiësto,
/// like the catalog's full-text index already does for word searches.
pub(crate) fn search_fold(value: &str) -> String {
    if value.is_ascii() {
        return value.to_ascii_lowercase();
    }
    value
        .to_lowercase()
        .nfd()
        .filter(|character| !is_combining_mark(*character))
        .fold(
            String::with_capacity(value.len()),
            |mut folded, character| {
                match character {
                    'æ' => folded.push_str("ae"),
                    'œ' => folded.push_str("oe"),
                    'ß' => folded.push_str("ss"),
                    'þ' => folded.push_str("th"),
                    'ø' => folded.push('o'),
                    'ð' | 'đ' => folded.push('d'),
                    'ł' => folded.push('l'),
                    'ı' => folded.push('i'),
                    _ => folded.push(character),
                }
                folded
            },
        )
}

/// Whether `value` folds to `folded` (already passed through [`search_fold`]).
/// Exact searches compare every track, so ASCII values skip allocating.
fn search_fold_eq(value: &str, folded: &str) -> bool {
    if value.is_ascii() {
        value.eq_ignore_ascii_case(folded)
    } else {
        search_fold(value) == folded
    }
}

/// Whether every whitespace-separated folded word in `folded_words` is a prefix
/// of at least one alphanumeric word in `value`, ignoring case and accents.
fn search_fold_prefix(value: &str, folded_words: &str) -> bool {
    if value.is_ascii() {
        return folded_words.split_whitespace().all(|needle| {
            value
                .split(|character: char| !character.is_ascii_alphanumeric())
                .filter(|word| !word.is_empty())
                .any(|word| {
                    word.len() >= needle.len()
                        && word.as_bytes()[..needle.len()].eq_ignore_ascii_case(needle.as_bytes())
                })
        });
    }
    let folded_value = search_fold(value);
    folded_words.split_whitespace().all(|needle| {
        folded_value
            .split(|character: char| !character.is_alphanumeric())
            .filter(|word| !word.is_empty())
            .any(|word| word.starts_with(needle))
    })
}

fn folded_search_words(value: &str) -> String {
    search_fold(value)
        .split(|character: char| !character.is_alphanumeric())
        .filter(|term| !term.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

pub(crate) fn register_catalog_functions(connection: &Connection) -> Result<(), String> {
    connection
        .create_scalar_function(
            "unicode_lower",
            1,
            FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC,
            |context| context.get::<String>(0).map(|value| value.to_lowercase()),
        )
        .map_err(|error| format!("Could not configure Unicode catalog matching: {error}"))?;
    connection
        .create_scalar_function(
            "search_fold",
            1,
            FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC,
            |context| {
                Ok(context
                    .get::<Option<String>>(0)?
                    .map(|value| search_fold(&value)))
            },
        )
        .map_err(|error| format!("Could not configure accent-free catalog matching: {error}"))?;
    connection
        .create_scalar_function(
            "search_fold_eq",
            2,
            FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC,
            |context| {
                let text = |index| match context.get_raw(index) {
                    rusqlite::types::ValueRef::Text(bytes) => std::str::from_utf8(bytes).ok(),
                    _ => None,
                };
                Ok(match (text(0), text(1)) {
                    (Some(value), Some(folded)) => search_fold_eq(value, folded),
                    _ => false,
                })
            },
        )
        .map_err(|error| format!("Could not configure accent-free catalog matching: {error}"))?;
    connection
        .create_scalar_function(
            "search_fold_prefix",
            2,
            FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC,
            |context| {
                let text = |index| match context.get_raw(index) {
                    rusqlite::types::ValueRef::Text(bytes) => std::str::from_utf8(bytes).ok(),
                    _ => None,
                };
                Ok(match (text(0), text(1)) {
                    (Some(value), Some(folded_words)) => search_fold_prefix(value, folded_words),
                    _ => false,
                })
            },
        )
        .map_err(|error| format!("Could not configure accent-free catalog matching: {error}"))?;
    connection
        .create_scalar_function(
            "aurora_file_missing",
            2,
            FunctionFlags::SQLITE_UTF8,
            |context| {
                let directory = context.get::<String>(0)?;
                let filename = context.get::<String>(1)?;
                let filename_path = Path::new(&filename);
                if filename_path.components().count() != 1
                    || filename_path.extension().is_none_or(|extension| {
                        !extension.to_string_lossy().eq_ignore_ascii_case("mp3")
                    })
                {
                    return Ok(0_i64);
                }
                Ok(i64::from(crate::file_observations::confirmed_missing(
                    &directory, &filename,
                )))
            },
        )
        .map_err(|error| format!("Could not configure live catalog file checks: {error}"))?;
    crate::library_naming::register(connection)?;
    crate::hot_100::register(connection)?;
    crate::vibe::register(connection)
}

pub(crate) fn attach_aurora_state(
    connection: &Connection,
    store: &StateStore,
) -> Result<(), String> {
    connection
        .execute(
            "ATTACH DATABASE ?1 AS aurora_state",
            [store.path().to_string_lossy().as_ref()],
        )
        .map_err(|error| format!("Could not attach Aurora's live catalog state: {error}"))?;
    crate::file_observations::refresh(connection, store, None)?;
    project_live_album_ratings(connection, false)?;
    crate::live_genres::prepare_cached(connection)
}

pub(crate) fn attach_local_aurora_state(
    connection: &Connection,
    store: &StateStore,
) -> Result<(), String> {
    connection
        .execute(
            "ATTACH DATABASE ?1 AS aurora_state",
            [store.path().to_string_lossy().as_ref()],
        )
        .map_err(|error| format!("Could not attach local search edits: {error}"))?;
    // Saved rating deltas are local. File-based deletions and genres are reconciled
    // by the background search, never while showing the first results.
    crate::file_observations::load(connection, store)?;
    project_live_album_ratings(connection, false)?;
    crate::live_genres::prepare_cached(connection)
}

#[cfg(test)]
pub(crate) fn refresh_live_album_rating_projection(connection: &Connection) -> Result<(), String> {
    project_live_album_ratings(connection, true)
}

fn live_album_rating_projection_sql(refresh_files: bool) -> String {
    let missing_file = if refresh_files {
        "aurora_file_missing(track.file_path, track.filename) = 1"
    } else {
        "track.id IN (SELECT track_id FROM temp.aurora_verified_files WHERE missing=1)"
    };
    let deletion_join = if refresh_files {
        "JOIN aurora_state.pending_library_folder_sync AS pending ON track.file_path = pending.directory AND (pending.filename IS NULL OR track.filename = pending.filename)"
    } else {
        ""
    };
    format!(
        r#"
            DROP TABLE IF EXISTS temp.aurora_live_album_rating_state;
            CREATE TEMP TABLE aurora_live_album_rating_state (
              album_id TEXT PRIMARY KEY,
              total_tracks INTEGER NOT NULL,
              rated_tracks INTEGER NOT NULL
            ) WITHOUT ROWID;
            INSERT INTO aurora_live_album_rating_state(album_id, total_tracks, rated_tracks)
            WITH affected(album_id) AS (
              SELECT DISTINCT track.album_id
              FROM aurora_state.tag_overlays AS overlay
              CROSS JOIN tracks AS track
                ON track.file_path = overlay.directory
               AND track.filename = overlay.filename
              UNION
              SELECT DISTINCT track.album_id
              FROM tracks AS track
              {deletion_join}
              WHERE {missing_file}
            ),
            overlay_delta(album_id, rated_delta) AS (
              SELECT track.album_id,
                     SUM(
                       CASE WHEN overlay.rating IS NOT NULL THEN 1 ELSE 0 END
                       - CASE WHEN overlay.catalog_rating IS NOT NULL THEN 1 ELSE 0 END
                     )
              FROM aurora_state.tag_overlays AS overlay
              CROSS JOIN tracks AS track
                ON track.file_path = overlay.directory
               AND track.filename = overlay.filename
              GROUP BY track.album_id
            ),
            deleted(album_id, total_deleted, rated_deleted) AS (
              SELECT track.album_id,
                     COUNT(*),
                     SUM(CASE
                       WHEN overlay.track_key IS NOT NULL
                         THEN CASE WHEN overlay.rating IS NOT NULL THEN 1 ELSE 0 END
                       ELSE CASE WHEN track.normalized_rating IS NOT NULL THEN 1 ELSE 0 END
                     END)
              FROM tracks AS track
              {deletion_join}
              LEFT JOIN aurora_state.tag_overlays AS overlay
                ON track.file_path = overlay.directory
               AND track.filename = overlay.filename
              WHERE {missing_file}
              GROUP BY track.album_id
            )
            SELECT album.id,
                   MAX(0, album.total_tracks - COALESCE(deleted.total_deleted, 0)),
                   MAX(0, album.rated_tracks
                     + COALESCE(overlay_delta.rated_delta, 0)
                     - COALESCE(deleted.rated_deleted, 0))
            -- The small changed-album set must drive indexed catalog lookups.
            FROM affected
            CROSS JOIN albums AS album ON affected.album_id = album.id
            LEFT JOIN overlay_delta ON overlay_delta.album_id = album.id
            LEFT JOIN deleted ON deleted.album_id = album.id;

            DROP TABLE IF EXISTS temp.aurora_live_album_metrics;
            CREATE TEMP TABLE aurora_live_album_metrics AS
            WITH remaining AS (
              SELECT track.album_id,
                     CASE WHEN overlay.track_key IS NOT NULL THEN overlay.rating * 20.0
                          ELSE {track_rating} END AS rating,
                     CASE WHEN overlay.track_key IS NOT NULL THEN overlay.love_state = 'loved'
                          ELSE COALESCE(track.love = 'L', 0) END AS loved,
                     MAX(0, COALESCE(track.time_seconds, 0)) AS seconds
              -- Unanalyzed temporary tables otherwise encourage a full track scan.
              FROM temp.aurora_live_album_rating_state affected
              CROSS JOIN tracks track ON track.album_id = affected.album_id
              LEFT JOIN aurora_state.tag_overlays overlay
                ON track.file_path = overlay.directory AND track.filename = overlay.filename
              WHERE NOT ({missing_file})
            ), metrics AS (
              SELECT affected.album_id,
                     COUNT(remaining.album_id) AS total_tracks,
                     AVG(CASE WHEN remaining.rating > 0 THEN remaining.rating END) AS rating,
                     COALESCE(SUM(remaining.loved), 0) AS loved_tracks,
                     COALESCE(SUM(remaining.seconds), 0) AS total_seconds,
                     COALESCE(SUM(CASE WHEN remaining.rating = 100 THEN remaining.seconds ELSE 0 END), 0) AS five_star_seconds
              FROM temp.aurora_live_album_rating_state affected
              LEFT JOIN remaining ON remaining.album_id = affected.album_id
              GROUP BY affected.album_id
            )
            SELECT album_id, rating, loved_tracks, total_seconds,
                   ((rating * 0.5 + CASE WHEN total_seconds > 0 THEN five_star_seconds * 100.0 / total_seconds ELSE 0 END
                     + five_star_seconds / 60.0 * 0.3) / 10.0)
                     + CASE WHEN total_tracks > 0 THEN (loved_tracks * 1.0 / total_tracks) * LN(1.0 + loved_tracks) * 30.0 ELSE 0 END AS album_score
            FROM metrics;
            CREATE UNIQUE INDEX temp.aurora_live_album_metrics_id ON aurora_live_album_metrics(album_id);
            "#,
        track_rating = crate::ratings::TRACK_RATING_SQL,
    )
}

fn register_ln_function(connection: &Connection) -> Result<(), String> {
    connection
        .create_scalar_function(
            "LN",
            1,
            rusqlite::functions::FunctionFlags::SQLITE_UTF8
                | rusqlite::functions::FunctionFlags::SQLITE_DETERMINISTIC,
            |ctx| Ok(ctx.get::<f64>(0)?.ln()),
        )
        .map_err(|error| {
            format!("Could not register LN function for album score projection: {error}")
        })
}

pub(crate) fn project_live_album_ratings(
    connection: &Connection,
    refresh_files: bool,
) -> Result<(), String> {
    let query_only = connection
        .pragma_query_value(None, "query_only", |row| row.get::<_, bool>(0))
        .map_err(|error| format!("Could not inspect the catalog read-only guard: {error}"))?;
    if query_only {
        connection
            .pragma_update(None, "query_only", false)
            .map_err(|error| {
                format!("Could not prepare Aurora's temporary album projection: {error}")
            })?;
    }
    register_ln_function(connection)?;
    let projection = connection
        .execute_batch(crate::live_genres::SCHEMA)
        .and_then(|()| connection.execute_batch(&live_album_rating_projection_sql(refresh_files)));
    let restore = query_only.then(|| connection.pragma_update(None, "query_only", true));
    if let Some(Err(error)) = restore {
        return Err(format!(
            "Could not restore the catalog read-only guard after projecting live album ratings: {error}"
        ));
    }
    projection.map_err(|error| format!("Could not project Aurora's live album ratings: {error}"))
}

fn completed_import_revision_for_connection(connection: &Connection) -> Result<String, String> {
    let (completed_count, maximum_id, latest_completion): (i64, i64, String) = connection
        .query_row(
            r#"
            WITH completed AS (
              SELECT id, started_at, completed_at
              FROM import_runs
              WHERE status = 'completed'
            )
            SELECT COUNT(*),
                   COALESCE(MAX(id), 0),
                   COALESCE(MAX(COALESCE(completed_at, started_at)), '')
            FROM completed
            "#,
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .map_err(|error| format!("Could not identify the current library import: {error}"))?;
    let artist_revision: Option<i64> = connection
        .query_row(
            "SELECT revision FROM artist_identity_revision WHERE singleton=1",
            [],
            |row| row.get(0),
        )
        .optional()
        .unwrap_or(None);
    Ok(match artist_revision {
        Some(revision) => {
            format!("{completed_count}:{maximum_id}:{latest_completion}:artists:{revision}")
        }
        None => format!("{completed_count}:{maximum_id}:{latest_completion}"),
    })
}

pub(crate) fn completed_import_revision() -> Result<String, String> {
    let connection = open_catalog_for_lookup(&default_catalog_path()?)?;
    completed_import_revision_for_connection(&connection)
}

/// Identifies the latest completed import that changed track or album membership
/// (additions or removals). Metadata-only tag syncs and in-place renames leave
/// this revision unchanged, so caches keyed on album membership do not rebuild
/// on every tag edit.
pub(crate) fn structural_import_revision_for_connection(
    connection: &Connection,
) -> Result<String, String> {
    let query = connection.query_row(
        r#"
        WITH structural AS (
          SELECT id, started_at, completed_at
          FROM import_runs
          WHERE status = 'completed'
            AND (
              COALESCE(added_tracks, 0) != 0
              OR COALESCE(removed_tracks, 0) != 0
              OR COALESCE(added_albums, 0) != 0
              OR COALESCE(removed_albums, 0) != 0
            )
        )
        SELECT COUNT(*),
               COALESCE(MAX(id), 0),
               COALESCE(MAX(COALESCE(completed_at, started_at)), '')
        FROM structural
        "#,
        [],
        |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, String>(2)?,
            ))
        },
    );
    match query {
        Ok((completed_count, maximum_id, latest_completion)) => Ok(format!(
            "s:{completed_count}:{maximum_id}:{latest_completion}"
        )),
        Err(error) if error.to_string().contains("no such column") => {
            completed_import_revision_for_connection(connection)
        }
        Err(error) => Err(format!(
            "Could not identify the current structural library import: {error}"
        )),
    }
}

pub(crate) fn structural_import_revision() -> Result<String, String> {
    let connection = open_catalog_for_lookup(&default_catalog_path()?)?;
    structural_import_revision_for_connection(&connection)
}

/// The catalog's current revision, plus whether every import completed since
/// `previous` was one of Aurora's own tag syncs. The UI already shows those
/// edits, so it can adopt the new revision without reloading the library.
pub(crate) fn completed_import_revision_since(
    previous: Option<&str>,
) -> Result<(String, bool), String> {
    let connection = open_catalog_for_lookup(&default_catalog_path()?)?;
    let current = completed_import_revision_for_connection(&connection)?;
    let own_only = match previous {
        Some(previous) if previous != current => {
            revision_change_is_own_tag_sync(&connection, previous, &current)?
        }
        _ => false,
    };
    Ok((current, own_only))
}

struct ParsedRevision<'a> {
    completed_count: i64,
    maximum_id: i64,
    artists: Option<&'a str>,
}

/// Revisions look like `count:max_id:latest_completion[:artists:revision]`;
/// the completion timestamp itself contains colons.
fn parse_revision(revision: &str) -> Option<ParsedRevision<'_>> {
    let mut parts = revision.splitn(3, ':');
    let completed_count = parts.next()?.parse().ok()?;
    let maximum_id = parts.next()?.parse().ok()?;
    let rest = parts.next()?;
    let artists = rest.rsplit_once(":artists:").map(|(_, artists)| artists);
    Some(ParsedRevision {
        completed_count,
        maximum_id,
        artists,
    })
}

fn revision_change_is_own_tag_sync(
    connection: &Connection,
    previous: &str,
    current: &str,
) -> Result<bool, String> {
    let (Some(before), Some(after)) = (parse_revision(previous), parse_revision(current)) else {
        return Ok(false);
    };
    let added = after.completed_count - before.completed_count;
    if before.artists != after.artists || added <= 0 || after.maximum_id <= before.maximum_id {
        return Ok(false);
    }
    let mut statement = connection
        .prepare(
            "SELECT id FROM import_runs WHERE status = 'completed' AND id > ?1 AND id <= ?2 ORDER BY id",
        )
        .map_err(|error| format!("Could not inspect recent library imports: {error}"))?;
    let new_runs = statement
        .query_map(params![before.maximum_id, after.maximum_id], |row| {
            row.get::<_, i64>(0)
        })
        .map_err(|error| format!("Could not inspect recent library imports: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Could not inspect recent library imports: {error}"))?;
    // A late-completing older run would raise the count without a new id.
    Ok(new_runs.len() as i64 == added && crate::own_catalog_imports::contains_all(&new_runs))
}

/// A plain read-only connection for small lookups. Unlike `open_catalog`, it
/// skips the search setup (attached analysis database, temporary views), which
/// costs several milliseconds per connection on a large catalog.
pub(crate) fn open_catalog_for_lookup(path: &Path) -> Result<Connection, String> {
    if !path.is_file() {
        return Err(format!("Music catalog was not found at {}", path.display()));
    }
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY
        | OpenFlags::SQLITE_OPEN_URI
        | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let connection = Connection::open_with_flags(path, flags)
        .map_err(|error| format!("Could not open the music catalog read-only: {error}"))?;
    connection
        .busy_timeout(Duration::from_secs(2))
        .map_err(|error| format!("Could not configure the read-only catalog: {error}"))?;
    connection
        .pragma_update(None, "query_only", true)
        .map_err(|error| format!("Could not enforce read-only catalog access: {error}"))?;
    Ok(connection)
}

pub(crate) fn map_track_row(row: &Row<'_>) -> rusqlite::Result<TrackSummary> {
    let rating: Option<i64> = row.get(5)?;
    let love: Option<String> = row.get(6)?;
    let id: i64 = row.get(0)?;
    let directory: String = row.get(11)?;
    let filename: String = row.get(12)?;
    let love_state = LoveState::from_catalog(love.as_deref());
    Ok(TrackSummary {
        artist_id: None,
        id: id.to_string(),
        track_key: normalize_track_key(&directory, &filename),
        title: row
            .get::<_, Option<String>>(1)?
            .unwrap_or_else(|| "Untitled".to_owned()),
        artist: row
            .get::<_, Option<String>>(2)?
            .unwrap_or_else(|| "Unknown Artist".to_owned()),
        display_artist: match row.as_ref().column_index("display_artist") {
            Ok(index) => row.get(index)?,
            Err(_) => None,
        },
        album: row
            .get::<_, Option<String>>(3)?
            .unwrap_or_else(|| "Unknown Album".to_owned()),
        release_year: row.get(4)?,
        original_year: match row.as_ref().column_index("original_year") {
            Ok(index) => row.get(index)?,
            Err(_) => None,
        },
        publisher: match row.as_ref().column_index("publisher") {
            Ok(index) => row.get(index)?,
            Err(_) => None,
        },
        rating: rating.map(|value| value as f64 / 20.0),
        loved: love_state == LoveState::Loved,
        love_state,
        tag_sync_state: None,
        can_undo_tag_edit: false,
        duration_seconds: row.get(7)?,
        genre: row.get(8)?,
        play_count: row.get(9)?,
        registered_plays: match row.as_ref().column_index("registered_plays") {
            Ok(index) => row.get(index)?,
            Err(_) => None,
        },
        track_number: optional_u32(row, "track_number")?,
        track_total: optional_u32(row, "track_total")?,
        disc_number: optional_u32(row, "disc_number")?,
        disc_total: optional_u32(row, "disc_total")?,
        album_id: row.get(10)?,
        directory,
        filename,
        catalog_import_run_id: row.get(13)?,
    })
}

fn optional_u32(row: &Row<'_>, name: &str) -> rusqlite::Result<Option<u32>> {
    let Ok(index) = row.as_ref().column_index(name) else {
        return Ok(None);
    };
    row.get::<_, Option<i64>>(index)?
        .map(u32::try_from)
        .transpose()
        .map_err(|error| {
            rusqlite::Error::FromSqlConversionFailure(
                index,
                rusqlite::types::Type::Integer,
                Box::new(error),
            )
        })
}

pub(crate) fn normalize_track_key(directory: &str, filename: &str) -> String {
    let directory = directory.trim().replace('/', "\\");
    let directory = directory.strip_prefix("\\\\?\\").unwrap_or(&directory);
    format!("{}\\{}", directory.trim_end_matches('\\'), filename.trim()).to_lowercase()
}

pub(crate) fn apply_overlays(
    tracks: &mut [TrackSummary],
    store: Option<&StateStore>,
) -> Result<(), String> {
    let Some(store) = store else {
        return Ok(());
    };
    crate::live_genres::apply(tracks, store)?;
    apply_saved_overlays(tracks, store)
}

// Local album previews must never probe music files on a mounted share.
pub(crate) fn apply_saved_overlays(
    tracks: &mut [TrackSummary],
    store: &StateStore,
) -> Result<(), String> {
    let keys = tracks
        .iter()
        .map(|track| track.track_key.clone())
        .collect::<Vec<_>>();
    let overlays = store
        .overlays_for_keys(&keys)?
        .into_iter()
        .map(|overlay| (overlay.track_key.clone(), overlay))
        .collect::<HashMap<_, _>>();
    let undoable = store.undoable_keys(&keys)?;
    for track in tracks {
        let catalog_values = track.catalog_tag_values();
        track.can_undo_tag_edit = undoable.contains(&track.track_key);
        if let Some(overlay) = overlays.get(&track.track_key) {
            let values = if store.reconcile_overlay_if_current(
                overlay,
                &catalog_values,
                track.catalog_import_run_id,
            )? {
                overlay.values.clone()
            } else {
                store
                    .overlays_for_keys(std::slice::from_ref(&track.track_key))?
                    .into_iter()
                    .next()
                    .map(|current| current.values)
                    .unwrap_or_else(|| catalog_values.clone())
            };
            if values != catalog_values {
                track.apply_tag_values(&values, true);
            }
        }
    }
    Ok(())
}

fn reconcile_all_overlays(
    connection: &Connection,
    store: &StateStore,
) -> Result<(i64, i64), String> {
    let mut statement = connection
        .prepare_cached(
            r#"
            SELECT COALESCE(normalized_rating, CASE trim(rating_raw)
                     WHEN '0.5' THEN 10 WHEN '1' THEN 20 WHEN '1.0' THEN 20
                     WHEN '1.5' THEN 30 WHEN '2' THEN 40 WHEN '2.0' THEN 40
                     WHEN '2.5' THEN 50 WHEN '3' THEN 60 WHEN '3.0' THEN 60
                     WHEN '3.5' THEN 70 WHEN '4' THEN 80 WHEN '4.0' THEN 80
                     WHEN '4.5' THEN 90 WHEN '5' THEN 100 WHEN '5.0' THEN 100 END),
                   love, release_year, import_run_id
            FROM tracks WHERE file_path = ?1 AND filename = ?2
            "#,
        )
        .map_err(|error| format!("Could not prepare tag-overlay reconciliation: {error}"))?;
    let mut loved_delta = 0;
    let mut rated_delta = 0;
    for overlay in store.all_overlays()? {
        let catalog = statement
            .query_row(params![overlay.directory, overlay.filename], |row| {
                let rating: Option<i64> = row.get(0)?;
                let love: Option<String> = row.get(1)?;
                Ok((
                    TagValues {
                        rating: rating.map(|value| value as f64 / 20.0),
                        love_state: LoveState::from_catalog(love.as_deref()),
                        release_year: row.get(2)?,
                    },
                    row.get::<_, i64>(3)?,
                ))
            })
            .optional()
            .map_err(|error| format!("Could not reconcile a pending MP3 edit: {error}"))?;
        if let Some((catalog_values, import_run_id)) = catalog {
            let values =
                if store.reconcile_overlay_if_current(&overlay, &catalog_values, import_run_id)? {
                    overlay.values
                } else {
                    store
                        .overlays_for_keys(std::slice::from_ref(&overlay.track_key))?
                        .into_iter()
                        .next()
                        .map(|current| current.values)
                        .unwrap_or_else(|| catalog_values.clone())
                };
            loved_delta += (values.love_state == LoveState::Loved) as i64
                - (catalog_values.love_state == LoveState::Loved) as i64;
            rated_delta += values.rating.is_some() as i64 - catalog_values.rating.is_some() as i64;
        }
    }
    Ok((loved_delta, rated_delta))
}

/// Library totals that change only when the catalog's contents do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CatalogTotals {
    songs: i64,
    albums: i64,
    artists: i64,
    genres: i64,
}

struct CachedCatalogTotals {
    source_path: String,
    revision: String,
    computed: std::time::Instant,
    totals: CatalogTotals,
}

/// A safety net for catalog writes that do not complete an import run.
const CATALOG_TOTALS_MAX_AGE: Duration = Duration::from_secs(10 * 60);

#[cfg(not(test))]
fn with_catalog_totals_cache<R>(
    use_cache: impl FnOnce(&mut Option<CachedCatalogTotals>) -> R,
) -> R {
    static CACHE: std::sync::Mutex<Option<CachedCatalogTotals>> = std::sync::Mutex::new(None);
    use_cache(
        &mut CACHE
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()),
    )
}

// Tests share fixture names and revisions, so each test thread keeps its own cache.
#[cfg(test)]
fn with_catalog_totals_cache<R>(
    use_cache: impl FnOnce(&mut Option<CachedCatalogTotals>) -> R,
) -> R {
    thread_local! {
        static CACHE: std::cell::RefCell<Option<CachedCatalogTotals>> =
            const { std::cell::RefCell::new(None) };
    }
    CACHE.with(|cache| use_cache(&mut cache.borrow_mut()))
}

/// Counting every track and every distinct album artist reads about 1.1 million index
/// entries and 75,000 albums: seconds on a cold or busy disk, during which the read holds a
/// catalog snapshot that blocks Music Library's checkpoint. The totals are therefore reused
/// until the completed-import revision (which also covers artist identity changes) moves on.
fn cached_catalog_totals(
    connection: &Connection,
    source_path: &str,
    revision: &str,
) -> Result<CatalogTotals, String> {
    let cached = with_catalog_totals_cache(|cache| {
        cache
            .as_ref()
            .filter(|cached| {
                cached.source_path == source_path
                    && cached.revision == revision
                    && cached.computed.elapsed() < CATALOG_TOTALS_MAX_AGE
            })
            .map(|cached| cached.totals)
    });
    if let Some(totals) = cached {
        return Ok(totals);
    }
    // Computed without holding the cache lock, so other snapshots are not blocked meanwhile.
    let totals = query_catalog_totals(connection)?;
    with_catalog_totals_cache(|cache| {
        *cache = Some(CachedCatalogTotals {
            source_path: source_path.to_owned(),
            revision: revision.to_owned(),
            computed: std::time::Instant::now(),
            totals,
        });
    });
    Ok(totals)
}

fn query_catalog_totals(connection: &Connection) -> Result<CatalogTotals, String> {
    let artist_key = crate::artist_identity::reference_sql(connection, "album_artist_display");
    connection
        .query_row(
            &format!(
                r#"
            SELECT
              (SELECT COUNT(*) FROM tracks),
              (SELECT COUNT(*) FROM albums),
              (SELECT COUNT(DISTINCT {artist_key}) FROM albums),
              (SELECT COUNT(DISTINCT COALESCE(NULLIF(TRIM(canonical_genre), ''), 'unknown')) FROM albums)
            "#
            ),
            [],
            |row| {
                Ok(CatalogTotals {
                    songs: row.get(0)?,
                    albums: row.get(1)?,
                    artists: row.get(2)?,
                    genres: row.get(3)?,
                })
            },
        )
        .map_err(|error| format!("Could not read the library overview: {error}"))
}

pub(crate) fn query_snapshot(
    connection: &Connection,
    source_path: String,
    store: Option<&StateStore>,
) -> Result<LibrarySnapshot, String> {
    let transaction = connection
        .unchecked_transaction()
        .map_err(|error| format!("Could not start a consistent catalog snapshot: {error}"))?;
    let connection = &*transaction;
    let catalog_revision = completed_import_revision_for_connection(connection)?;
    let overlay_summary_deltas = store
        .map(|store| reconcile_all_overlays(connection, store))
        .transpose()?
        .unwrap_or_default();
    let totals = cached_catalog_totals(connection, &source_path, &catalog_revision)?;
    // Loved and rated change with every rating edit and use their own indexes, so they
    // are always read live.
    let (loved, rated) = connection
        .query_row(
            "SELECT (SELECT COUNT(*) FROM tracks WHERE love = 'L'),
                    (SELECT COUNT(*) FROM tracks WHERE normalized_rating IS NOT NULL)",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .map_err(|error| format!("Could not read the library overview: {error}"))?;
    let mut summary = LibrarySummary {
        songs: totals.songs,
        albums: totals.albums,
        artists: totals.artists,
        genres: totals.genres,
        loved,
        rated,
    };

    let artist_reference =
        crate::artist_identity::reference_sql(connection, "album_artist_display");
    let artist_description =
        crate::artist_identity::description_sql(connection, "artist_rollup.artist_id");
    let mut artist_statement = connection
        .prepare_cached(
            &format!(r#"
            WITH artist_rollup AS (
              SELECT
                COALESCE(NULLIF(TRIM(album_artist_display), ''), 'Unknown Artist') AS display_name,
                SUM(total_tracks) AS track_count,
                COUNT(*) AS album_count, {artist_reference} AS artist_id
              FROM albums
              WHERE NULLIF(TRIM(album_artist_display), '') IS NOT NULL
                AND album_artist_display <> 'Various Artists'
              GROUP BY {artist_reference} COLLATE NOCASE
            )
            SELECT display_name, CAST(track_count AS INTEGER), album_count, artist_id, {artist_description}
            FROM artist_rollup
            ORDER BY track_count DESC, display_name COLLATE NOCASE
            LIMIT 8
            "#),
        )
        .map_err(|error| format!("Could not prepare the artist universe: {error}"))?;
    let artists = artist_statement
        .query_map([], |row| {
            let name: String = row.get(0)?;
            Ok(ArtistSummary {
                disambiguation: row.get(4)?,
                id: row.get(3)?,
                name,
                track_count: row.get(1)?,
                album_count: row.get(2)?,
                play_count: None,
                last_played_at_ms: None,
            })
        })
        .map_err(|error| format!("Could not read the artist universe: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Could not decode the artist universe: {error}"))?;

    let tracks = query_tracks(
        connection,
        r#"
        WITH page AS MATERIALIZED (
          SELECT id, title, album_artist_display, display_artist, album, release_year,
                 year, publisher,
                 COALESCE(normalized_rating, CASE trim(rating_raw)
                   WHEN '0.5' THEN 10 WHEN '1' THEN 20 WHEN '1.0' THEN 20
                   WHEN '1.5' THEN 30 WHEN '2' THEN 40 WHEN '2.0' THEN 40
                   WHEN '2.5' THEN 50 WHEN '3' THEN 60 WHEN '3.0' THEN 60
                   WHEN '3.5' THEN 70 WHEN '4' THEN 80 WHEN '4.0' THEN 80
                   WHEN '4.5' THEN 90 WHEN '5' THEN 100 WHEN '5.0' THEN 100 END) AS rating_value,
                 love, time_seconds, canonical_genre, album_id,
                 file_path, filename, import_run_id
          FROM tracks
          WHERE normalized_rating = 100
          ORDER BY id DESC
          LIMIT 50
        )
        SELECT p.id, p.title, p.album_artist_display, p.album, p.release_year,
               p.rating_value, p.love, p.time_seconds, p.canonical_genre,
               l.play_count, p.album_id, p.file_path, p.filename, p.import_run_id,
               p.display_artist AS display_artist, p.year AS original_year,
               p.publisher AS publisher
        FROM page AS p
        LEFT JOIN lastfm_track_popularity AS l
          ON l.artist_key = lower(trim(p.album_artist_display))
         AND l.track_key = lower(trim(p.title))
        ORDER BY p.id DESC
        "#,
        [],
        "first track page",
        store,
    )?;

    if store.is_some() {
        let (loved_delta, rated_delta) = overlay_summary_deltas;
        summary.loved = (summary.loved + loved_delta).max(0);
        summary.rated = (summary.rated + rated_delta).max(0);
    }

    let snapshot = LibrarySnapshot {
        source_state: "connected",
        source_label: "Live catalog · file-tag overlay",
        source_path,
        catalog_revision,
        summary,
        artists,
        tracks,
    };
    drop(artist_statement);
    transaction
        .commit()
        .map_err(|error| format!("Could not finish the consistent catalog snapshot: {error}"))?;
    Ok(snapshot)
}

pub(crate) fn query_tracks<P: rusqlite::Params>(
    connection: &Connection,
    sql: &str,
    params: P,
    label: &str,
    store: Option<&StateStore>,
) -> Result<Vec<TrackSummary>, String> {
    let sql = crate::artist_identity::project_sql(connection, sql);
    let mut statement = connection
        .prepare(&sql)
        .map_err(|error| format!("Could not prepare the {label}: {error}"))?;
    let mut tracks = statement
        .query_map(params, map_track_row)
        .map_err(|error| format!("Could not read the {label}: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Could not decode the {label}: {error}"))?;
    apply_overlays(&mut tracks, store)?;
    crate::artist_identity::attach_tracks(connection, &mut tracks)?;
    Ok(tracks)
}

pub(crate) fn load_default_snapshot(store: &StateStore) -> Result<LibrarySnapshot, String> {
    let path = default_catalog_path()?;
    let connection = open_catalog(&path)?;
    query_snapshot(
        &connection,
        path.to_string_lossy().into_owned(),
        Some(store),
    )
}

pub(crate) fn load_artist_tracks(
    artist: String,
    store: &StateStore,
) -> Result<Vec<TrackSummary>, String> {
    if artist.trim().is_empty() || artist.chars().count() > 256 {
        return Err("Artist selection is invalid.".to_owned());
    }
    let path = default_catalog_path()?;
    let connection = open_catalog(&path)?;
    let (artist, _, _) = crate::artist_identity::resolve(&connection, &artist)?;
    let artist_key = crate::artist_identity::key_sql(&connection, "album_artist_display");
    query_tracks(
        &connection,
        &format!(
            r#"
        WITH page AS MATERIALIZED (
          SELECT id, title, album_artist_display, display_artist, album, release_year,
                 year, publisher,
                 COALESCE(normalized_rating, CASE trim(rating_raw)
                   WHEN '0.5' THEN 10 WHEN '1' THEN 20 WHEN '1.0' THEN 20
                   WHEN '1.5' THEN 30 WHEN '2' THEN 40 WHEN '2.0' THEN 40
                   WHEN '2.5' THEN 50 WHEN '3' THEN 60 WHEN '3.0' THEN 60
                   WHEN '3.5' THEN 70 WHEN '4' THEN 80 WHEN '4.0' THEN 80
                   WHEN '4.5' THEN 90 WHEN '5' THEN 100 WHEN '5.0' THEN 100 END) AS rating_value,
                 love, time_seconds, canonical_genre, album_id,
                 file_path, filename, import_run_id
          FROM tracks
          WHERE {artist_key} = :artist COLLATE NOCASE
          ORDER BY rating_value DESC, title COLLATE NOCASE ASC, id ASC
          LIMIT 50
        )
        SELECT p.id, p.title, p.album_artist_display, p.album, p.release_year,
               p.rating_value, p.love, p.time_seconds, p.canonical_genre,
               l.play_count, p.album_id, p.file_path, p.filename, p.import_run_id,
               p.display_artist AS display_artist, p.year AS original_year,
               p.publisher AS publisher
        FROM page AS p
        LEFT JOIN lastfm_track_popularity AS l
          ON l.artist_key = lower(trim(p.album_artist_display))
         AND l.track_key = lower(trim(p.title))
        ORDER BY p.rating_value DESC, p.title COLLATE NOCASE ASC, p.id ASC
        "#
        ),
        named_params! { ":artist": artist },
        "artist track page",
        Some(store),
    )
}

const MAX_FTS_SEARCH_TERMS: usize = 32;
const MAX_SEARCH_ALTERNATIVES: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq)]
enum ExtendedSearchField {
    Dissolved,
    Founded,
    Dead,
    Born,
    Minutes,
    AlbumRating,
    /// `rank:` is the Rank on the album card, provisional or final, and
    /// `frank:` only a final one (see `album_rank`); on Songs, the containing
    /// album's.
    Rank,
    FinalRank,
    /// `arank:` is the circled artist Rank on the album cover, provisional or
    /// final, and `afrank:` only a final one (see `album_rank`); on Songs, the
    /// containing album's.
    ArtistRank,
    FinalArtistRank,
    /// `rename:yes` finds albums with the rename icon, whose folder or track
    /// files a rename would change (see `library_naming`); on Songs, their tracks.
    Rename,
    /// `disc:` is a track's Disc Total tag (see `disc_totals`): `disc:none` for a
    /// blank one. On Albums and Artists, an album with such a track.
    DiscTotal,
    Billboard,
    Uk,
    Vg,
    Ti,
    Nt,
    /// `sbb:`, `suk:`, `svg:`, `sti:` and `snt:` are singles charts. On Albums they
    /// match albums with a track that charted as a single in that range.
    SingleBillboard,
    SingleUk,
    SingleVg,
    SingleTi,
    SingleNt,
    /// `hot:` is a song's best week on the Billboard Hot 100 (see `hot_100`); on
    /// Albums, any of their tracks'.
    Hot100,
}

impl ExtendedSearchField {
    /// The songs chart a singles chart field reads.
    fn single_chart(self) -> Option<Self> {
        match self {
            Self::SingleBillboard => Some(Self::Billboard),
            Self::SingleUk => Some(Self::Uk),
            Self::SingleVg => Some(Self::Vg),
            Self::SingleTi => Some(Self::Ti),
            Self::SingleNt => Some(Self::Nt),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum ScoreCreditRole {
    Actor,
    Director,
    Writer,
    Screenplay,
    Creator,
}

impl ScoreCreditRole {
    fn sql_filter(self, alias: &str) -> String {
        match self {
            Self::Actor => format!("{alias}.role_group = 'actor'"),
            Self::Director => format!("{alias}.role_group = 'director'"),
            Self::Writer => format!("{alias}.role_group = 'writer'"),
            Self::Screenplay => {
                format!("{alias}.role_group = 'writer' AND lower({alias}.job) = 'screenplay'")
            }
            Self::Creator => format!("{alias}.role_group = 'creator'"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum CatalogSearchField {
    Any,
    Artist,
    AlbumArtist,
    Album,
    Genre,
    Year,
    ReleaseYear,
    Publisher,
    Country,
    Title,
    Completeness,
    Love,
    Single,
    /// `genres:` counts genre values: Music Library joins several with `;`.
    GenreCount,
    Sonic,
    /// `sound:` matches a sound descriptor (see `sound_descriptors`).
    Sound,
    /// `vibe:` matches a description of the sound (see `vibe`).
    Vibe,
    /// TMDB score credits (`actor:`, `director:`, `writer:`, `screenplay:`, `creator:`).
    ScoreCredit(ScoreCreditRole),
    /// TMDB `based_on_book` (`book:yes` / `book:no`).
    Book,
    Extended(ExtendedSearchField),
}

impl CatalogSearchField {
    fn fts_column(self) -> Option<&'static str> {
        match self {
            Self::Any
            | Self::Year
            | Self::ReleaseYear
            | Self::Country
            | Self::Completeness
            | Self::Love
            | Self::Single
            | Self::GenreCount
            | Self::Sonic
            | Self::Sound
            | Self::Vibe
            | Self::ScoreCredit(_)
            | Self::Book
            | Self::Extended(_) => None,
            Self::Artist => Some("display_artist"),
            Self::AlbumArtist => Some("album_artist_display"),
            Self::Album => Some("album"),
            Self::Genre => Some("canonical_genre"),
            Self::Publisher => Some("publisher"),
            Self::Title => Some("title"),
        }
    }

    fn sql_column(self) -> Option<&'static str> {
        match self {
            Self::Any
            | Self::Year
            | Self::ReleaseYear
            | Self::Country
            | Self::Completeness
            | Self::Love
            | Self::Single
            | Self::GenreCount
            | Self::Sonic
            | Self::Sound
            | Self::Vibe
            | Self::ScoreCredit(_)
            | Self::Book
            | Self::Extended(_) => None,
            Self::Artist => Some("display_artist"),
            Self::AlbumArtist => Some("album_artist_display"),
            Self::Album => Some("album"),
            Self::Genre => Some("canonical_genre"),
            Self::Publisher => Some("publisher"),
            Self::Title => Some("title"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum CatalogSearchMatch {
    Analyzed(bool),
    /// A sound descriptor's label index: per track in Songs, per album share in
    /// Albums and Artists.
    Sound(u8),
    /// A normalized description: the best-fitting share of tracks in Songs,
    /// of albums in Albums and Artists.
    Vibe(String),
    /// TMDB score credit person match (actor, director, writer, screenplay, creator).
    ScoreCredit {
        role: ScoreCreditRole,
        value: String,
        exact: bool,
    },
    /// TMDB `based_on_book` match (`book:yes` / `book:no`).
    BasedOnBook(bool),
    Extended {
        field: ExtendedSearchField,
        from: Option<f64>,
        to: Option<f64>,
        present: Option<bool>,
    },
    Prefix(String),
    Exact(String),
    Country {
        value: String,
        exact: bool,
    },
    ScoreGenreGroup,
    YearRange {
        from: Option<i32>,
        to: Option<i32>,
    },
    CompletenessRange {
        from: Option<u32>,
        to: Option<u32>,
    },
    LovedTracksRange {
        from: Option<u32>,
        to: Option<u32>,
    },
    /// Official singles (Music Library's MusicBrainz data): per album in
    /// Albums and Artists, per track in Songs.
    GenreCountRange {
        from: Option<u32>,
        to: Option<u32>,
    },
    SinglesRange {
        from: Option<u32>,
        to: Option<u32>,
    },
}

#[derive(Clone, Debug, PartialEq)]
struct CatalogSearchAlternative {
    field: CatalogSearchField,
    matcher: CatalogSearchMatch,
}

#[derive(Clone, Debug, PartialEq)]
struct CatalogSearchGroup {
    negated: bool,
    alternatives: Vec<CatalogSearchAlternative>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CatalogSearch {
    groups: Vec<CatalogSearchGroup>,
}

impl CatalogSearch {
    pub(crate) fn is_empty(&self) -> bool {
        self.groups.is_empty()
    }

    /// The first `vibe:` description, which `sort:vibe` orders by.
    pub(crate) fn first_vibe(&self) -> Option<&str> {
        self.groups
            .iter()
            .flat_map(|group| &group.alternatives)
            .find_map(|alternative| match &alternative.matcher {
                CatalogSearchMatch::Vibe(text) => Some(text.as_str()),
                _ => None,
            })
    }

    pub(crate) fn plain_fts_query(&self) -> Option<&str> {
        let group = self.groups.first()?;
        if self.groups.len() != 1 || group.negated || group.alternatives.len() != 1 {
            return None;
        }
        let alternative = group.alternatives.first()?;
        if alternative.field != CatalogSearchField::Any {
            return None;
        }
        match &alternative.matcher {
            CatalogSearchMatch::Prefix(query) => Some(query),
            CatalogSearchMatch::Exact(_)
            | CatalogSearchMatch::Country { .. }
            | CatalogSearchMatch::ScoreGenreGroup
            | CatalogSearchMatch::YearRange { .. }
            | CatalogSearchMatch::CompletenessRange { .. }
            | CatalogSearchMatch::LovedTracksRange { .. }
            | CatalogSearchMatch::SinglesRange { .. }
            | CatalogSearchMatch::GenreCountRange { .. }
            | CatalogSearchMatch::Extended { .. } => None,
            CatalogSearchMatch::Analyzed(_)
            | CatalogSearchMatch::Sound(_)
            | CatalogSearchMatch::Vibe(_)
            | CatalogSearchMatch::ScoreCredit { .. }
            | CatalogSearchMatch::BasedOnBook(_) => None,
        }
    }

    fn fts_only_query(&self) -> Option<String> {
        let group = self.groups.first()?;
        if self.groups.len() != 1
            || group.negated
            || group
                .alternatives
                .iter()
                .any(|alternative| !matches!(alternative.matcher, CatalogSearchMatch::Prefix(_)))
        {
            return None;
        }
        group_fts_query(group)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum SearchTokenKind {
    And,
    Or,
    Not,
}

#[derive(Clone, Debug, PartialEq)]
enum SearchToken {
    Text(String),
    Operator(SearchTokenKind),
}

fn push_search_text(tokens: &mut Vec<SearchToken>, value: &str) {
    let value = value.trim();
    if !value.is_empty() {
        tokens.push(SearchToken::Text(value.to_owned()));
    }
}

fn tokenize_catalog_search(input: &str) -> Result<Vec<SearchToken>, String> {
    let characters = input.chars().collect::<Vec<_>>();
    let mut tokens = Vec::new();
    let mut value = String::new();
    let mut quoted = false;
    let mut index = 0;

    while index < characters.len() {
        let character = characters[index];
        if character == '"' {
            quoted = !quoted;
            value.push(character);
            index += 1;
            continue;
        }
        if !quoted && character == ',' {
            push_search_text(&mut tokens, &value);
            value.clear();
            tokens.push(SearchToken::Operator(SearchTokenKind::And));
            index += 1;
            continue;
        }
        let at_word_boundary =
            index == 0 || characters[index - 1].is_whitespace() || characters[index - 1] == ',';
        if !quoted && at_word_boundary && character.is_ascii_alphabetic() {
            let mut end = index;
            while end < characters.len() && characters[end].is_ascii_alphabetic() {
                end += 1;
            }
            let boundary_after = end == characters.len()
                || characters[end].is_whitespace()
                || characters[end] == ',';
            if boundary_after {
                let word = characters[index..end].iter().collect::<String>();
                let operator = match word.as_str() {
                    "AND" => Some(SearchTokenKind::And),
                    "OR" => Some(SearchTokenKind::Or),
                    "NOT" => Some(SearchTokenKind::Not),
                    _ => None,
                };
                if let Some(operator) = operator {
                    push_search_text(&mut tokens, &value);
                    value.clear();
                    tokens.push(SearchToken::Operator(operator));
                    index = end;
                    continue;
                }
            }
        }
        value.push(character);
        index += 1;
    }

    if quoted {
        return Err("Search quotes are not closed.".to_owned());
    }
    push_search_text(&mut tokens, &value);
    Ok(tokens)
}

fn parse_search_field(value: &str) -> Option<CatalogSearchField> {
    match value.trim().to_ascii_lowercase().as_str() {
        "dissolved" => Some(CatalogSearchField::Extended(ExtendedSearchField::Dissolved)),
        "founded" => Some(CatalogSearchField::Extended(ExtendedSearchField::Founded)),
        "dead" => Some(CatalogSearchField::Extended(ExtendedSearchField::Dead)),
        "born" => Some(CatalogSearchField::Extended(ExtendedSearchField::Born)),
        "minutes" => Some(CatalogSearchField::Extended(ExtendedSearchField::Minutes)),
        "ar" => Some(CatalogSearchField::Extended(
            ExtendedSearchField::AlbumRating,
        )),
        "rank" => Some(CatalogSearchField::Extended(ExtendedSearchField::Rank)),
        "frank" => Some(CatalogSearchField::Extended(ExtendedSearchField::FinalRank)),
        "arank" => Some(CatalogSearchField::Extended(
            ExtendedSearchField::ArtistRank,
        )),
        "afrank" => Some(CatalogSearchField::Extended(
            ExtendedSearchField::FinalArtistRank,
        )),
        "rename" => Some(CatalogSearchField::Extended(ExtendedSearchField::Rename)),
        "disc" => Some(CatalogSearchField::Extended(ExtendedSearchField::DiscTotal)),
        "bb" => Some(CatalogSearchField::Extended(ExtendedSearchField::Billboard)),
        "uk" => Some(CatalogSearchField::Extended(ExtendedSearchField::Uk)),
        "vg" => Some(CatalogSearchField::Extended(ExtendedSearchField::Vg)),
        "ti" => Some(CatalogSearchField::Extended(ExtendedSearchField::Ti)),
        "nt" => Some(CatalogSearchField::Extended(ExtendedSearchField::Nt)),
        "sbb" => Some(CatalogSearchField::Extended(
            ExtendedSearchField::SingleBillboard,
        )),
        "suk" => Some(CatalogSearchField::Extended(ExtendedSearchField::SingleUk)),
        "svg" => Some(CatalogSearchField::Extended(ExtendedSearchField::SingleVg)),
        "sti" => Some(CatalogSearchField::Extended(ExtendedSearchField::SingleTi)),
        "snt" => Some(CatalogSearchField::Extended(ExtendedSearchField::SingleNt)),
        "hot" => Some(CatalogSearchField::Extended(ExtendedSearchField::Hot100)),
        "artist" => Some(CatalogSearchField::Artist),
        "aartist" => Some(CatalogSearchField::AlbumArtist),
        "album" => Some(CatalogSearchField::Album),
        "genre" => Some(CatalogSearchField::Genre),
        "year" => Some(CatalogSearchField::Year),
        "ryear" => Some(CatalogSearchField::ReleaseYear),
        "publisher" => Some(CatalogSearchField::Publisher),
        "country" => Some(CatalogSearchField::Country),
        "title" => Some(CatalogSearchField::Title),
        "cr" => Some(CatalogSearchField::Completeness),
        "sonic" => Some(CatalogSearchField::Sonic),
        "sound" => Some(CatalogSearchField::Sound),
        "vibe" => Some(CatalogSearchField::Vibe),
        "love" => Some(CatalogSearchField::Love),
        "single" | "singles" => Some(CatalogSearchField::Single),
        "genres" => Some(CatalogSearchField::GenreCount),
        "actor" => Some(CatalogSearchField::ScoreCredit(ScoreCreditRole::Actor)),
        "director" => Some(CatalogSearchField::ScoreCredit(ScoreCreditRole::Director)),
        "writer" => Some(CatalogSearchField::ScoreCredit(ScoreCreditRole::Writer)),
        "screenplay" => Some(CatalogSearchField::ScoreCredit(ScoreCreditRole::Screenplay)),
        "creator" => Some(CatalogSearchField::ScoreCredit(ScoreCreditRole::Creator)),
        "book" => Some(CatalogSearchField::Book),
        _ => None,
    }
}

fn split_search_field(value: &str) -> Option<(CatalogSearchField, &str)> {
    let (separator, _) = value
        .char_indices()
        .find(|(_, character)| matches!(character, ':' | '='))?;
    let field = parse_search_field(&value[..separator])?;
    Some((field, value[separator + 1..].trim()))
}

fn parse_extended_search(
    field: ExtendedSearchField,
    value: &str,
) -> Result<CatalogSearchMatch, String> {
    use ExtendedSearchField::*;
    if field == Rename && !matches!(value.to_ascii_lowercase().as_str(), "yes" | "no") {
        return Err("Use rename:yes or rename:no to find albums by the rename icon.".into());
    }
    if field == DiscTotal && value.eq_ignore_ascii_case("none") {
        return Ok(CatalogSearchMatch::Extended {
            field,
            from: None,
            to: None,
            present: Some(false),
        });
    }
    if (matches!(
        field,
        Dissolved | Dead | Rename | Billboard | Uk | Vg | Ti | Nt | Hot100
    ) || field.single_chart().is_some())
        && matches!(value.to_ascii_lowercase().as_str(), "yes" | "no")
    {
        return Ok(CatalogSearchMatch::Extended {
            field,
            from: None,
            to: None,
            present: Some(value.eq_ignore_ascii_case("yes")),
        });
    }
    let number = |raw: &str| -> Result<f64, String> {
        let n = raw.parse::<f64>().map_err(|_| {
            if field == DiscTotal {
                "Use disc:3, a range such as disc:2..4, or disc:none for a blank Disc Total."
                    .to_owned()
            } else {
                "Search requires a number, range, or supported yes/no value.".to_owned()
            }
        })?;
        let valid = n.is_finite()
            && n >= 0.0
            && match field {
                AlbumRating => n <= 5.0,
                Minutes => true,
                Dissolved | Founded | Dead | Born => {
                    n.fract() == 0.0 && (1.0..=9999.0).contains(&n)
                }
                DiscTotal => n.fract() == 0.0 && n <= f64::from(u32::MAX),
                _ => n.fract() == 0.0 && (1.0..=i32::MAX as f64).contains(&n),
            };
        if valid {
            Ok(n)
        } else {
            Err("Search bound is outside the supported range.".to_owned())
        }
    };
    let (from, to) = if let Some((from, to)) = value.split_once("..") {
        (
            if from.is_empty() {
                None
            } else {
                Some(number(from)?)
            },
            if to.is_empty() {
                None
            } else {
                Some(number(to)?)
            },
        )
    } else {
        let n = number(value)?;
        (Some(n), Some(n))
    };
    if (from.is_none() && to.is_none()) || matches!((from, to), (Some(a), Some(b)) if a > b) {
        return Err("Search range needs an ordered lower or upper bound.".to_owned());
    }
    Ok(CatalogSearchMatch::Extended {
        field,
        from,
        to,
        present: None,
    })
}

fn extended_search_predicate(
    alias: &str,
    album: bool,
    matcher: &CatalogSearchMatch,
    params: &mut Vec<Value>,
) -> Option<String> {
    use ExtendedSearchField::*;
    let CatalogSearchMatch::Extended {
        field,
        from,
        to,
        present,
    } = matcher
    else {
        return None;
    };
    if let Some(chart) = field.single_chart() {
        let song = CatalogSearchMatch::Extended {
            field: chart,
            from: *from,
            to: *to,
            present: *present,
        };
        if !album {
            return extended_search_predicate(alias, false, &song, params);
        }
        // An album matches when one of its tracks charted as a single in the
        // range; `no` means none of its tracks charted at all.
        let charted = CatalogSearchMatch::Extended {
            field: chart,
            from: *from,
            to: *to,
            present: present.map(|_| true),
        };
        let condition = extended_search_predicate("chart_track", false, &charted, params)?;
        let exists = format!(
            "EXISTS (SELECT 1 FROM tracks AS chart_track WHERE chart_track.album_id = {alias}.id AND {condition})"
        );
        return Some(if *present == Some(false) {
            format!("NOT {exists}")
        } else {
            exists
        });
    }
    let range = |column: &str, params: &mut Vec<Value>| {
        let mut parts = Vec::new();
        if let Some(n) = from {
            params.push(Value::Real(*n));
            parts.push(format!("{column} >= ?"));
        }
        if let Some(n) = to {
            params.push(Value::Real(*n));
            parts.push(format!("{column} <= ?"));
        }
        format!("({})", parts.join(" AND "))
    };
    if matches!(field, Dissolved | Founded | Dead | Born) {
        let kind = if matches!(field, Dead | Born) {
            "Person"
        } else {
            "Group"
        };
        let key = artist_key_sql(&format!("{alias}.album_artist_display"));
        let condition = if let Some(present) = present {
            if *present {
                "(i.life_ended = 1 OR NULLIF(TRIM(i.life_end_date), '') IS NOT NULL)".to_owned()
            } else {
                "(i.life_ended = 0 AND NULLIF(TRIM(i.life_end_date), '') IS NULL)".to_owned()
            }
        } else {
            let date = if matches!(field, Born | Founded) {
                "i.life_begin_date"
            } else {
                "i.life_end_date"
            };
            format!(
                "substr({date}, 1, 4) GLOB '[0-9][0-9][0-9][0-9]' AND {}",
                range(&format!("CAST(substr({date}, 1, 4) AS INTEGER)"), params)
            )
        };
        return Some(format!(
            "EXISTS (SELECT 1 FROM musicbrainz_artist_infos AS i WHERE i.local_artist_key = {key} AND i.artist_type = '{kind}' COLLATE NOCASE AND {condition})"
        ));
    }
    if *field == AlbumRating && !album {
        let condition = extended_search_predicate("search_album", true, matcher, params)?;
        return Some(format!(
            "EXISTS (SELECT 1 FROM albums AS search_album WHERE search_album.id = {alias}.album_id AND {condition})"
        ));
    }
    if *field == Rename {
        let columns = crate::library_naming::naming_columns_sql("naming_track");
        let misnamed = if album {
            // Correlated, so other terms narrow the albums before their tracks are read.
            format!(
                "(SELECT aurora_album_misnamed({columns}) FROM tracks AS naming_track WHERE naming_track.album_id = {alias}.id) IS 1"
            )
        } else {
            // One pass over the catalog instead of rechecking an album for each track.
            format!(
                "{alias}.album_id IN (SELECT naming_track.album_id FROM tracks AS naming_track WHERE naming_track.album_id IS NOT NULL GROUP BY naming_track.album_id HAVING aurora_album_misnamed({columns}) = 1)"
            )
        };
        return Some(if *present == Some(false) {
            format!("NOT ({misnamed})")
        } else {
            misnamed
        });
    }
    if *field == DiscTotal {
        let condition = if *present == Some(false) {
            "disc.disc_total IS NULL".to_owned()
        } else {
            range("disc.disc_total", params)
        };
        return Some(if album {
            // Driven by the cache's value index, then each file's catalog row.
            format!(
                "{alias}.id IN (SELECT disc_track.album_id FROM temp.aurora_disc_totals AS disc JOIN tracks AS disc_track ON disc_track.file_path = disc.file_path AND disc_track.filename = disc.filename WHERE {condition})"
            )
        } else {
            format!(
                "EXISTS (SELECT 1 FROM temp.aurora_disc_totals AS disc WHERE disc.file_path = {alias}.file_path AND disc.filename = {alias}.filename AND {condition})"
            )
        });
    }
    if *field == Hot100 {
        params.push(Value::Real(from.unwrap_or(1.0)));
        params.push(Value::Real(to.unwrap_or(f64::from(i32::MAX))));
        let column = if album { "album_id" } else { "id" };
        let not = if *present == Some(false) { "NOT " } else { "" };
        return Some(format!(
            "{alias}.id {not}IN {}",
            crate::hot_100::tracks_sql(column)
        ));
    }
    if matches!(field, Rank | FinalRank | ArtistRank | FinalArtistRank) {
        let (rank, query) = match field {
            Rank => ("ranked.album_rank", crate::album_rank::ranks_sql()),
            FinalRank => ("ranked.final_rank", crate::album_rank::ranks_sql()),
            ArtistRank => ("ranked.artist_rank", crate::album_rank::artist_ranks_sql()),
            FinalArtistRank => (
                "ranked.final_artist_rank",
                crate::album_rank::artist_ranks_sql(),
            ),
            _ => unreachable!(),
        };
        let condition = range(rank, params);
        let column = if album { "id" } else { "album_id" };
        return Some(format!(
            "{alias}.{column} IN (SELECT ranked.album_id FROM ({query}) AS ranked WHERE {condition})"
        ));
    }
    if album && matches!(field, Ti | Nt) {
        return Some("0".to_owned());
    }
    let column = match field {
        Minutes => format!(
            "{alias}.{} / 60.0",
            if album {
                "total_seconds"
            } else {
                "time_seconds"
            }
        ),
        AlbumRating => format!(
            "COALESCE({alias}.effective_album_rating, {alias}.calculated_album_rating, {alias}.album_rating) / 20.0"
        ),
        Billboard => format!(
            "{alias}.{}",
            if album {
                "billboard_rank"
            } else {
                "billboard_single_rank"
            }
        ),
        Uk => format!("{alias}.official_uk_rank"),
        Vg => format!("{alias}.vg_lista_rank"),
        Ti => format!("{alias}.ti_i_skuddet_rank"),
        Nt => format!("{alias}.norsktoppen_rank"),
        _ => unreachable!(),
    };
    Some(if let Some(present) = present {
        if *present {
            format!("COALESCE({column}, 0) > 0")
        } else {
            format!("COALESCE({column}, 0) <= 0")
        }
    } else {
        let predicate = range(&column, params);
        if matches!(field, Billboard | Uk | Vg | Ti | Nt) {
            format!("COALESCE(({column} > 0 AND {predicate}), 0)")
        } else {
            format!("COALESCE({predicate}, 0)")
        }
    })
}

fn search_number_label(field: CatalogSearchField) -> &'static str {
    match field {
        CatalogSearchField::Completeness => "cr",
        CatalogSearchField::Single => "single",
        CatalogSearchField::GenreCount => "genres",
        _ => "love",
    }
}

fn parse_search_number(value: &str, field: CatalogSearchField) -> Result<u32, String> {
    let invalid = match field {
        CatalogSearchField::Completeness => {
            "cr bounds must be whole percentages from 0 through 100.".to_owned()
        }
        CatalogSearchField::GenreCount => {
            "genres bounds must be non-negative whole genre counts.".to_owned()
        }
        field => format!(
            "{} bounds must be non-negative whole track counts.",
            search_number_label(field)
        ),
    };
    let parsed = value.trim().parse::<u32>().map_err(|_| invalid.clone())?;
    if field != CatalogSearchField::Completeness || parsed <= 100 {
        Ok(parsed)
    } else {
        Err(invalid)
    }
}

fn parse_search_number_range(
    value: &str,
    field: CatalogSearchField,
) -> Result<(Option<u32>, Option<u32>), String> {
    let value = value.trim();
    let field_name = search_number_label(field);
    let Some((raw_from, raw_to)) = value.split_once("..") else {
        let number = parse_search_number(value, field)?;
        return match field {
            // Completeness is exact: cr:100 means 100%, cr:..85 or cr:0..85 means 0–85%.
            CatalogSearchField::Completeness => Ok((Some(number), Some(number))),
            // A genre count is exact: genres:1 means one genre, not one or more.
            CatalogSearchField::GenreCount => Ok((Some(number), Some(number))),
            CatalogSearchField::Love | CatalogSearchField::Single if number == 0 => {
                Ok((Some(0), Some(0)))
            }
            CatalogSearchField::Love | CatalogSearchField::Single if number == 1 => {
                Ok((Some(1), None))
            }
            CatalogSearchField::Love | CatalogSearchField::Single => Err(format!(
                "{field_name} must be 0, 1, or an inclusive range such as {field_name}:1..3."
            )),
            _ => unreachable!("numeric range uses an album metric field"),
        };
    };
    if raw_to.contains("..") {
        return Err(format!(
            "{field_name} range must use one '..', for example {field_name}:1..3."
        ));
    }
    let from = (!raw_from.trim().is_empty())
        .then(|| parse_search_number(raw_from, field))
        .transpose()?;
    let to = (!raw_to.trim().is_empty())
        .then(|| parse_search_number(raw_to, field))
        .transpose()?;
    if from.is_none() && to.is_none() {
        return Err(format!(
            "{field_name} range needs a starting or ending number."
        ));
    }
    if from.zip(to).is_some_and(|(from, to)| from > to) {
        return Err(format!(
            "{field_name} range must start at or before its ending number."
        ));
    }
    Ok((from, to))
}

fn build_fts_prefix_query(
    input: &str,
    column: Option<&str>,
    term_count: &mut usize,
) -> Result<String, String> {
    let mut terms = Vec::new();
    for term in input
        .split(|character: char| !character.is_alphanumeric())
        .filter(|term| !term.is_empty())
    {
        if *term_count >= MAX_FTS_SEARCH_TERMS {
            return Err(format!(
                "Search can contain at most {MAX_FTS_SEARCH_TERMS} words."
            ));
        }
        *term_count += 1;
        let bounded: String = term.chars().take(64).collect();
        let escaped = bounded.replace('"', "\"\"");
        let prefix = format!("\"{escaped}\"*");
        terms.push(match column {
            Some(column) => format!("{column} : {prefix}"),
            None => prefix,
        });
    }
    if terms.is_empty() {
        return Err("Search needs a word or an exact quoted value.".to_owned());
    }
    Ok(terms.join(" AND "))
}

fn parse_search_year(value: &str, field: &str) -> Result<i32, String> {
    let year = value
        .trim()
        .parse::<i32>()
        .map_err(|_| format!("{field} must be a year between 1000 and 2999."))?;
    if !(1000..=2999).contains(&year) {
        return Err(format!("{field} must be a year between 1000 and 2999."));
    }
    Ok(year)
}

fn parse_search_year_range(value: &str, field: &str) -> Result<(Option<i32>, Option<i32>), String> {
    let value = value.trim();
    let Some((raw_from, raw_to)) = value.split_once("..") else {
        let year = parse_search_year(value, field)?;
        return Ok((Some(year), Some(year)));
    };
    if raw_to.contains("..") {
        return Err(format!(
            "{field} range must use one '..', for example {field}:1985..1987."
        ));
    }
    let from = (!raw_from.trim().is_empty())
        .then(|| parse_search_year(raw_from, field))
        .transpose()?;
    let to = (!raw_to.trim().is_empty())
        .then(|| parse_search_year(raw_to, field))
        .transpose()?;
    if from.is_none() && to.is_none() {
        return Err(format!("{field} range needs a starting or ending year."));
    }
    if from.zip(to).is_some_and(|(from, to)| from > to) {
        return Err(format!(
            "{field} range must start at or before its ending year."
        ));
    }
    Ok((from, to))
}

fn exact_search_value(value: &str) -> Result<Option<String>, String> {
    let value = value.trim();
    let starts = value.starts_with('"');
    let ends = value.ends_with('"');
    if starts != ends || (!starts && value.contains('"')) {
        return Err("Quotes must wrap one complete search value.".to_owned());
    }
    if !starts {
        return Ok(None);
    }
    let exact = value[1..value.len() - 1].trim();
    if exact.is_empty() {
        return Err("Exact search quotes cannot be empty.".to_owned());
    }
    Ok(Some(exact.replace("\"\"", "\"")))
}

pub(crate) fn parse_catalog_search(input: &str) -> Result<CatalogSearch, String> {
    // `sort:` and `group:` arrange results and filter nothing.
    let (input, _) = crate::catalog_view::split_catalog_view(input)?;
    let tokens = tokenize_catalog_search(&input)?;
    let mut groups = Vec::new();
    let mut current: Option<CatalogSearchGroup> = None;
    let mut inherited_field = None;
    let mut pending_not = false;
    let mut after_or = false;
    let mut term_count = 0;
    let mut alternative_count = 0;

    for token in tokens {
        match token {
            SearchToken::Text(raw) => {
                let mut raw = raw.trim();
                let negative_prefix = raw.starts_with('-');
                if negative_prefix {
                    raw = raw[1..].trim();
                    if raw.is_empty() {
                        return Err("Negative search needs a value after '-'.".to_owned());
                    }
                    if current.is_some() {
                        return Err(
                            "Use a comma, AND, or NOT before a negative '-' clause.".to_owned()
                        );
                    }
                }
                if current.is_none() {
                    current = Some(CatalogSearchGroup {
                        negated: pending_not || negative_prefix,
                        alternatives: Vec::new(),
                    });
                    pending_not = false;
                }

                let (field, value, explicit_field) = split_search_field(raw)
                    .map(|(field, value)| (field, value, true))
                    .unwrap_or((
                        inherited_field.unwrap_or(CatalogSearchField::Any),
                        raw,
                        false,
                    ));
                if explicit_field {
                    inherited_field = Some(field);
                }
                if value.is_empty() {
                    return Err("Search field needs a value.".to_owned());
                }
                let exact = exact_search_value(value)?;
                let matcher = match field {
                    CatalogSearchField::Extended(field) => {
                        parse_extended_search(field, exact.as_deref().unwrap_or(value))?
                    }
                    CatalogSearchField::Year | CatalogSearchField::ReleaseYear => {
                        let field_name = if field == CatalogSearchField::Year {
                            "year"
                        } else {
                            "ryear"
                        };
                        let (from, to) =
                            parse_search_year_range(exact.as_deref().unwrap_or(value), field_name)?;
                        CatalogSearchMatch::YearRange { from, to }
                    }
                    CatalogSearchField::Genre
                        if exact.is_none()
                            && matches!(
                                value.to_ascii_lowercase().as_str(),
                                "score" | "scores"
                            ) =>
                    {
                        CatalogSearchMatch::ScoreGenreGroup
                    }
                    CatalogSearchField::Country => match exact {
                        Some(value) => CatalogSearchMatch::Country { value, exact: true },
                        None => {
                            let terms = value
                                .split(|character: char| !character.is_alphanumeric())
                                .filter(|term| !term.is_empty())
                                .count();
                            if terms == 0 {
                                return Err(
                                    "Search needs a word or an exact quoted value.".to_owned()
                                );
                            }
                            term_count += terms;
                            if term_count > MAX_FTS_SEARCH_TERMS {
                                return Err(format!(
                                    "Search can contain at most {MAX_FTS_SEARCH_TERMS} words."
                                ));
                            }
                            CatalogSearchMatch::Country {
                                value: value.trim().to_owned(),
                                exact: false,
                            }
                        }
                    },
                    CatalogSearchField::Completeness => {
                        let (from, to) =
                            parse_search_number_range(exact.as_deref().unwrap_or(value), field)?;
                        CatalogSearchMatch::CompletenessRange { from, to }
                    }
                    CatalogSearchField::Love => {
                        let (from, to) =
                            parse_search_number_range(exact.as_deref().unwrap_or(value), field)?;
                        CatalogSearchMatch::LovedTracksRange { from, to }
                    }
                    CatalogSearchField::Single => {
                        let (from, to) =
                            parse_search_number_range(exact.as_deref().unwrap_or(value), field)?;
                        CatalogSearchMatch::SinglesRange { from, to }
                    }
                    CatalogSearchField::GenreCount => {
                        let (from, to) =
                            parse_search_number_range(exact.as_deref().unwrap_or(value), field)?;
                        CatalogSearchMatch::GenreCountRange { from, to }
                    }
                    CatalogSearchField::Sound => CatalogSearchMatch::Sound(
                        crate::sound_descriptors::parse_label(exact.as_deref().unwrap_or(value))?,
                    ),
                    CatalogSearchField::Vibe => CatalogSearchMatch::Vibe(crate::vibe::normalize(
                        exact.as_deref().unwrap_or(value),
                    )?),
                    CatalogSearchField::Sonic => {
                        match exact
                            .as_deref()
                            .unwrap_or(value)
                            .to_ascii_lowercase()
                            .as_str()
                        {
                            "yes" => CatalogSearchMatch::Analyzed(true),
                            "no" => CatalogSearchMatch::Analyzed(false),
                            _ => {
                                return Err(
                                    "Use sonic:yes or sonic:no to filter audio analysis coverage."
                                        .into(),
                                );
                            }
                        }
                    }
                    CatalogSearchField::ScoreCredit(role) => match exact {
                        Some(value) => CatalogSearchMatch::ScoreCredit {
                            role,
                            value,
                            exact: true,
                        },
                        None => {
                            let terms = value
                                .split(|character: char| !character.is_alphanumeric())
                                .filter(|term| !term.is_empty())
                                .count();
                            if terms == 0 {
                                return Err(
                                    "Search needs a word or an exact quoted value.".to_owned()
                                );
                            }
                            term_count += terms;
                            if term_count > MAX_FTS_SEARCH_TERMS {
                                return Err(format!(
                                    "Search can contain at most {MAX_FTS_SEARCH_TERMS} words."
                                ));
                            }
                            CatalogSearchMatch::ScoreCredit {
                                role,
                                value: value.trim().to_owned(),
                                exact: false,
                            }
                        }
                    },
                    CatalogSearchField::Book => {
                        match exact
                            .as_deref()
                            .unwrap_or(value)
                            .to_ascii_lowercase()
                            .as_str()
                        {
                            "yes" => CatalogSearchMatch::BasedOnBook(true),
                            "no" => CatalogSearchMatch::BasedOnBook(false),
                            _ => {
                                return Err(
                                    "Use book:yes or book:no to filter scores based on a book."
                                        .into(),
                                );
                            }
                        }
                    }
                    _ => match exact {
                        Some(value) => CatalogSearchMatch::Exact(value),
                        None => CatalogSearchMatch::Prefix(build_fts_prefix_query(
                            value,
                            field.fts_column(),
                            &mut term_count,
                        )?),
                    },
                };
                alternative_count += 1;
                if alternative_count > MAX_SEARCH_ALTERNATIVES {
                    return Err(format!(
                        "Search can contain at most {MAX_SEARCH_ALTERNATIVES} alternatives."
                    ));
                }
                current
                    .as_mut()
                    .expect("a search value creates a group")
                    .alternatives
                    .push(CatalogSearchAlternative { field, matcher });
                after_or = false;
            }
            SearchToken::Operator(SearchTokenKind::Or) => {
                if current
                    .as_ref()
                    .is_none_or(|group| group.alternatives.is_empty())
                    || after_or
                {
                    return Err("OR needs a search value on both sides.".to_owned());
                }
                after_or = true;
            }
            SearchToken::Operator(SearchTokenKind::And) => {
                if after_or {
                    return Err("OR needs a search value on both sides.".to_owned());
                }
                if let Some(group) = current.take() {
                    groups.push(group);
                }
                inherited_field = None;
                pending_not = false;
            }
            SearchToken::Operator(SearchTokenKind::Not) => {
                if after_or {
                    return Err("NOT cannot replace a value after OR.".to_owned());
                }
                if let Some(group) = current.take() {
                    groups.push(group);
                }
                inherited_field = None;
                if pending_not {
                    return Err("NOT needs one search clause.".to_owned());
                }
                pending_not = true;
            }
        }
    }
    if after_or {
        return Err("OR needs a search value on both sides.".to_owned());
    }
    if pending_not {
        return Err("NOT needs one search clause.".to_owned());
    }
    if let Some(group) = current {
        groups.push(group);
    }
    Ok(CatalogSearch { groups })
}

const EXACT_TEXT_COLUMNS: [&str; 6] = [
    "display_artist",
    "album_artist_display",
    "album",
    "canonical_genre",
    "publisher",
    "title",
];

pub(crate) const SCORE_GENRE_GROUP: [&str; 13] = [
    "action",
    "animation",
    "comedy",
    "documentary",
    "drama",
    "fantasy",
    "horror",
    "sci-fi",
    "thriller",
    "tv",
    "video game",
    "western",
    "anime",
];

const MAX_EXACT_FTS_VARIANTS_PER_TOKEN: usize = 128;
const MAX_EXACT_FTS_TOTAL_VARIANTS: usize = 256;

/// Expands a `search_fold`ed token back to the non-decomposing Latin characters
/// that SQLite FTS5's `unicode61` tokenizer does not fold (e.g. `ø`, `æ`, `ł`).
/// Returns `None` if expansion would exceed `limit`.
fn exact_fts_token_variants(token: &str, limit: usize) -> Option<Vec<String>> {
    fn expand(rest: &str, current: &mut String, out: &mut Vec<String>, limit: usize) -> bool {
        let Some(ch) = rest.chars().next() else {
            if out.len() >= limit {
                return false;
            }
            out.push(current.clone());
            return true;
        };
        let saved = current.len();
        let singles: &[char] = match ch {
            'o' => &['o', 'ø'],
            'd' => &['d', 'ð', 'đ'],
            'l' => &['l', 'ł'],
            'i' => &['i', 'ı'],
            _ => &[],
        };
        if singles.is_empty() {
            current.push(ch);
            if !expand(&rest[ch.len_utf8()..], current, out, limit) {
                current.truncate(saved);
                return false;
            }
            current.truncate(saved);
        } else {
            for &candidate in singles {
                current.push(candidate);
                if !expand(&rest[ch.len_utf8()..], current, out, limit) {
                    current.truncate(saved);
                    return false;
                }
                current.truncate(saved);
            }
        }
        let digraph = if rest.starts_with("ae") {
            Some('æ')
        } else if rest.starts_with("oe") {
            Some('œ')
        } else if rest.starts_with("ss") {
            Some('ß')
        } else if rest.starts_with("th") {
            Some('þ')
        } else {
            None
        };
        if let Some(folded_char) = digraph {
            current.push(folded_char);
            if !expand(&rest[2..], current, out, limit) {
                current.truncate(saved);
                return false;
            }
            current.truncate(saved);
        }
        true
    }

    let mut current = String::with_capacity(token.len());
    let mut out = Vec::new();
    expand(token, &mut current, &mut out, limit).then_some(out)
}

fn build_exact_fts_query(value: &str, field: CatalogSearchField) -> Option<String> {
    let scope = match field {
        CatalogSearchField::Any => format!("{{{}}}", EXACT_TEXT_COLUMNS.join(" ")),
        other => other.fts_column()?.to_owned(),
    };
    let folded = search_fold(value);
    let mut seen = std::collections::HashSet::new();
    let mut candidates = Vec::new();
    for token in folded
        .split(|character: char| !character.is_alphanumeric())
        .filter(|token| !token.is_empty() && token.chars().count() <= 64)
    {
        if !seen.insert(token) {
            continue;
        }
        if let Some(variants) = exact_fts_token_variants(token, MAX_EXACT_FTS_VARIANTS_PER_TOKEN) {
            candidates.push((variants.len(), token.len(), variants));
        }
    }
    if candidates.is_empty() {
        return None;
    }
    // Prefer tokens with fewer variants first, then longer (more selective) tokens.
    candidates.sort_by_key(|(count, len, _)| (*count, std::cmp::Reverse(*len)));
    let mut total_variants = 0;
    let mut clauses = Vec::new();
    for (count, _, variants) in candidates {
        if !clauses.is_empty() && total_variants + count > MAX_EXACT_FTS_TOTAL_VARIANTS {
            break;
        }
        total_variants += count;
        let terms = variants
            .into_iter()
            .map(|variant| format!("\"{variant}\""))
            .collect::<Vec<_>>()
            .join(" OR ");
        clauses.push(format!("{scope} : ({terms})"));
    }
    Some(clauses.join(" AND "))
}

/// Builds an FTS5-backed exact text subquery against `track_search_fts` and
/// `temp.aurora_live_genre_fts`, avoiding full-table scans of `tracks`.
/// Returns `None` when the value has no indexable tokens (caller falls back to
/// `exact_text_predicate`).
fn push_exact_fts_predicate(
    field: CatalogSearchField,
    value: &str,
    id_column: &str,
    require_album_id: bool,
    params: &mut Vec<Value>,
) -> Option<String> {
    let match_query = build_exact_fts_query(value, field)?;
    let folded = search_fold(value);
    let (exact_expr, folded_repeats) = if field == CatalogSearchField::Any {
        let expr = format!(
            "({})",
            EXACT_TEXT_COLUMNS
                .iter()
                .map(|column| format!("search_fold_eq(TRIM(COALESCE({column}, '')), ?)"))
                .collect::<Vec<_>>()
                .join(" OR ")
        );
        (expr, EXACT_TEXT_COLUMNS.len())
    } else {
        let column = field.fts_column()?;
        (
            format!("search_fold_eq(TRIM(COALESCE({column}, '')), ?)"),
            1,
        )
    };
    let filter = if require_album_id {
        format!("album_id IS NOT NULL AND {exact_expr}")
    } else {
        exact_expr
    };
    for _ in 0..2 {
        params.push(Value::Text(match_query.clone()));
        for _ in 0..folded_repeats {
            params.push(Value::Text(folded.clone()));
        }
    }
    Some(crate::live_genres::fts_matches_where(id_column, &filter))
}

fn exact_text_predicate(
    alias: &str,
    field: CatalogSearchField,
    value: &str,
    params: &mut Vec<Value>,
) -> String {
    if field == CatalogSearchField::Any {
        return format!(
            "({})",
            EXACT_TEXT_COLUMNS
                .iter()
                .map(|column| {
                    params.push(Value::Text(search_fold(value)));
                    let expression = if *column == "canonical_genre" {
                        crate::live_genres::track_sql(alias)
                    } else {
                        format!("{alias}.{column}")
                    };
                    format!("search_fold_eq(TRIM(COALESCE(({expression}), '')), ?)")
                })
                .collect::<Vec<_>>()
                .join(" OR ")
        );
    }
    let column = field
        .sql_column()
        .expect("exact text search uses a text field");
    params.push(Value::Text(search_fold(value)));
    let expression = if field == CatalogSearchField::Genre {
        crate::live_genres::track_sql(alias)
    } else {
        format!("{alias}.{column}")
    };
    format!("search_fold_eq(TRIM(COALESCE(({expression}), '')), ?)")
}

fn non_prefix_predicate(
    alias: &str,
    alternative: &CatalogSearchAlternative,
    params: &mut Vec<Value>,
) -> Option<String> {
    match &alternative.matcher {
        CatalogSearchMatch::Analyzed(yes) => Some(format!(
            "({alias}.file_path,{alias}.filename) {}IN (SELECT file_path,filename FROM temp.aurora_sonic_paths)",
            if *yes { "" } else { "NOT " }
        )),
        CatalogSearchMatch::Prefix(_) => None,
        CatalogSearchMatch::Exact(value) => Some(exact_text_predicate(
            alias,
            alternative.field,
            value,
            params,
        )),
        CatalogSearchMatch::Country { value, exact } => {
            let artist_key = artist_key_sql(&format!("{alias}.album_artist_display"));
            let normalized = value.trim().to_lowercase();
            let country_match = if *exact {
                params.push(Value::Text(normalized.clone()));
                params.push(Value::Text(normalized));
                "(unicode_lower(TRIM(COALESCE(search_origin.country_name, ''))) = ? OR unicode_lower(TRIM(COALESCE(search_origin.country_code, ''))) = ?)".to_owned()
            } else {
                normalized
                    .split(|character: char| !character.is_alphanumeric())
                    .filter(|term| !term.is_empty())
                    .map(|term| {
                        let pattern = format!("% {}%", escape_like(term));
                        params.push(Value::Text(pattern.clone()));
                        params.push(Value::Text(pattern));
                        "((' ' || unicode_lower(REPLACE(TRIM(COALESCE(search_origin.country_name, '')), '-', ' '))) LIKE ? ESCAPE '\\' OR (' ' || unicode_lower(TRIM(COALESCE(search_origin.country_code, '')))) LIKE ? ESCAPE '\\')".to_owned()
                    })
                    .collect::<Vec<_>>()
                    .join(" AND ")
            };
            Some(format!(
                "EXISTS (SELECT 1 FROM musicbrainz_artist_origin_countries AS search_origin WHERE search_origin.local_artist_key = {artist_key} AND ({country_match}))"
            ))
        }
        CatalogSearchMatch::ScoreGenreGroup => Some(format!(
            "LOWER(TRIM(COALESCE(({}), ''))) IN ({})",
            crate::live_genres::track_sql(alias),
            SCORE_GENRE_GROUP
                .iter()
                .map(|genre| {
                    params.push(Value::Text((*genre).to_owned()));
                    "?"
                })
                .collect::<Vec<_>>()
                .join(", ")
        )),
        CatalogSearchMatch::YearRange { from, to } => {
            let column = match alternative.field {
                CatalogSearchField::Year => "year",
                CatalogSearchField::ReleaseYear => "release_year",
                _ => unreachable!("numeric search uses a year field"),
            };
            if from == to {
                let year = from.expect("an equal bounded range contains one year");
                params.push(Value::Integer(i64::from(year)));
                return Some(format!("{alias}.{column} = ?"));
            }
            let mut predicates = Vec::new();
            if let Some(from) = from {
                params.push(Value::Integer(i64::from(*from)));
                predicates.push(format!("{alias}.{column} >= ?"));
            }
            if let Some(to) = to {
                params.push(Value::Integer(i64::from(*to)));
                predicates.push(format!("{alias}.{column} <= ?"));
            }
            Some(format!("({})", predicates.join(" AND ")))
        }
        CatalogSearchMatch::CompletenessRange { .. }
        | CatalogSearchMatch::LovedTracksRange { .. }
        | CatalogSearchMatch::SinglesRange { .. }
        | CatalogSearchMatch::GenreCountRange { .. }
        | CatalogSearchMatch::Sound(_)
        | CatalogSearchMatch::Vibe(_)
        | CatalogSearchMatch::ScoreCredit { .. }
        | CatalogSearchMatch::BasedOnBook(_)
        | CatalogSearchMatch::Extended { .. } => None,
    }
}

fn score_credit_predicate(
    album_id_expr: &str,
    role: ScoreCreditRole,
    value: &str,
    exact: bool,
    params: &mut Vec<Value>,
) -> String {
    let role_filter = role.sql_filter("credit");
    let name_match = if exact {
        params.push(Value::Text(search_fold(value)));
        "search_fold_eq(TRIM(COALESCE(credit.person_name, '')), ?)"
    } else {
        params.push(Value::Text(folded_search_words(value)));
        "search_fold_prefix(COALESCE(credit.person_name, ''), ?)"
    };
    format!(
        "{album_id_expr} IN (SELECT credit.album_id FROM temp.aurora_score_credits AS credit WHERE {role_filter} AND {name_match})"
    )
}

fn based_on_book_predicate(album_id_expr: &str, yes: bool, params: &mut Vec<Value>) -> String {
    params.push(Value::Integer(i64::from(yes)));
    format!(
        "{album_id_expr} IN (SELECT score_match.album_id FROM temp.aurora_score_matches AS score_match WHERE score_match.status = 'matched' AND score_match.based_on_book = ?)"
    )
}

fn album_level_predicate(
    alias: &str,
    matcher: &CatalogSearchMatch,
    params: &mut Vec<Value>,
) -> Option<String> {
    match matcher {
        CatalogSearchMatch::CompletenessRange { from, to } => {
            live_album_completeness_range_predicate(alias, *from, *to, params)
        }
        CatalogSearchMatch::LovedTracksRange { from, to } => {
            let mut predicates = Vec::new();
            let loved = format!(
                "COALESCE((SELECT live.loved_tracks FROM temp.aurora_live_album_metrics live WHERE live.album_id = {alias}.id), {alias}.loved_tracks)"
            );
            if let Some(from) = from {
                params.push(Value::Integer(i64::from(*from)));
                predicates.push(format!("{loved} >= ?"));
            }
            if let Some(to) = to {
                params.push(Value::Integer(i64::from(*to)));
                predicates.push(format!("{loved} <= ?"));
            }
            Some(format!("({})", predicates.join(" AND ")))
        }
        CatalogSearchMatch::SinglesRange { from, to } => {
            let singles = format!(
                "(SELECT COUNT(*) FROM tracks AS single_track WHERE single_track.album_id = {alias}.id AND {})",
                track_is_single_sql("single_track")
            );
            let mut predicates = Vec::new();
            if let Some(from) = from {
                params.push(Value::Integer(i64::from(*from)));
                predicates.push(format!("{singles} >= ?"));
            }
            if let Some(to) = to {
                params.push(Value::Integer(i64::from(*to)));
                predicates.push(format!("{singles} <= ?"));
            }
            Some(format!("({})", predicates.join(" AND ")))
        }
        CatalogSearchMatch::GenreCountRange { from, to } => Some(count_range_predicate(
            &album_genre_count_sql(alias),
            *from,
            *to,
            params,
        )),
        CatalogSearchMatch::Sound(label) => {
            params.push(Value::Integer(1 << label));
            Some(format!(
                "(COALESCE((SELECT sound_album.mask FROM temp.aurora_sound_albums AS sound_album WHERE sound_album.album_id = {alias}.id), 0) & ?) != 0"
            ))
        }
        CatalogSearchMatch::Vibe(text) => Some(format!(
            "{} IS NOT NULL",
            crate::vibe::album_sql(text, &format!("{alias}.id"))
        )),
        CatalogSearchMatch::ScoreCredit { role, value, exact } => Some(score_credit_predicate(
            &format!("{alias}.id"),
            *role,
            value,
            *exact,
            params,
        )),
        CatalogSearchMatch::BasedOnBook(yes) => Some(based_on_book_predicate(
            &format!("{alias}.id"),
            *yes,
            params,
        )),
        _ => None,
    }
}

/// In track searches, `sound:` checks the track's own descriptors.
fn track_sound_predicate(track_alias: &str, label: u8, params: &mut Vec<Value>) -> String {
    params.push(Value::Integer(1 << label));
    format!(
        "EXISTS (SELECT 1 FROM temp.aurora_sound_tracks AS sound_track WHERE sound_track.file_path = {track_alias}.file_path AND sound_track.filename = {track_alias}.filename AND (sound_track.mask & ?) != 0)"
    )
}

fn count_range_predicate(
    count: &str,
    from: Option<u32>,
    to: Option<u32>,
    params: &mut Vec<Value>,
) -> String {
    let mut predicates = Vec::new();
    if let Some(from) = from {
        params.push(Value::Integer(i64::from(from)));
        predicates.push(format!("{count} >= ?"));
    }
    if let Some(to) = to {
        params.push(Value::Integer(i64::from(to)));
        predicates.push(format!("{count} <= ?"));
    }
    if predicates.is_empty() {
        return "1".to_owned();
    }
    format!("({})", predicates.join(" AND "))
}

/// How many genre values one track's tag holds. Music Library joins several
/// genres with `;`, so `Electro; Dance` holds two and an empty tag none.
fn genre_value_count_sql(genre: &str) -> String {
    format!(
        "(CASE WHEN NULLIF(TRIM(COALESCE({genre}, '')), '') IS NULL THEN 0          ELSE 1 + LENGTH({genre}) - LENGTH(REPLACE({genre}, ';', '')) END)"
    )
}

pub(crate) fn track_genre_count_sql(track_alias: &str) -> String {
    let raw = crate::live_genres::raw_track_sql(track_alias);
    format!(
        "(SELECT {} FROM (SELECT ({raw}) AS raw_genre))",
        genre_value_count_sql("raw_genre")
    )
}

/// The genres an album's tracks carry: the most values on one track, or the
/// number of different tag values, whichever is larger. One means the album
/// follows a one-genre rule; tracks without a genre are not counted.
pub(crate) fn album_genre_count_sql(album_alias: &str) -> String {
    let raw = crate::live_genres::raw_track_sql("genre_track");
    format!(
        "(SELECT COALESCE(MAX(MAX(genre_values), COUNT(DISTINCT genre_key)), 0) FROM (         SELECT {} AS genre_values, lower(TRIM(raw_genre)) AS genre_key FROM (         SELECT ({raw}) AS raw_genre FROM tracks AS genre_track WHERE genre_track.album_id = {album_alias}.id)          WHERE NULLIF(TRIM(COALESCE(raw_genre, '')), '') IS NOT NULL))",
        genre_value_count_sql("raw_genre")
    )
}

/// True for tracks Music Library confirmed as official singles. `track_singles`
/// is keyed like the Last.fm cache (`lower(trim(album artist))`, `lower(trim(title))`);
/// `temp.aurora_single_keys` is empty on a catalog that predates the table.
fn track_is_single_sql(track_alias: &str) -> String {
    format!(
        "EXISTS (SELECT 1 FROM temp.aurora_single_keys AS single_key \
         WHERE single_key.artist_key = lower(trim({track_alias}.album_artist_display)) \
         AND single_key.track_key = lower(trim({track_alias}.title)))"
    )
}

/// In track searches, `single:` checks the track itself: a single counts as 1
/// and any other track as 0, so `single:1` lists the singles.
fn track_single_range_predicate(
    track_alias: &str,
    from: Option<u32>,
    to: Option<u32>,
    params: &mut Vec<Value>,
) -> String {
    let single = format!(
        "(CASE WHEN {} THEN 1 ELSE 0 END)",
        track_is_single_sql(track_alias)
    );
    let mut predicates = Vec::new();
    if let Some(from) = from {
        params.push(Value::Integer(i64::from(from)));
        predicates.push(format!("{single} >= ?"));
    }
    if let Some(to) = to {
        params.push(Value::Integer(i64::from(to)));
        predicates.push(format!("{single} <= ?"));
    }
    format!("({})", predicates.join(" AND "))
}

pub(crate) fn live_album_total_tracks_sql(album_alias: &str) -> String {
    format!(
        "COALESCE((SELECT live.total_tracks FROM temp.aurora_live_album_rating_state AS live WHERE live.album_id = {album_alias}.id), {album_alias}.total_tracks)"
    )
}

pub(crate) fn live_album_rated_tracks_sql(album_alias: &str) -> String {
    format!(
        "COALESCE((SELECT live.rated_tracks FROM temp.aurora_live_album_rating_state AS live WHERE live.album_id = {album_alias}.id), {album_alias}.rated_tracks)"
    )
}

fn live_album_completeness_range_predicate(
    album_alias: &str,
    from: Option<u32>,
    to: Option<u32>,
    params: &mut Vec<Value>,
) -> Option<String> {
    let (catalog_condition, live_condition, bounds) = match (from, to) {
        (Some(from), Some(to)) => (
            format!("{album_alias}.rating_completeness BETWEEN ? AND ?"),
            "CASE WHEN live.total_tracks > 0 THEN live.rated_tracks * 1.0 / live.total_tracks ELSE 0.0 END BETWEEN ? AND ?".to_owned(),
            vec![f64::from(from) / 100.0, f64::from(to) / 100.0],
        ),
        (Some(from), None) => (
            format!("{album_alias}.rating_completeness >= ?"),
            "CASE WHEN live.total_tracks > 0 THEN live.rated_tracks * 1.0 / live.total_tracks ELSE 0.0 END >= ?".to_owned(),
            vec![f64::from(from) / 100.0],
        ),
        (None, Some(to)) => (
            format!("{album_alias}.rating_completeness <= ?"),
            "CASE WHEN live.total_tracks > 0 THEN live.rated_tracks * 1.0 / live.total_tracks ELSE 0.0 END <= ?".to_owned(),
            vec![f64::from(to) / 100.0],
        ),
        (None, None) => return None,
    };
    params.extend(bounds.iter().copied().map(Value::Real));
    params.extend(bounds.into_iter().map(Value::Real));
    Some(format!(
        "(({catalog_condition} AND {album_alias}.id NOT IN (SELECT album_id FROM temp.aurora_live_album_rating_state)) OR {album_alias}.id IN (SELECT live.album_id FROM temp.aurora_live_album_rating_state AS live WHERE {live_condition}))"
    ))
}

fn track_album_level_predicate(
    track_alias: &str,
    matcher: &CatalogSearchMatch,
    params: &mut Vec<Value>,
) -> Option<String> {
    let predicate = album_level_predicate("search_album", matcher, params)?;
    Some(format!(
        "EXISTS (SELECT 1 FROM albums AS search_album WHERE search_album.id = {track_alias}.album_id AND {predicate})"
    ))
}

/// In track searches, `love:` checks the track's own heart: a loved track
/// counts as 1 and any other track as 0, so `love:1` finds loved tracks and
/// `love:0` finds the rest.
fn track_loved_range_predicate(
    track_alias: &str,
    from: Option<u32>,
    to: Option<u32>,
    params: &mut Vec<Value>,
) -> String {
    let loved = format!(
        "(CASE WHEN upper(trim(COALESCE({track_alias}.love, ''))) = 'L' THEN 1 ELSE 0 END)"
    );
    let mut predicates = Vec::new();
    if let Some(from) = from {
        params.push(Value::Integer(i64::from(from)));
        predicates.push(format!("{loved} >= ?"));
    }
    if let Some(to) = to {
        params.push(Value::Integer(i64::from(to)));
        predicates.push(format!("{loved} <= ?"));
    }
    format!("({})", predicates.join(" AND "))
}

fn group_fts_query(group: &CatalogSearchGroup) -> Option<String> {
    let queries = group
        .alternatives
        .iter()
        .filter_map(|alternative| match &alternative.matcher {
            CatalogSearchMatch::Prefix(query) => Some(format!("({query})")),
            CatalogSearchMatch::Exact(_)
            | CatalogSearchMatch::Country { .. }
            | CatalogSearchMatch::ScoreGenreGroup
            | CatalogSearchMatch::YearRange { .. }
            | CatalogSearchMatch::CompletenessRange { .. }
            | CatalogSearchMatch::LovedTracksRange { .. }
            | CatalogSearchMatch::SinglesRange { .. }
            | CatalogSearchMatch::GenreCountRange { .. }
            | CatalogSearchMatch::Extended { .. } => None,
            CatalogSearchMatch::Analyzed(_)
            | CatalogSearchMatch::Sound(_)
            | CatalogSearchMatch::Vibe(_)
            | CatalogSearchMatch::ScoreCredit { .. }
            | CatalogSearchMatch::BasedOnBook(_) => None,
        })
        .collect::<Vec<_>>();
    (!queries.is_empty()).then(|| queries.join(" OR "))
}

fn escape_like(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

pub(crate) fn artist_key_sql(field: &str) -> String {
    let normalized = [8208, 8209, 8210, 8211, 8212, 8722]
        .iter()
        .fold(format!("COALESCE({field}, '')"), |expression, codepoint| {
            format!("REPLACE({expression}, CHAR({codepoint}), '-')")
        });
    format!("COALESCE(NULLIF(TRIM(unicode_lower({normalized})), ''), 'unknown')")
}

pub(crate) fn push_track_search_predicates(
    sql: &mut String,
    params: &mut Vec<Value>,
    search: &CatalogSearch,
) {
    for group in &search.groups {
        let mut alternatives = Vec::new();
        if let Some(match_query) = group_fts_query(group) {
            alternatives.push(format!(
                "t.id IN ({})",
                crate::live_genres::fts_matches("CAST(track_id AS INTEGER)")
            ));
            params.push(Value::Text(match_query.clone()));
            params.push(Value::Text(match_query));
        }
        for alternative in &group.alternatives {
            if let CatalogSearchMatch::Exact(value) = &alternative.matcher
                && let Some(subquery) = push_exact_fts_predicate(
                    alternative.field,
                    value,
                    "CAST(track_id AS INTEGER)",
                    false,
                    params,
                )
            {
                alternatives.push(format!("t.id IN ({subquery})"));
            } else if let Some(predicate) = non_prefix_predicate("t", alternative, params) {
                alternatives.push(predicate);
            }
        }
        alternatives.extend(group.alternatives.iter().filter_map(|alternative| {
            match &alternative.matcher {
                CatalogSearchMatch::LovedTracksRange { from, to } => {
                    Some(track_loved_range_predicate("t", *from, *to, params))
                }
                CatalogSearchMatch::SinglesRange { from, to } => {
                    Some(track_single_range_predicate("t", *from, *to, params))
                }
                CatalogSearchMatch::GenreCountRange { from, to } => Some(count_range_predicate(
                    &track_genre_count_sql("t"),
                    *from,
                    *to,
                    params,
                )),
                CatalogSearchMatch::Sound(label) => {
                    Some(track_sound_predicate("t", *label, params))
                }
                CatalogSearchMatch::Vibe(text) => Some(crate::vibe::track_predicate(text, "t")),
                CatalogSearchMatch::ScoreCredit { role, value, exact } => {
                    Some(score_credit_predicate(
                        "COALESCE(t.album_id, '')",
                        *role,
                        value,
                        *exact,
                        params,
                    ))
                }
                CatalogSearchMatch::BasedOnBook(yes) => Some(based_on_book_predicate(
                    "COALESCE(t.album_id, '')",
                    *yes,
                    params,
                )),
                matcher => track_album_level_predicate("t", matcher, params),
            }
        }));
        alternatives.extend(group.alternatives.iter().filter_map(|alternative| {
            extended_search_predicate("t", false, &alternative.matcher, params)
        }));
        sql.push_str(if group.negated {
            " AND NOT ("
        } else {
            " AND ("
        });
        sql.push_str(&alternatives.join(" OR "));
        sql.push(')');
    }
}

pub(crate) fn push_album_search_predicates(
    sql: &mut String,
    params: &mut Vec<Value>,
    search: &CatalogSearch,
) {
    for group in &search.groups {
        let mut alternatives = Vec::new();
        if let Some(match_query) = group_fts_query(group) {
            alternatives.push(format!(
                "a.id IN ({})",
                crate::live_genres::fts_matches("album_id")
            ));
            params.push(Value::Text(match_query.clone()));
            params.push(Value::Text(match_query));
        }
        let mut remaining_alternatives = Vec::new();
        for alternative in &group.alternatives {
            if let CatalogSearchMatch::Exact(value) = &alternative.matcher
                && let Some(subquery) =
                    push_exact_fts_predicate(alternative.field, value, "album_id", true, params)
            {
                alternatives.push(format!("a.id IN ({subquery})"));
            } else if !matches!(alternative.matcher, CatalogSearchMatch::ScoreGenreGroup) {
                remaining_alternatives.push(alternative);
            }
        }
        let track_predicates = remaining_alternatives
            .into_iter()
            .filter_map(|alternative| non_prefix_predicate("search_track", alternative, params))
            .collect::<Vec<_>>();
        if !track_predicates.is_empty() {
            // Build the matching album set once. A correlated EXISTS can make
            // SQLite repeat a year-index scan for every candidate album.
            // Exclude orphan tracks so NOT keeps EXISTS' two-valued semantics.
            alternatives.push(format!(
                "a.id IN (SELECT search_track.album_id FROM tracks AS search_track WHERE search_track.album_id IS NOT NULL AND ({}))",
                track_predicates.join(" OR ")
            ));
        }
        // Scores have no selective catalog genre index. Probe the candidate
        // album's tracks instead of reading every track for this exclusion.
        for alternative in &group.alternatives {
            if matches!(alternative.matcher, CatalogSearchMatch::ScoreGenreGroup)
                && let Some(predicate) = non_prefix_predicate("score_track", alternative, params)
            {
                alternatives.push(format!(
                    "EXISTS (SELECT 1 FROM tracks AS score_track WHERE score_track.album_id = a.id AND {predicate})"
                ));
            }
        }
        alternatives.extend(
            group
                .alternatives
                .iter()
                .filter_map(|alternative| album_level_predicate("a", &alternative.matcher, params)),
        );
        alternatives.extend(group.alternatives.iter().filter_map(|alternative| {
            extended_search_predicate("a", true, &alternative.matcher, params)
        }));
        sql.push_str(if group.negated {
            " AND NOT ("
        } else {
            " AND ("
        });
        sql.push_str(&alternatives.join(" OR "));
        sql.push(')');
    }
}

pub(crate) fn load_search_tracks(
    query: String,
    store: &StateStore,
) -> Result<Vec<TrackSummary>, String> {
    if query.chars().count() > 512 {
        return Err("Search text is too long.".to_owned());
    }
    let search = parse_catalog_search(&query)?;
    if search.is_empty() {
        return Ok(Vec::new());
    }
    let path = default_catalog_path()?;
    let connection = open_catalog(&path)?;
    attach_aurora_state(&connection, store)?;
    let ranked_query = (!crate::live_genres::has_changes(&connection))
        .then(|| search.fts_only_query())
        .flatten();
    let mut params = Vec::<Value>::new();
    let mut sql = String::from(
        r#"
        SELECT t.id, t.title, t.album_artist_display, t.album, t.release_year,
               COALESCE(t.normalized_rating, CASE trim(t.rating_raw)
                 WHEN '0.5' THEN 10 WHEN '1' THEN 20 WHEN '1.0' THEN 20
                 WHEN '1.5' THEN 30 WHEN '2' THEN 40 WHEN '2.0' THEN 40
                 WHEN '2.5' THEN 50 WHEN '3' THEN 60 WHEN '3.0' THEN 60
                 WHEN '3.5' THEN 70 WHEN '4' THEN 80 WHEN '4.0' THEN 80
                 WHEN '4.5' THEN 90 WHEN '5' THEN 100 WHEN '5.0' THEN 100 END),
               t.love, t.time_seconds, t.canonical_genre,
               l.play_count, t.album_id, t.file_path, t.filename, t.import_run_id,
               t.display_artist AS display_artist, t.year AS original_year,
               t.publisher AS publisher
        FROM tracks AS t
        "#,
    );
    if ranked_query.is_some() {
        sql.push_str(" JOIN track_search_fts ON CAST(track_search_fts.track_id AS INTEGER) = t.id");
    }
    sql.push_str(
        " LEFT JOIN lastfm_track_popularity AS l ON l.artist_key = lower(trim(t.album_artist_display)) AND l.track_key = lower(trim(t.title)) WHERE 1 = 1",
    );
    if let Some(match_query) = ranked_query {
        sql.push_str(" AND track_search_fts MATCH ?");
        params.push(Value::Text(match_query));
        sql.push_str(" ORDER BY bm25(track_search_fts), t.id LIMIT 50");
    } else {
        push_track_search_predicates(&mut sql, &mut params, &search);
        sql.push_str(" ORDER BY t.id DESC LIMIT 50");
    }
    query_tracks(
        &connection,
        &sql,
        params_from_iter(params.iter()),
        "catalog search",
        Some(store),
    )
}

fn parse_track_id(track_id: &str) -> Result<i64, String> {
    if track_id.is_empty()
        || track_id.len() > 24
        || !track_id.bytes().all(|byte| byte.is_ascii_digit())
    {
        return Err("Track identity is invalid.".to_owned());
    }
    track_id
        .parse::<i64>()
        .map_err(|_| "Track identity is invalid.".to_owned())
}

pub(crate) fn load_tracks_by_ids(
    track_references: &[TrackReference],
    store: &StateStore,
) -> Result<Vec<TrackSummary>, String> {
    if track_references.is_empty() || track_references.len() > 200 {
        return Err("A playback queue must contain between 1 and 200 tracks.".to_owned());
    }
    let path = default_catalog_path()?;
    let connection = open_catalog(&path)?;
    let mut statement = connection
        .prepare_cached(
            r#"
            SELECT t.id, t.title, t.album_artist_display, t.album, t.release_year,
                   COALESCE(t.normalized_rating, CASE trim(t.rating_raw)
                     WHEN '0.5' THEN 10 WHEN '1' THEN 20 WHEN '1.0' THEN 20
                     WHEN '1.5' THEN 30 WHEN '2' THEN 40 WHEN '2.0' THEN 40
                     WHEN '2.5' THEN 50 WHEN '3' THEN 60 WHEN '3.0' THEN 60
                     WHEN '3.5' THEN 70 WHEN '4' THEN 80 WHEN '4.0' THEN 80
                     WHEN '4.5' THEN 90 WHEN '5' THEN 100 WHEN '5.0' THEN 100 END),
                   t.love, t.time_seconds, t.canonical_genre,
                   l.play_count, t.album_id, t.file_path, t.filename, t.import_run_id,
                   t.display_artist AS display_artist, t.year AS original_year,
                   t.publisher AS publisher
            FROM tracks AS t
            LEFT JOIN lastfm_track_popularity AS l
              ON l.artist_key = lower(trim(t.album_artist_display))
             AND l.track_key = lower(trim(t.title))
            WHERE t.id = :track_id
            "#,
        )
        .map_err(|error| format!("Could not prepare the playback queue: {error}"))?;

    let mut tracks = track_references
        .iter()
        .map(|reference| {
            let by_id = parse_track_id(&reference.id)
                .and_then(|parsed| {
                    statement
                        .query_row(named_params! { ":track_id": parsed }, map_track_row)
                        .map_err(|error| {
                            format!("Track {} is no longer available: {error}", reference.id)
                        })
                })
                .and_then(|track| verify_track_identity(track, &reference.track_key));
            by_id.or_else(|_| load_track_by_stable_key(&connection, &reference.track_key))
        })
        .collect::<Result<Vec<_>, _>>()?;
    apply_overlays(&mut tracks, Some(store))?;
    Ok(tracks)
}

pub(crate) fn load_tracks_by_references(
    references: &[StoredQueueEntry],
    store: &StateStore,
) -> Result<(Vec<TrackSummary>, usize, String), String> {
    if references.is_empty() || references.len() > 200 {
        return Err("A playback queue must contain between 1 and 200 tracks.".to_owned());
    }
    let path = default_catalog_path()?;
    let connection = open_catalog(&path)?;
    let transaction = connection
        .unchecked_transaction()
        .map_err(|error| format!("Could not start a consistent queue rebind: {error}"))?;
    let catalog_revision = completed_import_revision_for_connection(&transaction)?;
    let mut by_path = transaction
        .prepare_cached(
            r#"
            SELECT t.id, t.title, t.album_artist_display, t.album, t.release_year,
                   COALESCE(t.normalized_rating, CASE trim(t.rating_raw)
                     WHEN '0.5' THEN 10 WHEN '1' THEN 20 WHEN '1.0' THEN 20
                     WHEN '1.5' THEN 30 WHEN '2' THEN 40 WHEN '2.0' THEN 40
                     WHEN '2.5' THEN 50 WHEN '3' THEN 60 WHEN '3.0' THEN 60
                     WHEN '3.5' THEN 70 WHEN '4' THEN 80 WHEN '4.0' THEN 80
                     WHEN '4.5' THEN 90 WHEN '5' THEN 100 WHEN '5.0' THEN 100 END),
                   t.love, t.time_seconds, t.canonical_genre,
                   l.play_count, t.album_id, t.file_path, t.filename, t.import_run_id,
                   t.display_artist AS display_artist, t.year AS original_year,
                   t.publisher AS publisher
            FROM tracks AS t
            LEFT JOIN lastfm_track_popularity AS l
              ON l.artist_key = lower(trim(t.album_artist_display))
             AND l.track_key = lower(trim(t.title))
            WHERE t.file_path = :directory AND t.filename = :filename
            "#,
        )
        .map_err(|error| format!("Could not prepare stable queue restore: {error}"))?;
    let mut by_id = transaction
        .prepare_cached(
            r#"
            SELECT t.id, t.title, t.album_artist_display, t.album, t.release_year,
                   COALESCE(t.normalized_rating, CASE trim(t.rating_raw)
                     WHEN '0.5' THEN 10 WHEN '1' THEN 20 WHEN '1.0' THEN 20
                     WHEN '1.5' THEN 30 WHEN '2' THEN 40 WHEN '2.0' THEN 40
                     WHEN '2.5' THEN 50 WHEN '3' THEN 60 WHEN '3.0' THEN 60
                     WHEN '3.5' THEN 70 WHEN '4' THEN 80 WHEN '4.0' THEN 80
                     WHEN '4.5' THEN 90 WHEN '5' THEN 100 WHEN '5.0' THEN 100 END),
                   t.love, t.time_seconds, t.canonical_genre,
                   l.play_count, t.album_id, t.file_path, t.filename, t.import_run_id,
                   t.display_artist AS display_artist, t.year AS original_year,
                   t.publisher AS publisher
            FROM tracks AS t
            LEFT JOIN lastfm_track_popularity AS l
              ON l.artist_key = lower(trim(t.album_artist_display))
             AND l.track_key = lower(trim(t.title))
            WHERE t.id = :track_id
            "#,
        )
        .map_err(|error| format!("Could not prepare legacy queue restore: {error}"))?;

    let mut tracks = Vec::with_capacity(references.len());
    let mut missing = 0;
    for reference in references {
        let track = match (&reference.directory, &reference.filename) {
            (Some(directory), Some(filename)) => {
                let exact = by_path.query_row(
                    named_params! { ":directory": directory, ":filename": filename },
                    map_track_row,
                );
                match exact {
                    Ok(track) => Some(track),
                    Err(rusqlite::Error::QueryReturnedNoRows) => {
                        match canonical_catalog_identity(directory, filename) {
                            Some((canonical_directory, canonical_filename)) => {
                                match by_path.query_row(
                                    named_params! {
                                        ":directory": canonical_directory,
                                        ":filename": canonical_filename,
                                    },
                                    map_track_row,
                                ) {
                                    Ok(track) => Some(track),
                                    Err(rusqlite::Error::QueryReturnedNoRows) => None,
                                    Err(error) => {
                                        return Err(format!(
                                            "Could not resolve the playback queue from its canonical paths: {error}"
                                        ));
                                    }
                                }
                            }
                            None => None,
                        }
                    }
                    Err(error) => {
                        return Err(format!(
                            "Could not resolve the playback queue from its stored paths: {error}"
                        ));
                    }
                }
            }
            _ => match parse_track_id(&reference.track_id) {
                Ok(parsed) => {
                    match by_id.query_row(named_params! { ":track_id": parsed }, map_track_row) {
                        Ok(track) => Some(track),
                        Err(rusqlite::Error::QueryReturnedNoRows) => None,
                        Err(error) => {
                            return Err(format!(
                                "Could not resolve the playback queue from its legacy IDs: {error}"
                            ));
                        }
                    }
                }
                Err(_) => None,
            },
        };
        let verified = track.and_then(|track| match reference.track_key.as_deref() {
            Some(track_key) => verify_track_identity(track, track_key).ok(),
            None => Some(track),
        });
        let track = match (verified, reference.track_key.as_deref()) {
            (Some(track), _) => track,
            (None, Some(track_key)) => match lookup_track_by_stable_key(&transaction, track_key) {
                Ok(track) => track,
                Err(StableTrackLookupError::Invalid | StableTrackLookupError::Missing) => {
                    missing += 1;
                    continue;
                }
                Err(StableTrackLookupError::Failure(error)) => return Err(error),
            },
            (None, None) => {
                missing += 1;
                continue;
            }
        };
        if reference
            .track_key
            .as_ref()
            .is_some_and(|expected_key| &track.track_key != expected_key)
        {
            missing += 1;
            continue;
        }
        tracks.push(track);
    }
    drop(by_id);
    drop(by_path);
    transaction
        .commit()
        .map_err(|error| format!("Could not finish the consistent queue rebind: {error}"))?;
    if !tracks.is_empty() {
        apply_overlays(&mut tracks, Some(store))?;
        crate::artist_identity::attach_tracks(&connection, &mut tracks)?;
    }
    Ok((tracks, missing, catalog_revision))
}

fn canonical_catalog_identity(directory: &str, filename: &str) -> Option<(String, String)> {
    let canonical = Path::new(directory).join(filename).canonicalize().ok()?;
    let canonical_directory = canonical.parent()?.to_string_lossy();
    let canonical_filename = canonical.file_name()?.to_str()?.to_owned();
    let canonical_directory = if let Some(rest) = canonical_directory.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{rest}")
    } else {
        canonical_directory
            .strip_prefix(r"\\?\")
            .unwrap_or(&canonical_directory)
            .to_owned()
    };
    Some((canonical_directory, canonical_filename))
}

pub(crate) fn load_catalog_track_by_id(
    track_id: &str,
    track_key: &str,
) -> Result<TrackSummary, String> {
    let path = default_catalog_path()?;
    let connection = open_catalog(&path)?;
    let by_id = parse_track_id(track_id)
        .and_then(|parsed| {
            connection
                .query_row(
                    r#"
            SELECT t.id, t.title, t.album_artist_display, t.album, t.release_year,
                   COALESCE(t.normalized_rating, CASE trim(t.rating_raw)
                     WHEN '0.5' THEN 10 WHEN '1' THEN 20 WHEN '1.0' THEN 20
                     WHEN '1.5' THEN 30 WHEN '2' THEN 40 WHEN '2.0' THEN 40
                     WHEN '2.5' THEN 50 WHEN '3' THEN 60 WHEN '3.0' THEN 60
                     WHEN '3.5' THEN 70 WHEN '4' THEN 80 WHEN '4.0' THEN 80
                     WHEN '4.5' THEN 90 WHEN '5' THEN 100 WHEN '5.0' THEN 100 END),
                   t.love, t.time_seconds, t.canonical_genre,
                   l.play_count, t.album_id, t.file_path, t.filename, t.import_run_id,
                   t.display_artist AS display_artist, t.year AS original_year,
                   t.publisher AS publisher
            FROM tracks AS t
            LEFT JOIN lastfm_track_popularity AS l
              ON l.artist_key = lower(trim(t.album_artist_display))
             AND l.track_key = lower(trim(t.title))
            WHERE t.id = :track_id
            "#,
                    named_params! { ":track_id": parsed },
                    map_track_row,
                )
                .map_err(|error| format!("Could not resolve this track from the catalog: {error}"))
        })
        .and_then(|track| verify_track_identity(track, track_key));
    by_id.or_else(|_| load_track_by_stable_key(&connection, track_key))
}

enum StableTrackLookupError {
    Invalid,
    Missing,
    Failure(String),
}

impl StableTrackLookupError {
    fn into_message(self) -> String {
        match self {
            Self::Invalid => "Stable track identity is invalid.".to_owned(),
            Self::Missing => {
                "This track is no longer present in the Music Library catalog.".to_owned()
            }
            Self::Failure(error) => error,
        }
    }
}

fn load_track_by_stable_key(
    connection: &Connection,
    track_key: &str,
) -> Result<TrackSummary, String> {
    lookup_track_by_stable_key(connection, track_key).map_err(StableTrackLookupError::into_message)
}

fn lookup_track_by_stable_key(
    connection: &Connection,
    track_key: &str,
) -> Result<TrackSummary, StableTrackLookupError> {
    if track_key.is_empty() || track_key.chars().count() > 1024 {
        return Err(StableTrackLookupError::Invalid);
    }
    let (directory, filename) = track_key
        .rsplit_once('\\')
        .filter(|(directory, filename)| !directory.is_empty() && !filename.is_empty())
        .ok_or(StableTrackLookupError::Invalid)?;
    let mut statement = connection
        .prepare_cached(
            r#"
            SELECT t.id, t.title, t.album_artist_display, t.album, t.release_year,
                   COALESCE(t.normalized_rating, CASE trim(t.rating_raw)
                     WHEN '0.5' THEN 10 WHEN '1' THEN 20 WHEN '1.0' THEN 20
                     WHEN '1.5' THEN 30 WHEN '2' THEN 40 WHEN '2.0' THEN 40
                     WHEN '2.5' THEN 50 WHEN '3' THEN 60 WHEN '3.0' THEN 60
                     WHEN '3.5' THEN 70 WHEN '4' THEN 80 WHEN '4.0' THEN 80
                     WHEN '4.5' THEN 90 WHEN '5' THEN 100 WHEN '5.0' THEN 100 END),
                   t.love, t.time_seconds, t.canonical_genre,
                   l.play_count, t.album_id, t.file_path, t.filename, t.import_run_id,
                   t.display_artist AS display_artist, t.year AS original_year,
                   t.publisher AS publisher
            FROM tracks AS t
            LEFT JOIN lastfm_track_popularity AS l
              ON l.artist_key = lower(trim(t.album_artist_display))
             AND l.track_key = lower(trim(t.title))
            WHERE t.file_path = :directory AND t.filename = :filename
            "#,
        )
        .map_err(|error| {
            StableTrackLookupError::Failure(format!(
                "Could not prepare stable track resolution: {error}"
            ))
        })?;
    if let Some((canonical_directory, canonical_filename)) =
        canonical_catalog_identity(directory, filename)
    {
        match statement.query_row(
            named_params! {
                ":directory": canonical_directory,
                ":filename": canonical_filename,
            },
            map_track_row,
        ) {
            Ok(track) => {
                return verify_track_identity(track, track_key)
                    .map_err(|_| StableTrackLookupError::Missing);
            }
            Err(rusqlite::Error::QueryReturnedNoRows) => {}
            Err(error) => {
                return Err(StableTrackLookupError::Failure(format!(
                    "Could not resolve the canonical track path: {error}"
                )));
            }
        }
    }

    let mut case_insensitive = connection
        .prepare_cached(
            r#"
            SELECT t.id, t.title, t.album_artist_display, t.album, t.release_year,
                   COALESCE(t.normalized_rating, CASE trim(t.rating_raw)
                     WHEN '0.5' THEN 10 WHEN '1' THEN 20 WHEN '1.0' THEN 20
                     WHEN '1.5' THEN 30 WHEN '2' THEN 40 WHEN '2.0' THEN 40
                     WHEN '2.5' THEN 50 WHEN '3' THEN 60 WHEN '3.0' THEN 60
                     WHEN '3.5' THEN 70 WHEN '4' THEN 80 WHEN '4.0' THEN 80
                     WHEN '4.5' THEN 90 WHEN '5' THEN 100 WHEN '5.0' THEN 100 END),
                   t.love, t.time_seconds, t.canonical_genre,
                   l.play_count, t.album_id, t.file_path, t.filename, t.import_run_id,
                   t.display_artist AS display_artist, t.year AS original_year,
                   t.publisher AS publisher
            FROM tracks AS t
            LEFT JOIN lastfm_track_popularity AS l
              ON l.artist_key = lower(trim(t.album_artist_display))
             AND l.track_key = lower(trim(t.title))
            WHERE replace(t.file_path, '/', char(92)) = :directory COLLATE NOCASE
              AND t.filename = :filename COLLATE NOCASE
            LIMIT 1
            "#,
        )
        .map_err(|error| {
            StableTrackLookupError::Failure(format!(
                "Could not prepare normalized track resolution: {error}"
            ))
        })?;
    let track = match case_insensitive.query_row(
        named_params! { ":directory": directory, ":filename": filename },
        map_track_row,
    ) {
        Ok(track) => track,
        Err(rusqlite::Error::QueryReturnedNoRows) => {
            return Err(StableTrackLookupError::Missing);
        }
        Err(error) => {
            return Err(StableTrackLookupError::Failure(format!(
                "Could not resolve the normalized track path: {error}"
            )));
        }
    };
    verify_track_identity(track, track_key).map_err(|_| StableTrackLookupError::Missing)
}

fn verify_track_identity(track: TrackSummary, expected_key: &str) -> Result<TrackSummary, String> {
    if expected_key.is_empty() || expected_key.chars().count() > 1024 {
        return Err("Stable track identity is invalid.".to_owned());
    }
    if track.track_key != expected_key {
        return Err(
            "This track changed identity during a Music Library import. Refresh before continuing."
                .to_owned(),
        );
    }
    Ok(track)
}

pub(crate) fn resolve_track(
    track_id: &str,
    track_key: &str,
    store: &StateStore,
) -> Result<ResolvedTrack, String> {
    let mut summary = load_catalog_track_by_id(track_id, track_key)?;
    let catalog_values = summary.catalog_tag_values();
    apply_overlays(std::slice::from_mut(&mut summary), Some(store))?;
    let audio_path = validated_audio_path(&summary.directory, &summary.filename)?;
    Ok(ResolvedTrack {
        summary,
        audio_path,
        catalog_values,
    })
}

pub(crate) fn resolve_album_tracks(
    album_id: &str,
    store: &StateStore,
) -> Result<Vec<ResolvedTrack>, String> {
    let album_id = album_id.trim();
    if album_id.is_empty() || album_id.chars().count() > 512 {
        return Err("Album identity is invalid.".to_owned());
    }
    let connection = open_catalog(&default_catalog_path()?)?;
    let mut summaries = album_tag_tracks_from_connection(&connection, album_id)?;
    let catalog_values = summaries
        .iter()
        .map(TrackSummary::catalog_tag_values)
        .collect::<Vec<_>>();
    apply_overlays(&mut summaries, Some(store))?;
    let pending_targets = store.pending_library_folder_sync_targets(512)?;
    let mut resolved = Vec::with_capacity(summaries.len());
    for (summary, catalog_values) in summaries.into_iter().zip(catalog_values) {
        if pending_deleted_track(&summary, &pending_targets)? {
            continue;
        }
        let audio_path = validated_audio_path(&summary.directory, &summary.filename)?;
        resolved.push(ResolvedTrack {
            summary,
            audio_path,
            catalog_values,
        });
    }
    if resolved.is_empty() {
        return Err("This album has no available MP3 files.".to_owned());
    }
    Ok(resolved)
}

pub(crate) fn pending_deleted_track(
    summary: &TrackSummary,
    pending_targets: &[PendingLibraryFolderSync],
) -> Result<bool, String> {
    pending_deleted_catalog_file(&summary.directory, &summary.filename, pending_targets)
}

pub(crate) fn pending_deleted_catalog_file(
    directory: &str,
    filename: &str,
    pending_targets: &[PendingLibraryFolderSync],
) -> Result<bool, String> {
    let is_pending = pending_targets.iter().any(|target| {
        target.directory.eq_ignore_ascii_case(directory)
            && target
                .filename
                .as_deref()
                .is_none_or(|queued| queued.eq_ignore_ascii_case(filename))
    });
    if !is_pending {
        return Ok(false);
    }
    catalog_audio_path(directory, filename)?;
    Ok(crate::file_observations::confirmed_missing(
        directory, filename,
    ))
}

fn album_tag_tracks_from_connection(
    connection: &Connection,
    album_id: &str,
) -> Result<Vec<TrackSummary>, String> {
    const MAX_TAG_EDITOR_ALBUM_TRACKS: usize = 500;
    let mut statement = connection
        .prepare(
            r#"
            SELECT t.id, t.title, t.album_artist_display, t.album, t.release_year,
                   COALESCE(t.normalized_rating, CASE trim(t.rating_raw)
                     WHEN '0.5' THEN 10 WHEN '1' THEN 20 WHEN '1.0' THEN 20
                     WHEN '1.5' THEN 30 WHEN '2' THEN 40 WHEN '2.0' THEN 40
                     WHEN '2.5' THEN 50 WHEN '3' THEN 60 WHEN '3.0' THEN 60
                     WHEN '3.5' THEN 70 WHEN '4' THEN 80 WHEN '4.0' THEN 80
                     WHEN '4.5' THEN 90 WHEN '5' THEN 100 WHEN '5.0' THEN 100 END),
                   t.love, t.time_seconds, t.canonical_genre, l.play_count,
                   t.album_id, t.file_path, t.filename, t.import_run_id,
                   t.year AS original_year, t.publisher AS publisher,
                   t.display_artist AS display_artist,
                   t.track_number AS track_number, NULL AS track_total,
                   t.disc_number AS disc_number, NULL AS disc_total
            FROM tracks AS t
            LEFT JOIN lastfm_track_popularity AS l
              ON l.artist_key = lower(trim(t.album_artist_display))
             AND l.track_key = lower(trim(t.title))
            WHERE t.album_id = ?1
            ORDER BY COALESCE(NULLIF(t.disc_number, 0), 1), COALESCE(t.track_number, 0), t.id
            LIMIT 501
            "#,
        )
        .map_err(|error| format!("Could not prepare the album tag selection: {error}"))?;
    let summaries = statement
        .query_map([album_id], map_track_row)
        .map_err(|error| format!("Could not read the album tag selection: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Could not decode the album tag selection: {error}"))?;
    if summaries.is_empty() {
        return Err("This album is no longer available in the catalog.".to_owned());
    }
    if summaries.len() > MAX_TAG_EDITOR_ALBUM_TRACKS {
        return Err(format!(
            "This album contains more than {MAX_TAG_EDITOR_ALBUM_TRACKS} tracks; Aurora refused an unsafe batch edit."
        ));
    }
    Ok(summaries)
}

pub(crate) fn catalog_tag_values_by_path(
    directory: &str,
    filename: &str,
) -> Result<Option<(TagValues, i64)>, String> {
    let connection = open_catalog_for_lookup(&default_catalog_path()?)?;
    catalog_tag_values_by_path_with(&connection, directory, filename)
}

/// Reuses one catalog connection when checking many tracks in a row.
pub(crate) fn catalog_tag_values_by_path_with(
    connection: &Connection,
    directory: &str,
    filename: &str,
) -> Result<Option<(TagValues, i64)>, String> {
    connection
        .query_row(
            r#"
            SELECT COALESCE(normalized_rating, CASE trim(rating_raw)
                     WHEN '0.5' THEN 10 WHEN '1' THEN 20 WHEN '1.0' THEN 20
                     WHEN '1.5' THEN 30 WHEN '2' THEN 40 WHEN '2.0' THEN 40
                     WHEN '2.5' THEN 50 WHEN '3' THEN 60 WHEN '3.0' THEN 60
                     WHEN '3.5' THEN 70 WHEN '4' THEN 80 WHEN '4.0' THEN 80
                     WHEN '4.5' THEN 90 WHEN '5' THEN 100 WHEN '5.0' THEN 100 END),
                   love, release_year, import_run_id
            FROM tracks WHERE file_path = ?1 AND filename = ?2
            "#,
            params![directory, filename],
            |row| {
                let rating: Option<i64> = row.get(0)?;
                let love: Option<String> = row.get(1)?;
                Ok((
                    TagValues {
                        rating: rating.map(|value| value as f64 / 20.0),
                        love_state: LoveState::from_catalog(love.as_deref()),
                        release_year: row.get(2)?,
                    },
                    row.get(3)?,
                ))
            },
        )
        .optional()
        .map_err(|error| format!("Could not read recovered track values: {error}"))
}

pub(crate) fn validated_audio_path(directory: &str, filename: &str) -> Result<PathBuf, String> {
    let audio_path = catalog_audio_path(directory, filename)?;
    if !audio_path.is_file() {
        if let Some(share) = crate::connections::unavailable_share(Path::new(directory)) {
            return Err(format!(
                "The music share {share} is not mounted. Use Connect music shares in Settings → Connections, sign in to Finder if prompted, then try playback again."
            ));
        }
        return Err("The MP3 file is unavailable at its catalog location.".to_owned());
    }
    Ok(audio_path)
}

fn catalog_audio_path(directory: &str, filename: &str) -> Result<PathBuf, String> {
    let filename_path = Path::new(&filename);
    if filename_path.is_absolute()
        || filename_path.components().count() != 1
        || !matches!(
            filename_path.components().next(),
            Some(Component::Normal(_))
        )
    {
        return Err("The catalog contains an unsafe audio filename.".to_owned());
    }
    let audio_path = device_mode::resolve_device_path(Path::new(directory)).join(filename_path);
    let is_mp3 = audio_path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("mp3"));
    if !is_mp3 {
        return Err("The MP3 file is unavailable at its catalog location.".to_owned());
    }
    Ok(audio_path)
}

pub(crate) fn embedded_cover_candidates(album_id: &str) -> Result<Vec<PathBuf>, String> {
    let connection = open_catalog_for_lookup(&default_catalog_path()?)?;
    embedded_cover_candidates_from_connection(&connection, album_id)
}

fn embedded_cover_candidates_from_connection(
    connection: &Connection,
    album_id: &str,
) -> Result<Vec<PathBuf>, String> {
    let mut statement = connection
        .prepare("SELECT file_path, filename FROM tracks WHERE album_id = ?1 ORDER BY id LIMIT 32")
        .map_err(|error| format!("Could not find embedded album artwork: {error}"))?;
    let rows = statement
        .query_map([album_id], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .map_err(|error| format!("Could not find embedded album artwork: {error}"))?;
    let mut paths = Vec::new();
    for row in rows {
        let (directory, filename) = row.map_err(|error| error.to_string())?;
        if let Ok(path) = validated_audio_path(&directory, &filename) {
            paths.push(path);
        }
    }
    Ok(paths)
}

pub(crate) fn resolve_cover_archive_entry(
    album_id: &str,
) -> Result<Option<CoverArchiveEntry>, String> {
    if album_id.trim().is_empty() || album_id.chars().count() > 512 {
        return Err("Album identity is invalid.".to_owned());
    }
    let path = default_catalog_path()?;
    let connection = open_catalog_for_lookup(&path)?;
    cover_archive_entry(
        &connection,
        album_id,
        &device_mode::resolve_device_path(Path::new(COVER_ROOT)),
    )
}

fn cover_archive_entry(
    connection: &Connection,
    album_id: &str,
    cover_root: &Path,
) -> Result<Option<CoverArchiveEntry>, String> {
    let indexed: Option<(String, String)> = connection
        .query_row(
            "SELECT cache_path, mime_type FROM album_covers WHERE album_id = :album_id AND file_size_bytes > 0",
            named_params! { ":album_id": album_id },
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(|error| format!("Could not read the album-cover archive index: {error}"))?;
    // A first cover is embedded in the MP3s without requiring an archive image.
    // Only existing archive entries need an atomic replacement here.
    let Some((cover_path, mime_type)) = indexed else {
        return Ok(None);
    };

    let root = std::fs::canonicalize(cover_root)
        .map_err(|_| "The album-cover archive is unavailable.".to_owned())?;
    let candidate = std::fs::canonicalize(device_mode::resolve_device_path(Path::new(&cover_path)))
        .map_err(|_| "The album cover is unavailable.".to_owned())?;
    if !candidate.starts_with(&root) || !candidate.is_file() {
        return Err("The album cover resolved outside the configured archive.".to_owned());
    }
    Ok(Some(CoverArchiveEntry {
        path: candidate,
        mime_type,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_revisions_advanced_by_aurora_tag_syncs_skip_the_reload() {
        let connection = Connection::open_in_memory().unwrap();
        connection
            .execute_batch(
                "CREATE TABLE import_runs (id INTEGER PRIMARY KEY, status TEXT, started_at TEXT, completed_at TEXT);
                 INSERT INTO import_runs VALUES (800010, 'completed', '2026-11-10T10:00:00Z', '2026-11-10T10:00:01Z');",
            )
            .unwrap();
        let before = completed_import_revision_for_connection(&connection).unwrap();
        connection
            .execute_batch(
                "INSERT INTO import_runs VALUES (800011, 'completed', '2026-11-10T10:01:00Z', '2026-11-10T10:01:01Z');
                 INSERT INTO import_runs VALUES (800012, 'completed', '2026-11-10T10:02:00Z', '2026-11-10T10:02:01Z');",
            )
            .unwrap();
        let after = completed_import_revision_for_connection(&connection).unwrap();
        assert!(parse_revision(&after).is_some_and(|parsed| parsed.maximum_id == 800012));

        crate::own_catalog_imports::record(&[800011]);
        assert!(!revision_change_is_own_tag_sync(&connection, &before, &after).unwrap());
        crate::own_catalog_imports::record(&[800012]);
        assert!(revision_change_is_own_tag_sync(&connection, &before, &after).unwrap());

        // A changed artist identity or an unparseable revision always reloads.
        let artists_changed = format!("{after}:artists:2");
        assert!(!revision_change_is_own_tag_sync(&connection, &before, &artists_changed).unwrap());
        assert!(!revision_change_is_own_tag_sync(&connection, "legacy", &after).unwrap());
    }

    #[test]
    fn embedded_cover_candidates_stay_within_the_selected_album() {
        let connection = Connection::open_in_memory().unwrap();
        connection
            .execute_batch(
                "CREATE TABLE tracks (id INTEGER, album_id TEXT, file_path TEXT, filename TEXT);",
            )
            .unwrap();
        let root =
            std::env::temp_dir().join(format!("aurora-cover-candidates-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("cover.mp3"), b"fixture").unwrap();
        for (id, album, filename) in [
            (1, "selected", "missing.mp3"),
            (2, "selected", "../cover.mp3"),
            (3, "selected", "cover.mp3"),
            (4, "other", "cover.mp3"),
        ] {
            connection
                .execute(
                    "INSERT INTO tracks VALUES (?1, ?2, ?3, ?4)",
                    params![id, album, root.to_str().unwrap(), filename],
                )
                .unwrap();
        }
        assert_eq!(
            embedded_cover_candidates_from_connection(&connection, "selected").unwrap(),
            vec![root.join("cover.mp3")]
        );
        assert!(
            embedded_cover_candidates_from_connection(&connection, "absent")
                .unwrap()
                .is_empty()
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn first_cover_does_not_require_an_existing_archive_entry() {
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch(
            "CREATE TABLE album_covers (album_id TEXT, cache_path TEXT, mime_type TEXT, file_size_bytes INTEGER);
             INSERT INTO album_covers VALUES ('empty', 'missing.png', 'image/png', 0);",
        ).unwrap();
        let missing_root = Path::new("missing-cover-archive");
        for album_id in ["new", "empty"] {
            assert!(
                cover_archive_entry(&connection, album_id, missing_root)
                    .unwrap()
                    .is_none()
            );
        }
        connection
            .execute_batch(
                "INSERT INTO album_covers VALUES ('indexed', 'missing.png', 'image/png', 100);",
            )
            .unwrap();
        assert!(cover_archive_entry(&connection, "indexed", missing_root).is_err());
    }

    #[test]
    fn cover_index_errors_are_not_treated_as_absent_artwork() {
        let connection = Connection::open_in_memory().unwrap();
        let Err(error) = cover_archive_entry(&connection, "album", Path::new(".")) else {
            panic!("missing schema must fail");
        };
        assert!(error.contains("Could not read the album-cover archive index"));
    }

    #[test]
    fn snapshot_reuses_catalog_totals_until_the_import_revision_changes() {
        let connection = Connection::open_in_memory().expect("in-memory database");
        connection
            .execute_batch(
                r#"
                CREATE TABLE tracks (
                  id INTEGER PRIMARY KEY, album_id TEXT, title TEXT, album_artist_display TEXT,
                  display_artist TEXT, album TEXT, release_year INTEGER, normalized_rating INTEGER, rating_raw TEXT,
                  love TEXT,
                  time_seconds INTEGER, canonical_genre TEXT, file_path TEXT, filename TEXT,
                  import_run_id INTEGER NOT NULL, year INTEGER, publisher TEXT
                );
                CREATE TABLE albums (
                  album_artist_display TEXT, canonical_genre TEXT, total_tracks INTEGER NOT NULL
                );
                CREATE TABLE import_runs (
                  id INTEGER PRIMARY KEY, started_at TEXT NOT NULL, completed_at TEXT, status TEXT NOT NULL
                );
                CREATE TABLE lastfm_track_popularity (
                  artist_key TEXT, track_key TEXT, play_count INTEGER,
                  PRIMARY KEY (artist_key, track_key)
                );
                INSERT INTO albums VALUES ('Sigur Rós', 'Post-rock', 1);
                INSERT INTO import_runs VALUES (52, '2026-08-24T10:00:00Z', '2026-08-24T10:01:00Z', 'completed');
                INSERT INTO tracks VALUES (7, 'album-7', 'Sæglópur', 'Sigur Rós', NULL, 'Takk...', 2005, 100, '5', 'L', 473, 'Post-rock', 'H:\Music\Sigur Rós', '01 Sæglópur.mp3', 52, 2005, NULL);
                "#,
            )
            .expect("fixture schema");
        let summary = || {
            query_snapshot(&connection, "totals.sqlite3".to_owned(), None)
                .expect("snapshot")
                .summary
        };
        let first = summary();
        assert_eq!(
            (first.songs, first.albums, first.artists, first.genres),
            (1, 1, 1, 1)
        );
        assert_eq!((first.loved, first.rated), (1, 1));

        // Written without completing an import run: cached totals stay, ratings are live.
        connection
            .execute_batch(
                r#"
                INSERT INTO albums VALUES ('Múm', 'Electronic', 1);
                INSERT INTO tracks VALUES (8, 'album-8', 'Green Grass', 'Múm', NULL, 'Finally We Are No One', 2002, 80, '4', 'L', 300, 'Electronic', 'H:\Music\Múm', '01 Green Grass.mp3', 52, 2002, NULL);
                "#,
            )
            .expect("unrevisioned write");
        let cached = summary();
        assert_eq!(
            (cached.songs, cached.albums, cached.artists, cached.genres),
            (1, 1, 1, 1)
        );
        assert_eq!((cached.loved, cached.rated), (2, 2));

        // A completed import moves the revision and refreshes the totals.
        connection
            .execute(
                "INSERT INTO import_runs VALUES (53, '2026-08-25T10:00:00Z', '2026-08-25T10:01:00Z', 'completed')",
                [],
            )
            .expect("complete an import");
        let refreshed = summary();
        assert_eq!(
            (
                refreshed.songs,
                refreshed.albums,
                refreshed.artists,
                refreshed.genres
            ),
            (2, 2, 2, 2)
        );

        // Totals older than the safety limit are recomputed even without a new revision.
        connection
            .execute_batch("INSERT INTO albums VALUES ('Amiina', 'Post-rock', 0);")
            .expect("unrevisioned album");
        assert_eq!(summary().albums, 2);
        with_catalog_totals_cache(|cache| {
            let cached = cache.as_mut().expect("cached totals");
            cached.computed -= CATALOG_TOTALS_MAX_AGE + Duration::from_secs(1);
        });
        assert_eq!(summary().albums, 3);
    }

    #[test]
    fn snapshot_maps_musicbee_values_without_writing() {
        let connection = Connection::open_in_memory().expect("in-memory database");
        connection
            .execute_batch(
                r#"
                CREATE TABLE tracks (
                  id INTEGER PRIMARY KEY, album_id TEXT, title TEXT, album_artist_display TEXT,
                  display_artist TEXT, album TEXT, release_year INTEGER, normalized_rating INTEGER, rating_raw TEXT,
                  love TEXT,
                  time_seconds INTEGER, canonical_genre TEXT, file_path TEXT, filename TEXT,
                  import_run_id INTEGER NOT NULL, year INTEGER, publisher TEXT
                );
                CREATE TABLE albums (
                  album_artist_display TEXT, canonical_genre TEXT, total_tracks INTEGER NOT NULL
                );
                CREATE TABLE import_runs (
                  id INTEGER PRIMARY KEY,
                  started_at TEXT NOT NULL,
                  completed_at TEXT,
                  status TEXT NOT NULL
                );
                CREATE TABLE lastfm_track_popularity (
                  artist_key TEXT, track_key TEXT, play_count INTEGER,
                  PRIMARY KEY (artist_key, track_key)
                );
                INSERT INTO albums VALUES ('Sigur Rós', 'Post-rock', 2);
                INSERT INTO import_runs VALUES (
                  52,
                  '2026-08-24T10:00:00Z',
                  '2026-08-24T10:01:00Z',
                  'completed'
                );
                INSERT INTO tracks VALUES (7, 'album-7', 'Sæglópur', 'Sigur Rós', 'Jónsi', 'Takk...', 2005, 100, '5', 'L', 473, 'Post-rock', 'H:\Music\Sigur Rós', '01 Sæglópur.mp3', 52, 2005, 'EMI');
                INSERT INTO tracks VALUES (8, 'album-7', 'Hoppípolla', 'Sigur Rós', 'Sigur Rós', 'Takk...', 2005, NULL, '4.5', NULL, 268, 'Post-rock', 'H:\Music\Sigur Rós', '02 Hoppípolla.mp3', 52, 2005, 'EMI');
                INSERT INTO lastfm_track_popularity VALUES ('sigur rós', 'sæglópur', 42);
                "#,
            )
            .expect("fixture schema");

        let snapshot =
            query_snapshot(&connection, "fixture.sqlite3".to_owned(), None).expect("snapshot");

        assert_eq!(snapshot.summary.songs, 2);
        assert_eq!(snapshot.summary.loved, 1);
        assert_eq!(snapshot.summary.rated, 1);
        assert_eq!(snapshot.artists[0].name, "Sigur Rós");
        assert_eq!(snapshot.tracks[0].album_id.as_deref(), Some("album-7"));
        assert_eq!(snapshot.tracks[0].display_artist.as_deref(), Some("Jónsi"));
        assert_eq!(snapshot.tracks[0].publisher.as_deref(), Some("EMI"));
        assert_eq!(snapshot.tracks[0].rating, Some(5.0));
        assert!(snapshot.tracks[0].loved);
        assert_eq!(snapshot.tracks[0].play_count, Some(42));
        assert_eq!(
            snapshot.tracks[0].track_key,
            "h:\\music\\sigur rós\\01 sæglópur.mp3"
        );
        assert!(verify_track_identity(snapshot.tracks[0].clone(), "wrong-track-key").is_err());
        assert_eq!(snapshot.catalog_revision, "1:52:2026-08-24T10:01:00Z");
        let stable_track = load_track_by_stable_key(&connection, &snapshot.tracks[0].track_key)
            .expect("stable-key lookup");
        assert_eq!(stable_track.id, "7");
        assert_eq!(stable_track.display_artist.as_deref(), Some("Jónsi"));
        connection
            .execute(
                "UPDATE tracks SET file_path = 'H:/MUSIC/Sigur Rós' WHERE id = 7",
                [],
            )
            .expect("alternate path spelling");
        assert_eq!(
            load_track_by_stable_key(&connection, &snapshot.tracks[0].track_key)
                .expect("slash-normalized stable-key lookup")
                .id,
            "7"
        );

        let mut rebound = snapshot.tracks[0].clone();
        rebound.id = "fresh-id".to_owned();
        let mut stale_tag_update = snapshot.tracks[0].clone();
        stale_tag_update.id = "old-id".to_owned();
        stale_tag_update.rating = Some(3.5);
        stale_tag_update.love_state = LoveState::Banned;
        stale_tag_update.loved = false;
        rebound.apply_tag_projection(&stale_tag_update);
        assert_eq!(rebound.id, "fresh-id");
        assert_eq!(rebound.rating, Some(3.5));
        assert_eq!(rebound.love_state, LoveState::Banned);
    }

    #[test]
    fn inline_tag_projection_preserves_metadata_from_a_full_editor_save() {
        let mut edited = TrackSummary {
            artist_id: None,
            id: "fresh-id".to_owned(),
            track_key: "d:\\music\\track.mp3".to_owned(),
            album_id: Some("fresh-album".to_owned()),
            title: "Edited title".to_owned(),
            artist: "Edited album artist".to_owned(),
            display_artist: Some("Edited artist".to_owned()),
            album: "Edited album".to_owned(),
            release_year: Some(2026),
            original_year: Some(2025),
            publisher: None,
            rating: None,
            loved: false,
            love_state: LoveState::Neutral,
            tag_sync_state: None,
            can_undo_tag_edit: false,
            duration_seconds: Some(180),
            genre: Some("Pop".to_owned()),
            play_count: None,
            track_number: Some(1),
            track_total: Some(10),
            disc_number: Some(1),
            disc_total: Some(1),
            directory: "D:\\MUSIC".to_owned(),
            filename: "track.mp3".to_owned(),
            catalog_import_run_id: 1,
            registered_plays: None,
        };
        let mut stale_rating_update = edited.clone();
        stale_rating_update.title = "Stale title".to_owned();
        stale_rating_update.artist = "Stale album artist".to_owned();
        stale_rating_update.display_artist = Some("Stale artist".to_owned());
        stale_rating_update.album = "Stale album".to_owned();
        stale_rating_update.rating = Some(4.5);
        stale_rating_update.tag_sync_state = Some(TagSyncState::PendingImport);
        stale_rating_update.can_undo_tag_edit = true;

        edited.apply_inline_tag_projection(&stale_rating_update);

        assert_eq!(edited.title, "Edited title");
        assert_eq!(edited.artist, "Edited album artist");
        assert_eq!(edited.display_artist.as_deref(), Some("Edited artist"));
        assert_eq!(edited.album, "Edited album");
        assert_eq!(edited.rating, Some(4.5));
        assert_eq!(edited.tag_sync_state, Some(TagSyncState::PendingImport));
        assert!(edited.can_undo_tag_edit);
    }

    #[test]
    fn snapshot_counts_pending_overlay_from_untouched_folder_after_targeted_import() {
        let connection = Connection::open_in_memory().expect("in-memory database");
        connection
            .execute_batch(
                r#"
                CREATE TABLE tracks (
                  id INTEGER PRIMARY KEY, album_id TEXT, title TEXT, album_artist_display TEXT,
                  display_artist TEXT, album TEXT, release_year INTEGER, normalized_rating INTEGER,
                  rating_raw TEXT, love TEXT, time_seconds INTEGER, canonical_genre TEXT,
                  file_path TEXT, filename TEXT, import_run_id INTEGER NOT NULL,
                  year INTEGER, publisher TEXT
                );
                CREATE TABLE albums (
                  album_artist_display TEXT, canonical_genre TEXT, total_tracks INTEGER NOT NULL
                );
                CREATE TABLE import_runs (
                  id INTEGER PRIMARY KEY,
                  started_at TEXT NOT NULL,
                  completed_at TEXT,
                  status TEXT NOT NULL
                );
                CREATE TABLE lastfm_track_popularity (
                  artist_key TEXT, track_key TEXT, play_count INTEGER,
                  PRIMARY KEY (artist_key, track_key)
                );

                INSERT INTO albums VALUES ('Artist A', 'Pop', 1);
                INSERT INTO albums VALUES ('Artist B', 'Rock', 1);
                INSERT INTO import_runs VALUES (
                  52, '2026-08-24T10:00:00Z', '2026-08-24T10:01:00Z', 'completed'
                );
                INSERT INTO import_runs VALUES (
                  53, '2026-08-24T10:02:00Z', '2026-08-24T10:03:00Z', 'completed'
                );
                INSERT INTO tracks VALUES (
                  1, 'album-a', 'Track A', 'Artist A', 'Artist A', 'Album A', 2020,
                  NULL, NULL, NULL, 180, 'Pop', 'H:\Music\Artist A\Album A', 'Track A.mp3', 52,
                  2020, 'Publisher A'
                );
                INSERT INTO tracks VALUES (
                  2, 'album-b', 'Track B', 'Artist B', 'Artist B', 'Album B', 2021,
                  NULL, NULL, NULL, 190, 'Rock', 'H:\Music\Artist B\Album B', 'Track B.mp3', 53,
                  2021, 'Publisher B'
                );
                "#,
            )
            .expect("fixture schema");

        let state_path = std::env::temp_dir().join(format!(
            "aurora-targeted-import-overlay-{}-{}.sqlite3",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos(),
        ));
        let store = StateStore::new(state_path.clone()).expect("state store");
        let directory = r"H:\Music\Artist A\Album A";
        let filename = "Track A.mp3";
        let track_key = normalize_track_key(directory, filename);
        let catalog_values = TagValues {
            rating: None,
            love_state: LoveState::Neutral,
            release_year: Some(2020),
        };
        let desired_values = TagValues {
            rating: Some(4.5),
            love_state: LoveState::Loved,
            release_year: Some(2020),
        };
        store
            .upsert_overlay(
                &track_key,
                directory,
                filename,
                &catalog_values,
                &desired_values,
                52,
                Some(1),
            )
            .expect("pending edit for untouched folder");

        let snapshot = query_snapshot(&connection, "fixture.sqlite3".to_owned(), Some(&store))
            .expect("snapshot after targeted import");

        assert_eq!(snapshot.catalog_revision, "2:53:2026-08-24T10:03:00Z");
        assert_eq!(snapshot.summary.loved, 1);
        assert_eq!(snapshot.summary.rated, 1);
        let overlays = store
            .overlays_for_keys(std::slice::from_ref(&track_key))
            .expect("remaining overlay");
        assert_eq!(overlays.len(), 1);
        assert_eq!(overlays[0].catalog_import_run_id, 52);

        drop(store);
        let _ = std::fs::remove_file(state_path);
    }

    #[test]
    fn reconciliation_excludes_overlay_when_catalog_track_is_missing() {
        let connection = Connection::open_in_memory().expect("in-memory database");
        connection
            .execute_batch(
                r#"
                CREATE TABLE tracks (
                  normalized_rating INTEGER, rating_raw TEXT, love TEXT, release_year INTEGER,
                  import_run_id INTEGER NOT NULL, file_path TEXT, filename TEXT
                );
                "#,
            )
            .expect("fixture schema");
        let state_path = std::env::temp_dir().join(format!(
            "aurora-missing-track-overlay-{}-{}.sqlite3",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos(),
        ));
        let store = StateStore::new(state_path.clone()).expect("state store");
        let track_key = r"h:\music\missing\track.mp3";
        store
            .upsert_overlay(
                track_key,
                r"H:\Music\Missing",
                "Track.mp3",
                &TagValues {
                    rating: None,
                    love_state: LoveState::Neutral,
                    release_year: Some(2020),
                },
                &TagValues {
                    rating: Some(4.5),
                    love_state: LoveState::Loved,
                    release_year: Some(2020),
                },
                52,
                Some(1),
            )
            .expect("pending edit for missing track");

        assert_eq!(
            reconcile_all_overlays(&connection, &store).expect("reconcile missing track"),
            (0, 0)
        );
        assert_eq!(
            store
                .overlays_for_keys(&[track_key.to_owned()])
                .expect("preserved missing-track overlay")
                .len(),
            1
        );

        drop(store);
        let _ = std::fs::remove_file(state_path);
    }

    #[test]
    fn completed_import_revision_ignores_unfinished_runs() {
        let connection = Connection::open_in_memory().expect("in-memory database");
        connection
            .execute_batch(
                r#"
                CREATE TABLE import_runs (
                  id INTEGER PRIMARY KEY,
                  started_at TEXT NOT NULL,
                  completed_at TEXT,
                  status TEXT NOT NULL
                );
                INSERT INTO import_runs VALUES (
                  51, '2026-08-24T09:59:00Z', NULL, 'failed'
                );
                INSERT INTO import_runs VALUES (
                  52, '2026-08-24T10:00:00Z', '2026-08-24T10:01:00Z', 'completed'
                );
                INSERT INTO import_runs VALUES (
                  53, '2026-08-24T10:02:00Z', NULL, 'running'
                );
                INSERT INTO import_runs VALUES (
                  50, '2026-08-24T10:03:00Z', NULL, 'completed'
                );
                "#,
            )
            .expect("fixture schema");

        assert_eq!(
            completed_import_revision_for_connection(&connection).expect("completed revision"),
            "2:52:2026-08-24T10:03:00Z"
        );
        // Minimal schemas without added/removed counters fall back cleanly.
        assert_eq!(
            structural_import_revision_for_connection(&connection).expect("fallback revision"),
            "2:52:2026-08-24T10:03:00Z"
        );
    }

    #[test]
    fn structural_import_revision_ignores_metadata_only_sync_runs() {
        let connection = Connection::open_in_memory().expect("in-memory database");
        connection
            .execute_batch(
                r#"
                CREATE TABLE import_runs (
                  id INTEGER PRIMARY KEY,
                  started_at TEXT NOT NULL,
                  completed_at TEXT,
                  status TEXT NOT NULL,
                  added_tracks INTEGER,
                  changed_tracks INTEGER,
                  removed_tracks INTEGER,
                  added_albums INTEGER,
                  changed_albums INTEGER,
                  removed_albums INTEGER
                );
                INSERT INTO import_runs VALUES
                  (10, '2026-08-24T09:00:00Z', '2026-08-24T09:01:00Z', 'completed', 12, 0, 0, 1, 0, 0),
                  (11, '2026-08-24T09:05:00Z', '2026-08-24T09:05:05Z', 'completed', 0, 12, 0, 0, 1, 0),
                  (12, '2026-08-24T09:06:00Z', NULL, 'running', 5, 0, 0, 1, 0, 0);
                "#,
            )
            .expect("fixture schema");

        let before =
            structural_import_revision_for_connection(&connection).expect("structural revision");
        assert_eq!(before, "s:1:10:2026-08-24T09:01:00Z");

        // Another tag-only sync bumps completed_import_revision, not structural_import_revision.
        connection
            .execute(
                "INSERT INTO import_runs VALUES (13, '2026-08-24T09:07:00Z', '2026-08-24T09:07:02Z', 'completed', 0, 17, 0, 0, 0, 0)",
                [],
            )
            .expect("insert tag sync");
        assert_eq!(
            structural_import_revision_for_connection(&connection).expect("still unchanged"),
            before
        );

        // Removing a track changes structural_import_revision.
        connection
            .execute(
                "INSERT INTO import_runs VALUES (14, '2026-08-24T09:08:00Z', '2026-08-24T09:08:05Z', 'completed', 0, 0, 1, 0, 0, 0)",
                [],
            )
            .expect("insert removal");
        assert_eq!(
            structural_import_revision_for_connection(&connection).expect("updated revision"),
            "s:2:14:2026-08-24T09:08:05Z"
        );
    }

    #[test]
    fn completed_import_revision_changes_when_imports_finish_out_of_id_order() {
        let connection = Connection::open_in_memory().expect("in-memory database");
        connection
            .execute_batch(
                r#"
                CREATE TABLE import_runs (
                  id INTEGER PRIMARY KEY,
                  started_at TEXT NOT NULL,
                  completed_at TEXT,
                  status TEXT NOT NULL
                );
                INSERT INTO import_runs VALUES (
                  52, '2026-08-24T10:00:00Z', NULL, 'running'
                );
                INSERT INTO import_runs VALUES (
                  53, '2026-08-24T10:01:00Z', '2026-08-24T10:02:00Z', 'completed'
                );
                "#,
            )
            .expect("fixture schema");

        let revision_after_newer = completed_import_revision_for_connection(&connection)
            .expect("newer completion revision");

        connection
            .execute(
                "UPDATE import_runs
                 SET status = 'completed', completed_at = '2026-08-24T10:03:00Z'
                 WHERE id = 52",
                [],
            )
            .expect("complete older import last");

        let revision_after_older = completed_import_revision_for_connection(&connection)
            .expect("older completion revision");
        assert_ne!(revision_after_older, revision_after_newer);
        assert_eq!(revision_after_older, "2:53:2026-08-24T10:03:00Z");
    }

    #[test]
    fn album_tag_resolver_is_not_limited_to_the_ui_page_size() {
        let connection = Connection::open_in_memory().expect("in-memory database");
        connection
            .execute_batch(
                r#"
                CREATE TABLE tracks (
                  id INTEGER PRIMARY KEY, album_id TEXT, title TEXT,
                  album_artist_display TEXT, display_artist TEXT, album TEXT,
                  release_year INTEGER, normalized_rating INTEGER, rating_raw TEXT,
                  love TEXT, time_seconds INTEGER, canonical_genre TEXT,
                  file_path TEXT, filename TEXT, import_run_id INTEGER NOT NULL,
                  year INTEGER, publisher TEXT, track_number INTEGER, disc_number INTEGER
                );
                CREATE TABLE lastfm_track_popularity (
                  artist_key TEXT, track_key TEXT, play_count INTEGER,
                  PRIMARY KEY (artist_key, track_key)
                );
                "#,
            )
            .expect("fixture schema");
        for index in 1..=125_i64 {
            connection
                .execute(
                    r#"
                    INSERT INTO tracks(
                      id, album_id, title, album_artist_display, display_artist, album,
                      file_path, filename, import_run_id, track_number, disc_number
                    ) VALUES (?1, 'album-large', ?2, 'Composer', 'Performer', 'Large Album',
                              'D:\Music\Large Album', ?3, 52, ?1, 1)
                    "#,
                    params![index, format!("Track {index}"), format!("{index:03}.mp3")],
                )
                .expect("insert track");
        }

        let tracks = album_tag_tracks_from_connection(&connection, "album-large")
            .expect("resolve complete album selection");

        assert_eq!(tracks.len(), 125);
        assert_eq!(tracks[0].track_number, Some(1));
        assert_eq!(tracks[124].track_number, Some(125));
    }

    #[test]
    fn stable_track_lookup_does_not_treat_catalog_errors_as_missing_tracks() {
        let connection = Connection::open_in_memory().expect("in-memory database");
        connection
            .execute("CREATE TABLE tracks (id INTEGER PRIMARY KEY)", [])
            .expect("incomplete fixture schema");

        assert!(matches!(
            lookup_track_by_stable_key(&connection, r"h:\music\artist\track.mp3"),
            Err(StableTrackLookupError::Failure(_))
        ));
    }

    #[test]
    fn cached_album_metrics_only_scan_changed_albums() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(
            "CREATE TABLE albums (id TEXT PRIMARY KEY, total_tracks INTEGER, rated_tracks INTEGER);
             CREATE TABLE tracks (id INTEGER PRIMARY KEY, album_id TEXT, file_path TEXT, filename TEXT,
               normalized_rating INTEGER, rating_raw TEXT, love TEXT, time_seconds INTEGER);
             CREATE INDEX idx_tracks_album_id ON tracks(album_id);
             CREATE INDEX idx_tracks_file ON tracks(file_path, filename);
             ATTACH DATABASE ':memory:' AS aurora_state;
             CREATE TABLE aurora_state.tag_overlays (track_key TEXT PRIMARY KEY, directory TEXT,
               filename TEXT, rating REAL, catalog_rating REAL, love_state TEXT);
             WITH RECURSIVE n(x) AS (VALUES(1) UNION ALL SELECT x+1 FROM n WHERE x<2000)
             INSERT INTO albums SELECT CAST(x AS TEXT), 10, 0 FROM n;
             WITH RECURSIVE n(x) AS (VALUES(1) UNION ALL SELECT x+1 FROM n WHERE x<20000)
             INSERT INTO tracks SELECT x, CAST((x-1)/10+1 AS TEXT), 'Music', CAST(x AS TEXT), NULL, '', NULL, 180 FROM n;
             ANALYZE;",
        ).unwrap();
        db.execute_batch(crate::live_genres::SCHEMA).unwrap();
        register_ln_function(&db).unwrap();
        for edited in [false, true] {
            if edited {
                db.execute_batch("INSERT INTO aurora_state.tag_overlays VALUES ('one', 'Music', '1', 5, NULL, 'loved');").unwrap();
            }
            let mut steps = 0;
            for sql in live_album_rating_projection_sql(false)
                .split(';')
                .filter(|sql| !sql.trim().is_empty())
            {
                let mut statement = db.prepare(sql).unwrap();
                statement.execute([]).unwrap();
                steps += statement.get_status(rusqlite::StatementStatus::VmStep);
            }
            assert!(
                steps < 20_000,
                "edited={edited}: {steps} steps scanned unrelated catalog rows"
            );
            let count: i64 = db
                .query_row(
                    "SELECT COUNT(*) FROM temp.aurora_live_album_metrics",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(count, i64::from(edited));
            if edited {
                let metrics: (i64, i64, f64) = db.query_row(
                    "SELECT state.total_tracks, state.rated_tracks, metrics.rating FROM temp.aurora_live_album_rating_state state JOIN temp.aurora_live_album_metrics metrics USING(album_id)",
                    [], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                ).unwrap();
                assert_eq!(metrics, (10, 1, 100.0));
            }
            db.pragma_update(None, "query_only", true).unwrap();
            project_live_album_ratings(&db, false).unwrap();
            assert!(
                db.pragma_query_value(None, "query_only", |row| row.get::<_, bool>(0))
                    .unwrap()
            );
            db.pragma_update(None, "query_only", false).unwrap();
        }
    }

    #[test]
    fn score_genre_search_probes_only_candidate_album_tracks() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(
            "CREATE TABLE albums (id TEXT PRIMARY KEY);
             CREATE TABLE tracks (id INTEGER PRIMARY KEY, album_id TEXT, canonical_genre TEXT);
             CREATE INDEX idx_tracks_album_id ON tracks(album_id);
             WITH RECURSIVE n(x) AS (VALUES(1) UNION ALL SELECT x+1 FROM n WHERE x<10000)
             INSERT INTO tracks SELECT x, 'other', 'Drama' FROM n;
             INSERT INTO albums VALUES ('selected'), ('empty');
             INSERT INTO tracks VALUES (10001, 'selected', 'House'), (10002, NULL, 'Action');
             ANALYZE;",
        )
        .unwrap();
        db.execute_batch(crate::live_genres::SCHEMA).unwrap();
        register_ln_function(&db).unwrap();
        for genre in ["House", "  dRaMa  "] {
            db.execute(
                "UPDATE tracks SET canonical_genre=? WHERE id=10001",
                [genre],
            )
            .unwrap();
            for query in ["genre:scores", "NOT genre:scores"] {
                let mut sql = "SELECT COUNT(*) FROM albums a WHERE a.id='selected'".to_owned();
                let mut params = Vec::new();
                push_album_search_predicates(
                    &mut sql,
                    &mut params,
                    &parse_catalog_search(query).unwrap(),
                );
                let mut statement = db.prepare(&sql).unwrap();
                let count: i64 = statement
                    .query_row(params_from_iter(params), |row| row.get(0))
                    .unwrap();
                assert_eq!(
                    count,
                    i64::from(
                        (genre.trim().eq_ignore_ascii_case("drama")) != query.starts_with("NOT")
                    )
                );
                let steps = statement.get_status(rusqlite::StatementStatus::VmStep);
                assert!(steps < 1000, "{query}: {steps} steps scanned other albums");
            }
        }
    }

    #[test]
    fn album_year_search_builds_one_matching_set_and_preserves_negation() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(
            "CREATE TABLE albums (id TEXT PRIMARY KEY);
             CREATE TABLE tracks (id INTEGER PRIMARY KEY, album_id TEXT, year INTEGER);
             CREATE INDEX idx_tracks_year ON tracks(year);
             CREATE INDEX idx_tracks_album_id ON tracks(album_id);
             WITH RECURSIVE n(x) AS (VALUES(1) UNION ALL SELECT x+1 FROM n WHERE x<1000)
             INSERT INTO albums SELECT CAST(x AS TEXT) FROM n;
             WITH RECURSIVE n(x) AS (VALUES(1) UNION ALL SELECT x+1 FROM n WHERE x<10000)
             INSERT INTO tracks SELECT x, CAST((x-1)/10+1 AS TEXT), 1997 FROM n;
             INSERT INTO albums VALUES ('empty'), ('other');
             INSERT INTO tracks VALUES (10001, 'other', 2000), (10002, NULL, 1997);",
        )
        .unwrap();
        for (query, expected) in [("year:1997", 1000), ("NOT year:1997", 2)] {
            let mut sql = "SELECT COUNT(*) FROM albums a WHERE 1=1".to_owned();
            let mut params = Vec::new();
            push_album_search_predicates(
                &mut sql,
                &mut params,
                &parse_catalog_search(query).unwrap(),
            );
            let mut statement = db.prepare(&sql).unwrap();
            let count: i64 = statement
                .query_row(params_from_iter(params.iter()), |r| r.get(0))
                .unwrap();
            assert_eq!(count, expected, "{query}");
            // Work, rather than wall-clock time, catches repeated per-album scans
            // deterministically even on slow CI machines.
            let steps = statement.get_status(rusqlite::StatementStatus::VmStep);
            assert!(steps < 250_000, "{query} used {steps} VM steps");
        }
    }

    #[test]
    fn fts_query_quotes_boolean_operators_and_bounds_user_terms() {
        assert_eq!(
            parse_catalog_search("white ner star")
                .expect("plain search")
                .plain_fts_query(),
            Some("\"white\"* AND \"ner\"* AND \"star\"*")
        );
        let alternatives = parse_catalog_search("white ner OR star").expect("OR search");
        assert_eq!(alternatives.groups.len(), 1);
        assert_eq!(alternatives.groups[0].alternatives.len(), 2);
        assert_eq!(
            alternatives.fts_only_query(),
            Some("(\"white\"* AND \"ner\"*) OR (\"star\"*)".to_owned())
        );
        assert!(parse_catalog_search("///").is_err());
        assert!(parse_catalog_search(&vec!["term"; 40].join(" ")).is_err());
    }

    #[test]
    fn hot_searches_the_weekly_hot_100_peak() {
        let directory = tempfile::tempdir().unwrap();
        let db = Connection::open(directory.path().join("catalog.sqlite3")).unwrap();
        db.execute_batch(crate::hot_100::tests::CHARTS).unwrap();
        db.execute_batch(
            "CREATE TABLE albums (id TEXT);
             INSERT INTO albums VALUES ('abbey'), ('artist'), ('other');
             CREATE TABLE tracks (id INTEGER, album_id TEXT, display_artist TEXT, title TEXT, billboard_single_rank INTEGER);
             INSERT INTO tracks VALUES
               (1, 'abbey', 'The Beatles', 'Something', 30),
               (2, 'abbey', 'The Beatles', 'Because', NULL),
               (3, 'artist', 'Artist', 'Song', 1),
               (4, 'other', 'Other', 'Song', NULL);",
        )
        .unwrap();
        register_catalog_functions(&db).unwrap();
        let run = |query: &str, album: bool| -> Vec<String> {
            let search = parse_catalog_search(query).unwrap();
            let mut params = Vec::new();
            let mut sql = if album {
                "SELECT a.id FROM albums a WHERE 1=1"
            } else {
                "SELECT CAST(t.id AS TEXT) FROM tracks t WHERE 1=1"
            }
            .to_owned();
            if album {
                push_album_search_predicates(&mut sql, &mut params, &search);
            } else {
                push_track_search_predicates(&mut sql, &mut params, &search);
            }
            db.prepare(&sql)
                .unwrap()
                .query_map(params_from_iter(params.iter()), |row| row.get(0))
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap()
        };
        // The weekly peak, not the annual Billboard rank `sbb:` reads.
        assert_eq!(run("hot:1", true), ["abbey"]);
        assert_eq!(run("sbb:1", true), ["artist"]);
        assert_eq!(run("hot:1", false), ["1"]);
        assert_eq!(run("hot:2..10", true), ["artist"]);
        assert_eq!(run("hot:..10", true), ["abbey", "artist"]);
        assert_eq!(run("hot:2.. AND sbb:1", true), ["artist"]);
        assert_eq!(run("hot:yes", false), ["1", "3"]);
        assert_eq!(run("hot:no", true), ["other"]);
        assert_eq!(run("hot:no", false), ["2", "4"]);
        assert_eq!(run("NOT hot:1", true), ["artist", "other"]);
        assert!(parse_catalog_search("hot:0").is_err());
    }

    /// Checks `hot:` against Chart info on the real library:
    /// `cargo test benchmark_hot_100 -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn benchmark_hot_100_search() {
        let db = open_catalog(&default_catalog_path().unwrap()).unwrap();
        for query in ["hot:1", "hot:1", "hot:no", "sbb:1", "suk:1"] {
            let mut sql = "SELECT COUNT(*) FROM albums a WHERE 1=1".to_owned();
            let mut params = Vec::new();
            push_album_search_predicates(
                &mut sql,
                &mut params,
                &parse_catalog_search(query).unwrap(),
            );
            let start = std::time::Instant::now();
            let count: i64 = db
                .query_row(&sql, params_from_iter(params.iter()), |row| row.get(0))
                .unwrap();
            println!("{query}: {count} albums in {:?}", start.elapsed());
        }
        let songs = db
            .prepare(
                "SELECT display_artist, title, aurora_hot_peak(display_artist, title) FROM tracks
                 WHERE id % 97 = 0 AND aurora_hot_artist(display_artist)",
            )
            .unwrap()
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .unwrap()
            .collect::<Result<Vec<(String, String, Option<i64>)>, _>>()
            .unwrap();
        let mut different = 0;
        for (artist, title, peak) in &songs {
            let shown = crate::charts::track_peaks::hot_100_peak(&db, artist, title);
            if shown != *peak {
                different += 1;
                println!("{artist} - {title}: hot {peak:?}, Chart info {shown:?}");
            }
        }
        println!(
            "{different} of {} songs differ from Chart info",
            songs.len()
        );
    }

    #[test]
    fn extended_search_executes_contextual_ranges_and_status() {
        let db = Connection::open_in_memory().unwrap();
        db.create_scalar_function(
            "unicode_lower",
            1,
            rusqlite::functions::FunctionFlags::SQLITE_DETERMINISTIC,
            |ctx| Ok(ctx.get::<String>(0)?.to_lowercase()),
        )
        .unwrap();
        db.execute_batch("CREATE TABLE albums (id INTEGER, album_artist_display TEXT, total_seconds REAL, effective_album_rating REAL, calculated_album_rating REAL, album_rating REAL, billboard_rank INTEGER, official_uk_rank INTEGER, vg_lista_rank INTEGER);
            CREATE TABLE tracks (id INTEGER, album_id INTEGER, album_artist_display TEXT, time_seconds REAL, billboard_single_rank INTEGER, official_uk_rank INTEGER, vg_lista_rank INTEGER, ti_i_skuddet_rank INTEGER, norsktoppen_rank INTEGER);
            CREATE TABLE musicbrainz_artist_infos (local_artist_key TEXT, artist_type TEXT, life_begin_date TEXT, life_end_date TEXT, life_ended INTEGER);
            INSERT INTO albums VALUES (1, 'Band', 2400, 86.8, NULL, NULL, 5, 5, 5), (2, 'Person', 2641, NULL, NULL, NULL, NULL, 0, -1), (3, 'Unknown', NULL, NULL, NULL, NULL, 0, NULL, NULL);
            INSERT INTO tracks VALUES (1, 1, 'Band', 120, 1, 1, 1, 1, 1), (2, 2, 'Person', 2400, NULL, 0, -1, NULL, 0), (3, 3, 'Unknown', NULL, 0, NULL, NULL, 0, NULL);
            INSERT INTO musicbrainz_artist_infos VALUES ('band', 'Group', '1999-01', '2004', 1), ('person', 'Person', '1966', NULL, 0);").unwrap();
        let run = |query: &str, album: bool| -> Vec<i64> {
            let search = parse_catalog_search(query).unwrap();
            let mut sql = if album {
                "SELECT a.id FROM albums a WHERE 1=1"
            } else {
                "SELECT t.id FROM tracks t WHERE 1=1"
            }
            .to_owned();
            let mut params = Vec::new();
            if album {
                push_album_search_predicates(&mut sql, &mut params, &search);
            } else {
                push_track_search_predicates(&mut sql, &mut params, &search);
            }
            db.prepare(&sql)
                .unwrap()
                .query_map(params_from_iter(params.iter()), |r| r.get(0))
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap()
        };
        for album in [false, true] {
            for query in [
                "dissolved:1999..2004",
                "dissolved:..2004",
                "dissolved:2004..",
                "dissolved:yes",
                "founded:1999..2004",
                "founded:..2004",
                "founded:1999..",
                "ar:3..4.34",
                "ar:4.34..",
                "ar:..4.34",
            ] {
                assert_eq!(run(query, album), vec![1], "{query} album={album}");
            }
            for query in ["born:1966..1968", "born:..2004", "born:1966..", "dead:no"] {
                assert_eq!(run(query, album), vec![2], "{query}");
            }
            for query in [
                "dead:yes",
                "dead:1999..2004",
                "dead:..2004",
                "dead:2004..",
                "dissolved:no",
            ] {
                assert!(run(query, album).is_empty(), "{query}");
            }
            for field in ["bb", "uk", "vg"] {
                for suffix in ["yes", "1..5", "..5"] {
                    assert_eq!(run(&format!("{field}:{suffix}"), album), vec![1]);
                }
                assert_eq!(run(&format!("{field}:no"), album), vec![2, 3]);
                assert_eq!(
                    run(&format!("{field}:5.."), album),
                    if album { vec![1] } else { vec![] }
                );
            }
            assert_eq!(
                run("minutes:33..44", album),
                if album { vec![1] } else { vec![2] }
            );
            assert_eq!(
                run("minutes:33..", album),
                if album { vec![1, 2] } else { vec![2] }
            );
            assert_eq!(
                run("minutes:..44", album),
                if album { vec![1] } else { vec![1, 2] }
            );
            assert_eq!(run("bb:no AND born:1966..1968", album), vec![2]);
            assert_eq!(run("bb:yes OR no", album), vec![1, 2, 3]);
            assert_eq!(run("-bb:yes", album), vec![2, 3]);
            assert_eq!(run("ar=4.34", album), vec![1]);
        }
        for field in ["ti", "nt"] {
            for suffix in ["yes", "1..5", "..5", "1.."] {
                assert_eq!(run(&format!("{field}:{suffix}"), false), vec![1]);
            }
            assert_eq!(run(&format!("{field}:no"), false), vec![2, 3]);
            assert!(run(&format!("{field}:yes"), true).is_empty());
        }
        // Singles charts: songs read the singles rank, albums any of their tracks.
        for field in ["sbb", "suk", "svg", "sti", "snt"] {
            for album in [false, true] {
                for suffix in ["yes", "1..5", "..5", "1"] {
                    assert_eq!(
                        run(&format!("{field}:{suffix}"), album),
                        vec![1],
                        "{field}:{suffix}"
                    );
                }
                assert_eq!(run(&format!("{field}:no"), album), vec![2, 3]);
                assert!(run(&format!("{field}:2..10"), album).is_empty());
                assert_eq!(run(&format!("{field}:1 AND minutes:..44"), album), vec![1]);
            }
        }
        db.execute_batch("INSERT INTO tracks VALUES (4, 2, 'Person', 200, 7, NULL, 9, 7, NULL);")
            .unwrap();
        assert_eq!(run("sti:5..10", true), vec![2]);
        assert_eq!(run("sbb:5..10", true), vec![2]);
        assert_eq!(run("svg:5..10", true), vec![2]);
        assert_eq!(run("svg:5..10", false), vec![4]);
        // vg: on Albums still reads the album chart, not the album's singles.
        assert_eq!(run("vg:5..10", true), vec![1]);
        assert_eq!(run("sti:no", true), vec![3]);
        assert!(run("snt:5..10", true).is_empty());
        db.execute_batch("DELETE FROM tracks WHERE id = 4;")
            .unwrap();
        db.execute_batch("UPDATE musicbrainz_artist_infos SET life_end_date = '2004', life_ended = 0 WHERE artist_type = 'Person'; UPDATE musicbrainz_artist_infos SET life_end_date = NULL, life_ended = 0 WHERE artist_type = 'Group';").unwrap();
        for album in [false, true] {
            for query in ["dead:yes", "dead:1999..2004", "dead:..2004", "dead:2004.."] {
                assert_eq!(run(query, album), vec![2]);
            }
            assert_eq!(run("dissolved:no", album), vec![1]);
            assert!(run("dead:no", album).is_empty());
        }
        db.execute_batch(
            "UPDATE musicbrainz_artist_infos SET life_end_date = NULL, life_ended = 1;",
        )
        .unwrap();
        assert_eq!(run("dead:yes", false), vec![2]);
        assert_eq!(run("dissolved:yes", true), vec![1]);
        assert!(run("dead:..2004", false).is_empty());
        assert!(run("dissolved:..2004", true).is_empty());
        db.execute_batch("UPDATE albums SET effective_album_rating = NULL, calculated_album_rating = 86.8 WHERE id = 1;").unwrap();
        assert_eq!(run("ar:4.34", true), vec![1]);
        db.execute_batch(
            "UPDATE albums SET calculated_album_rating = NULL, album_rating = 86.8 WHERE id = 1;",
        )
        .unwrap();
        assert_eq!(run("ar:4.34", false), vec![1]);
        for query in [
            "ar:NaN",
            "ar:5.1",
            "minutes:inf",
            "minutes:-1",
            "bb:0",
            "bb:1.5",
            "born:1966.5",
            "dead:mo",
            "born:yes",
            "ar:..",
            "minutes:44..33",
            "bb:1..2..3",
        ] {
            assert!(parse_catalog_search(query).is_err(), "{query}");
        }
    }

    #[test]
    fn catalog_search_maps_fields_and_exact_years() {
        let search = parse_catalog_search(
            "artist:kiss,aartist:def leppard,album:love gun,genre:hard rock,year:1985,ryear:2025,publisher:la-la land records,title:easy tonight",
        )
        .expect("fielded search");
        let equals_search = parse_catalog_search(
            "artist=kiss,aartist=def leppard,album=love gun,genre=hard rock,year=1985,ryear=2025,publisher=la-la land records,title=easy tonight",
        )
        .expect("equals fielded search");

        assert_eq!(search.groups.len(), 8);
        assert_eq!(equals_search, search);
        assert_eq!(
            search.groups[0].alternatives[0].field,
            CatalogSearchField::Artist
        );
        assert_eq!(
            search.groups[1].alternatives[0].field,
            CatalogSearchField::AlbumArtist
        );
        assert_eq!(
            search.groups[4].alternatives[0].matcher,
            CatalogSearchMatch::YearRange {
                from: Some(1985),
                to: Some(1985)
            }
        );
        assert_eq!(
            search.groups[5].alternatives[0].matcher,
            CatalogSearchMatch::YearRange {
                from: Some(2025),
                to: Some(2025)
            }
        );
        assert!(parse_catalog_search("year:not-a-year").is_err());
        assert!(parse_catalog_search("artist:").is_err());
    }

    #[test]
    fn catalog_search_parses_album_completeness_and_love() {
        let search = parse_catalog_search("cr=80,love=1").expect("album metric search");
        let colon_search = parse_catalog_search("cr:80,love:1").expect("colon album metric search");
        assert_eq!(search.groups.len(), 2);
        assert_eq!(colon_search, search);
        assert_eq!(
            search.groups[0].alternatives[0],
            CatalogSearchAlternative {
                field: CatalogSearchField::Completeness,
                matcher: CatalogSearchMatch::CompletenessRange {
                    from: Some(80),
                    to: Some(80),
                },
            }
        );
        let up_to = parse_catalog_search("cr:..85").expect("open completeness range");
        assert_eq!(
            up_to.groups[0].alternatives[0].matcher,
            CatalogSearchMatch::CompletenessRange {
                from: None,
                to: Some(85),
            }
        );
        let zero_to = parse_catalog_search("cr:0..85").expect("zero-based completeness range");
        assert_eq!(
            zero_to.groups[0].alternatives[0].matcher,
            CatalogSearchMatch::CompletenessRange {
                from: Some(0),
                to: Some(85),
            }
        );
        let full = parse_catalog_search("cr:100").expect("exact full completeness");
        assert_eq!(
            full.groups[0].alternatives[0].matcher,
            CatalogSearchMatch::CompletenessRange {
                from: Some(100),
                to: Some(100),
            }
        );
        assert_eq!(
            search.groups[1].alternatives[0],
            CatalogSearchAlternative {
                field: CatalogSearchField::Love,
                matcher: CatalogSearchMatch::LovedTracksRange {
                    from: Some(1),
                    to: None,
                },
            }
        );
        let range_search =
            parse_catalog_search("cr:50..80,love:1..3").expect("album metric ranges");
        assert_eq!(
            range_search.groups[0].alternatives[0].matcher,
            CatalogSearchMatch::CompletenessRange {
                from: Some(50),
                to: Some(80),
            }
        );
        assert_eq!(
            range_search.groups[1].alternatives[0].matcher,
            CatalogSearchMatch::LovedTracksRange {
                from: Some(1),
                to: Some(3),
            }
        );
        assert!(parse_catalog_search("cr=101").is_err());
        assert!(parse_catalog_search("cr=80.5").is_err());
        assert!(parse_catalog_search("love=2").is_err());
        assert!(parse_catalog_search("cr:80..50").is_err());
        assert!(parse_catalog_search("love:..").is_err());
    }

    #[test]
    fn catalog_search_parses_exact_genre_counts() {
        let range = |query: &str| match &parse_catalog_search(query).expect("genres search").groups
            [0]
        .alternatives[0]
            .matcher
        {
            CatalogSearchMatch::GenreCountRange { from, to } => (*from, *to),
            other => panic!("unexpected matcher {other:?}"),
        };
        assert_eq!(range("genres:1"), (Some(1), Some(1)));
        assert_eq!(range("genres:2.."), (Some(2), None));
        assert_eq!(range("genres:0"), (Some(0), Some(0)));
        assert!(parse_catalog_search("genres:x").is_err());
    }

    #[test]
    fn genre_counts_follow_the_one_genre_rule() {
        let connection = Connection::open_in_memory().unwrap();
        crate::live_genres::create_empty_overlay(&connection).unwrap();
        connection
            .execute_batch(
                "CREATE TABLE albums (id TEXT PRIMARY KEY);
                 CREATE TABLE tracks (id INTEGER PRIMARY KEY, album_id TEXT, genre TEXT);
                 INSERT INTO albums VALUES ('one'), ('multi'), ('mixed'), ('case'), ('none');
                 INSERT INTO tracks (album_id, genre) VALUES
                   ('one', 'Rock'), ('one', 'Rock'),
                   ('multi', 'Electro; Dance'), ('multi', 'Electro; Dance'),
                   ('mixed', 'Electro'), ('mixed', 'Pop'), ('mixed', 'Jazz'),
                   ('case', 'Rock'), ('case', ' rock '),
                   ('none', NULL), ('none', '');",
            )
            .unwrap();
        let counts = connection
            .prepare(&format!(
                "SELECT a.id, {} FROM albums a ORDER BY a.id",
                album_genre_count_sql("a")
            ))
            .unwrap()
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
            })
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(
            counts,
            [
                ("case".to_owned(), 1),
                ("mixed".to_owned(), 3),
                ("multi".to_owned(), 2),
                ("none".to_owned(), 0),
                ("one".to_owned(), 1),
            ]
        );
        let track: i64 = connection
            .query_row(
                &format!(
                    "SELECT {} FROM tracks t WHERE t.genre = 'Electro; Dance' LIMIT 1",
                    track_genre_count_sql("t")
                ),
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(track, 2);
    }

    #[test]
    fn catalog_search_parses_single_counts_and_ranges() {
        let range = |query: &str| {
            let search = parse_catalog_search(query).expect("single search");
            assert_eq!(
                search.groups[0].alternatives[0].field,
                CatalogSearchField::Single
            );
            match &search.groups[0].alternatives[0].matcher {
                CatalogSearchMatch::SinglesRange { from, to } => (*from, *to),
                other => panic!("unexpected matcher {other:?}"),
            }
        };
        assert_eq!(range("single:1"), (Some(1), None));
        assert_eq!(range("single:0"), (Some(0), Some(0)));
        assert_eq!(range("single:3.."), (Some(3), None));
        assert_eq!(range("single:2..5"), (Some(2), Some(5)));
        assert_eq!(range("single:..3"), (None, Some(3)));
        assert_eq!(range("single=1"), (Some(1), None));
        assert_eq!(range("singles:3.."), (Some(3), None));
        assert_eq!(
            parse_catalog_search("single:1").expect("single"),
            parse_catalog_search("singles:1").expect("singles alias")
        );
        assert!(parse_catalog_search("single:2").is_err());
        assert!(parse_catalog_search("single:5..2").is_err());
        assert!(parse_catalog_search("single:..").is_err());
        assert!(parse_catalog_search("single:x").is_err());
        let message = parse_catalog_search("single:2").expect_err("shorthand is 0 or 1");
        assert!(message.contains("single:1..3"), "{message}");
    }

    #[test]
    fn catalog_search_parses_closed_open_and_inherited_year_ranges() {
        let search = parse_catalog_search("year:1985..1987 OR 1990..1992,ryear:..1987 OR 1995..")
            .expect("year range search");

        assert_eq!(search.groups.len(), 2);
        assert_eq!(
            search.groups[0].alternatives[0].matcher,
            CatalogSearchMatch::YearRange {
                from: Some(1985),
                to: Some(1987)
            }
        );
        assert_eq!(
            search.groups[0].alternatives[1].matcher,
            CatalogSearchMatch::YearRange {
                from: Some(1990),
                to: Some(1992)
            }
        );
        assert_eq!(
            search.groups[1].alternatives[0].matcher,
            CatalogSearchMatch::YearRange {
                from: None,
                to: Some(1987)
            }
        );
        assert_eq!(
            search.groups[1].alternatives[1].matcher,
            CatalogSearchMatch::YearRange {
                from: Some(1995),
                to: None
            }
        );

        assert!(parse_catalog_search("year:1987..1985").is_err());
        assert!(parse_catalog_search("ryear:..").is_err());
        assert!(parse_catalog_search("year:1985..1987..1989").is_err());
    }

    #[test]
    fn catalog_search_inherits_or_fields_and_negates_groups() {
        let search = parse_catalog_search(
            "genre:hard rock OR heavy metal OR AOR NOT aartist:bon jovi OR def leppard OR \"Kiss\"",
        )
        .expect("boolean search");

        assert_eq!(search.groups.len(), 2);
        assert!(!search.groups[0].negated);
        assert!(search.groups[1].negated);
        assert!(
            search.groups[0]
                .alternatives
                .iter()
                .all(|alternative| alternative.field == CatalogSearchField::Genre)
        );
        assert!(
            search.groups[1]
                .alternatives
                .iter()
                .all(|alternative| alternative.field == CatalogSearchField::AlbumArtist)
        );
        assert_eq!(
            search.groups[1].alternatives[2].matcher,
            CatalogSearchMatch::Exact("Kiss".to_owned())
        );

        let negative = parse_catalog_search("genre:synthpop,-aartist:madonna")
            .expect("negative prefix search");
        assert_eq!(negative.groups.len(), 2);
        assert!(negative.groups[1].negated);
        assert!(parse_catalog_search("genre:rock OR").is_err());
        assert!(parse_catalog_search("aartist:\"Kiss").is_err());
    }

    #[test]
    fn catalog_search_expands_the_music_library_scores_group() {
        let search = parse_catalog_search("genre:scores OR synthpop").expect("scores search");
        assert_eq!(
            search.groups[0].alternatives[0].matcher,
            CatalogSearchMatch::ScoreGenreGroup
        );
        assert!(matches!(
            search.groups[0].alternatives[1].matcher,
            CatalogSearchMatch::Prefix(_)
        ));

        let exact = parse_catalog_search("genre:\"scores\"").expect("exact scores search");
        assert_eq!(
            exact.groups[0].alternatives[0].matcher,
            CatalogSearchMatch::Exact("scores".to_owned())
        );

        let quoted_artist = parse_catalog_search("aartist:\"\"\"Weird Al\"\" Yankovic\"")
            .expect("quoted exact artist search");
        assert_eq!(
            quoted_artist.groups[0].alternatives[0].matcher,
            CatalogSearchMatch::Exact("\"Weird Al\" Yankovic".to_owned())
        );
    }

    #[test]
    fn catalog_search_parses_country_prefix_exact_and_inherited_or_values() {
        let search = parse_catalog_search("country:norway OR sweden").expect("country search");
        assert_eq!(search.groups.len(), 1);
        assert_eq!(search.groups[0].alternatives.len(), 2);
        assert!(
            search.groups[0]
                .alternatives
                .iter()
                .all(|alternative| alternative.field == CatalogSearchField::Country)
        );
        assert_eq!(
            search.groups[0].alternatives[0].matcher,
            CatalogSearchMatch::Country {
                value: "norway".to_owned(),
                exact: false,
            }
        );

        let exact = parse_catalog_search("country:\"Norway\"").expect("exact country");
        assert_eq!(
            exact.groups[0].alternatives[0].matcher,
            CatalogSearchMatch::Country {
                value: "Norway".to_owned(),
                exact: true,
            }
        );
    }

    #[test]
    fn artist_origin_keys_use_music_library_unicode_normalization() {
        let connection = Connection::open_in_memory().expect("catalog fixture");
        register_catalog_functions(&connection).expect("Unicode catalog function");
        let key = connection
            .query_row(
                &format!("SELECT {}", artist_key_sql("'ÁRSTÍÐIR'")),
                [],
                |row| row.get::<_, String>(0),
            )
            .expect("normalized artist key");
        assert_eq!(key, "árstíðir");
    }

    #[test]
    fn track_ids_cannot_smuggle_paths_or_sql() {
        assert_eq!(parse_track_id("42").expect("valid identity"), 42);
        assert!(parse_track_id("../42").is_err());
        assert!(parse_track_id("42 OR 1=1").is_err());
    }

    #[test]
    fn stable_track_keys_normalize_windows_case_slashes_and_long_path_prefix() {
        assert_eq!(
            normalize_track_key(r"\\?\H:/MUSIC/KoЯn", " 01 Song.MP3 "),
            "h:\\music\\koяn\\01 song.mp3"
        );
    }

    #[test]
    fn score_credit_search_matches_albums_tracks_and_handles_missing_tables() {
        // Without TMDB tables, prepare_score_credits creates empty views and queries return no matches.
        let empty_db = Connection::open_in_memory().expect("empty fixture");
        register_catalog_functions(&empty_db).expect("functions");
        prepare_score_credits(&empty_db).expect("empty score credits views");
        empty_db
            .execute_batch(
                "CREATE TABLE albums (id TEXT PRIMARY KEY, album TEXT);
                 CREATE TABLE tracks (id INTEGER PRIMARY KEY, album_id TEXT, title TEXT);
                 INSERT INTO albums VALUES ('a1', 'Rocky');
                 INSERT INTO tracks VALUES (1, 'a1', 'Gonna Fly Now');",
            )
            .expect("schema");
        let run_albums = |db: &Connection, query: &str| -> Vec<String> {
            let search = parse_catalog_search(query).expect(query);
            let mut sql = String::from("SELECT a.id FROM albums AS a WHERE 1 = 1");
            let mut params = Vec::new();
            push_album_search_predicates(&mut sql, &mut params, &search);
            sql.push_str(" ORDER BY a.id");
            let mut stmt = db.prepare(&sql).expect("prepare albums");
            stmt.query_map(rusqlite::params_from_iter(params.iter()), |row| row.get(0))
                .expect("query albums")
                .map(|row| row.expect("album id"))
                .collect()
        };
        let run_tracks = |db: &Connection, query: &str| -> Vec<i64> {
            let search = parse_catalog_search(query).expect(query);
            let mut sql = String::from("SELECT t.id FROM tracks AS t WHERE 1 = 1");
            let mut params = Vec::new();
            push_track_search_predicates(&mut sql, &mut params, &search);
            sql.push_str(" ORDER BY t.id");
            let mut stmt = db.prepare(&sql).expect("prepare tracks");
            stmt.query_map(rusqlite::params_from_iter(params.iter()), |row| row.get(0))
                .expect("query tracks")
                .map(|row| row.expect("track id"))
                .collect()
        };
        assert!(run_albums(&empty_db, "actor:sylvester stallone").is_empty());
        assert!(run_albums(&empty_db, "book:yes").is_empty());
        assert!(run_albums(&empty_db, "book:no").is_empty());
        assert_eq!(run_albums(&empty_db, "NOT book:yes"), vec!["a1"]);

        // Now test with populated TMDB tables.
        let db = Connection::open_in_memory().expect("tmdb fixture");
        register_catalog_functions(&db).expect("functions");
        db.execute_batch(
            "CREATE TABLE albums (id TEXT PRIMARY KEY, album TEXT);
             CREATE TABLE tracks (id INTEGER PRIMARY KEY, album_id TEXT, title TEXT);
             CREATE TABLE tmdb_score_matches (
                 album_id TEXT PRIMARY KEY,
                 status TEXT NOT NULL,
                 based_on_book INTEGER NOT NULL DEFAULT 0
             );
             CREATE TABLE tmdb_score_credits (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 album_id TEXT NOT NULL,
                 person_name TEXT NOT NULL,
                 role_group TEXT NOT NULL,
                 job TEXT NOT NULL,
                 billing_order INTEGER NOT NULL DEFAULT 999
             );
             INSERT INTO albums VALUES ('a1', 'Rocky'), ('a2', 'Gladiator'), ('a3', 'Star Wars'), ('a4', 'Arrow'), ('a5', 'Unmatched'), ('a6', 'Pop Album');
             INSERT INTO tracks VALUES (1, 'a1', 'Track 1'), (2, 'a2', 'Track 2'), (3, 'a3', 'Track 3'), (4, 'a4', 'Track 4'), (5, NULL, 'Orphan');
             INSERT INTO tmdb_score_matches VALUES
                 ('a1', 'matched', 0),
                 ('a2', 'matched', 0),
                 ('a3', 'matched', 0),
                 ('a4', 'matched', 1),
                 ('a5', 'unmatched', 0);
             INSERT INTO tmdb_score_credits (album_id, person_name, role_group, job, billing_order) VALUES
                 ('a1', 'Sylvester Stallone', 'actor', 'Actor', 0),
                 ('a1', 'Stellan Skarsgård', 'actor', 'Actor', 1),
                 ('a2', 'Ridley Scott', 'director', 'Director', 0),
                 ('a2', 'Akiva Goldsman', 'writer', 'Screenplay', 1),
                 ('a3', 'George Lucas', 'director', 'Director', 0),
                 ('a3', 'George Lucas', 'writer', 'Writer', 1),
                 ('a4', 'Greg Berlanti', 'creator', 'Creator', 0),
                 ('a5', 'Ghost Actor', 'actor', 'Actor', 0);",
        )
        .expect("tmdb schema");
        prepare_score_credits(&db).expect("score credits views");

        assert_eq!(run_albums(&db, "actor:sylvester stallone"), vec!["a1"]);
        assert_eq!(run_albums(&db, "actor:skarsgard"), vec!["a1"]);
        assert_eq!(run_albums(&db, "actor:\"Stellan Skarsgard\""), vec!["a1"]);
        assert_eq!(run_albums(&db, "director:scott"), vec!["a2"]);
        assert_eq!(run_albums(&db, "writer:\"george lucas\""), vec!["a3"]);
        assert_eq!(run_albums(&db, "writer:goldsman"), vec!["a2"]);
        assert_eq!(run_albums(&db, "screenplay:akiva goldsman"), vec!["a2"]);
        // George Lucas has job 'Writer', not 'Screenplay'.
        assert!(run_albums(&db, "screenplay:george lucas").is_empty());
        assert_eq!(run_albums(&db, "creator:greg berlanti"), vec!["a4"]);
        assert_eq!(run_albums(&db, "book:yes"), vec!["a4"]);
        assert_eq!(run_albums(&db, "book:no"), vec!["a1", "a2", "a3"]);
        // Unmatched TMDB rows never match credits or book:.
        assert!(run_albums(&db, "actor:ghost").is_empty());
        // OR inherits field; Songs matches tracks of qualifying albums and NOT includes orphan tracks.
        assert_eq!(run_albums(&db, "director:scott OR lucas"), vec!["a2", "a3"]);
        assert_eq!(run_tracks(&db, "director:scott"), vec![2]);
        assert_eq!(run_tracks(&db, "NOT book:yes"), vec![1, 2, 3, 5]);
        assert!(parse_catalog_search("book:maybe").is_err());
    }

    #[test]
    fn exact_fts_variant_expansion_and_query_plan() {
        let animal = exact_fts_token_variants("animal", MAX_EXACT_FTS_VARIANTS_PER_TOKEN).unwrap();
        assert_eq!(animal, vec!["animal", "animał", "anımal", "anımał"]);

        let oe = exact_fts_token_variants("oe", MAX_EXACT_FTS_VARIANTS_PER_TOKEN).unwrap();
        assert!(oe.contains(&"oe".to_owned()));
        assert!(oe.contains(&"øe".to_owned()));
        assert!(oe.contains(&"œ".to_owned()));

        let sss = exact_fts_token_variants("sss", MAX_EXACT_FTS_VARIANTS_PER_TOKEN).unwrap();
        assert!(sss.contains(&"sss".to_owned()));
        assert!(sss.contains(&"sß".to_owned()));
        assert!(sss.contains(&"ßs".to_owned()));

        assert!(exact_fts_token_variants("ddddddd", MAX_EXACT_FTS_VARIANTS_PER_TOKEN).is_none());
        assert!(build_exact_fts_query("...", CatalogSearchField::Album).is_none());
        assert_eq!(
            build_exact_fts_query("the the", CatalogSearchField::Album).unwrap(),
            "album : (\"the\" OR \"þe\")"
        );
        assert!(
            build_exact_fts_query("animal", CatalogSearchField::Any)
                .unwrap()
                .starts_with("{display_artist album_artist_display album canonical_genre publisher title} : (")
        );

        let db = Connection::open_in_memory().expect("in-memory sqlite");
        register_catalog_functions(&db).expect("register functions");
        crate::live_genres::create_empty_overlay(&db).expect("empty live genre overlay");
        db.execute_batch(
            "CREATE TABLE albums (id TEXT PRIMARY KEY, album TEXT);
             CREATE TABLE tracks (
               id INTEGER PRIMARY KEY, album_id TEXT, title TEXT, display_artist TEXT,
               album TEXT, album_artist_display TEXT, canonical_genre TEXT, publisher TEXT
             );
             CREATE VIRTUAL TABLE track_search_fts USING fts5(
               track_id UNINDEXED, album_id UNINDEXED, title, display_artist, album,
               album_artist_display, canonical_genre, publisher, file_path, filename,
               tokenize = 'unicode61 remove_diacritics 2'
             );
             INSERT INTO albums VALUES
               ('a1', 'Animal'),
               ('a2', 'Animal Instinct'),
               ('a3', 'Ágætis byrjun'),
               ('a4', 'Drømmesang'),
               ('a5', 'Straße'),
               ('a6', '...');
             INSERT INTO tracks VALUES
               (1, 'a1', 'One', 'Artist', 'Animal', 'Artist', 'Rock', 'Label'),
               (2, 'a2', 'Two', 'Artist', 'Animal Instinct', 'Artist', 'Rock', 'Label'),
               (3, 'a3', 'Sæglópur', 'Sigur Rós', 'Ágætis byrjun', 'Sigur Rós', 'Post-Rock', 'EMI'),
               (4, 'a4', 'Intro', 'Nord', 'Drømmesang', 'Nord', 'Folk', 'Label'),
               (5, 'a5', 'Weg', 'De', 'Straße', 'De', 'Pop', 'Label'),
               (6, 'a6', 'Dots', 'Art', '...', 'Art', 'Noise', 'Label'),
               (7, NULL, 'Animal', 'Orphan', 'Animal', 'Orphan', 'Rock', 'Label');
             INSERT INTO track_search_fts
               SELECT id, album_id, title, display_artist, album, album_artist_display,
                      canonical_genre, publisher, '', ''
               FROM tracks;",
        )
        .expect("fts schema");

        let query_albums = |query: &str| {
            let search = parse_catalog_search(query).unwrap();
            let mut sql = String::from("SELECT a.id FROM albums AS a WHERE 1 = 1");
            let mut params = Vec::new();
            push_album_search_predicates(&mut sql, &mut params, &search);
            sql.push_str(" ORDER BY a.id");
            let mut stmt = db.prepare(&sql).unwrap();
            stmt.query_map(params_from_iter(params.iter()), |row| {
                row.get::<_, String>(0)
            })
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap()
        };

        assert_eq!(query_albums("album:\"animal\""), vec!["a1"]);
        assert_eq!(query_albums("album:\"agaetis byrjun\""), vec!["a3"]);
        assert_eq!(query_albums("album:\"drommesang\""), vec!["a4"]);
        assert_eq!(query_albums("album:\"strasse\""), vec!["a5"]);
        assert_eq!(query_albums("album:\"...\""), vec!["a6"]);
        assert_eq!(query_albums("\"animal\""), vec!["a1"]);
        assert_eq!(query_albums("title:\"saeglopur\""), vec!["a3"]);
        assert_eq!(
            query_albums("album:\"animal\" OR album:\"strasse\""),
            vec!["a1", "a5"]
        );

        let search = parse_catalog_search("album:\"animal\"").unwrap();
        let mut sql = String::from("SELECT a.id FROM albums AS a WHERE 1 = 1");
        let mut params = Vec::new();
        push_album_search_predicates(&mut sql, &mut params, &search);
        let plan = db
            .prepare(&format!("EXPLAIN QUERY PLAN {sql}"))
            .unwrap()
            .query_map(params_from_iter(params.iter()), |row| {
                row.get::<_, String>(3)
            })
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap();
        assert!(
            plan.iter()
                .any(|detail| detail.contains("track_search_fts")),
            "expected FTS5 plan, got {plan:?}"
        );
        assert!(
            plan.iter()
                .all(|detail| !detail.contains("SCAN search_track")),
            "must not scan tracks table, got {plan:?}"
        );
    }
}
