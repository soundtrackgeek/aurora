//! `sort:` and `group:` in the catalog search box.
//!
//! They arrange Songs and Albums and filter nothing, so they are taken out of
//! the query before the catalog search parser sees it. Aurora NG has the same
//! clauses for its cover wall (`src/search.rs` there). `docs/search.md`
//! describes them.

use crate::explorer::{AlbumSort, ArtistSort, TrackSort};

/// How `sort:` orders the results. Each view maps it to one of its own sorts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ViewSort {
    Random,
    Year {
        descending: bool,
    },
    ReleaseYear {
        descending: bool,
    },
    Added {
        descending: bool,
    },
    Rating {
        descending: bool,
    },
    /// Album Score, highest first (`sort:score` / `sort:score..`) or lowest
    /// first (`sort:..score`). Albums without a score come last.
    Score {
        descending: bool,
    },
    /// Final Album Score only (`sort:fscore` / `sort:fscore..` / `sort:..fscore`):
    /// albums still being rated and unrated albums come last.
    FinalScore {
        descending: bool,
    },
    Minutes {
        descending: bool,
    },
    Plays {
        descending: bool,
    },
    Love {
        descending: bool,
    },
    /// The album card's Rank in its year and pool, 1 first, provisional ranks
    /// included; equal ranks by Album Score, highest first. Albums without a
    /// Rank come last.
    Rank {
        descending: bool,
    },
    /// The same with final ranks only: albums still being rated come last.
    FinalRank {
        descending: bool,
    },
    /// The album's Rank among its artist's albums, 1 first, provisional ranks
    /// included; equal ranks by Album Score, highest first. Albums without any
    /// rated tracks come last.
    ArtistRank {
        descending: bool,
    },
    /// The same with final artist ranks only: albums still being rated come last.
    FinalArtistRank {
        descending: bool,
    },
    /// The item's own title: the song title in Songs, the album title in Albums.
    Title {
        descending: bool,
    },
    Album {
        descending: bool,
    },
    AlbumArtist {
        descending: bool,
    },
    Genre {
        descending: bool,
    },
    Publisher {
        descending: bool,
    },
    /// Best fit to the search's first `vibe:` description first.
    Vibe,
}

/// What `group:` puts results together by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GroupField {
    Genre,
    AlbumArtist,
    /// The track's display artist in Songs; the album artist in Albums.
    Artist,
    /// The album title; in Albums each album is its own group.
    Album,
    Publisher,
    Country,
    Year,
    ReleaseYear,
    Decade,
    Love,
    AlbumRating,
    /// The track's top sound descriptor; in Albums, the one most tracks carry.
    Sound,
    /// Top-billed TMDB score credits and book-adaptation status.
    Actor,
    Director,
    Writer,
    Screenplay,
    Creator,
    Book,
}

impl GroupField {
    fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "genre" => Self::Genre,
            "aartist" => Self::AlbumArtist,
            "artist" => Self::Artist,
            "album" => Self::Album,
            "publisher" => Self::Publisher,
            "country" => Self::Country,
            "year" => Self::Year,
            "ryear" => Self::ReleaseYear,
            "decade" => Self::Decade,
            "love" => Self::Love,
            "ar" => Self::AlbumRating,
            "sound" => Self::Sound,
            "actor" => Self::Actor,
            "director" => Self::Director,
            "writer" => Self::Writer,
            "screenplay" => Self::Screenplay,
            "creator" => Self::Creator,
            "book" => Self::Book,
            _ => return None,
        })
    }

    fn name(self) -> &'static str {
        match self {
            Self::Genre => "genre",
            Self::AlbumArtist => "aartist",
            Self::Artist => "artist",
            Self::Album => "album",
            Self::Publisher => "publisher",
            Self::Country => "country",
            Self::Year => "year",
            Self::ReleaseYear => "ryear",
            Self::Decade => "decade",
            Self::Love => "love",
            Self::AlbumRating => "ar",
            Self::Sound => "sound",
            Self::Actor => "actor",
            Self::Director => "director",
            Self::Writer => "writer",
            Self::Screenplay => "screenplay",
            Self::Creator => "creator",
            Self::Book => "book",
        }
    }

    fn is_text(self) -> bool {
        matches!(
            self,
            Self::Genre
                | Self::AlbumArtist
                | Self::Artist
                | Self::Album
                | Self::Publisher
                | Self::Country
                | Self::Sound
                | Self::Actor
                | Self::Director
                | Self::Writer
                | Self::Screenplay
                | Self::Creator
                | Self::Book
        )
    }

    /// Text A–Z and years oldest first; Love and album rating highest first.
    fn descending_by_default(self) -> bool {
        matches!(self, Self::Love | Self::AlbumRating)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CatalogGroup {
    pub(crate) field: GroupField,
    pub(crate) descending: bool,
}

/// The `sort:` and `group:` of a query.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct CatalogView {
    pub(crate) sort: Option<ViewSort>,
    pub(crate) group: Option<CatalogGroup>,
}

const SORT_HELP: &str = "Use sort:random, sort:year.., sort:..year, sort:ryear.., sort:added.., sort:rating.., sort:score, sort:score.., sort:fscore, sort:fscore.., sort:rank, sort:frank, sort:arank, sort:afrank, sort:az, sort:za, sort:title az, sort:album az, sort:aartist za or sort:vibe.";
const GROUP_HELP: &str = "Use group:genre, group:aartist, group:artist, group:album, group:publisher, group:country, group:year, group:ryear, group:decade, group:love, group:ar, group:sound, group:actor, group:director, group:writer, group:screenplay, group:creator or group:book.";

/// Fields that order by a number and take `name..` / `..name`.
fn numeric_sort(name: &str, descending: bool) -> Option<ViewSort> {
    Some(match name {
        "year" => ViewSort::Year { descending },
        "ryear" => ViewSort::ReleaseYear { descending },
        "added" => ViewSort::Added { descending },
        "rating" => ViewSort::Rating { descending },
        // Best first for `score..` / `fscore..` (highest first), matching
        // `rank..` / `frank..` / `arank..` / `afrank..`; `..score` / `..fscore`
        // reverse to lowest first.
        "score" => ViewSort::Score {
            descending: !descending,
        },
        "fscore" => ViewSort::FinalScore {
            descending: !descending,
        },
        "minutes" => ViewSort::Minutes { descending },
        "plays" => ViewSort::Plays { descending },
        "love" => ViewSort::Love { descending },
        "rank" => ViewSort::Rank { descending },
        "frank" => ViewSort::FinalRank { descending },
        "arank" => ViewSort::ArtistRank { descending },
        "afrank" => ViewSort::FinalArtistRank { descending },
        _ => return None,
    })
}

/// Fields that order by text and take `az` / `za` after a space.
fn text_sort(name: &str, descending: bool) -> Option<ViewSort> {
    Some(match name {
        "title" => ViewSort::Title { descending },
        "album" | "albums" => ViewSort::Album { descending },
        "aartist" => ViewSort::AlbumArtist { descending },
        "genre" => ViewSort::Genre { descending },
        "publisher" => ViewSort::Publisher { descending },
        _ => return None,
    })
}

fn parse_sort(value: &str, direction: Option<bool>) -> Result<ViewSort, String> {
    let unknown = || format!("Unknown sort \"{value}\". {SORT_HELP}");
    match value {
        "" => return Err(format!("sort: needs a value. {SORT_HELP}")),
        "random" => return Ok(ViewSort::Random),
        "vibe" => return Ok(ViewSort::Vibe),
        // Best first: highest score for `score`/`fscore` (same as `score..`/`fscore..`),
        // and #1 first for `rank`/`frank`/`arank`/`afrank` (same as `rank..`, etc.).
        "score" => return Ok(ViewSort::Score { descending: true }),
        "fscore" => return Ok(ViewSort::FinalScore { descending: true }),
        "rank" => return Ok(ViewSort::Rank { descending: false }),
        "frank" => return Ok(ViewSort::FinalRank { descending: false }),
        "arank" => return Ok(ViewSort::ArtistRank { descending: false }),
        "afrank" => return Ok(ViewSort::FinalArtistRank { descending: false }),
        "az" => return Ok(ViewSort::Title { descending: false }),
        "za" => return Ok(ViewSort::Title { descending: true }),
        _ => {}
    }
    if let Some(name) = value.strip_suffix("..") {
        return numeric_sort(name, false).ok_or_else(unknown);
    }
    if let Some(name) = value.strip_prefix("..") {
        return numeric_sort(name, true).ok_or_else(unknown);
    }
    text_sort(value, direction.unwrap_or(false)).ok_or_else(unknown)
}

fn parse_group(value: &str, direction: Option<bool>) -> Result<CatalogGroup, String> {
    if value.is_empty() {
        return Err(format!("group: needs a value. {GROUP_HELP}"));
    }
    let unknown = || format!("Unknown group \"{value}\". {GROUP_HELP}");
    let (name, descending) = if let Some(name) = value.strip_suffix("..") {
        (name, Some(false))
    } else if let Some(name) = value.strip_prefix("..") {
        (name, Some(true))
    } else {
        (value, direction)
    };
    let field = GroupField::parse(name).ok_or_else(unknown)?;
    // `..` orders numbers; `az`/`za` order text.
    if value.contains("..") && field.is_text() {
        return Err(unknown());
    }
    Ok(CatalogGroup {
        field,
        descending: descending.unwrap_or(field.descending_by_default()),
    })
}

/// Takes the `sort:` and `group:` clauses out of a query, wherever they are,
/// and returns the rest of the query with them. Text fields may be followed
/// by `az` or `za` after a space; `=` works in place of `:`.
pub(crate) fn split_catalog_view(input: &str) -> Result<(String, CatalogView), String> {
    let is_break = |ch: char| ch.is_whitespace() || ch == ',';
    let mut rest = String::new();
    let mut view = CatalogView::default();
    let mut quoted = false;
    let mut ix = 0;
    while let Some(ch) = input[ix..].chars().next() {
        let tail = &input[ix..];
        let at_word_start = input[..ix].chars().next_back().is_none_or(is_break);
        let keyword = ["sort", "group"].into_iter().find(|keyword| {
            tail.get(..keyword.len())
                .is_some_and(|word| word.eq_ignore_ascii_case(keyword))
                && matches!(tail[keyword.len()..].chars().next(), Some(':' | '='))
        });
        let Some(keyword) = keyword.filter(|_| !quoted && at_word_start) else {
            if ch == '"' {
                quoted = !quoted;
            }
            rest.push(ch);
            ix += ch.len_utf8();
            continue;
        };

        let after = &tail[keyword.len() + 1..];
        let end = after.find(is_break).unwrap_or(after.len());
        let value = after[..end].to_ascii_lowercase();
        let mut consumed = keyword.len() + 1 + end;
        let takes_direction = if keyword == "sort" {
            text_sort(&value, false).is_some()
        } else {
            GroupField::parse(&value).is_some_and(GroupField::is_text)
        };
        let mut direction = None;
        if takes_direction {
            let next = &after[end..];
            let spaces = next.len() - next.trim_start_matches(char::is_whitespace).len();
            let word_end = next[spaces..]
                .find(is_break)
                .map_or(next.len(), |end| spaces + end);
            direction = match next[spaces..word_end].to_ascii_lowercase().as_str() {
                "az" => Some(false),
                "za" => Some(true),
                _ => None,
            };
            if direction.is_some() {
                consumed += word_end;
            }
        }
        if keyword == "sort" {
            if view.sort.replace(parse_sort(&value, direction)?).is_some() {
                return Err("Use one sort: per search.".to_owned());
            }
        } else if view
            .group
            .replace(parse_group(&value, direction)?)
            .is_some()
        {
            return Err("Use one group: per search.".to_owned());
        }
        ix += consumed;
    }
    if view == CatalogView::default() {
        // Nothing was taken out; the query stays exactly as typed.
        return Ok((rest, view));
    }
    Ok((strip_dangling_operators(&rest), view))
}

/// `genre:rock AND ` once `sort:` is gone: drops the operators and commas
/// left at either end or doubled where a clause was, so the rest still parses.
fn strip_dangling_operators(rest: &str) -> String {
    // `NOT` belongs to the clause after it, so it is never dropped in front.
    let joiner = |word: &str| matches!(word, "AND" | "OR" | ",");
    let mut words: Vec<&str> = Vec::new();
    for word in rest.split_whitespace() {
        if joiner(word)
            && words
                .last()
                .is_none_or(|last| joiner(last) || *last == "NOT")
        {
            continue;
        }
        words.push(word);
    }
    while words
        .last()
        .is_some_and(|word| joiner(word) || *word == "NOT")
    {
        words.pop();
    }
    words
        .join(" ")
        .trim_matches(|ch: char| ch == ',' || ch.is_whitespace())
        .to_owned()
}

fn unavailable(view: &str, sort: ViewSort) -> String {
    format!(
        "sort:{} is not available in {view}. {SORT_HELP}",
        sort_name(sort)
    )
}

fn sort_name(sort: ViewSort) -> &'static str {
    match sort {
        ViewSort::Random => "random",
        ViewSort::Year { .. } => "year",
        ViewSort::ReleaseYear { .. } => "ryear",
        ViewSort::Added { .. } => "added",
        ViewSort::Rating { .. } => "rating",
        ViewSort::Score { .. } => "score",
        ViewSort::FinalScore { .. } => "fscore",
        ViewSort::Minutes { .. } => "minutes",
        ViewSort::Plays { .. } => "plays",
        ViewSort::Love { .. } => "love",
        ViewSort::Rank { .. } => "rank",
        ViewSort::FinalRank { .. } => "frank",
        ViewSort::ArtistRank { .. } => "arank",
        ViewSort::FinalArtistRank { .. } => "afrank",
        ViewSort::Title { .. } => "title",
        ViewSort::Album { .. } => "album",
        ViewSort::AlbumArtist { .. } => "aartist",
        ViewSort::Genre { .. } => "genre",
        ViewSort::Publisher { .. } => "publisher",
        ViewSort::Vibe => "vibe",
    }
}

pub(crate) fn track_sort(sort: ViewSort) -> Result<TrackSort, String> {
    let pick = |descending: bool, ascending_sort, descending_sort| {
        if descending {
            descending_sort
        } else {
            ascending_sort
        }
    };
    Ok(match sort {
        ViewSort::Random => TrackSort::Random,
        ViewSort::Year { descending } => pick(descending, TrackSort::YearAsc, TrackSort::YearDesc),
        ViewSort::ReleaseYear { descending } => pick(
            descending,
            TrackSort::ReleaseYearAsc,
            TrackSort::ReleaseYearDesc,
        ),
        ViewSort::Added { descending } => pick(descending, TrackSort::Oldest, TrackSort::Newest),
        ViewSort::Rating { descending } => {
            pick(descending, TrackSort::RatingAsc, TrackSort::RatingDesc)
        }
        ViewSort::Minutes { descending } => {
            pick(descending, TrackSort::DurationAsc, TrackSort::DurationDesc)
        }
        ViewSort::Plays { descending } => {
            pick(descending, TrackSort::PlaysAsc, TrackSort::PlaysDesc)
        }
        ViewSort::Love { descending } => pick(descending, TrackSort::LoveAsc, TrackSort::LoveDesc),
        ViewSort::Title { descending } => {
            pick(descending, TrackSort::TitleAsc, TrackSort::TitleDesc)
        }
        ViewSort::Album { descending } => {
            pick(descending, TrackSort::AlbumAsc, TrackSort::AlbumDesc)
        }
        ViewSort::AlbumArtist { descending } => {
            pick(descending, TrackSort::ArtistAsc, TrackSort::ArtistDesc)
        }
        ViewSort::Genre { descending } => {
            pick(descending, TrackSort::GenreAsc, TrackSort::GenreDesc)
        }
        ViewSort::Publisher { descending } => pick(
            descending,
            TrackSort::PublisherAsc,
            TrackSort::PublisherDesc,
        ),
        // The explorer orders by the vibe score itself (`vibe_sort`).
        ViewSort::Vibe => TrackSort::default(),
        other @ (ViewSort::Score { .. }
        | ViewSort::FinalScore { .. }
        | ViewSort::Rank { .. }
        | ViewSort::FinalRank { .. }
        | ViewSort::ArtistRank { .. }
        | ViewSort::FinalArtistRank { .. }) => {
            return Err(unavailable("Songs", other));
        }
    })
}

pub(crate) fn album_sort(sort: ViewSort) -> Result<AlbumSort, String> {
    let pick = |descending: bool, ascending_sort, descending_sort| {
        if descending {
            descending_sort
        } else {
            ascending_sort
        }
    };
    Ok(match sort {
        ViewSort::Random => AlbumSort::Random,
        ViewSort::Year { descending } => pick(descending, AlbumSort::YearAsc, AlbumSort::YearDesc),
        ViewSort::ReleaseYear { descending } => pick(
            descending,
            AlbumSort::ReleaseYearAsc,
            AlbumSort::ReleaseYearDesc,
        ),
        ViewSort::Added { descending } => pick(descending, AlbumSort::Oldest, AlbumSort::Newest),
        ViewSort::Rating { descending } => {
            pick(descending, AlbumSort::RatingAsc, AlbumSort::RatingDesc)
        }
        ViewSort::Score { descending } => {
            pick(descending, AlbumSort::ScoreAsc, AlbumSort::ScoreDesc)
        }
        ViewSort::FinalScore { descending } => pick(
            descending,
            AlbumSort::FinalScoreAsc,
            AlbumSort::FinalScoreDesc,
        ),
        ViewSort::Title { descending } | ViewSort::Album { descending } => {
            pick(descending, AlbumSort::TitleAsc, AlbumSort::TitleDesc)
        }
        ViewSort::AlbumArtist { descending } => {
            pick(descending, AlbumSort::ArtistAsc, AlbumSort::ArtistDesc)
        }
        ViewSort::Rank { descending } => pick(descending, AlbumSort::RankAsc, AlbumSort::RankDesc),
        ViewSort::FinalRank { descending } => pick(
            descending,
            AlbumSort::FinalRankAsc,
            AlbumSort::FinalRankDesc,
        ),
        ViewSort::ArtistRank { descending } => pick(
            descending,
            AlbumSort::ArtistRankAsc,
            AlbumSort::ArtistRankDesc,
        ),
        ViewSort::FinalArtistRank { descending } => pick(
            descending,
            AlbumSort::FinalArtistRankAsc,
            AlbumSort::FinalArtistRankDesc,
        ),
        // The explorer orders by the vibe score itself (`vibe_sort`).
        ViewSort::Vibe => AlbumSort::default(),
        other => return Err(unavailable("Albums", other)),
    })
}

pub(crate) fn artist_sort(sort: ViewSort) -> Result<ArtistSort, String> {
    Ok(match sort {
        ViewSort::Title { descending: false } | ViewSort::AlbumArtist { descending: false } => {
            ArtistSort::NameAsc
        }
        ViewSort::Title { descending: true } | ViewSort::AlbumArtist { descending: true } => {
            ArtistSort::NameDesc
        }
        other => return Err(unavailable("Artists", other)),
    })
}

/// Which explorer a group is built for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GroupTarget {
    Tracks,
    Albums,
}

/// The SQL that groups one explorer's rows.
pub(crate) struct GroupSql {
    /// Never NULL; ordered ascending or descending as the group asks, with
    /// rows that have no value last either way.
    pub(crate) key: String,
    /// The heading shown above the group.
    pub(crate) label: String,
    pub(crate) descending: bool,
    /// Tells cursors from different groupings apart.
    pub(crate) cursor_tag: String,
}

fn text_value(expression: &str) -> String {
    format!("NULLIF(trim({expression}), '')")
}

fn valid_year(expression: &str) -> String {
    format!("CASE WHEN {expression} BETWEEN 1000 AND 2999 THEN {expression} END")
}

/// The group's key and label for Songs (`t`) or Albums (`a`). `artist_key`
/// builds Aurora's artist identity key for a column, for country lookups.
pub(crate) fn group_sql(
    group: CatalogGroup,
    target: GroupTarget,
    artist_key: impl Fn(&str) -> String,
) -> GroupSql {
    let albums = target == GroupTarget::Albums;
    let alias = if albums { "a" } else { "t" };
    let album_rating = if albums {
        "a.effective_album_rating".to_owned()
    } else {
        "(SELECT rated_album.effective_album_rating FROM albums AS rated_album WHERE rated_album.id = t.album_id)".to_owned()
    };
    // (value to order by, label, whether the value is a number)
    let (value, label, numeric) = match group.field {
        GroupField::Genre => {
            let genre = if albums {
                crate::live_genres::album_sql("a")
            } else {
                crate::live_genres::track_sql("t")
            };
            (
                format!("lower({})", text_value(&genre)),
                text_value(&genre),
                false,
            )
        }
        GroupField::AlbumArtist => {
            let column = format!("{alias}.album_artist_display");
            (
                format!("lower({})", text_value(&column)),
                text_value(&column),
                false,
            )
        }
        GroupField::Artist if albums => {
            let column = "a.album_artist_display";
            (
                format!("lower({})", text_value(column)),
                text_value(column),
                false,
            )
        }
        GroupField::Artist => {
            let artist = format!(
                "COALESCE({}, {})",
                text_value("t.display_artist"),
                text_value("t.album_artist_display")
            );
            (format!("lower({artist})"), artist, false)
        }
        GroupField::Album => {
            let column = format!("{alias}.album");
            (
                format!("lower({})", text_value(&column)),
                text_value(&column),
                false,
            )
        }
        GroupField::Publisher => {
            let column = format!("{alias}.publisher");
            (
                format!("lower({})", text_value(&column)),
                text_value(&column),
                false,
            )
        }
        GroupField::Country => {
            let country = format!(
                "(SELECT COALESCE(NULLIF(trim(origin_group.country_name), ''), NULLIF(trim(origin_group.country_code), '')) FROM musicbrainz_artist_origin_countries AS origin_group WHERE origin_group.local_artist_key = {})",
                artist_key(&format!("{alias}.album_artist_display"))
            );
            (format!("lower({country})"), country, false)
        }
        GroupField::Year => {
            let year = valid_year(&format!("{alias}.year"));
            (year.clone(), format!("CAST({year} AS TEXT)"), true)
        }
        GroupField::ReleaseYear => {
            let year = valid_year(&format!("{alias}.release_year"));
            (year.clone(), format!("CAST({year} AS TEXT)"), true)
        }
        GroupField::Decade => {
            let decade = format!("({} / 10) * 10", valid_year(&format!("{alias}.year")));
            (
                decade.clone(),
                format!("CAST({decade} AS TEXT) || 's'"),
                true,
            )
        }
        GroupField::Love if albums => {
            let loved = "MAX(0, COALESCE(CASE WHEN live.album_id IS NOT NULL THEN live.loved_tracks ELSE a.loved_tracks END, 0))";
            (
                loved.to_owned(),
                format!(
                    "CASE {loved} WHEN 0 THEN 'No loved tracks' WHEN 1 THEN '1 loved track' ELSE CAST({loved} AS TEXT) || ' loved tracks' END"
                ),
                true,
            )
        }
        GroupField::Love => {
            let loved = "CASE WHEN t.love = 'L' THEN 1 ELSE 0 END";
            (
                loved.to_owned(),
                format!("CASE {loved} WHEN 1 THEN 'Loved' ELSE 'Not loved' END"),
                true,
            )
        }
        GroupField::AlbumRating => {
            // Half stars: ratings run 0–100, 20 to a star.
            let half_stars = format!(
                "CASE WHEN {album_rating} > 0 THEN MAX(1, (MIN({album_rating}, 100) + 5) / 10) END"
            );
            (
                half_stars.clone(),
                format!(
                    "CASE WHEN {half_stars} = 2 THEN '1 star' ELSE CAST({half_stars} / 2 AS TEXT) || CASE WHEN {half_stars} % 2 = 1 THEN '.5' ELSE '' END || ' stars' END"
                ),
                true,
            )
        }
        GroupField::Sound => {
            let top = if albums {
                "(SELECT sound_album.top FROM temp.aurora_sound_albums AS sound_album WHERE sound_album.album_id = a.id)".to_owned()
            } else {
                "(SELECT sound_track.top FROM temp.aurora_sound_tracks AS sound_track WHERE sound_track.file_path = t.file_path AND sound_track.filename = t.filename LIMIT 1)".to_owned()
            };
            let name = crate::sound_descriptors::label_sql(&top);
            (format!("lower({name})"), name, false)
        }
        GroupField::Actor
        | GroupField::Director
        | GroupField::Writer
        | GroupField::Screenplay
        | GroupField::Creator => {
            let album_id = if albums { "a.id" } else { "t.album_id" };
            let role_filter = match group.field {
                GroupField::Actor => "credit_group.role_group = 'actor'",
                GroupField::Director => "credit_group.role_group = 'director'",
                GroupField::Writer => "credit_group.role_group = 'writer'",
                GroupField::Screenplay => {
                    "credit_group.role_group = 'writer' AND lower(credit_group.job) = 'screenplay'"
                }
                GroupField::Creator => "credit_group.role_group = 'creator'",
                _ => unreachable!(),
            };
            let person = format!(
                "(SELECT NULLIF(trim(credit_group.person_name), '') FROM temp.aurora_score_credits AS credit_group WHERE credit_group.album_id = {album_id} AND {role_filter} ORDER BY credit_group.billing_order ASC, credit_group.id ASC LIMIT 1)"
            );
            (format!("lower({person})"), person, false)
        }
        GroupField::Book => {
            let album_id = if albums { "a.id" } else { "t.album_id" };
            let book = format!(
                "(SELECT CASE WHEN book_group.based_on_book = 1 THEN 'Based on a book' ELSE 'Not based on a book' END FROM temp.aurora_score_matches AS book_group WHERE book_group.album_id = {album_id} AND book_group.status = 'matched' LIMIT 1)"
            );
            (format!("lower({book})"), book, false)
        }
    };
    let sortable = if numeric {
        format!("printf('%08d', {value})")
    } else {
        value
    };
    // Rows without a value come last in either direction.
    let (present, missing) = if group.descending {
        ("'1'", "'0'")
    } else {
        ("'0'", "'1'")
    };
    let key =
        format!("CASE WHEN ({sortable}) IS NULL THEN {missing} ELSE {present} || ({sortable}) END");
    let missing_label = match group.field {
        GroupField::Genre => "No genre",
        GroupField::AlbumArtist | GroupField::Artist => "No artist",
        GroupField::Album => "No album",
        GroupField::Publisher => "No publisher",
        GroupField::Country => "No country",
        GroupField::Year | GroupField::ReleaseYear | GroupField::Decade => "No year",
        GroupField::Love => "No loved tracks",
        GroupField::AlbumRating => "Not rated",
        GroupField::Sound => "No sound descriptor",
        GroupField::Actor => "No actor",
        GroupField::Director => "No director",
        GroupField::Writer => "No writer",
        GroupField::Screenplay => "No screenplay",
        GroupField::Creator => "No creator",
        GroupField::Book => "No book info",
    };
    GroupSql {
        key,
        label: format!("COALESCE({label}, '{missing_label}')"),
        descending: group.descending,
        cursor_tag: format!(
            "group-{}-{}",
            group.field.name(),
            if group.descending { "desc" } else { "asc" }
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn split(query: &str) -> (String, CatalogView) {
        split_catalog_view(query).unwrap()
    }

    #[test]
    fn takes_sort_and_group_out_of_a_query() {
        assert_eq!(
            split("sort:random"),
            (
                String::new(),
                CatalogView {
                    sort: Some(ViewSort::Random),
                    group: None
                }
            )
        );
        assert_eq!(
            split("genre:rock AND sort=..year"),
            (
                "genre:rock".to_owned(),
                CatalogView {
                    sort: Some(ViewSort::Year { descending: true }),
                    group: None
                }
            )
        );
        assert_eq!(
            split("sort:aartist za, genre:scores group:country"),
            (
                "genre:scores".to_owned(),
                CatalogView {
                    sort: Some(ViewSort::AlbumArtist { descending: true }),
                    group: Some(CatalogGroup {
                        field: GroupField::Country,
                        descending: false
                    })
                }
            )
        );
        assert_eq!(
            split("year:1980..1989 AND group:genre za AND cr:..99").0,
            "year:1980..1989 AND cr:..99"
        );
        let group = |query: &str| split(query).1.group.unwrap();
        assert!(!group("group:year").descending);
        assert!(group("group:..year").descending);
        assert_eq!(group("GROUP=Decade").field, GroupField::Decade);
        assert!(group("group:love").descending);
        assert!(!group("group:love..").descending);
        assert_eq!(group("group:ar").field, GroupField::AlbumRating);
        assert_eq!(
            split("sort:az").1.sort,
            Some(ViewSort::Title { descending: false })
        );
        assert_eq!(
            split("sort:title za").1.sort,
            Some(ViewSort::Title { descending: true })
        );
        assert_eq!(
            split("sort:..rating").1.sort,
            Some(ViewSort::Rating { descending: true })
        );
        // Plain sort:rank is best first, like sort:rank..
        for best_first in ["sort:rank", "sort:rank.."] {
            assert_eq!(
                split(best_first).1.sort,
                Some(ViewSort::Rank { descending: false }),
                "{best_first}"
            );
        }
        assert_eq!(
            split("sort:..rank").1.sort,
            Some(ViewSort::Rank { descending: true })
        );
        for best_first in ["sort:frank", "sort:frank.."] {
            assert_eq!(
                split(best_first).1.sort,
                Some(ViewSort::FinalRank { descending: false }),
                "{best_first}"
            );
        }
        assert_eq!(
            split("sort:..frank").1.sort,
            Some(ViewSort::FinalRank { descending: true })
        );
        // A NOT keeps its clause; a query without sort: or group: is untouched.
        assert_eq!(
            split("genre:rock AND sort:az AND NOT year:1997").0,
            "genre:rock AND NOT year:1997"
        );
        assert_eq!(split("genre:rock OR").0, "genre:rock OR");
        // Not a clause: inside quotes, or in the middle of a word.
        assert_eq!(split("title:\"sort:az\"").1, CatalogView::default());
        assert_eq!(split("aartist:resort:az").1, CatalogView::default());

        for bad in [
            "sort:",
            "sort:sideways",
            "sort:az sort:za",
            "group:",
            "group:mood",
            "group:genre..",
            "group:genre group:year",
            "sort:title..",
        ] {
            assert!(split_catalog_view(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn maps_sorts_to_each_view() {
        assert_eq!(
            album_sort(ViewSort::Year { descending: true }).unwrap(),
            AlbumSort::YearDesc
        );
        assert_eq!(
            album_sort(ViewSort::Title { descending: false }).unwrap(),
            AlbumSort::TitleAsc
        );
        assert!(album_sort(ViewSort::Genre { descending: false }).is_err());
        assert_eq!(
            album_sort(ViewSort::Rank { descending: false }).unwrap(),
            AlbumSort::RankAsc
        );
        assert_eq!(
            album_sort(ViewSort::Rank { descending: true }).unwrap(),
            AlbumSort::RankDesc
        );
        assert_eq!(
            track_sort(ViewSort::Added { descending: true }).unwrap(),
            TrackSort::Newest
        );
        assert!(track_sort(ViewSort::Rank { descending: false }).is_err());
        assert!(track_sort(ViewSort::FinalRank { descending: false }).is_err());
        assert_eq!(
            album_sort(ViewSort::FinalRank { descending: true }).unwrap(),
            AlbumSort::FinalRankDesc
        );
        assert_eq!(
            album_sort(ViewSort::ArtistRank { descending: false }).unwrap(),
            AlbumSort::ArtistRankAsc
        );
        assert_eq!(
            album_sort(ViewSort::ArtistRank { descending: true }).unwrap(),
            AlbumSort::ArtistRankDesc
        );
        assert_eq!(
            album_sort(ViewSort::FinalArtistRank { descending: false }).unwrap(),
            AlbumSort::FinalArtistRankAsc
        );
        assert_eq!(
            album_sort(ViewSort::FinalArtistRank { descending: true }).unwrap(),
            AlbumSort::FinalArtistRankDesc
        );
        assert!(track_sort(ViewSort::ArtistRank { descending: false }).is_err());
        assert!(track_sort(ViewSort::FinalArtistRank { descending: false }).is_err());
        assert_eq!(
            album_sort(ViewSort::Score { descending: false }).unwrap(),
            AlbumSort::ScoreAsc
        );
        assert_eq!(
            album_sort(ViewSort::Score { descending: true }).unwrap(),
            AlbumSort::ScoreDesc
        );
        assert_eq!(
            album_sort(ViewSort::FinalScore { descending: false }).unwrap(),
            AlbumSort::FinalScoreAsc
        );
        assert_eq!(
            album_sort(ViewSort::FinalScore { descending: true }).unwrap(),
            AlbumSort::FinalScoreDesc
        );
        assert!(track_sort(ViewSort::Score { descending: true }).is_err());
        assert!(track_sort(ViewSort::FinalScore { descending: true }).is_err());
        for (query, expected) in [
            ("sort:score", ViewSort::Score { descending: true }),
            ("sort:score..", ViewSort::Score { descending: true }),
            ("sort:..score", ViewSort::Score { descending: false }),
            ("sort:fscore", ViewSort::FinalScore { descending: true }),
            ("sort:fscore..", ViewSort::FinalScore { descending: true }),
            ("sort:..fscore", ViewSort::FinalScore { descending: false }),
        ] {
            assert_eq!(split(query).1.sort, Some(expected), "{query}");
        }
        assert_eq!(
            split_catalog_view("aartist:Hans Zimmer AND sort:afrank").unwrap(),
            (
                "aartist:Hans Zimmer".to_owned(),
                CatalogView {
                    sort: Some(ViewSort::FinalArtistRank { descending: false }),
                    group: None,
                }
            )
        );
        assert_eq!(
            artist_sort(ViewSort::Title { descending: true }).unwrap(),
            ArtistSort::NameDesc
        );
        assert!(artist_sort(ViewSort::Random).is_err());
    }

    #[test]
    fn parses_score_credit_groups() {
        for (query, expected_field, expected_desc) in [
            ("group:actor", GroupField::Actor, false),
            ("group:actor za", GroupField::Actor, true),
            ("group:director", GroupField::Director, false),
            ("group:writer", GroupField::Writer, false),
            ("group:screenplay", GroupField::Screenplay, false),
            ("group:creator", GroupField::Creator, false),
            ("group:book", GroupField::Book, false),
            ("group:book za", GroupField::Book, true),
        ] {
            let group = split(query).1.group.expect(query);
            assert_eq!(group.field, expected_field, "{query}");
            assert_eq!(group.descending, expected_desc, "{query}");
        }
        assert!(split_catalog_view("group:director..").is_err());
    }
}
