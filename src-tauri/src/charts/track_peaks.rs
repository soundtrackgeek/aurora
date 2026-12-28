use super::*;
use crate::chart_identity::{artist_group_key, main_performers, text_key as catalog_chart_key};
use crate::chart_song_match::without_parentheses;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TrackChartPeak {
    label: String,
    peak: i64,
    country: &'static str,
}

pub(super) fn table_exists(connection: &Connection, table: &str) -> Result<bool, String> {
    connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1)",
            [table],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())
}

/// Music Library records a key version once every archive row has identity keys.
pub(super) fn published_identity_keys(connection: &Connection) -> Result<bool, String> {
    if !table_exists(connection, "published_chart_identity")? {
        return Ok(false);
    }
    connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM published_chart_identity)",
            [],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())
}

/// Country of each published chart, from the yearly book it is printed in
/// (`1985_uk_singles`, `1985_us_singles`). Chart names are unique across countries.
/// Catalogs from before the UK books, or without a `book` column, read as US.
pub(super) fn published_chart_countries(
    connection: &Connection,
) -> Result<std::collections::HashMap<String, &'static str>, String> {
    if !table_has_column(connection, "published_chart_books", "book")? {
        return Ok(std::collections::HashMap::new());
    }
    let mut statement = connection
        .prepare("SELECT chart, MAX(book) FROM published_chart_books GROUP BY chart")
        .map_err(|e| e.to_string())?;
    let rows = statement
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    Ok(rows
        .into_iter()
        .map(|(chart, book)| {
            (
                chart,
                if book.ends_with("_uk_singles") {
                    "UK"
                } else {
                    "US"
                },
            )
        })
        .collect())
}

pub(super) fn published_country(
    countries: &std::collections::HashMap<String, &'static str>,
    chart: &str,
) -> &'static str {
    countries.get(chart).copied().unwrap_or("US")
}

/// Keys that start with "<performer> ": a range seek, since "!" follows " ".
pub(super) fn credit_prefix(performer: &str) -> (String, String) {
    (format!("{performer} "), format!("{performer}!"))
}

/// Last resort for differently printed collaborations, like the track badges:
/// the chart's lead is a main performer of the library credit ("Andy Gibb with
/// Olivia Newton-John" vs a chart printing "Andy Gibb & Olivia Newton-John").
fn lead_credit_peak(
    connection: &Connection,
    table: &str,
    performers: &[String],
    titles: &[String],
) -> Result<Option<i64>, String> {
    let mut statement = connection
        .prepare(&format!(
            "SELECT artist_key, MIN(rank) FROM {table}
             WHERE artist_key >= ?1 AND artist_key < ?2 AND title_key = ?3 AND rank > 0
             GROUP BY artist_key"
        ))
        .map_err(|e| format!("Could not read track chart peaks: {e}"))?;
    for performer in performers {
        let (from, to) = credit_prefix(performer);
        for title in titles {
            let rows = statement
                .query_map([&from, &to, title], |r| {
                    Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
                })
                .map_err(|e| e.to_string())?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?;
            let peak = rows
                .into_iter()
                .filter(|(key, _)| main_performers(key).first() == Some(performer))
                .map(|(_, peak)| peak)
                .min();
            if peak.is_some() {
                return Ok(peak);
            }
        }
    }
    Ok(None)
}

/// Published-book counterpart of `lead_credit_peak`, one peak per chart.
fn lead_credit_book_peaks(
    connection: &Connection,
    performers: &[String],
    titles: &[String],
) -> Result<Vec<TrackChartPeak>, String> {
    let mut statement = connection.prepare(
        "SELECT b.chart, e.artist, MIN(CASE WHEN CAST(e.peak_position AS INTEGER) > 0 THEN MIN(e.position, CAST(e.peak_position AS INTEGER)) ELSE e.position END)
         FROM published_chart_entries e JOIN published_chart_books b ON b.id = e.book_id
         WHERE e.artist_group_key >= ?1 AND e.artist_group_key < ?2 AND e.title_key = ?3 AND e.position > 0
         GROUP BY b.chart, e.artist",
    ).map_err(|e| e.to_string())?;
    for performer in performers {
        let (from, to) = credit_prefix(performer);
        for title in titles {
            let mut charts = std::collections::BTreeMap::<String, i64>::new();
            let rows = statement
                .query_map([&from, &to, title], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, i64>(2)?,
                    ))
                })
                .map_err(|e| e.to_string())?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?;
            for (chart, printed, peak) in rows {
                if main_performers(&printed).first() == Some(performer) {
                    let best = charts.entry(chart).or_insert(peak);
                    *best = (*best).min(peak);
                }
            }
            if !charts.is_empty() {
                return Ok(charts
                    .into_iter()
                    .map(|(label, peak)| TrackChartPeak {
                        label,
                        peak,
                        country: "US",
                    })
                    .collect());
            }
        }
    }
    Ok(Vec::new())
}

/// Published-book counterpart of `subtitled_chart_peak`, one peak per chart.
fn subtitled_book_peaks(
    connection: &Connection,
    artist: &str,
    titles: &[String],
) -> Result<Vec<TrackChartPeak>, String> {
    let mut statement = connection.prepare(
        "SELECT b.chart, e.title, MIN(CASE WHEN CAST(e.peak_position AS INTEGER) > 0 THEN MIN(e.position, CAST(e.peak_position AS INTEGER)) ELSE e.position END)
         FROM published_chart_entries e JOIN published_chart_books b ON b.id = e.book_id
         WHERE e.artist_group_key = ?1 AND e.title_key >= ?2 AND e.title_key < ?3 AND e.position > 0
         GROUP BY b.chart, e.title",
    ).map_err(|e| e.to_string())?;
    let mut charts = std::collections::BTreeMap::<String, i64>::new();
    for group_artist in std::iter::once(artist_group_key(artist)).chain(main_performers(artist)) {
        for title in titles {
            let (from, to) = credit_prefix(title);
            let rows = statement
                .query_map([&group_artist, &from, &to], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, i64>(2)?,
                    ))
                })
                .map_err(|e| e.to_string())?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?;
            for (chart, printed, peak) in rows {
                if is_subtitled_title(&printed, title) {
                    let best = charts.entry(chart).or_insert(peak);
                    *best = (*best).min(peak);
                }
            }
        }
    }
    Ok(charts
        .into_iter()
        .map(|(label, peak)| TrackChartPeak {
            label,
            peak,
            country: "US",
        })
        .collect())
}

/// Charts print a subtitle in parentheses ("Silent Running (On Dangerous
/// Ground)") that library titles often drop. A different recording of the song
/// ("Song (Live)", "Song (Remix)") is not the same chart run.
pub(crate) fn is_recording_variant(subtitle_title: &str) -> bool {
    const VARIANT_WORDS: [&str; 16] = [
        "live",
        "remix",
        "mix",
        "edit",
        "version",
        "instrumental",
        "acoustic",
        "demo",
        "dub",
        "extended",
        "mono",
        "stereo",
        "reprise",
        "unplugged",
        "remastered",
        "reissue",
    ];
    // "(Album Version)", "(LP Version)" and "(Single Version)" label the standard recording, not a
    // different one, so they must not count as the "version" variant word.
    const NEUTRAL_PHRASES: [&str; 6] = [
        "original album version",
        "album version",
        "lp version",
        "single version",
        "original single version",
        "original version",
    ];
    let mut key = format!(" {} ", catalog_chart_key(subtitle_title));
    for phrase in NEUTRAL_PHRASES {
        key = key.replace(&format!(" {phrase} "), " ");
    }
    key.split(' ').any(|word| VARIANT_WORDS.contains(&word))
}

/// True when a printed chart title is the library title plus a parenthetical
/// subtitle, like the track badges' `parenthetical_key` fallback.
fn is_subtitled_title(printed: &str, title_key: &str) -> bool {
    without_parentheses(printed).is_some_and(|base| catalog_chart_key(&base) == title_key)
        && !is_recording_variant(printed)
}

pub(super) fn table_has_column(
    connection: &Connection,
    table: &str,
    column: &str,
) -> Result<bool, String> {
    connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info(?1) WHERE name = ?2)",
            [table, column],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())
}

/// Weekly and annual tables only store folded title keys, so a chart title with
/// a subtitle is found by its key prefix and confirmed against the printed
/// title. Artists match exactly or by lead performer, as in the other lookups.
fn subtitled_chart_peak(
    connection: &Connection,
    table: &str,
    artists: &[String],
    performers: &[String],
    titles: &[String],
) -> Result<Option<i64>, String> {
    if !table_has_column(connection, table, "title")? {
        return Ok(None);
    }
    let mut statement = connection
        .prepare(&format!(
            "SELECT artist_key, title, MIN(rank) FROM {table}
             WHERE artist_key >= ?1 AND artist_key < ?2
               AND title_key >= ?3 AND title_key < ?4 AND rank > 0
             GROUP BY artist_key, title"
        ))
        .map_err(|e| format!("Could not read track chart peaks: {e}"))?;
    let mut ranges = artists
        .iter()
        .map(|artist| (artist.clone(), format!("{artist}\u{1}"), None))
        .collect::<Vec<_>>();
    ranges.extend(performers.iter().map(|performer| {
        let (from, to) = credit_prefix(performer);
        (from, to, Some(performer))
    }));
    let mut best: Option<i64> = None;
    for (from, to, lead) in ranges {
        for title in titles {
            let (title_from, title_to) = credit_prefix(title);
            let rows = statement
                .query_map([&from, &to, &title_from, &title_to], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, i64>(2)?,
                    ))
                })
                .map_err(|e| e.to_string())?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?;
            for (artist_key, printed, peak) in rows {
                let artist_matches = lead.is_none_or(|performer| {
                    main_performers(&artist_key).first() == Some(performer)
                });
                if artist_matches && is_subtitled_title(&printed, title) {
                    best = Some(best.map_or(peak, |current| current.min(peak)));
                }
            }
        }
    }
    Ok(best)
}

fn query(
    connection: &Connection,
    artist: &str,
    title: &str,
) -> Result<Vec<TrackChartPeak>, String> {
    if artist.trim().is_empty()
        || title.trim().is_empty()
        || artist.len() > 2048
        || title.len() > 2048
    {
        return Err("The selected track identity is invalid.".into());
    }
    let artist_key = catalog_chart_key(artist);
    let title_key = catalog_chart_key(title);
    // Library titles carry version suffixes ("Colour of Love (Massive version)")
    // that charts do not print, and collaborations are credited by their lead.
    // Like the stored chart ranks, try the exact identity first, then fall back.
    let base_key = without_parentheses(title).map(|base| catalog_chart_key(&base));
    let titles = std::iter::once(title_key.clone())
        .chain(base_key.filter(|base| !base.is_empty() && *base != title_key))
        .collect::<Vec<_>>();
    let artists = std::iter::once(artist_key.clone())
        .chain(
            main_performers(artist)
                .into_iter()
                .filter(|performer| *performer != artist_key),
        )
        .collect::<Vec<_>>();
    let performers = main_performers(artist);
    let mut peaks = Vec::new();
    for source in detail_sources(ChartKind::Singles) {
        let table = table_for(ChartKind::Singles, *source)?;
        if !table_exists(connection, table)? {
            continue;
        }
        let mut peak: Option<i64> = None;
        'lookup: for artist_key in &artists {
            for title_key in &titles {
                peak = connection.query_row(
                    &format!("SELECT MIN(rank) FROM {table} WHERE artist_key = ?1 AND title_key = ?2 AND rank > 0"),
                    [artist_key, title_key], |r| r.get(0),
                ).map_err(|e| format!("Could not read track chart peaks: {e}"))?;
                if peak.is_some() {
                    break 'lookup;
                }
            }
        }
        if peak.is_none() {
            peak = lead_credit_peak(connection, table, &performers, &titles)?;
        }
        // The same song also charts under its printed subtitle; keep the best run.
        if let Some(subtitled) =
            subtitled_chart_peak(connection, table, &artists, &performers, &titles)?
        {
            peak = Some(peak.map_or(subtitled, |exact| exact.min(subtitled)));
        }
        if let Some(peak) = peak {
            peaks.push(TrackChartPeak {
                label: if *source == ChartSource::Billboard {
                    "Billboard annual".into()
                } else {
                    source_label(*source).into()
                },
                peak,
                country: match source {
                    ChartSource::OfficialUk => "UK",
                    ChartSource::Billboard => "US",
                    _ => "NO",
                },
            });
        }
    }
    if table_exists(connection, "published_chart_books")?
        && table_exists(connection, "published_chart_entries")?
    {
        let book_start = peaks.len();
        // Keyed archives merge printed spellings (Hall & Oates vs Hall / Oates);
        // archives from older Music Library versions only match exact spellings.
        let keyed = published_identity_keys(connection)?;
        let identity = if keyed {
            "e.artist_group_key = ?1 AND e.title_key = ?2"
        } else {
            "e.artist = ?1 COLLATE NOCASE AND e.title = ?2 COLLATE NOCASE"
        };
        let mut attempts = Vec::new();
        if keyed {
            let group_artists =
                std::iter::once(artist_group_key(artist)).chain(main_performers(artist));
            for group_artist in group_artists {
                for title in &titles {
                    attempts.push((group_artist.clone(), title.clone()));
                }
            }
        } else {
            attempts.push((artist.trim().to_string(), title.trim().to_string()));
            if let Some(base) = without_parentheses(title.trim()) {
                attempts.push((artist.trim().to_string(), base));
            }
        }
        let mut statement = connection.prepare(&format!(
            "SELECT b.chart, MIN(CASE WHEN CAST(e.peak_position AS INTEGER) > 0 THEN MIN(e.position, CAST(e.peak_position AS INTEGER)) ELSE e.position END)
             FROM published_chart_entries e JOIN published_chart_books b ON b.id = e.book_id
             WHERE {identity} AND e.position > 0
             GROUP BY b.chart ORDER BY b.chart COLLATE NOCASE"
        )).map_err(|e| e.to_string())?;
        let mut found = false;
        for (artist, title) in attempts {
            let rows = statement
                .query_map([artist, title], |r| {
                    Ok(TrackChartPeak {
                        label: r.get(0)?,
                        peak: r.get(1)?,
                        country: "US",
                    })
                })
                .map_err(|e| e.to_string())?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?;
            if !rows.is_empty() {
                peaks.extend(rows);
                found = true;
                break;
            }
        }
        if keyed && !found {
            peaks.extend(lead_credit_book_peaks(connection, &performers, &titles)?);
        }
        if keyed {
            for subtitled in subtitled_book_peaks(connection, artist, &titles)? {
                match peaks[book_start..]
                    .iter_mut()
                    .find(|existing| existing.label == subtitled.label)
                {
                    Some(existing) => existing.peak = existing.peak.min(subtitled.peak),
                    None => peaks.push(subtitled),
                }
            }
            peaks[book_start..].sort_by_key(|peak| peak.label.to_lowercase());
        }
        let countries = published_chart_countries(connection)?;
        for peak in &mut peaks[book_start..] {
            peak.country = published_country(&countries, &peak.label);
        }
    }
    Ok(peaks)
}

pub(crate) fn load(artist: String, title: String) -> Result<Vec<TrackChartPeak>, String> {
    let connection = catalog::open_catalog(&catalog::default_catalog_path()?)?;
    query(&connection, &artist, &title)
}

/// Chart info's Hot 100 peak, to check `hot:` against it.
#[cfg(test)]
pub(crate) fn hot_100_peak(connection: &Connection, artist: &str, title: &str) -> Option<i64> {
    query(connection, artist, title)
        .unwrap_or_default()
        .into_iter()
        .find(|peak| peak.label == "Billboard Hot 100")
        .map(|peak| peak.peak)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn album_version_labels_are_not_recording_variants() {
        assert!(!is_recording_variant("Never Again (Album Version)"));
        assert!(!is_recording_variant("Song (LP Version)"));
        assert!(!is_recording_variant("Song (Single Version)"));
        assert!(!is_recording_variant("Song (Original Version)"));
        assert!(is_recording_variant("Song (Live)"));
        assert!(is_recording_variant("Song (Radio Version)"));
        assert!(is_recording_variant("Song (Remix) (Album Version)"));
    }

    #[test]
    fn combines_all_years_and_series_without_merging_other_recordings() {
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch("CREATE TABLE official_uk_single_chart_entries (artist_key TEXT, title_key TEXT, rank INTEGER);
            INSERT INTO official_uk_single_chart_entries VALUES ('artist','song',14),('artist','song',3),('other','song',1),('artist','song',0);
            CREATE TABLE billboard_single_chart_entries AS SELECT 'artist' artist_key, 'song' title_key, 153 rank;
            CREATE TABLE published_chart_books (id INTEGER, chart TEXT);
            INSERT INTO published_chart_books VALUES (1,'Radio Songs'),(2,'Radio Songs'),(3,'Mainstream Rock Tracks');
            CREATE TABLE published_chart_entries (book_id INTEGER, artist TEXT, title TEXT, position INTEGER, peak_position TEXT);
            INSERT INTO published_chart_entries VALUES (1,'ARTIST','Song',8,'4'),(2,'Artist','Song',2,'1'),(3,'Artist','Song',53,''),(1,'Artist','Song (Live)',1,'1'),(3,'Other','Song',1,'1');").unwrap();
        let peaks = query(&connection, "Artist", "Song").unwrap();
        assert_eq!(
            peaks
                .iter()
                .map(|p| (p.label.as_str(), p.peak, p.country))
                .collect::<Vec<_>>(),
            vec![
                ("Official UK", 3, "UK"),
                ("Billboard annual", 153, "US"),
                ("Mainstream Rock Tracks", 53, "US"),
                ("Radio Songs", 1, "US")
            ]
        );
        assert!(query(&connection, "Artist", "Missing").unwrap().is_empty());
    }

    #[test]
    fn published_uk_books_are_tagged_uk_and_match_through_printed_version_tags() {
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch("CREATE TABLE published_chart_books (id INTEGER, chart TEXT, book TEXT);
            INSERT INTO published_chart_books VALUES (1,'Mainstream Rock Tracks','1990_us_singles'),(2,'NME Singles Chart','1985_uk_singles'),(3,'Melody Maker Singles Chart','1985_uk_singles');
            CREATE TABLE published_chart_entries (book_id INTEGER, artist TEXT, title TEXT, position INTEGER, peak_position TEXT);
            INSERT INTO published_chart_entries VALUES
              (1,'Artist','Song',30,''),
              (2,'Artist','Song (Radio Edit)',12,'9'),
              (3,'Artist','Song',4,'');").unwrap();
        let peaks = query(&connection, "Artist", "Song").unwrap();
        assert_eq!(
            peaks
                .iter()
                .map(|p| (p.label.as_str(), p.peak, p.country))
                .collect::<Vec<_>>(),
            vec![
                ("Mainstream Rock Tracks", 30, "US"),
                ("Melody Maker Singles Chart", 4, "UK"),
            ]
        );
        // The subtitled print is found through the unkeyed exact lookup only when it matches;
        // a catalog without the yearly book column keeps every published chart US.
        connection
            .execute_batch("ALTER TABLE published_chart_books RENAME COLUMN book TO printed_book;")
            .unwrap();
        assert!(
            query(&connection, "Artist", "Song")
                .unwrap()
                .iter()
                .all(|p| p.country == "US")
        );
    }

    #[test]
    fn punctuation_matches_legacy_charts_without_changing_weekly_peaks() {
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch("CREATE TABLE official_uk_single_chart_entries (artist_key TEXT, title_key TEXT, rank INTEGER);
            INSERT INTO official_uk_single_chart_entries VALUES ('breathe','how can i fall',48),('other','how can i fall',1),('breathe','how can i fall live',1);
            CREATE TABLE ti_i_skuddet_chart_entries AS SELECT 'breathe' artist_key, 'how can i fall' title_key, 14 rank;
            CREATE TABLE billboard_single_chart_entries AS SELECT 'breathe' artist_key, 'how can i fall' title_key, 97 rank;
            CREATE TABLE published_chart_books (id INTEGER, chart TEXT);
            INSERT INTO published_chart_books VALUES (1,'Billboard Hot 100');
            CREATE TABLE published_chart_entries (book_id INTEGER, artist TEXT, title TEXT, position INTEGER, peak_position TEXT);
            INSERT INTO published_chart_entries VALUES (1,'Breathe','How Can I Fall?',24,'3');").unwrap();
        let peaks = query(&connection, "Breathe", "How Can I Fall?").unwrap();
        let actual = peaks
            .iter()
            .map(|p| (p.label.as_str(), p.peak, p.country))
            .collect::<Vec<_>>();
        assert!(actual.contains(&("Official UK", 48, "UK")));
        assert!(actual.contains(&("Ti i Skuddet", 14, "NO")));
        assert!(actual.contains(&("Billboard annual", 97, "US")));
        assert!(actual.contains(&("Billboard Hot 100", 3, "US")));
        assert_eq!(actual.len(), 4);
    }

    #[test]
    fn catalog_keys_fold_punctuation_accents_and_artist_ampersands() {
        assert_eq!(
            catalog_chart_key("  BÉYONCÉ & JAY-Z  "),
            "beyonce and jay z"
        );
        assert_eq!(catalog_chart_key("Æ Œ Ø Ð Þ Ł ß"), "ae oe o d th l ss");
        assert_eq!(catalog_chart_key("Don't  Stop… (Live)"), "don t stop live");
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch("CREATE TABLE official_uk_single_chart_entries (artist_key TEXT, title_key TEXT, rank INTEGER);
            INSERT INTO official_uk_single_chart_entries VALUES ('beyonce and jay z','deja vu',1);").unwrap();
        let peaks = query(&connection, "Beyoncé & Jay-Z", "Déjà Vu").unwrap();
        assert_eq!(peaks.len(), 1);
        assert_eq!(peaks[0].peak, 1);
        // A library version suffix falls back to the plain chart title, like the track badges.
        assert_eq!(
            query(&connection, "Beyoncé & Jay-Z", "Déjà Vu (Live)").unwrap()[0].peak,
            1
        );
        assert!(
            query(&connection, "Beyoncé & Jay-Z", "Déjà Vu Reprise")
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn keyed_published_archives_merge_printed_artist_spellings() {
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch("CREATE TABLE published_chart_books (id INTEGER, chart TEXT);
            INSERT INTO published_chart_books VALUES (1,'Billboard Hot 100'),(2,'Adult Contemporary');
            CREATE TABLE published_chart_identity (id INTEGER PRIMARY KEY, key_version INTEGER);
            CREATE TABLE published_chart_entries (book_id INTEGER, artist TEXT, title TEXT, position INTEGER, peak_position TEXT, artist_group_key TEXT, title_key TEXT);").unwrap();
        // Columns added by a migration but not yet keyed keep the exact-spelling lookup.
        connection
            .execute(
                "INSERT INTO published_chart_entries VALUES (1, 'Daryl Hall & John Oates', 'Kiss On My List', 2, '', NULL, NULL)",
                [],
            )
            .unwrap();
        let unkeyed = query(&connection, "Daryl Hall & John Oates", "Kiss On My List").unwrap();
        assert_eq!(unkeyed.len(), 1);
        assert_eq!(unkeyed[0].peak, 2);
        connection
            .execute_batch(
                "DELETE FROM published_chart_entries; INSERT INTO published_chart_identity VALUES (1, 1);",
            )
            .unwrap();
        for (book, artist, title, position) in [
            (1, "Daryl Hall John Oates", "Kiss on My List", 1),
            (2, "Daryl Hall / John Oates", "Kiss On My List", 4),
            (1, "Daryl Hall & John Oates", "Kiss On My List (Live)", 1),
            (2, "Electric Light Orchestra", "Kiss On My List", 1),
        ] {
            connection
                .execute(
                    "INSERT INTO published_chart_entries VALUES (?1, ?2, ?3, ?4, '', ?5, ?6)",
                    rusqlite::params![
                        book,
                        artist,
                        title,
                        position,
                        artist_group_key(artist),
                        catalog_chart_key(title)
                    ],
                )
                .unwrap();
        }
        let peaks = query(&connection, "Daryl Hall & John Oates", "Kiss On My List").unwrap();
        assert_eq!(
            peaks
                .iter()
                .map(|p| (p.label.as_str(), p.peak))
                .collect::<Vec<_>>(),
            vec![("Adult Contemporary", 4), ("Billboard Hot 100", 1)]
        );
    }

    #[test]
    fn version_suffixes_and_collaboration_leads_fall_back_after_exact_match() {
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch("CREATE TABLE official_uk_single_chart_entries (artist_key TEXT, title_key TEXT, rank INTEGER);
            INSERT INTO official_uk_single_chart_entries VALUES ('snap','colour of love',54),('snap','colour of love massive version',9),('john lennon','imagine',1);").unwrap();
        let peaks = query(&connection, "Snap!", "Colour of Love (Massive version)").unwrap();
        assert_eq!(peaks.len(), 1);
        assert_eq!(peaks[0].peak, 9);
        let peaks = query(&connection, "Snap!", "Colour of Love (Radio Edit)").unwrap();
        assert_eq!(peaks[0].peak, 54);
        let peaks = query(&connection, "John Lennon & Yoko Ono", "Imagine").unwrap();
        assert_eq!(peaks[0].peak, 1);
    }

    #[test]
    fn guest_credits_match_charts_printing_the_guest_as_a_co_lead() {
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch("CREATE TABLE billboard_single_chart_entries (artist_key TEXT, title_key TEXT, rank INTEGER);
            INSERT INTO billboard_single_chart_entries VALUES ('andy gibb and olivia newton john','i can t help it',143),('andy gibbons','i can t help it',1),('olivia newton john and andy gibb','i can t help it',2);
            CREATE TABLE published_chart_books (id INTEGER, chart TEXT);
            INSERT INTO published_chart_books VALUES (1,'Adult Contemporary');
            CREATE TABLE published_chart_identity (id INTEGER PRIMARY KEY, key_version INTEGER);
            INSERT INTO published_chart_identity VALUES (1, 1);
            CREATE TABLE published_chart_entries (book_id INTEGER, artist TEXT, title TEXT, position INTEGER, peak_position TEXT, artist_group_key TEXT, title_key TEXT);
            INSERT INTO published_chart_entries VALUES (1,'Andy Gibb & Olivia Newton-John','I Can''t Help It',30,'',  'andy gibb olivia newton john','i can t help it'),(1,'Andy Gibbons','I Can''t Help It',1,'','andy gibbons','i can t help it');").unwrap();
        let peaks = query(
            &connection,
            "Andy Gibb with Olivia Newton\u{2010}John",
            "I Can't Help It",
        )
        .unwrap();
        assert_eq!(
            peaks
                .iter()
                .map(|p| (p.label.as_str(), p.peak, p.country))
                .collect::<Vec<_>>(),
            vec![
                ("Billboard annual", 143, "US"),
                ("Adult Contemporary", 30, "US")
            ]
        );
        // A different artist who merely shares a name prefix never matches.
        assert!(
            query(&connection, "Andy Gib", "I Can't Help It")
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn chart_subtitles_merge_into_the_library_title_but_other_recordings_do_not() {
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch("CREATE TABLE official_uk_single_chart_entries (artist_key TEXT, title TEXT, title_key TEXT, rank INTEGER);
            INSERT INTO official_uk_single_chart_entries VALUES
              ('mike and the mechanics','SILENT RUNNING','silent running',61),
              ('mike and the mechanics','SILENT RUNNING (ON DANGEROUS GROUND)','silent running on dangerous ground',21),
              ('mike and the mechanics','SILENT RUNNING (LIVE)','silent running live',3),
              ('mike and the mechanics','SILENT RUNNING BLUES','silent running blues',2),
              ('mike and the mechanics','LOVE STORY (REMIX)','love story remix',1);
            CREATE TABLE billboard_single_chart_entries (artist_key TEXT, title TEXT, title_key TEXT, rank INTEGER);
            INSERT INTO billboard_single_chart_entries VALUES ('mike the mechanics','Silent Running (On Dangerous Ground)','silent running on dangerous ground',69);
            CREATE TABLE published_chart_books (id INTEGER, chart TEXT);
            INSERT INTO published_chart_books VALUES (1,'Billboard Hot 100'),(2,'Mainstream Rock Tracks');
            CREATE TABLE published_chart_identity (id INTEGER PRIMARY KEY, key_version INTEGER);
            INSERT INTO published_chart_identity VALUES (1, 1);
            CREATE TABLE published_chart_entries (book_id INTEGER, artist TEXT, title TEXT, position INTEGER, peak_position TEXT, artist_group_key TEXT, title_key TEXT);
            INSERT INTO published_chart_entries VALUES
              (1,'Mike + The Mechanics','Silent Running (On Dangerous Ground)',6,'6','mike the mechanics','silent running on dangerous ground'),
              (2,'Mike + The Mechanics','Silent Running (On Dangerous Ground)',1,'1','mike the mechanics','silent running on dangerous ground'),
              (1,'Mike + The Mechanics','Silent Running (Live)',1,'1','mike the mechanics','silent running live');").unwrap();
        let peaks = query(&connection, "Mike + The Mechanics", "Silent Running").unwrap();
        assert_eq!(
            peaks
                .iter()
                .map(|p| (p.label.as_str(), p.peak, p.country))
                .collect::<Vec<_>>(),
            vec![
                ("Official UK", 21, "UK"),
                ("Billboard annual", 69, "US"),
                ("Billboard Hot 100", 6, "US"),
                ("Mainstream Rock Tracks", 1, "US")
            ]
        );
        assert!(
            query(&connection, "Mike + The Mechanics", "Love Story")
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn missing_archives_are_empty_and_invalid_identity_is_rejected() {
        let connection = Connection::open_in_memory().unwrap();
        assert!(query(&connection, "Artist", "Song").unwrap().is_empty());
        assert!(query(&connection, "", "Song").is_err());
    }
}
