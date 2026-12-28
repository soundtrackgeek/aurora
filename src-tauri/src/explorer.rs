use crate::catalog_view::{CatalogView, GroupSql, GroupTarget, split_catalog_view};
use crate::{
    catalog::{
        ArtistSummary, TrackSummary, apply_overlays, attach_aurora_state, default_catalog_path,
        live_album_rated_tracks_sql, live_album_total_tracks_sql, map_track_row, open_catalog,
        parse_catalog_search, push_album_search_predicates, push_track_search_predicates,
    },
    ratings,
    state_store::StateStore,
    tag_model::LoveState,
};
use rusqlite::{Connection, OptionalExtension, Row, params_from_iter, types::Value};
use serde::{Deserialize, Serialize};

const DEFAULT_PAGE_SIZE: u16 = 50;
const MAX_PAGE_SIZE: u16 = 100;
const MAX_SEARCH_CHARS: usize = 256;
const MAX_FILTER_CHARS: usize = 256;
const MAX_CURSOR_CHARS: usize = 1024;

const TRACK_COLUMNS: &str = r#"t.id, t.title, t.album_artist_display, t.album, t.release_year,
    COALESCE(t.normalized_rating, CASE trim(t.rating_raw)
      WHEN '0.5' THEN 10 WHEN '1' THEN 20 WHEN '1.0' THEN 20
      WHEN '1.5' THEN 30 WHEN '2' THEN 40 WHEN '2.0' THEN 40
      WHEN '2.5' THEN 50 WHEN '3' THEN 60 WHEN '3.0' THEN 60
      WHEN '3.5' THEN 70 WHEN '4' THEN 80 WHEN '4.0' THEN 80
      WHEN '4.5' THEN 90 WHEN '5' THEN 100 WHEN '5.0' THEN 100 END),
    t.love, t.time_seconds, t.canonical_genre, l.play_count,
    t.album_id, t.file_path, t.filename, t.import_run_id, t.year AS original_year,
    t.publisher AS publisher, t.display_artist AS display_artist,
    t.track_number AS track_number"#;

const TRACK_RATING_EXPRESSION: &str = r#"COALESCE(t.normalized_rating, CASE trim(t.rating_raw)
      WHEN '0.5' THEN 10 WHEN '1' THEN 20 WHEN '1.0' THEN 20
      WHEN '1.5' THEN 30 WHEN '2' THEN 40 WHEN '2.0' THEN 40
      WHEN '2.5' THEN 50 WHEN '3' THEN 60 WHEN '3.0' THEN 60
      WHEN '3.5' THEN 70 WHEN '4' THEN 80 WHEN '4.0' THEN 80
      WHEN '4.5' THEN 90 WHEN '5' THEN 100 WHEN '5.0' THEN 100 END)"#;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ExploreCursor {
    pub(crate) value: String,
    pub(crate) id: String,
}

#[derive(Clone, Copy, Debug, Deserialize, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) enum TrackSort {
    #[default]
    Newest,
    Oldest,
    TitleAsc,
    TitleDesc,
    ArtistAsc,
    ArtistDesc,
    AlbumAsc,
    AlbumDesc,
    YearAsc,
    YearDesc,
    ReleaseYearAsc,
    ReleaseYearDesc,
    RatingAsc,
    RatingDesc,
    GenreAsc,
    GenreDesc,
    PublisherAsc,
    PublisherDesc,
    DurationAsc,
    DurationDesc,
    PlaysAsc,
    PlaysDesc,
    LoveAsc,
    LoveDesc,
    Random,
}

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct TrackPageRequest {
    pub(crate) page_size: Option<u16>,
    pub(crate) cursor: Option<ExploreCursor>,
    pub(crate) search: Option<String>,
    pub(crate) rating: Option<f64>,
    #[serde(default)]
    pub(crate) unrated: bool,
    pub(crate) love_state: Option<LoveState>,
    pub(crate) year_from: Option<i32>,
    pub(crate) year_to: Option<i32>,
    #[serde(default)]
    pub(crate) year_basis: YearBasis,
    #[serde(default)]
    pub(crate) missing_year: bool,
    pub(crate) genre: Option<String>,
    pub(crate) artist: Option<String>,
    pub(crate) sort: Option<TrackSort>,
    pub(crate) random_seed: Option<u32>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TrackPage {
    pub(crate) items: Vec<TrackSummary>,
    pub(crate) next_cursor: Option<ExploreCursor>,
    pub(crate) total_count: u64,
    /// The `group:` of each item, in item order; empty without one.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) groups: Vec<ItemGroup>,
}

/// Which `group:` group an item of a page is in.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ItemGroup {
    pub(crate) id: String,
    /// Equal for every item of one group.
    pub(crate) key: String,
    pub(crate) label: String,
}

#[derive(Clone, Copy, Debug, Deserialize, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) enum AlbumSort {
    Newest,
    Oldest,
    TitleAsc,
    TitleDesc,
    ArtistAsc,
    ArtistDesc,
    YearAsc,
    #[default]
    YearDesc,
    ReleaseYearAsc,
    ReleaseYearDesc,
    RatingAsc,
    RatingDesc,
    /// Album Score (`sort:score` / `sort:score..` / `sort:..score`); albums
    /// without a score come last.
    ScoreAsc,
    ScoreDesc,
    /// Final Album Score only (`sort:fscore` / `sort:fscore..` / `sort:..fscore`);
    /// albums still being rated and unrated albums come last.
    FinalScoreAsc,
    FinalScoreDesc,
    /// The Rank on the album card, best first (`sort:rank`), provisional
    /// ones included; see `RANK_SORT_EXPRESSION`.
    RankAsc,
    RankDesc,
    /// Final Rank only (`sort:frank`); albums still being rated come last.
    FinalRankAsc,
    FinalRankDesc,
    /// Artist Rank on the album cover, best first (`sort:arank`), provisional
    /// ones included; see `ARTIST_RANK_SORT_EXPRESSION`.
    ArtistRankAsc,
    ArtistRankDesc,
    /// Final Artist Rank only (`sort:afrank`); albums still being rated come last.
    FinalArtistRankAsc,
    FinalArtistRankDesc,
    Random,
}

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct AlbumPageRequest {
    pub(crate) page_size: Option<u16>,
    #[serde(default)]
    pub(crate) near_final_rank: bool,
    #[serde(default)]
    pub(crate) inbox_additions_only: bool,
    pub(crate) cursor: Option<ExploreCursor>,
    pub(crate) search: Option<String>,
    pub(crate) rating: Option<f64>,
    #[serde(default)]
    pub(crate) unrated: bool,
    pub(crate) year_from: Option<i32>,
    pub(crate) year_to: Option<i32>,
    #[serde(default)]
    pub(crate) year_basis: YearBasis,
    #[serde(default)]
    pub(crate) missing_year: bool,
    pub(crate) genre: Option<String>,
    pub(crate) artist: Option<String>,
    pub(crate) sort: Option<AlbumSort>,
    pub(crate) random_seed: Option<u32>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AlbumSummary {
    pub(crate) id: String,
    pub(crate) title: String,
    pub(crate) artist: String,
    pub(crate) artist_id: Option<String>,
    pub(crate) release_year: Option<i64>,
    pub(crate) original_year: Option<i64>,
    pub(crate) publisher: Option<String>,
    pub(crate) origin_country_code: Option<String>,
    pub(crate) origin_country_name: Option<String>,
    pub(crate) genre: Option<String>,
    pub(crate) total_tracks: i64,
    pub(crate) rated_tracks: i64,
    pub(crate) loved_tracks: i64,
    pub(crate) duration_seconds: i64,
    pub(crate) rating: Option<f64>,
    pub(crate) album_score: Option<f64>,
    /// Place by Album Score among the original year's albums in the same genre pool.
    pub(crate) year_rank: Option<u32>,
    /// Place by Album Score among the artist's fully rated albums, shown on the cover
    /// once at least one track is rated.
    pub(crate) artist_rank: Option<u32>,
    pub(crate) formats: Vec<String>,
    pub(crate) avg_bitrate_kbps: Option<f64>,
    /// Whether the folder and track files follow the tags; set on Albums view pages.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) naming: Option<crate::library_naming::AlbumNamingCheck>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AlbumPage {
    pub(crate) items: Vec<AlbumSummary>,
    pub(crate) next_cursor: Option<ExploreCursor>,
    pub(crate) total_count: u64,
    /// The `group:` of each item, in item order; empty without one.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) groups: Vec<ItemGroup>,
}

#[derive(Clone, Copy, Debug, Deserialize, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) enum YearBasis {
    #[default]
    Original,
    Release,
}

impl YearBasis {
    fn track_column(self) -> &'static str {
        match self {
            Self::Original => "t.year",
            Self::Release => "t.release_year",
        }
    }

    fn album_column(self) -> &'static str {
        match self {
            Self::Original => "a.year",
            Self::Release => "a.release_year",
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) enum ArtistSort {
    #[default]
    NameAsc,
    NameDesc,
    TrackCountAsc,
    TrackCountDesc,
}

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ArtistPageRequest {
    pub(crate) page_size: Option<u16>,
    pub(crate) cursor: Option<ExploreCursor>,
    pub(crate) search: Option<String>,
    pub(crate) genre: Option<String>,
    pub(crate) sort: Option<ArtistSort>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ArtistPage {
    pub(crate) items: Vec<ArtistSummary>,
    pub(crate) next_cursor: Option<ExploreCursor>,
    pub(crate) total_count: u64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AlbumDetail {
    pub(crate) album: AlbumSummary,
    pub(crate) tracks: Vec<TrackSummary>,
    pub(crate) tracks_truncated: bool,
    pub(crate) popularity: crate::lastfm::AlbumPopularity,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ArtistDetail {
    pub(crate) artist: ArtistSummary,
    pub(crate) albums: Vec<AlbumSummary>,
    pub(crate) albums_truncated: bool,
}

#[derive(Clone, Copy)]
enum CursorKind {
    Integer,
    NullableInteger,
    Text,
}

#[derive(Clone, Copy)]
struct SortDefinition<'a> {
    cursor_tag: &'a str,
    expression: &'a str,
    descending: bool,
    cursor_kind: CursorKind,
}

fn page_size(value: Option<u16>) -> Result<usize, String> {
    let value = value.unwrap_or(DEFAULT_PAGE_SIZE);
    if !(1..=MAX_PAGE_SIZE).contains(&value) {
        return Err(format!("Page size must be between 1 and {MAX_PAGE_SIZE}."));
    }
    Ok(usize::from(value))
}

fn bounded_optional_text(
    value: &Option<String>,
    label: &str,
    max_chars: usize,
) -> Result<Option<String>, String> {
    let Some(value) = value else {
        return Ok(None);
    };
    let value = value.trim();
    if value.is_empty() || value.chars().count() > max_chars {
        return Err(format!("{label} is invalid."));
    }
    Ok(Some(value.to_owned()))
}

fn validate_years(year_from: Option<i32>, year_to: Option<i32>) -> Result<(), String> {
    if year_from.is_some_and(|year| !(1000..=2999).contains(&year))
        || year_to.is_some_and(|year| !(1000..=2999).contains(&year))
        || matches!((year_from, year_to), (Some(from), Some(to)) if from > to)
    {
        return Err("Year range is invalid.".to_owned());
    }
    Ok(())
}

fn validate_year_selection(
    year_from: Option<i32>,
    year_to: Option<i32>,
    missing_year: bool,
) -> Result<(), String> {
    validate_years(year_from, year_to)?;
    if missing_year && (year_from.is_some() || year_to.is_some()) {
        return Err("Missing year cannot be combined with a year range.".to_owned());
    }
    Ok(())
}

fn rating_value(rating: Option<f64>, unrated: bool) -> Result<Option<i64>, String> {
    if rating.is_some() && unrated {
        return Err("Rating and unrated filters cannot be combined.".to_owned());
    }
    let Some(rating) = rating else {
        return Ok(None);
    };
    let doubled = rating * 2.0;
    if !rating.is_finite()
        || !(0.5..=5.0).contains(&rating)
        || (doubled - doubled.round()).abs() > f64::EPSILON
    {
        return Err("Rating filter must be a half-star value from 0.5 to 5.".to_owned());
    }
    Ok(Some((rating * 20.0).round() as i64))
}

fn validate_cursor(cursor: &ExploreCursor) -> Result<(), String> {
    if cursor.value.is_empty()
        || cursor.value.chars().count() > MAX_CURSOR_CHARS
        || cursor.id.is_empty()
        || cursor.id.chars().count() > MAX_CURSOR_CHARS
    {
        return Err("Page cursor is invalid.".to_owned());
    }
    Ok(())
}

fn cursor_parameter(value: &str, kind: CursorKind) -> Result<Value, String> {
    match kind {
        CursorKind::Integer | CursorKind::NullableInteger => value
            .parse::<i64>()
            .map(Value::Integer)
            .map_err(|_| "Page cursor is invalid.".to_owned()),
        CursorKind::Text => Ok(Value::Text(value.to_owned())),
    }
}

fn numeric_cursor_id(cursor: &ExploreCursor) -> Result<i64, String> {
    cursor
        .id
        .parse::<i64>()
        .map_err(|_| "Page cursor is invalid.".to_owned())
}

fn push_exact_filter(sql: &mut String, params: &mut Vec<Value>, column: &str, value: String) {
    sql.push_str(" AND ");
    sql.push_str(column);
    sql.push_str(" = ? COLLATE NOCASE");
    params.push(Value::Text(value));
}

fn push_year_filters(
    sql: &mut String,
    params: &mut Vec<Value>,
    column: &str,
    year_from: Option<i32>,
    year_to: Option<i32>,
) {
    if let Some(year) = year_from {
        sql.push_str(" AND ");
        sql.push_str(column);
        sql.push_str(" >= ?");
        params.push(Value::Integer(i64::from(year)));
    }
    if let Some(year) = year_to {
        sql.push_str(" AND ");
        sql.push_str(column);
        sql.push_str(" <= ?");
        params.push(Value::Integer(i64::from(year)));
    }
}

fn push_missing_year_filter(sql: &mut String, column: &str, missing_year: bool) {
    if missing_year {
        sql.push_str(" AND (");
        sql.push_str(column);
        sql.push_str(" IS NULL OR ");
        sql.push_str(column);
        sql.push_str(" NOT BETWEEN 1000 AND 2999)");
    }
}

fn push_keyset(
    sql: &mut String,
    params: &mut Vec<Value>,
    cursor: Option<&ExploreCursor>,
    sort: SortDefinition<'_>,
    id_expression: &str,
    numeric_id: bool,
) -> Result<(), String> {
    let Some(cursor) = cursor else {
        return Ok(());
    };
    validate_cursor(cursor)?;
    let prefix = format!("{}:", sort.cursor_tag);
    let cursor_value_text = cursor
        .value
        .strip_prefix(&prefix)
        .ok_or_else(|| "Page cursor does not match the current sort.".to_owned())?;
    let operator = if sort.descending { "<" } else { ">" };
    if matches!(sort.cursor_kind, CursorKind::NullableInteger) {
        sql.push_str(" AND (");
        if cursor_value_text == "unrated" {
            sql.push_str(sort.expression);
            sql.push_str(" IS NULL AND ");
            sql.push_str(id_expression);
            sql.push(' ');
            sql.push_str(operator);
            sql.push_str(" ?)");
            params.push(if numeric_id {
                Value::Integer(numeric_cursor_id(cursor)?)
            } else {
                Value::Text(cursor.id.clone())
            });
        } else {
            let cursor_value = cursor_parameter(cursor_value_text, sort.cursor_kind)?;
            sql.push('(');
            sql.push_str(sort.expression);
            sql.push_str(") ");
            sql.push_str(operator);
            sql.push_str(" ? OR (");
            sql.push_str(sort.expression);
            sql.push_str(") IS NULL OR ((");
            sql.push_str(sort.expression);
            sql.push_str(") = ? AND ");
            sql.push_str(id_expression);
            sql.push(' ');
            sql.push_str(operator);
            sql.push_str(" ?))");
            params.push(cursor_value.clone());
            params.push(cursor_value);
            params.push(if numeric_id {
                Value::Integer(numeric_cursor_id(cursor)?)
            } else {
                Value::Text(cursor.id.clone())
            });
        }
        return Ok(());
    }
    sql.push_str(" AND ((");
    sql.push_str(sort.expression);
    sql.push_str(") ");
    sql.push_str(operator);
    sql.push_str(" ? OR ((");
    sql.push_str(sort.expression);
    sql.push_str(") = ? AND ");
    sql.push_str(id_expression);
    sql.push(' ');
    sql.push_str(operator);
    sql.push_str(" ?))");
    let cursor_value = cursor_parameter(cursor_value_text, sort.cursor_kind)?;
    params.push(cursor_value.clone());
    params.push(cursor_value);
    params.push(if numeric_id {
        Value::Integer(numeric_cursor_id(cursor)?)
    } else {
        Value::Text(cursor.id.clone())
    });
    Ok(())
}

fn push_order_by(sql: &mut String, sort: SortDefinition<'_>, id_expression: &str) {
    let direction = if sort.descending { "DESC" } else { "ASC" };
    sql.push_str(" ORDER BY ");
    if matches!(sort.cursor_kind, CursorKind::NullableInteger) {
        sql.push('(');
        sql.push_str(sort.expression);
        sql.push_str(") IS NULL ASC, ");
    }
    sql.push('(');
    sql.push_str(sort.expression);
    sql.push_str(") ");
    sql.push_str(direction);
    sql.push_str(", ");
    sql.push_str(id_expression);
    sql.push(' ');
    sql.push_str(direction);
}

/// The score `sort:vibe` orders by: the search's first `vibe:` description.
fn vibe_sort(
    view: &CatalogView,
    search: Option<&crate::catalog::CatalogSearch>,
    score_sql: impl Fn(&str) -> String,
) -> Result<Option<String>, String> {
    if view.sort != Some(crate::catalog_view::ViewSort::Vibe) {
        return Ok(None);
    }
    search
        .and_then(crate::catalog::CatalogSearch::first_vibe)
        .map(|text| Some(score_sql(text)))
        .ok_or_else(|| {
            "sort:vibe orders by a vibe: description, like vibe:\"dark ambient\" sort:vibe."
                .to_owned()
        })
}

/// The best fit first; results without a score (outside `vibe:`) last.
fn vibe_sort_definition<'a>(cursor_tag: &'a str, expression: &'a str) -> SortDefinition<'a> {
    SortDefinition {
        cursor_tag,
        expression,
        descending: true,
        cursor_kind: CursorKind::NullableInteger,
    }
}

/// Takes `sort:` and `group:` out of the search text; `None` when nothing
/// else is left to search for.
fn split_view_search(search: Option<String>) -> Result<(Option<String>, CatalogView), String> {
    let Some(search) = search else {
        return Ok((None, CatalogView::default()));
    };
    let (rest, view) = split_catalog_view(&search)?;
    Ok(((!rest.trim().is_empty()).then_some(rest), view))
}

/// The page cursor's tag: the sort's, plus the grouping's.
fn page_cursor_tag(sort: &SortDefinition<'_>, group: Option<&GroupSql>) -> String {
    match group {
        Some(group) => format!("{}-{}", sort.cursor_tag, group.cursor_tag),
        None => sort.cursor_tag.to_owned(),
    }
}

/// The value saved in a page cursor: the group key, then the sort value.
fn page_cursor_value(
    sort: &SortDefinition<'_>,
    group: Option<&GroupSql>,
    group_key: Option<&str>,
    value: &str,
) -> String {
    match group {
        Some(_) => format!(
            "{}:{}\u{1f}{value}",
            page_cursor_tag(sort, group),
            group_key.unwrap_or_default()
        ),
        None => format!("{}:{value}", sort.cursor_tag),
    }
}

/// `push_keyset` behind a `group:`: rows after the cursor's group, or in its
/// group and after it by the sort.
fn push_grouped_keyset(
    sql: &mut String,
    params: &mut Vec<Value>,
    cursor: Option<&ExploreCursor>,
    sort: SortDefinition<'_>,
    group: Option<&GroupSql>,
    id_expression: &str,
    numeric_id: bool,
) -> Result<(), String> {
    let Some(group) = group else {
        return push_keyset(sql, params, cursor, sort, id_expression, numeric_id);
    };
    let Some(cursor) = cursor else {
        return Ok(());
    };
    validate_cursor(cursor)?;
    let prefix = format!("{}:", page_cursor_tag(&sort, Some(group)));
    let (group_key, value) = cursor
        .value
        .strip_prefix(&prefix)
        .and_then(|rest| rest.split_once('\u{1f}'))
        .ok_or_else(|| "Page cursor does not match the current sort.".to_owned())?;
    let inner = ExploreCursor {
        value: format!("{}:{value}", sort.cursor_tag),
        id: cursor.id.clone(),
    };
    let mut inner_sql = String::new();
    let mut inner_params = Vec::new();
    push_keyset(
        &mut inner_sql,
        &mut inner_params,
        Some(&inner),
        sort,
        id_expression,
        numeric_id,
    )?;
    let operator = if group.descending { "<" } else { ">" };
    sql.push_str(&format!(
        " AND (({key}) {operator} ? OR (({key}) = ?{inner_sql}))",
        key = group.key
    ));
    params.push(Value::Text(group_key.to_owned()));
    params.push(Value::Text(group_key.to_owned()));
    params.extend(inner_params);
    Ok(())
}

/// `push_order_by` behind a `group:`, which orders first.
fn push_grouped_order_by(
    sql: &mut String,
    sort: SortDefinition<'_>,
    group: Option<&GroupSql>,
    id_expression: &str,
) {
    let mut order = String::new();
    push_order_by(&mut order, sort, id_expression);
    match group {
        Some(group) => {
            let direction = if group.descending { "DESC" } else { "ASC" };
            let rest = order.strip_prefix(" ORDER BY ").unwrap_or(&order);
            sql.push_str(&format!(" ORDER BY ({}) {direction}, {rest}", group.key));
        }
        None => sql.push_str(&order),
    }
}

/// The SELECT columns that carry each row's group.
fn group_columns(group: Option<&GroupSql>) -> String {
    group.map_or_else(String::new, |group| {
        format!(
            ", ({}) AS group_key, ({}) AS group_label",
            group.key, group.label
        )
    })
}

fn read_group(
    row: &Row<'_>,
    group: Option<&GroupSql>,
) -> rusqlite::Result<Option<(String, String)>> {
    if group.is_none() {
        return Ok(None);
    }
    Ok(Some((row.get("group_key")?, row.get("group_label")?)))
}

fn track_sort(sort: TrackSort) -> SortDefinition<'static> {
    match sort {
        TrackSort::Random => SortDefinition {
            cursor_tag: "track-random",
            expression: "aurora_random_order(CAST(t.id AS TEXT))",
            descending: false,
            cursor_kind: CursorKind::Integer,
        },
        TrackSort::Newest => SortDefinition {
            cursor_tag: "track-added-desc",
            expression: "t.id",
            descending: true,
            cursor_kind: CursorKind::Integer,
        },
        TrackSort::Oldest => SortDefinition {
            cursor_tag: "track-added-asc",
            expression: "t.id",
            descending: false,
            cursor_kind: CursorKind::Integer,
        },
        TrackSort::TitleAsc => SortDefinition {
            cursor_tag: "track-title-asc",
            expression: "COALESCE(t.title, '') COLLATE NOCASE",
            descending: false,
            cursor_kind: CursorKind::Text,
        },
        TrackSort::TitleDesc => SortDefinition {
            cursor_tag: "track-title-desc",
            expression: "COALESCE(t.title, '') COLLATE NOCASE",
            descending: true,
            cursor_kind: CursorKind::Text,
        },
        TrackSort::ArtistAsc => SortDefinition {
            cursor_tag: "track-artist-asc",
            expression: "(COALESCE(t.album_artist_display, '') || char(31) || COALESCE(t.title, '')) COLLATE NOCASE",
            descending: false,
            cursor_kind: CursorKind::Text,
        },
        TrackSort::ArtistDesc => SortDefinition {
            cursor_tag: "track-artist-desc",
            expression: "(COALESCE(t.album_artist_display, '') || char(31) || COALESCE(t.title, '')) COLLATE NOCASE",
            descending: true,
            cursor_kind: CursorKind::Text,
        },
        TrackSort::AlbumAsc => SortDefinition {
            cursor_tag: "track-album-asc",
            expression: "(COALESCE(t.album, '') || char(31) || COALESCE(t.title, '')) COLLATE NOCASE",
            descending: false,
            cursor_kind: CursorKind::Text,
        },
        TrackSort::AlbumDesc => SortDefinition {
            cursor_tag: "track-album-desc",
            expression: "(COALESCE(t.album, '') || char(31) || COALESCE(t.title, '')) COLLATE NOCASE",
            descending: true,
            cursor_kind: CursorKind::Text,
        },
        TrackSort::YearAsc => SortDefinition {
            cursor_tag: "track-year-asc",
            expression: "CASE WHEN t.year BETWEEN 1000 AND 2999 THEN t.year END",
            descending: false,
            cursor_kind: CursorKind::NullableInteger,
        },
        TrackSort::YearDesc => SortDefinition {
            cursor_tag: "track-year-desc",
            expression: "CASE WHEN t.year BETWEEN 1000 AND 2999 THEN t.year END",
            descending: true,
            cursor_kind: CursorKind::NullableInteger,
        },
        TrackSort::ReleaseYearAsc => SortDefinition {
            cursor_tag: "track-release-year-asc",
            expression: "CASE WHEN t.release_year BETWEEN 1000 AND 2999 THEN t.release_year END",
            descending: false,
            cursor_kind: CursorKind::NullableInteger,
        },
        TrackSort::ReleaseYearDesc => SortDefinition {
            cursor_tag: "track-release-year-desc",
            expression: "CASE WHEN t.release_year BETWEEN 1000 AND 2999 THEN t.release_year END",
            descending: true,
            cursor_kind: CursorKind::NullableInteger,
        },
        TrackSort::RatingAsc => SortDefinition {
            cursor_tag: "track-rating-asc",
            expression: TRACK_RATING_EXPRESSION,
            descending: false,
            cursor_kind: CursorKind::NullableInteger,
        },
        TrackSort::RatingDesc => SortDefinition {
            cursor_tag: "track-rating-desc",
            expression: TRACK_RATING_EXPRESSION,
            descending: true,
            cursor_kind: CursorKind::NullableInteger,
        },
        TrackSort::GenreAsc => SortDefinition {
            cursor_tag: "track-genre-asc",
            expression: "(COALESCE(t.canonical_genre, '') || char(31) || COALESCE(t.title, '')) COLLATE NOCASE",
            descending: false,
            cursor_kind: CursorKind::Text,
        },
        TrackSort::GenreDesc => SortDefinition {
            cursor_tag: "track-genre-desc",
            expression: "(COALESCE(t.canonical_genre, '') || char(31) || COALESCE(t.title, '')) COLLATE NOCASE",
            descending: true,
            cursor_kind: CursorKind::Text,
        },
        TrackSort::PublisherAsc => SortDefinition {
            cursor_tag: "track-publisher-asc",
            expression: "(COALESCE(t.publisher, '') || char(31) || COALESCE(t.title, '')) COLLATE NOCASE",
            descending: false,
            cursor_kind: CursorKind::Text,
        },
        TrackSort::PublisherDesc => SortDefinition {
            cursor_tag: "track-publisher-desc",
            expression: "(COALESCE(t.publisher, '') || char(31) || COALESCE(t.title, '')) COLLATE NOCASE",
            descending: true,
            cursor_kind: CursorKind::Text,
        },
        TrackSort::DurationAsc => SortDefinition {
            cursor_tag: "track-duration-asc",
            expression: "CAST(t.time_seconds AS INTEGER)",
            descending: false,
            cursor_kind: CursorKind::NullableInteger,
        },
        TrackSort::DurationDesc => SortDefinition {
            cursor_tag: "track-duration-desc",
            expression: "CAST(t.time_seconds AS INTEGER)",
            descending: true,
            cursor_kind: CursorKind::NullableInteger,
        },
        TrackSort::PlaysAsc => SortDefinition {
            cursor_tag: "track-plays-asc",
            expression: "COALESCE(rp.plays, 0)",
            descending: false,
            cursor_kind: CursorKind::Integer,
        },
        TrackSort::PlaysDesc => SortDefinition {
            cursor_tag: "track-plays-desc",
            expression: "COALESCE(rp.plays, 0)",
            descending: true,
            cursor_kind: CursorKind::Integer,
        },
        TrackSort::LoveAsc => SortDefinition {
            cursor_tag: "track-love-asc",
            expression: "CASE upper(trim(COALESCE(t.love, ''))) WHEN 'L' THEN 2 WHEN 'B' THEN 0 ELSE 1 END",
            descending: false,
            cursor_kind: CursorKind::Integer,
        },
        TrackSort::LoveDesc => SortDefinition {
            cursor_tag: "track-love-desc",
            expression: "CASE upper(trim(COALESCE(t.love, ''))) WHEN 'L' THEN 2 WHEN 'B' THEN 0 ELSE 1 END",
            descending: true,
            cursor_kind: CursorKind::Integer,
        },
    }
}

// Use a seeded rank rather than SQLite random(): every keyset page must see the
// same ordering. IDs break rank collisions; cursor tags reject a different seed.
fn random_order_rank(id: &str, seed: u32) -> u32 {
    let mut hash = 2_166_136_261_u32 ^ seed;
    for byte in id.bytes() {
        hash = (hash ^ u32::from(byte)).wrapping_mul(16_777_619);
    }
    hash = (hash ^ (hash >> 16)).wrapping_mul(0x85eb_ca6b);
    hash = (hash ^ (hash >> 13)).wrapping_mul(0xc2b2_ae35);
    hash ^ (hash >> 16)
}

fn register_random_order(connection: &Connection, seed: u32) -> Result<(), String> {
    connection
        .create_scalar_function(
            "aurora_random_order",
            1,
            rusqlite::functions::FunctionFlags::SQLITE_UTF8
                | rusqlite::functions::FunctionFlags::SQLITE_DETERMINISTIC,
            move |context| {
                Ok(i64::from(random_order_rank(
                    &context.get::<String>(0)?,
                    seed,
                )))
            },
        )
        .map_err(|error| format!("Could not prepare random sorting: {error}"))
}

/// Songs show the user's own registered plays, which live in the listening
/// history databases. They are copied into a temp table keyed like history
/// (`normalize_track_key`) so the page can sort and paginate on them in SQL.
fn prepare_registered_track_plays(connection: &Connection) -> Result<(), String> {
    with_temp_writes(connection, || {
        connection.execute_batch(
            "CREATE TEMP TABLE IF NOT EXISTS aurora_registered_track_plays (
               track_key TEXT PRIMARY KEY, plays INTEGER NOT NULL) WITHOUT ROWID",
        )
    })
    .map_err(|error| format!("Could not prepare registered plays: {error}"))?;
    connection
        .create_scalar_function(
            "aurora_track_key",
            2,
            rusqlite::functions::FunctionFlags::SQLITE_UTF8
                | rusqlite::functions::FunctionFlags::SQLITE_DETERMINISTIC,
            |context| {
                let directory = context.get::<Option<String>>(0)?.unwrap_or_default();
                let filename = context.get::<Option<String>>(1)?.unwrap_or_default();
                Ok(crate::catalog::normalize_track_key(&directory, &filename))
            },
        )
        .map_err(|error| format!("Could not prepare registered plays: {error}"))
}

fn load_registered_track_plays(
    connection: &Connection,
    plays: &std::collections::HashMap<String, i64>,
) -> Result<(), String> {
    prepare_registered_track_plays(connection)?;
    with_temp_writes(connection, || {
        connection.execute_batch("DELETE FROM temp.aurora_registered_track_plays")?;
        let mut statement = connection
            .prepare("INSERT OR REPLACE INTO temp.aurora_registered_track_plays VALUES (?1, ?2)")?;
        for (key, count) in plays {
            statement.execute(rusqlite::params![key, count])?;
        }
        Ok(())
    })
    .map_err(|error| format!("Could not store registered plays: {error}"))
}

/// Temp tables are connection-private, so they may be written while the
/// catalog's `query_only` guard protects the real data. Restores the guard.
fn with_temp_writes<T>(
    connection: &Connection,
    write: impl FnOnce() -> rusqlite::Result<T>,
) -> rusqlite::Result<T> {
    let query_only: bool = connection.pragma_query_value(None, "query_only", |row| row.get(0))?;
    if query_only {
        connection.pragma_update(None, "query_only", false)?;
    }
    let result = write();
    if query_only {
        connection.pragma_update(None, "query_only", true)?;
    }
    result
}

fn filtered_row_count(
    connection: &Connection,
    filtered_sql: &str,
    params: &[Value],
    explorer_name: &str,
) -> Result<u64, String> {
    let projected = crate::artist_identity::project_sql(connection, filtered_sql);
    let count_sql = format!("SELECT COUNT(*) FROM ({projected}) AS filtered_rows");
    let count = connection
        .query_row(&count_sql, params_from_iter(params.iter()), |row| {
            row.get::<_, i64>(0)
        })
        .map_err(|error| format!("Could not count the {explorer_name} explorer: {error}"))?;
    u64::try_from(count)
        .map_err(|_| format!("The {explorer_name} explorer returned an invalid result count."))
}

fn track_page_from_connection(
    connection: &Connection,
    request: TrackPageRequest,
    store: Option<&StateStore>,
) -> Result<TrackPage, String> {
    let page_size = page_size(request.page_size)?;
    validate_year_selection(request.year_from, request.year_to, request.missing_year)?;
    let rating = rating_value(request.rating, request.unrated)?;
    let genre = bounded_optional_text(&request.genre, "Genre filter", MAX_FILTER_CHARS)?;
    let artist = bounded_optional_text(&request.artist, "Artist filter", MAX_FILTER_CHARS)?;
    let search = bounded_optional_text(&request.search, "Search text", MAX_SEARCH_CHARS)?;
    let (search, view) = split_view_search(search)?;
    let parsed_search = search.as_deref().map(parse_catalog_search).transpose()?;
    if parsed_search
        .as_ref()
        .is_some_and(|search| search.is_empty())
    {
        return Ok(TrackPage {
            items: Vec::new(),
            next_cursor: None,
            total_count: 0,
            groups: Vec::new(),
        });
    }
    let sort_choice = view
        .sort
        .map(crate::catalog_view::track_sort)
        .transpose()?
        .or(request.sort);
    let group = view.group.map(|group| {
        crate::catalog_view::group_sql(group, GroupTarget::Tracks, |column| {
            crate::artist_identity::key_sql(connection, column)
        })
    });
    let vibe = vibe_sort(&view, parsed_search.as_ref(), |text| {
        crate::vibe::track_sql(text, "t")
    })?;
    let mut sort = track_sort(sort_choice.unwrap_or_default());
    let random_tag = format!("track-random-{}", request.random_seed.unwrap_or(0));
    if let Some(expression) = &vibe {
        sort = vibe_sort_definition("track-vibe", expression);
    } else if sort_choice == Some(TrackSort::Random) {
        register_random_order(connection, request.random_seed.unwrap_or(0))?;
        sort.cursor_tag = &random_tag;
    }
    let mut params = Vec::<Value>::new();
    let mut predicates = String::from(
        " WHERE t.id NOT IN (SELECT track_id FROM temp.aurora_verified_files WHERE missing=1)",
    );
    if let Some(search) = &parsed_search {
        push_track_search_predicates(&mut predicates, &mut params, search);
    }
    if let Some(rating) = rating {
        predicates.push_str(" AND t.normalized_rating = ?");
        params.push(Value::Integer(rating));
    } else if request.unrated {
        predicates.push_str(" AND (t.normalized_rating IS NULL OR t.normalized_rating <= 0)");
    }
    if let Some(love_state) = request.love_state {
        match love_state {
            LoveState::Loved => predicates.push_str(" AND t.love = 'L'"),
            LoveState::Banned => predicates.push_str(" AND t.love = 'B'"),
            LoveState::Neutral => {
                predicates.push_str(" AND COALESCE(NULLIF(trim(t.love), ''), '') NOT IN ('L', 'B')")
            }
        }
    }
    push_year_filters(
        &mut predicates,
        &mut params,
        request.year_basis.track_column(),
        request.year_from,
        request.year_to,
    );
    push_missing_year_filter(
        &mut predicates,
        request.year_basis.track_column(),
        request.missing_year,
    );
    if let Some(genre) = genre {
        push_exact_filter(&mut predicates, &mut params, "t.canonical_genre", genre);
    }
    if let Some(artist) = artist {
        push_exact_filter(
            &mut predicates,
            &mut params,
            &crate::artist_identity::key_sql(connection, "t.album_artist_display"),
            crate::artist_identity::resolve(connection, &artist)?.0,
        );
    }
    let total_count = filtered_row_count(
        connection,
        &format!("SELECT t.id FROM tracks AS t{predicates}"),
        &params,
        "track",
    )?;
    prepare_registered_track_plays(connection)?;
    let mut sql = format!(
        "SELECT {TRACK_COLUMNS}, COALESCE(rp.plays, 0) AS registered_plays, COALESCE(CAST(({}) AS TEXT), 'unrated') AS cursor_value{} FROM tracks AS t LEFT JOIN lastfm_track_popularity AS l ON l.artist_key = lower(trim(t.album_artist_display)) AND l.track_key = lower(trim(t.title)) LEFT JOIN temp.aurora_registered_track_plays AS rp ON rp.track_key = aurora_track_key(t.file_path, t.filename){predicates}",
        sort.expression,
        group_columns(group.as_ref())
    );
    push_grouped_keyset(
        &mut sql,
        &mut params,
        request.cursor.as_ref(),
        sort,
        group.as_ref(),
        "t.id",
        true,
    )?;
    push_grouped_order_by(&mut sql, sort, group.as_ref(), "t.id");
    sql.push_str(" LIMIT ?");
    params.push(Value::Integer((page_size + 1) as i64));

    let mut statement = connection
        .prepare(&crate::artist_identity::project_sql(connection, &sql))
        .map_err(|error| format!("Could not prepare the track explorer: {error}"))?;
    let mut rows = statement
        .query(params_from_iter(params.iter()))
        .map_err(|error| format!("Could not read the track explorer: {error}"))?;
    let mut mapped =
        Vec::<(TrackSummary, String, Option<(String, String)>)>::with_capacity(page_size + 1);
    while let Some(row) = rows
        .next()
        .map_err(|error| format!("Could not read the track explorer: {error}"))?
    {
        mapped.push((
            map_track_row(row)
                .map_err(|error| format!("Could not decode the track explorer: {error}"))?,
            row.get("cursor_value")
                .map_err(|error| format!("Could not decode the track cursor: {error}"))?,
            read_group(row, group.as_ref())
                .map_err(|error| format!("Could not decode the track group: {error}"))?,
        ));
    }
    let has_more = mapped.len() > page_size;
    mapped.truncate(page_size);
    let next_cursor = has_more.then(|| {
        let (track, value, row_group) = mapped.last().expect("a page with more rows has an item");
        ExploreCursor {
            value: page_cursor_value(
                &sort,
                group.as_ref(),
                row_group.as_ref().map(|(key, _)| key.as_str()),
                value,
            ),
            id: track.id.clone(),
        }
    });
    let mut groups = Vec::new();
    let mut items = Vec::with_capacity(mapped.len());
    for (track, _, row_group) in mapped {
        if let Some((key, label)) = row_group {
            groups.push(ItemGroup {
                id: track.id.clone(),
                key,
                label,
            });
        }
        items.push(track);
    }
    apply_overlays(&mut items, store)?;
    crate::artist_identity::attach_tracks(connection, &mut items)?;
    Ok(TrackPage {
        items,
        next_cursor,
        total_count,
        groups,
    })
}

fn map_album_row(row: &Row<'_>) -> rusqlite::Result<AlbumSummary> {
    let effective_rating: Option<f64> = row.get(10)?;
    Ok(AlbumSummary {
        id: row.get(0)?,
        artist_id: row.get("artist_identity_id").unwrap_or(None),
        title: row
            .get::<_, Option<String>>(1)?
            .unwrap_or_else(|| "Unknown Album".to_owned()),
        artist: row
            .get::<_, Option<String>>(2)?
            .unwrap_or_else(|| "Unknown Artist".to_owned()),
        release_year: row.get(3)?,
        original_year: row.get(11)?,
        publisher: match row.as_ref().column_index("publisher") {
            Ok(index) => row.get(index)?,
            Err(_) => None,
        },
        origin_country_code: match row.as_ref().column_index("origin_country_code") {
            Ok(index) => row.get(index)?,
            Err(_) => None,
        },
        origin_country_name: match row.as_ref().column_index("origin_country_name") {
            Ok(index) => row.get(index)?,
            Err(_) => None,
        },
        genre: row.get(4)?,
        total_tracks: row.get(5)?,
        rated_tracks: row.get(6)?,
        loved_tracks: row.get(7)?,
        duration_seconds: row.get(8)?,
        rating: effective_rating.map(|rating| rating / 20.0),
        album_score: row.get(9)?,
        year_rank: None,
        artist_rank: None,
        formats: match row.as_ref().column_index("formats") {
            Ok(index) => row
                .get::<_, Option<String>>(index)?
                .map(|value| {
                    let mut formats = value
                        .split(',')
                        .map(str::trim)
                        .filter(|value| !value.is_empty())
                        .map(str::to_owned)
                        .collect::<Vec<_>>();
                    formats.sort_by_key(|value| value.to_ascii_lowercase());
                    formats.dedup_by(|left, right| left.eq_ignore_ascii_case(right));
                    formats
                })
                .unwrap_or_default(),
            Err(_) => Vec::new(),
        },
        avg_bitrate_kbps: match row.as_ref().column_index("avg_bitrate_kbps") {
            Ok(index) => row.get(index)?,
            Err(_) => None,
        },
        naming: None,
    })
}

fn album_sort(sort: AlbumSort) -> SortDefinition<'static> {
    match sort {
        AlbumSort::Random => SortDefinition {
            cursor_tag: "album-random",
            expression: "aurora_random_order(CAST(a.id AS TEXT))",
            descending: false,
            cursor_kind: CursorKind::Integer,
        },
        AlbumSort::Newest => SortDefinition {
            cursor_tag: "album-added-desc",
            expression: "COALESCE((SELECT addition.added_at_ms FROM aurora_state.album_additions AS addition WHERE addition.album_id = a.id), (SELECT MAX(album_track.id) FROM tracks AS album_track WHERE album_track.album_id = a.id))",
            descending: true,
            cursor_kind: CursorKind::Integer,
        },
        AlbumSort::Oldest => SortDefinition {
            cursor_tag: "album-added-asc",
            expression: "COALESCE((SELECT addition.added_at_ms FROM aurora_state.album_additions AS addition WHERE addition.album_id = a.id), (SELECT MAX(album_track.id) FROM tracks AS album_track WHERE album_track.album_id = a.id))",
            descending: false,
            cursor_kind: CursorKind::Integer,
        },
        AlbumSort::TitleAsc => SortDefinition {
            cursor_tag: "album-title-asc",
            expression: "COALESCE(a.album, '') COLLATE NOCASE",
            descending: false,
            cursor_kind: CursorKind::Text,
        },
        AlbumSort::TitleDesc => SortDefinition {
            cursor_tag: "album-title-desc",
            expression: "COALESCE(a.album, '') COLLATE NOCASE",
            descending: true,
            cursor_kind: CursorKind::Text,
        },
        AlbumSort::ArtistAsc => SortDefinition {
            cursor_tag: "album-artist-asc",
            expression: "(COALESCE(a.album_artist_display, '') || char(31) || COALESCE(a.album, '')) COLLATE NOCASE",
            descending: false,
            cursor_kind: CursorKind::Text,
        },
        AlbumSort::ArtistDesc => SortDefinition {
            cursor_tag: "album-artist-desc",
            expression: "(COALESCE(a.album_artist_display, '') || char(31) || COALESCE(a.album, '')) COLLATE NOCASE",
            descending: true,
            cursor_kind: CursorKind::Text,
        },
        AlbumSort::YearAsc => SortDefinition {
            cursor_tag: "album-year-asc",
            expression: "CASE WHEN a.year BETWEEN 1000 AND 2999 THEN a.year END",
            descending: false,
            cursor_kind: CursorKind::NullableInteger,
        },
        AlbumSort::YearDesc => SortDefinition {
            cursor_tag: "album-year-desc",
            expression: "CASE WHEN a.year BETWEEN 1000 AND 2999 THEN a.year END",
            descending: true,
            cursor_kind: CursorKind::NullableInteger,
        },
        AlbumSort::ReleaseYearAsc => SortDefinition {
            cursor_tag: "album-release-year-asc",
            expression: "CASE WHEN a.release_year BETWEEN 1000 AND 2999 THEN a.release_year END",
            descending: false,
            cursor_kind: CursorKind::NullableInteger,
        },
        AlbumSort::ReleaseYearDesc => SortDefinition {
            cursor_tag: "album-release-year-desc",
            expression: "CASE WHEN a.release_year BETWEEN 1000 AND 2999 THEN a.release_year END",
            descending: true,
            cursor_kind: CursorKind::NullableInteger,
        },
        AlbumSort::RatingAsc => SortDefinition {
            cursor_tag: "album-rating-asc",
            expression: "a.effective_album_rating",
            descending: false,
            cursor_kind: CursorKind::NullableInteger,
        },
        AlbumSort::RatingDesc => SortDefinition {
            cursor_tag: "album-rating-desc",
            expression: "a.effective_album_rating",
            descending: true,
            cursor_kind: CursorKind::NullableInteger,
        },
        AlbumSort::ScoreAsc => SortDefinition {
            cursor_tag: "album-score-asc",
            expression: SCORE_SORT_EXPRESSION,
            descending: false,
            cursor_kind: CursorKind::NullableInteger,
        },
        AlbumSort::ScoreDesc => SortDefinition {
            cursor_tag: "album-score-desc",
            expression: SCORE_SORT_EXPRESSION,
            descending: true,
            cursor_kind: CursorKind::NullableInteger,
        },
        AlbumSort::FinalScoreAsc => SortDefinition {
            cursor_tag: "album-final-score-asc",
            expression: FINAL_SCORE_SORT_EXPRESSION,
            descending: false,
            cursor_kind: CursorKind::NullableInteger,
        },
        AlbumSort::FinalScoreDesc => SortDefinition {
            cursor_tag: "album-final-score-desc",
            expression: FINAL_SCORE_SORT_EXPRESSION,
            descending: true,
            cursor_kind: CursorKind::NullableInteger,
        },
        AlbumSort::RankAsc => SortDefinition {
            cursor_tag: "album-rank-asc",
            expression: RANK_SORT_EXPRESSION,
            descending: false,
            cursor_kind: CursorKind::NullableInteger,
        },
        AlbumSort::RankDesc => SortDefinition {
            cursor_tag: "album-rank-desc",
            expression: RANK_SORT_EXPRESSION,
            descending: true,
            cursor_kind: CursorKind::NullableInteger,
        },
        AlbumSort::FinalRankAsc => SortDefinition {
            cursor_tag: "album-final-rank-asc",
            expression: FINAL_RANK_SORT_EXPRESSION,
            descending: false,
            cursor_kind: CursorKind::NullableInteger,
        },
        AlbumSort::FinalRankDesc => SortDefinition {
            cursor_tag: "album-final-rank-desc",
            expression: FINAL_RANK_SORT_EXPRESSION,
            descending: true,
            cursor_kind: CursorKind::NullableInteger,
        },
        AlbumSort::ArtistRankAsc => SortDefinition {
            cursor_tag: "album-artist-rank-asc",
            expression: ARTIST_RANK_SORT_EXPRESSION,
            descending: false,
            cursor_kind: CursorKind::NullableInteger,
        },
        AlbumSort::ArtistRankDesc => SortDefinition {
            cursor_tag: "album-artist-rank-desc",
            expression: ARTIST_RANK_SORT_EXPRESSION,
            descending: true,
            cursor_kind: CursorKind::NullableInteger,
        },
        AlbumSort::FinalArtistRankAsc => SortDefinition {
            cursor_tag: "album-final-artist-rank-asc",
            expression: FINAL_ARTIST_RANK_SORT_EXPRESSION,
            descending: false,
            cursor_kind: CursorKind::NullableInteger,
        },
        AlbumSort::FinalArtistRankDesc => SortDefinition {
            cursor_tag: "album-final-artist-rank-desc",
            expression: FINAL_ARTIST_RANK_SORT_EXPRESSION,
            descending: true,
            cursor_kind: CursorKind::NullableInteger,
        },
    }
}

/// Album Score scaled to integer micro-points for `sort:score`, including
/// live rating edits; albums without a score are NULL and come last.
const SCORE_SORT_EXPRESSION: &str = "CASE WHEN (CASE WHEN live.album_id IS NOT NULL THEN live.album_score ELSE a.album_score END) IS NOT NULL THEN CAST(ROUND((CASE WHEN live.album_id IS NOT NULL THEN live.album_score ELSE a.album_score END) * 1000000) AS INTEGER) END";
/// The same for `sort:fscore`, NULL until every track is rated.
const FINAL_SCORE_SORT_EXPRESSION: &str = "CASE WHEN (CASE WHEN live.album_id IS NOT NULL THEN live.album_score ELSE a.album_score END) IS NOT NULL AND COALESCE((SELECT live_state.total_tracks > 0 AND live_state.rated_tracks >= live_state.total_tracks FROM temp.aurora_live_album_rating_state AS live_state WHERE live_state.album_id = a.id), a.total_tracks > 0 AND a.rated_tracks >= a.total_tracks) THEN CAST(ROUND((CASE WHEN live.album_id IS NOT NULL THEN live.album_score ELSE a.album_score END) * 1000000) AS INTEGER) END";
/// One integer per album for `sort:rank`: the Rank in the billions, less the
/// Album Score in thousandths, so equal ranks put the higher score first and one
/// keyset cursor pages through both. Albums without a Rank are NULL and come
/// last. Reads `temp.aurora_album_ranks` (`prepare_album_ranks`).
const RANK_SORT_EXPRESSION: &str = "(SELECT rank_order.rank_key FROM temp.aurora_album_ranks AS rank_order WHERE rank_order.album_id = a.id)";
/// The same for `sort:frank`, NULL until every track is rated.
const FINAL_RANK_SORT_EXPRESSION: &str = "(SELECT rank_order.final_rank_key FROM temp.aurora_album_ranks AS rank_order WHERE rank_order.album_id = a.id)";
/// One integer per album for `sort:arank`: artist Rank in the billions, less the
/// Album Score in thousandths, NULL until at least one track is rated.
const ARTIST_RANK_SORT_EXPRESSION: &str = "(SELECT rank_order.rank_key FROM temp.aurora_album_artist_ranks AS rank_order WHERE rank_order.album_id = a.id)";
/// The same for `sort:afrank`, NULL until every track is rated.
const FINAL_ARTIST_RANK_SORT_EXPRESSION: &str = "(SELECT rank_order.final_rank_key FROM temp.aurora_album_artist_ranks AS rank_order WHERE rank_order.album_id = a.id)";

/// Materializes every album's Rank for one `sort:rank` or `sort:frank` page,
/// from the connection's live ratings, so the sort reads an indexed table per row.
fn prepare_album_ranks(connection: &Connection) -> Result<(), String> {
    let query_only: bool = connection
        .pragma_query_value(None, "query_only", |row| row.get(0))
        .map_err(|error| error.to_string())?;
    connection
        .pragma_update(None, "query_only", false)
        .map_err(|error| error.to_string())?;
    let result = connection.execute_batch(&format!(
        "CREATE TEMP TABLE IF NOT EXISTS aurora_album_ranks (album_id TEXT PRIMARY KEY, rank_key INTEGER NOT NULL, final_rank_key INTEGER) WITHOUT ROWID;
         DELETE FROM temp.aurora_album_ranks;
         INSERT INTO temp.aurora_album_ranks (album_id, rank_key, final_rank_key)
         SELECT album_id, album_rank * 1000000000 - score_key, final_rank * 1000000000 - score_key
         FROM (SELECT *, MIN(999999999, MAX(0, CAST(ROUND(album_score * 1000) AS INTEGER))) AS score_key FROM ({}));",
        crate::album_rank::ranks_sql()
    ));
    connection
        .pragma_update(None, "query_only", query_only)
        .map_err(|error| error.to_string())?;
    result.map_err(|error| format!("Could not rank the albums: {error}"))
}

/// Materializes every album's Artist Rank for one `sort:arank` or `sort:afrank`
/// page, from the connection's live ratings, so the sort reads an indexed table.
fn prepare_album_artist_ranks(connection: &Connection) -> Result<(), String> {
    let query_only: bool = connection
        .pragma_query_value(None, "query_only", |row| row.get(0))
        .map_err(|error| error.to_string())?;
    connection
        .pragma_update(None, "query_only", false)
        .map_err(|error| error.to_string())?;
    let ranks_sql =
        crate::artist_identity::project_sql(connection, &crate::album_rank::artist_ranks_sql());
    let result = connection.execute_batch(&format!(
        "CREATE TEMP TABLE IF NOT EXISTS aurora_album_artist_ranks (album_id TEXT PRIMARY KEY, rank_key INTEGER NOT NULL, final_rank_key INTEGER) WITHOUT ROWID;
         DELETE FROM temp.aurora_album_artist_ranks;
         INSERT INTO temp.aurora_album_artist_ranks (album_id, rank_key, final_rank_key)
         SELECT album_id, artist_rank * 1000000000 - score_key, final_artist_rank * 1000000000 - score_key
         FROM (SELECT *, MIN(999999999, MAX(0, CAST(ROUND(album_score * 1000) AS INTEGER))) AS score_key FROM ({ranks_sql}));"
    ));
    connection
        .pragma_update(None, "query_only", query_only)
        .map_err(|error| error.to_string())?;
    result.map_err(|error| format!("Could not rank the albums by artist: {error}"))
}

fn album_page_from_connection(
    connection: &Connection,
    request: AlbumPageRequest,
) -> Result<AlbumPage, String> {
    let page_size = page_size(request.page_size)?;
    validate_year_selection(request.year_from, request.year_to, request.missing_year)?;
    let rating = rating_value(request.rating, request.unrated)?;
    let genre = bounded_optional_text(&request.genre, "Genre filter", MAX_FILTER_CHARS)?;
    let artist = bounded_optional_text(&request.artist, "Artist filter", MAX_FILTER_CHARS)?;
    let search = bounded_optional_text(&request.search, "Search text", MAX_SEARCH_CHARS)?;
    let (search, view) = split_view_search(search)?;
    let parsed_search = search.as_deref().map(parse_catalog_search).transpose()?;
    if parsed_search
        .as_ref()
        .is_some_and(|search| search.is_empty())
    {
        return Ok(AlbumPage {
            items: Vec::new(),
            next_cursor: None,
            total_count: 0,
            groups: Vec::new(),
        });
    }
    let plain_match_query = parsed_search
        .as_ref()
        .and_then(|search| search.plain_fts_query().map(str::to_owned));
    let sort_choice = view
        .sort
        .map(crate::catalog_view::album_sort)
        .transpose()?
        .or(request.sort);
    let group = view.group.map(|group| {
        crate::catalog_view::group_sql(group, GroupTarget::Albums, |column| {
            crate::artist_identity::key_sql(connection, column)
        })
    });
    let vibe = vibe_sort(&view, parsed_search.as_ref(), |text| {
        crate::vibe::album_sql(text, "a.id")
    })?;
    let mut sort = album_sort(sort_choice.unwrap_or_default());
    let random_tag = format!("album-random-{}", request.random_seed.unwrap_or(0));
    if let Some(expression) = &vibe {
        sort = vibe_sort_definition("album-vibe", expression);
    } else if sort_choice == Some(AlbumSort::Random) {
        register_random_order(connection, request.random_seed.unwrap_or(0))?;
        sort.cursor_tag = &random_tag;
    } else if matches!(
        sort_choice,
        Some(
            AlbumSort::RankAsc
                | AlbumSort::RankDesc
                | AlbumSort::FinalRankAsc
                | AlbumSort::FinalRankDesc
        )
    ) {
        prepare_album_ranks(connection)?;
    } else if matches!(
        sort_choice,
        Some(
            AlbumSort::ArtistRankAsc
                | AlbumSort::ArtistRankDesc
                | AlbumSort::FinalArtistRankAsc
                | AlbumSort::FinalArtistRankDesc
        )
    ) {
        prepare_album_artist_ranks(connection)?;
    }
    let mut params = Vec::<Value>::new();
    let origin_key = crate::artist_identity::key_sql(connection, "a.album_artist_display");
    let artist_reference =
        crate::artist_identity::reference_sql(connection, "a.album_artist_display");
    let live_genre = crate::live_genres::album_sql("a");
    let live_total_tracks = live_album_total_tracks_sql("a");
    let live_rated_tracks = live_album_rated_tracks_sql("a");
    let display_sql = format!(
        "SELECT a.id, a.album, a.album_artist_display, a.release_year, {live_genre}, {live_total_tracks}, {live_rated_tracks}, CASE WHEN live.album_id IS NOT NULL THEN live.loved_tracks ELSE a.loved_tracks END, CASE WHEN live.album_id IS NOT NULL THEN live.total_seconds ELSE a.total_seconds END, CASE WHEN live.album_id IS NOT NULL THEN live.album_score ELSE a.album_score END, CASE WHEN live.album_id IS NOT NULL THEN live.rating ELSE a.effective_album_rating END, a.year, a.publisher AS publisher, origin.country_code AS origin_country_code, origin.country_name AS origin_country_name, quality.formats AS formats, quality.avg_bitrate_kbps AS avg_bitrate_kbps, {artist_reference} AS artist_identity_id, COALESCE(CAST(({}) AS TEXT), 'unrated') AS cursor_value{} FROM albums AS a LEFT JOIN temp.aurora_live_album_metrics live ON live.album_id = a.id LEFT JOIN musicbrainz_artist_origin_countries AS origin ON origin.local_artist_key = {origin_key} LEFT JOIN music_doctor_album_quality AS quality ON quality.album_id = a.id",
        sort.expression,
        group_columns(group.as_ref())
    );
    let mut sql = String::from(" WHERE 1 = 1");
    if request.inbox_additions_only {
        sql.push_str(" AND a.id IN (SELECT album_id FROM aurora_state.album_additions)");
    }
    if request.near_final_rank {
        sql.push_str(&format!(
            " AND a.year BETWEEN 1000 AND 2999 AND ({live_rated_tracks}) > 0
              AND ({live_total_tracks}) - ({live_rated_tracks}) BETWEEN 1 AND 2"
        ));
    }
    if let Some(match_query) = plain_match_query {
        sql.push_str(" AND a.id IN (SELECT album_id FROM album_search_fts WHERE album_search_fts MATCH ? AND album_id NOT IN (SELECT album_id FROM temp.aurora_live_album_genres) UNION ALL SELECT album_id FROM temp.aurora_live_album_genre_fts WHERE aurora_live_album_genre_fts MATCH ?)");
        params.push(Value::Text(match_query.clone()));
        params.push(Value::Text(match_query));
    } else if let Some(search) = &parsed_search {
        push_album_search_predicates(&mut sql, &mut params, search);
    }
    if let Some(rating) = rating {
        sql.push_str(" AND CAST(ROUND(a.effective_album_rating / 10.0) AS INTEGER) * 10 = ?");
        params.push(Value::Integer(rating));
    } else if request.unrated {
        sql.push_str(" AND (a.effective_album_rating IS NULL OR a.effective_album_rating <= 0)");
    }
    push_year_filters(
        &mut sql,
        &mut params,
        request.year_basis.album_column(),
        request.year_from,
        request.year_to,
    );
    push_missing_year_filter(
        &mut sql,
        request.year_basis.album_column(),
        request.missing_year,
    );
    if let Some(genre) = genre {
        push_exact_filter(&mut sql, &mut params, "a.canonical_genre", genre);
    }
    if let Some(artist) = artist {
        push_exact_filter(
            &mut sql,
            &mut params,
            &crate::artist_identity::key_sql(connection, "a.album_artist_display"),
            crate::artist_identity::resolve(connection, &artist)?.0,
        );
    }
    // Count and page share one connection-local matching set. Display joins and
    // sorting must not repeat a potentially expensive full-text search.
    let filtered_sql = format!("SELECT a.id FROM albums AS a{sql}");
    let total_count = prepare_album_page_matches(
        connection,
        &crate::artist_identity::project_sql(connection, &filtered_sql),
        &params,
    )?;
    params.clear();
    sql = display_sql;
    sql.push_str(" WHERE a.id IN (SELECT album_id FROM temp.aurora_album_page_matches)");
    push_grouped_keyset(
        &mut sql,
        &mut params,
        request.cursor.as_ref(),
        sort,
        group.as_ref(),
        "a.id",
        false,
    )?;
    push_grouped_order_by(&mut sql, sort, group.as_ref(), "a.id");
    sql.push_str(" LIMIT ?");
    params.push(Value::Integer((page_size + 1) as i64));

    let mut statement = connection
        .prepare(&crate::artist_identity::project_sql(connection, &sql))
        .map_err(|error| format!("Could not prepare the album explorer: {error}"))?;
    let mut rows = statement
        .query(params_from_iter(params.iter()))
        .map_err(|error| format!("Could not read the album explorer: {error}"))?;
    let mut mapped =
        Vec::<(AlbumSummary, String, Option<(String, String)>)>::with_capacity(page_size + 1);
    while let Some(row) = rows
        .next()
        .map_err(|error| format!("Could not read the album explorer: {error}"))?
    {
        mapped.push((
            map_album_row(row)
                .map_err(|error| format!("Could not decode the album explorer: {error}"))?,
            row.get("cursor_value")
                .map_err(|error| format!("Could not decode the album cursor: {error}"))?,
            read_group(row, group.as_ref())
                .map_err(|error| format!("Could not decode the album group: {error}"))?,
        ));
    }
    let has_more = mapped.len() > page_size;
    mapped.truncate(page_size);
    let next_cursor = has_more.then(|| {
        let (album, value, row_group) = mapped.last().expect("a page with more rows has an item");
        ExploreCursor {
            value: page_cursor_value(
                &sort,
                group.as_ref(),
                row_group.as_ref().map(|(key, _)| key.as_str()),
                value,
            ),
            id: album.id.clone(),
        }
    });
    let mut groups = Vec::new();
    let mut items = Vec::with_capacity(mapped.len());
    for (album, _, row_group) in mapped {
        if let Some((key, label)) = row_group {
            groups.push(ItemGroup {
                id: album.id.clone(),
                key,
                label,
            });
        }
        items.push(album);
    }
    let ids = items
        .iter()
        .map(|album| album.id.as_str())
        .collect::<Vec<_>>();
    let mut naming = crate::library_naming::check_albums(connection, &ids);
    for album in &mut items {
        album.naming = naming.remove(&album.id);
    }
    crate::album_rank::attach(connection, &mut items)?;
    Ok(AlbumPage {
        items,
        next_cursor,
        total_count,
        groups,
    })
}

fn prepare_album_page_matches(
    connection: &Connection,
    filtered_sql: &str,
    params: &[Value],
) -> Result<u64, String> {
    let query_only: bool = connection
        .pragma_query_value(None, "query_only", |row| row.get(0))
        .map_err(|error| error.to_string())?;
    connection
        .pragma_update(None, "query_only", false)
        .map_err(|error| error.to_string())?;
    let result = (|| -> rusqlite::Result<usize> {
        connection.execute_batch(
            "CREATE TEMP TABLE IF NOT EXISTS aurora_album_page_matches (album_id TEXT PRIMARY KEY) WITHOUT ROWID;
             DELETE FROM temp.aurora_album_page_matches;",
        )?;
        connection.execute(
            &format!("INSERT INTO temp.aurora_album_page_matches {filtered_sql}"),
            params_from_iter(params.iter()),
        )
    })();
    connection
        .pragma_update(None, "query_only", query_only)
        .map_err(|error| error.to_string())?;
    result
        .map(|count| count as u64)
        .map_err(|error| format!("Could not find matching albums: {error}"))
}

fn artist_page_from_connection(
    connection: &Connection,
    request: ArtistPageRequest,
) -> Result<ArtistPage, String> {
    let page_size = page_size(request.page_size)?;
    let search = bounded_optional_text(&request.search, "Search text", MAX_SEARCH_CHARS)?;
    let (search, view) = split_view_search(search)?;
    if view.group.is_some() {
        return Err("group: works in Songs and Albums.".to_owned());
    }
    let genre = bounded_optional_text(&request.genre, "Genre filter", MAX_FILTER_CHARS)?;
    let sort = view
        .sort
        .map(crate::catalog_view::artist_sort)
        .transpose()?
        .or(request.sort)
        .unwrap_or_default();
    let definition = match sort {
        ArtistSort::NameAsc => SortDefinition {
            cursor_tag: "artist-name-asc",
            expression: "r.name COLLATE NOCASE",
            descending: false,
            cursor_kind: CursorKind::Text,
        },
        ArtistSort::NameDesc => SortDefinition {
            cursor_tag: "artist-name-desc",
            expression: "r.name COLLATE NOCASE",
            descending: true,
            cursor_kind: CursorKind::Text,
        },
        ArtistSort::TrackCountAsc => SortDefinition {
            cursor_tag: "artist-count-asc",
            expression: "r.track_count",
            descending: false,
            cursor_kind: CursorKind::Integer,
        },
        ArtistSort::TrackCountDesc => SortDefinition {
            cursor_tag: "artist-count-desc",
            expression: "r.track_count",
            descending: true,
            cursor_kind: CursorKind::Integer,
        },
    };
    let mut params = Vec::<Value>::new();
    let mut rollup_where =
        String::from(" WHERE NULLIF(trim(a.album_artist_display), '') IS NOT NULL");
    if let Some(search) = search {
        let parsed_search = parse_catalog_search(&search)?;
        if parsed_search.is_empty() {
            return Ok(ArtistPage {
                items: Vec::new(),
                next_cursor: None,
                total_count: 0,
            });
        }
        if parsed_search.plain_fts_query().is_some() {
            rollup_where.push_str(" AND search_fold(a.album_artist_display) LIKE ? ESCAPE '\\'");
            let escaped = crate::catalog::search_fold(&search)
                .replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_");
            params.push(Value::Text(format!("%{escaped}%")));
        } else {
            push_album_search_predicates(&mut rollup_where, &mut params, &parsed_search);
        }
    }
    if let Some(genre) = genre {
        push_exact_filter(&mut rollup_where, &mut params, "a.canonical_genre", genre);
    }
    let artist_reference =
        crate::artist_identity::reference_sql(connection, "a.album_artist_display");
    let artist_description = crate::artist_identity::description_sql(connection, "r.id");
    let live_total_tracks = live_album_total_tracks_sql("a");
    let mut sql = format!(
        "WITH r AS (SELECT MIN(a.album_artist_display) AS name, {artist_reference} AS id, CAST(SUM({live_total_tracks}) AS INTEGER) AS track_count, COUNT(*) AS album_count FROM albums AS a {rollup_where} GROUP BY {artist_reference} COLLATE NOCASE) SELECT r.name, r.track_count, r.album_count, CAST(({}) AS TEXT) AS cursor_value, r.id, {artist_description} AS disambiguation FROM r WHERE 1 = 1",
        definition.expression
    );
    let total_count = filtered_row_count(connection, &sql, &params, "artist")?;
    push_keyset(
        &mut sql,
        &mut params,
        request.cursor.as_ref(),
        definition,
        "r.id COLLATE NOCASE",
        false,
    )?;
    push_order_by(&mut sql, definition, "r.id COLLATE NOCASE");
    sql.push_str(" LIMIT ?");
    params.push(Value::Integer((page_size + 1) as i64));
    let mut statement = connection
        .prepare(&crate::artist_identity::project_sql(connection, &sql))
        .map_err(|error| format!("Could not prepare the artist explorer: {error}"))?;
    let mut rows = statement
        .query(params_from_iter(params.iter()))
        .map_err(|error| format!("Could not read the artist explorer: {error}"))?;
    let mut mapped = Vec::<(ArtistSummary, String)>::with_capacity(page_size + 1);
    while let Some(row) = rows
        .next()
        .map_err(|error| format!("Could not read the artist explorer: {error}"))?
    {
        let name: String = row
            .get(0)
            .map_err(|error| format!("Could not decode the artist explorer: {error}"))?;
        mapped.push((
            ArtistSummary {
                disambiguation: row.get(5).map_err(|error| error.to_string())?,
                id: row.get(4).map_err(|error| error.to_string())?,
                name,
                track_count: row
                    .get(1)
                    .map_err(|error| format!("Could not decode the artist explorer: {error}"))?,
                album_count: row
                    .get(2)
                    .map_err(|error| format!("Could not decode the artist explorer: {error}"))?,
                play_count: None,
                last_played_at_ms: None,
            },
            row.get(3)
                .map_err(|error| format!("Could not decode the artist cursor: {error}"))?,
        ));
    }
    let has_more = mapped.len() > page_size;
    mapped.truncate(page_size);
    let next_cursor = has_more.then(|| {
        let (artist, value) = mapped.last().expect("a page with more rows has an item");
        ExploreCursor {
            value: format!("{}:{value}", definition.cursor_tag),
            id: artist.id.clone(),
        }
    });
    Ok(ArtistPage {
        items: mapped.into_iter().map(|(artist, _)| artist).collect(),
        next_cursor,
        total_count,
    })
}

pub(crate) fn load_track_page(
    request: TrackPageRequest,
    store: &StateStore,
    local_only: bool,
    registered_plays: &std::collections::HashMap<String, i64>,
) -> Result<TrackPage, String> {
    let connection = open_catalog(&default_catalog_path()?)?;
    prepare_search_state(&connection, store, local_only)?;
    load_registered_track_plays(&connection, registered_plays)?;
    let mut page = track_page_from_connection(&connection, request, None)?;
    crate::catalog::apply_saved_overlays(&mut page.items, store)?;
    crate::file_observations::apply_genres(&connection, &mut page.items)?;
    Ok(page)
}

pub(crate) fn load_album_page(
    request: AlbumPageRequest,
    store: &StateStore,
    local_only: bool,
) -> Result<AlbumPage, String> {
    let connection = open_catalog(&default_catalog_path()?)?;
    prepare_search_state(&connection, store, local_only)?;
    album_page_from_connection(&connection, request)
}

pub(crate) fn load_artist_page(
    request: ArtistPageRequest,
    store: &StateStore,
    local_only: bool,
) -> Result<ArtistPage, String> {
    let connection = open_catalog(&default_catalog_path()?)?;
    prepare_search_state(&connection, store, local_only)?;
    artist_page_from_connection(&connection, request)
}

fn prepare_search_state(
    connection: &Connection,
    store: &StateStore,
    local_only: bool,
) -> Result<(), String> {
    if local_only {
        crate::catalog::attach_local_aurora_state(connection, store)
    } else {
        attach_aurora_state(connection, store)
    }
}

fn validate_identity(value: &str, label: &str, max_chars: usize) -> Result<String, String> {
    let value = value.trim();
    if value.is_empty() || value.chars().count() > max_chars {
        return Err(format!("{label} is invalid."));
    }
    Ok(value.to_owned())
}

pub(crate) fn load_album_detail(
    album_id: String,
    store: &StateStore,
) -> Result<AlbumDetail, String> {
    let album_id = validate_identity(&album_id, "Album identity", 512)?;
    let connection = open_catalog(&default_catalog_path()?)?;
    connection
        .execute(
            "ATTACH DATABASE ?1 AS aurora_state",
            [store.path().to_string_lossy().as_ref()],
        )
        .map_err(|e| format!("Could not attach album edit state: {e}"))?;
    crate::file_observations::refresh(&connection, store, Some(&album_id))?;
    crate::live_genres::prepare_cached(&connection)?;
    album_detail_with_file_refresh(&connection, &album_id, Some(store), false)
}

/// Finds the catalog album stored in a folder. Each candidate spelling of the path
/// uses the case-sensitive `file_path` index, so the lookup never scans the catalog.
pub(crate) fn album_for_directory(
    connection: &Connection,
    directory: &str,
) -> Result<Option<(String, String)>, String> {
    let mut statement = connection
        .prepare_cached(
            "SELECT t.album_id, a.album FROM tracks AS t JOIN albums AS a ON a.id = t.album_id
             WHERE t.file_path = ?1 AND t.album_id IS NOT NULL LIMIT 1",
        )
        .map_err(|error| format!("Could not prepare the folder album lookup: {error}"))?;
    for candidate in directory_spellings(directory) {
        let found = statement
            .query_row([&candidate], |row| Ok((row.get(0)?, row.get(1)?)))
            .optional()
            .map_err(|error| format!("Could not look up the folder's album: {error}"))?;
        if found.is_some() {
            return Ok(found);
        }
    }
    Ok(None)
}

/// Titles of the album's catalog tracks whose MP3 is gone from a still-readable folder.
/// A catalog that lists more tracks than the folder holds blocks Music Library's fast
/// sync, so the waiting list names them instead of guessing at a tagging problem.
pub(crate) fn missing_album_tracks(
    connection: &Connection,
    album_id: &str,
) -> Result<Vec<String>, String> {
    let mut statement = connection
        .prepare_cached(
            "SELECT COALESCE(title, ''), COALESCE(file_path, ''), COALESCE(filename, '')
             FROM tracks WHERE album_id = ?1
             ORDER BY COALESCE(NULLIF(disc_number, 0), 1), track_number, filename",
        )
        .map_err(|error| format!("Could not prepare the missing-track lookup: {error}"))?;
    let rows = statement
        .query_map([album_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })
        .and_then(Iterator::collect::<rusqlite::Result<Vec<_>>>)
        .map_err(|error| format!("Could not look up the album's tracks: {error}"))?;
    Ok(rows
        .into_iter()
        .filter(|(_, directory, filename)| {
            !directory.is_empty()
                && !filename.is_empty()
                && std::fs::read_dir(directory).is_ok()
                && !std::path::Path::new(directory).join(filename).exists()
        })
        .map(|(title, _, filename)| {
            if title.trim().is_empty() {
                filename
            } else {
                title
            }
        })
        .collect())
}

fn directory_spellings(directory: &str) -> Vec<String> {
    let trimmed = directory.trim().trim_end_matches(['\\', '/']);
    let plain = trimmed.strip_prefix(r"\\?\").unwrap_or(trimmed).to_owned();
    let mut spellings = vec![plain.clone()];
    let mut drive_upper = plain.clone();
    if drive_upper.get(1..2) == Some(":") {
        drive_upper.replace_range(0..1, &plain[0..1].to_ascii_uppercase());
    }
    spellings.push(drive_upper);
    if let Ok(real) = std::path::Path::new(&plain).canonicalize() {
        let real = real.to_string_lossy();
        spellings.push(real.strip_prefix(r"\\?\").unwrap_or(&real).to_owned());
    }
    let mut seen = std::collections::HashSet::new();
    spellings.retain(|spelling| seen.insert(spelling.clone()));
    spellings
}

pub(crate) fn load_local_album_detail(
    album_id: String,
    store: &StateStore,
) -> Result<AlbumDetail, String> {
    let album_id = validate_identity(&album_id, "Album identity", 512)?;
    let connection = open_catalog(&default_catalog_path()?)?;
    local_album_detail_from_connection(&connection, &album_id, store)
}

fn local_album_detail_from_connection(
    connection: &Connection,
    album_id: &str,
    store: &StateStore,
) -> Result<AlbumDetail, String> {
    crate::file_observations::load_album(connection, store, album_id)?;
    crate::live_genres::prepare_cached(connection)?;
    album_detail_with_file_refresh(connection, album_id, Some(store), false)
}

#[cfg(test)]
fn album_detail_from_connection(
    connection: &Connection,
    album_id: &str,
    store: Option<&StateStore>,
) -> Result<AlbumDetail, String> {
    album_detail_with_file_refresh(connection, album_id, store, true)
}

fn album_detail_with_file_refresh(
    connection: &Connection,
    album_id: &str,
    store: Option<&StateStore>,
    refresh_files: bool,
) -> Result<AlbumDetail, String> {
    let mut album = connection
        .query_row(
            &format!("SELECT a.id, a.album, a.album_artist_display, a.release_year, {live_genre}, a.total_tracks, a.rated_tracks, a.loved_tracks, a.total_seconds, a.album_score, a.effective_album_rating, a.year, a.publisher AS publisher, origin.country_code AS origin_country_code, origin.country_name AS origin_country_name, quality.formats AS formats, quality.avg_bitrate_kbps AS avg_bitrate_kbps, {} AS artist_identity_id FROM albums AS a LEFT JOIN musicbrainz_artist_origin_countries AS origin ON origin.local_artist_key = {} LEFT JOIN music_doctor_album_quality AS quality ON quality.album_id = a.id WHERE a.id = ?", crate::artist_identity::reference_sql(connection, "a.album_artist_display"), crate::artist_identity::key_sql(connection, "a.album_artist_display"), live_genre = crate::live_genres::album_sql("a")),
            [album_id],
            map_album_row,
        )
        .map_err(|_| "Album is no longer available in the catalog.".to_owned())?;
    let mut statement = connection
        .prepare(&format!(
            "SELECT {TRACK_COLUMNS} FROM tracks AS t LEFT JOIN lastfm_track_popularity AS l ON l.artist_key = lower(trim(t.album_artist_display)) AND l.track_key = lower(trim(t.title)) WHERE t.album_id = ? AND t.id NOT IN (SELECT track_id FROM temp.aurora_verified_files WHERE missing=1) ORDER BY COALESCE(NULLIF(t.disc_number, 0), 1), COALESCE(t.track_number, 0), t.id LIMIT 101"
        ))
        .map_err(|error| format!("Could not prepare the album tracks: {error}"))?;
    let mut tracks = statement
        .query_map([album_id], map_track_row)
        .map_err(|error| format!("Could not read the album tracks: {error}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("Could not decode the album tracks: {error}"))?;
    if refresh_files {
        apply_overlays(&mut tracks, store)?;
    } else if let Some(store) = store {
        crate::catalog::apply_saved_overlays(&mut tracks, store)?;
        crate::file_observations::apply_genres(connection, &mut tracks)?;
    }
    let deleted_track_keys = if let Some(store) = store.filter(|_| refresh_files) {
        ratings::pending_deleted_track_keys_for_album(connection, album_id, store)?
    } else {
        crate::file_observations::deleted_keys(connection, album_id)?
    };
    tracks.retain(|track| !deleted_track_keys.contains(&track.track_key));
    let tracks_truncated = tracks.len() > usize::from(MAX_PAGE_SIZE);
    tracks.truncate(usize::from(MAX_PAGE_SIZE));
    if let Some(store) = store {
        let live =
            ratings::live_album_from_connection(connection, album_id, store, &deleted_track_keys)?;
        album.total_tracks = live.total_tracks;
        album.rated_tracks = live.rated_tracks;
        album.loved_tracks = live.loved_tracks;
        album.duration_seconds = live.duration_seconds;
        album.rating = live.effective_rating;
        album.album_score = live.album_score;
    }
    crate::album_rank::attach(connection, std::slice::from_mut(&mut album))?;
    album.naming = crate::library_naming::check_albums(connection, &[album_id]).remove(album_id);
    Ok(AlbumDetail {
        album,
        tracks,
        tracks_truncated,
        popularity: crate::lastfm::AlbumPopularity::default(),
    })
}

/// Fresh year ranks for albums already on screen, read through saved rating edits.
pub(crate) fn load_album_year_ranks(
    album_ids: Vec<String>,
    store: &StateStore,
) -> Result<std::collections::HashMap<String, Option<u32>>, String> {
    if album_ids.len() > 2_000 {
        return Err("Too many albums to rank at once.".to_owned());
    }
    let connection = open_catalog(&default_catalog_path()?)?;
    crate::catalog::attach_local_aurora_state(&connection, store)?;
    crate::album_rank::ranks_for_ids(&connection, &album_ids)
}

/// Fresh year and artist ranks for albums already on screen, read through saved rating edits.
pub(crate) fn load_album_ranks(
    album_ids: Vec<String>,
    store: &StateStore,
) -> Result<std::collections::HashMap<String, crate::album_rank::AlbumRanks>, String> {
    if album_ids.len() > 2_000 {
        return Err("Too many albums to rank at once.".to_owned());
    }
    let connection = open_catalog(&default_catalog_path()?)?;
    crate::catalog::attach_local_aurora_state(&connection, store)?;
    crate::album_rank::album_ranks_for_ids(&connection, &album_ids)
}

pub(crate) fn load_artist_detail(
    artist: String,
    store: &StateStore,
) -> Result<ArtistDetail, String> {
    let artist = validate_identity(&artist, "Artist identity", MAX_FILTER_CHARS)?;
    let connection = open_catalog(&default_catalog_path()?)?;
    attach_aurora_state(&connection, store)?;
    artist_detail_from_connection(&connection, &artist)
}

fn artist_detail_from_connection(
    connection: &Connection,
    artist: &str,
) -> Result<ArtistDetail, String> {
    let (artist_id, _, _) = crate::artist_identity::resolve(connection, artist)?;
    let key = crate::artist_identity::key_sql(connection, "album_artist_display");
    let reference = crate::artist_identity::reference_sql(connection, "album_artist_display");
    let description = crate::artist_identity::description_sql(connection, "artist_group.artist_id");
    let artist_summary = connection
        .query_row(
            &format!("SELECT artist_group.*, {description} FROM (SELECT MIN(album_artist_display), CAST(SUM(total_tracks) AS INTEGER), COUNT(*), {reference} AS artist_id FROM albums WHERE {key} = ?1 COLLATE NOCASE HAVING COUNT(*) > 0) artist_group"),
            [&artist_id],
            |row| {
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
            },
        )
        .map_err(|_| "Artist is no longer available in the catalog.".to_owned())?;
    let page = album_page_from_connection(
        connection,
        AlbumPageRequest {
            page_size: Some(MAX_PAGE_SIZE),
            artist: Some(if crate::artist_identity::published(connection) {
                artist_id
            } else {
                artist.to_owned()
            }),
            sort: Some(AlbumSort::YearDesc),
            ..AlbumPageRequest::default()
        },
    )?;
    Ok(ArtistDetail {
        artist: artist_summary,
        albums_truncated: page.next_cursor.is_some(),
        albums: page.items,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::refresh_live_album_rating_projection;

    fn fixture() -> Connection {
        let connection = Connection::open_in_memory().expect("in-memory explorer database");
        crate::catalog::register_catalog_functions(&connection).expect("Unicode catalog functions");
        connection
            .execute_batch(
                r#"
                CREATE TABLE tracks (
                  id INTEGER PRIMARY KEY, import_run_id INTEGER NOT NULL, album_id TEXT NOT NULL,
                  title TEXT, display_artist TEXT, album_artist_display TEXT, album TEXT,
                  canonical_genre TEXT, publisher TEXT, love TEXT, rating_raw TEXT, normalized_rating INTEGER,
                  release_year INTEGER, time_seconds INTEGER, file_path TEXT, filename TEXT,
                  disc_number INTEGER, track_number INTEGER, year INTEGER
                );
                CREATE TABLE albums (
                  id TEXT PRIMARY KEY, album TEXT, album_artist_display TEXT, canonical_genre TEXT,
                  release_year INTEGER, total_tracks INTEGER NOT NULL, rated_tracks INTEGER NOT NULL,
                  rating_completeness REAL NOT NULL, loved_tracks INTEGER NOT NULL, total_seconds INTEGER NOT NULL,
                  album_score REAL, effective_album_rating INTEGER, year INTEGER, publisher TEXT
                );
                CREATE TABLE lastfm_track_popularity (
                  artist_key TEXT, track_key TEXT, play_count INTEGER,
                  PRIMARY KEY (artist_key, track_key)
                );
                CREATE TABLE musicbrainz_artist_origin_countries (
                  local_artist_key TEXT PRIMARY KEY, display_artist TEXT NOT NULL, mbid TEXT,
                  country_code TEXT, country_name TEXT
                );
                CREATE TABLE music_doctor_album_quality (
                  album_id TEXT PRIMARY KEY, formats TEXT NOT NULL, avg_bitrate_kbps REAL
                );
                CREATE VIRTUAL TABLE track_search_fts USING fts5(
                  track_id UNINDEXED, album_id UNINDEXED, title, display_artist, album,
                  album_artist_display, canonical_genre, publisher, file_path, filename
                );
                CREATE VIRTUAL TABLE album_search_fts USING fts5(
                  album_id UNINDEXED, album, album_artist_display, canonical_genre, publisher
                );
                ATTACH DATABASE ':memory:' AS aurora_state;
                CREATE TABLE aurora_state.album_additions (
                  album_id TEXT PRIMARY KEY, added_at_ms INTEGER NOT NULL
                );
                CREATE TABLE aurora_state.tag_overlays (
                  track_key TEXT PRIMARY KEY, directory TEXT NOT NULL, filename TEXT NOT NULL,
                  rating REAL, love_state TEXT NOT NULL, release_year INTEGER,
                  catalog_rating REAL, catalog_love_state TEXT NOT NULL,
                  catalog_release_year INTEGER, catalog_import_run_id INTEGER NOT NULL,
                  last_operation_id INTEGER, updated_at_ms INTEGER NOT NULL
                );
                CREATE TABLE aurora_state.pending_library_folder_sync (
                  directory TEXT PRIMARY KEY COLLATE NOCASE, filename TEXT,
                  updated_at_ms INTEGER NOT NULL, attempt_count INTEGER NOT NULL DEFAULT 0,
                  next_attempt_at_ms INTEGER NOT NULL DEFAULT 0, last_error TEXT
                );
                INSERT INTO albums VALUES
                  ('a1', 'Takk...', 'Sigur Rós', 'Post-rock', 2005, 2, 1, 0.5, 1, 741, 95, 90, 1999, 'EMI Records'),
                  ('a2', 'Ágætis byrjun', 'Sigur Rós', 'Post-rock', 1999, 1, 0, 0.0, 0, 426, 80, NULL, 1999, 'FatCat'),
                  ('a3', 'Discovery', 'Daft Punk', 'House', 2001, 1, 1, 1.0, 1, 301, 88, 80, 2001, 'Virgin');
                INSERT INTO musicbrainz_artist_origin_countries VALUES
                  ('sigur rós', 'Sigur Rós', 'f2fdb8a7-eec6-447d-bb70-10c2e93eec17', 'IS', 'Iceland'),
                  ('daft punk', 'Daft Punk', '056e4f3e-d505-4dad-8ec1-d04f521cbb56', 'FR', 'France');
                INSERT INTO music_doctor_album_quality VALUES
                  ('a1', 'MP3', 320.0), ('a2', 'FLAC,MP3', 768.4);
                INSERT INTO tracks VALUES
                  (7, 1, 'a1', 'Sæglópur', 'Jónsi', 'Sigur Rós', 'Takk...', 'Post-rock', 'EMI Records', 'L', '5', 100, 2005, 473, 'H:\Music\Sigur Rós', '01.mp3', 1, 1, 1999),
                  (8, 1, 'a1', 'Hoppípolla', 'Sigur Rós', 'Sigur Rós', 'Takk...', 'Post-rock', 'EMI Records', NULL, '', NULL, 2005, 268, 'H:\Music\Sigur Rós', '02.mp3', 1, 2, 1999),
                  (9, 1, 'a2', 'Svefn-g-englar', 'Sigur Rós', 'Sigur Rós', 'Ágætis byrjun', 'Post-rock', 'FatCat', 'B', '4.5', NULL, 1999, 426, 'H:\Music\Sigur Rós', '03.mp3', 1, 1, 1999),
                  (10, 1, 'a3', 'Digital Love', 'Daft Punk', 'Daft Punk', 'Discovery', 'House', 'Virgin', 'L', '4', 80, 2001, 301, 'H:\Music\Daft Punk', '01.mp3', 1, 1, 2001);
                INSERT INTO track_search_fts
                  SELECT id, album_id, title, display_artist, album, album_artist_display,
                         canonical_genre, publisher, file_path, filename FROM tracks;
                INSERT INTO album_search_fts
                  SELECT id, album, album_artist_display, canonical_genre, publisher FROM albums;
                "#,
            )
            .expect("explorer fixture schema");
        refresh_live_album_rating_projection(&connection)
            .expect("initial live album rating projection");
        connection
    }

    #[test]
    fn folder_album_lookup_tries_exact_then_uppercase_drive_spellings() {
        assert_eq!(
            directory_spellings(r"d:\MUSIC\Missing album (2009)\"),
            vec![
                r"d:\MUSIC\Missing album (2009)".to_owned(),
                r"D:\MUSIC\Missing album (2009)".to_owned()
            ]
        );
        assert_eq!(
            directory_spellings(r"\\?\Q:\Scores\Missing album"),
            vec![r"Q:\Scores\Missing album".to_owned()]
        );
    }

    #[test]
    fn folder_album_lookup_finds_the_album_even_with_a_lowercase_drive() {
        let connection = fixture();
        assert_eq!(
            album_for_directory(&connection, r"h:\Music\Daft Punk\").unwrap(),
            Some(("a3".to_owned(), "Discovery".to_owned()))
        );
        assert_eq!(
            album_for_directory(&connection, r"H:\Music\Nobody").unwrap(),
            None
        );
    }

    #[test]
    fn missing_album_tracks_names_files_gone_from_a_readable_folder() {
        let connection = fixture();
        let folder = tempfile::tempdir().unwrap();
        std::fs::write(folder.path().join("01.mp3"), b"present").unwrap();
        let directory = folder.path().to_string_lossy().into_owned();
        connection
            .execute(
                "UPDATE tracks SET file_path = ?1 WHERE album_id = 'a3'",
                [&directory],
            )
            .unwrap();
        connection
            .execute(
                "INSERT INTO tracks (id, import_run_id, album_id, title, file_path, filename, disc_number, track_number)
                 VALUES (11, 1, 'a3', 'Are You Serious?', ?1, '09.mp3', 1, 9),
                        (12, 1, 'a3', '', ?1, '10.mp3', 1, 10),
                        (13, 1, 'a3', 'Elsewhere', 'Z:\\No Such Folder', '01.mp3', 1, 1)",
                [&directory],
            )
            .unwrap();

        // An unreadable folder is no proof that its track was deleted.
        assert_eq!(
            missing_album_tracks(&connection, "a3").unwrap(),
            ["Are You Serious?", "10.mp3"]
        );
        assert!(missing_album_tracks(&connection, "a1").unwrap().is_empty());
    }

    #[test]
    fn split_artists_keep_separate_pages_tracks_and_same_name_cursors() {
        let connection = fixture();
        connection.execute_batch("ALTER TABLE albums ADD COLUMN artist_identity_key TEXT; ALTER TABLE tracks ADD COLUMN artist_identity_key TEXT;
          CREATE TABLE artist_identities(id TEXT PRIMARY KEY,name_key TEXT,display_artist TEXT,disambiguation TEXT);
          INSERT INTO artist_identities VALUES('zoo','zoo','Zoo','Norwegian group'),('artist:france','zoo','Zoo','French group');
          UPDATE albums SET album_artist_display='Zoo',artist_identity_key=CASE id WHEN 'a1' THEN 'zoo' ELSE 'artist:france' END;
          UPDATE tracks SET album_artist_display='Zoo',artist_identity_key=CASE album_id WHEN 'a1' THEN 'zoo' ELSE 'artist:france' END;").unwrap();
        let first = artist_page_from_connection(
            &connection,
            ArtistPageRequest {
                page_size: Some(1),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(first.total_count, 2);
        assert_eq!(first.items.len(), 1);
        let second = artist_page_from_connection(
            &connection,
            ArtistPageRequest {
                page_size: Some(1),
                cursor: first.next_cursor.clone(),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(second.items.len(), 1);
        assert_ne!(first.items[0].id, second.items[0].id);
        assert_eq!(first.items[0].name, "Zoo");
        assert_eq!(second.items[0].name, "Zoo");
        for (id, albums, tracks, label) in [
            ("zoo", 1, 2, "Norwegian group"),
            ("artist:france", 2, 2, "French group"),
        ] {
            let detail = artist_detail_from_connection(&connection, id).unwrap();
            assert_eq!(detail.artist.name, "Zoo");
            assert_eq!(detail.artist.disambiguation.as_deref(), Some(label));
            assert_eq!(detail.albums.len(), albums);
            assert!(
                detail
                    .albums
                    .iter()
                    .all(|album| album.artist_id.as_deref() == Some(id))
            );
            let page = track_page_from_connection(
                &connection,
                TrackPageRequest {
                    artist: Some(id.into()),
                    ..Default::default()
                },
                None,
            )
            .unwrap();
            assert_eq!(page.items.len(), tracks);
            assert!(
                page.items
                    .iter()
                    .all(|track| track.artist_id.as_deref() == Some(id))
            );
        }
        assert!(crate::artist_identity::resolve(&connection, "Zoo").is_err());
        connection
            .execute("DELETE FROM albums WHERE artist_identity_key='zoo'", [])
            .unwrap();
        assert_eq!(
            crate::artist_identity::resolve(&connection, "zoo")
                .unwrap()
                .0,
            "zoo"
        );
        assert!(artist_detail_from_connection(&connection, "zoo").is_err());
    }

    #[test]
    fn artist_details_and_album_pages_ignore_name_case() {
        let connection = fixture();
        connection.execute_batch(
            "UPDATE albums SET album_artist_display = CASE id WHEN 'a1' THEN 'Marillion' ELSE 'MARILLION' END WHERE id IN ('a1', 'a2');
             UPDATE tracks SET album_artist_display = CASE album_id WHEN 'a1' THEN 'Marillion' ELSE 'MARILLION' END WHERE album_id IN ('a1', 'a2');
             UPDATE albums SET album_artist_display = 'Marillion Tribute' WHERE id = 'a3';
             UPDATE tracks SET album_artist_display = 'Marillion Tribute' WHERE album_id = 'a3';"
        ).unwrap();

        for artist in ["Marillion", "MARILLION", "marillion", "mArIlLiOn"] {
            let detail = artist_detail_from_connection(&connection, artist)
                .expect("artist details must include every casing of the same name");
            assert_eq!(detail.artist.album_count, 2);
            assert_eq!(detail.artist.track_count, 3);
            assert_eq!(detail.albums.len(), 2);
            assert!(!detail.albums_truncated);
            assert!(detail.albums.iter().all(|album| album.id != "a3"));

            let first = album_page_from_connection(
                &connection,
                AlbumPageRequest {
                    artist: Some(artist.into()),
                    page_size: Some(1),
                    ..Default::default()
                },
            )
            .unwrap();
            assert_eq!(first.total_count, 2);
            assert_eq!(first.items.len(), 1);
            assert!(first.next_cursor.is_some());
            let second = album_page_from_connection(
                &connection,
                AlbumPageRequest {
                    artist: Some(artist.into()),
                    page_size: Some(1),
                    cursor: first.next_cursor,
                    ..Default::default()
                },
            )
            .unwrap();
            assert_eq!(second.total_count, 2);
            assert_eq!(second.items.len(), 1);
            assert_ne!(first.items[0].id, second.items[0].id);
            assert!(second.next_cursor.is_none());

            let tracks = track_page_from_connection(
                &connection,
                TrackPageRequest {
                    artist: Some(artist.into()),
                    ..Default::default()
                },
                None,
            )
            .unwrap();
            assert_eq!(tracks.total_count, 3);
            assert_eq!(tracks.items.len(), 3);
            assert!(
                tracks
                    .items
                    .iter()
                    .all(|track| track.album_id.as_deref() != Some("a3"))
            );
        }
        assert!(artist_detail_from_connection(&connection, "Marill").is_err());
    }

    #[test]
    #[ignore = "reads the user's live pending files and catalog without modifying them"]
    fn live_pending_soundtracks_are_excluded() {
        let connection = open_catalog(&default_catalog_path().unwrap()).unwrap();
        let state = std::path::PathBuf::from(std::env::var_os("APPDATA").unwrap())
            .join("com.soundtrackgeek.aurora/aurora-state.sqlite3");
        connection
            .execute(
                "ATTACH DATABASE ?1 AS aurora_state",
                [state.to_string_lossy().as_ref()],
            )
            .unwrap();
        let started = std::time::Instant::now();
        refresh_live_album_rating_projection(&connection).unwrap();
        eprintln!("Rating projection: {:?}", started.elapsed());
        crate::live_genres::prepare(&connection).unwrap();
        eprintln!("Pending projection: {:?}", started.elapsed());
        let warm = std::time::Instant::now();
        crate::live_genres::prepare(&connection).unwrap();
        eprintln!("Warm genre projection: {:?}", warm.elapsed());
        let query = "love=1 AND cr=..99 NOT genre:scores OR soundtrack";
        let page = album_page_from_connection(
            &connection,
            AlbumPageRequest {
                search: Some(query.into()),
                ..Default::default()
            },
        )
        .unwrap();
        eprintln!(
            "Filtered count: {}; elapsed: {:?}",
            page.total_count,
            started.elapsed()
        );
        for id in [
            "mb:-7824740752243377155",
            "mb:5736108169045400702",
            "mb:8449046648640527658",
        ] {
            let detail = album_detail_from_connection(&connection, id, None).unwrap();
            assert_eq!(detail.album.genre.as_deref(), Some("Soundtrack"));
            let mut sql = "SELECT COUNT(*) FROM albums a WHERE a.id = ?".to_owned();
            let mut params = vec![Value::Text(id.into())];
            push_album_search_predicates(
                &mut sql,
                &mut params,
                &parse_catalog_search(query).unwrap(),
            );
            let count: i64 = connection
                .query_row(&sql, params_from_iter(params), |r| r.get(0))
                .unwrap();
            assert_eq!(count, 0, "{id}");
        }
    }

    #[test]
    fn pending_file_genres_drive_search_counts_and_album_details() {
        use id3::TagLike;
        let connection = fixture();
        let directory = tempfile::tempdir().unwrap();
        let folder = directory.path().to_string_lossy().into_owned();
        let mut tag = id3::Tag::new();
        tag.set_genre("Soundtrack");
        for filename in ["01.mp3", "02.mp3"] {
            let path = directory.path().join(filename);
            std::fs::write(&path, []).unwrap();
            tag.write_to_path(path, id3::Version::Id3v24).unwrap();
        }
        let original = std::fs::read(directory.path().join("01.mp3")).unwrap();
        connection.execute("UPDATE tracks SET file_path = ?1, canonical_genre = 'Classical' WHERE album_id = 'a1'", [&folder]).unwrap();
        connection.execute_batch("UPDATE albums SET canonical_genre = 'Classical' WHERE id = 'a1'; DELETE FROM track_search_fts; INSERT INTO track_search_fts SELECT id, album_id, title, display_artist, album, album_artist_display, canonical_genre, publisher, file_path, filename FROM tracks;").unwrap();
        connection.execute("INSERT INTO aurora_state.pending_library_folder_sync(directory, updated_at_ms) VALUES (?1, 1)", [&folder]).unwrap();
        connection.pragma_update(None, "query_only", true).unwrap();
        crate::live_genres::prepare(&connection).unwrap();
        assert!(
            connection
                .pragma_query_value(None, "query_only", |r| r.get::<_, bool>(0))
                .unwrap()
        );
        for query in [
            "love=1 AND cr=..99 NOT genre:scores OR soundtrack",
            "genre:classical",
            "genre:\"Classical\"",
        ] {
            let page = album_page_from_connection(
                &connection,
                AlbumPageRequest {
                    search: Some(query.into()),
                    ..Default::default()
                },
            )
            .unwrap();
            assert_eq!(page.total_count, 0, "{query}");
        }
        for query in [
            "genre:soundtrack",
            "genre:\"Soundtrack\"",
            "soundtrack",
            "genre:scores OR soundtrack",
        ] {
            let page = album_page_from_connection(
                &connection,
                AlbumPageRequest {
                    search: Some(query.into()),
                    ..Default::default()
                },
            )
            .unwrap();
            assert_eq!(page.total_count, 1, "{query}");
            assert_eq!(page.items[0].genre.as_deref(), Some("Soundtrack"));
        }
        let title_only = album_page_from_connection(
            &connection,
            AlbumPageRequest {
                search: Some("Sæglópur".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(
            title_only.total_count, 0,
            "plain album search must not expand to track titles"
        );
        let detail = album_detail_from_connection(&connection, "a1", None).unwrap();
        assert_eq!(detail.album.genre.as_deref(), Some("Soundtrack"));
        assert_eq!(
            original,
            std::fs::read(directory.path().join("01.mp3")).unwrap()
        );
        // A new file edit invalidates the cache and re-enters the exclusion search.
        tag.set_genre("Progressive Rock");
        for filename in ["01.mp3", "02.mp3"] {
            tag.write_to_path(directory.path().join(filename), id3::Version::Id3v24)
                .unwrap();
        }
        crate::live_genres::prepare(&connection).unwrap();
        let page = album_page_from_connection(
            &connection,
            AlbumPageRequest {
                search: Some("love=1 AND cr=..99 NOT genre:scores OR soundtrack".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(page.total_count, 1);
        assert_eq!(page.items[0].genre.as_deref(), Some("Progressive Rock"));
    }

    #[test]
    #[ignore = "opt-in live album timing with disposable SQLite snapshots of saved state"]
    fn benchmark_local_album_click() {
        let temporary = tempfile::tempdir().unwrap();
        let installed = std::path::PathBuf::from(std::env::var_os("APPDATA").unwrap())
            .join("com.soundtrackgeek.aurora");
        for filename in [
            "aurora-state.sqlite3",
            "aurora-file-observations.sqlite3",
            "aurora-lastfm-cache.sqlite3",
        ] {
            let source = Connection::open_with_flags(
                installed.join(filename),
                rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
            )
            .unwrap();
            // SQLite creates a consistent snapshot, including committed WAL data.
            source
                .execute(
                    "VACUUM INTO ?1",
                    [temporary.path().join(filename).to_string_lossy().as_ref()],
                )
                .unwrap();
        }
        let store = StateStore::new(temporary.path().join("aurora-state.sqlite3")).unwrap();
        let album_id = "mb:8294243265032224761";
        let started = std::time::Instant::now();
        let connection = open_catalog(&default_catalog_path().unwrap()).unwrap();
        connection
            .execute(
                "ATTACH DATABASE ?1 AS file_observations",
                [crate::file_observations::cache_path(&store)
                    .to_string_lossy()
                    .as_ref()],
            )
            .unwrap();
        connection.pragma_update(None, "query_only", false).unwrap();
        connection
            .execute_batch(crate::file_observations::TEMP_SCHEMA)
            .unwrap();
        connection
            .execute_batch(&crate::file_observations::LOAD_SQL.replace("CROSS JOIN", "JOIN"))
            .unwrap();
        connection.pragma_update(None, "query_only", true).unwrap();
        crate::live_genres::prepare_cached(&connection).unwrap();
        let mut before =
            album_detail_with_file_refresh(&connection, album_id, Some(&store), false).unwrap();
        before.popularity =
            crate::lastfm::cached_album_popularity(&before.album.artist, &before.tracks, &store);
        eprintln!(
            "Previous album-click path: {:?}; {} tracks",
            started.elapsed(),
            before.tracks.len()
        );
        for _ in 0..3 {
            let started = std::time::Instant::now();
            let mut after = load_local_album_detail(album_id.into(), &store).unwrap();
            after.popularity =
                crate::lastfm::cached_album_popularity(&after.album.artist, &after.tracks, &store);
            eprintln!(
                "Optimized album-click path: {:?}; {} tracks",
                started.elapsed(),
                after.tracks.len()
            );
            assert_eq!(
                serde_json::to_value(&before).unwrap(),
                serde_json::to_value(&after).unwrap()
            );
        }
    }

    #[test]
    fn album_matching_set_is_evaluated_once_and_restores_read_only_guard() {
        use std::sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        };
        let connection = fixture();
        let probes = Arc::new(AtomicUsize::new(0));
        let calls = Arc::clone(&probes);
        connection
            .create_scalar_function(
                "matches_album",
                1,
                rusqlite::functions::FunctionFlags::SQLITE_UTF8,
                move |_| {
                    calls.fetch_add(1, Ordering::Relaxed);
                    Ok(true)
                },
            )
            .unwrap();
        connection.pragma_update(None, "query_only", true).unwrap();
        let count = prepare_album_page_matches(
            &connection,
            "SELECT a.id FROM albums a WHERE matches_album(a.id)",
            &[],
        )
        .unwrap();
        assert_eq!(count, 3);
        let page_count: i64 = connection.query_row("SELECT COUNT(*) FROM albums WHERE id IN (SELECT album_id FROM temp.aurora_album_page_matches)", [], |row| row.get(0)).unwrap();
        assert_eq!(page_count, 3);
        assert_eq!(probes.load(Ordering::Relaxed), 3);
        assert_eq!(
            prepare_album_page_matches(&connection, "SELECT id FROM albums WHERE 0", &[]).unwrap(),
            0
        );
        assert!(
            prepare_album_page_matches(&connection, "SELECT missing_column FROM albums", &[])
                .is_err()
        );
        assert!(
            connection
                .pragma_query_value(None, "query_only", |row| row.get::<_, bool>(0))
                .unwrap()
        );
        assert!(
            connection
                .execute("UPDATE albums SET album='write'", [])
                .is_err()
        );
    }

    #[test]
    #[ignore = "opt-in read-only timing of the installed local catalog and saved corrections"]
    fn benchmark_deep_catalog_startup() {
        let directory = std::path::PathBuf::from(std::env::var_os("APPDATA").unwrap())
            .join("com.soundtrackgeek.aurora");
        let temporary = tempfile::tempdir().unwrap();
        for file in [
            "aurora-state.sqlite3",
            "aurora-file-observations.sqlite3",
            "aurora-lastfm-cache.sqlite3",
        ] {
            let source = Connection::open_with_flags(
                directory.join(file),
                rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
            )
            .unwrap();
            source
                .execute(
                    "VACUUM INTO ?1",
                    [temporary.path().join(file).to_string_lossy().as_ref()],
                )
                .unwrap();
        }
        let store = StateStore::new(temporary.path().join("aurora-state.sqlite3")).unwrap();
        let search = "year:1980..1989 AND CR:1..99 NOT genre:soundtrack OR scores";
        let started = std::time::Instant::now();
        let snapshot_connection = open_catalog(&default_catalog_path().unwrap()).unwrap();
        let snapshot = crate::catalog::query_snapshot(
            &snapshot_connection,
            "read-only benchmark".into(),
            Some(&store),
        )
        .unwrap();
        eprintln!(
            "Library snapshot: {:?}; tracks={}; albums={}",
            started.elapsed(),
            snapshot.summary.songs,
            snapshot.summary.albums
        );
        for _ in 0..3 {
            let started = std::time::Instant::now();
            let connection = open_catalog(&default_catalog_path().unwrap()).unwrap();
            connection
                .execute(
                    "ATTACH DATABASE ?1 AS aurora_state",
                    [store.path().to_string_lossy().as_ref()],
                )
                .unwrap();
            crate::file_observations::load(&connection, &store).unwrap();
            eprintln!("Saved corrections: {:?}", started.elapsed());
            let started = std::time::Instant::now();
            crate::catalog::project_live_album_ratings(&connection, false).unwrap();
            eprintln!("Live ratings: {:?}", started.elapsed());
            let started = std::time::Instant::now();
            crate::live_genres::prepare_cached(&connection).unwrap();
            eprintln!("Live genres: {:?}", started.elapsed());
            let started = std::time::Instant::now();
            let page = album_page_from_connection(
                &connection,
                AlbumPageRequest {
                    search: Some(search.into()),
                    ..Default::default()
                },
            )
            .unwrap();
            eprintln!(
                "Saved startup count + page: {:?}; total={}; page={}",
                started.elapsed(),
                page.total_count,
                page.items.len()
            );
            // Compare every matching ID and its order to the previous set-based
            // score predicate, including negation and the saved corrections.
            let mut reference_sql = "SELECT a.id FROM albums a WHERE 1=1".to_owned();
            let mut reference_params = Vec::new();
            push_album_search_predicates(
                &mut reference_sql,
                &mut reference_params,
                &parse_catalog_search(search).unwrap(),
            );
            reference_sql = reference_sql.replace(
                "EXISTS (SELECT 1 FROM tracks AS score_track WHERE score_track.album_id = a.id AND ",
                "a.id IN (SELECT score_track.album_id FROM tracks AS score_track WHERE score_track.album_id IS NOT NULL AND ",
            );
            push_order_by(&mut reference_sql, album_sort(AlbumSort::YearDesc), "a.id");
            let expected = connection
                .prepare(&reference_sql)
                .unwrap()
                .query_map(params_from_iter(reference_params), |row| {
                    row.get::<_, String>(0)
                })
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap();
            assert_eq!(page.total_count, expected.len() as u64);
            assert_eq!(
                page.items.iter().map(|album| &album.id).collect::<Vec<_>>(),
                expected.iter().take(page.items.len()).collect::<Vec<_>>()
            );
            for album in page.items.iter().take(3) {
                let started = std::time::Instant::now();
                let mut detail = load_local_album_detail(album.id.clone(), &store).unwrap();
                detail.popularity = crate::lastfm::cached_album_popularity(
                    &detail.album.artist,
                    &detail.tracks,
                    &store,
                );
                eprintln!(
                    "Local detail {}: {:?}; tracks={}",
                    album.id,
                    started.elapsed(),
                    detail.tracks.len()
                );
            }
            let started = std::time::Instant::now();
            let mut restored_ids = Vec::new();
            let mut cursor = None;
            loop {
                let restored_page = load_album_page(
                    AlbumPageRequest {
                        search: Some(search.into()),
                        cursor,
                        ..Default::default()
                    },
                    &store,
                    true,
                )
                .unwrap();
                restored_ids.extend(restored_page.items.into_iter().map(|album| album.id));
                cursor = restored_page.next_cursor;
                if cursor.is_none() {
                    break;
                }
            }
            assert_eq!(restored_ids, expected);
            eprintln!(
                "Restore all {} matching albums: {:?}",
                restored_ids.len(),
                started.elapsed()
            );
        }
    }

    #[test]
    #[ignore = "opt-in read-only timing of the installed local catalog and saved corrections"]
    fn benchmark_local_soundtrack_year_search() {
        let started = std::time::Instant::now();
        let connection = open_catalog(&default_catalog_path().unwrap()).unwrap();
        let directory = std::path::PathBuf::from(std::env::var_os("APPDATA").unwrap())
            .join("com.soundtrackgeek.aurora");
        for (name, file) in [
            ("aurora_state", "aurora-state.sqlite3"),
            ("file_observations", "aurora-file-observations.sqlite3"),
        ] {
            let uri = format!(
                "file:{}?mode=ro",
                directory.join(file).to_string_lossy().replace('\\', "/")
            );
            connection
                .execute(&format!("ATTACH DATABASE ?1 AS {name}"), [uri])
                .unwrap();
        }
        connection.pragma_update(None, "query_only", false).unwrap();
        connection
            .execute_batch(crate::file_observations::TEMP_SCHEMA)
            .unwrap();
        connection
            .execute_batch(crate::file_observations::LOAD_SQL)
            .unwrap();
        connection.pragma_update(None, "query_only", true).unwrap();
        crate::catalog::project_live_album_ratings(&connection, false).unwrap();
        crate::live_genres::prepare_cached(&connection).unwrap();
        eprintln!(
            "Local saved-correction preparation: {:?}",
            started.elapsed()
        );
        for _ in 0..3 {
            let query_started = std::time::Instant::now();
            let page = album_page_from_connection(
                &connection,
                AlbumPageRequest {
                    search: Some("genre:soundtrack AND year:1997".into()),
                    ..Default::default()
                },
            )
            .unwrap();
            eprintln!(
                "Count + page: {:?}; total={}; page={}",
                query_started.elapsed(),
                page.total_count,
                page.items.len()
            );
            assert!(page.total_count >= page.items.len() as u64);
        }
    }

    #[test]
    fn soundtrack_year_search_counts_and_pages_matching_tracks() {
        let connection = fixture();
        connection
            .execute_batch(
                "UPDATE tracks SET canonical_genre='Soundtrack', year=1997 WHERE id IN (7, 9);
            DELETE FROM track_search_fts;
            INSERT INTO track_search_fts SELECT id, album_id, title, display_artist, album,
                album_artist_display, canonical_genre, publisher, file_path, filename FROM tracks;",
            )
            .unwrap();
        let request = AlbumPageRequest {
            search: Some("genre:soundtrack AND year:1997".into()),
            page_size: Some(1),
            sort: Some(AlbumSort::TitleAsc),
            ..Default::default()
        };
        let first = album_page_from_connection(&connection, request.clone()).unwrap();
        assert_eq!(first.total_count, 2);
        assert_eq!(first.items[0].id, "a1");
        let second = album_page_from_connection(
            &connection,
            AlbumPageRequest {
                cursor: first.next_cursor,
                ..request
            },
        )
        .unwrap();
        assert_eq!(second.total_count, 2);
        assert_eq!(second.items[0].id, "a2");
        assert!(second.next_cursor.is_none());
    }

    #[test]
    fn validates_page_rating_year_and_cursor_inputs() {
        assert!(page_size(Some(0)).is_err());
        assert!(page_size(Some(101)).is_err());
        assert_eq!(page_size(None).expect("default page"), 50);
        assert_eq!(YearBasis::default(), YearBasis::Original);
        assert_eq!(AlbumSort::default(), AlbumSort::YearDesc);
        assert!(rating_value(Some(3.25), false).is_err());
        assert!(rating_value(Some(4.5), false).is_ok());
        assert!(rating_value(Some(4.5), true).is_err());
        assert!(validate_years(Some(2020), Some(1999)).is_err());
        assert!(
            numeric_cursor_id(&ExploreCursor {
                value: "100".to_owned(),
                id: "1 OR 1=1".to_owned(),
            })
            .is_err()
        );
    }

    #[test]
    fn random_tracks_page_the_complete_filtered_set_and_reject_another_shuffle() {
        let connection = fixture();
        let request = TrackPageRequest {
            sort: Some(TrackSort::Random),
            random_seed: Some(42),
            page_size: Some(100),
            ..Default::default()
        };
        let ids = |page: TrackPage| {
            page.items
                .into_iter()
                .map(|item| item.id)
                .collect::<Vec<_>>()
        };
        let complete = ids(track_page_from_connection(&connection, request.clone(), None).unwrap());
        assert_eq!(complete.len(), 4);
        assert_eq!(
            complete,
            ids(track_page_from_connection(&connection, request.clone(), None).unwrap())
        );
        let mut paged = Vec::new();
        let mut cursor = None;
        loop {
            let page = track_page_from_connection(
                &connection,
                TrackPageRequest {
                    page_size: Some(1),
                    cursor,
                    ..request.clone()
                },
                None,
            )
            .unwrap();
            assert_eq!(page.total_count, 4);
            cursor = page.next_cursor.clone();
            paged.extend(ids(page));
            if cursor.is_none() {
                break;
            }
            assert!(paged.len() < 4);
        }
        assert_eq!(paged, complete);
        let first = track_page_from_connection(
            &connection,
            TrackPageRequest {
                page_size: Some(1),
                ..request.clone()
            },
            None,
        )
        .unwrap();
        assert!(
            track_page_from_connection(
                &connection,
                TrackPageRequest {
                    cursor: first.next_cursor,
                    random_seed: Some(43),
                    ..request.clone()
                },
                None
            )
            .unwrap_err()
            .contains("current sort")
        );
        assert_ne!(
            complete,
            ids(track_page_from_connection(
                &connection,
                TrackPageRequest {
                    random_seed: Some(43),
                    ..request.clone()
                },
                None
            )
            .unwrap())
        );
        let filtered = track_page_from_connection(
            &connection,
            TrackPageRequest {
                genre: Some("Post-rock".into()),
                ..request
            },
            None,
        )
        .unwrap();
        assert_eq!(filtered.total_count, 3);
        assert_eq!(
            ids(filtered),
            complete
                .into_iter()
                .filter(|id| id != "10")
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn random_albums_page_the_complete_filtered_set_and_reject_another_shuffle() {
        let connection = fixture();
        let request = AlbumPageRequest {
            sort: Some(AlbumSort::Random),
            random_seed: Some(42),
            page_size: Some(100),
            ..Default::default()
        };
        let ids = |page: AlbumPage| {
            page.items
                .into_iter()
                .map(|item| item.id)
                .collect::<Vec<_>>()
        };
        let complete = ids(album_page_from_connection(&connection, request.clone()).unwrap());
        assert_eq!(complete.len(), 3);
        assert_eq!(
            complete,
            ids(album_page_from_connection(&connection, request.clone()).unwrap())
        );
        let mut paged = Vec::new();
        let mut cursor = None;
        loop {
            let page = album_page_from_connection(
                &connection,
                AlbumPageRequest {
                    page_size: Some(1),
                    cursor,
                    ..request.clone()
                },
            )
            .unwrap();
            assert_eq!(page.total_count, 3);
            cursor = page.next_cursor.clone();
            paged.extend(ids(page));
            if cursor.is_none() {
                break;
            }
            assert!(paged.len() < 3);
        }
        assert_eq!(paged, complete);
        let first = album_page_from_connection(
            &connection,
            AlbumPageRequest {
                page_size: Some(1),
                ..request.clone()
            },
        )
        .unwrap();
        assert!(
            album_page_from_connection(
                &connection,
                AlbumPageRequest {
                    cursor: first.next_cursor,
                    random_seed: Some(43),
                    ..request.clone()
                }
            )
            .unwrap_err()
            .contains("current sort")
        );
        assert_ne!(
            complete,
            ids(album_page_from_connection(
                &connection,
                AlbumPageRequest {
                    random_seed: Some(43),
                    ..request.clone()
                }
            )
            .unwrap())
        );
        let filtered = album_page_from_connection(
            &connection,
            AlbumPageRequest {
                search: Some("Sigur".into()),
                ..request
            },
        )
        .unwrap();
        assert_eq!(filtered.total_count, 2);
        assert_eq!(
            ids(filtered),
            complete
                .into_iter()
                .filter(|id| id != "a3")
                .collect::<Vec<_>>()
        );
    }

    /// Every page of a search, one item at a time: (id, group label).
    fn all_album_groups(connection: &Connection, search: &str) -> Vec<(String, String)> {
        let mut cursor = None;
        let mut seen = Vec::new();
        loop {
            let page = album_page_from_connection(
                connection,
                AlbumPageRequest {
                    page_size: Some(1),
                    cursor,
                    search: Some(search.to_owned()),
                    ..AlbumPageRequest::default()
                },
            )
            .expect(search);
            for (album, group) in page.items.iter().zip(&page.groups) {
                assert_eq!(album.id, group.id);
                seen.push((album.id.clone(), group.label.clone()));
            }
            assert_eq!(page.total_count, 3);
            match page.next_cursor {
                Some(next) => cursor = Some(next),
                None => return seen,
            }
        }
    }

    fn all_track_groups(connection: &Connection, search: &str) -> Vec<(String, String)> {
        let mut cursor = None;
        let mut seen = Vec::new();
        loop {
            let page = track_page_from_connection(
                connection,
                TrackPageRequest {
                    page_size: Some(1),
                    cursor,
                    search: Some(search.to_owned()),
                    ..TrackPageRequest::default()
                },
                None,
            )
            .expect(search);
            for (track, group) in page.items.iter().zip(&page.groups) {
                assert_eq!(track.id, group.id);
                seen.push((track.title.clone(), group.label.clone()));
            }
            match page.next_cursor {
                Some(next) => cursor = Some(next),
                None => return seen,
            }
        }
    }

    #[test]
    fn group_and_sort_in_the_search_page_through_every_result_once() {
        let connection = fixture();
        let pairs = |items: &[(&str, &str)]| {
            items
                .iter()
                .map(|(id, label)| ((*id).to_owned(), (*label).to_owned()))
                .collect::<Vec<_>>()
        };
        // Countries A–Z; inside a country the default newest-first year
        // sort, whose ties (both 1999) go by id, newest first.
        assert_eq!(
            all_album_groups(&connection, "group:country"),
            pairs(&[("a3", "France"), ("a2", "Iceland"), ("a1", "Iceland")])
        );
        assert_eq!(
            all_album_groups(&connection, "group:country za sort:album za"),
            pairs(&[("a2", "Iceland"), ("a1", "Iceland"), ("a3", "France")])
        );
        // Half stars, highest first; unrated albums last.
        assert_eq!(
            all_album_groups(&connection, "group:ar"),
            pairs(&[("a1", "4.5 stars"), ("a3", "4 stars"), ("a2", "Not rated")])
        );
        assert_eq!(
            all_album_groups(&connection, "group:decade.. AND sort:az"),
            pairs(&[("a1", "1990s"), ("a2", "1990s"), ("a3", "2000s")])
        );

        assert_eq!(
            all_track_groups(&connection, "group:genre sort:title"),
            pairs(&[
                ("Digital Love", "House"),
                ("Hoppípolla", "Post-rock"),
                ("Svefn-g-englar", "Post-rock"),
                ("Sæglópur", "Post-rock"),
            ])
        );
        assert_eq!(
            all_track_groups(&connection, "aartist:\"Sigur Rós\" group:love sort:title"),
            pairs(&[
                ("Sæglópur", "Loved"),
                ("Hoppípolla", "Not loved"),
                ("Svefn-g-englar", "Not loved"),
            ])
        );
        // `sort:` alone sorts every song.
        let titles = track_page_from_connection(
            &connection,
            TrackPageRequest {
                search: Some("sort:..minutes".to_owned()),
                ..TrackPageRequest::default()
            },
            None,
        )
        .unwrap()
        .items
        .into_iter()
        .map(|track| track.title)
        .collect::<Vec<_>>();
        assert_eq!(
            titles,
            ["Sæglópur", "Svefn-g-englar", "Digital Love", "Hoppípolla"]
        );

        assert!(
            album_page_from_connection(
                &connection,
                AlbumPageRequest {
                    search: Some("sort:genre".to_owned()),
                    ..AlbumPageRequest::default()
                },
            )
            .is_err()
        );
        assert!(
            artist_page_from_connection(
                &connection,
                ArtistPageRequest {
                    search: Some("group:genre".to_owned()),
                    ..ArtistPageRequest::default()
                },
            )
            .is_err()
        );
    }

    #[test]
    fn explorer_sorts_reverse_chronological_and_alphabetical_order() {
        let connection = fixture();

        let track_year_asc = track_page_from_connection(
            &connection,
            TrackPageRequest {
                sort: Some(TrackSort::YearAsc),
                ..TrackPageRequest::default()
            },
            None,
        )
        .expect("ascending track years");
        let track_year_desc = track_page_from_connection(
            &connection,
            TrackPageRequest {
                sort: Some(TrackSort::YearDesc),
                ..TrackPageRequest::default()
            },
            None,
        )
        .expect("descending track years");
        let mut reversed_track_ids = track_year_desc
            .items
            .iter()
            .map(|track| track.id.as_str())
            .collect::<Vec<_>>();
        reversed_track_ids.reverse();
        assert_eq!(
            track_year_asc
                .items
                .iter()
                .map(|track| track.id.as_str())
                .collect::<Vec<_>>(),
            reversed_track_ids
        );

        let track_title_asc = track_page_from_connection(
            &connection,
            TrackPageRequest {
                sort: Some(TrackSort::TitleAsc),
                ..TrackPageRequest::default()
            },
            None,
        )
        .expect("ascending track titles");
        let track_title_desc = track_page_from_connection(
            &connection,
            TrackPageRequest {
                sort: Some(TrackSort::TitleDesc),
                ..TrackPageRequest::default()
            },
            None,
        )
        .expect("descending track titles");
        assert_eq!(
            track_title_asc
                .items
                .first()
                .map(|track| track.title.as_str()),
            track_title_desc
                .items
                .last()
                .map(|track| track.title.as_str())
        );

        let album_year_asc = album_page_from_connection(
            &connection,
            AlbumPageRequest {
                sort: Some(AlbumSort::YearAsc),
                ..AlbumPageRequest::default()
            },
        )
        .expect("ascending album years");
        let album_year_desc = album_page_from_connection(
            &connection,
            AlbumPageRequest {
                sort: Some(AlbumSort::YearDesc),
                ..AlbumPageRequest::default()
            },
        )
        .expect("descending album years");
        let mut reversed_album_ids = album_year_desc
            .items
            .iter()
            .map(|album| album.id.as_str())
            .collect::<Vec<_>>();
        reversed_album_ids.reverse();
        assert_eq!(
            album_year_asc
                .items
                .iter()
                .map(|album| album.id.as_str())
                .collect::<Vec<_>>(),
            reversed_album_ids
        );

        connection
            .execute(
                "INSERT INTO aurora_state.album_additions VALUES ('a1', 1800000000000)",
                [],
            )
            .expect("recorded album addition");
        let inbox_only = album_page_from_connection(
            &connection,
            AlbumPageRequest {
                inbox_additions_only: true,
                sort: Some(AlbumSort::Newest),
                ..AlbumPageRequest::default()
            },
        )
        .expect("Inbox additions");
        assert_eq!(inbox_only.total_count, 1);
        assert_eq!(inbox_only.items[0].id, "a1");

        let album_added_asc = album_page_from_connection(
            &connection,
            AlbumPageRequest {
                sort: Some(AlbumSort::Oldest),
                ..AlbumPageRequest::default()
            },
        )
        .expect("oldest added albums");
        let album_added_desc = album_page_from_connection(
            &connection,
            AlbumPageRequest {
                sort: Some(AlbumSort::Newest),
                ..AlbumPageRequest::default()
            },
        )
        .expect("newest added albums");
        let mut reversed_added_album_ids = album_added_desc
            .items
            .iter()
            .map(|album| album.id.as_str())
            .collect::<Vec<_>>();
        reversed_added_album_ids.reverse();
        assert_eq!(
            album_added_asc
                .items
                .iter()
                .map(|album| album.id.as_str())
                .collect::<Vec<_>>(),
            reversed_added_album_ids
        );
        assert_eq!(
            album_added_desc
                .items
                .first()
                .map(|album| album.id.as_str()),
            Some("a1")
        );

        let artist_name_asc = artist_page_from_connection(
            &connection,
            ArtistPageRequest {
                sort: Some(ArtistSort::NameAsc),
                ..ArtistPageRequest::default()
            },
        )
        .expect("ascending artist names");
        let artist_name_desc = artist_page_from_connection(
            &connection,
            ArtistPageRequest {
                sort: Some(ArtistSort::NameDesc),
                ..ArtistPageRequest::default()
            },
        )
        .expect("descending artist names");
        let mut reversed_artist_ids = artist_name_desc
            .items
            .iter()
            .map(|artist| artist.id.as_str())
            .collect::<Vec<_>>();
        reversed_artist_ids.reverse();
        assert_eq!(
            artist_name_asc
                .items
                .iter()
                .map(|artist| artist.id.as_str())
                .collect::<Vec<_>>(),
            reversed_artist_ids
        );
    }

    #[test]
    fn track_pages_filter_and_continue_without_overlap() {
        let connection = fixture();
        let request = TrackPageRequest {
            page_size: Some(1),
            artist: Some("Sigur Rós".to_owned()),
            sort: Some(TrackSort::TitleAsc),
            ..TrackPageRequest::default()
        };
        let first = track_page_from_connection(&connection, request, None).expect("first page");
        assert_eq!(first.items.len(), 1);
        assert_eq!(first.total_count, 3);
        let first_id = first.items[0].id.clone();
        assert!(
            track_page_from_connection(
                &connection,
                TrackPageRequest {
                    page_size: Some(1),
                    cursor: first.next_cursor.clone(),
                    sort: Some(TrackSort::Newest),
                    ..TrackPageRequest::default()
                },
                None,
            )
            .is_err()
        );
        let second = track_page_from_connection(
            &connection,
            TrackPageRequest {
                page_size: Some(1),
                cursor: first.next_cursor,
                artist: Some("Sigur Rós".to_owned()),
                sort: Some(TrackSort::TitleAsc),
                ..TrackPageRequest::default()
            },
            None,
        )
        .expect("second page");
        assert_eq!(second.items.len(), 1);
        assert_eq!(second.total_count, 3);
        assert_ne!(second.items[0].id, first_id);

        let loved_five_star = track_page_from_connection(
            &connection,
            TrackPageRequest {
                rating: Some(5.0),
                love_state: Some(LoveState::Loved),
                year_from: Some(2005),
                year_to: Some(2005),
                year_basis: YearBasis::Release,
                genre: Some("Post-rock".to_owned()),
                ..TrackPageRequest::default()
            },
            None,
        )
        .expect("filtered tracks");
        assert_eq!(loved_five_star.items.len(), 1);
        assert_eq!(loved_five_star.items[0].title, "Sæglópur");

        let original_year = track_page_from_connection(
            &connection,
            TrackPageRequest {
                year_from: Some(1999),
                year_to: Some(1999),
                year_basis: YearBasis::Original,
                artist: Some("Sigur Rós".to_owned()),
                ..TrackPageRequest::default()
            },
            None,
        )
        .expect("original-year tracks");
        assert_eq!(original_year.items.len(), 3);
        assert!(
            original_year
                .items
                .iter()
                .all(|track| track.original_year == Some(1999))
        );
    }

    #[test]
    fn track_plays_show_and_sort_by_registered_history_not_lastfm() {
        let connection = fixture();
        connection
            .execute_batch(
                "INSERT INTO lastfm_track_popularity VALUES ('daft punk', 'digital love', 900000);",
            )
            .unwrap();
        // History keys are lower-case; the catalog stores mixed-case paths.
        let plays = std::collections::HashMap::from([
            ("h:\\music\\sigur rós\\02.mp3".to_owned(), 3_i64),
            ("h:\\music\\sigur rós\\01.mp3".to_owned(), 1_i64),
        ]);
        load_registered_track_plays(&connection, &plays).unwrap();
        let page = |sort, cursor| {
            track_page_from_connection(
                &connection,
                TrackPageRequest {
                    sort: Some(sort),
                    page_size: Some(2),
                    cursor,
                    ..TrackPageRequest::default()
                },
                None,
            )
            .unwrap()
        };
        let first = page(TrackSort::PlaysDesc, None);
        let summary = |page: &TrackPage| {
            page.items
                .iter()
                .map(|track| (track.title.clone(), track.registered_plays))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            summary(&first),
            [
                ("Hoppípolla".to_owned(), Some(3)),
                ("Sæglópur".to_owned(), Some(1))
            ]
        );
        let second = page(TrackSort::PlaysDesc, first.next_cursor.clone());
        assert!(
            second
                .items
                .iter()
                .all(|track| track.registered_plays == Some(0))
        );
        assert_eq!(second.items.len(), 2);
        let digital_love = second
            .items
            .iter()
            .find(|track| track.title == "Digital Love")
            .unwrap();
        // Last.fm popularity stays available separately for the inspector.
        assert_eq!(digital_love.play_count, Some(900000));
    }

    #[test]
    fn track_love_search_checks_each_track_not_its_album() {
        let connection = fixture();
        let search = |query: &str| {
            let mut titles = track_page_from_connection(
                &connection,
                TrackPageRequest {
                    search: Some(query.to_owned()),
                    ..TrackPageRequest::default()
                },
                None,
            )
            .expect("track love search")
            .items
            .into_iter()
            .map(|track| track.title)
            .collect::<Vec<_>>();
            titles.sort();
            titles
        };

        assert_eq!(search("aartist:sigur rós AND love:1"), ["Sæglópur"]);
        assert_eq!(
            search("aartist:sigur rós AND love:0"),
            ["Hoppípolla", "Svefn-g-englar"]
        );
        assert!(search("love:2..").is_empty());
    }

    fn with_singles(connection: &Connection) {
        connection
            .execute_batch(
                "CREATE TABLE track_singles (
                    artist_key TEXT NOT NULL, track_key TEXT NOT NULL, confidence TEXT NOT NULL);
                 INSERT INTO track_singles VALUES
                    ('sigur rós', 'sæglópur', 'confirmed'),
                    ('sigur rós', 'hoppípolla', 'confirmed'),
                    ('sigur rós', 'svefn-g-englar', 'possible'),
                    ('daft punk', 'digital love', 'confirmed');",
            )
            .expect("singles fixture");
        crate::catalog::prepare_single_keys(connection).expect("single keys view");
    }

    #[test]
    fn single_search_lists_singles_in_songs_and_counts_them_per_album() {
        let connection = fixture();
        with_singles(&connection);
        let songs = |query: &str| {
            let mut titles = track_page_from_connection(
                &connection,
                TrackPageRequest {
                    search: Some(query.to_owned()),
                    ..TrackPageRequest::default()
                },
                None,
            )
            .expect("track single search")
            .items
            .into_iter()
            .map(|track| track.title)
            .collect::<Vec<_>>();
            titles.sort();
            titles
        };
        let albums = |query: &str| {
            let mut ids = album_page_from_connection(
                &connection,
                AlbumPageRequest {
                    search: Some(query.to_owned()),
                    ..AlbumPageRequest::default()
                },
            )
            .expect("album single search")
            .items
            .into_iter()
            .map(|album| album.id)
            .collect::<Vec<_>>();
            ids.sort();
            ids
        };

        // Songs: a track is either a single (1) or not (0). A "possible" match never counts.
        assert_eq!(
            songs("single:1"),
            ["Digital Love", "Hoppípolla", "Sæglópur"]
        );
        assert_eq!(songs("single:0"), ["Svefn-g-englar"]);
        assert_eq!(
            songs("aartist:sigur rós AND single:1"),
            ["Hoppípolla", "Sæglópur"]
        );
        assert_eq!(songs("singles:1"), songs("single:1"));

        // Albums: the number of singles on the album.
        assert_eq!(albums("single:1"), ["a1", "a3"]);
        assert_eq!(albums("single:0"), ["a2"]);
        assert_eq!(albums("single:2.."), ["a1"]);
        assert_eq!(albums("single:2..5"), ["a1"]);
        assert_eq!(albums("single:..1"), ["a2", "a3"]);
        assert_eq!(albums("single:3.."), Vec::<String>::new());
        assert_eq!(albums("single=1..1"), ["a3"]);
        assert_eq!(albums("genre:house AND single:1"), ["a3"]);
        assert_eq!(albums("NOT single:1"), ["a2"]);
    }

    #[test]
    fn single_search_finds_nothing_on_a_catalog_without_the_singles_table() {
        let connection = fixture();
        crate::catalog::prepare_single_keys(&connection).expect("empty single keys view");
        let tracks = track_page_from_connection(
            &connection,
            TrackPageRequest {
                search: Some("single:1".to_owned()),
                ..TrackPageRequest::default()
            },
            None,
        )
        .expect("an older catalog must not break the search");
        assert!(tracks.items.is_empty());
        let albums = album_page_from_connection(
            &connection,
            AlbumPageRequest {
                search: Some("single:..0".to_owned()),
                ..AlbumPageRequest::default()
            },
        )
        .expect("an older catalog must not break the album search");
        assert_eq!(albums.items.len(), 3);
    }

    #[test]
    fn track_search_fields_map_to_distinct_catalog_columns_and_combine() {
        let connection = fixture();
        let page = track_page_from_connection(
            &connection,
            TrackPageRequest {
                search: Some("artist:jónsi,aartist:sigur rós,album:takk,genre:post rock,year:1999,ryear:2005,publisher:emi,title:sæglópur".to_owned()),
                ..TrackPageRequest::default()
            },
            None,
        )
        .expect("fielded track search");

        assert_eq!(page.items.len(), 1);
        assert_eq!(page.items[0].title, "Sæglópur");
        assert_eq!(page.items[0].display_artist.as_deref(), Some("Jónsi"));
        assert_eq!(page.items[0].original_year, Some(1999));
        assert_eq!(page.items[0].release_year, Some(2005));

        let equals_page = track_page_from_connection(
            &connection,
            TrackPageRequest {
                search: Some("artist=jónsi,aartist=sigur rós,album=takk,genre=post rock,year=1999,ryear=2005,publisher=emi,country=iceland,title=sæglópur".to_owned()),
                ..TrackPageRequest::default()
            },
            None,
        )
        .expect("equals fielded track search");
        assert_eq!(equals_page.items.len(), 1);
        assert_eq!(equals_page.items[0].id, page.items[0].id);

        let country = track_page_from_connection(
            &connection,
            TrackPageRequest {
                search: Some("country:iceland OR france".to_owned()),
                ..TrackPageRequest::default()
            },
            None,
        )
        .expect("country track search");
        assert_eq!(country.items.len(), 4);

        let country_code = album_page_from_connection(
            &connection,
            AlbumPageRequest {
                search: Some("country:is".to_owned()),
                ..AlbumPageRequest::default()
            },
        )
        .expect("country album search");
        assert_eq!(country_code.items.len(), 2);
        assert!(country_code.items.iter().all(|album| {
            album.origin_country_code.as_deref() == Some("IS")
                && album.origin_country_name.as_deref() == Some("Iceland")
        }));

        let publisher_year = track_page_from_connection(
            &connection,
            TrackPageRequest {
                search: Some("publisher:emi,year:1999".to_owned()),
                ..TrackPageRequest::default()
            },
            None,
        )
        .expect("publisher search using Year");
        assert_eq!(publisher_year.items.len(), 2);
        assert!(
            publisher_year
                .items
                .iter()
                .all(|track| track.original_year == Some(1999))
        );

        let year_range = track_page_from_connection(
            &connection,
            TrackPageRequest {
                search: Some("year:1999..2000".to_owned()),
                ..TrackPageRequest::default()
            },
            None,
        )
        .expect("Year range search");
        assert_eq!(year_range.items.len(), 3);
        assert!(
            year_range
                .items
                .iter()
                .all(|track| track.original_year == Some(1999))
        );

        let release_year_range = track_page_from_connection(
            &connection,
            TrackPageRequest {
                search: Some("ryear:1999..2001".to_owned()),
                ..TrackPageRequest::default()
            },
            None,
        )
        .expect("Release Year range search");
        assert_eq!(release_year_range.items.len(), 2);
        assert!(release_year_range.items.iter().all(|track| {
            track
                .release_year
                .is_some_and(|year| (1999..=2001).contains(&year))
        }));

        let wrong_artist = track_page_from_connection(
            &connection,
            TrackPageRequest {
                search: Some("artist:sigur rós,title:sæglópur".to_owned()),
                ..TrackPageRequest::default()
            },
            None,
        )
        .expect("display artist search");
        assert!(wrong_artist.items.is_empty());

        let albums = album_page_from_connection(
            &connection,
            AlbumPageRequest {
                search: Some("artist:jónsi,year:1999".to_owned()),
                ..AlbumPageRequest::default()
            },
        )
        .expect("fielded album search");
        assert_eq!(
            albums
                .items
                .iter()
                .map(|album| album.id.as_str())
                .collect::<Vec<_>>(),
            vec!["a1"]
        );

        let range_albums = album_page_from_connection(
            &connection,
            AlbumPageRequest {
                search: Some("year:1999..2000".to_owned()),
                ..AlbumPageRequest::default()
            },
        )
        .expect("album Year range search");
        assert_eq!(
            range_albums
                .items
                .iter()
                .map(|album| album.id.as_str())
                .collect::<Vec<_>>(),
            vec!["a2", "a1"]
        );

        let artists = artist_page_from_connection(
            &connection,
            ArtistPageRequest {
                search: Some("title:sæglópur,publisher:emi".to_owned()),
                ..ArtistPageRequest::default()
            },
        )
        .expect("fielded artist search");
        assert_eq!(artists.items.len(), 1);
        assert_eq!(artists.items[0].name, "Sigur Rós");
    }

    #[test]
    fn searches_find_accented_names_typed_without_accents() {
        let connection = fixture();
        for search in ["sigur ros", "SIGUR RÓS", "gur r"] {
            let artists = artist_page_from_connection(
                &connection,
                ArtistPageRequest {
                    search: Some(search.to_owned()),
                    ..ArtistPageRequest::default()
                },
            )
            .expect(search);
            assert_eq!(
                artists
                    .items
                    .iter()
                    .map(|artist| artist.name.as_str())
                    .collect::<Vec<_>>(),
                ["Sigur Rós"],
                "{search}"
            );
        }
        for search in ["aartist:\"sigur ros\"", "album:\"agaetis byrjun\""] {
            let albums = album_page_from_connection(
                &connection,
                AlbumPageRequest {
                    search: Some(search.to_owned()),
                    ..AlbumPageRequest::default()
                },
            )
            .expect(search);
            assert!(albums.total_count > 0, "{search}");
            assert!(
                albums.items.iter().all(|album| album.artist == "Sigur Rós"),
                "{search}"
            );
        }
        let tracks = track_page_from_connection(
            &connection,
            TrackPageRequest {
                search: Some("title:\"saeglopur\"".to_owned()),
                ..TrackPageRequest::default()
            },
            None,
        )
        .expect("exact accent-free title");
        assert_eq!(tracks.items.len(), 1);
        assert_eq!(tracks.items[0].title, "Sæglópur");
    }

    #[test]
    fn search_fold_drops_case_and_accents() {
        assert_eq!(crate::catalog::search_fold("Günther"), "gunther");
        assert_eq!(crate::catalog::search_fold("Tiësto"), "tiesto");
        assert_eq!(crate::catalog::search_fold("Mötley Crüe"), "motley crue");
        assert_eq!(crate::catalog::search_fold("Røyksopp"), "royksopp");
        assert_eq!(crate::catalog::search_fold("Sæglópur"), "saeglopur");
        assert_eq!(crate::catalog::search_fold("AC/DC"), "ac/dc");
    }

    #[test]
    fn rank_search_and_sort_use_final_ranks_in_each_pool() {
        let connection = fixture();
        // a3 (House, 2001, 88) is the only fully rated album in the fixture; a1 and
        // a2 are still being rated, so they have no final Rank.
        connection
            .execute_batch(
                "INSERT INTO albums VALUES
                   ('b1', 'Homework', 'Daft Punk', 'House', 1997, 1, 1, 1.0, 0, 300, 90, 90, 2001, NULL),
                   ('b2', 'Gladiator', 'Hans Zimmer', 'Drama', 2000, 1, 1, 1.0, 0, 300, 10, 60, 2001, NULL),
                   ('b3', 'Moulin Rouge!', 'Various Artists', 'Soundtrack', 2001, 1, 1, 1.0, 0, 300, 5, 50, 2001, NULL),
                   ('b4', 'Kid A', 'Radiohead', 'Rock', 2000, 1, 1, 1.0, 0, 300, 50, 80, 1999, NULL);",
            )
            .unwrap();
        let album_ids = |search: &str, page_size: Option<u16>| {
            let mut ids = Vec::new();
            let mut cursor = None;
            loop {
                let page = album_page_from_connection(
                    &connection,
                    AlbumPageRequest {
                        search: Some(search.to_owned()),
                        page_size,
                        cursor,
                        ..AlbumPageRequest::default()
                    },
                )
                .unwrap_or_else(|error| panic!("{search}: {error}"));
                ids.extend(page.items.into_iter().map(|album| album.id));
                cursor = page.next_cursor;
                if cursor.is_none() {
                    return ids;
                }
            }
        };

        let sorted = |mut ids: Vec<String>| {
            ids.sort();
            ids
        };
        // Each pool has its own #1 per year; scores and soundtracks never push the
        // general pool down, so a3 is #2 behind b1 only. frank: counts final
        // ranks only.
        assert_eq!(sorted(album_ids("frank:1", None)), ["b1", "b2", "b3", "b4"]);
        assert_eq!(album_ids("frank:2", None), ["a3"]);
        assert_eq!(album_ids("frank:2 OR 3..", None), ["a3"]);
        assert_eq!(sorted(album_ids("NOT frank:1..", None)), ["a1", "a2"]);
        // rank: is the card's Rank: a1 and a2 (1999) are still being rated but
        // already outscore b4, the year's only finished album, without pushing
        // it down.
        assert_eq!(
            sorted(album_ids("rank:1", None)),
            ["a1", "a2", "b1", "b2", "b3", "b4"]
        );
        assert_eq!(album_ids("rank:2", None), ["a3"]);
        assert!(album_ids("NOT rank:1..", None).is_empty());
        for album in album_page_from_connection(&connection, AlbumPageRequest::default())
            .unwrap()
            .items
        {
            let card = album.year_rank.expect("every fixture album has a Rank");
            // The card and rank: agree, provisional or final.
            assert!(
                album_ids(&format!("rank:{card}"), None).contains(&album.id),
                "{} shows Rank {card}",
                album.id
            );
        }

        // sort:rank puts every #1 first, the higher Album Score first among them;
        // sort:frank puts albums without a final Rank last. Paging keeps the order.
        let best_first = ["a1", "b1", "a2", "b4", "b2", "b3", "a3"];
        assert_eq!(album_ids("sort:rank", None), best_first);
        assert_eq!(album_ids("sort:rank", Some(2)), best_first);
        assert_eq!(
            album_ids("sort:..rank", Some(3)),
            ["a3", "b3", "b2", "b4", "a2", "b1", "a1"]
        );
        let final_first = ["b1", "b4", "b2", "b3", "a3", "a1", "a2"];
        assert_eq!(album_ids("sort:frank", None), final_first);
        assert_eq!(album_ids("sort:frank", Some(2)), final_first);
        assert_eq!(
            album_ids("sort:..frank", Some(3)),
            ["a3", "b3", "b2", "b4", "b1", "a2", "a1"]
        );

        // On Songs, rank: is the containing album's; sort:rank is Albums only.
        let songs = track_page_from_connection(
            &connection,
            TrackPageRequest {
                search: Some("rank:2".to_owned()),
                ..TrackPageRequest::default()
            },
            None,
        )
        .unwrap();
        assert_eq!(
            songs
                .items
                .iter()
                .map(|track| track.title.as_str())
                .collect::<Vec<_>>(),
            ["Digital Love"]
        );
        assert!(
            track_page_from_connection(
                &connection,
                TrackPageRequest {
                    search: Some("sort:rank".to_owned()),
                    ..TrackPageRequest::default()
                },
                None,
            )
            .is_err()
        );
    }

    #[test]
    fn artist_rank_search_and_sort_follow_cover_badge_rules() {
        let connection = fixture();
        connection
            .execute_batch(
                "DELETE FROM tracks;
                 DELETE FROM albums;
                 INSERT INTO albums (id, album, album_artist_display, release_year, year,
                     canonical_genre, total_tracks, rated_tracks, rating_completeness,
                     loved_tracks, total_seconds, album_score, effective_album_rating)
                 VALUES
                   ('hz1', 'Inception', 'Hans Zimmer', 2010, 2010, 'Sci-Fi', 10, 10, 1.0, 0, 3000, 95.0, 90),
                   ('hz2', 'Interstellar', 'Hans Zimmer', 2014, 2014, 'Sci-Fi', 10, 10, 1.0, 0, 3000, 80.0, 85),
                   ('hz3', 'Dune', 'Hans Zimmer', 2021, 2021, 'Drama', 10, 10, 1.0, 0, 3000, 70.0, 80),
                   ('hz4', 'Gladiator', 'Hans Zimmer', 2000, 2000, 'Soundtrack', 10, 10, 1.0, 0, 3000, 60.0, 75),
                   ('hz5', 'The Rock', 'Hans Zimmer', 1996, 1996, 'Action', 10, 10, 1.0, 0, 3000, 50.0, 70),
                   ('hz_wip', 'Dune Part Two', 'Hans Zimmer', 2024, 2024, 'Sci-Fi', 10, 3, 0.3, 0, 3000, 120.0, 100),
                   ('hz_zero', 'Unrated', 'Hans Zimmer', 2025, 2025, 'Drama', 10, 0, 0.0, 0, 3000, 99.0, NULL),
                   ('kw1', 'Select', 'Kim Wilde', 1982, 1982, 'Synthpop', 10, 10, 1.0, 0, 2400, 40.0, 80),
                   ('kw_wip', 'Close', 'Kim Wilde', 1988, 1988, 'Synthpop', 10, 2, 0.2, 0, 2400, 65.0, 90);
                 INSERT INTO tracks (id, import_run_id, album_id, title, display_artist, album_artist_display,
                     album, release_year, year, canonical_genre, file_path, filename,
                     time_seconds, normalized_rating, love)
                 VALUES
                   (1, 1, 'hz1', 'Time', 'Hans Zimmer', 'Hans Zimmer', 'Inception', 2010, 2010, 'Sci-Fi', 'M:\\HZ', '01.mp3', 275, 100, ''),
                   (2, 1, 'hz2', 'Cornfield Chase', 'Hans Zimmer', 'Hans Zimmer', 'Interstellar', 2014, 2014, 'Sci-Fi', 'M:\\HZ', '02.mp3', 126, 100, ''),
                   (3, 1, 'hz3', 'Paul''s Dream', 'Hans Zimmer', 'Hans Zimmer', 'Dune', 2021, 2021, 'Drama', 'M:\\HZ', '03.mp3', 423, 80, ''),
                   (4, 1, 'hz4', 'Now We Are Free', 'Hans Zimmer', 'Hans Zimmer', 'Gladiator', 2000, 2000, 'Soundtrack', 'M:\\HZ', '04.mp3', 254, 80, ''),
                   (5, 1, 'hz5', 'Hummell', 'Hans Zimmer', 'Hans Zimmer', 'The Rock', 1996, 1996, 'Action', 'M:\\HZ', '05.mp3', 385, 80, ''),
                   (6, 1, 'hz_wip', 'Beginnings', 'Hans Zimmer', 'Hans Zimmer', 'Dune Part Two', 2024, 2024, 'Sci-Fi', 'M:\\HZ', '06.mp3', 180, 100, ''),
                   (7, 1, 'hz_zero', 'Silence', 'Hans Zimmer', 'Hans Zimmer', 'Unrated', 2025, 2025, 'Drama', 'M:\\HZ', '07.mp3', 180, NULL, ''),
                   (8, 1, 'kw1', 'View from a Bridge', 'Kim Wilde', 'Kim Wilde', 'Select', 1982, 1982, 'Synthpop', 'M:\\KW', '01.mp3', 210, 80, ''),
                   (9, 1, 'kw_wip', 'You Came', 'Kim Wilde', 'Kim Wilde', 'Close', 1988, 1988, 'Synthpop', 'M:\\KW', '02.mp3', 240, 100, '');
                 DELETE FROM album_search_fts;
                 INSERT INTO album_search_fts (album_id, album, album_artist_display, canonical_genre, publisher)
                 SELECT id, album, album_artist_display, canonical_genre, '' FROM albums;
                 DELETE FROM track_search_fts;
                 INSERT INTO track_search_fts (track_id, album_id, title, display_artist, album_artist_display, album, canonical_genre, publisher)
                 SELECT CAST(id AS TEXT), album_id, title, display_artist, album_artist_display, album, canonical_genre, '' FROM tracks;",
            )
            .unwrap();

        let album_ids = |search: &str, page_size: Option<u16>| -> Vec<String> {
            let mut ids = Vec::new();
            let mut cursor = None;
            loop {
                let page = album_page_from_connection(
                    &connection,
                    AlbumPageRequest {
                        search: Some(search.to_owned()),
                        page_size,
                        cursor,
                        ..AlbumPageRequest::default()
                    },
                )
                .unwrap_or_else(|error| panic!("{search}: {error}"));
                ids.extend(page.items.into_iter().map(|album| album.id));
                cursor = page.next_cursor;
                if cursor.is_none() {
                    return ids;
                }
            }
        };
        let sorted = |mut ids: Vec<String>| {
            ids.sort();
            ids
        };

        // The soundtrack hz4 is ranked apart from the scores.
        assert_eq!(sorted(album_ids("afrank:1", None)), ["hz1", "hz4", "kw1"]);
        assert_eq!(sorted(album_ids("afrank:3..5", None)), ["hz3", "hz5"]);
        assert_eq!(
            sorted(album_ids("afrank:..3", None)),
            ["hz1", "hz2", "hz3", "hz4", "kw1"]
        );
        assert_eq!(
            sorted(album_ids("arank:1", None)),
            ["hz1", "hz4", "hz_wip", "kw1", "kw_wip"]
        );
        assert!(!album_ids("arank:1..", None).contains(&"hz_zero".to_owned()));

        // Every album's cover artist_rank agrees with arank:.
        for album in album_page_from_connection(&connection, AlbumPageRequest::default())
            .unwrap()
            .items
        {
            match album.artist_rank {
                Some(rank) => assert!(
                    album_ids(&format!("arank:{rank}"), None).contains(&album.id),
                    "{} shows artist rank {rank}",
                    album.id
                ),
                None => assert!(!album_ids("arank:1..", None).contains(&album.id)),
            }
        }

        // aartist:Hans Zimmer AND sort:afrank (with and without paging).
        let hz_final = ["hz1", "hz4", "hz2", "hz3", "hz5", "hz_wip", "hz_zero"];
        assert_eq!(
            album_ids("aartist:\"Hans Zimmer\" AND sort:afrank", None),
            hz_final
        );
        assert_eq!(
            album_ids("aartist:\"Hans Zimmer\" AND sort:afrank", Some(2)),
            hz_final
        );
        assert_eq!(
            album_ids("aartist:\"Hans Zimmer\" AND sort:..afrank", Some(3)),
            ["hz5", "hz3", "hz2", "hz4", "hz1", "hz_zero", "hz_wip"]
        );
        let hz_all = ["hz_wip", "hz1", "hz4", "hz2", "hz3", "hz5", "hz_zero"];
        assert_eq!(
            album_ids("aartist:\"Hans Zimmer\" AND sort:arank", Some(2)),
            hz_all
        );
        assert_eq!(
            album_ids("aartist:\"Hans Zimmer\" AND sort:..arank", Some(3)),
            ["hz5", "hz3", "hz2", "hz4", "hz1", "hz_wip", "hz_zero"]
        );

        // On Songs, afrank: matches the containing album's artist rank; sort:afrank is Albums only.
        let songs = track_page_from_connection(
            &connection,
            TrackPageRequest {
                search: Some("afrank:2".to_owned()),
                ..TrackPageRequest::default()
            },
            None,
        )
        .unwrap();
        assert_eq!(
            songs
                .items
                .iter()
                .map(|track| track.title.as_str())
                .collect::<Vec<_>>(),
            ["Cornfield Chase"]
        );
        assert!(
            track_page_from_connection(
                &connection,
                TrackPageRequest {
                    search: Some("sort:afrank".to_owned()),
                    ..TrackPageRequest::default()
                },
                None,
            )
            .is_err()
        );
    }

    #[test]
    fn score_and_fscore_sorts_rank_across_collaborations_and_page_cleanly() {
        let connection = fixture();
        connection
            .execute_batch(
                "DELETE FROM tracks;
                 DELETE FROM albums;
                 INSERT INTO albums (id, album, album_artist_display, release_year, year,
                     canonical_genre, total_tracks, rated_tracks, rating_completeness,
                     loved_tracks, total_seconds, album_score, effective_album_rating)
                 VALUES
                   ('hz_solo_top', 'The Last Samurai', 'Hans Zimmer', 2003, 2003, 'Action', 11, 11, 1.0, 4, 3581, 64.73, 100),
                   ('hz_solo_mid', 'Crimson Tide', 'Hans Zimmer', 1995, 1995, 'Action', 16, 16, 1.0, 2, 6289, 57.00, 100),
                   ('hz_collab', 'Gladiator', 'Hans Zimmer & Lisa Gerrard', 2000, 2000, 'Action', 20, 20, 1.0, 5, 4800, 61.50, 100),
                   ('hz_wip', 'Dune Part Two', 'Hans Zimmer', 2024, 2024, 'Sci-Fi', 10, 4, 0.4, 3, 3600, 72.10, 100),
                   ('hz_unrated', 'Unscored', 'Hans Zimmer', 2025, 2025, 'Drama', 10, 0, 0.0, 0, 3000, NULL, NULL);
                 INSERT INTO tracks (id, import_run_id, album_id, title, display_artist, album_artist_display,
                     album, release_year, year, canonical_genre, file_path, filename,
                     time_seconds, normalized_rating, love)
                 VALUES
                   (1, 1, 'hz_solo_top', 'A Way of Life', 'Hans Zimmer', 'Hans Zimmer', 'The Last Samurai', 2003, 2003, 'Action', 'M:\\HZ', '01.mp3', 240, 100, 'L'),
                   (2, 1, 'hz_solo_mid', 'Roll Tide', 'Hans Zimmer', 'Hans Zimmer', 'Crimson Tide', 1995, 1995, 'Action', 'M:\\HZ', '02.mp3', 240, 100, ''),
                   (3, 1, 'hz_collab', 'Now We Are Free', 'Hans Zimmer & Lisa Gerrard', 'Hans Zimmer & Lisa Gerrard', 'Gladiator', 2000, 2000, 'Action', 'M:\\HZ', '03.mp3', 254, 100, 'L'),
                   (4, 1, 'hz_wip', 'Beginnings', 'Hans Zimmer', 'Hans Zimmer', 'Dune Part Two', 2024, 2024, 'Sci-Fi', 'M:\\HZ', '04.mp3', 180, 100, 'L'),
                   (5, 1, 'hz_unrated', 'Silence', 'Hans Zimmer', 'Hans Zimmer', 'Unscored', 2025, 2025, 'Drama', 'M:\\HZ', '05.mp3', 180, NULL, '');
                 DELETE FROM album_search_fts;
                 INSERT INTO album_search_fts (album_id, album, album_artist_display, canonical_genre, publisher)
                 SELECT id, album, album_artist_display, canonical_genre, '' FROM albums;
                 DELETE FROM track_search_fts;
                 INSERT INTO track_search_fts (track_id, album_id, title, display_artist, album_artist_display, album, canonical_genre, publisher)
                 SELECT CAST(id AS TEXT), album_id, title, display_artist, album_artist_display, album, canonical_genre, '' FROM tracks;",
            )
            .unwrap();

        let album_ids = |search: &str, page_size: Option<u16>| -> Vec<String> {
            let mut ids = Vec::new();
            let mut cursor = None;
            loop {
                let page = album_page_from_connection(
                    &connection,
                    AlbumPageRequest {
                        search: Some(search.to_owned()),
                        page_size,
                        cursor,
                        ..AlbumPageRequest::default()
                    },
                )
                .unwrap_or_else(|error| panic!("{search}: {error}"));
                ids.extend(page.items.into_iter().map(|album| album.id));
                cursor = page.next_cursor;
                if cursor.is_none() {
                    return ids;
                }
            }
        };

        // Bare sort:score and sort:score.. put highest Album Score first (across solo + collabs),
        // unscored albums last.
        let desc_all = [
            "hz_wip",
            "hz_solo_top",
            "hz_collab",
            "hz_solo_mid",
            "hz_unrated",
        ];
        assert_eq!(
            album_ids("aartist:Hans Zimmer AND sort:score", Some(2)),
            desc_all
        );
        assert_eq!(
            album_ids("aartist:Hans Zimmer AND sort:score..", Some(2)),
            desc_all
        );
        // sort:..score puts lowest Album Score first, still keeping unscored albums last.
        assert_eq!(
            album_ids("aartist:Hans Zimmer AND sort:..score", Some(2)),
            [
                "hz_solo_mid",
                "hz_collab",
                "hz_solo_top",
                "hz_wip",
                "hz_unrated"
            ]
        );

        // Bare sort:fscore and sort:fscore.. put highest 100%-rated Album Score first,
        // placing unfinished (hz_wip) and unrated (hz_unrated) albums last.
        let desc_final = [
            "hz_solo_top",
            "hz_collab",
            "hz_solo_mid",
            "hz_wip",
            "hz_unrated",
        ];
        assert_eq!(
            album_ids("aartist:Hans Zimmer AND sort:fscore", Some(2)),
            desc_final
        );
        assert_eq!(
            album_ids("aartist:Hans Zimmer AND sort:fscore..", Some(2)),
            desc_final
        );
        // sort:..fscore puts lowest 100%-rated Album Score first, unfinished/unrated last.
        assert_eq!(
            album_ids("aartist:Hans Zimmer AND sort:..fscore", Some(2)),
            [
                "hz_solo_mid",
                "hz_collab",
                "hz_solo_top",
                "hz_unrated",
                "hz_wip"
            ]
        );
    }

    #[test]
    fn filtered_row_count_respects_split_artist_identities_for_artist_rank_search() {
        let connection = fixture();
        connection
            .execute_batch(
                "ALTER TABLE albums ADD COLUMN artist_identity_key TEXT;
                 ALTER TABLE tracks ADD COLUMN artist_identity_key TEXT;
                 CREATE TABLE artist_identities(id TEXT PRIMARY KEY, name_key TEXT, display_artist TEXT, disambiguation TEXT);
                 INSERT INTO artist_identities VALUES
                   ('zoo', 'zoo', 'Zoo', 'Norwegian group'),
                   ('artist:france', 'zoo', 'Zoo', 'French group');
                 DELETE FROM tracks;
                 DELETE FROM albums;
                 INSERT INTO albums (id, album, album_artist_display, artist_identity_key, release_year, year,
                     canonical_genre, total_tracks, rated_tracks, rating_completeness,
                     loved_tracks, total_seconds, album_score, effective_album_rating)
                 VALUES
                   ('no_1', 'Norsk 1', 'Zoo', 'zoo', 1980, 1980, 'Pop', 1, 1, 1.0, 0, 200, 90.0, 90),
                   ('no_2', 'Norsk 2', 'Zoo', 'zoo', 1981, 1981, 'Pop', 1, 1, 1.0, 0, 200, 70.0, 80),
                   ('fr_1', 'France 1', 'Zoo', 'artist:france', 1970, 1970, 'Rock', 1, 1, 1.0, 0, 200, 60.0, 75);
                 INSERT INTO tracks (id, import_run_id, album_id, title, display_artist, album_artist_display,
                     artist_identity_key, album, release_year, year, canonical_genre, file_path, filename,
                     time_seconds, normalized_rating, love)
                 VALUES
                   (1, 1, 'no_1', 'Track NO 1', 'Zoo', 'Zoo', 'zoo', 'Norsk 1', 1980, 1980, 'Pop', 'M:\\Z', '01.mp3', 200, 90, ''),
                   (2, 1, 'no_2', 'Track NO 2', 'Zoo', 'Zoo', 'zoo', 'Norsk 2', 1981, 1981, 'Pop', 'M:\\Z', '02.mp3', 200, 80, ''),
                   (3, 1, 'fr_1', 'Track FR 1', 'Zoo', 'Zoo', 'artist:france', 'France 1', 1970, 1970, 'Rock', 'M:\\Z', '03.mp3', 200, 75, '');",
            )
            .unwrap();

        // Both Zoo identities have their own afrank:1 album (no_1 and fr_1).
        let tracks = track_page_from_connection(
            &connection,
            TrackPageRequest {
                search: Some("afrank:1".to_owned()),
                ..TrackPageRequest::default()
            },
            None,
        )
        .unwrap();
        assert_eq!(tracks.items.len(), 2);
        assert_eq!(tracks.total_count, 2);

        let artists = artist_page_from_connection(
            &connection,
            ArtistPageRequest {
                search: Some("afrank:1".to_owned()),
                ..ArtistPageRequest::default()
            },
        )
        .unwrap();
        assert_eq!(artists.items.len(), 2);
        assert_eq!(artists.total_count, 2);
    }

    #[test]
    fn rename_search_matches_the_album_naming_icon() {
        let connection = fixture();
        // Every fixture album sits in an artist folder, so all three show the rename
        // icon. b1 is named after its tags; b2 lacks a Title tag, so it is unchecked
        // and has no rename icon.
        connection
            .execute_batch(
                r#"INSERT INTO albums VALUES
                     ('b1', 'Homework', 'Daft Punk', 'House', 1997, 1, 0, 0.0, 0, 300, NULL, NULL, 1997, NULL),
                     ('b2', 'Untitled', 'Daft Punk', 'House', 1997, 1, 0, 0.0, 0, 300, NULL, NULL, 1997, NULL);
                   INSERT INTO tracks VALUES
                     (20, 1, 'b1', 'Revolution 909', 'Daft Punk', 'Daft Punk', 'Homework', 'House', NULL, NULL, '', NULL, 1997, 300, 'H:\Music\Daft Punk - Homework (1997)', '01 - Daft Punk - Revolution 909.mp3', NULL, 1, 1997),
                     (21, 1, 'b2', NULL, 'Daft Punk', 'Daft Punk', 'Untitled', 'House', NULL, NULL, '', NULL, 1997, 300, 'H:\Music\Untitled', 'x.mp3', NULL, 1, 1997);
                   DELETE FROM track_search_fts;
                   INSERT INTO track_search_fts
                   SELECT id, album_id, title, display_artist, album, album_artist_display,
                          canonical_genre, publisher, file_path, filename FROM tracks;"#,
            )
            .unwrap();
        let album_ids = |search: &str| {
            let mut ids = album_page_from_connection(
                &connection,
                AlbumPageRequest {
                    search: Some(search.to_owned()),
                    ..AlbumPageRequest::default()
                },
            )
            .unwrap_or_else(|error| panic!("{search}: {error}"))
            .items
            .into_iter()
            .map(|album| album.id)
            .collect::<Vec<_>>();
            ids.sort();
            ids
        };

        assert_eq!(album_ids("rename:yes"), ["a1", "a2", "a3"]);
        assert_eq!(album_ids("rename:YES"), ["a1", "a2", "a3"]);
        assert_eq!(album_ids("rename:no"), ["b1", "b2"]);
        assert_eq!(album_ids("NOT rename:yes"), ["b1", "b2"]);
        assert_eq!(album_ids("rename:yes AND aartist:\"daft punk\""), ["a3"]);
        // The search and the card's icon agree for every album.
        for album in album_page_from_connection(&connection, AlbumPageRequest::default())
            .unwrap()
            .items
        {
            let icon = matches!(
                album.naming,
                Some(crate::library_naming::AlbumNamingCheck::Misnamed { .. })
            );
            assert_eq!(
                album_ids("rename:yes").contains(&album.id),
                icon,
                "{}",
                album.id
            );
        }
        assert!(
            album_page_from_connection(
                &connection,
                AlbumPageRequest {
                    search: Some("rename:maybe".to_owned()),
                    ..AlbumPageRequest::default()
                },
            )
            .is_err()
        );

        // On Songs, rename: matches the tracks of those albums.
        let song_titles = |search: &str| {
            let mut titles = track_page_from_connection(
                &connection,
                TrackPageRequest {
                    search: Some(search.to_owned()),
                    ..TrackPageRequest::default()
                },
                None,
            )
            .unwrap_or_else(|error| panic!("{search}: {error}"))
            .items
            .into_iter()
            .map(|track| track.title)
            .collect::<Vec<_>>();
            titles.sort();
            titles
        };
        assert_eq!(
            song_titles("rename:no AND aartist:\"daft punk\""),
            ["Revolution 909", "Untitled"]
        );
        assert_eq!(
            song_titles("rename:yes AND aartist:\"daft punk\""),
            ["Digital Love"]
        );
    }

    #[test]
    fn disc_search_matches_the_cached_disc_total_tag() {
        let connection = fixture();
        crate::disc_totals::prepare_search(&connection, None).unwrap();
        // a1 has a three-disc track and a blank one, a2 an explicit 0. a3 has not
        // been read yet, so no disc: term matches it.
        connection
            .execute_batch(
                r#"INSERT INTO temp.aurora_disc_totals VALUES
                     ('H:\Music\Sigur Rós', '01.mp3', 3),
                     ('H:\Music\Sigur Rós', '02.mp3', NULL),
                     ('H:\Music\Sigur Rós', '03.mp3', 0);"#,
            )
            .unwrap();
        let album_ids = |search: &str| {
            let mut ids = album_page_from_connection(
                &connection,
                AlbumPageRequest {
                    search: Some(search.to_owned()),
                    ..AlbumPageRequest::default()
                },
            )
            .unwrap_or_else(|error| panic!("{search}: {error}"))
            .items
            .into_iter()
            .map(|album| album.id)
            .collect::<Vec<_>>();
            ids.sort();
            ids
        };
        assert_eq!(album_ids("disc:3"), ["a1"]);
        assert_eq!(album_ids("disc:0"), ["a2"]);
        assert_eq!(album_ids("disc:none"), ["a1"]);
        assert_eq!(album_ids("disc:NONE"), ["a1"]);
        assert_eq!(album_ids("disc:0..3"), ["a1", "a2"]);
        assert_eq!(album_ids("disc:2"), Vec::<String>::new());
        assert_eq!(album_ids("NOT disc:3"), ["a2", "a3"]);
        assert_eq!(album_ids("disc:3 AND genre:house"), Vec::<String>::new());

        let song_titles = |search: &str| {
            let mut titles = track_page_from_connection(
                &connection,
                TrackPageRequest {
                    search: Some(search.to_owned()),
                    ..TrackPageRequest::default()
                },
                None,
            )
            .unwrap_or_else(|error| panic!("{search}: {error}"))
            .items
            .into_iter()
            .map(|track| track.title)
            .collect::<Vec<_>>();
            titles.sort();
            titles
        };
        assert_eq!(song_titles("disc:3"), ["Sæglópur"]);
        assert_eq!(song_titles("disc:none"), ["Hoppípolla"]);
        assert_eq!(song_titles("disc:0"), ["Svefn-g-englar"]);

        for invalid in ["disc:many", "disc:1.5", "disc:4..2"] {
            assert!(
                album_page_from_connection(
                    &connection,
                    AlbumPageRequest {
                        search: Some(invalid.to_owned()),
                        ..AlbumPageRequest::default()
                    },
                )
                .is_err(),
                "{invalid}"
            );
        }
    }

    #[test]
    fn album_metric_search_filters_tracks_albums_and_artists() {
        let connection = fixture();

        let tracks = track_page_from_connection(
            &connection,
            TrackPageRequest {
                search: Some("cr=..50".to_owned()),
                ..TrackPageRequest::default()
            },
            None,
        )
        .expect("track completeness up-to search");
        assert_eq!(tracks.items.len(), 3);
        assert!(tracks.items.iter().all(|track| track.artist == "Sigur Rós"));

        let zero_to_fifty = track_page_from_connection(
            &connection,
            TrackPageRequest {
                search: Some("cr:0..50".to_owned()),
                ..TrackPageRequest::default()
            },
            None,
        )
        .expect("track completeness 0..50 search");
        assert_eq!(zero_to_fifty.items.len(), 3);

        let exact_fifty = album_page_from_connection(
            &connection,
            AlbumPageRequest {
                search: Some("cr:50".to_owned()),
                ..AlbumPageRequest::default()
            },
        )
        .expect("exact 50% album completeness search");
        assert_eq!(
            exact_fifty
                .items
                .iter()
                .map(|album| album.id.as_str())
                .collect::<Vec<_>>(),
            ["a1"]
        );

        let exact_hundred = album_page_from_connection(
            &connection,
            AlbumPageRequest {
                search: Some("cr:100".to_owned()),
                ..AlbumPageRequest::default()
            },
        )
        .expect("exact 100% album completeness search");
        assert!(!exact_hundred.items.is_empty());
        assert!(
            exact_hundred
                .items
                .iter()
                .all(|album| album.rated_tracks == album.total_tracks)
        );

        let albums = album_page_from_connection(
            &connection,
            AlbumPageRequest {
                search: Some("cr:50..80,love:1..3".to_owned()),
                ..AlbumPageRequest::default()
            },
        )
        .expect("album completeness and Love search");
        assert_eq!(albums.items.len(), 1);
        assert_eq!(albums.items[0].id, "a1");

        let artists = artist_page_from_connection(
            &connection,
            ArtistPageRequest {
                search: Some("love=1".to_owned()),
                ..ArtistPageRequest::default()
            },
        )
        .expect("artist album Love search");
        assert_eq!(artists.items.len(), 2);

        let without_love = album_page_from_connection(
            &connection,
            AlbumPageRequest {
                search: Some("love=0".to_owned()),
                ..AlbumPageRequest::default()
            },
        )
        .expect("album without Love search");
        assert_eq!(without_love.items.len(), 1);
        assert_eq!(without_love.items[0].id, "a2");

        let multiple_loves = album_page_from_connection(
            &connection,
            AlbumPageRequest {
                search: Some("love:2..".to_owned()),
                ..AlbumPageRequest::default()
            },
        )
        .expect("album loved-track count search");
        assert!(multiple_loves.items.is_empty());
    }

    #[test]
    fn verified_bonus_deletions_survive_restart_offline_and_state_replacement() {
        let connection = fixture();
        connection
            .execute("ALTER TABLE albums ADD COLUMN album_rating REAL", [])
            .unwrap();
        let root = tempfile::tempdir().unwrap();
        let music = root.path().join("Kiss");
        std::fs::create_dir(&music).unwrap();
        let folder = music.to_string_lossy().into_owned();
        connection
            .execute_batch(
                "DELETE FROM tracks WHERE album_id='a1';
          UPDATE albums SET total_tracks=16, rated_tracks=12, total_seconds=1600 WHERE id='a1';",
            )
            .unwrap();
        for number in 1..=16 {
            let filename = format!("{number:02}.mp3");
            connection.execute("INSERT INTO tracks(id, import_run_id, album_id, title, album_artist_display, album, canonical_genre, love, normalized_rating, time_seconds, file_path, filename, track_number)
              VALUES (?1, 1, 'a1', ?2, 'Sigur Rós', 'Takk...', 'Post-rock', 'L', ?3, 100, ?4, ?2, ?5)",
              rusqlite::params![100+number, filename, if number <= 12 { Some(100) } else { None }, folder, number]).unwrap();
            if number <= 12 {
                std::fs::write(music.join(&filename), []).unwrap();
            }
        }
        connection
            .execute_batch(
                "DELETE FROM track_search_fts;
                 INSERT INTO track_search_fts
                 SELECT id, album_id, title, display_artist, album, album_artist_display,
                        canonical_genre, publisher, file_path, filename FROM tracks;",
            )
            .unwrap();
        connection
            .execute_batch("DETACH DATABASE aurora_state")
            .unwrap();
        let state_path = root.path().join("state.sqlite3");
        let store = StateStore::new(state_path.clone()).unwrap();
        store
            .queue_library_file_syncs(&[
                (folder.clone(), "13.mp3".into()),
                (folder.clone(), "14.mp3".into()),
                (folder.clone(), "15.mp3".into()),
                (folder.clone(), "16.mp3".into()),
            ])
            .unwrap();
        attach_aurora_state(&connection, &store).unwrap();
        assert_eq!(
            local_album_detail_from_connection(&connection, "a1", &store)
                .unwrap()
                .tracks
                .len(),
            12
        );
        let request = AlbumPageRequest {
            search: Some("love=1 AND cr=..99 NOT genre:scores OR soundtrack".into()),
            ..Default::default()
        };
        assert!(
            !album_page_from_connection(&connection, request.clone())
                .unwrap()
                .items
                .iter()
                .any(|a| a.id == "a1")
        );
        assert_eq!(
            connection
                .query_row("SELECT COUNT(*) FROM tracks WHERE album_id='a1'", [], |r| r
                    .get::<_, i64>(0))
                .unwrap(),
            16,
            "catalog remains untouched"
        );

        let first = track_page_from_connection(
            &connection,
            TrackPageRequest {
                search: Some("album:\"Takk...\"".into()),
                page_size: Some(10),
                ..Default::default()
            },
            None,
        )
        .unwrap();
        assert_eq!(first.total_count, 12);
        assert_eq!(first.items.len(), 10);
        let second = track_page_from_connection(
            &connection,
            TrackPageRequest {
                search: Some("album:\"Takk...\"".into()),
                page_size: Some(10),
                cursor: first.next_cursor,
                ..Default::default()
            },
            None,
        )
        .unwrap();
        assert_eq!(second.items.len(), 2);
        assert!(second.next_cursor.is_none());

        // Reopen the store, replace its sync queue, and make the share unavailable.
        drop(store);
        let store = StateStore::new(state_path).unwrap();
        store
            .open()
            .unwrap()
            .execute("DELETE FROM pending_library_folder_sync", [])
            .unwrap();
        std::fs::rename(&music, root.path().join("offline")).unwrap();
        connection
            .execute_batch("DETACH DATABASE aurora_state")
            .unwrap();
        crate::catalog::attach_local_aurora_state(&connection, &store).unwrap();
        let restarted = local_album_detail_from_connection(&connection, "a1", &store).unwrap();
        assert_eq!(restarted.tracks.len(), 12);
        assert_eq!(restarted.album.rated_tracks, 12);
        assert_eq!(restarted.album.total_tracks, 12);
        assert!(
            !album_page_from_connection(&connection, request.clone())
                .unwrap()
                .items
                .iter()
                .any(|a| a.id == "a1")
        );
        store
            .queue_library_file_syncs(&[(folder.clone(), "13.mp3".into())])
            .unwrap();
        crate::file_observations::refresh(&connection, &store, Some("a1")).unwrap();
        assert_eq!(
            local_album_detail_from_connection(&connection, "a1", &store)
                .unwrap()
                .tracks
                .len(),
            12,
            "offline refresh retains evidence"
        );

        store
            .open()
            .unwrap()
            .execute("DELETE FROM pending_library_folder_sync", [])
            .unwrap();
        std::fs::rename(root.path().join("offline"), &music).unwrap();
        std::fs::write(music.join("13.mp3"), []).unwrap();
        crate::file_observations::refresh(&connection, &store, Some("a1")).unwrap();
        assert_eq!(
            local_album_detail_from_connection(&connection, "a1", &store)
                .unwrap()
                .tracks
                .len(),
            13,
            "restored files clear their deletion"
        );
        connection
            .execute(
                "UPDATE tracks SET import_run_id=2 WHERE filename='14.mp3'",
                [],
            )
            .unwrap();
        assert_eq!(
            local_album_detail_from_connection(&connection, "a1", &store)
                .unwrap()
                .tracks
                .len(),
            14,
            "a new catalog import invalidates old observations"
        );
    }

    #[test]
    fn verified_genres_survive_an_offline_restart() {
        use id3::TagLike;
        let connection = fixture();
        let root = tempfile::tempdir().unwrap();
        let music = root.path().join("music");
        std::fs::create_dir(&music).unwrap();
        let folder = music.to_string_lossy().into_owned();
        for filename in ["01.mp3", "02.mp3"] {
            let path = music.join(filename);
            std::fs::write(&path, []).unwrap();
            let mut tag = id3::Tag::new();
            tag.set_genre("Soundtrack");
            tag.write_to_path(path, id3::Version::Id3v24).unwrap();
        }
        connection
            .execute(
                "UPDATE tracks SET file_path=?1 WHERE album_id='a1'",
                [&folder],
            )
            .unwrap();
        connection
            .execute_batch("DETACH DATABASE aurora_state")
            .unwrap();
        let state_path = root.path().join("state.sqlite3");
        let store = StateStore::new(state_path.clone()).unwrap();
        store
            .queue_library_file_syncs(&[
                (folder.clone(), "01.mp3".into()),
                (folder, "02.mp3".into()),
            ])
            .unwrap();
        attach_aurora_state(&connection, &store).unwrap();
        let request = AlbumPageRequest {
            search: Some("love=1 AND cr=..99 NOT genre:scores OR soundtrack".into()),
            ..Default::default()
        };
        assert!(
            !album_page_from_connection(&connection, request.clone())
                .unwrap()
                .items
                .iter()
                .any(|a| a.id == "a1")
        );
        drop(store);
        std::fs::rename(music, root.path().join("offline")).unwrap();
        connection
            .execute_batch("DETACH DATABASE aurora_state")
            .unwrap();
        let store = StateStore::new(state_path).unwrap();
        crate::catalog::attach_local_aurora_state(&connection, &store).unwrap();
        assert!(
            !album_page_from_connection(&connection, request)
                .unwrap()
                .items
                .iter()
                .any(|a| a.id == "a1")
        );
        let tracks = track_page_from_connection(
            &connection,
            TrackPageRequest {
                search: Some("genre:soundtrack".into()),
                ..Default::default()
            },
            None,
        )
        .unwrap();
        assert_eq!(tracks.items.len(), 2);
    }

    #[test]
    #[ignore = "reads pending files from AURORA_PROFILE and writes a disposable correction cache to AURORA_OBSERVATIONS_OUTPUT"]
    fn export_verified_profile_observations() {
        let profile = std::path::PathBuf::from(
            std::env::var_os("AURORA_PROFILE").expect("profile directory"),
        );
        let output = std::path::PathBuf::from(
            std::env::var_os("AURORA_OBSERVATIONS_OUTPUT").expect("output cache path"),
        );
        crate::connections::initialize(&profile).unwrap();
        let directory = tempfile::tempdir().unwrap();
        let state_path = directory.path().join("state.sqlite3");
        let source = Connection::open_with_flags(
            profile.join("aurora-state.sqlite3"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .unwrap();
        source
            .execute("VACUUM INTO ?1", [state_path.to_string_lossy().as_ref()])
            .unwrap();
        let store = StateStore::new(state_path).unwrap();
        let connection = open_catalog(&default_catalog_path().unwrap()).unwrap();
        attach_aurora_state(&connection, &store).unwrap();
        let started = std::time::Instant::now();
        let local = load_album_page(
            AlbumPageRequest {
                search: Some("love=1 AND cr=..99 NOT genre:scores OR soundtrack".into()),
                ..Default::default()
            },
            &store,
            true,
        )
        .unwrap();
        eprintln!(
            "Local corrected search {:?}: {} matches",
            started.elapsed(),
            local.total_count
        );
        let kiss = load_local_album_detail("mb:-4652150120059075938".into(), &store).unwrap();
        eprintln!(
            "Kiss: {} tracks, {} rated",
            kiss.tracks.len(),
            kiss.album.rated_tracks
        );
        assert_eq!(kiss.tracks.len(), 12);
        assert_eq!(kiss.album.rated_tracks, 12);
        assert!(!local.items.iter().any(|a| a.id == kiss.album.id));
        std::fs::copy(crate::file_observations::cache_path(&store), output).unwrap();
    }

    #[test]
    fn local_search_preserves_saved_completeness_without_probing_pending_files() {
        use crate::tag_model::{LoveState, TagValues};
        let connection = fixture();
        let directory = tempfile::tempdir().unwrap();
        let folder = directory.path().to_string_lossy().into_owned();
        connection
            .execute(
                "UPDATE tracks SET file_path = ?1 WHERE album_id = 'a1'",
                [&folder],
            )
            .unwrap();
        connection
            .execute_batch("DETACH DATABASE aurora_state")
            .unwrap();
        let store = StateStore::new(directory.path().join("state.sqlite3")).unwrap();
        store
            .queue_library_file_syncs(&[(folder.clone(), "02.mp3".into())])
            .unwrap();
        store
            .upsert_overlay(
                &crate::catalog::normalize_track_key(&folder, "02.mp3"),
                &folder,
                "02.mp3",
                &TagValues {
                    rating: None,
                    love_state: LoveState::Neutral,
                    release_year: Some(2005),
                },
                &TagValues {
                    rating: Some(5.0),
                    love_state: LoveState::Neutral,
                    release_year: Some(2005),
                },
                1,
                None,
            )
            .unwrap();
        // A local search must not invoke even the file-existence SQL function.
        connection
            .create_scalar_function(
                "aurora_file_missing",
                2,
                rusqlite::functions::FunctionFlags::SQLITE_UTF8,
                |_| -> rusqlite::Result<i64> { Err(rusqlite::Error::InvalidQuery) },
            )
            .unwrap();
        connection.pragma_update(None, "query_only", true).unwrap();
        prepare_search_state(&connection, &store, true).unwrap();
        assert!(
            connection
                .pragma_query_value(None, "query_only", |r| r.get::<_, bool>(0))
                .unwrap()
        );
        let complete = album_page_from_connection(
            &connection,
            AlbumPageRequest {
                search: Some("cr:100..100".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(complete.items.iter().any(|album| album.id == "a1"));
        let query = "love=1 AND cr=..99 NOT genre:scores OR soundtrack";
        let albums = album_page_from_connection(
            &connection,
            AlbumPageRequest {
                search: Some(query.into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(
            !albums.items.iter().any(|album| album.id == "a1"),
            "saved ratings already exclude the completed album"
        );
        track_page_from_connection(
            &connection,
            TrackPageRequest {
                search: Some(query.into()),
                ..Default::default()
            },
            None,
        )
        .unwrap();
        artist_page_from_connection(
            &connection,
            ArtistPageRequest {
                search: Some(query.into()),
                ..Default::default()
            },
        )
        .unwrap();
    }

    #[test]
    fn saved_search_reconciles_pending_genres_after_local_results() {
        use id3::TagLike;
        let connection = fixture();
        let directory = tempfile::tempdir().unwrap();
        let folder = directory.path().to_string_lossy().into_owned();
        let mut tag = id3::Tag::new();
        tag.set_genre("Soundtrack");
        for filename in ["01.mp3", "02.mp3"] {
            let path = directory.path().join(filename);
            std::fs::write(&path, []).unwrap();
            tag.write_to_path(path, id3::Version::Id3v24).unwrap();
        }
        connection
            .execute(
                "UPDATE tracks SET file_path = ?1 WHERE album_id = 'a1'",
                [&folder],
            )
            .unwrap();
        connection
            .execute_batch("DETACH DATABASE aurora_state")
            .unwrap();
        let store = StateStore::new(directory.path().join("state.sqlite3")).unwrap();
        store
            .queue_library_file_syncs(&[
                (folder.clone(), "01.mp3".into()),
                (folder, "02.mp3".into()),
            ])
            .unwrap();
        let request = AlbumPageRequest {
            search: Some("love=1 AND cr=..99 NOT genre:scores OR soundtrack".into()),
            ..Default::default()
        };
        prepare_search_state(&connection, &store, true).unwrap();
        let local = album_page_from_connection(&connection, request.clone()).unwrap();
        assert!(local.items.iter().any(|album| album.id == "a1"));
        refresh_live_album_rating_projection(&connection).unwrap();
        crate::live_genres::prepare(&connection).unwrap();
        let live = album_page_from_connection(&connection, request).unwrap();
        assert!(!live.items.iter().any(|album| album.id == "a1"));
        assert!(live.total_count < local.total_count);
    }

    #[test]
    #[ignore = "reads the local catalog to measure the saved search; uses disposable Aurora state"]
    fn local_saved_search_latency() {
        let directory = tempfile::tempdir().unwrap();
        let store = StateStore::new(directory.path().join("state.sqlite3")).unwrap();
        let started = std::time::Instant::now();
        let page = load_album_page(
            AlbumPageRequest {
                search: Some("love=1 AND cr=..99 NOT genre:scores OR soundtrack".into()),
                page_size: Some(50),
                ..Default::default()
            },
            &store,
            true,
        )
        .unwrap();
        eprintln!(
            "Local saved search: {:?}, {} albums, {} matches",
            started.elapsed(),
            page.items.len(),
            page.total_count
        );
        for album in &page.items {
            eprintln!(
                "Saved search match: {} / {} / loved={}",
                album.artist, album.title, album.loved_tracks
            );
            assert!(album.loved_tracks > 0);
        }
    }

    #[test]
    fn completeness_search_uses_pending_rating_and_deletion_projections() {
        let connection = fixture();
        let directory = tempfile::TempDir::new().expect("temporary live-completeness album");
        let directory_text = directory.path().to_string_lossy().into_owned();
        std::fs::write(directory.path().join("01.mp3"), b"present").expect("present fixture track");
        connection
            .execute(
                "UPDATE tracks SET file_path = ?1 WHERE album_id = 'a1'",
                [&directory_text],
            )
            .expect("move fixture album into temporary directory");
        connection
            .execute(
                r#"
                INSERT INTO aurora_state.tag_overlays(
                  track_key, directory, filename, rating, love_state, release_year,
                  catalog_rating, catalog_love_state, catalog_release_year,
                  catalog_import_run_id, last_operation_id, updated_at_ms
                ) VALUES ('pending-rating', ?1, '02.mp3', 5.0, 'neutral', 2005,
                          NULL, 'neutral', 2005, 1, 1, 1)
                "#,
                [&directory_text],
            )
            .expect("pending rating overlay");
        refresh_live_album_rating_projection(&connection).expect("refresh rating projection");

        let overlaid = album_page_from_connection(
            &connection,
            AlbumPageRequest {
                search: Some("cr:100..100".to_owned()),
                ..AlbumPageRequest::default()
            },
        )
        .expect("live overlaid completeness search");
        let overlaid_album = overlaid
            .items
            .iter()
            .find(|album| album.id == "a1")
            .expect("rating overlay completes album");
        assert_eq!(overlaid_album.rated_tracks, 2);
        assert_eq!(overlaid_album.total_tracks, 2);
        let overlaid_tracks = track_page_from_connection(
            &connection,
            TrackPageRequest {
                search: Some("cr:100..100".to_owned()),
                ..TrackPageRequest::default()
            },
            None,
        )
        .expect("live overlaid track search");
        assert!(
            overlaid_tracks
                .items
                .iter()
                .any(|track| track.album == "Takk...")
        );
        let overlaid_artists = artist_page_from_connection(
            &connection,
            ArtistPageRequest {
                search: Some("cr:100..100".to_owned()),
                ..ArtistPageRequest::default()
            },
        )
        .expect("live overlaid artist search");
        assert!(
            overlaid_artists
                .items
                .iter()
                .any(|artist| artist.name == "Sigur Rós")
        );

        connection
            .execute("DELETE FROM aurora_state.tag_overlays", [])
            .expect("remove rating overlay");
        connection
            .execute(
                "INSERT INTO aurora_state.pending_library_folder_sync(directory, filename, updated_at_ms) VALUES (?1, '02.mp3', 1)",
                [&directory_text],
            )
            .expect("pending deleted track");
        refresh_live_album_rating_projection(&connection).expect("refresh deletion projection");

        let after_deletion = album_page_from_connection(
            &connection,
            AlbumPageRequest {
                search: Some("cr:100..100".to_owned()),
                ..AlbumPageRequest::default()
            },
        )
        .expect("live pending-deletion completeness search");
        let projected_album = after_deletion
            .items
            .iter()
            .find(|album| album.id == "a1")
            .expect("pending deletion completes album");
        assert_eq!(projected_album.rated_tracks, 1);
        assert_eq!(projected_album.total_tracks, 1);
    }

    #[test]
    #[ignore = "reads the user's live Aurora state and Music Library catalog"]
    fn live_completeness_search_excludes_the_reported_fully_rated_albums() {
        let state_path = std::path::PathBuf::from(
            std::env::var_os("APPDATA").expect("Windows APPDATA for live Aurora state"),
        )
        .join("com.soundtrackgeek.aurora")
        .join("aurora-state.sqlite3");
        let store = StateStore::new(state_path).expect("live Aurora state");
        let connection = open_catalog(&default_catalog_path().expect("live catalog path"))
            .expect("live Music Library catalog");
        let projection_started = std::time::Instant::now();
        attach_aurora_state(&connection, &store).expect("live album projection");
        eprintln!(
            "live album projection prepared in {:?}",
            projection_started.elapsed()
        );
        for (artist, album) in [("Chicago", "Chicago 18"), ("Disturbed", "The Sickness")] {
            let query_started = std::time::Instant::now();
            let incomplete = album_page_from_connection(
                &connection,
                AlbumPageRequest {
                    search: Some(format!(
                        "aartist:\"{artist}\" AND album:\"{album}\" AND cr:80..99"
                    )),
                    ..AlbumPageRequest::default()
                },
            )
            .expect("live incomplete search");
            eprintln!(
                "live incomplete query finished in {:?}",
                query_started.elapsed()
            );
            assert_eq!(incomplete.total_count, 0, "{artist} - {album}");

            let query_started = std::time::Instant::now();
            let complete = album_page_from_connection(
                &connection,
                AlbumPageRequest {
                    search: Some(format!(
                        "aartist:\"{artist}\" AND album:\"{album}\" AND cr:100..100"
                    )),
                    ..AlbumPageRequest::default()
                },
            )
            .expect("live complete search");
            eprintln!(
                "live complete query finished in {:?}",
                query_started.elapsed()
            );
            assert_eq!(complete.total_count, 1, "{artist} - {album}");
            assert_eq!(
                complete.items[0].rated_tracks,
                complete.items[0].total_tracks
            );
        }
    }

    #[test]
    fn track_search_supports_or_not_negative_prefix_and_exact_values() {
        let connection = fixture();
        let boolean = track_page_from_connection(
            &connection,
            TrackPageRequest {
                search: Some("genre:post rock OR house NOT aartist:daft punk".to_owned()),
                ..TrackPageRequest::default()
            },
            None,
        )
        .expect("boolean track search");
        assert_eq!(boolean.items.len(), 3);
        assert!(
            boolean
                .items
                .iter()
                .all(|track| track.artist == "Sigur Rós")
        );

        let boolean_albums = album_page_from_connection(
            &connection,
            AlbumPageRequest {
                search: Some("genre:post rock OR house NOT aartist:daft punk".to_owned()),
                ..AlbumPageRequest::default()
            },
        )
        .expect("boolean album search");
        assert_eq!(boolean_albums.items.len(), 2);
        assert!(
            boolean_albums
                .items
                .iter()
                .all(|album| album.artist == "Sigur Rós")
        );

        let boolean_artists = artist_page_from_connection(
            &connection,
            ArtistPageRequest {
                search: Some("genre:post rock OR house NOT aartist:daft punk".to_owned()),
                ..ArtistPageRequest::default()
            },
        )
        .expect("boolean artist search");
        assert_eq!(boolean_artists.items.len(), 1);
        assert_eq!(boolean_artists.items[0].name, "Sigur Rós");

        let excluded = track_page_from_connection(
            &connection,
            TrackPageRequest {
                search: Some("genre:post rock,-aartist:sigur rós".to_owned()),
                ..TrackPageRequest::default()
            },
            None,
        )
        .expect("negative prefix search");
        assert!(excluded.items.is_empty());

        connection
            .execute_batch(
                r#"
                INSERT INTO albums VALUES
                  ('a4', 'Kiss', 'Kiss', 'Rock', 1974, 1, 0, 0.0, 0, 180, NULL, NULL, 1974, 'Casablanca'),
                  ('a5', 'Certain Things Are Likely', 'Kissing the Pink', 'Synth-pop', 1986, 1, 0, 0.0, 0, 210, NULL, NULL, 1986, 'Magnet'),
                  ('a6', 'Film Music', 'Composer', 'Drama', 2020, 1, 0, 0.0, 0, 180, NULL, NULL, 2020, 'Label'),
                  ('a7', 'Compilation', 'Various Artists', 'Soundtrack', 2020, 1, 0, 0.0, 0, 180, NULL, NULL, 2020, 'Label');
                INSERT INTO tracks VALUES
                  (11, 1, 'a4', 'Strutter', 'Kiss', 'Kiss', 'Kiss', 'Rock', 'Casablanca', NULL, '', NULL, 1974, 180, 'H:\Music\Kiss', '01.mp3', 1, 1, 1974),
                  (12, 1, 'a5', 'Certain Things Are Likely', 'Kissing the Pink', 'Kissing the Pink', 'Certain Things Are Likely', 'Synth-pop', 'Magnet', NULL, '', NULL, 1986, 210, 'H:\Music\Kissing the Pink', '01.mp3', 1, 1, 1986),
                  (13, 1, 'a6', 'Main Theme', 'Composer', 'Composer', 'Film Music', 'Drama', 'Label', NULL, '', NULL, 2020, 180, 'H:\Music\Composer', '01.mp3', 1, 1, 2020),
                  (14, 1, 'a7', 'Pop Song', 'Singer', 'Various Artists', 'Compilation', 'Soundtrack', 'Label', NULL, '', NULL, 2020, 180, 'H:\Music\Various', '01.mp3', 1, 1, 2020);
                INSERT INTO track_search_fts
                  SELECT id, album_id, title, display_artist, album, album_artist_display,
                         canonical_genre, publisher, file_path, filename FROM tracks WHERE id IN (11, 12, 13, 14);
                "#,
            )
            .expect("exact-search fixture rows");

        let prefix = track_page_from_connection(
            &connection,
            TrackPageRequest {
                search: Some("aartist:kiss".to_owned()),
                ..TrackPageRequest::default()
            },
            None,
        )
        .expect("prefix artist search");
        assert_eq!(prefix.items.len(), 2);

        let exact = track_page_from_connection(
            &connection,
            TrackPageRequest {
                search: Some("aartist:\"kiss\"".to_owned()),
                ..TrackPageRequest::default()
            },
            None,
        )
        .expect("exact artist search");
        assert_eq!(exact.items.len(), 1);
        assert_eq!(exact.items[0].artist, "Kiss");

        let scores = track_page_from_connection(
            &connection,
            TrackPageRequest {
                search: Some("genre:scores".to_owned()),
                ..TrackPageRequest::default()
            },
            None,
        )
        .expect("scores genre search");
        assert_eq!(scores.items.len(), 1);
        assert_eq!(scores.items[0].genre.as_deref(), Some("Drama"));
    }

    #[test]
    fn fts_album_artist_and_album_detail_queries_are_bounded() {
        let connection = fixture();
        let albums = album_page_from_connection(
            &connection,
            AlbumPageRequest {
                search: Some("Takk".to_owned()),
                ..AlbumPageRequest::default()
            },
        )
        .expect("album search");
        assert_eq!(albums.items.len(), 1);
        assert_eq!(albums.items[0].id, "a1");

        let four_and_a_half = album_page_from_connection(
            &connection,
            AlbumPageRequest {
                rating: Some(4.5),
                ..AlbumPageRequest::default()
            },
        )
        .expect("album rating band");
        assert_eq!(four_and_a_half.items.len(), 1);
        assert_eq!(four_and_a_half.items[0].id, "a1");

        let unrated = album_page_from_connection(
            &connection,
            AlbumPageRequest {
                unrated: true,
                ..AlbumPageRequest::default()
            },
        )
        .expect("unrated albums");
        assert_eq!(unrated.items.len(), 1);
        assert_eq!(unrated.items[0].id, "a2");

        let artists = artist_page_from_connection(
            &connection,
            ArtistPageRequest {
                page_size: Some(1),
                sort: Some(ArtistSort::TrackCountDesc),
                ..ArtistPageRequest::default()
            },
        )
        .expect("artist page");
        assert_eq!(artists.items[0].name, "Sigur Rós");
        assert!(artists.next_cursor.is_some());
        assert_eq!(artists.total_count, 2);

        let detail = album_detail_from_connection(&connection, "a1", None).expect("album detail");
        assert_eq!(detail.album.formats, vec!["MP3"]);
        assert_eq!(detail.album.avg_bitrate_kbps, Some(320.0));
        assert_eq!(detail.tracks.len(), 2);
        assert_eq!(detail.tracks[0].title, "Sæglópur");
        assert_eq!(detail.tracks[0].display_artist.as_deref(), Some("Jónsi"));
        assert!(!detail.tracks_truncated);
    }

    #[test]
    fn local_album_returns_saved_edits_before_pending_file_reconciliation() {
        use crate::tag_model::{LoveState, TagValues};
        use id3::TagLike;

        let connection = fixture();
        connection
            .execute("ALTER TABLE albums ADD COLUMN album_rating REAL", [])
            .unwrap();
        let directory = tempfile::tempdir().unwrap();
        let folder = directory.path().to_string_lossy().into_owned();
        let mut tag = id3::Tag::new();
        tag.set_genre("Soundtrack");
        let path = directory.path().join("01.mp3");
        std::fs::write(&path, []).unwrap();
        tag.write_to_path(&path, id3::Version::Id3v24).unwrap();
        connection
            .execute(
                "UPDATE tracks SET file_path = ?1 WHERE album_id = 'a1'",
                [&folder],
            )
            .unwrap();
        let store = StateStore::new(directory.path().join("state.sqlite3")).unwrap();
        store
            .queue_library_file_syncs(&[
                (folder.clone(), "01.mp3".into()),
                (folder.clone(), "02.mp3".into()),
            ])
            .unwrap();
        let key = crate::catalog::normalize_track_key(&folder, "01.mp3");
        store
            .upsert_overlay(
                &key,
                &folder,
                "01.mp3",
                &TagValues {
                    rating: Some(5.0),
                    love_state: LoveState::Loved,
                    release_year: Some(2005),
                },
                &TagValues {
                    rating: Some(4.0),
                    love_state: LoveState::Neutral,
                    release_year: Some(2006),
                },
                1,
                None,
            )
            .unwrap();

        connection.execute_batch("DETACH DATABASE aurora_state; DROP TABLE temp.aurora_live_track_genres; DROP TABLE temp.aurora_live_album_genres;").unwrap();
        connection.pragma_update(None, "query_only", true).unwrap();
        let local = local_album_detail_from_connection(&connection, "a1", &store).unwrap();
        assert!(
            connection
                .pragma_query_value(None, "query_only", |row| row.get::<_, bool>(0))
                .unwrap()
        );
        assert_eq!(
            local.tracks.len(),
            2,
            "local reads do not probe pending missing files"
        );
        assert_eq!(local.tracks[0].genre.as_deref(), Some("Post-rock"));
        assert_eq!(local.tracks[0].rating, Some(4.0));
        assert_eq!(local.tracks[0].release_year, Some(2006));
        assert!(!local.tracks[0].loved);
        assert_eq!(local.album.rated_tracks, 1);
        assert_eq!(local.album.loved_tracks, 0);

        let refreshed = album_detail_from_connection(&connection, "a1", Some(&store)).unwrap();
        assert_eq!(
            refreshed.tracks.len(),
            1,
            "background refresh still reconciles deletion"
        );
        assert_eq!(refreshed.tracks[0].genre.as_deref(), Some("Soundtrack"));
        assert_eq!(refreshed.tracks[0].rating, Some(4.0));
    }

    #[test]
    fn album_genre_preparation_excludes_other_pending_albums() {
        use id3::TagLike;
        let connection = fixture();
        let directory = tempfile::tempdir().unwrap();
        let folder = directory.path().to_string_lossy().into_owned();
        let mut tag = id3::Tag::new();
        tag.set_genre("Soundtrack");
        for filename in ["01.mp3", "02.mp3", "03.mp3"] {
            let path = directory.path().join(filename);
            std::fs::write(&path, []).unwrap();
            tag.write_to_path(&path, id3::Version::Id3v24).unwrap();
        }
        connection
            .execute(
                "UPDATE tracks SET file_path = ?1 WHERE album_id IN ('a1', 'a2')",
                [&folder],
            )
            .unwrap();
        connection.execute("INSERT INTO aurora_state.pending_library_folder_sync(directory, updated_at_ms) VALUES (?1, 1)", [&folder]).unwrap();
        crate::live_genres::prepare_album(&connection, "a1").unwrap();
        let selected = album_detail_from_connection(&connection, "a1", None).unwrap();
        let other = album_detail_from_connection(&connection, "a2", None).unwrap();
        assert_eq!(selected.album.genre.as_deref(), Some("Soundtrack"));
        assert_eq!(other.album.genre.as_deref(), Some("Post-rock"));
    }

    #[test]
    fn deleted_affinity_does_not_return_after_an_unrelated_album_refresh() {
        let connection = fixture();
        let directory = tempfile::TempDir::new().unwrap();
        let path = directory.path().to_string_lossy().into_owned();
        std::fs::write(directory.path().join("02.mp3"), b"remaining").unwrap();
        connection
            .execute(
                "UPDATE tracks SET file_path=?1 WHERE album_id='a1'",
                [&path],
            )
            .unwrap();
        connection.execute("INSERT INTO aurora_state.pending_library_folder_sync(directory, filename, updated_at_ms) VALUES (?1, '01.mp3', 1)", [&path]).unwrap();
        for refresh in 0..3 {
            if refresh == 1 {
                connection
                    .execute(
                        "UPDATE albums SET publisher='Updated tag' WHERE id='a3'",
                        [],
                    )
                    .unwrap();
            }
            refresh_live_album_rating_projection(&connection).unwrap();
            let page =
                album_page_from_connection(&connection, AlbumPageRequest::default()).unwrap();
            let album = page.items.iter().find(|album| album.id == "a1").unwrap();
            assert_eq!(album.total_tracks, 1);
            assert_eq!(album.rated_tracks, 0);
            assert_eq!(album.loved_tracks, 0);
            assert_eq!(album.duration_seconds, 268);
            assert_eq!(album.rating, None);
            assert_eq!(album.album_score, None);
            let filtered = album_page_from_connection(
                &connection,
                AlbumPageRequest {
                    search: Some("love=1 AND cr=..99 NOT genre:scores OR soundtrack".into()),
                    ..AlbumPageRequest::default()
                },
            )
            .unwrap();
            assert!(!filtered.items.iter().any(|item| item.id == "a1"));
        }

        // The correction also survives a fresh local connection and a drained
        // sync queue while the catalog still contains the deleted track.
        connection
            .execute_batch("DETACH DATABASE aurora_state")
            .unwrap();
        let store = StateStore::new(directory.path().join("state.sqlite3")).unwrap();
        store
            .queue_library_file_syncs(&[(path, "01.mp3".into())])
            .unwrap();
        attach_aurora_state(&connection, &store).unwrap();
        connection.execute_batch("DELETE FROM aurora_state.pending_library_folder_sync; DETACH DATABASE aurora_state;").unwrap();
        crate::catalog::attach_local_aurora_state(&connection, &store).unwrap();
        let page = album_page_from_connection(&connection, AlbumPageRequest::default()).unwrap();
        let album = page.items.iter().find(|album| album.id == "a1").unwrap();
        assert_eq!(album.total_tracks, 1);
        assert_eq!(album.loved_tracks, 0);
        assert_eq!(album.duration_seconds, 268);
        assert_eq!(album.rating, None);
        assert_eq!(album.album_score, None);
    }

    #[test]
    fn album_detail_hides_a_missing_file_while_its_catalog_sync_is_pending() {
        let connection = fixture();
        connection
            .execute("ALTER TABLE albums ADD COLUMN album_rating REAL", [])
            .expect("rating detail fixture column");
        let album_directory = tempfile::TempDir::new().expect("temporary album");
        let directory = album_directory.path().to_string_lossy().into_owned();
        std::fs::write(album_directory.path().join("01.mp3"), b"fixture").expect("available track");
        connection
            .execute(
                "UPDATE tracks SET file_path = ?1 WHERE album_id = 'a1'",
                [&directory],
            )
            .expect("use temporary album paths");

        let state_path = album_directory.path().join("aurora-state.sqlite3");
        let store = StateStore::new(state_path).expect("state store");
        store
            .queue_library_file_syncs(&[(directory, "02.mp3".to_owned())])
            .expect("queue deleted file");

        let detail = album_detail_from_connection(&connection, "a1", Some(&store))
            .expect("album detail with pending deletion");

        assert_eq!(detail.tracks.len(), 1);
        assert_eq!(detail.tracks[0].title, "Sæglópur");
        assert_eq!(detail.album.total_tracks, 1);
        assert_eq!(detail.album.duration_seconds, 473);
    }

    #[test]
    fn album_detail_orders_a_track_without_a_disc_number_as_disc_one() {
        let connection = fixture();
        connection
            .execute("ALTER TABLE albums ADD COLUMN album_rating REAL", [])
            .expect("rating detail fixture column");
        for missing in ["NULL", "0"] {
            connection
                .execute(
                    &format!("UPDATE tracks SET disc_number = {missing} WHERE id = 8"),
                    [],
                )
                .expect("clear the second track's disc number");
            let detail =
                album_detail_from_connection(&connection, "a1", None).expect("album detail");
            let numbers = detail
                .tracks
                .iter()
                .map(|track| track.track_number)
                .collect::<Vec<_>>();
            assert_eq!(numbers, [Some(1), Some(2)], "disc number {missing}");
        }
    }

    #[test]
    fn column_sorts_page_through_every_track_once() {
        let connection = fixture();
        for sort in [
            TrackSort::GenreAsc,
            TrackSort::GenreDesc,
            TrackSort::PublisherAsc,
            TrackSort::PublisherDesc,
            TrackSort::DurationAsc,
            TrackSort::DurationDesc,
            TrackSort::PlaysAsc,
            TrackSort::PlaysDesc,
            TrackSort::LoveAsc,
            TrackSort::LoveDesc,
        ] {
            let full = track_page_from_connection(
                &connection,
                TrackPageRequest {
                    page_size: Some(100),
                    sort: Some(sort),
                    ..TrackPageRequest::default()
                },
                None,
            )
            .expect("full page");
            let mut paged = Vec::new();
            let mut cursor = None;
            loop {
                let page = track_page_from_connection(
                    &connection,
                    TrackPageRequest {
                        page_size: Some(1),
                        cursor: cursor.take(),
                        sort: Some(sort),
                        ..TrackPageRequest::default()
                    },
                    None,
                )
                .expect("single-row page");
                paged.extend(page.items.into_iter().map(|track| track.id));
                match page.next_cursor {
                    Some(next) => cursor = Some(next),
                    None => break,
                }
            }
            let expected = full
                .items
                .iter()
                .map(|track| track.id.clone())
                .collect::<Vec<_>>();
            assert_eq!(paged, expected, "{sort:?} pages must match one full page");
        }
        let loved_first = track_page_from_connection(
            &connection,
            TrackPageRequest {
                page_size: Some(100),
                sort: Some(TrackSort::LoveDesc),
                ..TrackPageRequest::default()
            },
            None,
        )
        .expect("love page");
        let states = loved_first
            .items
            .iter()
            .map(|track| track.love_state)
            .collect::<Vec<_>>();
        let first_not_loved = states
            .iter()
            .position(|state| *state != LoveState::Loved)
            .unwrap_or(states.len());
        assert!(
            states[first_not_loved..]
                .iter()
                .all(|state| *state != LoveState::Loved)
        );
    }

    #[test]
    fn rating_sort_keyset_crosses_from_rated_into_unrated_rows() {
        let connection = fixture();
        let first = track_page_from_connection(
            &connection,
            TrackPageRequest {
                page_size: Some(2),
                sort: Some(TrackSort::RatingDesc),
                ..TrackPageRequest::default()
            },
            None,
        )
        .expect("rated page");
        assert_eq!(
            first
                .items
                .iter()
                .map(|track| track.rating)
                .collect::<Vec<_>>(),
            vec![Some(5.0), Some(4.5)]
        );

        let second = track_page_from_connection(
            &connection,
            TrackPageRequest {
                page_size: Some(2),
                cursor: first.next_cursor,
                sort: Some(TrackSort::RatingDesc),
                ..TrackPageRequest::default()
            },
            None,
        )
        .expect("unrated page");
        assert_eq!(second.items.len(), 2);
        assert!(second.next_cursor.is_none());
        assert!(second.items.iter().any(|track| track.rating.is_none()));

        let ascending_first = track_page_from_connection(
            &connection,
            TrackPageRequest {
                page_size: Some(2),
                sort: Some(TrackSort::RatingAsc),
                ..TrackPageRequest::default()
            },
            None,
        )
        .expect("low ratings page");
        assert_eq!(
            ascending_first
                .items
                .iter()
                .map(|track| track.rating)
                .collect::<Vec<_>>(),
            vec![Some(4.0), Some(4.5)]
        );
        let ascending_second = track_page_from_connection(
            &connection,
            TrackPageRequest {
                page_size: Some(2),
                cursor: ascending_first.next_cursor,
                sort: Some(TrackSort::RatingAsc),
                ..TrackPageRequest::default()
            },
            None,
        )
        .expect("ascending unrated page");
        assert_eq!(ascending_second.items.len(), 2);
        assert_eq!(
            ascending_second
                .items
                .iter()
                .map(|track| track.rating)
                .collect::<Vec<_>>(),
            vec![Some(5.0), None]
        );
    }
}
