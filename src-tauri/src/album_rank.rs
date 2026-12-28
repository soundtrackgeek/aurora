//! An album's Rank: its place by Album Score among the fully rated albums of its
//! original year and genre pool, and its Artist Rank among the fully rated
//! albums of the same album artist and genre pool. An album still being rated is placed among
//! those finished albums, so both ranks move live as its score does.
//!
//! For both ranks, Scores-umbrella albums are ranked only against other scores,
//! Soundtrack albums only against other soundtracks, and everything else against
//! the rest. Artist Rank spans every year, and appears once at least one track
//! is rated.

use std::collections::{BTreeSet, HashMap};

use rusqlite::{Connection, OptionalExtension, params_from_iter};
use serde::Serialize;

use crate::explorer::AlbumSummary;

/// Both ranks shown for an album: year/pool Rank and artist Rank.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AlbumRanks {
    pub(crate) year_rank: Option<u32>,
    pub(crate) artist_rank: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum RankPool {
    Scores,
    Soundtrack,
    General,
}

pub(crate) fn pool(genre: Option<&str>) -> RankPool {
    let genre = genre.unwrap_or_default().trim().to_lowercase();
    if crate::catalog::SCORE_GENRE_GROUP.contains(&genre.as_str()) {
        RankPool::Scores
    } else if genre == "soundtrack" {
        RankPool::Soundtrack
    } else {
        RankPool::General
    }
}

/// The SQL counterpart of [`pool`] for the albums aliased `alias`, with live
/// genres: 1 for scores, 2 for soundtracks and 0 for everything else.
fn pool_sql(alias: &str) -> String {
    let genre = format!(
        "lower(trim(COALESCE({}, '')))",
        crate::live_genres::album_sql(alias)
    );
    let scores = crate::catalog::SCORE_GENRE_GROUP
        .iter()
        .map(|genre| format!("'{genre}'"))
        .collect::<Vec<_>>()
        .join(", ");
    format!("CASE WHEN {genre} = 'soundtrack' THEN 2 WHEN {genre} IN ({scores}) THEN 1 ELSE 0 END")
}

/// One row per album with an Album Score and an original year: `album_id`,
/// `album_score`, `album_rank` and `final_rank`. `album_rank` is the Rank the
/// album card shows: one more than the fully rated albums of its year and pool
/// with a higher score, so an album still being rated is placed among them.
/// `final_rank` is the same number once every track is rated, NULL before.
/// `rank:`/`sort:rank` and `frank:`/`sort:frank` use them. Reads the catalog
/// connection's live rating projection, which `catalog::prepare` always creates.
pub(crate) fn ranks_sql() -> String {
    // EXCLUDE GROUP leaves out the album and its equal scores: the fully rated
    // albums that remain all score higher.
    format!(
        "SELECT album_id, album_score, album_rank, CASE WHEN complete THEN album_rank END AS final_rank \
         FROM (SELECT album_id, album_score, complete, \
             1 + COALESCE(SUM(complete) OVER (PARTITION BY year, pool ORDER BY album_score DESC \
               RANGE BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW EXCLUDE GROUP), 0) AS album_rank \
           FROM (SELECT ranked_album.id AS album_id, ranked_album.year AS year, \
               CASE WHEN ranked_live.album_id IS NOT NULL THEN ranked_live.album_score \
                    ELSE ranked_album.album_score END AS album_score, \
               CASE WHEN ranked_state.album_id IS NOT NULL \
                    THEN ranked_state.total_tracks > 0 AND ranked_state.rated_tracks >= ranked_state.total_tracks \
                    ELSE ranked_album.total_tracks > 0 AND ranked_album.rated_tracks >= ranked_album.total_tracks END AS complete, \
               {pool} AS pool \
             FROM albums AS ranked_album \
             LEFT JOIN temp.aurora_live_album_metrics AS ranked_live ON ranked_live.album_id = ranked_album.id \
             LEFT JOIN temp.aurora_live_album_rating_state AS ranked_state ON ranked_state.album_id = ranked_album.id \
             WHERE ranked_album.year BETWEEN 1000 AND 2999) \
           WHERE album_score IS NOT NULL)",
        pool = pool_sql("ranked_album"),
    )
}

/// One row per album with an Album Score and at least one rated track:
/// `album_id`, `album_score`, `artist_rank` and `final_artist_rank`.
/// `artist_rank` is the circled Rank on the album cover: one more than the
/// artist's fully rated albums of the same pool with a higher score, so an
/// album still being rated is placed among them without pushing finished albums
/// down.
/// `final_artist_rank` is the same number once every track is rated, NULL
/// before. Uses alias `a` for `albums` so `artist_identity::project_sql`
/// upgrades `artist_key_sql` when artist identities are published.
pub(crate) fn artist_ranks_sql() -> String {
    let artist_key = crate::catalog::artist_key_sql("a.album_artist_display");
    let pool = pool_sql("a");
    format!(
        "SELECT album_id, album_score, artist_rank, CASE WHEN complete THEN artist_rank END AS final_artist_rank \
         FROM (SELECT album_id, album_score, complete, \
             1 + COALESCE(SUM(complete) OVER (PARTITION BY artist_key, pool ORDER BY album_score DESC \
               RANGE BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW EXCLUDE GROUP), 0) AS artist_rank \
           FROM (SELECT a.id AS album_id, \
               {artist_key} AS artist_key, \
               {pool} AS pool, \
               CASE WHEN ranked_live.album_id IS NOT NULL THEN ranked_live.album_score \
                    ELSE a.album_score END AS album_score, \
               CASE WHEN ranked_state.album_id IS NOT NULL THEN ranked_state.rated_tracks \
                    ELSE a.rated_tracks END AS rated_tracks, \
               CASE WHEN ranked_state.album_id IS NOT NULL \
                    THEN ranked_state.total_tracks > 0 AND ranked_state.rated_tracks >= ranked_state.total_tracks \
                    ELSE a.total_tracks > 0 AND a.rated_tracks >= a.total_tracks END AS complete \
             FROM albums AS a \
             LEFT JOIN temp.aurora_live_album_metrics AS ranked_live ON ranked_live.album_id = a.id \
             LEFT JOIN temp.aurora_live_album_rating_state AS ranked_state ON ranked_state.album_id = a.id) \
           WHERE album_score IS NOT NULL AND COALESCE(rated_tracks, 0) > 0)"
    )
}

/// Fully rated albums' IDs and scores by original year and genre pool.
type RankPools = HashMap<(i64, RankPool), Vec<(String, f64)>>;

/// Fully rated albums' IDs and scores by artist key and genre pool.
type ArtistPools = HashMap<(String, RankPool), Vec<(String, f64)>>;

fn rank_year(album: &AlbumSummary) -> Option<i64> {
    album
        .original_year
        .filter(|year| (1000..=2999).contains(year))
}

fn has_temp_table(connection: &Connection, name: &str) -> bool {
    connection
        .query_row(
            "SELECT 1 FROM sqlite_temp_master WHERE type = 'table' AND name = ?1",
            [name],
            |_| Ok(()),
        )
        .optional()
        .ok()
        .flatten()
        .is_some()
}

/// The live score and track-count joins, falling back to the catalog when this
/// connection has not projected saved rating edits.
struct LiveSql {
    joins: String,
    score: &'static str,
    rated: &'static str,
    complete: &'static str,
}

fn live_sql(connection: &Connection) -> LiveSql {
    let mut joins = String::new();
    let score = if has_temp_table(connection, "aurora_live_album_metrics") {
        joins.push_str(" LEFT JOIN temp.aurora_live_album_metrics AS live ON live.album_id = a.id");
        "CASE WHEN live.album_id IS NOT NULL THEN live.album_score ELSE a.album_score END"
    } else {
        "a.album_score"
    };
    let (rated, complete) = if has_temp_table(connection, "aurora_live_album_rating_state") {
        joins.push_str(
            " LEFT JOIN temp.aurora_live_album_rating_state AS state ON state.album_id = a.id",
        );
        (
            "CASE WHEN state.album_id IS NOT NULL THEN state.rated_tracks ELSE a.rated_tracks END",
            "CASE WHEN state.album_id IS NOT NULL \
               THEN state.total_tracks > 0 AND state.rated_tracks >= state.total_tracks \
               ELSE a.total_tracks > 0 AND a.rated_tracks >= a.total_tracks END",
        )
    } else {
        (
            "a.rated_tracks",
            "a.total_tracks > 0 AND a.rated_tracks >= a.total_tracks",
        )
    };
    LiveSql {
        joins,
        score,
        rated,
        complete,
    }
}

/// Every fully rated, scored album of the given years, with live scores, track
/// counts and genres when this connection has projected them.
fn scored_albums(connection: &Connection, years: &BTreeSet<i64>) -> Result<RankPools, String> {
    let mut pools = RankPools::new();
    if years.is_empty() {
        return Ok(pools);
    }
    let live = live_sql(connection);
    let placeholders = vec!["?"; years.len()].join(", ");
    let sql = format!(
        "SELECT a.id, a.year, {genre}, {score} FROM albums AS a{joins} \
         WHERE a.year IN ({placeholders}) AND ({complete})",
        genre = crate::live_genres::album_sql("a"),
        score = live.score,
        joins = live.joins,
        complete = live.complete,
    );
    let mut statement = connection
        .prepare(&sql)
        .map_err(|error| format!("Could not prepare the album ranks: {error}"))?;
    let mut rows = statement
        .query(params_from_iter(years.iter()))
        .map_err(|error| format!("Could not read the album ranks: {error}"))?;
    while let Some(row) = rows
        .next()
        .map_err(|error| format!("Could not read the album ranks: {error}"))?
    {
        let decode = |error: rusqlite::Error| format!("Could not decode the album ranks: {error}");
        let Some(score) = row.get::<_, Option<f64>>(3).map_err(decode)? else {
            continue;
        };
        let genre: Option<String> = row.get(2).map_err(decode)?;
        pools
            .entry((row.get(1).map_err(decode)?, pool(genre.as_deref())))
            .or_default()
            .push((row.get(0).map_err(decode)?, score));
    }
    Ok(pools)
}

/// Artist key for each requested album ID, matching `artist_ranks_sql`.
fn artist_keys_for_albums(
    connection: &Connection,
    album_ids: &[&str],
) -> Result<HashMap<String, String>, String> {
    let mut keys = HashMap::new();
    if album_ids.is_empty() {
        return Ok(keys);
    }
    let key_expr = crate::artist_identity::key_sql(connection, "a.album_artist_display");
    for chunk in album_ids.chunks(500) {
        let placeholders = vec!["?"; chunk.len()].join(", ");
        let sql =
            format!("SELECT a.id, {key_expr} FROM albums AS a WHERE a.id IN ({placeholders})");
        let mut statement = connection
            .prepare(&sql)
            .map_err(|error| format!("Could not prepare album artist keys: {error}"))?;
        let rows = statement
            .query_map(params_from_iter(chunk.iter().copied()), |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(|error| format!("Could not read album artist keys: {error}"))?;
        for row in rows {
            let (id, key) =
                row.map_err(|error| format!("Could not decode album artist keys: {error}"))?;
            keys.insert(id, key);
        }
    }
    Ok(keys)
}

/// Every fully rated, scored album belonging to any of the given artist keys.
fn artist_scored_albums(
    connection: &Connection,
    artist_keys: &BTreeSet<String>,
) -> Result<ArtistPools, String> {
    let mut pools = ArtistPools::new();
    if artist_keys.is_empty() {
        return Ok(pools);
    }
    let live = live_sql(connection);
    let key_expr = crate::artist_identity::key_sql(connection, "a.album_artist_display");
    let keys: Vec<&str> = artist_keys.iter().map(String::as_str).collect();
    for chunk in keys.chunks(500) {
        let placeholders = vec!["?"; chunk.len()].join(", ");
        let sql = format!(
            "SELECT a.id, {key_expr} AS artist_key, {score}, {genre} FROM albums AS a{joins} \
             WHERE ({key_expr}) IN ({placeholders}) AND ({complete})",
            score = live.score,
            genre = crate::live_genres::album_sql("a"),
            joins = live.joins,
            complete = live.complete,
        );
        let mut statement = connection
            .prepare(&sql)
            .map_err(|error| format!("Could not prepare the artist album ranks: {error}"))?;
        let mut rows = statement
            .query(params_from_iter(chunk.iter().copied()))
            .map_err(|error| format!("Could not read the artist album ranks: {error}"))?;
        while let Some(row) = rows
            .next()
            .map_err(|error| format!("Could not read the artist album ranks: {error}"))?
        {
            let decode = |error: rusqlite::Error| {
                format!("Could not decode the artist album ranks: {error}")
            };
            let Some(score) = row.get::<_, Option<f64>>(2).map_err(decode)? else {
                continue;
            };
            let genre: Option<String> = row.get(3).map_err(decode)?;
            pools
                .entry((row.get(1).map_err(decode)?, pool(genre.as_deref())))
                .or_default()
                .push((row.get(0).map_err(decode)?, score));
        }
    }
    Ok(pools)
}

/// Sets `year_rank` (among the original year's fully rated albums in the same
/// genre pool) and `artist_rank` (among the artist's fully rated albums in the
/// same genre pool, once at least one track is rated) on every album.
pub(crate) fn attach(connection: &Connection, albums: &mut [AlbumSummary]) -> Result<(), String> {
    let years = albums
        .iter()
        .filter(|album| album.album_score.is_some())
        .filter_map(rank_year)
        .collect::<BTreeSet<_>>();
    let pools = scored_albums(connection, &years)?;

    let eligible_ids: Vec<&str> = albums
        .iter()
        .filter(|album| album.album_score.is_some() && album.rated_tracks > 0)
        .map(|album| album.id.as_str())
        .collect();
    let album_artist_keys = artist_keys_for_albums(connection, &eligible_ids)?;
    let artist_keys: BTreeSet<String> = album_artist_keys.values().cloned().collect();
    let artist_pools = artist_scored_albums(connection, &artist_keys)?;

    for album in albums {
        album.year_rank = match (album.album_score, rank_year(album)) {
            (Some(score), Some(year)) => {
                let higher = pools
                    .get(&(year, pool(album.genre.as_deref())))
                    .map(|entries| {
                        entries
                            .iter()
                            .filter(|(id, other)| *id != album.id && *other > score + 1e-9)
                            .count()
                    })
                    .unwrap_or(0);
                Some(higher as u32 + 1)
            }
            _ => None,
        };
        album.artist_rank = match album.album_score {
            Some(score) if album.rated_tracks > 0 => album_artist_keys.get(&album.id).map(|key| {
                let higher = artist_pools
                    .get(&(key.clone(), pool(album.genre.as_deref())))
                    .map(|entries| {
                        entries
                            .iter()
                            .filter(|(id, other)| *id != album.id && *other > score + 1e-9)
                            .count()
                    })
                    .unwrap_or(0);
                higher as u32 + 1
            }),
            _ => None,
        };
    }
    Ok(())
}

/// Year and artist ranks for the given albums, read through this connection's
/// live state.
pub(crate) fn album_ranks_for_ids(
    connection: &Connection,
    album_ids: &[String],
) -> Result<HashMap<String, AlbumRanks>, String> {
    if album_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let live = live_sql(connection);
    let mut albums = Vec::with_capacity(album_ids.len());
    for chunk in album_ids.chunks(500) {
        let placeholders = vec!["?"; chunk.len()].join(", ");
        let sql = format!(
            "SELECT a.id, a.year, {genre}, {score}, COALESCE({rated}, 0) FROM albums AS a{joins} WHERE a.id IN ({placeholders})",
            genre = crate::live_genres::album_sql("a"),
            score = live.score,
            rated = live.rated,
            joins = live.joins,
        );
        let mut statement = connection
            .prepare(&sql)
            .map_err(|error| format!("Could not prepare the album ranks: {error}"))?;
        let rows = statement
            .query_map(params_from_iter(chunk.iter()), |row| {
                Ok(AlbumSummary {
                    id: row.get(0)?,
                    original_year: row.get(1)?,
                    genre: row.get(2)?,
                    album_score: row.get(3)?,
                    rated_tracks: row.get(4)?,
                    ..AlbumSummary::default()
                })
            })
            .map_err(|error| format!("Could not read the album ranks: {error}"))?;
        for row in rows {
            albums.push(row.map_err(|error| format!("Could not decode the album ranks: {error}"))?);
        }
    }
    attach(connection, &mut albums)?;
    let mut ranks = album_ids
        .iter()
        .map(|id| (id.clone(), AlbumRanks::default()))
        .collect::<HashMap<_, _>>();
    for album in albums {
        ranks.insert(
            album.id,
            AlbumRanks {
                year_rank: album.year_rank,
                artist_rank: album.artist_rank,
            },
        );
    }
    Ok(ranks)
}

/// Year ranks for the given albums, read through this connection's live state.
pub(crate) fn ranks_for_ids(
    connection: &Connection,
    album_ids: &[String],
) -> Result<HashMap<String, Option<u32>>, String> {
    Ok(album_ranks_for_ids(connection, album_ids)?
        .into_iter()
        .map(|(id, ranks)| (id, ranks.year_rank))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog() -> Connection {
        let connection = Connection::open_in_memory().unwrap();
        crate::catalog::register_catalog_functions(&connection).unwrap();
        connection
            .execute_batch(
                "CREATE TABLE albums (id TEXT PRIMARY KEY, album_artist_display TEXT, year INTEGER,
                                      canonical_genre TEXT, album_score REAL, total_tracks INTEGER,
                                      rated_tracks INTEGER);
                 INSERT INTO albums VALUES
                   ('pop-a', 'Kim Wilde', 2026, 'Synthpop', 8.0, 10, 10),
                   ('pop-b', 'Kim Wilde', 2026, 'Rock', 9.5, 10, 10),
                   ('pop-c', 'Kim Wilde', 2026, 'Rock', 9.5, 10, 10),
                   ('pop-partial', 'Kim Wilde', 2026, 'Rock', 400.0, 10, 1),
                   ('pop-old', 'Kim Wilde', 2025, 'Rock', 50.0, 10, 10),
                   ('score-a', 'Hans Zimmer', 2026, 'TV', 3.0, 10, 10),
                   ('score-b', 'Hans Zimmer', 2026, 'Video Game', 600.0, 10, 10),
                   ('ost-a', 'Hans Zimmer', 2026, 'Soundtrack', 1.0, 10, 10),
                   ('unrated', 'Kim Wilde', 2026, 'Rock', NULL, 10, 0);",
            )
            .unwrap();
        crate::live_genres::create_empty_overlay(&connection).unwrap();
        connection
    }

    fn ids(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn ranks_within_the_year_and_genre_pool() {
        let connection = catalog();
        let ranks = ranks_for_ids(
            &connection,
            &ids(&[
                "pop-a",
                "pop-b",
                "pop-c",
                "pop-partial",
                "pop-old",
                "score-a",
                "score-b",
                "ost-a",
                "unrated",
            ]),
        )
        .unwrap();
        // Scores and soundtracks never outrank the general pool, and the partly rated
        // album is placed among the finished ones without pushing them down.
        assert_eq!(ranks["pop-partial"], Some(1));
        assert_eq!(ranks["pop-b"], Some(1));
        assert_eq!(ranks["pop-c"], Some(1));
        assert_eq!(ranks["pop-a"], Some(3));
        assert_eq!(ranks["pop-old"], Some(1));
        assert_eq!(ranks["score-b"], Some(1));
        assert_eq!(ranks["score-a"], Some(2));
        assert_eq!(ranks["ost-a"], Some(1));
        assert_eq!(ranks["unrated"], None);
    }

    #[test]
    fn live_scores_change_the_rank() {
        let connection = catalog();
        connection
            .execute_batch(
                "CREATE TEMP TABLE aurora_live_album_metrics (album_id TEXT, album_score REAL);
                 INSERT INTO temp.aurora_live_album_metrics VALUES ('pop-a', 10.0);",
            )
            .unwrap();
        let ranks = ranks_for_ids(&connection, &ids(&["pop-a", "pop-b"])).unwrap();
        assert_eq!(ranks["pop-a"], Some(1));
        assert_eq!(ranks["pop-b"], Some(2));
    }

    #[test]
    fn finishing_an_album_lets_it_outrank_others() {
        let connection = catalog();
        let before = ranks_for_ids(&connection, &ids(&["pop-b"])).unwrap();
        assert_eq!(before["pop-b"], Some(1));
        connection
            .execute_batch(
                "CREATE TEMP TABLE aurora_live_album_rating_state (album_id TEXT, total_tracks INTEGER, rated_tracks INTEGER);
                 INSERT INTO temp.aurora_live_album_rating_state VALUES ('pop-partial', 10, 10);",
            )
            .unwrap();
        let after = ranks_for_ids(&connection, &ids(&["pop-b", "pop-partial"])).unwrap();
        assert_eq!(after["pop-partial"], Some(1));
        assert_eq!(after["pop-b"], Some(2));
    }

    #[test]
    fn umbrella_genres_share_one_pool() {
        assert_eq!(pool(Some("Drama")), RankPool::Scores);
        assert_eq!(pool(Some(" video game ")), RankPool::Scores);
        assert_eq!(pool(Some("Soundtrack")), RankPool::Soundtrack);
        assert_eq!(pool(Some("Synthwave")), RankPool::General);
        assert_eq!(pool(None), RankPool::General);
    }

    #[test]
    fn artist_ranks_span_years_within_a_genre_pool_and_respect_rated_tracks() {
        let connection = catalog();
        let ranks = album_ranks_for_ids(
            &connection,
            &ids(&[
                "pop-old",
                "pop-b",
                "pop-c",
                "pop-a",
                "pop-partial",
                "unrated",
                "score-b",
                "score-a",
                "ost-a",
            ]),
        )
        .unwrap();
        // Kim Wilde: pop-old (50) is #1, pop-b & pop-c (9.5) tie for #2, pop-a (8) is #4;
        // pop-partial (400, 1/10) is provisional #1 without pushing pop-old down; unrated is None.
        assert_eq!(ranks["pop-old"].artist_rank, Some(1));
        assert_eq!(ranks["pop-b"].artist_rank, Some(2));
        assert_eq!(ranks["pop-c"].artist_rank, Some(2));
        assert_eq!(ranks["pop-a"].artist_rank, Some(4));
        assert_eq!(ranks["pop-partial"].artist_rank, Some(1));
        assert_eq!(ranks["unrated"].artist_rank, None);
        // Hans Zimmer: Video Game and TV rank together as scores, Soundtrack apart.
        assert_eq!(ranks["score-b"].artist_rank, Some(1));
        assert_eq!(ranks["score-a"].artist_rank, Some(2));
        assert_eq!(ranks["ost-a"].artist_rank, Some(1));

        // Finishing pop-partial pushes pop-old down to #2 for Kim Wilde.
        connection
            .execute_batch(
                "CREATE TEMP TABLE aurora_live_album_rating_state (album_id TEXT, total_tracks INTEGER, rated_tracks INTEGER);
                 INSERT INTO temp.aurora_live_album_rating_state VALUES ('pop-partial', 10, 10);",
            )
            .unwrap();
        let after = album_ranks_for_ids(&connection, &ids(&["pop-partial", "pop-old"])).unwrap();
        assert_eq!(after["pop-partial"].artist_rank, Some(1));
        assert_eq!(after["pop-old"].artist_rank, Some(2));
    }

    #[test]
    fn soundtracks_and_scores_do_not_push_down_an_artists_other_albums() {
        let connection = catalog();
        connection
            .execute_batch(
                "INSERT INTO albums VALUES
                   ('elvis-ost', 'Elvis Presley', 1958, 'Soundtrack', 28.4, 10, 10),
                   ('elvis-tv', 'Elvis Presley', 1968, 'TV', 20.0, 10, 10),
                   ('elvis-rock', 'Elvis Presley', 1956, 'Rock & Roll', 28.7, 10, 10),
                   ('elvis-memphis', 'Elvis Presley', 1969, 'Country Soul', 3.5, 12, 12);",
            )
            .unwrap();
        let ranks = album_ranks_for_ids(
            &connection,
            &ids(&["elvis-ost", "elvis-tv", "elvis-rock", "elvis-memphis"]),
        )
        .unwrap();
        assert_eq!(ranks["elvis-rock"].artist_rank, Some(1));
        assert_eq!(ranks["elvis-memphis"].artist_rank, Some(2));
        assert_eq!(ranks["elvis-ost"].artist_rank, Some(1));
        assert_eq!(ranks["elvis-tv"].artist_rank, Some(1));
    }
}
