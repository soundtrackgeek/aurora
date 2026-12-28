pub(crate) mod artist_history;
mod published;
pub(crate) mod track_peaks;
use crate::{
    catalog::{self, TrackSummary},
    state_store::StateStore,
};
pub(crate) use published::PublishedSeries;
use rusqlite::{Connection, Row, named_params, params_from_iter, types::Value};
use serde::{Deserialize, Serialize};
use std::{cmp::Ordering, collections::HashMap};

const MAX_CHART_ITEMS: usize = 100;
const MAX_PERIOD_YEARS: i32 = 20;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) enum ChartKind {
    Singles,
    Albums,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase")]
pub(crate) enum ChartSource {
    OfficialUk,
    VgLista,
    TiISkuddet,
    Norsktoppen,
    Billboard,
    AuroraScore,
    PublishedUs,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) enum ChartScope {
    Week,
    Period,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) enum ChartYearBasis {
    #[default]
    Year,
    ReleaseYear,
}

impl ChartYearBasis {
    fn album_column(self) -> &'static str {
        match self {
            Self::Year => "a.year",
            Self::ReleaseYear => "a.release_year",
        }
    }

    fn column(self) -> &'static str {
        match self {
            Self::Year => "year",
            Self::ReleaseYear => "release_year",
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ChartPeriod {
    pub(crate) from_year: i32,
    pub(crate) from_week: u8,
    pub(crate) to_year: i32,
    pub(crate) to_week: u8,
    pub(crate) label: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ChartPageRequest {
    #[serde(default)]
    pub(crate) search: String,
    #[serde(default)]
    pub(crate) library_status: String,
    #[serde(default)]
    pub(crate) filters: ChartArtistFilters,
    pub(crate) kind: ChartKind,
    pub(crate) source: ChartSource,
    pub(crate) scope: ChartScope,
    pub(crate) period: ChartPeriod,
    #[serde(default)]
    pub(crate) published_chart: Option<String>,
    #[serde(default)]
    pub(crate) published_week: Option<String>,
    pub(crate) selected_year: i32,
    pub(crate) selected_week: u8,
    #[serde(default)]
    pub(crate) year_basis: ChartYearBasis,
    pub(crate) limit: usize,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ChartArtistFilters {
    #[serde(default)]
    country: String,
    #[serde(default)]
    artist_type: String,
    #[serde(default)]
    status: String,
}

fn filtered_artist_keys(
    connection: &Connection,
    filters: &ChartArtistFilters,
) -> Result<Option<std::collections::HashSet<String>>, String> {
    if !["", "Person", "Group"].contains(&filters.artist_type.as_str())
        || !["", "alive", "dead", "active", "disbanded"].contains(&filters.status.as_str())
        || filters.country.chars().count() > 80
    {
        return Err("Invalid chart artist filters.".to_owned());
    }
    let mut keys: Option<std::collections::HashSet<String>> = None;
    if !filters.country.trim().is_empty() {
        let mut statement = connection
            .prepare(
                "SELECT local_artist_key FROM musicbrainz_artist_origin_countries
             WHERE country_code = ?1 COLLATE NOCASE OR country_name = ?1 COLLATE NOCASE",
            )
            .map_err(|error| {
                format!("Country filters require Music Library artist origin metadata: {error}")
            })?;
        keys = Some(
            statement
                .query_map([filters.country.trim()], |row| row.get::<_, String>(0))
                .map_err(|error| error.to_string())?
                .collect::<Result<_, _>>()
                .map_err(|error| error.to_string())?,
        );
    }
    if !filters.artist_type.is_empty() || !filters.status.is_empty() {
        let mut statement = connection.prepare(
            "SELECT local_artist_key FROM musicbrainz_artist_infos
             WHERE (?1 = '' OR artist_type = ?1 COLLATE NOCASE)
               AND (?2 = ''
                 OR (?2 = 'alive' AND artist_type = 'Person' COLLATE NOCASE AND life_ended = 0 AND NULLIF(TRIM(life_end_date), '') IS NULL)
                 OR (?2 = 'dead' AND artist_type = 'Person' COLLATE NOCASE AND (life_ended = 1 OR NULLIF(TRIM(life_end_date), '') IS NOT NULL))
                 OR (?2 = 'active' AND artist_type = 'Group' COLLATE NOCASE AND life_ended = 0 AND NULLIF(TRIM(life_end_date), '') IS NULL)
                 OR (?2 = 'disbanded' AND artist_type = 'Group' COLLATE NOCASE AND (life_ended = 1 OR NULLIF(TRIM(life_end_date), '') IS NOT NULL)))",
        ).map_err(|error| format!("Type and status filters require Music Library artist information: {error}"))?;
        let matching = statement
            .query_map([&filters.artist_type, &filters.status], |row| {
                row.get::<_, String>(0)
            })
            .map_err(|error| error.to_string())?
            .collect::<Result<std::collections::HashSet<_>, _>>()
            .map_err(|error| error.to_string())?;
        keys = Some(match keys {
            Some(country_keys) => country_keys.intersection(&matching).cloned().collect(),
            None => matching,
        });
    }
    Ok(keys)
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ChartItemDetailRequest {
    pub(crate) page: ChartPageRequest,
    pub(crate) artist_key: String,
    pub(crate) title_key: String,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ChartWeek {
    pub(crate) year: i32,
    pub(crate) week: u8,
    pub(crate) date: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ChartEntry {
    pub(crate) position: usize,
    pub(crate) source_position: i64,
    pub(crate) previous_position: Option<i64>,
    pub(crate) movement: Option<i64>,
    pub(crate) peak_position: Option<i64>,
    pub(crate) appearances: u32,
    pub(crate) weeks_at_number_one: u32,
    pub(crate) total_points: i64,
    pub(crate) artist: String,
    pub(crate) title: String,
    pub(crate) artist_key: String,
    pub(crate) title_key: String,
    pub(crate) entry_date: Option<String>,
    pub(crate) matched_track_id: Option<String>,
    pub(crate) matched_album_id: Option<String>,
    pub(crate) matched_album_title: Option<String>,
    pub(crate) artwork_album_id: Option<String>,
    pub(crate) rating: Option<f64>,
    pub(crate) loved: bool,
    pub(crate) album_score: Option<f64>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AlbumScoreEntry {
    pub(crate) id: String,
    pub(crate) title: String,
    pub(crate) artist: String,
    pub(crate) original_year: Option<i32>,
    pub(crate) release_year: Option<i32>,
    pub(crate) score: f64,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ChartPage {
    pub(crate) request: ChartPageRequest,
    pub(crate) source_label: &'static str,
    pub(crate) chart_title: String,
    pub(crate) annual_only: bool,
    pub(crate) chart_date: Option<String>,
    pub(crate) weeks: Vec<ChartWeek>,
    pub(crate) entries: Vec<ChartEntry>,
    pub(crate) total_entries: usize,
    pub(crate) album_score_entries: Vec<AlbumScoreEntry>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ChartSourceRank {
    pub(crate) source: ChartSource,
    pub(crate) label: &'static str,
    pub(crate) best_rank: Option<i64>,
    pub(crate) appearances: u32,
    pub(crate) weeks_at_number_one: u32,
    pub(crate) annual_only: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ChartItemDetail {
    pub(crate) source_ranks: Vec<ChartSourceRank>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct CatalogChartRankRequest {
    #[serde(default)]
    pub(crate) track_ids: Vec<String>,
    #[serde(default)]
    pub(crate) album_ids: Vec<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CatalogChartRank {
    pub(crate) source: ChartSource,
    pub(crate) label: &'static str,
    pub(crate) short_label: &'static str,
    pub(crate) rank: i64,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CatalogChartRankings {
    pub(crate) tracks: HashMap<String, Vec<CatalogChartRank>>,
    pub(crate) albums: HashMap<String, Vec<CatalogChartRank>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SourceShape {
    Weekly,
    Annual,
    Score,
}

#[derive(Clone, Debug)]
struct RawChartRow {
    _year: i32,
    _week: Option<u8>,
    rank: i64,
    artist: String,
    title: String,
    artist_key: String,
    title_key: String,
    previous_position: Option<i64>,
    peak_position: Option<i64>,
    appearances: Option<u32>,
    matched_track_id: Option<String>,
    matched_album_id: Option<String>,
    matched_album_title: Option<String>,
    artwork_album_id: Option<String>,
    rating: Option<f64>,
    loved: bool,
    album_score: Option<f64>,
    chart_date: Option<String>,
}

#[derive(Debug)]
struct Aggregate {
    representative: RawChartRow,
    rank_counts: [u16; MAX_CHART_ITEMS],
    appearances: u32,
    total_points: i64,
}

fn source_label(source: ChartSource) -> &'static str {
    match source {
        ChartSource::OfficialUk => "Official UK",
        ChartSource::VgLista => "VG Lista",
        ChartSource::TiISkuddet => "Ti i Skuddet",
        ChartSource::Norsktoppen => "Norsktoppen",
        ChartSource::Billboard => "Billboard",
        ChartSource::AuroraScore => "Aurora Score",
        ChartSource::PublishedUs => "Published weekly",
    }
}

fn source_shape(source: ChartSource) -> SourceShape {
    match source {
        ChartSource::Billboard => SourceShape::Annual,
        ChartSource::AuroraScore => SourceShape::Score,
        _ => SourceShape::Weekly,
    }
}

/// The chart badges of songs and albums, in column order of `catalog_rankings_sql`.
/// Songs show their weekly Hot 100 peak (see `hot_100`), a best week like the
/// other song charts; Billboard's own rank column is its annual list.
fn catalog_rank_sources(kind: ChartKind) -> &'static [(ChartSource, &'static str)] {
    match kind {
        ChartKind::Singles => &[
            (ChartSource::OfficialUk, "UK"),
            (ChartSource::VgLista, "VG"),
            (ChartSource::TiISkuddet, "TI"),
            (ChartSource::Norsktoppen, "NT"),
        ],
        ChartKind::Albums => &[
            (ChartSource::Billboard, "US"),
            (ChartSource::OfficialUk, "UK"),
            (ChartSource::VgLista, "NO"),
        ],
    }
}

fn valid_source(kind: ChartKind, source: ChartSource) -> bool {
    match kind {
        ChartKind::Singles => matches!(
            source,
            ChartSource::OfficialUk
                | ChartSource::VgLista
                | ChartSource::TiISkuddet
                | ChartSource::Norsktoppen
                | ChartSource::PublishedUs
                | ChartSource::Billboard
        ),
        ChartKind::Albums => matches!(
            source,
            ChartSource::OfficialUk
                | ChartSource::VgLista
                | ChartSource::Billboard
                | ChartSource::AuroraScore
        ),
    }
}

fn validate_period(period: &ChartPeriod) -> Result<(), String> {
    if !(1890..=2200).contains(&period.from_year)
        || !(1890..=2200).contains(&period.to_year)
        || !(1..=53).contains(&period.from_week)
        || !(1..=53).contains(&period.to_week)
    {
        return Err("Chart periods require valid years and ISO weeks.".to_owned());
    }
    let start = period.from_year * 100 + i32::from(period.from_week);
    let end = period.to_year * 100 + i32::from(period.to_week);
    if start > end || period.to_year - period.from_year > MAX_PERIOD_YEARS {
        return Err("Chart periods must be chronological and no longer than 20 years.".to_owned());
    }
    if period.label.trim().is_empty() || period.label.chars().count() > 80 {
        return Err("Chart period labels must contain between 1 and 80 characters.".to_owned());
    }
    Ok(())
}

fn validate_request(request: &ChartPageRequest) -> Result<(), String> {
    validate_period(&request.period)?;
    if request.search.chars().count() > 200 {
        return Err("Chart search must be no longer than 200 characters.".to_owned());
    }
    if !valid_source(request.kind, request.source) {
        return Err("That chart source is not available for this chart type.".to_owned());
    }
    if !(1..=53).contains(&request.selected_week) {
        return Err("The selected chart week is invalid.".to_owned());
    }
    if request.limit > 1000 {
        return Err(
            "Chart pages must request between 1 and 1000 entries, or 0 for the full chart."
                .to_owned(),
        );
    }
    Ok(())
}

impl ChartPageRequest {
    fn entry_limit(&self) -> usize {
        if self.limit == 0 {
            usize::MAX
        } else {
            self.limit
        }
    }

    fn matches_search(&self, entry: &ChartEntry) -> bool {
        let search = self.search.trim().to_lowercase();
        search.is_empty()
            || entry.title.to_lowercase().contains(&search)
            || entry.artist.to_lowercase().contains(&search)
    }
}

fn table_for(kind: ChartKind, source: ChartSource) -> Result<&'static str, String> {
    match (kind, source) {
        (ChartKind::Singles, ChartSource::OfficialUk) => Ok("official_uk_single_chart_entries"),
        (ChartKind::Singles, ChartSource::VgLista) => Ok("vg_lista_single_chart_entries"),
        (ChartKind::Singles, ChartSource::TiISkuddet) => Ok("ti_i_skuddet_chart_entries"),
        (ChartKind::Singles, ChartSource::Norsktoppen) => Ok("norsktoppen_chart_entries"),
        (ChartKind::Singles, ChartSource::Billboard) => Ok("billboard_single_chart_entries"),
        (ChartKind::Albums, ChartSource::OfficialUk) => Ok("official_uk_album_chart_entries"),
        (ChartKind::Albums, ChartSource::VgLista) => Ok("vg_lista_album_chart_entries"),
        (ChartKind::Albums, ChartSource::Billboard) => Ok("billboard_chart_entries"),
        (ChartKind::Albums, ChartSource::AuroraScore) => Ok("albums"),
        _ => Err("That chart source is not available for this chart type.".to_owned()),
    }
}

fn map_raw_row(row: &Row<'_>) -> rusqlite::Result<RawChartRow> {
    Ok(RawChartRow {
        _year: row.get(0)?,
        _week: row.get(1)?,
        rank: row.get(2)?,
        artist: row.get(3)?,
        title: row.get(4)?,
        artist_key: row.get(5)?,
        title_key: row.get(6)?,
        previous_position: row.get(7)?,
        peak_position: row.get(8)?,
        appearances: row.get(9)?,
        matched_track_id: row.get::<_, Option<i64>>(10)?.map(|id| id.to_string()),
        matched_album_id: row.get(11)?,
        matched_album_title: row.get(17)?,
        artwork_album_id: row.get(12)?,
        rating: row.get(13)?,
        loved: row.get::<_, i64>(14)? > 0,
        album_score: row.get(15)?,
        chart_date: row.get(16)?,
    })
}

fn weekly_select(kind: ChartKind, source: ChartSource, table: &str) -> String {
    let official = source == ChartSource::OfficialUk;
    let date_column = match source {
        ChartSource::OfficialUk | ChartSource::TiISkuddet | ChartSource::Norsktoppen => {
            "e.chart_date"
        }
        ChartSource::VgLista => "e.week_date",
        _ => "NULL",
    };
    let previous = if official {
        "NULLIF(CAST(e.last_week AS INTEGER), 0)"
    } else {
        "NULL"
    };
    let peak = if official {
        "NULLIF(CAST(e.peak AS INTEGER), 0)"
    } else {
        "NULL"
    };
    let appearances = if official {
        "NULLIF(CAST(e.weeks_on_chart AS INTEGER), 0)"
    } else {
        "NULL"
    };
    match kind {
        ChartKind::Singles => format!(
            r#"
            SELECT e.year, e.week, e.rank, e.artist, e.title, e.artist_key, e.title_key,
                   {previous}, {peak}, {appearances}, t.id, NULL,
                   t.album_id,
                   CAST(COALESCE(t.normalized_rating, CASE trim(t.rating_raw)
                     WHEN '0.5' THEN 10 WHEN '1' THEN 20 WHEN '1.0' THEN 20
                     WHEN '1.5' THEN 30 WHEN '2' THEN 40 WHEN '2.0' THEN 40
                     WHEN '2.5' THEN 50 WHEN '3' THEN 60 WHEN '3.0' THEN 60
                     WHEN '3.5' THEN 70 WHEN '4' THEN 80 WHEN '4.0' THEN 80
                     WHEN '4.5' THEN 90 WHEN '5' THEN 100 WHEN '5.0' THEN 100 END) AS REAL) / 20.0,
                   CASE WHEN t.love = 'L' THEN 1 ELSE 0 END, a.album_score, {date_column}, NULL
            FROM {table} AS e
            LEFT JOIN tracks AS t ON t.id = e.matched_track_id
            LEFT JOIN albums AS a ON a.id = t.album_id
            WHERE e.rank BETWEEN 1 AND 100
              AND ((:week_scope = 1 AND e.year = :selected_year AND e.week = :selected_week)
                OR (:week_scope = 0
                  AND (e.year > :from_year OR (e.year = :from_year AND e.week >= :from_week))
                  AND (e.year < :to_year OR (e.year = :to_year AND e.week <= :to_week))))
            ORDER BY e.year, e.week, e.rank, e.id
            "#,
        ),
        ChartKind::Albums => format!(
            r#"
            SELECT e.year, e.week, e.rank, e.artist, e.title, e.artist_key, e.title_key,
                   {previous}, {peak}, {appearances}, NULL, a.id,
                   a.id,
                   CAST(COALESCE(a.effective_album_rating, a.calculated_album_rating, a.album_rating) AS REAL) / 20.0,
                   CASE WHEN COALESCE(a.loved_tracks, 0) > 0 THEN 1 ELSE 0 END,
                   a.album_score, {date_column}, a.album
            FROM {table} AS e
            LEFT JOIN albums AS a ON a.id = e.matched_album_id
            WHERE e.rank BETWEEN 1 AND 100
              AND ((:week_scope = 1 AND e.year = :selected_year AND e.week = :selected_week)
                OR (:week_scope = 0
                  AND (e.year > :from_year OR (e.year = :from_year AND e.week >= :from_week))
                  AND (e.year < :to_year OR (e.year = :to_year AND e.week <= :to_week))))
            ORDER BY e.year, e.week, e.rank, e.id
            "#,
        ),
    }
}

fn annual_select(kind: ChartKind, table: &str) -> String {
    match kind {
        ChartKind::Singles => format!(
            r#"
            SELECT e.year, NULL, e.rank, COALESCE(NULLIF(e.display_artist, ''), e.artist), e.title,
                   e.artist_key, e.title_key, NULL, NULL, NULL, t.id, NULL,
                   t.album_id,
                   CAST(COALESCE(t.normalized_rating, CASE trim(t.rating_raw)
                     WHEN '0.5' THEN 10 WHEN '1' THEN 20 WHEN '1.0' THEN 20
                     WHEN '1.5' THEN 30 WHEN '2' THEN 40 WHEN '2.0' THEN 40
                     WHEN '2.5' THEN 50 WHEN '3' THEN 60 WHEN '3.0' THEN 60
                     WHEN '3.5' THEN 70 WHEN '4' THEN 80 WHEN '4.0' THEN 80
                     WHEN '4.5' THEN 90 WHEN '5' THEN 100 WHEN '5.0' THEN 100 END) AS REAL) / 20.0,
                   CASE WHEN t.love = 'L' THEN 1 ELSE 0 END, a.album_score,
                   CAST(e.year AS TEXT), NULL
            FROM {table} AS e
            LEFT JOIN tracks AS t ON t.id = e.matched_track_id
            LEFT JOIN albums AS a ON a.id = t.album_id
            WHERE e.rank BETWEEN 1 AND 100 AND e.year BETWEEN :from_year AND :to_year
            ORDER BY e.year, e.rank, e.id
            "#,
        ),
        ChartKind::Albums => format!(
            r#"
            SELECT e.year, NULL, e.rank, e.artist, e.album, e.artist_key, e.album_key,
                   NULL, NULL, NULL, NULL, a.id, a.id,
                   CAST(COALESCE(a.effective_album_rating, a.calculated_album_rating, a.album_rating) AS REAL) / 20.0,
                   CASE WHEN COALESCE(a.loved_tracks, 0) > 0 THEN 1 ELSE 0 END,
                   a.album_score, CAST(e.year AS TEXT), a.album
            FROM {table} AS e
            LEFT JOIN albums AS a ON a.id = e.matched_album_id
            WHERE e.rank BETWEEN 1 AND 100 AND e.year BETWEEN :from_year AND :to_year
            ORDER BY e.year, e.rank, e.id
            "#,
        ),
    }
}

fn score_select(year_basis: ChartYearBasis) -> String {
    let year_column = year_basis.album_column();
    format!(
        r#"
    WITH ranked AS MATERIALIZED (
      SELECT a.*,
             ROW_NUMBER() OVER (
               ORDER BY a.album_score DESC, {year_column} DESC,
                        a.album_artist_display COLLATE NOCASE, a.album COLLATE NOCASE, a.id
             ) AS score_rank
      FROM albums AS a
      WHERE a.album_score IS NOT NULL
        AND {year_column} BETWEEN :from_year AND :to_year
    )
    SELECT {year_column}, NULL, a.score_rank,
           COALESCE(NULLIF(a.album_artist_display, ''), 'Unknown Artist'),
           COALESCE(NULLIF(a.album, ''), 'Unknown Album'),
           lower(trim(COALESCE(a.album_artist_display, ''))), lower(trim(COALESCE(a.album, ''))),
           NULL, NULL, NULL, NULL, a.id, a.id,
           CAST(COALESCE(a.effective_album_rating, a.calculated_album_rating, a.album_rating) AS REAL) / 20.0,
           CASE WHEN a.loved_tracks > 0 THEN 1 ELSE 0 END, a.album_score,
           CAST({year_column} AS TEXT), a.album
    FROM ranked AS a
    ORDER BY a.score_rank
    "#,
    )
}

fn query_rows(
    connection: &Connection,
    request: &ChartPageRequest,
) -> Result<Vec<RawChartRow>, String> {
    let table = table_for(request.kind, request.source)?;
    let shape = source_shape(request.source);
    let sql = match shape {
        SourceShape::Weekly => weekly_select(request.kind, request.source, table),
        SourceShape::Annual => annual_select(request.kind, table),
        SourceShape::Score => score_select(request.year_basis),
    };
    let mut statement = connection
        .prepare(&sql)
        .map_err(|error| format!("Could not prepare the chart page: {error}"))?;
    let rows = match shape {
        SourceShape::Weekly => statement
            .query_map(
                named_params! {
                    ":week_scope": i64::from(request.scope == ChartScope::Week),
                    ":selected_year": request.selected_year,
                    ":selected_week": request.selected_week,
                    ":from_year": request.period.from_year,
                    ":from_week": request.period.from_week,
                    ":to_year": request.period.to_year,
                    ":to_week": request.period.to_week,
                },
                map_raw_row,
            )
            .map_err(|error| format!("Could not read the chart page: {error}"))?
            .collect::<Result<Vec<_>, _>>(),
        SourceShape::Annual | SourceShape::Score => statement
            .query_map(
                named_params! {
                    ":from_year": request.period.from_year,
                    ":to_year": request.period.to_year,
                },
                map_raw_row,
            )
            .map_err(|error| format!("Could not read the chart page: {error}"))?
            .collect::<Result<Vec<_>, _>>(),
    };
    rows.map_err(|error| format!("Could not decode the chart page: {error}"))
}

fn query_weeks(
    connection: &Connection,
    request: &ChartPageRequest,
) -> Result<Vec<ChartWeek>, String> {
    if source_shape(request.source) != SourceShape::Weekly {
        return Ok(Vec::new());
    }
    let table = table_for(request.kind, request.source)?;
    let date_column = match request.source {
        ChartSource::OfficialUk | ChartSource::TiISkuddet | ChartSource::Norsktoppen => {
            "chart_date"
        }
        ChartSource::VgLista => "week_date",
        _ => "NULL",
    };
    let sql = format!(
        r#"
        SELECT year, week, MIN({date_column})
        FROM {table}
        WHERE (year > :from_year OR (year = :from_year AND week >= :from_week))
          AND (year < :to_year OR (year = :to_year AND week <= :to_week))
        GROUP BY year, week
        ORDER BY year, week
        "#,
    );
    let mut statement = connection
        .prepare(&sql)
        .map_err(|error| format!("Could not prepare the chart calendar: {error}"))?;
    statement
        .query_map(
            named_params! {
                ":from_year": request.period.from_year,
                ":from_week": request.period.from_week,
                ":to_year": request.period.to_year,
                ":to_week": request.period.to_week,
            },
            |row| {
                Ok(ChartWeek {
                    year: row.get(0)?,
                    week: row.get(1)?,
                    date: row.get(2)?,
                })
            },
        )
        .map_err(|error| format!("Could not read the chart calendar: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Could not decode the chart calendar: {error}"))
}

fn aggregate_order(left: &Aggregate, right: &Aggregate) -> Ordering {
    for index in 0..MAX_CHART_ITEMS {
        let ordering = right.rank_counts[index].cmp(&left.rank_counts[index]);
        if ordering != Ordering::Equal {
            return ordering;
        }
    }
    right
        .total_points
        .cmp(&left.total_points)
        .then_with(|| right.appearances.cmp(&left.appearances))
        .then_with(|| left.representative.artist.cmp(&right.representative.artist))
        .then_with(|| left.representative.title.cmp(&right.representative.title))
}

fn entries_from_rows(
    rows: Vec<RawChartRow>,
    scope: ChartScope,
    limit: usize,
) -> (Vec<ChartEntry>, usize) {
    if scope == ChartScope::Week {
        let mut rows = rows;
        rows.sort_by_key(|row| row.rank);
        let total = rows.len();
        let entries = rows
            .into_iter()
            .take(limit)
            .enumerate()
            .map(|(index, row)| {
                let previous_position = row.previous_position;
                ChartEntry {
                    position: index + 1,
                    source_position: row.rank,
                    previous_position,
                    movement: previous_position.map(|previous| previous - row.rank),
                    peak_position: row.peak_position.or(Some(row.rank)),
                    appearances: row.appearances.unwrap_or(1),
                    weeks_at_number_one: u32::from(row.rank == 1),
                    total_points: (101 - row.rank).max(1),
                    artist: row.artist,
                    title: row.title,
                    artist_key: row.artist_key,
                    title_key: row.title_key,
                    entry_date: None,
                    matched_track_id: row.matched_track_id,
                    matched_album_id: row.matched_album_id,
                    matched_album_title: row.matched_album_title,
                    artwork_album_id: row.artwork_album_id,
                    rating: row.rating,
                    loved: row.loved,
                    album_score: row.album_score,
                }
            })
            .collect();
        return (entries, total);
    }

    let mut grouped = HashMap::<String, Aggregate>::new();
    for row in rows {
        let key = format!("{}\u{1f}{}", row.artist_key, row.title_key);
        let rank_index = usize::try_from(row.rank.saturating_sub(1)).unwrap_or(MAX_CHART_ITEMS);
        if rank_index >= MAX_CHART_ITEMS {
            continue;
        }
        let points = (101 - row.rank).max(1);
        let aggregate = grouped.entry(key).or_insert_with(|| Aggregate {
            representative: row.clone(),
            rank_counts: [0; MAX_CHART_ITEMS],
            appearances: 0,
            total_points: 0,
        });
        aggregate.rank_counts[rank_index] = aggregate.rank_counts[rank_index].saturating_add(1);
        aggregate.appearances = aggregate.appearances.saturating_add(1);
        aggregate.total_points = aggregate.total_points.saturating_add(points);
        if row.rank < aggregate.representative.rank {
            let existing_match = aggregate.representative.matched_track_id.clone();
            let existing_album = aggregate.representative.matched_album_id.clone();
            let existing_album_title = aggregate.representative.matched_album_title.clone();
            aggregate.representative = row.clone();
            if aggregate.representative.matched_track_id.is_none() {
                aggregate.representative.matched_track_id = existing_match;
            }
            if aggregate.representative.matched_album_id.is_none() {
                aggregate.representative.matched_album_id = existing_album;
                aggregate.representative.matched_album_title = existing_album_title;
            }
        } else {
            if aggregate.representative.matched_track_id.is_none() {
                aggregate.representative.matched_track_id = row.matched_track_id.clone();
            }
            if aggregate.representative.matched_album_id.is_none() {
                aggregate.representative.matched_album_id = row.matched_album_id.clone();
                aggregate.representative.matched_album_title = row.matched_album_title.clone();
            }
            if aggregate.representative.artwork_album_id.is_none() {
                aggregate.representative.artwork_album_id = row.artwork_album_id.clone();
            }
            aggregate.representative.loved |= row.loved;
            aggregate.representative.rating = aggregate.representative.rating.or(row.rating);
            aggregate.representative.album_score =
                aggregate.representative.album_score.or(row.album_score);
        }
    }
    let mut aggregates = grouped.into_values().collect::<Vec<_>>();
    aggregates.sort_by(aggregate_order);
    let total = aggregates.len();
    let entries = aggregates
        .into_iter()
        .take(limit)
        .enumerate()
        .map(|(index, aggregate)| {
            let row = aggregate.representative;
            ChartEntry {
                position: index + 1,
                source_position: row.rank,
                previous_position: None,
                movement: None,
                peak_position: Some(row.rank),
                appearances: aggregate.appearances,
                weeks_at_number_one: u32::from(aggregate.rank_counts[0]),
                total_points: aggregate.total_points,
                artist: row.artist,
                title: row.title,
                artist_key: row.artist_key,
                title_key: row.title_key,
                entry_date: None,
                matched_track_id: row.matched_track_id,
                matched_album_id: row.matched_album_id,
                matched_album_title: row.matched_album_title,
                artwork_album_id: row.artwork_album_id,
                rating: row.rating,
                loved: row.loved,
                album_score: row.album_score,
            }
        })
        .collect();
    (entries, total)
}

fn query_album_scores(
    connection: &Connection,
    period: &ChartPeriod,
    year_basis: ChartYearBasis,
) -> Result<Vec<AlbumScoreEntry>, String> {
    let year_column = year_basis.column();
    let mut statement = connection
        .prepare(&format!(
            r#"
            SELECT id, COALESCE(NULLIF(album, ''), 'Unknown Album'),
                   COALESCE(NULLIF(album_artist_display, ''), 'Unknown Artist'),
                   year, release_year, album_score
            FROM albums
            WHERE album_score IS NOT NULL
              AND {year_column} BETWEEN :from_year AND :to_year
            ORDER BY album_score DESC, album COLLATE NOCASE, id
            "#,
        ))
        .map_err(|error| format!("Could not prepare the Aurora Score shelf: {error}"))?;
    statement
        .query_map(
            named_params! { ":from_year": period.from_year, ":to_year": period.to_year },
            |row| {
                Ok(AlbumScoreEntry {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    artist: row.get(2)?,
                    original_year: row.get(3)?,
                    release_year: row.get(4)?,
                    score: row.get(5)?,
                })
            },
        )
        .map_err(|error| format!("Could not read the Aurora Score shelf: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Could not decode the Aurora Score shelf: {error}"))
}

fn chart_title(
    kind: ChartKind,
    source: ChartSource,
    scope: ChartScope,
    period: &ChartPeriod,
) -> String {
    let noun = match kind {
        ChartKind::Singles => "Singles",
        ChartKind::Albums => "Albums",
    };
    if source == ChartSource::AuroraScore {
        return format!("Aurora Album Score · {}", period.label);
    }
    if scope == ChartScope::Period || source_shape(source) != SourceShape::Weekly {
        format!("{} {} · {}", source_label(source), noun, period.label)
    } else {
        format!("{} {} Chart", source_label(source), noun)
    }
}

fn query_page(connection: &Connection, request: ChartPageRequest) -> Result<ChartPage, String> {
    validate_request(&request)?;
    if !["", "inLibrary", "notInLibrary"].contains(&request.library_status.as_str()) {
        return Err("Invalid library filter.".into());
    }
    if request.source == ChartSource::PublishedUs {
        return published::page(connection, request);
    }
    let effective_scope = if source_shape(request.source) == SourceShape::Weekly {
        request.scope
    } else {
        ChartScope::Period
    };
    let mut rows = query_rows(connection, &request)?;
    let chart_date = rows.first().and_then(|row| row.chart_date.clone());
    let weeks = query_weeks(connection, &request)?;
    let artist_keys = filtered_artist_keys(connection, &request.filters)?;
    if let Some(keys) = &artist_keys {
        rows.retain(|row| keys.contains(&row.artist_key));
    }
    let calculation_scope = if source_shape(request.source) == SourceShape::Score {
        for (index, row) in rows.iter_mut().enumerate() {
            row.rank = index as i64 + 1;
        }
        ChartScope::Week
    } else {
        effective_scope
    };
    let (mut entries, mut total_entries) = entries_from_rows(
        rows,
        calculation_scope,
        if request.library_status.is_empty() && request.search.trim().is_empty() {
            request.entry_limit()
        } else {
            usize::MAX
        },
    );
    if !request.search.trim().is_empty() {
        entries.retain(|entry| request.matches_search(entry));
        total_entries = entries.len();
    }
    // Imported matches can remain empty after a catalog tag correction. Resolve
    // those against current tracks without rewriting the companion's archive.
    if request.kind == ChartKind::Singles {
        published::match_entries(connection, &mut entries)?;
    } else {
        published::match_albums(connection, &mut entries)?;
    }
    if !request.library_status.is_empty() {
        entries.retain(|entry| {
            (entry.matched_track_id.is_some() || entry.matched_album_id.is_some())
                == (request.library_status == "inLibrary")
        });
        total_entries = entries.len();
    }
    entries.truncate(request.entry_limit());
    let mut album_score_entries =
        query_album_scores(connection, &request.period, request.year_basis)?;
    if let Some(keys) = &artist_keys {
        album_score_entries.retain(|album| keys.contains(&album.artist.trim().to_lowercase()));
    }
    if request.library_status == "notInLibrary" {
        album_score_entries.clear();
    }
    album_score_entries.truncate(5);
    let mut response_request = request;
    response_request.scope = effective_scope;
    Ok(ChartPage {
        source_label: source_label(response_request.source),
        chart_title: chart_title(
            response_request.kind,
            response_request.source,
            effective_scope,
            &response_request.period,
        ),
        annual_only: source_shape(response_request.source) != SourceShape::Weekly,
        chart_date,
        weeks,
        entries,
        total_entries,
        album_score_entries,
        request: response_request,
    })
}

fn detail_sources(kind: ChartKind) -> &'static [ChartSource] {
    match kind {
        ChartKind::Singles => &[
            ChartSource::OfficialUk,
            ChartSource::VgLista,
            ChartSource::TiISkuddet,
            ChartSource::Norsktoppen,
            ChartSource::Billboard,
        ],
        ChartKind::Albums => &[
            ChartSource::OfficialUk,
            ChartSource::VgLista,
            ChartSource::Billboard,
            ChartSource::AuroraScore,
        ],
    }
}

fn query_matching_ranks(
    connection: &Connection,
    page: &ChartPageRequest,
    artist_key: &str,
    title_key: &str,
) -> Result<Vec<i64>, String> {
    let table = table_for(page.kind, page.source)?;
    let shape = source_shape(page.source);
    let title_column = match (page.kind, page.source) {
        (ChartKind::Albums, ChartSource::Billboard) => "album_key",
        _ => "title_key",
    };
    let sql = match shape {
        SourceShape::Weekly => format!(
            r#"
            SELECT rank
            FROM {table}
            WHERE rank BETWEEN 1 AND 100
              AND artist_key = :artist_key AND {title_column} = :title_key
              AND ((:week_scope = 1 AND year = :selected_year AND week = :selected_week)
                OR (:week_scope = 0
                  AND (year > :from_year OR (year = :from_year AND week >= :from_week))
                  AND (year < :to_year OR (year = :to_year AND week <= :to_week))))
            "#,
        ),
        SourceShape::Annual => format!(
            r#"
            SELECT rank
            FROM {table}
            WHERE rank BETWEEN 1 AND 100
              AND artist_key = :artist_key AND {title_column} = :title_key
              AND year BETWEEN :from_year AND :to_year
            "#,
        ),
        SourceShape::Score => r#"
            WITH ranked AS MATERIALIZED (
              SELECT lower(trim(COALESCE(album_artist_display, ''))) AS artist_key,
                     lower(trim(COALESCE(album, ''))) AS title_key,
                     ROW_NUMBER() OVER (
                       ORDER BY album_score DESC, {year_column} DESC,
                                album_artist_display COLLATE NOCASE, album COLLATE NOCASE, id
                     ) AS rank
              FROM albums
              WHERE album_score IS NOT NULL
                AND {year_column} BETWEEN :from_year AND :to_year
            )
            SELECT rank FROM ranked
            WHERE artist_key = :artist_key AND title_key = :title_key
            "#
        .replace("{year_column}", page.year_basis.column()),
    };
    let mut statement = connection
        .prepare(&sql)
        .map_err(|error| format!("Could not prepare the chart source history: {error}"))?;
    match shape {
        SourceShape::Weekly => statement
            .query_map(
                named_params! {
                    ":artist_key": artist_key,
                    ":title_key": title_key,
                    ":week_scope": i64::from(page.scope == ChartScope::Week),
                    ":selected_year": page.selected_year,
                    ":selected_week": page.selected_week,
                    ":from_year": page.period.from_year,
                    ":from_week": page.period.from_week,
                    ":to_year": page.period.to_year,
                    ":to_week": page.period.to_week,
                },
                |row| row.get(0),
            )
            .map_err(|error| format!("Could not read the chart source history: {error}"))?
            .collect::<Result<Vec<_>, _>>(),
        SourceShape::Annual | SourceShape::Score => statement
            .query_map(
                named_params! {
                    ":artist_key": artist_key,
                    ":title_key": title_key,
                    ":from_year": page.period.from_year,
                    ":to_year": page.period.to_year,
                },
                |row| row.get(0),
            )
            .map_err(|error| format!("Could not read the chart source history: {error}"))?
            .collect::<Result<Vec<_>, _>>(),
    }
    .map_err(|error| format!("Could not decode the chart source history: {error}"))
}

fn query_item_detail(
    connection: &Connection,
    request: ChartItemDetailRequest,
) -> Result<ChartItemDetail, String> {
    validate_request(&request.page)?;
    if request.artist_key.chars().count() > 512 || request.title_key.chars().count() > 512 {
        return Err("The selected chart identity is invalid.".to_owned());
    }
    if request.page.source == ChartSource::PublishedUs {
        return published::detail(connection, request);
    }
    let mut source_ranks = Vec::new();
    for source in detail_sources(request.page.kind) {
        let mut page = request.page.clone();
        page.source = *source;
        if source_shape(*source) != SourceShape::Weekly {
            page.scope = ChartScope::Period;
        }
        let ranks =
            query_matching_ranks(connection, &page, &request.artist_key, &request.title_key)?;
        source_ranks.push(ChartSourceRank {
            source: *source,
            label: source_label(*source),
            best_rank: ranks.iter().copied().min(),
            appearances: u32::try_from(ranks.len()).unwrap_or(u32::MAX),
            weeks_at_number_one: u32::try_from(ranks.iter().filter(|rank| **rank == 1).count())
                .unwrap_or(u32::MAX),
            annual_only: source_shape(*source) != SourceShape::Weekly,
        });
    }
    Ok(ChartItemDetail { source_ranks })
}

fn validate_catalog_rank_request(request: &CatalogChartRankRequest) -> Result<(), String> {
    if request.track_ids.len() + request.album_ids.len() > 200 {
        return Err(
            "Chart rankings can be loaded for at most 200 library items at once.".to_owned(),
        );
    }
    if request
        .track_ids
        .iter()
        .any(|id| id.is_empty() || id.len() > 24 || !id.bytes().all(|byte| byte.is_ascii_digit()))
    {
        return Err("One or more track identities are invalid.".to_owned());
    }
    if request
        .album_ids
        .iter()
        .any(|id| id.trim().is_empty() || id.chars().count() > 512)
    {
        return Err("One or more album identities are invalid.".to_owned());
    }
    Ok(())
}

fn catalog_rankings_sql(kind: ChartKind, placeholders: &str) -> String {
    match kind {
        ChartKind::Singles => format!(
            "SELECT CAST(id AS TEXT), official_uk_rank, vg_lista_rank, \
                    ti_i_skuddet_rank, norsktoppen_rank, display_artist, title \
             FROM tracks WHERE id IN ({placeholders})"
        ),
        ChartKind::Albums => format!(
            "SELECT id, billboard_rank, official_uk_rank, vg_lista_rank \
             FROM albums WHERE id IN ({placeholders})"
        ),
    }
}

fn query_catalog_kind_rankings(
    connection: &Connection,
    ids: &[String],
    kind: ChartKind,
) -> Result<HashMap<String, Vec<CatalogChartRank>>, String> {
    // Track ids are integer rowids. Binding them as integers lets SQLite seek
    // each row; comparing CAST(id AS TEXT) would scan every track instead.
    let parameters = match kind {
        ChartKind::Singles => ids
            .iter()
            .filter_map(|id| id.parse::<i64>().ok())
            .map(Value::Integer)
            .collect::<Vec<_>>(),
        ChartKind::Albums => ids.iter().cloned().map(Value::Text).collect::<Vec<_>>(),
    };
    if parameters.is_empty() {
        return Ok(HashMap::new());
    }
    let placeholders = std::iter::repeat_n("?", parameters.len())
        .collect::<Vec<_>>()
        .join(", ");
    let sql = catalog_rankings_sql(kind, &placeholders);
    let mut statement = connection
        .prepare(&sql)
        .map_err(|error| format!("Could not prepare catalog chart rankings: {error}"))?;
    let sources = catalog_rank_sources(kind);
    let hot_100 = match kind {
        ChartKind::Singles => Some(
            crate::hot_100::index(connection)
                .map_err(|error| format!("Could not read the Billboard Hot 100: {error}"))?,
        ),
        ChartKind::Albums => None,
    };
    let rows = statement
        .query_map(params_from_iter(parameters), |row| {
            let entity_id = row.get(0)?;
            let mut ranks = Vec::new();
            if let Some(hot_100) = &hot_100 {
                let artist = row.get::<_, Option<String>>("display_artist")?;
                let title = row.get::<_, Option<String>>("title")?;
                if let Some(rank) =
                    hot_100.peak(&artist.unwrap_or_default(), &title.unwrap_or_default())
                {
                    ranks.push(CatalogChartRank {
                        source: ChartSource::PublishedUs,
                        label: "Billboard Hot 100",
                        short_label: "HOT",
                        rank,
                    });
                }
            }
            for (index, (source, short_label)) in sources.iter().enumerate() {
                if let Some(rank) = row
                    .get::<_, Option<i64>>(index + 1)?
                    .filter(|rank| *rank > 0)
                {
                    ranks.push(CatalogChartRank {
                        source: *source,
                        label: source_label(*source),
                        short_label,
                        rank,
                    });
                }
            }
            Ok((entity_id, ranks))
        })
        .map_err(|error| format!("Could not read catalog chart rankings: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Could not decode catalog chart rankings: {error}"))?;
    Ok(rows
        .into_iter()
        .filter(|(_, ranks)| !ranks.is_empty())
        .collect())
}

fn query_catalog_rankings(
    connection: &Connection,
    request: CatalogChartRankRequest,
) -> Result<CatalogChartRankings, String> {
    validate_catalog_rank_request(&request)?;
    let tracks = query_catalog_kind_rankings(connection, &request.track_ids, ChartKind::Singles)?;
    let albums = query_catalog_kind_rankings(connection, &request.album_ids, ChartKind::Albums)?;
    Ok(CatalogChartRankings { tracks, albums })
}

fn track_select_sql() -> &'static str {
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
    "#
}

fn load_track_by_id(
    connection: &Connection,
    track_id: i64,
    store: &StateStore,
) -> Result<TrackSummary, String> {
    let mut tracks = catalog::query_tracks(
        connection,
        track_select_sql(),
        named_params! { ":track_id": track_id },
        "chart track",
        Some(store),
    )?;
    tracks
        .pop()
        .ok_or_else(|| "That chart entry is no longer matched to a library track.".to_owned())
}

fn query_queue(
    connection: &Connection,
    request: ChartPageRequest,
    store: &StateStore,
) -> Result<Vec<TrackSummary>, String> {
    let page = query_page(connection, request.clone())?;
    let mut tracks = Vec::new();
    match request.kind {
        ChartKind::Singles => {
            for entry in page.entries {
                let Some(track_id) = entry.matched_track_id.and_then(|id| id.parse::<i64>().ok())
                else {
                    continue;
                };
                if let Ok(track) = load_track_by_id(connection, track_id, store) {
                    tracks.push(track);
                }
                if tracks.len() >= MAX_CHART_ITEMS {
                    break;
                }
            }
        }
        ChartKind::Albums => {
            let mut statement = connection
                .prepare_cached(&format!(
                    "{} ORDER BY COALESCE(NULLIF(t.disc_number, 0), 1), t.track_number, t.id",
                    track_select_sql()
                        .replace("WHERE t.id = :track_id", "WHERE t.album_id = :album_id")
                ))
                .map_err(|error| format!("Could not prepare chart-album playback: {error}"))?;
            for entry in page.entries {
                let Some(album_id) = entry.matched_album_id else {
                    continue;
                };
                let remaining = MAX_CHART_ITEMS.saturating_sub(tracks.len());
                if remaining == 0 {
                    break;
                }
                let mut album_tracks = statement
                    .query_map(
                        named_params! { ":album_id": album_id },
                        catalog::map_track_row,
                    )
                    .map_err(|error| format!("Could not read chart-album playback: {error}"))?
                    .take(remaining)
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(|error| format!("Could not decode chart-album playback: {error}"))?;
                catalog::apply_overlays(&mut album_tracks, Some(store))?;
                tracks.extend(album_tracks);
            }
        }
    }
    Ok(tracks)
}

pub(crate) fn load_chart_page(request: ChartPageRequest) -> Result<ChartPage, String> {
    let path = catalog::default_catalog_path()?;
    let connection = catalog::open_catalog(&path)?;
    query_page(&connection, request)
}

pub(crate) fn load_chart_item_detail(
    request: ChartItemDetailRequest,
) -> Result<ChartItemDetail, String> {
    let path = catalog::default_catalog_path()?;
    let connection = catalog::open_catalog(&path)?;
    query_item_detail(&connection, request)
}

pub(crate) fn load_catalog_chart_rankings(
    request: CatalogChartRankRequest,
) -> Result<CatalogChartRankings, String> {
    let path = catalog::default_catalog_path()?;
    let connection = catalog::open_catalog(&path)?;
    query_catalog_rankings(&connection, request)
}

pub(crate) fn load_chart_entry_track(
    track_id: String,
    store: &StateStore,
) -> Result<TrackSummary, String> {
    if track_id.is_empty()
        || track_id.len() > 24
        || !track_id.bytes().all(|byte| byte.is_ascii_digit())
    {
        return Err("The chart track identity is invalid.".to_owned());
    }
    let path = catalog::default_catalog_path()?;
    let connection = catalog::open_catalog(&path)?;
    load_track_by_id(
        &connection,
        track_id
            .parse::<i64>()
            .map_err(|_| "The chart track identity is invalid.".to_owned())?,
        store,
    )
}

pub(crate) fn load_chart_queue(
    request: ChartPageRequest,
    store: &StateStore,
) -> Result<Vec<TrackSummary>, String> {
    let path = catalog::default_catalog_path()?;
    let connection = catalog::open_catalog(&path)?;
    query_queue(&connection, request, store)
}

pub(crate) fn load_published_chart_series() -> Result<Vec<PublishedSeries>, String> {
    let connection = catalog::open_catalog(&catalog::default_catalog_path()?)?;
    published::series(&connection)
}
pub(crate) fn load_published_chart_weeks(chart: String, year: i32) -> Result<Vec<String>, String> {
    let connection = catalog::open_catalog(&catalog::default_catalog_path()?)?;
    published::weeks(&connection, &chart, year)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn artist_filters_combine_country_type_and_known_status() {
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch("CREATE TABLE musicbrainz_artist_infos (local_artist_key TEXT, artist_type TEXT, life_ended INTEGER, life_end_date TEXT);
            CREATE TABLE musicbrainz_artist_origin_countries (local_artist_key TEXT, country_code TEXT, country_name TEXT);
            INSERT INTO musicbrainz_artist_infos VALUES ('alive', 'Person', 0, NULL), ('unknown', 'Person', NULL, NULL), ('dead', 'Person', 1, NULL), ('dated', 'Person', 0, '2000'), ('band', 'Group', 1, NULL), ('active', 'Group', 0, NULL);
            INSERT INTO musicbrainz_artist_origin_countries VALUES ('alive', 'NO', 'Norway'), ('unknown', 'NO', 'Norway'), ('dead', 'US', 'United States'), ('band', 'NO', 'Norway');").unwrap();
        let mut filters = ChartArtistFilters {
            country: " norway ".into(),
            artist_type: "Person".into(),
            status: "alive".into(),
        };
        assert_eq!(
            filtered_artist_keys(&connection, &filters)
                .unwrap()
                .unwrap(),
            std::collections::HashSet::from(["alive".to_owned()])
        );
        filters.country.clear();
        filters.status = "dead".into();
        assert_eq!(
            filtered_artist_keys(&connection, &filters)
                .unwrap()
                .unwrap(),
            std::collections::HashSet::from(["dead".to_owned(), "dated".to_owned()])
        );
        filters.artist_type = "Group".into();
        filters.status = "disbanded".into();
        assert_eq!(
            filtered_artist_keys(&connection, &filters)
                .unwrap()
                .unwrap(),
            std::collections::HashSet::from(["band".to_owned()])
        );
        filters.status = "active".into();
        assert_eq!(
            filtered_artist_keys(&connection, &filters)
                .unwrap()
                .unwrap(),
            std::collections::HashSet::from(["active".to_owned()])
        );
        let empty = Connection::open_in_memory().unwrap();
        assert!(
            filtered_artist_keys(&empty, &ChartArtistFilters::default())
                .unwrap()
                .is_none()
        );
        assert!(filtered_artist_keys(&empty, &filters).is_err());
    }

    #[test]
    fn library_filter_handles_album_scores_and_empty_results() {
        let connection = score_connection();
        let mut request = score_request(ChartYearBasis::Year);
        request.library_status = "inLibrary".into();
        let page = query_page(&connection, request.clone()).unwrap();
        assert!(!page.entries.is_empty());
        assert!(
            page.entries
                .iter()
                .all(|entry| entry.matched_album_id.is_some())
        );
        request.library_status = "notInLibrary".into();
        let page = query_page(&connection, request).unwrap();
        assert_eq!(page.total_entries, 0);
        assert!(page.entries.is_empty());
        assert!(page.album_score_entries.is_empty());
    }

    #[test]
    fn filters_apply_before_limit_and_to_score_shelf() {
        let connection = score_connection();
        connection.execute_batch("CREATE TABLE musicbrainz_artist_infos (local_artist_key TEXT, artist_type TEXT, life_ended INTEGER, life_end_date TEXT);
            INSERT INTO musicbrainz_artist_infos VALUES ('test artist', 'Person', 0, NULL);
            INSERT INTO albums VALUES ('unmatched', 'Higher Score', 'Unknown', 1985, 1985, 2000, 100, NULL, NULL, 0);").unwrap();
        for index in 0..105 {
            connection.execute("INSERT INTO albums VALUES (?1, 'Higher Score', 'Unknown', 1985, 1985, 2000, 100, NULL, NULL, 0)", [format!("unmatched-{index}")]).unwrap();
        }
        let mut request = score_request(ChartYearBasis::Year);
        request.limit = 1;
        request.filters.artist_type = "Person".into();
        let page = query_page(&connection, request.clone()).unwrap();
        assert_eq!(page.total_entries, 1);
        assert_eq!(page.entries[0].title, "Year Match");
        assert_eq!(page.album_score_entries.len(), 1);
        request.filters.status = "dead".into();
        let page = query_page(&connection, request).unwrap();
        assert_eq!(page.total_entries, 0);
        assert!(page.entries.is_empty());
        assert!(page.album_score_entries.is_empty());
    }

    fn row(title: &str, rank: i64, week: u8) -> RawChartRow {
        RawChartRow {
            _year: 1985,
            _week: Some(week),
            rank,
            artist: "Artist".to_owned(),
            title: title.to_owned(),
            artist_key: "artist".to_owned(),
            title_key: title.to_lowercase(),
            previous_position: None,
            peak_position: None,
            appearances: None,
            matched_track_id: None,
            matched_album_id: None,
            matched_album_title: None,
            artwork_album_id: None,
            rating: None,
            loved: false,
            album_score: None,
            chart_date: None,
        }
    }

    #[test]
    fn period_charts_prioritize_number_one_weeks_before_points() {
        let rows = vec![
            row("One week champion", 1, 23),
            row("One week champion", 100, 24),
            row("Consistent runner-up", 2, 23),
            row("Consistent runner-up", 2, 24),
            row("Consistent runner-up", 2, 25),
        ];
        let (entries, _) = entries_from_rows(rows, ChartScope::Period, 10);
        assert_eq!(entries[0].title, "One week champion");
        assert_eq!(entries[0].weeks_at_number_one, 1);
        assert_eq!(entries[1].title, "Consistent runner-up");
    }

    #[test]
    fn full_chart_keeps_period_ranking_beyond_one_thousand_entries() {
        let rows = (0..1105)
            .map(|index| row(&format!("Song {index:04}"), index % 100 + 1, 1))
            .collect::<Vec<_>>();
        let (limited, total) = entries_from_rows(rows.clone(), ChartScope::Period, 100);
        let (full, full_total) = entries_from_rows(rows, ChartScope::Period, usize::MAX);
        assert_eq!(total, 1105);
        assert_eq!(full_total, total);
        assert_eq!(full.len(), total);
        assert_eq!(
            limited.iter().map(|entry| &entry.title).collect::<Vec<_>>(),
            full.iter()
                .take(100)
                .map(|entry| &entry.title)
                .collect::<Vec<_>>()
        );
        assert_eq!(full.last().unwrap().position, 1105);
    }

    #[test]
    fn full_score_chart_and_search_include_entries_beyond_the_page_limit() {
        let connection = score_connection();
        for index in 0..1105 {
            connection.execute("INSERT INTO albums VALUES (?1, ?2, 'Needle Artist', 1985, 1985, ?3, 100, NULL, NULL, 0)", rusqlite::params![format!("extra-{index}"), format!("Extra Album {index:04}"), 1105 - index]).unwrap();
        }
        let mut request = score_request(ChartYearBasis::Year);
        request.limit = 200;
        assert_eq!(
            query_page(&connection, request.clone())
                .unwrap()
                .entries
                .len(),
            200
        );
        request.limit = 0;
        for status in ["", "inLibrary"] {
            request.library_status = status.into();
            let page = query_page(&connection, request.clone()).unwrap();
            assert_eq!(page.entries.len(), 1106);
            assert_eq!(page.total_entries, page.entries.len());
        }
        request.limit = 1;
        request.search = " eXtRa AlBuM 1104 ".into();
        let page = query_page(&connection, request.clone()).unwrap();
        assert_eq!(page.total_entries, 1);
        assert_eq!(page.entries[0].title, "Extra Album 1104");
        assert_eq!(page.entries[0].position, 1106);
        request.search = "needle artist".into();
        let page = query_page(&connection, request.clone()).unwrap();
        assert_eq!(page.total_entries, 1105);
        assert_eq!(page.entries.len(), 1);
        request.search = "No such album".into();
        assert_eq!(query_page(&connection, request).unwrap().total_entries, 0);
    }

    #[test]
    #[ignore = "reads the user's live read-only Music Library chart tables"]
    fn live_1981_full_chart_and_search() {
        let connection = catalog::open_catalog(&catalog::default_catalog_path().unwrap()).unwrap();
        let mut request = score_request(ChartYearBasis::Year);
        request.kind = ChartKind::Singles;
        request.source = ChartSource::OfficialUk;
        request.period = ChartPeriod {
            from_year: 1981,
            from_week: 1,
            to_year: 1981,
            to_week: 53,
            label: "1981 W1 – 1981 W53".into(),
        };
        request.selected_year = 1981;
        let limited = query_page(&connection, request.clone()).unwrap();
        assert_eq!(limited.entries.len(), 100);
        request.limit = 200;
        assert_eq!(
            query_page(&connection, request.clone())
                .unwrap()
                .entries
                .len(),
            200
        );
        request.limit = 0;
        let full = query_page(&connection, request.clone()).unwrap();
        assert!(full.total_entries > 100);
        assert_eq!(full.entries.len(), full.total_entries);
        assert_eq!(full.entries[0].title, "STAND AND DELIVER");
        assert_eq!(
            limited
                .entries
                .iter()
                .map(|entry| &entry.title)
                .collect::<Vec<_>>(),
            full.entries
                .iter()
                .take(100)
                .map(|entry| &entry.title)
                .collect::<Vec<_>>()
        );
        let last = full.entries.last().unwrap();
        request.limit = 100;
        request.search = last.title.to_lowercase();
        let searched = query_page(&connection, request).unwrap();
        assert!(
            searched
                .entries
                .iter()
                .any(|entry| entry.position == last.position && entry.title_key == last.title_key)
        );
        println!("LIVE_1981_CHART={}", serde_json::to_string(&full).unwrap());
    }

    #[test]
    fn period_charts_keep_matched_album_title_with_its_identity() {
        let mut matched = row("Sports", 12, 1);
        matched.matched_album_id = Some("sports-expanded".into());
        matched.matched_album_title = Some("Sports (Expanded Edition)".into());
        let unmatched = row("Sports", 1, 2);
        let mut other_match = row("Sports", 2, 3);
        other_match.matched_album_id = Some("sports-original".into());
        other_match.matched_album_title = Some("Sports".into());
        for rows in [
            vec![matched.clone(), unmatched.clone()],
            vec![unmatched, matched.clone()],
            vec![other_match.clone(), matched.clone()],
            vec![matched, other_match],
        ] {
            let expected = if rows
                .iter()
                .any(|row| row.matched_album_id.as_deref() == Some("sports-original"))
            {
                ("sports-original", "Sports")
            } else {
                ("sports-expanded", "Sports (Expanded Edition)")
            };
            let (entries, total) = entries_from_rows(rows, ChartScope::Period, 10);
            assert_eq!(total, 1);
            assert_eq!(entries[0].matched_album_id.as_deref(), Some(expected.0));
            assert_eq!(entries[0].matched_album_title.as_deref(), Some(expected.1));
        }
    }

    #[test]
    fn all_album_archives_resolve_future_tag_and_chart_updates() {
        let connection = score_connection();
        connection.execute_batch("CREATE TABLE official_uk_album_chart_entries (
            id INTEGER, year INTEGER, week INTEGER, rank INTEGER, artist TEXT, title TEXT,
            artist_key TEXT, title_key TEXT, last_week INTEGER, peak INTEGER, weeks_on_chart INTEGER,
            chart_date TEXT, week_date TEXT, matched_album_id TEXT);
            INSERT INTO official_uk_album_chart_entries VALUES
              (1,1985,1,1,'Correct Artist','Correct Album','correct artist','correct album',NULL,NULL,NULL,'1985-01-01','1985-01-01',NULL);
            CREATE TABLE vg_lista_album_chart_entries AS SELECT * FROM official_uk_album_chart_entries;
            CREATE TABLE billboard_chart_entries AS SELECT id,year,rank,artist,title AS album,artist_key,title_key AS album_key,matched_album_id FROM official_uk_album_chart_entries;").unwrap();
        for source in [
            ChartSource::OfficialUk,
            ChartSource::VgLista,
            ChartSource::Billboard,
        ] {
            let mut request = score_request(ChartYearBasis::Year);
            request.source = source;
            assert!(
                query_page(&connection, request).unwrap().entries[0]
                    .matched_album_id
                    .is_none()
            );
        }
        connection.execute("UPDATE albums SET album='Correct Album', album_artist_display='Correct Artist' WHERE id='year-match'", []).unwrap();
        for source in [
            ChartSource::OfficialUk,
            ChartSource::VgLista,
            ChartSource::Billboard,
        ] {
            for scope in [ChartScope::Week, ChartScope::Period] {
                let mut request = score_request(ChartYearBasis::Year);
                request.source = source;
                request.scope = scope;
                let page = query_page(&connection, request).unwrap();
                assert_eq!(
                    page.entries[0].matched_album_id.as_deref(),
                    Some("year-match")
                );
                assert_eq!(page.entries[0].rating, Some(5.0));
                assert!(page.entries[0].loved);
            }
        }
        // A later archive import gains matches without any stored match IDs.
        connection.execute("INSERT INTO vg_lista_album_chart_entries SELECT 2,1985,2,1,artist,title,artist_key,title_key,last_week,peak,weeks_on_chart,chart_date,week_date,NULL FROM vg_lista_album_chart_entries", []).unwrap();
        let mut request = score_request(ChartYearBasis::Year);
        request.source = ChartSource::VgLista;
        let page = query_page(&connection, request).unwrap();
        assert_eq!(page.entries[0].appearances, 2);
        assert_eq!(
            page.entries[0].matched_album_id.as_deref(),
            Some("year-match")
        );
        connection
            .execute(
                "UPDATE vg_lista_album_chart_entries SET matched_album_id='removed-album'",
                [],
            )
            .unwrap();
        let mut request = score_request(ChartYearBasis::Year);
        request.source = ChartSource::VgLista;
        assert_eq!(
            query_page(&connection, request).unwrap().entries[0]
                .matched_album_id
                .as_deref(),
            Some("year-match")
        );
    }

    #[test]
    fn historical_album_charts_expose_catalog_titles_without_rewriting_chart_titles() {
        let connection = score_connection();
        connection.execute_batch(r#"
            INSERT INTO albums VALUES ('sports', 'Sports (Expanded Edition)', 'Huey Lewis and the News', 1983, 1999, NULL, NULL, NULL, NULL, 0);
            CREATE TABLE official_uk_album_chart_entries (
                id INTEGER, year INTEGER, week INTEGER, rank INTEGER, artist TEXT, title TEXT,
                artist_key TEXT, title_key TEXT, last_week INTEGER, peak INTEGER, weeks_on_chart INTEGER,
                chart_date TEXT, week_date TEXT, matched_album_id TEXT
            );
            INSERT INTO official_uk_album_chart_entries VALUES
                (1, 1985, 1, 12, 'Huey Lewis And The News', 'Sports', 'huey lewis and the news', 'sports', 11, 1, 5, '1985-01-01', '1985-01-01', 'sports'),
                (2, 1985, 1, 13, 'Missing', 'Missing Album', 'missing', 'missing album', NULL, NULL, NULL, '1985-01-01', '1985-01-01', 'deleted-album');
            CREATE TABLE vg_lista_album_chart_entries AS SELECT * FROM official_uk_album_chart_entries;
            CREATE TABLE billboard_chart_entries AS SELECT id, year, rank, artist, title AS album, artist_key, title_key AS album_key, matched_album_id FROM official_uk_album_chart_entries;
        "#).unwrap();
        for source in [
            ChartSource::OfficialUk,
            ChartSource::VgLista,
            ChartSource::Billboard,
        ] {
            for scope in [ChartScope::Week, ChartScope::Period] {
                let mut request = score_request(ChartYearBasis::Year);
                request.source = source;
                request.scope = scope;
                let page = query_page(&connection, request).unwrap();
                assert_eq!(page.entries[0].title, "Sports");
                assert_eq!(page.entries[0].matched_album_id.as_deref(), Some("sports"));
                assert_eq!(
                    page.entries[0].matched_album_title.as_deref(),
                    Some("Sports (Expanded Edition)")
                );
                assert_eq!(page.entries[1].matched_album_title, None);
            }
        }
        let score_page = query_page(&connection, score_request(ChartYearBasis::Year)).unwrap();
        assert_eq!(
            score_page.entries[0].matched_album_title.as_deref(),
            Some("Year Match")
        );
    }

    #[test]
    fn period_charts_use_second_places_as_the_next_tie_break() {
        let rows = vec![
            row("More seconds", 1, 23),
            row("More seconds", 2, 24),
            row("More seconds", 2, 25),
            row("More points", 1, 23),
            row("More points", 3, 24),
            row("More points", 3, 25),
            row("More points", 3, 26),
        ];
        let (entries, _) = entries_from_rows(rows, ChartScope::Period, 10);
        assert_eq!(entries[0].title, "More seconds");
    }

    #[test]
    fn requests_reject_incompatible_sources_and_unbounded_periods() {
        let mut request = ChartPageRequest {
            search: String::new(),
            library_status: String::new(),
            filters: ChartArtistFilters::default(),
            kind: ChartKind::Singles,
            source: ChartSource::AuroraScore,
            scope: ChartScope::Period,
            period: ChartPeriod {
                from_year: 1985,
                from_week: 1,
                to_year: 1985,
                to_week: 53,
                label: "1985".to_owned(),
            },
            published_chart: None,
            published_week: None,
            selected_year: 1985,
            selected_week: 23,
            year_basis: ChartYearBasis::Year,
            limit: 100,
        };
        assert!(validate_request(&request).is_err());
        request.source = ChartSource::OfficialUk;
        request.period.to_year = 2026;
        assert!(validate_request(&request).is_err());
    }

    #[test]
    fn catalog_rankings_read_music_library_materialized_values_directly() {
        let connection = Connection::open_in_memory().expect("chart ranking database");
        connection
            .execute_batch(
                r#"
                CREATE TABLE tracks (
                  id INTEGER PRIMARY KEY,
                  display_artist TEXT,
                  title TEXT,
                  billboard_single_rank INTEGER,
                  official_uk_rank INTEGER,
                  vg_lista_rank INTEGER,
                  ti_i_skuddet_rank INTEGER,
                  norsktoppen_rank INTEGER
                );
                CREATE TABLE albums (
                  id TEXT PRIMARY KEY,
                  billboard_rank INTEGER,
                  official_uk_rank INTEGER,
                  vg_lista_rank INTEGER
                );
                INSERT INTO tracks VALUES (7, 'The Beatles', 'Something', 4, 14, 1, 10, 15);
                INSERT INTO albums VALUES ('album-7', 14, 4, 1);
                "#,
            )
            .expect("chart ranking fixtures");
        connection
            .execute_batch(crate::hot_100::tests::CHARTS)
            .expect("Hot 100 fixtures");

        let rankings = query_catalog_rankings(
            &connection,
            CatalogChartRankRequest {
                track_ids: vec!["7".to_owned()],
                album_ids: vec!["album-7".to_owned()],
            },
        )
        .expect("catalog chart rankings");

        assert_eq!(
            rankings.tracks["7"]
                .iter()
                .map(|rank| (rank.short_label, rank.rank))
                .collect::<Vec<_>>(),
            vec![("HOT", 1), ("UK", 14), ("VG", 1), ("TI", 10), ("NT", 15)]
        );
        assert_eq!(
            rankings.albums["album-7"]
                .iter()
                .map(|rank| (rank.short_label, rank.rank))
                .collect::<Vec<_>>(),
            vec![("US", 14), ("UK", 4), ("NO", 1)]
        );

        let plan = connection
            .prepare(&format!(
                "EXPLAIN QUERY PLAN {}",
                catalog_rankings_sql(ChartKind::Singles, "?, ?")
            ))
            .expect("track ranking plan")
            .query_map([7_i64, 8], |row| row.get::<_, String>(3))
            .expect("track ranking plan rows")
            .collect::<Result<Vec<_>, _>>()
            .expect("track ranking plan details");
        assert!(
            plan.iter().all(|detail| !detail.starts_with("SCAN")),
            "track rankings must seek by rowid, got {plan:?}"
        );

        let oversized = query_catalog_rankings(
            &connection,
            CatalogChartRankRequest {
                track_ids: vec!["99999999999999999999".to_owned()],
                album_ids: Vec::new(),
            },
        )
        .expect("ids beyond the rowid range match nothing");
        assert!(oversized.tracks.is_empty());
    }

    fn score_request(year_basis: ChartYearBasis) -> ChartPageRequest {
        ChartPageRequest {
            search: String::new(),
            library_status: String::new(),
            filters: ChartArtistFilters::default(),
            kind: ChartKind::Albums,
            source: ChartSource::AuroraScore,
            scope: ChartScope::Period,
            period: ChartPeriod {
                from_year: 1985,
                from_week: 1,
                to_year: 1985,
                to_week: 53,
                label: "1985".to_owned(),
            },
            published_chart: None,
            published_week: None,
            selected_year: 1985,
            selected_week: 1,
            year_basis,
            limit: 100,
        }
    }

    fn score_connection() -> Connection {
        let connection = Connection::open_in_memory().expect("score database");
        connection
            .execute_batch(
                r#"
                CREATE TABLE albums (
                  id TEXT PRIMARY KEY,
                  album TEXT,
                  album_artist_display TEXT,
                  year INTEGER,
                  release_year INTEGER,
                  album_score REAL,
                  effective_album_rating INTEGER,
                  calculated_album_rating INTEGER,
                  album_rating INTEGER,
                  loved_tracks INTEGER NOT NULL
                );
                INSERT INTO albums VALUES
                  ('year-match', 'Year Match', 'Test Artist', 1985, 2005, 1000, 100, NULL, NULL, 1),
                  ('release-match', 'Release Match', 'Test Artist', 1975, 1985, 900, 80, NULL, NULL, 0);
                "#,
            )
            .expect("score fixtures");
        connection
    }

    #[test]
    fn aurora_score_defaults_to_year_and_can_use_release_year() {
        assert_eq!(ChartYearBasis::default(), ChartYearBasis::Year);
        let connection = score_connection();
        let year_request = score_request(ChartYearBasis::Year);
        let year_rows = query_rows(&connection, &year_request).expect("Year chart");
        assert_eq!(
            year_rows
                .iter()
                .map(|row| row.title.as_str())
                .collect::<Vec<_>>(),
            vec!["Year Match"]
        );
        let year_shelf =
            query_album_scores(&connection, &year_request.period, ChartYearBasis::Year)
                .expect("Year shelf");
        assert_eq!(year_shelf[0].id, "year-match");
        assert_eq!(
            query_matching_ranks(&connection, &year_request, "test artist", "year match")
                .expect("Year source rank"),
            vec![1]
        );

        let release_request = score_request(ChartYearBasis::ReleaseYear);
        let release_rows = query_rows(&connection, &release_request).expect("Release Year chart");
        assert_eq!(
            release_rows
                .iter()
                .map(|row| row.title.as_str())
                .collect::<Vec<_>>(),
            vec!["Release Match"]
        );
        let release_shelf = query_album_scores(
            &connection,
            &release_request.period,
            ChartYearBasis::ReleaseYear,
        )
        .expect("Release Year shelf");
        assert_eq!(release_shelf[0].id, "release-match");
        assert!(
            query_matching_ranks(&connection, &release_request, "test artist", "year match")
                .expect("Release Year source rank")
                .is_empty()
        );
    }

    #[test]
    #[ignore = "reads the user's live read-only Music Library chart tables"]
    fn live_catalog_opens_week_period_and_aurora_score_charts() {
        let path = catalog::default_catalog_path().expect("catalog path");
        let connection = catalog::open_catalog(&path).expect("open catalog");
        let base = ChartPageRequest {
            search: String::new(),
            library_status: String::new(),
            filters: ChartArtistFilters::default(),
            kind: ChartKind::Singles,
            source: ChartSource::OfficialUk,
            scope: ChartScope::Week,
            period: ChartPeriod {
                from_year: 1985,
                from_week: 23,
                to_year: 1985,
                to_week: 35,
                label: "Summer 1985".to_owned(),
            },
            published_chart: None,
            published_week: None,
            selected_year: 1985,
            selected_week: 23,
            year_basis: ChartYearBasis::Year,
            limit: 100,
        };
        let weekly = query_page(&connection, base.clone()).expect("weekly chart");
        assert!(!weekly.entries.is_empty());
        assert_eq!(weekly.entries[0].position, 1);
        let filtered = query_page(
            &connection,
            ChartPageRequest {
                search: String::new(),
                library_status: String::new(),
                filters: ChartArtistFilters {
                    country: "GB".into(),
                    artist_type: "Group".into(),
                    status: String::new(),
                },
                ..base.clone()
            },
        )
        .expect("live country and type filters");
        assert!(!filtered.entries.is_empty());
        assert!(filtered.total_entries < weekly.total_entries);
        let keys = filtered_artist_keys(&connection, &filtered.request.filters)
            .unwrap()
            .unwrap();
        assert!(
            filtered
                .entries
                .iter()
                .all(|entry| keys.contains(&entry.artist_key))
        );
        let weekly_detail = query_item_detail(
            &connection,
            ChartItemDetailRequest {
                page: base.clone(),
                artist_key: weekly.entries[0].artist_key.clone(),
                title_key: weekly.entries[0].title_key.clone(),
            },
        )
        .expect("weekly source history");
        assert_eq!(weekly_detail.source_ranks.len(), 5);
        assert!(weekly_detail.source_ranks[0].best_rank.is_some());
        let period = query_page(
            &connection,
            ChartPageRequest {
                scope: ChartScope::Period,
                ..base.clone()
            },
        )
        .expect("period chart");
        assert!(!period.entries.is_empty());
        assert!(period.entries[0].appearances >= period.entries[0].weeks_at_number_one);
        let score_request = ChartPageRequest {
            search: String::new(),
            library_status: String::new(),
            filters: ChartArtistFilters::default(),
            kind: ChartKind::Albums,
            source: ChartSource::AuroraScore,
            scope: ChartScope::Period,
            ..base
        };
        let scores = query_page(&connection, score_request.clone()).expect("Aurora Score chart");
        assert!(!scores.entries.is_empty());
        assert!(scores.entries[0].album_score.is_some());
        assert!(
            scores
                .entries
                .windows(2)
                .all(|pair| pair[0].album_score >= pair[1].album_score)
        );
        let score_detail = query_item_detail(
            &connection,
            ChartItemDetailRequest {
                page: score_request,
                artist_key: scores.entries[0].artist_key.clone(),
                title_key: scores.entries[0].title_key.clone(),
            },
        )
        .expect("album source history");
        assert_eq!(score_detail.source_ranks.len(), 4);
        assert!(score_detail.source_ranks[3].best_rank.is_some());
    }
}
