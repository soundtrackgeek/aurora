# Changelog

## [0.90.2] - 2027-01-02

### Changed

- The list of folders waiting for Music Library shows the reason Music Library 0.239.2 or later gives for refusing an album, names the track, and suggests a fix that fits it. It used to suggest checking Album Artist even when the cause was something else, such as a track's length.

## [0.90.1] - 2026-12-30

### Changed

- The release workflow now checks that the finished Windows installer contains both `aurora.exe` and `aurora-mcp.exe`, and publishes nothing if one is missing. Aurora falls back to `aurora.exe --mcp` without the separate program, so a missing file would otherwise go unnoticed.

## [0.90.0] - 2026-12-29

### Added

- The MCP server is now its own program, `aurora-mcp.exe`, installed beside `aurora.exe`. AI sessions connected to Aurora no longer show up as an `aurora.exe` that seems to have stayed open. The Assistant and the commands in the settings use it.

### Changed

- The installer closes `aurora-mcp.exe` before it updates or uninstalls Aurora.
- `aurora.exe --mcp` still works for clients that are already registered. Register Aurora again to switch them to `aurora-mcp.exe`.

## [0.89.2] - 2026-12-29

### Fixed

- Closing Aurora while the Assistant is still answering no longer leaves Claude Code or Codex, and the `aurora.exe --mcp` it started, running in the background. On Windows they also end if Aurora crashes or is ended from Task Manager.

### Changed

- The README explains why `aurora.exe --mcp` processes stay open while a Claude Code, Codex or T3 Code session is connected to Aurora.

## [0.89.1] - 2026-12-28

### Fixed

- **Artist Rank no longer mixes in soundtracks and scores**: the circled number on album covers, `arank:`, `afrank:`, `sort:arank` and `sort:afrank` counted every album by the artist, so an Elvis Presley studio album was pushed down by his film soundtracks. Scores are ranked only against the artist's other scores, soundtracks only against their other soundtracks, and all other albums against each other, as year Rank already does.

### Changed

- The Artist Rank tooltip says which of the artist's albums are compared.

## [0.89.0] - 2026-12-28

### Added

- `hot:` searches a song's best week on the Billboard Hot 100, with the same ranges and `yes`/`no` as the other chart fields. In Albums, `hot:1` finds albums with a song that was number one in any week, which `sbb:1` never did: `sbb:` reads Billboard's annual list. Songs are matched to the weekly chart with Chart info's rules, and each side of a double A-side such as "Come Together / Something" counts.

### Changed

- Song badges show the weekly Hot 100 peak as `HOT` instead of the annual Billboard rank as `BB`, so they compare with `UK`, `VG`, `TI` and `NT`. Songs that are only on Billboard's annual list, such as those from before the Hot 100 began in 1958, no longer have a US badge; Chart info still shows their annual rank. Album badges are unchanged.
- The search guide and field list explain that `sbb:` is Billboard's annual rank.

## [0.88.9] - 2026-12-27

### Fixed

- Publisher, year and rating playback queues now play the tracks of an album in disc and track order. Tracks with the same love and rating status were played in the order they were imported. Loved and higher-rated tracks still come first.

## [0.88.8] - 2026-12-27

### Fixed

- A whole-album stop in Sonic Journey now treats a zero disc number as disc 1, so the track keeps its place by track number. Publisher playback follows the same rule for missing and zero disc numbers when choosing which tracks fit in the queue.

## [0.88.7] - 2026-12-26

### Fixed

- A track without a disc number no longer jumps to the top of its album. Album pages, tag selections and playback queues now treat a missing or zero disc number as disc 1, as Aurora NG does.

## [0.88.6] - 2026-12-25

### Fixed

- Inbox **Fill track totals** can now correct release-wide totals on individual discs. Review the counts before replacing existing values. The open Tags panel refreshes after the change.

## [0.88.5] - 2026-12-25

### Added

- Added a "Current version" line to the top of the README. `npm run check:version` now fails when that line or the latest CHANGELOG entry does not match the app version.

## [0.88.4] - 2026-12-25

### Fixed

- **More multi-disc Discogs releases get disc numbers in the Album Auto-Tagger**: track positions such as `1.01`/`2.01`, `CD1-1`/`CD2-1` and `CD-1`/`DVD-1` now set Disc Number, Disc Total and each disc's track count. They are read as discs only when every track has such a prefix and the number of prefixes matches the number of discs Discogs lists.

## [0.88.3] - 2026-12-25

### Fixed

- **Disc total and Disc # for Discogs releases in the Album Auto-Tagger**: both fields stayed blank unless the Discogs track positions named a disc. A release that Discogs lists as a single CD, record, tape or download is now filled in as disc 1 of 1, as with MusicBrainz, so renamed tracks also start with `1-01`. Releases with several discs whose track positions do not show where each disc starts, such as a double LP with sides A to D, still leave the fields blank.

## [0.88.2] - 2026-12-23

### Changed

- **Releases are Windows only**: the release workflow no longer tests or builds on macOS. A shortage of GitHub's macOS runners had kept versions 0.87.0 to 0.88.0 from being published for Windows as well. Installed Mac copies keep working but get no further updates; **Check for updates** on a Mac reports an error.

## [0.88.1] - 2026-12-23

### Changed

- **Discogs label numbers are removed**: the number Discogs adds to tell labels with the same name apart, such as `Columbia (2)`, no longer appears in search results or in the Publisher tag.

### Fixed

- **Readable Tracks column in the Album Auto-Tagger**: the column was too narrow and cut off the comparison, as in "14 · ex…". It now fits text such as "16 · 2 missing" and scales with the font size setting.

## [0.88.0] - 2026-12-23

### Added

- **Track counts for Discogs releases in the Album Auto-Tagger**: Discogs' search results contain no track count, so Aurora now looks up each release's tracklist (up to 10, in parallel) and shows the count with the same exact, extra or missing comparison as MusicBrainz. Release ranking uses it too: Discogs releases no longer always sort below MusicBrainz ones. Looked-up releases are kept in memory for an hour, so repeating a search or opening a release does not download them again. Aurora stays within Discogs' limit of 60 requests a minute; a release it could not look up shows "—".

### Changed

- **Discogs artist numbers are removed**: the number Discogs adds to tell artists with the same name apart, such as `Sam Smith (12)`, no longer appears in search results or in the album artist tag. It is removed from every artist in a joint credit.

## [0.87.1] - 2026-12-23

### Changed

- **All failed Inbox conversions are listed**: after a conversion run, **Failed conversions** shows every album that failed with the reason for each failed track, instead of only the first error. **Select failed albums** selects them across all monitored folders so they can be retried. The list stays until it is dismissed or a new run starts.

### Fixed

- **Inbox conversion checks the MP3's length against the source**: a truncated FLAC or APE file could decode partway, pass verification as a shorter MP3, and have its source deleted. The MP3 must now match the length stated in the source's header within 0.5 seconds; otherwise the MP3 is discarded and the source kept. A source whose length cannot be read is not converted.

## [0.87.0] - 2026-12-22

### Added

- **Batch lossless conversion in Inbox**: selecting several albums turns the inspector's convert button into **Convert N albums to 320 kbps MP3**. Albums that are already MP3 are skipped. Albums are converted one at a time with the same per-track verification before each source is deleted, and a failed album or track does not stop the others. A banner shows the current album and offers **Stop after this album**. The run continues when you leave the Inbox page, and its result is shown when you return.

## [0.86.11] - 2026-12-20

### Changed

- **Sound descriptor album rollups read the catalog incrementally**: the background `aurora-sound-descriptors` pass rebuilt its album rollups by reading every catalog track's file path and album (`SELECT file_path, filename, album_id FROM tracks`) whenever anything changed, including every minute while Music Library was still analyzing audio. The `catalog.slow_query` log caught that read holding a catalog snapshot for 50 seconds. The new `src-tauri/src/sound_catalog.rs` keeps the catalog's path-to-album map in memory and reads the catalog only when its structural import revision changes, and then only what changed: rows above the highest id seen (`tracks.id` is `AUTOINCREMENT`) and, when the row count shows removals, the narrow `idx_tracks_album_id` index instead of the wide track rows. A full rebuild happens at startup and once a day, which also catches renamed files. Every catalog read is a statement of at most 20,000 rows, so none holds a snapshot long enough to block Music Library's backup checkpoint, and a pass paused for foreground work resumes where it stopped. On the real 1.13-million-track catalog, a rollup for new descriptors alone now takes 1.75 s with no catalog read, a new revision 1.9 s, and a full rebuild 2.4 s. The 74,241 album rollups are identical to before.

## [0.86.10] - 2026-12-20

### Fixed

- **Chart badges no longer scan every track**: `query_catalog_kind_rankings` in `src-tauri/src/charts.rs` looked tracks up with `WHERE CAST(id AS TEXT) IN (...)`, which hides the integer primary key and made SQLite walk all 1.1 million tracks for each batch of chart badges. The `catalog.slow_query` log recorded these reads holding a catalog snapshot for up to 305 seconds during a **Move to Inbox**, longer than any other Aurora query. Track ids (already checked to be digits) are now bound as integers to `WHERE id IN (...)`, so each one is a rowid lookup. A test checks that the query plan has no `SCAN`.

## [0.86.9] - 2026-12-20

### Changed

- **Cached library overview totals**: `query_snapshot` in `src-tauri/src/catalog.rs` now reuses the songs, albums, artists and genres totals until the catalog's completed-import revision changes (it also covers artist identity changes), with a 10-minute safety limit for catalog writes that complete no import run. Counting every track (about 1.7 s cold on a 1.1-million-track catalog) and every distinct album artist (about 0.8 s) on each refresh took up to 8 seconds on a busy disk, and the new `catalog.slow_query` log caught that read holding a catalog snapshot while Music Library waited to back up for **Move to Inbox**. Loved and rated counts use their own indexes (6 ms and 107 ms) and are still read live, with Aurora's pending tag overlays applied as before.

## [0.86.8] - 2026-12-20

### Fixed

- **macOS CI failure in `catalog_trace` tests**: `profiles_statements_on_catalog_connections_only` installed the profiler with a Windows-style catalog path. On macOS, backslashes are not path separators, so the path had no `music-library.sqlite3` file name and no catalog connection was profiled. The test now uses a native temporary path. Real catalog paths come from the platform and were not affected.

## [0.86.7] - 2026-12-20

### Added

- **Slow catalog read diagnostics**: Aurora now profiles every connection it opens to Music Library's catalog (`src-tauri/src/catalog_trace.rs`, registered once at startup through SQLite's auto-extension hook, so every open path is covered). Any statement that keeps its read snapshot for at least 2 seconds, from its first step until it is reset (including time spent handling rows), is written to `aurora-timing.jsonl` as a `catalog.slow_query` event. Each event records the thread name, the time held, full-table-scan steps, sorts, automatic indexes, VM steps, and the statement's SQL with collapsed whitespace (bound values are not logged). Long reads like these block Music Library's pre-backup checkpoint and stalled **Remove Album** and **Move to Inbox**; the events identify the query responsible. Other Aurora databases are not profiled.

## [0.86.6] - 2026-12-20

### Fixed

- **Slow quoted exact album/track searches (e.g. `album:"animal"`)**: `push_album_search_predicates` and `push_track_search_predicates` in `src-tauri/src/catalog.rs` now prefilter exact quoted text searches through `track_search_fts` and `temp.aurora_live_genre_fts` (via `live_genres::fts_matches_where`) and evaluate `search_fold_eq` directly against the FTS5 content columns instead of performing a full-table scan over all 1.13M rows in `tracks`. Folded tokens are expanded back to the non-decomposing Latin characters that SQLite FTS5's `unicode61` tokenizer does not fold (`æ`, `œ`, `ß`, `þ`, `ø`, `ð`, `đ`, `ł`, `ı`), keeping accent-free exact matching intact (e.g. `album:"agaetis byrjun"`, `album:"drommesang"`, `album:"strasse"`, `title:"saeglopur"`), while punctuation-only values safely fall back to the direct predicate.

## [0.86.5] - 2026-12-12

### Changed

- **Faster, lower-contention album cover loading**: cover lookups (`resolve_cover_archive_entry` and `embedded_cover_candidates` in `src-tauri/src/catalog.rs`) now open lightweight read-only catalog connections (`open_catalog_for_lookup`) instead of attaching the sonic analysis, sound descriptor, and Disc Total databases and creating temporary search views on every cover request.
- **Parallel cover cache I/O with throttled mtime persistence**: `CoverCache::read` and `CoverCache::store` in `src-tauri/src/cover_cache.rs` now perform thumbnail file reads, temporary staging writes, and `mtime` updates outside the shared cache-index mutex, and throttle on-disk `mtime` writes to at most once every 60 seconds per thumbnail while still updating in-memory LRU order on every hit — preventing cover workers from serializing behind each other under disk contention.

## [0.86.4] - 2026-12-12

### Fixed

- **Album Auto-Tagger "Choose unmatched file" list did not open**: the per-track file chooser for unresolved release tracks is now an in-page list (`UnmatchedFilePicker`, shown in the browser top layer through the Popover API) instead of a native `<select>`, whose OS popup could fail to open inside the desktop WebView. It ranks unmatched files by title similarity to the release track, shows each file's disc and track number, and supports the arrow keys, Home/End and Escape (which closes only the list, not the tagger).
- **Annotated local titles left unmatched**: the Auto-Tagger now runs a second matching pass that ignores bracketed annotations, so local tracks such as `Wastelands Loader (From "the Last Ninja")` match a release's plain `Wastelands Loader` automatically (shown as **Likely match**). Duplicate core titles are still resolved by disc and track number, then duration, and a plain title and its annotated twin (`Wastelands` / `Wastelands (Live)`) still match exactly when the release lists both. Untagged files fall back to their filename without the extension and leading track number.
- **Multi-disc proposals**: the suggested file for an unresolved release track now requires the same disc as well as track number (releases restart numbering per disc), and otherwise proposes a clearly best title match.

## [0.86.3] - 2026-12-10

### Fixed

- **6.1 GB full-table catalog scans in `file_observations::refresh`**: added `CROSS JOIN` to the `REFRESH_CANDIDATES_SQL` lookup in `src-tauri/src/file_observations.rs` so SQLite drives from the small pending/observed track set by primary key (`<1 ms`) instead of scanning all 1.13M rows of `music-library.sqlite3` on every album detail refresh, genre refresh, and catalog view load — eliminating multi-minute I/O stalls during browsing and album tag saves.
- **Stale file-observation pruning**: `file_observations::refresh` now prunes stale `aurora-file-observations.sqlite3` rows whose catalog `import_run_id` has moved on (while keeping current observations and still-cataloged missing-file records), preventing unbounded cache growth and thousands of wasted lookups on every view load.
- **Continuous 5-second `PRAGMA quick_check` I/O storm in `aurora-state-sync`**: periodic background state-sync polls now read local metadata directly from `StateStore`, cache validated OneDrive snapshots keyed on file size, mtime, and SQLite's 100-byte header (`file_change_counter`), and skip background ticks while foreground tag edits or Music Library bridge calls are active — avoiding ~143 MB of full SQLite integrity scans every 5 seconds while still re-validating immediately whenever the remote file changes or before publishing.
- **Tag Editor stalled in "Saving N MP3s…" behind pending catalog refreshes**: `TagEditor` no longer blocks saving or auto-renaming an album on an unrelated `onCatalogSync` refresh when the MP3 write is already projected locally (`pending`/`blocked`) or an auto-rename is about to sync and relocate the folder.

## [0.86.2] - 2026-12-10

### Fixed

- **Disc Total pending refresh past 2,000 tracks**: `disc_totals::refresh_pending` now processes pending folders deterministically in `filename` order, saves partial progress if paused, and tracks a resume cursor per unfinished folder instead of marking all queued folders as checked after the first 2,000 tracks. Large multi-folder or single-folder tag edits past track 2,000 now resume on the next slice so `disc:` search picks up every edited file.

## [0.86.1] - 2026-12-10

### Changed

- **Best-first direction for `sort:score..` and `sort:fscore..`**: `sort:score..` and `sort:fscore..` now order highest Album Score first (matching `sort:score` / `sort:fscore` and the best-first convention of `sort:rank..`, `sort:frank..`, `sort:arank..`, and `sort:afrank..`), while `sort:..score` and `sort:..fscore` order lowest Album Score first.

## [0.86.0] - 2026-12-10

### Added

- **Sort Albums by Album Score**: added `sort:score` / `sort:..score` (highest first) and `sort:score..` (lowest first), plus `sort:fscore` / `sort:..fscore` / `sort:fscore..` for 100%-rated albums only (placing albums still being rated and unrated albums last), including live rating edits and keyset pagination. Useful for comparing solo and collaboration albums head-to-head (for example `aartist:Hans Zimmer AND sort:fscore`).

### Fixed

- **Split-artist search totals**: `filtered_row_count` now projects SQL through `artist_identity::project_sql` so Songs and Artists `total_count` headers match the returned rows when searching `arank:` or `afrank:` on catalogs with disambiguated same-name artists.

## [0.85.1] - 2026-12-09

### Fixed

- **Sound descriptor background I/O storms after tag edits**: `aurora-sound-descriptors` now tracks structural catalog imports (track/album additions and removals) instead of rebuilding on every metadata-only tag sync, only runs schema initialization once, yields immediately during foreground tag edits or Music Library bridge calls, and computes album rollups via three sequential scans joined in memory instead of a three-database nested-loop SQL join against the multi-gigabyte catalog.
- **Mid-batch Music Library sync race during album tag saves**: background `aurora-library-sync` retries now wait until active foreground tag edits release the edit gate, preventing premature mid-batch `syncExistingFolders` runs that forced duplicate syncs before album renames.
- **Disc Total background scan contention**: `aurora-disc-totals` now runs in gentler slices (`1s` every `5s`), pauses immediately during foreground tag edits or bridge operations (along with `aurora-tag-reconciliation`), skips opening databases while resting, skips re-reading unchanged pending/blocked folders every 10 seconds, remembers completed catalog fill revisions across restarts, uses prepared lookups, and updates cached paths immediately on album renames.

## [0.85.0] - 2026-12-08

### Added

- **Circled Artist Rank on album covers**: the top-left corner of album covers now shows the album's place by Album Score among all albums from the same artist (across all years and genres), matching Aurora NG 0.34.0. It stays hidden until at least one track is rated, appears in white while provisional (placed among the artist's fully rated albums without pushing finished albums down) and in green once every track is rated, and updates live as ratings change.
- **Search and sort by Artist Rank**: search Albums, Songs (the containing album), and Artists with `arank:` (provisional or final) and `afrank:` (final 100%-rated albums only), including ranges such as `afrank:3..5` and `afrank:..3`. Sort Albums with `sort:arank`, `sort:..arank`, `sort:afrank`, and `sort:..afrank` (for example `aartist:Hans Zimmer AND sort:afrank`).

## [0.84.1] - 2026-12-01

### Changed

- Documented in `AGENTS.md` that tasks touching Aurora NG must also tag and push its GitHub Release (`vX.Y.Z`) after `master` CI completes.

## [0.84.0] - 2026-12-01

### Added

- Search Albums, Songs, and Artists by Music Library's TMDB movie and TV score credits with `actor:`, `director:`, `writer:`, `screenplay:`, `creator:`, and `book:yes` / `book:no`. Unquoted names use accent- and case-insensitive word-prefix matching (`director:scott`, `actor:sylvester stallone`), while quoted names match the full name (`writer:"george lucas"`).
- Group Albums and Songs by TMDB score credits with `group:actor`, `group:director`, `group:writer`, `group:screenplay`, `group:creator`, and `group:book` (using the top-billed credit per album, with unmatched albums placed last).

## [0.83.4] - 2026-11-30

### Changed

- `cr:` with a single percentage now matches that exact rating completeness (`cr:100` matches only 100% rated albums, `cr:85` only 85%). Use `cr:..85` or `cr:0..85` for 0–85%.

## [0.83.3] - 2026-11-30

### Fixed

- Formatted Aurora's updated Album Score Rust modules (`ratings.rs`, `remote_affinity.rs`) to pass `cargo fmt --check` and CI release verification.

## [0.83.2] - 2026-11-30

### Changed

- Updated Aurora's live, rolling, Ratings Studio, and remote-affinity **Album Score** calculations to match Music Library 0.222.0's density × log-volume formula: `((effective_album_rating * 0.5) + (ae_ratio * 100) + (tmoe_minutes * 0.3)) / 10 + (loved_tracks / total_tracks) * ln(1 + loved_tracks) * 30`.

## [0.83.1] - 2026-11-28

### Added

- **Settings → Metadata → Disc Total scan** shows how far the background Disc Total read behind `disc:` has come: files read out of the catalog, a percentage and progress bar, an estimate of the time left while reading, and whether the scan is checking for changes, up to date, or paused in Network or Laptop Mode.

## [0.83.0] - 2026-11-28

### Added

- Search Albums, Songs and Artists by the Disc Total tag with `disc:`: `disc:3` finds three-disc albums, `disc:2..` two or more, `disc:0` an explicit total of 0 and `disc:none` a blank Disc Total. Aurora reads Disc Total from the MP3 files in the background, because Music Library's catalog does not store it; the first pass over a large library takes a few hours, and files that have not been read yet match no `disc:` term.

## [0.82.0] - 2026-11-28

### Added

- Search Albums, Songs and Artists by the rename icon with `rename:yes` (folder or track files not named after the tags) and `rename:no` (everything else, including albums that cannot be checked). The search uses the same naming check as the icon on the album card.
- **Rename N albums** in the Albums toolbar renames every selected album that shows the rename icon, next to **Remove N albums**. Selected albums that are already named after their tags are skipped.

## [0.81.0] - 2026-11-27

### Added

- Search Albums, Songs and Artists by album Rank with `rank:` (the Rank on the album card, provisional ranks included) and `frank:` (final ranks only, for fully rated albums), such as `frank:1`, `rank:..3` or `frank:1 AND genre:scores`.
- Sort Albums by Rank with `sort:rank` and `sort:frank`: every #1 album first, from every year and every pool, then the #2s, with equal ranks ordered by Album Score. `sort:..rank` and `sort:..frank` reverse the order. Albums without a Rank, or without a final Rank for `sort:frank`, come last.

### Fixed

- The search field suggestions show "Album artist’s origin", "varèse" and "0–5" instead of garbled characters.

## [0.80.0] - 2026-11-24

### Added

- Accept **Play in Aurora** and **Queue in Aurora** requests from Music Library 0.220.0 or later on cold and warm launches.
- Added **Open album in Music Library** to the Aurora album inspector.

## [0.79.0] - 2026-11-24

### Added

- **Universe** ranks its artist planets by registered plays across available devices, with 90-day and all-time views.
- Four home shelves let you resume the saved queue, finish ratings on albums close to a final year Rank, open recent Inbox imports, and rediscover loved or five-star tracks last heard at least a year ago.

## [0.78.6] - 2026-11-23

### Added
- Open **Syntax** beside catalog search for field examples and clickable field, genre, country and sound completions. Inline hints flag common syntax issues while typing.

### Fixed
- Enter runs the pending catalog search immediately. Complete queries start after 450 ms of inactivity.

## [0.78.5] - 2026-11-23

### Fixed
- Album cards no longer cut off Rank when an Album Score passes 100. The rating stars moved up beside the track count and length ("10 tracks · 37:13 · ★★★★½"), so the bottom line holds only Score and Rank. The year, genre and publisher line and the tracks line now use short `·` separators instead of long dashes.

## [0.78.4] - 2026-11-23

### Fixed
- Searches ignore accents everywhere. The plain-text filter in Artists now finds Günther for `gunther` and Tiësto for `tiesto`, as word searches in Songs and Albums already did, and exact quoted values such as `aartist:"tiesto"` or `album:"agaetis byrjun"` match their accented spelling. Quoted values and the Artists filter also treat `ø`, `æ`, `ß` and `ł` as `o`, `ae`, `ss` and `l`. The browser preview's search does the same.

## [0.78.3] - 2026-11-23

### Changed
- Rank now counts only fully rated albums (every track rated, 100% complete), matching the Album Score chart. An album still being rated is placed among the finished albums of its year, so its Rank moves live as you rate it, but it never pushes a finished album down until it is finished itself.
- Rank turns green once every track of the album is rated, so a final Rank stands apart from a provisional one. Hovering over a provisional Rank says so.

## [0.78.2] - 2026-11-22

### Fixed
- A multi-album removal now also retries an album when Music Library's preview finds the catalog locked ("database is locked … (databaseBusy)"), not only when the removal itself does, and when another Music Library process holds the album workflow. Retries now wait 5, 15, 30 and 60 seconds. The cause was Music Library's background maintenance after each removal (smart playlist refresh and catalog optimize), which wrote to the catalog without making Aurora wait. Music Library 0.218.4 fixes that at the source, so with it these retries should rarely be needed.

## [0.78.1] - 2026-11-22

### Fixed
- Album cards show the Album Rating as stars only, without the number, so the stars, Score and Rank fit on one line at every card size. On narrow cards the number used to overflow onto the Score. Hovering over the stars shows the exact rating, and Album Detail still shows it next to the stars.

## [0.78.0] - 2026-11-22

### Added
- **Rank** on album cards and in Album Detail, after the Album Rating and Score: the album's place by Album Score among the albums of its original year (`Rank 1` is the year's highest score). Only the Album Score counts, never the Album Rating. Albums under the Scores umbrella are ranked only against other scores, Soundtrack albums only against other soundtracks, and everything else against the rest of the library without scores and soundtracks. Equal scores share a rank. Rank reads saved rating and genre edits that Music Library has not caught up with yet, so it moves with the Score: after a rating change, every album of that year on screen is ranked again.

## [0.77.2] - 2026-11-21

### Changed
- Releases publish sooner. The release workflow now runs the verification gate (lint, frontend and release-asset tests, frontend build, `cargo fmt`, Clippy and Rust tests) in its own Windows and macOS jobs, alongside the installer builds, instead of before them in the same job. Publishing still waits for every verification and build job to pass.
- The Rust build caches in CI and the release workflow no longer include rust-cache's environment hash. That hash covers every Rust toolchain on the runner image, so the macOS image's update to a newer preinstalled Rust (1.100.0) dropped the macOS cache and the 0.77.1 release compiled from scratch in 52 minutes instead of about 15. The pinned `rust-toolchain.toml` is still part of the cache key.

## [0.77.1] - 2026-11-21

### Fixed
- Removing several albums no longer stops when Music Library is still settling the previous album. Music Library writes a large catalog backup for each removal; right after a commit, the next album's backup could find the database busy and fail with "Music Library database is locked by another operation". No files are removed in that case: the verified copy is deleted and the source stays. Aurora now waits and retries that album with a fresh preview, after 5, 15 and 30 seconds, and the progress card says it is waiting. Any other failure still stops the batch at once.

## [0.77.0] - 2026-11-20

### Added
- Remove several albums at once. Select albums in Albums with Ctrl+click or Shift+click, then use **Remove N albums** in the toolbar, or **Remove N Albums** in the Album inspector when the open album is part of the selection. One confirmation lists every album, with its track count. Music Library keeps a single pending plan and a removal plan holds one album, so Aurora previews and applies each album in turn: every copy to `D:\MUSIC_NOT_ALBUMS\` is verified before the catalog changes and the original folder is removed. Each removed album leaves the Albums view as it goes, and the catalog refreshes once at the end. The progress card names the album being moved and offers **Stop after this album**. If an album is blocked or fails, the batch stops there and the remaining albums are not touched. A single selected album still opens the usual preview with its source and destination folders.

## [0.76.2] - 2026-11-19

### Fixed
- Genre suggestions in the Tags editor (sidebar, context dialog and Inbox) and the Album Auto-Tagger match the start of each typed word again, so `alt dan` finds Alternative Dance. The fields used the web engine's built-in `<datalist>` matching, which a WebView2 update narrowed to whole-substring matches. Aurora now has its own suggestion list: exact and leading matches come first, then word-start matches, then other substrings. Case and accents are ignored, and arrow keys, Enter, Escape and mouse clicks work. The Down arrow in an empty field lists every genre.

## [0.76.1] - 2026-11-18

### Fixed
- The Inbox Album Auto-Tagger now recognises a multi-disc Discogs release whose discs are headed sections numbered from 1 each time (for example the 2CD *Lighthouse On The Shore / East Jesus*). Before, every track got no Disc Number, both discs were tagged as tracks 1–10, and merging the disc folders failed with "Add a Disc Number tag to … before merging this multi-disc release". Restarting numbering, or a vinyl side that goes back to A, now starts the next disc, and each disc gets its own track total. A double LP lettered A–D is still one sequence.
- When the chosen release has no disc numbers at all, tracks in a multi-folder selection take their Disc Number and Disc Total from the order of the selected disc folders.

## [0.76.0] - 2026-11-18

### Added
- `svg:` searches the VG-lista singles chart, like `sbb:`, `suk:`, `sti:` and `snt:`. In Albums, an album matches when one of its tracks charted as a single on VG-lista in the range, so `year:1985 AND svg:..10` finds 1985 albums with a top-ten VG-lista single; `vg:` still searches the album chart. In Songs it matches the song's own VG-lista rank, like `vg:`.

## [0.75.0] - 2026-11-17

### Added
- Published weekly charts have the period controls the other weekly sources have: preset periods, a custom From/To Year and Week (or Month) range with Apply range, and Advanced filters. A range can span several years, so for example the Billboard Hot 100 can be ranked over 1985–1994; the In Library and Not In Library filters work on ranges too.

### Changed
- The Year chart tab on Published weekly reads Period chart while a custom range is applied, and period chart titles show the range, such as "Billboard Hot 100 · 1984 W10 – 1986 W20".

## [0.74.0] - 2026-11-17

### Changed
- The genre check by sound knows Rate Your Music's genre list (`src-tauri/data/rym-genres.csv`). A Rate Your Music subgenre is checked once three albums carry it, instead of 30: each album is compared with the genre's other albums, so Secret Garden's Neoclassical New Age albums are now checked. A subgenre on at least 10 albums can also be suggested. Genres that are not Rate Your Music genres still need 30 albums.
- Every Rate Your Music main genre counts as broad: albums tagged Ambient, New Age, Darkwave, Easy Listening or Singer-Songwriter are refined to a specific genre, and those genres are never suggested.
- For a genre on fewer than 30 albums, the evidence says how many, as in "88% of the 8 Neoclassical New Age albums".
- The message for an album that is not checked explains the new limits.

## [0.73.0] - 2026-11-17

### Added
- Charts → Singles shows every singles chart from Music Library's Published Charts, not only the US ones: the 20 UK series (Official UK Singles Chart, NME, Melody Maker, Record Mirror, Disc, Audio Streaming, Official Digital Download and others) sit beside the 88 US series. The Chart list groups them by country, and Find a chart also matches `UK` or `US`.
- UK published charts are matched to library songs, so the In Library and Not In Library filters, play buttons and Play this chart work on them.
- Double A-sides printed as "Side A / Side B" match the first side found in the library when no track carries the full printed title, on US and UK charts alike.

### Changed
- The "US weekly" source is now called "Published weekly".

## [0.72.0] - 2026-11-17

### Added
- `sbb:`, `suk:`, `sti:` and `snt:` search the Billboard, Official UK, Ti i skuddet and Norsktoppen singles charts. In Albums, an album matches when one of its tracks charted as a single in the range, so `year:1990 AND sti:5..10` finds 1990 albums with a track that peaked between 5th and 10th place on Ti i skuddet; `no` finds albums none of whose tracks charted. In Songs they match the song's own singles rank, like `bb:`, `uk:`, `ti:` and `nt:`. See [Singles charts on Albums](docs/search.md#singles-charts-on-albums).

## [0.71.0] - 2026-11-17

### Added
- The seek bar's waveform is coloured by sound from Music Library's per-second timelines: by brightness (blue dull, gold bright, the default) or stereo width (orange narrow, cyan wide). The palette button at the end of the seek bar switches between them and the plain gradient, and Aurora remembers the choice. Tracks without a current timeline keep the plain waveform.
- Faint ticks on the waveform mark where the sound changes, at least 10 seconds apart.
- **Skip intro** appears on tracks of two minutes or more that open with at least 30 quiet seconds (6 dB or more below the track's median level). It jumps to where the main part starts, marked on the waveform, and goes away once playback is past it. About 3% of tracks have one. See [docs/seek-bar.md](docs/seek-bar.md).

## [0.70.0] - 2026-11-16

### Added
- Review genre changes lists each genre-check album's close genres: the three other genres it sounds most typical of, such as "New Wave 93%" (closer to New Wave's average sound than 93% of New Wave albums). The genre field offers them as suggestions.
- Checking chosen albums from the right-click menu opens every checked album in the review. Albums that fit their genre show "Fits its genre", keep it and start unticked, so a borderline album can be moved to one of its close genres. For one album, the menu message names them: "Sounds like its genre. Next closest: New Wave, Synthpop."

### Changed
- The genre check by sound is faster: about 8 seconds for 73,000 albums, from 10 to 20. Nearest-album searches compare albums in cache-sized blocks, and evidence songs are read on several threads.

## [0.69.0] - 2026-11-16

### Added
- **Check genre by sound** in the right-click menu of albums checks one album, or every selected album, against the whole library with the same rules as Genres → Check genres by sound. Albums whose sound fits another genre open in Review genre changes. The menu message says what happened to the rest: "Sounds like its genre", not checked (a score genre, another genre that is not a sound, or a genre on fewer than 30 albums) or not analyzed yet. Up to 500 albums at a time.

### Changed
- Genres → Check genres by sound and the new menu item share one command, which now also reports how many albums were checked, fit their genre, were left alone or have no analyzed tracks.

## [0.68.0] - 2026-11-16

### Added
- **Genres → Check genres by sound** finds albums whose genre tag does not match their sound and opens them in Review genre changes. It flags albums that sound clearly more like another of your genres than their own (tag errors), and suggests a specific genre for albums tagged with a broad one such as Rock or Pop, from the genre most of their 15 nearest-sounding albums carry. It only suggests genres you already use on at least 30 albums. It never checks or suggests score genres named after a kind of film or game, Soundtrack, Trailer, Christmas Music or Children's Music. It never suggests broad genres or a less common spelling of another genre, such as Rock And Roll beside Rock & Roll. It needs Music Library's audio analysis and takes 10 to 20 seconds for 73,000 albums. See [docs/genre-check.md](docs/genre-check.md).
- Review genre changes shows each finding's confidence, why it was flagged, and up to three songs of the suggested genre that sound most like the album. Medium-confidence albums start unticked.

### Changed
- The review dialog's label reads "Genre review" instead of "AI assistant", since changes can now come from Aurora itself.

## [0.67.0] - 2026-11-16

### Added
- AI assistants can hear the library. `describe_sound` says what up to 25 albums and 50 tracks sound like: their sound descriptors, the percent of an album's tracks with each, and, given a description in words, how well each fits it as a percentile of the whole library. `tracks_like` lists the tracks or albums that sound most like one, the same matches as Sounds like, narrowed by an Aurora search such as `cr:0` for unrated albums. Both work in the Assistant panel and from Claude Code or Codex in a terminal, and return no file paths or audio hashes.
- The Assistant panel suggests "Find unrated albums that sound like Vangelis in the 1980s."

## [0.66.0] - 2026-11-16

### Added
- `vibe:` in the search box finds music that sounds like a description in your own words, such as `vibe:"dark ambient drone"`, and combines with every other field: `vibe:"dark ambient drone" AND year:1990..1999 AND cr:..50`. It keeps the best-fitting 2% of tracks in Songs and of albums in Albums and Artists, comparing each album as the average of its tracks.
- `sort:vibe` puts the best fit to the query's first `vibe:` description first, in Songs and Albums.
- Music Library's CLAP worker (Music Library 0.216.0 or newer) reads each new description once, in about a second; Aurora saves the result in `aurora-sound-descriptors.sqlite3`, where Aurora NG can read it too. The sound descriptor pass now also keeps an average embedding per album there (about 100 MB for 73,000 albums).

## [0.65.0] - 2026-11-16

### Added
- `sound:` in the search box finds music by what it sounds like: `orchestral`, `choir`, `strings`, `piano`, `guitar`, `synth`, `hybrid`, `ambient`, `percussion`, `chiptune`, `jazz` or `vocals`, as in `genre:scores AND sound:synth AND year:1980..1989` or `genre:"video game" NOT sound:chiptune`. Songs checks each track; Albums and Artists need the descriptor on at least a third of an album's tracks.
- `group:sound` puts Songs and Albums under their most likely descriptor, such as "Choir" or "Synth"; tracks without one go under "No sound descriptor".
- Descriptors are estimated from Music Library's CLAP sound search results (Music Library 0.216.0 or newer) by a small built-in model, with no audio model in Aurora. A background task keeps `aurora-sound-descriptors.sqlite3` in Aurora's data folder up to date; the first pass over a million tracks takes a few minutes, later ones only read new results. [docs/sound-descriptors.md](docs/sound-descriptors.md) explains the method, its accuracy and how to retrain it with `scripts/train-sound-descriptors.py`.

## [0.64.0] - 2026-11-15

### Added
- The Assistant in Aurora can search and read the web, as Claude Code and Codex do in a terminal, for example to find the genre, label or year of an obscure album. It is told to prefer Discogs, MusicBrainz, Bandcamp, AllMusic, RateYourMusic and Wikipedia, to name its sources, and to say what comes from the web and what from the library. **Settings → Connections → AI assistant → Let the assistant search the web** turns it off; it is on by default.
- The panel shows web searches and page reads as steps, and its header says "Web" while it is on. A new suggestion looks up the open album's genre.

### Changed
- Claude Code in Aurora gets only its `WebSearch` and `WebFetch` tools besides Aurora's (still no files or shell), and Codex runs with `web_search="live"`. With the switch off, both stay offline as before.

## [0.63.0] - 2026-11-15

### Added
- AI assistants can control Aurora, from the Assistant panel or from Claude Code and Codex in a terminal. Turn on **Settings → Connections → AI assistant → Let AI assistants control Aurora** (off by default; it needs library access). `show_in_aurora` opens Songs, Albums or Artists in the running app with a search query, and `propose_genre_changes` sends genre changes for review.
- **Review genre changes** opens when an assistant sends changes. It shows each album's current genre tags with track counts and marks tags that hold several genres. Untick albums or edit a genre, then **Write genre** applies it to every track of the album through the album tag editor's verified path and queues the Music Library sync. Nothing is written until you apply it, failed albums can be tried again, and **Dismiss** skips the rest. The Assistant panel shows how many albums are waiting.
- `albums_with_multiple_genres` finds albums that break a one-genre-per-album rule in their tags as written: tags such as `Electro; Dance`, or tracks whose tags differ. It suggests the genre listed first on most tracks. `proposal_status` reports what happened to a proposal.
- `genres:` in the search box counts genres in the raw genre tags. A single number is exact, so `genres:1` finds albums with one genre and `genres:2..` finds albums with more; Songs counts each track. [docs/search.md](docs/search.md) documents it.

### Security
- The running app accepts control requests only on `127.0.0.1`, with a random token kept in its app data folder, and rereads both switches on every request. Codex in Aurora auto-approves only the two control tools; Claude Code and Codex in a terminal ask before them.

## [0.62.1] - 2026-11-15

### Changed
- The Assistant chooses its model instead of using each CLI's default: Claude Haiku 5.5 (`claude-haiku-5-5`) for Claude Code and GPT-6-Luna (`gpt-6-luna`) for Codex. Settings → Connections → AI assistant has a model field for each; an empty field uses the CLI's default. The panel header shows the model in use. Model IDs that could be read as command-line flags are refused.

## [0.62.0] - 2026-11-15

### Added
- A local, read-only MCP server: `aurora.exe --mcp` speaks the Model Context Protocol over stdio without opening a window. It offers 14 tools over the catalog, genres, genre tag spellings, albums with mixed genres, ratings, years and listening history. It reads Aurora's databases without migrating, recovering or publishing them, so it is safe to use while Aurora is running.
- An **Assistant** panel in the top bar runs Claude Code or OpenAI Codex in the background with the user's own sign-in. It streams answers, shows each tool as it runs, continues the CLI session for follow-ups, and turns suggested queries into one-click searches. It has a Stop button and a 10-minute limit.
- Settings → Connections → **AI assistant** has the library-access switch (off by default), the backend choice, detected or chosen CLI paths with a Test button, and copyable `claude mcp add` / `codex mcp add` commands.
- [docs/ai-assistant.md](docs/ai-assistant.md) documents the tools, the privacy rules and how the CLIs are locked down.

### Security
- Tool results never include file paths, path-derived track keys or Last.fm's global play counts. In Aurora, the CLIs run with only Aurora's tools, no shell, no web search and no user configuration.

## [0.61.1] - 2026-11-15

### Fixed
- Clicking an album in a `group:` search no longer drops its heading. Loading the album's details replaced the album with a copy that had no group, so it joined the previous group's row; the copy now keeps the heading.

## [0.61.0] - 2026-11-14

### Added
- `sort:` in the search box orders Songs, Albums and Artists results without filtering them: `sort:random`, `sort:year..` / `sort:..year`, `sort:ryear..`, `sort:added..`, `sort:rating..`, `sort:az` / `sort:za`, `sort:title`, `sort:album`, `sort:aartist` (with `az`/`za`), and in Songs also `sort:genre`, `sort:publisher`, `sort:minutes..`, `sort:plays..` and `sort:love..`. While it is in the query, it replaces the Sort menu's choice. A sort the view does not offer is reported as an error.
- `group:` in the search box shows Songs and Albums results under headings: `group:genre`, `group:aartist`, `group:artist`, `group:album`, `group:publisher`, `group:country`, `group:year`, `group:ryear`, `group:decade`, `group:love` and `group:ar` (album rating in half stars). Text groups take `az`/`za`, and numeric groups take `..` like `group:..year`. Items without a value come last under headings such as "No genre". The group orders first and the sort applies inside it. Groups and their keyset cursors page together, so a group that continues on the next page keeps its single heading. Album groups start on a new row of covers.
- [docs/search.md](docs/search.md) documents both clauses, with recipes. Aurora NG 0.19.0 has the same `sort:` and `group:` for its cover wall.

## [0.60.3] - 2026-11-14

### Fixed
- An album whose disc tag was changed from `0/0` to `1/1` stayed flagged as misnamed in the Albums view, asking for `01 - Artist - Title` although **Rename to match tags** names its tracks `1-01 - Artist - Title`. Music Library's tag sync keeps the catalog's old empty disc number when a disc changes between none, 0 and 1, so the check now accepts both `01` and `1-01` for a track the catalog lists without a disc number.

## [0.60.2] - 2026-11-14

### Fixed
- A long status message in the top bar, such as the reason Music Library refused to rename an album, was cut off with no way to read the rest. Hover the message to see all of it.

## [0.60.1] - 2026-11-14

### Fixed
- Albums whose disc tag is `0/0` were renamed to `0-01 - Artist - Title.mp3` and stayed flagged by the naming check, which expected `01 - Artist - Title`. Disc 0 now counts as no disc number everywhere names are built, so these albums are named `01`, `02` and so on. Click **Rename to match tags** again on an album renamed with `0-` to fix it. A multi-disc merge in the Inbox asks for a real Disc Number instead of accepting 0.
- Renaming an album from the Albums view (**Rename to match tags** or Ctrl+R) no longer jumps back to the first album. The view refreshes the albums already loaded in place, so it keeps its scroll position and the open album.

## [0.60.0] - 2026-11-14

### Added
- **Ctrl+Shift+T** in the Albums view opens the Album Auto-Tagger on the open album, or on the selected album when exactly one is selected, the same as its **Auto-tag** button.
- **Ctrl+R** in the Albums view renames the selected albums that the naming check flags as misnamed (the amber folder icon), or the open album when none are selected. Albums that are already organized or cannot be checked are skipped. Several albums are renamed one after another and the view reloads once at the end; the status line reports how many were renamed and the first failure, if any.

### Changed
- Ctrl+R no longer reloads Aurora's window anywhere in the app. Use the refresh button instead. Ctrl+R in the Inbox still renames the selected albums.

## [0.59.0] - 2026-11-14

### Added
- **Naming check in the Albums view.** An amber folder icon on an album cover means its folder or track files do not follow its tags: `Album Artist - Album (Year)` for the folder and `1-01 - Artist - Title` for tracks (`01 - Artist - Title` when a track has no Disc Number tag; three digits for albums with 100 tracks or more). Hover the icon for what differs, for example the folder name it should have, how many track files are misnamed and the first one's expected name. A grey question mark means the album cannot be checked because Album Artist, Album, Year, Track Number, Artist or Title is missing or differs between tracks. Albums that are already named after their tags show no icon.
- **Rename to match tags** in a misnamed album's details renames its folder and track files with the same in-place rename as **Auto rename folder**, then reloads the Albums view so the icon clears.

### Changed
- The Inbox readiness check, the Inbox rename and the new library check share one set of naming rules, so they always agree on what an organized album looks like. The check ignores letter case and still accepts the older spelling where a colon became `_`, and it accepts any audio file extension.

## [0.58.0] - 2026-11-14

### Added
- **Auto-tag** in the album view of the Albums page opens the Album Auto-Tagger on a library album, read straight from its MP3s. It has the same MusicBrainz and Discogs search, original-edition preference, track matching, manual matches and **Select all extras** as the Inbox tagger. Extra tracks are copied and verified in Aurora's `library-recovery` folder before they are deleted. Music Library takes the new tags, renumbered tracks and removed tracks as one reviewed album update, so there is no longer any need to move an album to the Inbox, tag it and import it again. Requires Music Library 0.218.0.
- **Rename folder after tagging** in the library auto-tagger renames the album folder and its MP3s after the new tags, with the Inbox pattern: `Album Artist - Album (Year)` for the folder and `01 - Artist - Title.mp3` (or `1-01 - …` for multi-disc albums) for the tracks.
- **Auto rename folder** at the end of the sidebar tag editor, on by default and remembered, renames a single album's folder and tracks the same way after a save that changes Album artist, Album or Year. Release year, Genre and the other fields never rename the folder, and a field saved with its old value is not a change. If Music Library has not taken the tag edit yet, the tags stay saved and the editor explains why the folder kept its name. Requires Music Library 0.217.0.

### Changed
- Album renames happen in place through Music Library, which moves the files and rewrites its catalog paths. Aurora then moves its own records to the new paths: play history, the playback queue and the track playing now, tag-edit records, pending syncs, file observations and the waveform cache, so nothing is lost or re-analyzed.
- Aurora remembers when a folder needs a reviewed Music Library sync, so an automatic retry after a restart uses the same reviewed update.

## [0.57.4] - 2026-11-11

### Fixed
- Tracks whose MusicBee rating frame holds a 5-step Windows-scale byte (51, 102, 153 or 204) and whose Default rating frame holds the same byte are no longer rejected with "unsupported MusicBee rating byte". Aurora reads the rating on the 5-step scale, and saving a new rating replaces both frames with one MusicBee frame. A MusicBee byte without a matching Default frame is still rejected.

## [0.57.3] - 2026-11-10

### Fixed
- The 0.57.2 release build failed. On macOS, the check that clears a moved album folder rejected Windows-style folder paths in its test; it now accepts Windows drive and network paths on every platform. On Windows, a long playback test hit the 5-second limit on a slow runner; it now has 20 seconds, like the other long App tests. This release ships the 0.57.2 changes.

## [0.57.2] - 2026-11-10

### Fixed
- The **Edits waiting for Music Library** list now names tracks that are missing from an album's folder (for example "Are You Serious?" is missing from this folder, but Music Library still lists it), instead of suggesting an Album Artist problem. It suggests putting the file back or using **Move to Inbox**.
- After **Move to Inbox** or **Remove album**, Aurora stops waiting to sync the old folder: its queued Music Library sync and its finished tag edits are cleared, since the moved MP3s already carry every edit. Edits with an unfinished file write are kept.
- With Music Library 0.215.1 or later, **Move to Inbox** works for albums whose catalog still lists a track that was deleted from disk.

## [0.57.1] - 2026-11-10

### Added
- **Show album** in the list of folders waiting for Music Library opens that folder's album in Aurora's album view, so you can check and fix its tags (for example an Album Artist that differs between tracks) without searching for it. The button appears whenever Music Library's catalog has an album for the folder.

## [0.57.0] - 2026-11-10

### Added
- A list of the folders whose edits still wait for Music Library. When the top bar says a Music Library update is pending or needs attention, click that notice. The dialog groups folders into **Needs your attention** and **Retrying automatically**. For each folder it shows how many edits are waiting, the reason in plain words (for example a rating Music Library cannot read, a stray non-MP3 file, an album missing from the catalog, or a change that needs a reviewed import), the file involved, what to change, and when Aurora tries again.
- **Retry** on each folder syncs it with Music Library straight away instead of waiting for the daily retry, and **Open folder** shows the folder in Explorer.

## [0.56.4] - 2026-11-10

### Fixed
- Tag edits could wait forever for Music Library: 277 rating and tag edits across 108 album folders stayed pending, some since September. When Music Library refused a folder sync once, Aurora stopped retrying that folder until its MP3s changed again, even when the refusal only meant the album or the catalog had changed during the sync (for example while you rated the next track). Aurora now retries those interrupted syncs after 30 seconds.
- Folders that Music Library refuses for a lasting reason (stray non-MP3 files, inconsistent Album Artist tags, unsupported rating values) are no longer stranded: Aurora retries each one once a day, and every blocked folder gets a fresh attempt as soon as Aurora sees a new Music Library build, so a fix in Music Library or in the folder reaches the waiting edits without another tag change.

## [0.56.3] - 2026-11-10

### Fixed
- Aurora used 10% or more CPU while you rated tracks. Each rating that reached Music Library started a new catalog import, and Aurora answered every import by reloading the whole library (over a million tracks) even though it already showed the edit. Imports that only carry Aurora's own tag edits now just advance the known catalog revision; imports from anywhere else still reload the library.
- Pending tag edits waiting for Music Library to catch up were re-checked every 5 seconds, opening the full catalog (with its search setup) once per track. Aurora now reuses one lightweight catalog connection per pass, sweeps the queue once after a catalog import or a tag edit, and otherwise only re-checks every 10 minutes to catch edits made outside Aurora.
- The playback check that runs four times a second no longer writes about 50 timing-log lines per second; it is logged only when it is slow (50 ms or more) or fails.

## [0.56.2] - 2026-11-07

### Fixed
- The tag editor no longer refuses to save an album whose Album, Track Title, Genre or Publisher is a single character (for example Peter Maffay's album "X") with "Album contains an unsupported control character." The ID3 library Aurora uses kept the hidden end-of-text marker on one-character ID3v2.4 values; Aurora now strips it when reading tags. The same fix applies to genres shown from one-character genre tags.

## [0.56.1] - 2026-11-06

### Changed
- The Inbox cover picker (Auto-Tagger **Add cover** and the album cover repair) now opens in the album's own folder.

## [0.56.0] - 2026-11-06

### Added
- The Inbox Album Auto-Tagger's cover tile (top left) now shows the album's embedded cover instead of staying blank. When no cover is embedded, click the tile to pick an image; **Apply** embeds it in the album's tracks together with the tags.

## [0.55.4] - 2026-11-04

### Fixed
- Inbox **Rename from tags** now writes a colon as a space (`An American Tail: Fievel Goes West` becomes `An American Tail  Fievel Goes West`), matching the library's existing folders, instead of `_`. Other characters Windows rejects still become `_`. Albums and tracks already renamed with `_` stay ready for Add to Library. Together with Music Library 0.212.2, an album whose name differs from the library folder only by how a colon was written is offered as a replacement instead of failing with "already represented in the catalog".

## [0.55.3] - 2026-11-04

### Fixed
- Track Chart info and artist chart history: "(Single Version)", "(Original Version)" and "(Original Single Version)" chart titles are now treated as the same song, like "(Album Version)". Live, remix, radio and other genuinely different versions are still kept separate.

## [0.55.2] - 2026-11-04

### Fixed
- Track Chart info: charts that print a title as "Song (Album Version)" or "Song (LP Version)" now count as the same song. Previously the word "version" made Aurora treat them as a different recording, so e.g. Kelly Clarkson's "Never Again" showed no Billboard peak even though the badge showed one.

## [0.55.1] - 2026-11-03

### Changed
- Artist pages: the **Official singles** box is now split by year, oldest first, with a year heading above each group. Each song still shows the album it appeared on. The year is the single's release year from Music Library; when that is missing, the album's year is used, and songs with neither come last under "Year unknown". **Play all** follows the same oldest-to-newest order.

## [0.55.0] - 2026-11-03

### Added
- Artist pages: an **Official singles** box lists the artist's tracks in your library that Music Library confirmed as official singles (the same data behind the 💿 badge and the `single:` search), with **Play all**; click a song to play it followed by the rest. It sits under **Loved tracks** and shows ten rows with **Show all** for more. It needs Music Library 0.210.0 or newer with **Settings → Providers → Album singles** run; otherwise the box stays empty.

## [0.54.1] - 2026-11-02

### Fixed
- Music Library 0.212.0 adds British charts (NME and Melody Maker singles charts, Disc, Record Mirror and others) to the shared chart archive. Aurora now tags those charts as **UK**, not US, in an artist's chart history and in a track's chart peaks, so a song added from Inbox shows its British chart runs as soon as Music Library has prepared them. The US weekly browser in Charts keeps listing only the US charts, because it cannot open UK weeks yet.

## [0.54.0] - 2026-11-02

### Added
- Search: new `single:` field for official singles. In **Albums** (and Artists) it counts the singles on each album, so `single:1` finds albums with at least one single, `single:3..` three or more, `single:2..5` two through five, `single:..3` at most three, and `single:0` albums with none. In **Songs** it checks each track, so `single:1` lists the singles themselves and `single:0` the rest. `singles:` works as an alias, and `=` can replace `:`. As with `love:`, a lone number must be `0` or `1`; use a range such as `single:3..3` for an exact count. It needs Music Library 0.210.0 or newer with **Settings → Providers → Album singles** run; only confirmed singles count, and an older catalog simply finds nothing. The in-app search help and the [search guide](docs/search.md) describe it.

## [0.53.1] - 2026-11-02

### Fixed
- Release build: the 0.53.0 build stopped at the Rust formatting check because the new singles code was not formatted. 0.53.1 formats it, so the 💿 singles badge from 0.53.0 now ships.

## [0.53.0] - 2026-11-02

### Added
- Album pages now mark tracks that were officially released as singles with a 💿 after the title (next to any chart position and 🔥). Hover it to see the single's title and year. The data comes from Music Library 0.210.0 or newer (**Settings → Providers → Album singles**), which finds singles on MusicBrainz and saves them in the shared catalog; Aurora only reads them and shows confirmed ones. With an older Music Library, or before you run that step, no 💿 appears. Live opens and Last.fm refreshes keep the badges.

## [0.52.3] - 2026-11-01

### Fixed
- Genres: the sort button in the genre index no longer shows its label in wide, uppercase letters that spilled outside the button. It now uses normal text and truncates with an ellipsis if space is tight.

## [0.52.2] - 2026-11-01

### Fixed
- Release build: 0.52.1 never produced installers (the release run was cancelled and the follow-up push did not change the version). This release re-triggers the build and ships the 0.52.0 Genres changes (reversible, Random and remembered sort).

## [0.52.1] - 2026-11-01

### Fixed
- Release build: fixes a lint error in the Genre Index that stopped the 0.52.0 release builds. This release ships the 0.52.0 Genres changes (reversible, Random and remembered sort).
- CI: Python is pinned to 3.12.10, the last 3.12 release with Windows binaries; the previously pinned 3.12.13 is not available on the Windows runner.

## [0.52.0] - 2026-11-01

### Added
- Genres: the genre index sort is now a menu like the Album view's Sort control. Choosing the active **Largest worlds**, **Highest rated**, **Most Loved** or **A–Z** option again reverses it (**Smallest worlds**, **Lowest rated**, **Least Loved**, **Z–A**).
- Genres: new **Random** sort that shuffles the genre index; choose it again to reshuffle.
- Genres: the genre index remembers your sort choice (including direction and shuffle order), how many rows you had revealed with **Show more**, and your scroll position, so it is exactly as you left it when you return to the page.

## [0.51.5] - 2026-11-01

### Fixed
- Tag editor: saving tags could sit on "Saving N MP3s…" indefinitely when the playback engine was hung (for example in an audio-output call). The save now finishes without waiting for the playback engine; the now-playing metadata refresh is applied in the background.

### Changed
- Diagnostics: the timing log now records a `playback lock held by another call for over 5s` note when a playback command is stuck waiting on the playback lock.

## [0.51.4] - 2026-10-31

### Fixed
- Album Auto-Tagger: **Apply & rename** no longer fails with "The destination album folder already exists" when the target folder is just an empty leftover. Empty folders are now reused; folders that contain files still block the rename.

## [0.51.3] - 2026-10-31

### Changed
- Track sidebar: **Chart info** now appears right after the track details (after "Last listened"), above the sonic tools, instead of at the bottom of the panel.

## [0.51.2] - 2026-10-31

### Fixed
- Genres: the genre index no longer shows a small album cover beside each genre. At larger UI sizes the cover overlapped the genre name and hid its first letters.
- Genres: the "Search genres" label no longer shows inside the search box; it stays available to screen readers only.

## [0.51.1] - 2026-10-30

### Added
- Album Auto-Tagger: a **Select all extras** button above the track list ticks every "Extra local" track for removal in one click, so you no longer have to tick each one. Click it again (**Clear extra selection**) to untick them all.

## [0.51.0] - 2026-10-29

### Added
- Artist pages: a **Loved tracks** box lists every song by the artist you have loved, with **Play all**; click a song to play it followed by the rest.
- Artist pages: **Charted albums** and **Charted tracks** boxes give a complete chart overview. Each title shows its best peak and every chart it reached (Official UK, VG Lista, Ti i Skuddet, Norsktoppen, Billboard year-end and the published US weekly charts such as the Hot 100), with weeks on chart on hover. Sort by year or by peak; the first ten show and **Show all** lists the rest. Chart titles that differ only by a printed subtitle are merged, while live versions and remixes stay separate. Collaborations the artist leads count too.
- Click a charted track to play it from your library, or a charted album to open it; albums you don't have are marked "Not in your library".

## [0.50.2] - 2026-10-29

### Fixed
- Songs: the **Plays** column now shows your own registered plays from Listening history (all devices), and the Plays sort uses them. It used to show Last.fm's global scrobble count, so songs you had played, such as Madonna's *Like a Prayer* tracks, showed "—".

## [0.50.1] - 2026-10-29

### Fixed
- Songs search: `love:1` now finds loved songs and `love:0` the songs that aren't loved. Before, `love:` counted loved tracks per album, so `aartist:madonna AND love:1` listed every song on any album with one loved song. Albums and Artists still count loved tracks per album.

## [0.50.0] - 2026-10-29

### Added
- Songs: click a column header to sort by it; clicking again reverses the direction. Genre, Publisher, Time, Plays and Love are new sort choices (also in the Sort menu), sorted by the catalog so paging stays correct.
- Songs: a columns button at the right end of the header shows or hides any column, with **Reset widths** and **Reset all**. **Publisher** and the new **Charts** column are hidden by default.
- Songs: drag a header to reorder columns (Alt+Left/Right moves the focused header from the keyboard), and drag a header's right edge to resize it; double-click the edge to reset that width.
- The Songs column order, visibility and widths are saved on this computer and restored when Aurora starts.
- Love has a column heading so it can be sorted.

### Changed
- Songs no longer show chart ranks beside the title, where they hid long song names; they live in the optional Charts column. Opened albums keep their inline chart badges.
- Narrow windows no longer hide Songs columns automatically; the list scrolls sideways instead, and you choose which columns to show.

## [0.49.3] - 2026-10-28

### Changed
- Inbox Auto-Tagger: pressing Enter in the Album artist or Album field now runs Find, so a corrected title no longer needs an extra click on the button.

## [0.49.2] - 2026-10-28

### Fixed
- Track Chart info now merges the chart's printed subtitle into the library title. A track tagged "Silent Running" found only the chart rows printed exactly that way, so Billboard annual, the US weekly charts and the best Official UK run, all printed "Silent Running (On Dangerous Ground)", were missing from the sidebar even though the tracklist badges showed them. The sidebar now also reads chart titles that are the library title plus a parenthetical subtitle and keeps the best peak. Live, remix, edit, version, instrumental, acoustic and similar variants are other recordings and stay out, and a longer title such as "Silent Running Blues" never matches.

### Added
- A test covering subtitle merging across the Official UK, Billboard annual and published US charts, and excluding live recordings and longer titles.

## [0.49.1] - 2026-10-27

### Fixed
- Inbox Auto-Tagger: moving unmatched tracks to recovery no longer fails with "Choose at least one field, track, or replacement album cover before applying tags." when the extras are in a different disc folder than the matched tracks (for example trimming an expanded 2CD edition to a 1CD release). Folders emptied this way are no longer included in the rename step.

## [0.49.0] - 2026-10-27

### Added
- Inbox Auto-Tagger can tag several selected albums as one release. Select CD1 and CD2 (or any disc folders) and press **Ctrl+T** (Ctrl+Shift+T still works) or **Auto-tag**: the discs are ordered by disc number or folder name, matched against a single release, tagged folder by folder, and merged into one album folder when **Rename after tagging** is on.

## [0.48.0] - 2026-10-25

### Added
- Inbox Auto-Tagger retries MusicBrainz automatically when it is busy: a 503 (also 429, 502, 504, timeouts and connection errors) is retried after 2 seconds, up to 5 times by default, for both release searches and release lookups. Each retry still honours the one-request-per-second limit, and the final error says how many retries were used.
- **Settings → Metadata → MusicBrainz retries** sets the retry count (Off, or 1–10). Existing Inbox settings files keep working and get the default.

## [0.47.6] - 2026-10-25

### Fixed
- Inbox Auto-Tagger: choosing another edition no longer lets slow results overwrite fields you already started editing. A green **Status: OK** / red **Status: Updating** indicator shows when the edition has finished loading, the form and track table are locked while it loads, and out-of-date responses from earlier selections are ignored.

## [0.47.5] - 2026-10-25

### Changed
- Add to Library shows Music Library's named catalog steps (recovery copy, catalog rows, search, charts, commit, wish list) instead of one long "Catalog" wait. The "reports no finer progress" note now appears only when Music Library reports just the generic stage.
- Pairs with Music Library 0.202.0, which makes an add-only import insert just the new albums instead of rewriting the whole 1.1-million-track catalog (the 8-minute catalog stage measured in 0.47.4 diagnostics), and refreshes smart playlists in the background. Older Music Library versions keep working with the previous, slower behavior.

## [0.47.4] - 2026-10-25

### Changed
- Add to Library no longer looks stuck on "Finish". The step list now has a separate **Refresh** step for Aurora's own catalog and playback refresh after the move, the Catalog step shows live elapsed time and says plainly that Music Library reports no finer progress, and Music Library's finer catalog steps (backup, search index, statistics, charts, commit) are shown under Catalog instead of resetting the list.
- The move is announced as soon as Music Library confirms it. The dialog can be closed while Aurora refreshes, and a refresh failure now says the albums were added instead of reporting the whole move as failed.

### Added
- Diagnostics: `aurora-timing.jsonl` now records every Music Library progress message with its time, a Music Library read/write sample every ten seconds during an import, and Aurora's own post-bridge work (receipt validation and added-date recording). Use these to see where the Catalog stage spends its time.

## [0.47.3] - 2026-10-24

### Fixed
- Preserve Inbox album order and scroll position after saving tags: refresh existing rows in place instead of moving recently edited albums to the top. Keep the latest selection when a save finishes after you have moved on.
- Retain the edited album's position, selection and Shift-selection anchor when Auto-Tagger renames its folder. Remove departed albums and append new arrivals without reordering the remaining rows.

## [0.47.2] - 2026-10-24

### Fixed
- Inbox action banners expire independently after five seconds, with at most three visible at once and optional early dismissal. Partial-operation errors survive the following rescan.

### Added
- A compact Inbox History button opens the latest 100 action results and errors with timestamps, newest first, for the current app session. Expired and dismissed messages remain available there; scan and configuration warnings stay visible while unresolved.

## [0.47.1] - 2026-10-24

### Fixed
- Keep a shared idle WAL connection alive for the local state store, avoiding exclusive final-close checkpoints between rating, playback and snapshot operations; configure journal mode once at startup.
- Inspecting or retrying a track reconciles its interrupted tag operation with the existing file-verification safeguards and queues catalog sync, including saves whose MP3 already contains the requested rating. Recovery leaves unrelated pending tracks alone.
- Add regression coverage for WAL lifetime, rating completion alongside snapshot readers, and idempotent recovery of an installed rating without changing MP3 or backup bytes.

## [0.47.0] - 2026-10-23

### Added
- **Playable sonic atlas**: Open a track inspector → Explore sonic atlas to navigate stable local sound regions, play entry points or whole regions, open albums, recenter and go back, and save reviewed playlists through Music Library 0.201.0 or newer.
- Explicit rebuilds, revision checks, recording freshness validation and unavailable states preserve reviewed regions. Two readable axes describe the map; full-profile sound distance selects neighbors and regions. Counts cover the bounded neighborhood, and absent history never implies unheard music.

## [0.46.0] - 2026-10-23

### Added
- **Blind tasting** from a track: two concealed, randomized acoustic neighbors, temporary track normalization, anonymous media controls, preference/reveal, explicit playlist save and full-album listening. Normal audio preferences and ratings remain unchanged.
- Regression coverage and shared documentation for the paired Tonehavn web/iPhone experience, including offline and device-verification limits.

## [0.45.0] - 2026-10-23

### Added
- **Same sound, different world**: a three-track listening challenge from the track inspector, with decade, album-artist and genre boundaries and Stay close / Either / Cross borders controls. Play candidates without losing the seed, reveal metadata connections, rotate the round and save exact reviewed discoveries through Music Library.
- Bounded indexed retrieval with current-file/analysis checks, pending genre and ban edits, unknown-metadata rejection, identical-audio exclusion and a conservative distance ceiling. Report sparse matches and unavailable indexes without weakening the chosen rule or scanning the whole library.

## [0.44.0] - 2026-10-23

### Added
- **Fit my time** in Sonic journey: complete tracks within a time/audio budget, chosen beginning/middle/ending stops, one indivisible album block, actual duration and unused time. Exclude identical analyzed recordings and preserve the reviewed order for playback and saving.
- Shared Music Library duration planner and `timedSonicJourneysV1` capability check before saving timed plans. Music Library 0.199.0 owns saved catalog playlists; Tonehavn Trip Tape can carry their published order.

## [0.43.0] - 2026-10-22

### Added
- **Sonic Smart playlists** in the shared Smart editor: analyzed-track example search, 1–8 positive examples, acoustic distance and per-track-artist limits, nearest-example ordering, metadata filters and explicit unrated-only selection. Preserve seed audio identity and edit revision.
- Require Music Library 0.198.0 and `sonicSmartPlaylistsV1` before saving a sound recipe, and display persisted refresh errors with retained membership. Refresh updates playlist details without calling playback.

### Changed
- Filter analyzed-song example searches through catalog metadata before joining audio features, preserving literal text matching and current-file validation.

## [0.42.0] - 2026-10-22

### Added
- **An album’s many sides → Explore its sound** in album inspectors: real representative tracks, group counts and playback, expandable neighboring tracks, and the strongest contrast. Short or uniform albums retain one entry point.
- Discover other albums through the chosen sound, with matching-cue playback and album navigation. Reuse Music Library’s versioned calculation and existing track index; require complete fresh analysis, respect pending bans, exclude identical seed audio, and discard results after album navigation. No new scan is needed.

## [0.41.1] - 2026-10-22

### Fixed
- macOS release verification timing out in the album → artist → album navigation test. Separate Back restoration and artist-album opening, explicitly settle lazy routes and scheduled work, and scope DOM queries. Cover a pending response that finishes after Back and a simulated six-second catalog response with controlled timers instead of increasing the test timeout.

## [0.41.0] - 2026-10-22

### Added
- **Ratings → What should I rate next?** with time-bounded album and mixed audition missions from Music Library 0.196.0: likely fit, close to completion and deliberate stretch, exact track/anchor review, shared active mission and real-rating progress.
- Start-and-play and freshly reloaded remaining-track playback through the normal queue, reviewed mission-to-playlist saving, completion/artist/anchor counters, and pending rating/ban projection. Capability and revision guards explain when Music Library or the catalog must be updated; missions never predict or assign ratings.

## [0.40.0] - 2026-10-22

### Added
- **Ratings → Hidden favorites**, next to Tonight's Album: a five-track shelf from Music Library with recognizable favorite anchors, experimental rating-fit evidence, a broader discovery, and explicit listening-history coverage.
- Direct track/anchor inspection and playback, shared **Keep for later** and **Not today**, reload, and exact reviewed shortlist-to-playlist saving through Music Library 0.195.0's capability-gated bridge. Apply pending rating/ban edits before display and reject stale/changed selections. Shelf feedback does not alter ratings.

## [0.39.0] - 2026-10-21

### Added
- **Raise quiet untagged tracks** in Settings → Audio, on by default and available while estimates are on. Estimated gain is now `clamp(−18 − estimate, −24, +6)` dB, so quiet scores are raised toward −18 LUFS. With the option off, the 0.38.0 attenuation-only behavior applies.
- A lookahead peak limiter for raised estimates.
  - It runs in the PCM producer thread, is linked across channels, and limits to a −1 dBFS sample-peak ceiling.
  - It uses a 5 ms sliding minimum and moving average with a 150 ms release, and emits each frame with the gain computed 5 ms later, so peaks never exceed the ceiling and the gain changes smoothly.
  - It preserves every sample for gapless playback, and clears its state on seek.
  - Tagged gains and gains at or below 0 dB bypass it.
- The player readout shows `est. · limiter` for raised estimates.
- Tests cover transparency, the ceiling, linked stereo, gain slope, release, seek, the boost cap, and settings saved by 0.37 and 0.38.

### Fixed
- Correct the 0.38.0 shuffle figure. Attenuation-only leveling reduced the median consecutive-track jump from 3.9 dB to 1.4 dB (not 1.1 dB), and jumps over 6 dB from 32% to 6% (not 7%). With 0.39.0 raising, the figures are 1.1 dB and 1%.

## [0.38.0] - 2026-10-21

### Added
- **Estimate from audio analysis when tags are missing** in Settings → Audio, on by default. With ReplayGain set to Track or Album, untagged MP3s use the level stored in Music Library's read-only `music-analysis.sqlite3`.
- The estimate is calibrated against FFmpeg EBU R128 measurements of 360 random library tracks: `LUFS ≈ 0.88 × level_dBFS − 1.0`, with a cross-validated mean error of 0.89 dB.
- Estimates target −18 LUFS to match existing ReplayGain frames, and only attenuate (0 to −24 dB), because the analysis has no peak value.
- Album mode uses a duration-weighted album estimate when at least 80% of the album's MP3s are analyzed.
- The precedence is: Album tag → Album estimate → Track tag → Track estimate. Stale files, other analysis profiles, near-silent tracks and a missing analysis store fall back to the existing behavior.
- The player readout shows `est.` with a tooltip, and the playback snapshot reports `replayGainEstimated`.

### Changed
- Playback resolves the full catalog track, not only its path, so gain lookups can use the catalog directory, filename and album identity. MP3 files are still only read for playback and their ReplayGain frames, never written.
- Audio settings files saved by earlier versions load unchanged, with the new option on.

## [0.37.6] - 2026-10-20

### Fixed
- Replace Aurora’s username/password/authenticator form with Tonehavn 0.41.0’s email-link sign-in: request a link, then paste it into Aurora on the requesting computer to establish the trusted session used for ratings and Love.
- Keep the cryptographically random request verifier in the native credential store across restarts, enforce the 15-minute lifetime and exact HTTPS server/path, and clear pasted links after each attempt. Preserve session verification, CSRF refresh and server-side sign-out.
- Clear expired or revoked sessions encountered before rating edits and direct the user to email sign-in, replacing the obsolete authenticator-code message. Add native contract/link-validation and frontend sign-in recovery coverage.

## [0.37.5] - 2026-10-20

### Fixed
- Manual Mac catalog refresh now checkpoints leftover committed SQLite WAL changes instead of treating any nonempty WAL as an active catalog. Schema checks, local settings and the standalone rollback copy include those changes. Open handles, busy checkpoints, unrecognized WALs, rollback journals and changes during download stop replacement safely.
- Maintain the installed catalog helper and 14 regression tests in `scripts/`, with Python 3.12.13 pinned in CI.

## [0.37.4] - 2026-10-19

### Fixed
- The add-to-library dialog no longer sits on an unchanged Catalog message when Music Library takes a long time to finish a large catalog. After 15 seconds without a new stage, Aurora shows elapsed time, and states that the change is published and Music Library is finishing post-commit work once its apply journal reports `published`. Transfers and verification are unaffected.

## [0.37.3] - 2026-10-16

### Fixed
- Inbox no longer marks an album Ready when its numbered tracks have gaps, including a missing first track. Readiness lists missing numbers and ranges separately for each disc, checks declared track totals for missing end tracks, and flags duplicate numbers. Missing or zero track numbers and partial disc assignments require tag repair before sequence gaps are inferred. Scanning remains read-only and existing readiness requirements still apply.

## [0.37.2] - 2026-10-15

### Added
- **Random** sort in Tracks and Albums, covering the complete matching catalog with existing search and filters. Select Random again to reshuffle; scrolling, catalog refreshes, saved views and workspace restoration retain the chosen order. Seeded native keyset pagination prevents duplicate or skipped results and rejects cursors from another shuffle. Browser preview uses the same seeded ranking.

## [0.37.1] - 2026-10-14

### Fixed
- Display reviewed artist profile descriptions and open the correct same-name profile from history and listening reports. Separate Top artists, distinct artist/album totals, discovery, all-time artist counters and the artist page's twelve-month listening details by identity.
- Recalculate saved per-device plays from current catalog assignments. Use exact paths or uniquely identifying album/title evidence for moved files; keep ambiguous records visible as **Unresolved artist** without guessing. Preserve raw history snapshots and compilation performing-artist credits.
- Attach assigned artist IDs to tracks resolved from history and queue references so later navigation and playback retain the correct artist profile.

## [0.37.0] - 2026-10-13

### Added
- Read Music Library 0.190.0's separate artist identities. Same-name profiles keep their own artist pages, album and track selections, MusicBrainz identity, artwork lookup, origin filters, and descriptions. Artist pagination uses the profile ID to keep duplicate names on distinct pages.
- Album and track artist links open the assigned profile, including context menus and artist-only playback. Genre artist shelves and related genres use the separate identities too.

### Fixed
- Refresh the catalog after a Music Library split or artist-information update without requiring a new import. Keep compatible browsing for older catalogs.
- Scope split-artist listening history to stable local track keys. Provider lookups use the linked MBID for ambiguous names; unlinked profiles wait for review, and ambiguous name-based portrait scraping does not reuse another artist's cached picture.

## [0.36.4] - 2026-10-12

### Added
- Keyboard rating shortcuts immediately blink the requested stars in matching track rows and the player until the verified save completes. Clearing a rating blinks the empty stars; reduced-motion preferences show a steady saving underline. Track identities and per-keypress request IDs keep a previous save from stopping a newer rating indicator. Failed saves restore the last confirmed stars and retain their error, while pending ratings remain separate from saved metadata and album averages.

## [0.36.3] - 2026-10-12

### Fixed
- Keyboard rating and Love shortcuts no longer show a saved rating before the MP3 write succeeds. They show a saving status, then project the verified track into playback and visible library views with the shared delivery token. Queued actions keep the track captured at keypress; rapid Love presses toggle from each preceding confirmed file value. Temporary read/lookup locks and known safe pre-replacement Windows sharing failures retry up to three times. Conflicts and uncertain installed edits remain protected.
- Failed shortcut saves stay visible across routine catalog refreshes until dismissed or successfully saved on the same track. Track identity, action, and the full error are retained in a separate bounded device-local diagnostic log. Added deterministic retry, stale-delivery, persistent-error, and UI regression coverage plus an opt-in live MP3-copy smoke test that preserves the original file.

## [0.36.2] - 2026-10-11

### Added
- Inbox **Fill track totals** in the toolbar and Readiness panel fills missing totals across all selected albums, including batches of 50 or more. Counts come from each album's current local MP3s, separately per numbered disc, regardless of track checkbox exclusions. Existing totals, track numbers, other tags, artwork, audio, and filenames are preserved through the verified album tag transaction. Readiness is rescanned while retaining the latest selection; failures identify the affected album and successful albums remain updated. Convert lossless albums and complete partial disc numbering before using the action.

## [0.36.1] - 2026-10-10

### Fixed
- Listening Report's **Top music → Artists** now ranks each play by the track's Artist from the catalog instead of the Album Artist stored in history, so compilations no longer pile up under "Various Artists". Already-recorded plays are corrected too; plays whose track is no longer in the catalog keep the stored artist. Top albums still group by Album Artist.

## [0.36.0] - 2026-10-10

### Added
- Send registered plays from every history source (this PC, OneDrive device snapshots, and Tonehavn) to Music Library 0.187.0's listening history through the `recordPlays` bridge operation. A background task runs every two minutes on the home PC. It sends up to 1,000 plays per request, tracks a sent-up-to point per device, re-reads six hours behind it, and waits an hour after a failure. Network Mode and Laptop Mode do not send.
- **Listening History** shows how many plays were sent to Music Library, when they were last sent, or the latest error.

## [0.35.2] - 2026-10-10

### Changed
- Mark roadmap feature 3 complete in its summary, detailed entry and suggested sequence. Document Play next / Add to queue, Show in Windows Explorer, and Add to playlist with the three most recently worked-on regular playlists plus choose/create options.

## [0.35.1] - 2026-10-09

### Fixed
- Stabilize the macOS release verification's Tags Albums navigation test with controlled loading timers and scoped queries. Cover delayed album responses in all five library destinations while preserving Album details, inspector switching and removal assertions under the normal test timeout.
- Preload the lazy album operation panel alongside navigation routes before exercising its preview error state.

## [0.35.0] - 2026-10-09

### Added
- Accessible right-click, Shift+F10 and Menu-key context menus on songs, albums, artists, chart entries, history, playlist and queue rows, with keyboard navigation and focus restoration.
- Play next and Add to queue preserve selected order and repeated songs, retain the current song and position, and report a full queue without dropping pending songs. Play next takes priority over shuffle and Repeat One; its order is saved for restart.
- Show in Windows Explorer selects the catalog song file or opens its album folder. macOS uses Finder, and Linux opens the containing folder.
- Add to playlist shortcuts for the three most recently worked-on regular playlists, Choose playlist and Create playlist, using revision-guarded Music Library writes.
- Album/artist navigation, Copy Artist – Title, Tags and half-star track ratings in the shared menu. Unmatched chart and history items retain copy/artist navigation without offering unavailable file actions.

### Fixed
- Preserve the current occurrence when moving or refreshing queues containing repeated songs.

## [0.34.1] - 2026-10-09

### Fixed
- Intake previews distinguish identical existing MP3 files from different incoming files, using Music Library 0.186.2's verified file comparison. Replacement confirmation and recovery remain required.
- Require a fresh review if file equality changes while retrying a stale intake plan. Older companion previews retain their existing replacement review without claiming file equality.

## [0.34.0] - 2026-10-09

### Added
- Shared regular playlist authoring: empty creation, rename, confirmed deletion, song reordering and removal through Music Library's new capability-gated bridge.
- Add to playlist from catalog rows, selected Songs/Albums and the queue; Save queue preserves the current order and repeated songs. Album cards support keyboard/right-click context access.
- Reviewed UTF-8 M3U8 import using exact catalog file identities, and atomic M3U8 export retaining saved order, duplicates and unavailable paths.

### Changed
- Playlist edits reject stale revisions, preserve unavailable entries and future recipe fields, and protect Smart rules and mixtape side order. Import rejects unresolved or ambiguous paths without a partial save.

## [0.33.0] - 2026-10-08

### Added
- Shared Smart playlist creation and rule editing through Music Library, with song/album filters, deterministic order, song limits and automatic/manual refresh. Existing Music Library Smart recipes remain readable and editable.
- Create ordered static playlists from selected Songs or Albums without leaving the current view. Music Library resolves complete albums and validates current song file identities before committing.
- Saved explorer views pinned in the sidebar, including query, filters and sort, durable state snapshots, rename/update/delete, and guarded navigation.

### Changed
- Playlist display and playback use 100-song cursor pages with bounded queue refills, full-playlist shuffle, and revision guards against mixing two playlist versions.

## [0.32.1] - 2026-10-08

### Changed
- Mark the "More like this" sonic radio roadmap item complete, documenting the shipped implementation and the scope of the real-catalog and synthetic full-scale benchmarks.

## [0.32.0] - 2026-10-08

### Added
- A persistent shared sonic tree index accelerates similarity without changing the analysis profile or sacrificing nearest-neighbor recall. Track and album matching, radios, and journey waypoints resolve shortlisted identities against current metadata and file observations.
- Reproducible native snapshot comparisons and a separate 1.1-million-vector release benchmark, including exact rank agreement and sparse-filter stress cases. See `docs/sonic-index-performance.md` for measured results and limits.

### Changed
- Catalog and analysis generations, filesystem incarnation guards, and bounded change journals keep recent edits and completed analysis usable alongside a saved tree. Rebuilds run in the background with a cross-process lock and atomic checksummed publication; missing, corrupt, incompatible, or excessively stale indexes use the streamed baseline.
- Exact coverage counts persist with the index and are reused after restart while source generations match; analysis-only checkpoints do not invalidate catalog MP3 totals. The index is a disposable local cache and is rebuilt after cross-PC analysis reuse; audio analysis backups continue exporting completed analysis only.

## [0.31.2] - 2026-10-08

### Added
- Track sidebar guidance for Music Library 0.181.0's safe audio analysis backups and cross-PC reuse. Completed features are archived beside existing OneDrive backups; receiving computers merge and fingerprint local files before Aurora consumes verified results.

## [0.31.1] - 2026-10-08

### Changed
- Sonic album matching counts complete MP3 coverage only for albums with analyzed paths, avoiding unrelated catalog albums through existing indexes.
- Track/radio overlay batches move metadata instead of cloning every candidate and skip individual genre-sync queries when no edits are pending. The queue is rechecked each batch so later edits remain visible.
- Sonic journeys clone metadata only for shortlisted candidates using the shared Music Library math. Added an opt-in native snapshot benchmark and complete-response comparison tool.

## [0.31.0] - 2026-10-08

### Added
- Sonic journey in the Track sidebar: assemble 2–10 stops while browsing, or search analyzed tracks; choose connector counts and filters, preview the complete order, and play with shuffle disabled.
- Save the exact reviewed journey in Music Library Playlists through the companion bridge, with current Ban/rating and file-freshness checks. Shared journey selection avoids repeated tracks across all legs.

## [0.30.0] - 2026-10-08

### Added
- More like this album in the Album sidebar: find, open, and play similar local albums with visible analysis coverage and 50%, 80%, or complete-album thresholds.
- Sonic radio can start from an album’s average sound, excludes tracks from the seed album, honors current Ban/rating edits, and restores its album seed and coverage setting across restarts.

## [0.29.0] - 2026-10-07

### Added
- More like this track similarity and resumable sonic radio using Music Library’s partial local audio analysis. Includes rating/genre filters and `sonic:yes` / `sonic:no` searches.


## [0.28.32] - 2026-10-07

### Changed
- The Track sidebar now shows both **Last.fm listeners** (distinct people) and **Last.fm plays** (total scrobbles) instead of one ambiguous "Last.fm popularity" figure. The album 🔥 badges rank tracks by listeners, so the sidebar now explains why a track with fewer plays can carry the flame.
- `track_popularity` returns the listener count alongside the play count; both stay unknown when Last.fm has no data for the track.

## [0.28.31] - 2026-10-07

### Fixed
- Chart info in the track inspector no longer says "No chart appearances found" for tracks whose chart badge comes from a collaboration printed differently by the chart. A library credit such as `Andy Gibb with Olivia Newton-John` now finds chart rows printed `Andy Gibb & Olivia Newton-John`, because the chart's lead performer is compared with the credit's main performers as a last resort, like the tracklist badges. This applies to the annual and weekly singles charts and to keyed published chart books.
- Add a regression test covering the guest-versus-co-lead credit and a look-alike artist sharing a name prefix.

## [0.28.30] - 2026-10-06

### Fixed
- Keep the latest album selection when delayed genre writes and catalog imports finish, including navigation before the background refresh begins and closing album details.
- Reserve album handoffs for explicit navigation; saved tag projections and catalog updates no longer reopen the album captured by an earlier callback.
- Let local album details finish opening independently of background catalog refreshes, and preserve a track selected while refreshed details were loading.
- Add deterministic regressions for obsolete handoffs, delayed genre projections and catalog sync, in-flight album clicks, and explicit album navigation.

## [0.28.29] - 2026-10-06

### Fixed
- Start live rating and verified-genre projections from the small set of corrected albums/tracks, avoiding repeated scans of the complete catalog during searches and local album opening.
- Reuse one connection-local matching-album set for the result count and page; keep display joins and keyset sorting separate from search evaluation.
- Check `scores` against candidate albums' indexed tracks while retaining year-range matching, negation, mixed genres, and saved file corrections.
- Add deterministic SQLite work limits, read-only guard checks, and an opt-in native benchmark for the reported saved search, complete result ordering, pagination restoration, and album details using disposable state snapshots.

## [0.28.28] - 2026-10-06

### Fixed
- Save a durable local publication receipt before replacing a OneDrive state snapshot, then recover its missing acknowledgement on retry or startup without replacing newer local queue, rating, or tag edits.
- Verify the pending snapshot's full metadata and SHA-256, retain independently advanced peers as conflicts, and make completed receipt cleanup idempotent. Incomplete or altered recovery evidence never authorizes replacement.
- Retain state-sync status changes and failures in local `aurora-state.sync.jsonl` and its previous rotation, each limited to about 1 MiB.
- Cover interrupted publication, later local edits, restart and running recovery, changed peers and snapshot bytes, unfinished installation, corrupt receipts, and diagnostic rotation with deterministic regression tests.

## [0.28.27] - 2026-10-05

### Fixed
- Make the Track sidebar read the current playback snapshot directly, following restored playback, automatic queue advances, Next/Previous, and paused tracks regardless of library selection or late album detail/file refreshes.
- Keep selected chart songs from overriding playback in the Track tab. Load history and prioritize chart rankings for the displayed playback track; artwork, popularity, and track chart information use that same track.
- Keep browsing and Tags selections independent of playback so queue transitions retain album context and unsaved tag drafts. Return to selected library or chart details when playback is cleared.
- Add full-app regression coverage for restored playback, delayed album reconciliation, queue transitions, transport controls, chart selections, and tag drafts.

## [0.28.26] - 2026-10-05

### Fixed
- Restore one-minute automatic update checks after successful requests, replacing the six-hour delay introduced in 0.28.20. New releases open the compact version-only prompt without a click or focus event; focus can catch up after one minute when a timer was delayed.
- Preserve five-minute-to-six-hour failure backoff, manual checks, installation guards, and one prompt per available version. Keep an open prompt visible during repeated checks without reopening a dismissed version. Cover release discovery without interaction and catching up after a delayed timer.

## [0.28.25] - 2026-10-05

### Fixed
- Keep the current album and selected track when a pending rating or tag save completes after navigating to another album or closing details. Refresh only the current album and reject detail requests superseded by browsing.
- Prevent a background catalog refresh from restoring the album captured before a newer selection or closed details. Refresh library rows without replacing the newer detail request or restoring its previous scroll position.
- Add deterministic regression coverage for navigation during file saves, catalog synchronization, and explorer reloads; retain verified rating metrics when the edited album stays selected.

## [0.28.24] - 2026-10-05

### Fixed
- Retrieve Last.fm popularity directly for each displayed track selection instead of showing only the catalog's saved count. Use the track artist and title, refresh even previously cached or unavailable tracks, and show the returned global play count without a minimum threshold, including zero.
- Keep track lookups independent of album ranking work, save fresh evidence for offline fallback, and ignore late responses after track selection or lookup metadata changes.
- Add regression coverage for small and zero counts, repeated selection, stale responses, catalog projections, missing tracks, and offline fallback.

## [0.28.23] - 2026-10-04

### Changed
- Implement roadmap improvement 3: serve `aurora-cover` through Tauri's asynchronous responder, with three workers and a nonblocking queue capped at 256 pending requests. Disk reads, catalog resolution, image decoding, and WebP encoding run off the WebView resource callback.
- Cap derived thumbnails across `covers`, `embedded-album-covers`, `inbox-covers`, and `selected-covers` at a shared 1 GiB. Sweep at startup, persist access timestamps for LRU ordering across restarts, and evict before each atomic cache write. Clean only Aurora's abandoned staging files; preserve source artwork, MP3s, and unrelated caches.
- Return successfully decoded artwork even if the cache is unavailable. Preserve fingerprint invalidation, embedded fallback, bounded thumbnail sizes, response headers, and apply the 100 MP image-dimension limit before decoding thumbnails.
- Cover worker concurrency/overflow, cross-directory eviction, restart LRU, concurrent writes, cleanup boundaries, and cache-write fallback with deterministic regression tests.

## [0.28.22] - 2026-10-04

### Fixed
- Implement roadmap improvement 6: register the single-instance guard before other plugins and application setup, preventing duplicate playback engines, Aurora database writers, state publishers, and global-shortcut registrations.
- Show, restore, and focus the existing main window on another launch while preserving its size and maximized state. Forward the launch arguments and working directory through `app://second-instance` for future launch handlers.

## [0.28.21] - 2026-10-04

### Fixed
- Keep the update modal compact by showing the available version without release notes, so the Later and Install and restart buttons remain visible on small screens. Preserve download progress and display update errors once.

## [0.28.20] - 2026-10-04

### Changed
- Implement roadmap improvement 2: independent Rust workers publish OneDrive state, detect catalog revisions, reconcile pending tags, retry durable Music Library work, advance playback, and detect history changes without WebView timers.
- Replace native status polls with `sync://status`, `catalog://revision`, `library-sync://status`, `tags://reconciled`, `playback://state`, and `history://revision` listeners. Initial reads and existing projection guards remain; playback snapshots carry sequence numbers to reject delayed responses.
- Reduce native playback polling to a 15-second recovery heartbeat, retaining the 250 ms local playhead clock. Publish transport, seek, queue, device, and automatic track transitions immediately.
- Check updates at startup, after an hour on focus, and every six hours; retry failures after five minutes with exponential backoff capped at six hours. Keep manual checks and installation guards.
- Include album-order revisions in Laptop Mode status so native sync merges refresh retained destinations.
- Preload destination modules in navigation tests so cold module transformation cannot consume the DOM query timeout.

## [0.28.19] - 2026-10-04

### Fixed
- Synchronize album transition tests with initial snapshot readiness and lazy Library module loading, fixing the macOS release verification failure when a cold route takes longer than the DOM query timeout.
- Preserve real route rendering and the local-detail-before-file-reconciliation assertion without increasing test timeouts or changing application behavior.

## [0.28.18] - 2026-10-04

### Changed
- Implemented improvement-roadmap item 1: extracted explorer/workspace, inspector/artist, catalog synchronization, settings, and destination state into typed domain hooks, with a small app-scoped external store for shared navigation, selected track, and catalog invalidation.
- Load destination containers and their inspectors on demand while preserving retained pages, Back navigation, restored workspace state, and existing playback/tag synchronization behavior.
- Added focused domain and shared-store regression coverage alongside the existing full-app navigation and refresh tests.

## [0.28.17] - 2026-10-03

### Documentation
- Added `docs/improvement-roadmap.md`, a whole-codebase assessment with 20 improvements to existing features, 20 proposed new features, and researched online services, APIs, and libraries (with sources) that could extend Aurora while keeping the read-only catalog, verified MP3 writes, bounded payloads, and opt-in network use. Application behavior is unchanged.

## [0.28.16] - 2026-10-01

### Fixed
- Chart info in the track inspector no longer says "No chart appearances found" for tracks that show chart badges in the tracklist. Peak lookups now use the same fallbacks as the stored chart ranks: the exact title first, then the title without balanced parenthetical version suffixes (`Colour of Love (Massive version)` finds `Colour of Love`), then the chart lead as a main performer of a collaboration credit.

## [0.28.15] - 2026-09-30

### Fixed
- Report successful cover archiving only after the companion confirms completion; show pending cover recovery honestly, including results from older companions.
- Refresh mounted and previously failed artwork after a batch confirms cover completion, so replacements display their current covers.
- Use Music Library 0.157.3 for the post-import SQLite lock fix and recovery of missing covers.

## [0.28.14] - 2026-09-30

### Fixed
- Show the library match for chart songs whose library track is credited to a collaboration. When no full-credit match exists, a song matches when the chart's lead artist is one of the library track's main performers, so Official UK Singles' `JOHN LENNON – WOMAN` now finds a track by `John Lennon & Yoko Ono`. Guests after "feat.", "with", "vs", "x", or in parentheses are ignored, so remakes featuring the original artist are not matched to the original. Uses the chart matching rules shared with Music Library 0.157.1.

## [0.28.13] - 2026-09-30

### Fixed
- Stabilize Windows release verification for full Charts and live search: control page-load and debounce timers explicitly, scope DOM queries, and split incremental loading from kind/source retention checks.
- Retain real rendering coverage for 1,105 chart rows, saved full-chart views, retry recovery, and search below the first 100 entries. Verify that newer typing cancels an earlier pending search without increasing test timeouts.

## [0.28.12] - 2026-09-30

### Added
- Add **Show full chart**, **Show next 100 entries**, and **Show top 100** to Charts, with complete results across weekly, period, published US, and Aurora Score charts, including charts larger than 1,000 entries.
- Add **Find in this chart**, a live song/album-title and artist search that covers every entry in the chosen chart before applying the result limit, combines with existing filters, and preserves original chart positions.
- Remember search and result limits with the chart view, preserve selection while expanding results, and keep previous results available during updates or recoverable errors.

### Fixed
- Remove the 100-entry fetch limit that left period charts reporting more matching entries than users could browse.

## [0.28.11] - 2026-09-29

### Fixed
- Use a chart identity module shared with Music Library 0.157.0 for all chart artist/title keys. US weekly chart matching now folds accented letters like the other chart sources, and treats "&", "and", "/" and "+" joins and a leading "The" as the same artist credit.
- Track Chart info reads the identity keys Music Library stores in the US weekly archive, so peaks printed as `Daryl Hall John Oates` or `Daryl Hall / John Oates` are found for a track tagged `Daryl Hall & John Oates`. Archives from older Music Library versions keep the previous case-insensitive exact-spelling lookup.

## [0.28.10] - 2026-09-28

### Fixed
- Normalize Track Chart info artist/title lookup keys using the Music Library chart-key rules, so punctuation and accented names no longer hide matched chart entries. This restores Official UK #48, Ti i Skuddet #14, and Billboard annual #97 for Breathe’s “How Can I Fall?” while preserving the separate Hot 100 #3 weekly peak.

## [0.28.9] - 2026-09-28

### Fixed
- Match chart songs by full title first, then try a balanced-parentheses fallback with the same artist. Preserve printed titles, prefer exact titles, and leave ambiguous version matches unresolved.
- Apply the fallback to US weekly and other singles charts while retaining indexed catalog lookups and existing album preferences.

## [0.28.8] - 2026-09-27

### Fixed
- Release-note extraction accepts bracketed and plain version headings and stops at either heading style. Added extraction regression checks, including the current release, to prevent packaging failures after successful installer builds.

## [0.28.7] - 2026-09-27

### Fixed
- Genre index counts, album and artist lists, decades, related genres, suggestions, highlights, and every queue mode now share verified file-genre corrections with album search instead of reading stale imported genres. Audio files and the imported catalog remain unchanged.

## [0.28.6] - 2026-09-27

### Fixed
- Stabilized the Charts refresh integration test on shared macOS and Windows release runners with bounded startup waits, slow-start coverage, and two frontend test workers.

## 0.28.5 - 2026-09-27

### Fixed
- Inbox Rename and auto-tag rename now move nested albums to their monitored root, retaining collision checks, sidecars, and rollback.

## [0.28.4] - 2026-09-27

### Added

- Added a remembered Charts Library filter with Both (default), In Library, and Not In Library options.

## [0.28.3] - 2026-09-27

### Fixed

- Resolve missing song and album chart matches against current catalog tags, including Shakespears Sister - Stay in VG Lista 1992 after an artist correction. Preserve valid archive matches, recover links to removed catalog items, and keep matching read-only.
- Refresh retained Charts after successful tag synchronization even when the import revision is unchanged.
- Narrow song candidate lookup through distinct artist names and covering indexes instead of normalizing every catalog song.
- Added cross-source week/period coverage for tag corrections, future chart entries, match metadata, and unchanged archive IDs.

## [0.28.2] - 2026-09-26

- Added shared Chart info to selected tracks in Albums, Tracks, and Charts, with full chart names and all-time peak positions.
- Added ALL, US, UK, and NO filters, including individual published US weekly series and clearly labeled Billboard annual ranks.
- Kept chart peaks independent of the Charts page period and protected rapid selection changes from stale results.

## [0.28.1] - 2026-09-26

### Fixed

- Opening Tags now requeues saved album-artist edits when the catalog still has the old artist, including previously blocked syncs. Install Music Library 0.155.1 or newer, then reopen the affected album’s Tags to synchronize its card and aartist search results without rewriting MP3s.

## [0.28.0] - 2026-09-26

### Added

- US weekly Charts picker for every imported series, including Country and Rock, with available years, exact publication dates, previous/next week controls, and a generated yearly song ranking.
- Read-only integration with Music Library's weekly archive and conservative song-to-catalog matching for playback, artwork, ratings, and library navigation. Missing archives explain how to prepare them in Music Library.
- Clickable Album (Year) in the Charts Track sidebar, plus printed chart-entry dates. Saved Charts preferences include the US series and exact week.
- Show more songs for chart results beyond the first 20, retaining source ranks above 100.

### Validation

- Regression coverage for exact calendar dates, duplicate source rows, matching/version boundaries, large chart ranks, picker preferences, and matched-album navigation; browser preview remains sample data.

## [0.27.2] - 2026-09-26

### Fixed

- Make the Charts back-navigation scroll test begin with a wheel gesture and verify the saved offset before leaving. This removes a timing race with the earlier page's scroll restoration in the macOS release gate.

## [0.27.1] - 2026-09-26

### Added

- In the Tracks sideview, the album name beneath the artist and a new Album (Year) metadata row open that exact album in Albums view. Back returns to the previous track selection.

## [0.27.0] - 2026-09-25

### Added

- Ratings → Tonight’s Album: three whole-album suggestions for Comfort, Discovery, or Finish something, with a listening-time budget, optional description, local factual reasons, album playback, and library navigation.
- Jev through OpenRouter’s Decisions API, pinned to `typesafe/jev-1.13`, with secure credential settings, an explicit connection test, bounded metadata requests, response validation, and local ranking fallback.
- Explicit per-intention Good fit, Not for this, and None of these feedback with reset; saved suggestions retain their original context across navigation and restart and refresh only on request. Catalog and music tags remain unchanged.
- Local duration, file availability, banned-track, rating completeness, and available-history checks, with complete-album validation again before playback. Browser preview labels sample data and never accepts real keys.

## [0.26.21] - 2026-09-25

### Fixed

- Requeue an album title saved in its MP3 tags when Music Library still holds the old title, including a previously blocked rename. Opening Tags projects the file title and schedules catalog repair without changing the MP3s again. Use Music Library 0.151.2 or later for automatic catalog and search updates.

## [0.26.20] - 2026-09-24

### Fixed

- Size the Track and Time columns in expanded Albums tracklists with the selected text size so their headings and full durations remain visible on Mac and Windows.

## [0.26.19] - 2026-09-24

### Fixed

- Let Mac global rating and Love shortcuts use the verified Tonehavn edit path in Network Mode instead of failing the direct-write guard. Queue those edits in order, keep the keypress's now-playing track as the target, and show the updated tags only after the PC confirms them; preserve Windows shortcut behavior.

## [0.26.18] - 2026-09-24

### Fixed

- Compile the macOS-only media playback event helper only on macOS, restoring the Windows Rust lint and release build.

## [0.26.17] - 2026-09-24

### Fixed

- Register Aurora with macOS Now Playing so physical media keys control the current Aurora track and playback state, and show its title, artist, album, duration, and progress.
- Use Command–Option global shortcut defaults on macOS, keeping the numeric keypad rating keys for full-size keyboards. Migrate only unchanged legacy defaults and preserve custom bindings and all Windows defaults.
- Show Mac modifier symbols and platform-specific shortcut guidance in Settings.

## [0.26.16] - 2026-09-24

### Fixed

- Restore the Windows release build by running `/Volumes`-specific SMB mapping assertions only on macOS; keep share URL parsing covered on both platforms.

## [0.26.15] - 2026-09-24

### Fixed

- Open configured Mac music SMB shares through Finder when Network Mode starts, and offer a manual reconnect in Connections.
- Resolve music and artwork by SMB server and share identity, so changing `/Volumes` suffixes cannot select the wrong drive. Show connection status for each root and a specific missing-share playback error.
- Recognize existing IP-address mount mappings as drive-letter SMB shares without changing the settings file used by earlier Aurora versions.

## [0.26.14] - 2026-09-23

### Fixed

- Keep Albums **Added · newest** ordering consistent across computers when the Music Library catalog is current but Aurora's broader synchronized state has diverged. Import only newer per-album addition records, preserve unrelated conflicting state, and refresh an already-open Albums view when the ordering metadata changes.

## [0.26.13] - 2026-09-23

### Added

- Add **Shuffle playlist** beside **Play playlist**, playing every available song once in a shuffled order that continues through long playlists.

### Fixed

- Keep long playlist names within the sidebar flyout and Playlists list at larger font sizes.
- Start regular playlist playback in saved order even if the player's shuffle mode was previously enabled.

## [0.26.12] - 2026-09-23

### Added

- Replace the playlist sidebar previews with saved Music Library playlists from the read-only catalog. Open and refresh playlists in Aurora, see their songs in saved order, and play from any available song.
- Resolve saved playlist files against current catalog records, report unavailable entries, and refill the bounded playback queue as long playlists advance.

## [0.26.11] - 2026-09-22

### Added

- Show Rating Completeness in Charts album details as a percentage and rated/total track count from the matched local album.

## [0.26.10] - 2026-09-22

### Fixed

- Restore Charts type, source, applied period/week and artist filters, year basis, and selected entry after restarting Aurora, alongside the existing saved scroll position. Invalid or unavailable browser storage falls back safely.
- Fit Charts controls, calendar, source tabs, ranking columns, and score cards to the actual panel width so the inspector no longer causes right-edge clipping.

## [0.26.9] - 2026-09-21

### Fixed

- Fix genre-save rollback on Air Supply's *The Christmas Album*: the legacy comment in "Silent Night" contains non-ASCII language bytes that the ID3 library incorrectly writes as UTF-8.
- Generalize the existing private-frame workaround to affected Latin-1 fields in comments, unsynchronized/synchronized lyrics, identifiers, extended links, objects, and artwork, including chapter containers. Share the writer across tag-editor and Inbox saves without weakening metadata/audio verification or rollback.
- Add raw-byte fixtures for ID3v2.2/v2.3/v2.4, repeated writes, nested comments, the exact failing comment payload, and rejection of unintended comment/private-data changes.

## [0.26.8] - 2026-09-21

### Fixed

- Preserve Latin-1 owner bytes in private ID3 frames when saving tags or Inbox edits. The ID3 library previously re-encoded those bytes as UTF-8, causing the preservation check to reject genre changes on albums such as Clay Aiken's *Merry Christmas With Love*.
- Keep strict metadata/audio verification and rollback protection. Add ID3v2.3 and ID3v2.4 regression coverage for multiple private frames, non-ASCII owners, binary data, and rejection of unintended private-data changes.

## [0.26.7] - 2026-09-21

### Fixed

- Enable the Album inspector in every library Albums view, including Universe, Songs, Artists, and Tags. Keep album actions available when switching between Track and Album details.
- Add **Remove Album** beside **Move to Inbox** in expanded album details so removal does not depend on the sidebar tab.
- Move removed albums to `D:\MUSIC_NOT_ALBUMS\`, outside the music library. Require Music Library's updated destination before accepting a removal preview.

## [0.26.6] - 2026-09-21

### Fixed

- Make Charts **Open in Library** use an exact `album:"…"` search instead of searching all metadata. Prefer the existing matched catalog album's title so chart spelling and edition differences still find the library release; fall back to the chart title if that catalog title is unavailable.
- Keep matched album IDs and titles together when aggregating period charts, and escape embedded quotes in generated queries. Align browser-preview quote handling with the native catalog parser.
- Cover exact-title results, different catalog titles, unavailable matches, quoted titles, historical chart sources, period aggregation, and Charts-to-Albums navigation with regression tests.

## [0.26.5] - 2026-09-20

### Fixed

- Fixed Inbox **Apply & rename** rejecting MP3s that do not yet have ID3 tags. Rewind after an unsuccessful ID3 probe so audio checksums cover the complete original stream and match the newly tagged copy. The shared verifier also protects manual tag and cover edits.
- Include the affected filename and verification reason in staged Inbox tag errors while preserving the guarantee that originals remain unchanged.
- Added regression coverage for complete untagged audio checksums, first-tag writes in ID3v2.3/v2.4, and tagging plus renaming a mixed tagged/untagged album.

## [0.26.4] - 2026-09-20

### Fixed

- Prevent the Windows release verification gate from timing out in the Charts navigation regression test. Test source and period retention independently for Back and sidebar navigation, and scope DOM queries to the relevant navigation, chart, and table. Retain checks for selected rows, exact scroll offsets, hidden and restored content, and no redundant chart reloads; keep the default five-second timeout.

## [0.26.3] - 2026-09-20

### Fixed

- Retain visited page views instead of resetting Charts, History/report tabs, publisher/year modes, genre sorting, Ratings, Inbox selections, and Artist tabs on return. Pause effects on hidden pages and preserve loaded result pages until filters, refreshes, or catalog updates require new data.
- Give library destinations independent filters, results, selection, expanded album, and inspector snapshots. Keep the Universe history preview separate from the full History list.
- Add a compact, always reachable **Back to…** control to every page, with navigation history for sidebar changes, Artist links, and album/library drilldowns; restore scroll after retained content becomes visible.

## [0.26.2] - 2026-09-20

### Fixed

- Match artist-page library summaries and albums without case sensitivity, so an uppercase artist link such as `MARILLION` finds releases cataloged under `Marillion`. Include every casing in album counts, release timelines, and paginated album results while keeping similarly named artists separate.
- Keep browser-preview artist details, albums, and tracks consistent with case-insensitive catalog lookups; add coverage for artist-page album navigation, release years, playback selection, and album pagination.

## [0.26.1] - 2026-09-19

### Fixed

- Aurora 0.26.1 imports an Inbox selection or multiple monitored folders as one reviewed batch, including albums assigned to different music roots. Music Library creates one database recovery backup and applies the complete catalog change in one transaction. Individual destinations, replacement confirmation, verified file copies, source retention on failure, and safe stale-preview retries are preserved. This requires Music Library 0.150.1 or newer; older helpers display an update message.

## [0.26.0] - 2026-09-19

### Added

- Dedicated artist pages inspired by the library's dark visual style, with fanart.tv backgrounds and portraits, MusicBrainz origin/formation/birth/death facts, Last.fm biography, top ten global tracks, and similar artists. No Follow action is shown.
- Local albums and paginated tracks, playback/shuffle of loaded tracks, a release timeline, and twelve months of registered listening history with personal top tracks. Global Last.fm counts stay separate from personal plays.
- fanart.tv project and optional personal/VIP credentials in Settings → Metadata, stored in the operating system vault; bounded provider requests and a device-local cache retain successful responses during outages.
- Lazy artist-page loading through Suspense and scoped React View Transitions, independent source loading, retries, reduced-motion support, and guards against stale artist responses.

### Changed

- Artist links in Albums and other library surfaces open the artist page instead of replacing the album search with an `aartist:` filter. Back restores library results, selection, and scroll.

## [0.25.28] - 2026-09-19

### Added

- Add a **Destination for all albums** selector above the scrolling Inbox move list so one choice sets the destination for the entire selection.
- Keep individual destination overrides, display mixed destinations accurately, and clear reviewed previews and replacement confirmation whenever destinations change.

## [0.25.27] - 2026-09-19

### Added

- Add an Inbox **Move selected (N)** toolbar action for single albums, Ctrl-click selections, and Shift-click ranges, including selections across monitored folders.
- Preview and confirm destinations for only the selected album folders using the existing Music Library mover, cover archive, replacement review, and guarded stale-plan retry workflow. Unselected albums remain staged and do not block selection readiness.
- Reject selected-album previews that include extra or different albums, and wrap Inbox toolbar actions to keep their labels readable in narrower windows.

## [0.25.26] - 2026-09-19

### Changed

- Animate artist selection, independently arriving catalog and MusicBrainz inspector sections, collection changes in Genres, Years, Publishers and Ratings, and subtle Universe/Observatory page changes.
- Keep rating/love edits and background album reconciliation immediate, with reduced-motion and unsupported-WebView fallbacks.

### Fixed

- Start album file reconciliation after the selected detail commits, preventing an urgent readback from interrupting ViewTransition snapshot capture.
- Activate album detail transitions on selection and completed loads, including cross-row replacement; remove the delayed duplicate closing panel and competing CSS animation.

## [0.25.25] - 2026-09-18

### Changed

- Streamline the Albums detail drawer in Deep Explorer by focusing directly on the album header and track list, removing the secondary Reviews & Rating Analysis, Global Popularity, and Related Albums sections.
- Remove detail tab navigation from the album drawer, simplifying album inspection and track playback.

## [0.25.24] - 2026-09-18

### Fixed

- Preserve scroll position and album selection when editing tags and saving in Deep Explorer, preventing unexpected jumps back to the beginning of the albums list.
- Prevent unpreserved view resets and detail closures in `applyTrackChanges` by preserving current explorer view and active album when query fields update.
- Ensure in-place explorer reloads request the full currently loaded album window instead of truncating to page 1.
- Guard the main scroll container against spurious zero-scroll overwrites while catalog reloads and tag edits complete, and reapply the saved scroll position once content is ready.
- Prevent unintended View Transitions on track updates within the album detail drawer by defaulting `update` transitions to `none` when section reveal `enter` is configured.

## [0.25.23] - 2026-09-18

### Fixed

- Prevent track multiplication and overlapping Reviews cards when clicking between albums in Deep Explorer by removing drawer-level View Transition crossfades across distinct albums.
- Scope album detail View Transitions strictly to tab switches within an open album, preserving native CSS open/close drawer animations.
- Prevent layout crossfades during asynchronous track data loading when selecting an album.

## [0.25.22] - 2026-09-18

### Fixed

- Prevent black flash across the entire window during album selection and content transitions by assigning `view-transition-name: none` to `:root` and removing `display: none` from `::view-transition-group(root)`.
- Keep the application chrome, player, sidebars, and album grid continuously rendered in the DOM while scoped content transitions animate.

## [0.25.21] - 2026-09-18

### Changed

- Add React 19.3 `<ViewTransition>` and independent `<Suspense>` boundaries to album detail in Deep Explorer, smoothing selected album drawer transitions and tab switching without layout flashes.
- Reveal album detail sections independently: Tracks, Reviews & Rating, Global Popularity, and Related Albums reveal without blocking each other, and can be viewed together in Overview or filtered individually via tab navigation.
- Add quick track activation from the Global Popularity section and direct album switching from Related Albums cards.

## [0.25.20] - 2026-09-16

### Fixed

- Save ratings and full tag edits on MP3s with maximum-length filenames using short, deterministic working and backup names instead of appending to the original filename.
- Use Windows extended-length paths for atomic saves and recovery moves when full paths exceed the legacy path limit.
- Keep undo paths bounded and recover interrupted undo operations using their journaled naming scheme, including earlier releases.

## [0.25.19] - 2026-09-16

### Changed

- Upgrade React, React DOM, and their TypeScript definitions to 19.3 and add 160 ms content transitions to Listening Report results, Report/History tabs, chart results, and chart source comparisons.
- Keep previous reports and charts visible during refresh, with immediate controls, retryable errors, reduced-motion support, and an immediate-update fallback for older WebViews. Retain the existing Suspense loading boundary for Listening Report.

### Fixed

- Keep Listening Report chart axes aligned with the displayed data until a replacement report is ready.
- Fit the report controls and charts to the available content width when sidebars leave a narrow report panel.
- Ignore pending chart-detail responses after leaving Charts or replacing the chart, including empty results.

## [0.25.18] - 2026-09-13

### Fixed

- Display embedded MP3 covers for albums without an archive index entry, including previously saved artwork such as Cool As Ice. Keep indexed archive validation and replacement intact.
- Refresh album cards, details, track/player artwork, and the Tags preview after saving a replacement cover, including images that previously failed to load.
- Avoid claiming that an archive was replaced when only embedded artwork was saved.

## [0.25.17] - 2026-09-12

### Fixed

- Avoid repeated per-album track scans in album and artist search predicates, including `genre:soundtrack AND year:1997`. Preserve exact counts, pagination, and negated filters when orphan tracks exist.
- Load saved file corrections through indexed track identities instead of scanning the full catalog before showing local search results.
- Scope saved genre/deletion corrections to the selected album when opening its tracks, including background detail refreshes.

## [0.25.16] - 2026-09-11

### Fixed
- Make album Love search filters follow verified deletions and pending edits immediately, matching displayed album metrics before catalog synchronization.
- Synchronize explicitly verified track deletions from Aurora into Music Library, including album metrics, search records, and deletion history. Retain pending work when file or catalog validation fails.

## [0.25.15] - 2026-09-10

### Fixed

- Keep every track chart ranking fully visible before the popularity flame and artist name in album details; title and artist text truncate instead of overlapping TI ranks.

## [0.25.14] - 2026-09-10

### Fixed

- Recalculate affected album-card ratings, scores, Love counts, and duration from surviving tracks and saved ratings during local and background refreshes. Deleting the only rated/loved track no longer lets stale catalog metrics reappear when another album updates.
- Recalculate the open album immediately after successful track deletion.

## [0.25.13] - 2026-09-10

### Fixed

- Persist verified pending deletions and file genres in a device-local correction cache, so restarted searches and album views do not resurrect known deleted bonus tracks or forget genre exclusions. Recalculate album completeness from cached deletions and current saved ratings.
- Treat unavailable folders as unknown rather than deleted; preserve verified corrections while offline, revalidate restored files, and invalidate observations after a new track import. Keep the cache independent of synced catalog/state snapshots.
- Save successful Aurora deletions immediately and exclude verified missing tracks before search/detail pagination.

## [0.25.12] - 2026-09-10

### Fixed

- Pending tag recovery restores orphaned retry entries and gives previously blocked folders one fresh attempt. Guarded per-file metadata sync can import ratings even when missing bonus tracks prevent whole-album reconciliation; unresolved folder differences remain queued for review.

## [0.25.11] - 2026-09-10

### Fixed

- Open saved startup searches and Library track, album, and artist searches from local catalog data and saved rating-completeness edits before checking pending music files.
- Reconcile pending genres and deletions in the background, replacing results, counts, and cursors together while retaining local results if the share fails. Serialize refreshes and discard superseded search/pagination work.

## [0.25.10] - 2026-09-10

### Fixed

- Show local album tracks and saved rating/Love edits before checking pending music files, keeping slow Mac music shares out of the initial album loading path.
- Scope background genre reconciliation to the selected album, retain local results on refresh failure, and ignore stale refreshes after switching albums.
- Avoid repeating file reconciliation for Last.fm popularity and record local versus live album timing stages.

## [0.25.9] - 2026-09-10

### Fixed

- Use supported Windows atomic-replacement flags and retry temporary sharing/lock conflicts without deleting existing settings or snapshots.
- Run storage-heavy Rust CI tests serially and allow longer test-only persistence waits; retain production save deadlines and surface shortcut migration errors in test failures.

## [0.25.8] - 2026-09-10

### Fixed

- Normalize Windows and Unix release-note line endings before combining signed platform assets.
- Wait for the initial tag-editor load before testing focus refresh, avoiding a CI timing race.

## [0.25.7] - 2026-09-10

### Fixed

- Correct the macOS universal-binary verification command so signed and notarized installers can proceed to release publication.

## [0.25.6] - 2026-09-10

### Fixed

- Verified that title edits are written to MP3 TIT2 tags while preserving audio and unrelated tags. Music Library 0.145.20 accepts corrected titles during automatic metadata synchronization.

## [0.25.5] - 2026-09-08

### Added

- Universal macOS DMG installers and signed updater archives in each version-bump release, with Apple signing/notarization verification and a combined Windows/Apple Silicon/Intel updater manifest. Publish only after all platform assets pass validation.
- Private interactive helper for configuring Apple signing credentials in GitHub secrets.

### Fixed

- Restart Aurora after an in-app Mac update, expose manual update checks with visible results, and prevent overlapping installation/check operations.

## [0.25.4] - 2026-09-08

### Added

- Send Network Mode inline whole-star rating and Love edits to Tonehavn 0.38.5 or newer through the saved trusted session, with exact-file identity and expected-value checks. Mirror confirmed values and album aggregates into the local Mac catalog; retain an overlay and report a refresh requirement if local mirroring fails.

### Changed

- Song rating hit targets select whole stars. Calculated album ratings retain fractional values. General tags, Ban, undo, and other music-file mutations remain disabled in Network Mode.


## [0.25.3] - 2026-09-08

### Added

- Tonehavn trusted-device sign-in, session verification/restoration and server-side sign-out in Connections. Store session credentials in the native credential vault, require verified HTTPS without redirects, and keep passwords and authenticator codes out of saved settings. Remote music editing remains disabled.


## [0.25.2] - 2026-09-08

### Fixed

- Publish Mac state and listening-history snapshots over SMB when full-disk flush is unsupported. Fall back to `fsync` only for that error; preserve other flush failures and snapshot validation.


## [0.25.1] - 2026-09-08

### Fixed

- Preserve the platform-specific Network Mode default while allowing Windows Clippy checks to recognize the intentional manual implementation.

- Prevent asynchronous preloaded-track skips from crediting the previous song’s position to the new listening session and registering plays too early. Keep new-track position at zero until the audio queue completes the skip, without blocking playback commands.
- Add an audio-queue regression covering a skip after 41 seconds followed by 20 seconds of listening and the 30-second play threshold.

## [0.25.0] - 2026-09-08

### Added

- Bound Mac snapshot-download waits and outstanding workers so a busy SMB file cannot indefinitely block startup; keep Network Mode shutdown local.

- Stage Mac sync snapshots locally before SQLite validation, comparison, or sealing; upload complete files before atomic publication to avoid SMB SQLite locking delays.

- Mac Network Mode with local catalog selection, mounted music/artwork roots, configurable snapshot sync, native artwork URLs and Keychain support. Network Mode blocks music-file mutations and recovery. macOS app/DMG packaging uses a platform override.

## 0.24.41 — 2026-09-07

- Added `dissolved:`, `founded:`, `dead:`, and `born:` artist lifespan searches, `minutes:` duration ranges, and decimal `ar:` album rating ranges.
- Added context-sensitive `bb:`, `uk:`, and `vg:` chart status/rank searches, plus Songs-only `ti:` and `nt:`.
- Documented all new fields, inclusive range boundaries, missing metadata, and combined examples in `docs/search.md`.

## 0.24.40 — 2026-09-07

- Replace four fixed chart shortcuts with one year-selectable seasonal preset picker.
- Add an inline From/To Year and Week/Month custom range with chronological validation.
- Add an accessible advanced-filter dialog for artist country, Person/Group, and Alive/Dead/Active/Disbanded status using Music Library's stored MusicBrainz metadata.
- Apply filters before result limits, including chart counts, playback queues, and the Aurora Score shelf. Unknown metadata does not match active filters.


All notable Aurora changes are recorded here.

## [Unreleased]

## [0.24.39] - 2026-09-06

### Fixed
- Prevent infinite scrolling from using the previous search cursor while a replacement search is debouncing or loading. Artist links replace the album list without appending to old results or cancelling the replacement request.
- Preserve background-refresh results only when the loaded view and filters match the current search.

## [0.24.38] - 2026-09-06

### Fixed
- Save newly selected artwork from Tags for albums without an existing cover. Embed and verify the cover in the selected MP3s without requiring a pre-existing archive image. New archive artwork still requires Music Library cover import. Existing archive replacements retain their validation and rollback safeguards.

## [0.24.37] - 2026-09-06

### Fixed
- Search pending file genres before filtering and counting albums, including `love=1 AND cr=99 NOT genre:scores OR soundtrack`. Album details use the same verified genres, preventing stale catalog values from flashing on selection.
- Reuse unchanged file-tag reads and refresh active search results when the Tags editor discovers a genre change. Pending edits remain queued without rewriting MP3s or modifying the read-only catalog.
- Start automatic sync when Tags discovers a pending genre, without resetting retry receipts when the album is opened again.

## [0.24.36] - 2026-09-06

### Fixed
- Allow Tags to open albums with more than 100 file-versus-catalog genre differences. Queue reconciliation atomically under the existing folder limit without rewriting audio files.

## [0.24.35] - 2026-09-06

### Fixed
- Stop automatic per-track retries when Music Library reports that an album needs reviewed reconciliation. Retain blocked edits and their error without allowing background sync to enter a whole-catalog import; pair with Music Library 0.145.14.

- Require the companion bounded-sync capability before automatic tag sync, keeping queued edits pending when Music Library still needs an update.

## [0.24.34] - 2026-09-06

### Fixed
- Keep Next, playback refreshes, and other transport actions responsive during slow history/state writes by moving persistence to an ordered background worker. Preserve event timestamps, play thresholds, and stable session identities across retries.
- Drain pending local history and queue state before normal exit or updater installation; keep the app open with pending work retained if storage cannot finish.

## [0.24.33] - 2026-09-06

### Fixed
- Give foreground bridge operations priority between individual background sync requests and prevent overlapping retry workers.
- Stop structural metadata-only catalog mismatch retries immediately without losing queued edits or overwriting newer work.
- Distinguish removal queue wait from preparation and display Music Library's separate backup, search, catalog, statistics, chart, and commit phases. Record bridge queue and phase durations through the existing nonblocking timing logger.
- Pair with Music Library 0.145.13 for album-scoped removal without full-catalog preview staging and comparisons.

## [0.24.32] - 2026-09-06

### Added
- Local rotating timing diagnostics for shortcut arrival, worker scheduling, playback lock waits and transitions, and rating-save stages to investigate intermittent delayed track changes.
- A bounded background log writer keeps filesystem logging off playback and shortcut threads and reports dropped records.

## [0.24.31] - 2026-09-05

### Fixed
- Album moves show their actual Music Library phase and transferred-file count, with request correlation so other background operations cannot replace the status.
- Pair with Music Library 0.145.11 for targeted catalog removal without rebuilding retained track and search rows.

## [0.24.30] - 2026-09-05

### Fixed
- Album move operations survive navigation, retain the original target and visible errors, and preserve the newly selected album.
- Resolve catalog album folders consistently across ordinary and verbatim Windows paths for removal and Inbox moves (Music Library 0.145.10).

## [0.24.29] - 2026-09-05

### Added
- Albums sidebar removal to `D:\MUSIC\_NOT\_ALBUMS`, using verified folder transfer and transactional catalog removal, with immediate Albums refresh and cleanup warnings. Requires Music Library 0.145.9 or newer.

## [0.24.28] - 2026-09-05

### Fixed

- Restore window size, position, and maximized state across normal closes and updates; explicitly save geometry before the updater exits.
- Persist explorer pagination, selected album track, and scroll offsets so restarting in Albums returns to the expanded album at the saved position, including albums beyond the first page and slow-loading detail.

## [0.24.27] - 2026-09-05

### Fixed

- Reading Tags now updates the visible track and album metadata from the verified MP3 values and queues files with stale catalog genres for Music Library synchronization. This fixes an album showing an old genre such as Soul while Tags shows Southern Soul, without rewriting any MP3 tags.
- Album detail refreshes project the consistent genre from a complete track list instead of restoring an older album summary genre.

## [0.24.26] - 2026-09-04

### Changed

- Rating-completeness searches now use Aurora's live projected album state, including verified rating overlays and queued missing-track deletions that Music Library has not imported yet.
- Music Library busy, locked, unavailable, timed-out, and companion-upgrade failures now remain durably retryable without consuming the three-attempt budget for permanent folder validation failures. The existing queue is reopened once during migration, every live tag overlay missing from that queue is added, and background work proceeds oldest first so a steady stream of new edits cannot starve older changes.
- When an unrelated whole-folder validation problem prevents synchronization, Aurora now attempts each verified pending-overlay MP3 through Music Library's guarded exact-file path before retaining the folder-level issue for attention.

### Fixed

- Prevented stale Music Library album aggregates from making fully rated albums match incomplete `cr:` searches after Aurora had already verified the underlying MP3 changes.

## [0.24.25] - 2026-09-04

### Changed

- Every catalog search field now accepts either `:` or `=` as its separator, with `:` retained as Aurora's documented convention.
- Completeness and loved-track-count searches now accept inclusive closed and open `..` ranges such as `cr:50..80` and `love:1..3`, while the existing `cr:80`, `love:1`, and `love:0` shorthands keep their meanings.
- Updated the search guide and in-app help with equivalent-separator examples for text, country, completeness, and Love searches.

## [0.24.24] - 2026-09-04

### Added

- Added album-wide `cr=` catalog search for an inclusive maximum rating-completeness percentage, using Music Library's rated-tracks divided by total-tracks calculation.
- Added album-wide `love=1` and `love=0` catalog search for albums with or without at least one loved track.
- Documented rating completeness, Love, and origin-country catalog search in the search guide.

## [0.24.23] - 2026-09-04

### Changed

- Album cards, expanded Album Detail, and the Albums sidebar inspector now show Album Rating and Album Score with two decimal places where available.

## [0.24.22] - 2026-09-04

### Changed

- Pinned local and CI Rust builds to 1.98.1 so routine `stable` updates no longer invalidate both Windows build caches unexpectedly.
- Allowed trusted master and manual workflows to retain Rust dependency caches when a later step fails; pull requests remain restore-only and cannot publish failed-run caches.
- Documented the pinned-toolchain policy for future automated changes.

## [0.24.21] - 2026-09-04

### Fixed

- Updated the native Inbox progress reader to satisfy the release workflow's current Rust Clippy warnings-as-errors gate without changing runtime behavior.

## [0.24.20] - 2026-09-04

### Added

- Added live Inbox intake stages for preview and apply, including exact file, byte, and percentage feedback during album transfer and explicit safety context while the catalog is being committed.

### Changed

- Removed the unconditional second preview before applying an already-reviewed folder batch. Aurora now applies that plan directly and rebuilds it only when Music Library reports a stale plan.
- Streamed Music Library companion progress through Aurora's existing bridge exchange without changing the version-1 request or response contract.

### Fixed

- Eliminated synchronous full-database vacuuming after small Aurora intake batches in the companion and removed immediate duplicate destination hashing while retaining independent SHA-256 verification before and after the catalog commit.

## [0.24.19] - 2026-09-02

### Fixed

- Kept catalog-refresh preservation pending while Inbox, Ratings, or another dedicated page is visible, so returning to Albums retains the expanded album, lazy-loaded results, selection, and scroll position after work elsewhere changes the catalog.

## [0.24.18] - 2026-09-02

### Fixed

- Prevented Inbox, Charts, and other dedicated destinations from switching the hidden Library explorer to Tracks, so returning to Albums keeps the previously expanded album open with its existing detail state.

## [0.24.17] - 2026-09-02

### Changed

- The album sidebar Format row now combines Music Library's database-backed audio type with the rounded album-average bitrate, such as `MP3 · 320 kbps`, while preserving the existing fallback when quality data is unavailable.

## [0.24.16] - 2026-09-01

### Fixed

- Kept expanded album details rendered during background catalog refreshes after rating changes, preserving the exact album scroll position instead of collapsing the track table and jumping upward.

## [0.24.15] - 2026-09-01

### Fixed

- Preserved destination-specific scroll positions when moving around Aurora, including delayed restoration for pages whose content finishes loading asynchronously.
- Kept the Albums explorer workspace mounted and reused its loaded request state across navigation, preserving lazy-loaded batches, album details, selections, filters, and sort order instead of replacing the view with the first 50 results.

## [0.24.14] - 2026-09-01

### Fixed

- Cleared the strict Rust Clippy check for the genre trends report test fixture so CI can complete the release workflow.

## [0.24.13] - 2026-09-01

### Added

- Added a responsive **Genre trends** section to Listening Report. Aurora ranks the top five genre-tagged registered plays for the active date and device filters, keeps those rows stable across the chart buckets, shows each genre's share of all registered plays, compares that share with the previous equal period, and discloses plays without genre metadata.

## [0.24.12] - 2026-08-31

### Fixed

- Stabilized Inbox Auto-Tagger refresh coverage by waiting for the selected album action to become ready before opening the tagger.

## [0.24.11] - 2026-08-31

### Fixed

- Restored full-width artist names in Listening Report rows by limiting circular play-button sizing to the actual track play controls.

## [0.24.10] - 2026-08-31

### Added

- Artist names across Albums, album and track inspectors, the player, Listening Report, History, and Charts are now smart links. Activating one opens Albums with an exact `aartist:"Artist Name"` search while preserving row and playback actions.

### Fixed

- Exact catalog searches now support artist names containing quotation marks by accepting doubled quotes inside quoted values.

## [0.24.9] - 2026-08-31

### Fixed

- Kept the Artists page responsive while uncached Last.fm portraits are fetched, decoded, and cached. Artist-image protocol requests now resolve asynchronously instead of blocking WebView resource handling during searches and artist selection.

## [0.24.8] - 2026-08-31

### Fixed

- Replaced the Artists page's hard-coded empty history state with registered-play totals and latest-play timestamps aggregated across Aurora's available device histories.

## [0.24.7] - 2026-08-31

### Fixed

- Prevented Windows WebView2 from locking Aurora when a populated top-bar search first receives focus. Pointer clicks and `Ctrl+K` now focus an empty native control before restoring the controlled query and caret on the next frame.

## [0.24.6] - 2026-08-30

### Fixed

- Kept the unmatched-track recovery confirmation centered and fully visible above sticky Auto-Tagger table headers on short screens. The confirmation now has a bounded scrolling overlay, and Escape returns to release review without closing the Auto-Tagger.

## [0.24.5] - 2026-08-30

### Added

- Added a reversible **Confirm match** override for misspellings and provider errors. Each unresolved release track can be assigned to one unmatched local file; Aurora then uses the release title and track position for tagging and treats the user-confirmed pair as safe reconciliation evidence.

### Fixed

- Album Auto-Tagger now treats dotted and spaced initialisms such as `L.U.S.T`, `L. U. S. T.`, and `L U S T` as the same title as `Lust`, preventing an obvious match from appearing as one missing and one extra track.

## [0.24.4] - 2026-08-30

### Changed

- Made the Album Auto-Tagger's complete working content vertically scrollable behind its fixed action footer, enlarged release matches to show at least five rows, and constrained responsive search, metadata, field-selection, track, and footer layouts so Maximum text and lower-resolution windows no longer clip the right edge.

## [0.24.3] - 2026-08-30

### Added

- Added a default-on **Prefer the original edition** Auto-Tagger search mode with separate Original and Edition years, visible release track counts, and original-release prioritization that no longer hides a canonical release merely because the Inbox folder contains bonus tracks.
- Added one-to-one track reconciliation for exact, likely, extra, missing, and ambiguous tracks. Automatic extra-track removal is available only after every release track has a confident match and a dedicated confirmation names the affected MP3s.
- Added verified Inbox recovery for removed bonus tracks. Aurora copies each selected extra outside monitored folders, verifies the complete file hash, applies tags, removes extras, and renames as one rollback-aware workflow while retaining successful recovery copies.

### Fixed

- Auto-Tagger now writes the release group's earliest date to Aurora's Original Year and the selected concrete edition date to Release Year instead of collapsing the edition date into Year.

## [0.24.2] - 2026-08-30

### Changed

- Library cover replacements now also replace the exact `C:\_code\music_backup_v5\AlbumCovers` file mapped by `album_covers.album_id`. Aurora stages and validates a format-compatible archive image, installs it only after every MP3 verifies, and restores both the old archive image and the MP3 batch if the archive replacement fails.

## [0.24.1] - 2026-08-30

### Changed

- Open album cards and Album Detail now project rolling Album Rating and Album Score values immediately from the visible complete track list when a track rating or Love changes, without waiting for tag import, cover work, or catalog refresh. Partial values stay provisional and do not enter global album-rating filters or charts.

## [0.24.0] - 2026-08-30

### Added

- Added album-cover replacement to the Albums and Inbox **Tags** editors. Clicking the cover opens the native image picker in the album folder and stages a preview until the shared **Save** action embeds it in every album MP3.
- Added cover-only and combined tag/cover transactions with bounded image validation, exact post-write artwork checks, preserved non-front pictures and audio bytes, complete-album rollback, and artwork-aware startup recovery.
- Added a contained selected-artwork preview route backed by short-lived opaque tokens rather than frontend filesystem paths.

### Changed

- Inbox cover changes now apply to every MP3 in the selected album even when ordinary tag edits are scoped to only some tracks.

## [0.23.13] - 2026-08-30

### Added

- Opened albums now show each track's duration in a **Time** column between **Track** and **Rating**.

## [0.23.12] - 2026-08-29

### Added

- Inbox now discovers FLAC and APE album folders and offers one fixed **Convert to 320 kbps MP3** action before tagging or intake.
- Each conversion uses a same-folder temporary MP3, preserves source metadata and attached artwork through FFmpeg, verifies a readable 320 kbps output with duration, installs it without overwriting an existing MP3, and deletes the source only after verification succeeds.

## [0.23.11] - 2026-08-29

### Added

- Inbox scans each staged MP3 for format, size, bitrate, and duration, caches unchanged results between refreshes, reports unreadable audio as a readiness issue, and shows the album aggregate in the inspector.
- Album inspectors now show the real format aggregate already stored in Music Library's shared quality tables.

### Changed

- Aurora Inbox intake now completes the Music Doctor workflow for new releases by validating published MP3 audio and persisting its quality data during the reviewed Music Library catalog transaction.

## [0.23.10] - 2026-08-29

### Fixed

- Accepted MusicBee `LOVE RATING` and other compatible user-text values with a trailing ID3 null terminator, so albums containing those valid frames open in the tag editor instead of reporting an unsupported Love value.

## [0.23.9] - 2026-08-29

### Added

- Made embedded front-cover consistency part of Inbox readiness. Every MP3 must contain exactly one valid, identical front cover before album- or folder-level intake can proceed.
- Added an Inbox artwork repair action that reuses the first usable embedded album image or a user-selected JPG, PNG, GIF, BMP, or WebP, stages same-folder MP3 copies, preserves non-cover frames and audio bytes, verifies every installed cover, and rolls the complete album back if any replacement fails.
- Added per-album embedded-artwork coverage to the Inbox inspector and made Inbox thumbnails prefer the standard front-cover frame.

## [0.23.8] - 2026-08-29

### Fixed

- Stabilized the Inbox `Ctrl+R` rename verification by waiting for the asynchronously loaded selection to enable Rename before sending the shortcut, preventing runner-speed-dependent CI failures.

## [0.23.7] - 2026-08-29

### Fixed

- Moved available album chart rankings onto their own card row between duration and rating so dense chart data cannot hide the album rating or score.
- Replaced `US`, `UK`, and `NO` album-chart abbreviations with the shared bundled country SVG flags while retaining compact numeric ranks and leaving single-chart abbreviations unchanged.

## [0.23.6] - 2026-08-29

### Added

- Added Music Library's bundled SVG origin-country flags beside Album Artist in album cards, opened album detail, and the Album inspector without adding flags to individual track rows.
- Added `country:` catalog search by imported origin-country name or two-letter code, with exact matching, exclusions, and inherited boolean alternatives such as `country:norway OR sweden` across Songs, Albums, and Artists.

## [0.23.5] - 2026-08-29

### Added

- Added Music Library's materialized album chart ranks to album cards, Album Detail, and the Album inspector, using compact `US:#14`, `UK:#4`, and `NO:#1` labels only when the corresponding rank exists.
- Added materialized single chart ranks to Library and opened-album track rows plus the Track inspector. Aurora shows only available `BB`, `UK`, `VG`, `TI`, and `NT` values and never fills missing charts with placeholders.

## [0.23.4] - 2026-08-29

### Fixed

- Fixed Inbox album intake failing when a pending Music Library catalog synchronization landed between Aurora's apply-time preview and apply request. Aurora now retries only `stalePlan` failures, revalidating the exact reviewed albums and destinations before each bounded retry.

## [0.23.3] - 2026-08-29

### Fixed

- Reworked Album Auto-Tagger metadata layout so Genre uses the same wide editor width as Album, while the compact Disc total and Disc # override inputs sit together on the top row. Named grid areas now keep the layout stable when hidden suggestion elements are present.

## [0.23.2] - 2026-08-29

### Fixed

- Album detail no longer treats Music Library's sparse artist-popularity snapshot as a complete album ranking. Aurora now reuses read-only catalog evidence, refreshes missing tracks from Last.fm in the background, caches results in device-local state, ranks by listeners then global play count, and consistently marks the top three tracks.

## [0.23.1] - 2026-08-29

### Added

- Album detail now marks the three tracks with the highest available global Last.fm popularity using a small 🔥 indicator. Tracks without imported Last.fm play counts remain unmarked.

## [0.23.0] - 2026-08-28

### Added

- Added cached Last.fm artist portraits to Listening Report and the Artists page, with initials retained as the safe fallback.
- Added album cover images to Listening Report's top track rows.
- Added Last.fm API key and shared-secret management to Metadata Settings. Credentials stay in the operating-system vault, while artist images are downloaded, validated, resized, and served through Aurora's local image protocol.

## [0.22.1] - 2026-08-28

### Fixed

- Fixed multi-disc Inbox renames competing for the same destination and nesting one renamed disc inside the old release folder. Selected sibling discs now merge atomically into one flat `Album Artist - Album (Year)` folder with disc-prefixed track filenames, including recovery from the partially renamed `CD1` plus canonical-child state.

## [0.22.0] - 2026-08-28

### Changed

- Global rating and Love shortcuts now update Aurora optimistically at keypress time and persist their ordered MP3 edits in the background, so slow hashing, drive flushes, and Music Library synchronization no longer delay visible feedback.
- Aurora prepares the next playback source asynchronously from the start of the current track and applies global playback shortcut snapshots directly to the player UI, eliminating the two-second stale-title polling window and using the prepared source for immediate next-track transitions.

## [0.21.1] - 2026-08-28

### Fixed

- Fixed Inbox **Rename from tags** and `Ctrl+R` processing only the active album. Rename now processes every selected album, reports aggregate track/folder results, and continues past an individual album failure while identifying it.

## [0.21.0] - 2026-08-28

### Added

- Added one reviewed workflow for replacing an existing same-named release. Aurora shows old/new track counts, matched tracks, and existing rated/loved counts, requires explicit confirmation, preserves the album identity, and reports Music Library's retained recovery folder.
- Added **Move to Inbox** to album detail. Aurora targets only a configured monitored Inbox folder, previews the exact catalog removal, and delegates the verified copy, commit, and post-commit source cleanup to Music Library.

### Changed

- Inbox readiness now requires a valid year plus the canonical `Album Artist - Album (Year)` folder and tag-derived track filenames. **Rename from tags** remains the one-step repair action before Add to Library becomes available.

## [0.20.10] - 2026-08-28

### Fixed

- Inbox destination previews now remove abandoned Aurora `.tmp.mp3` tag-staging copies older than five minutes before handing the selected folder to Music Library. Recent staging files block preview instead of racing an active edit, while recovery backups and ordinary MP3s remain untouched.

## [0.20.9] - 2026-08-28

### Fixed

- Fixed the Inbox Tags editor so a multi-album selection includes every selected album's tracks and saves the complete edit as per-album native tag batches instead of editing only the active album.

## [0.20.8] - 2026-08-28

### Added

- Added Windows-style plain, Ctrl, Shift, and Ctrl+Shift album selection to Inbox, with an explicit selected count and active inspector row.

### Fixed

- Prevented Shift-clicking Inbox albums from selecting page text.

## [0.20.7] - 2026-08-27

### Added

- Added lightweight, catalog-backed genre suggestions to the vertical Tags editor and Album Auto-Tagger while preserving free-form genre entry.

## [0.20.6] - 2026-08-27

### Changed

- Made album covers in Albums toggle their track detail closed when the open cover is clicked again.

## [0.20.5] - 2026-08-27

### Fixed

- Preserved the true continuation cursor when a background catalog refresh updates only the first Explorer page, so opening an album and later loading more results cannot append an earlier alphabetical page.

### Changed

- Replaced the Tracks, Albums, and Artists **Load 50 more** button with automatic 50-item lazy loading near the bottom of the result scroller.

## [0.20.4] - 2026-08-27

### Fixed

- Discovered Tonehavn's live local listening-history snapshots from the Music Library AppData directory instead of requiring Tonehavn to publish directly into OneDrive.

### Added

- Added validated atomic backups of the two known Tonehavn device snapshots under OneDrive's `_musicbackup\tonehavn-history` directory, while preferring local journals to prevent duplicate report rows.

## [0.20.3] - 2026-08-27

### Fixed

- Constrained every Tags editor grid track to the inspector's available width, so long Save labels and metadata values cannot enlarge the card.
- Locked the Tags inspector to vertical scrolling while preserving each text input's native horizontal viewport, preventing the entire sidebar from sliding right.

## [0.20.2] - 2026-08-27

### Fixed

- Kept long Tags text inputs on their native horizontal viewport so keyboard caret movement and mouse drag-selection can reveal the full value without shifting or clipping the sidebar.
- Stacked the Tags Reset and Save actions at every sidebar width, keeping the complete Save control reachable in wide application windows with a narrow inspector.

## [0.20.1] - 2026-08-27

### Fixed

- Kept an explicit track Tags context unchanged while browsing other **Finish what you love** albums, preventing album tag-read warnings from replacing the current song before **Play unrated tracks** is pressed.

## [0.20.0] - 2026-08-27

### Added

- Added Tonehavn as a first-class listening-history source. Aurora discovers the sanitized `Tonehavn local` and `Tonehavn iOS` device snapshots, includes their registered plays in Listening report totals, and exposes each source in the existing device dropdown.

## [0.19.7] - 2026-08-27

### Fixed

- Scoped Songs, Albums, Artists, and Tags explorer selections to their visible pages, so a stored Albums selection can no longer override the track started by Ratings **Play unrated tracks** in the Tags inspector.

## [0.19.6] - 2026-08-27

### Fixed

- Restored native mouse drag-selection autoscrolling inside long Tags inputs by moving sidebar containment into a non-scrolling inner clip instead of clipping the input's editor container.
- Stacked the Tags Reset and Save actions at narrow application widths so long album-batch labels remain fully visible inside the sidebar.

## [0.19.5] - 2026-08-27

### Fixed

- **Finish what you love** playback now advances the selected track with the unrated queue, so the Tags inspector changes to the second unrated song instead of remaining on the first. Deliberate album or unrelated track selections remain unchanged.

## [0.19.4] - 2026-08-27

### Fixed

- **Finish what you love** now explains when an exact tracks-left filter has no albums in Aurora's live rating and available-file state, instead of showing unexplained blank space that makes Refresh appear broken.

## [0.19.3] - 2026-08-26

### Fixed

- Listening Report now deduplicates catalog references and resolves them in safe 200-track batches, preventing reports with more than 200 plays from collapsing Music by Decade into a single **Unknown** row.
- Music by Decade remains strictly based on **Year**; the fix does not fall back to **Release Year**.

## [0.19.2] - 2026-08-26

### Changed

- Replaced Listening Rhythm's radial clock with a clearer 24-hour segmented activity ribbon that highlights the busiest hour while preserving every hourly value.

### Fixed

- Music by Decade now always groups listening history by Aurora's **Year** field instead of **Release Year**, including the browser preview path.

## [0.19.1] - 2026-08-26

### Fixed

- Updated Listening Report history ordering to use Clippy's preferred keyed descending sort, restoring the warning-free Rust CI gate.

## [0.19.0] - 2026-08-26

### Added

- Added a dedicated **Listening report** page inside History with 7-, 30-, and 90-day periods plus all-time reporting, previous-period navigation, device filtering, comparative activity bars, top artists/albums/tracks, a 24-hour listening clock, listening fingerprint, release-decade distribution, discovery ratios, and quick facts.
- Added a non-paginated Rust reporting command that aggregates the complete matching listening record across every available device-history database. The existing 50-row History page limit affects only the visible timeline and never report totals.

### Changed

- History now opens on Listening report while keeping the original searchable, filterable session timeline as a peer page.

## [0.18.23] - 2026-08-26

### Documentation

- Added a dedicated search guide covering Aurora's catalog query language, destination-specific searches, fields, boolean operators, exclusions, exact values, year ranges, the Scores umbrella, shortcuts, examples, limitations, and troubleshooting.

## [0.18.22] - 2026-08-26

### Changed

- Library search now waits for a two-second pause after typing before filtering tracks, albums, or artists, while clearing the search remains immediate.

## [0.18.21] - 2026-08-26

### Fixed

- Music Library folder retries now run independently from slower pending-tag reconciliation and continue while Aurora is unfocused, so a large overlay backlog cannot leave newly rated albums at **Pending tag import** without attempting the companion update.
- Automatic synchronization prioritizes the most recently edited folder while retaining the existing three-attempt safety limit and durable retry queue.

## [0.18.20] - 2026-08-26

### Changed

- Expanded opened-album track lists into the main library scroll, replacing the nested five-row scrollbar with one natural page scroll.
- Replaced the redundant album-detail Year column with track number and tightened the delete column so long track titles and per-track Artist credits use the remaining width.
- Preserved the active Library list, loaded order, open album, selected track, and scroll position across automatic Music Library catalog refreshes instead of replacing the view with a loading state.

### Fixed

- Made the finite PCM buffer ordering test wait for producer completion before its artificial faster-than-real-time drain, removing the Windows CI underrun race behind three consecutive failed release runs.

## [0.18.19] - 2026-08-26

### Changed

- Moved top-bar sync, intake, and catalog status messages to a dedicated line beneath search so they no longer reduce the space available to the search field.

## [0.18.18] - 2026-08-26

### Changed

- Consolidated **Finish what you love** into one **Partially rated** shelf for every incomplete album with at least one rating, with exact remaining-track filters for 1, 2, 3, or any custom positive count such as 7.

## [0.18.17] - 2026-08-26

### Changed

- Added Windows-style selection to Library track rows, album cards, and opened-album track rows: a plain click replaces the selection, Ctrl-click toggles one item, and Shift-click selects an inclusive range without selecting page text.
- Connected multi-track and multi-album selections to the Tags sidebar so a selected batch can be edited together, with the existing verified batch writer limiting a tag operation to 500 MP3 files.

## [0.18.16] - 2026-08-26

### Fixed

- Normalized Discogs track positions outside the release's track total to sequential release order in Album Auto-Tagger, so values such as track `41` on a 13-track CD are applied as track 13 instead of failing validation.

## [0.18.15] - 2026-08-26

### Fixed

- Preserved MusicBrainz artist-credit join phrases in Album Auto-Tagger metadata and renamed track filenames, including credits such as `X‐Ecutioners featuring Large Professor` instead of replacing `featuring` with a semicolon.

## [0.18.14] - 2026-08-26

### Fixed

- Kept the Tags editor within the right sidebar when long values are selected or scrolled, while preserving native horizontal scrolling inside each fixed-width input.

## [0.18.13] - 2026-08-26

### Changed

- Reorganized Album Auto-Tagger metadata fields so Genre uses the wide lower-left editor slot and Disc total uses the compact lower-right numeric slot, including an intentional two-column arrangement for narrower windows.

## [0.18.12] - 2026-08-26

### Changed

- The Ratings **Finish what you love** Refresh button now gives immediate pressed feedback, disables itself, changes to **Refreshing…**, and spins its icon until both the overview and active completion shelf finish reloading.

## [0.18.11] - 2026-08-26

### Changed

- Increased the Album Auto-Tagger's maximum height from 720 px to 1100 px so release matches and track comparisons use more of tall application windows while retaining the existing viewport margin and fixed footer.

## [0.18.10] - 2026-08-26

### Fixed

- Fixed multi-folder Inbox intake failing with Music Library's `stalePlan` response. Aurora now re-previews each monitored root immediately before applying it, after any earlier root has updated the catalog, and refuses the apply if that fresh plan no longer matches the destinations and albums the user reviewed.

## [0.18.9] - 2026-08-26

### Fixed

- Ratings completion details now place album information above the track list sooner in narrow content panes, preventing maximum-size text from crowding the tracks when the right inspector is open.

## [0.18.8] - 2026-08-26

### Added

- Added an **Add to Library** action to every monitored Inbox folder and to **All folders**. The reviewed batch dialog assigns a General, Scores, or Synthwave root per monitored folder, blocks folders containing unready albums, previews every destination, then uses Music Library's existing mover, embedded-cover archive, catalog update, and Aurora added-date workflow.

## [0.18.7] - 2026-08-25

### Added

- Added an Album/Tags switch to the Inbox inspector. The Tags view exposes the same vertical manual editor used by Albums, scopes edits through the existing track checkboxes for one track or an entire album, and saves through Inbox's verified rollback-safe writer without cataloging staged files.

## [0.18.6] - 2026-08-25

### Fixed

- Kept the Album Auto-Tagger footer inside the visible dialog so Rename after tagging, Cancel, and Apply & rename remain reachable regardless of optional provider notices or search warnings.

## [0.18.5] - 2026-08-25

### Fixed

- Kept the Album Auto-Tagger's selected release and track comparison stable during periodic or focus-triggered Inbox rescans, eliminating the repeated loading flash and alternating match indicators.

## [0.18.4] - 2026-08-25

### Fixed

- Whole-album tag edits now refresh Album and Album Detail metadata immediately from the complete verified MP3 result, including Album, Album Artist, Year, Release Year, Genre, and Publisher. Partial or mixed track results leave existing album-level values intact.

## [0.18.3] - 2026-08-25

### Changed

- Album covers now use five compact text lines, adding `Year — Genre — Publisher` and `track count — album length` above Album Rating/Score. Album Detail also shows `Genre — Publisher` beneath the artist, with clear unknown-value fallbacks.

## [0.18.2] - 2026-08-25

### Added

- Inbox album rows and the selected-album inspector now show embedded cover art from the first sorted track only. Aurora validates the MP3 beneath a monitored root, decodes and bounds the embedded image natively, caches WebP thumbnails, and retains the existing disc fallback when track 1 has no usable art.

## [0.18.1] - 2026-08-25

### Added

- Added default-on folder and track renaming to Inbox Auto-Tagger plus `Ctrl+R` renaming for manually tagged albums. Renames stay within the album's current parent folder, use `Album Artist - Album (Year)` and optional-disc/two-digit-track filenames, reject collisions, and roll back partial file renames.
- Discogs vinyl positions such as A1, A2, and B1 now become continuous numeric track numbers instead of duplicate side-local numbers.
- Inbox albums now expose per-track selection for `Ctrl+Shift+T`. Separate CD1/CD2 provider matches can tag only their selected tracks, restart track numbering at 01, and override Disc # / Disc total while retaining one album folder.

## [0.18.0] - 2026-08-25

### Added

- Added **Inbox** between Universe and Observatory as a catalog-external staging surface for up to ten monitored folders, with bounded recursive MP3 scanning, 15-second and focus refreshes, album readiness issues, and device-local persistence.
- Added `Ctrl+Shift+T` **Album Auto-Tagger** search across MusicBrainz and Discogs releases, editable album/track metadata, per-field write intent, provider track-list comparison, and verified batch application.
- Added OS-credential-vault Discogs settings for either a personal token or consumer key plus secret. MusicBrainz networking identifies Aurora and observes the service's one-request-per-second limit.
- Inbox metadata writes now stage same-folder copies, preserve and verify the MP3 audio payload, retain rollback backups until the complete batch succeeds, and restore earlier files when a later install fails.
- Inbox promotion reuses Add Music's reviewed Music Library preview/apply bridge for General, Scores, and Synthwave so staged albums remain outside the catalog until the selected move succeeds.

## [0.17.32] - 2026-08-25

### Added

- Albums can now be sorted by **Added · newest** or **Added · oldest**. Successful Add Music batches persist a synchronized album-added timestamp, while older albums fall back to their newest catalog track's insertion order.

## [0.17.31] - 2026-08-25

### Fixed

- **Play unrated tracks** in Ratings now checks pending deletions only for the selected album, removing the multi-second full-catalog rescan before playback while keeping queued missing tracks out of the queue.

## [0.17.30] - 2026-08-25

### Fixed

- Removed a redundant borrow from the optimized album snapshot path so Aurora's strict Rust lint passes and the Windows release can proceed without changing album loading behavior.

## [0.17.29] - 2026-08-25

### Fixed

- Album detail no longer invokes Ratings' global pending-deletion scan or opens Aurora's state database once per track. It loads the durable deletion queue once, scopes missing-file checks to the selected album, and reuses those keys for both visible rows and live album counts, removing the remaining five-second delay without restoring deleted tracks.

## [0.17.28] - 2026-08-25

### Fixed

- Verified rating, Love, Release Year, and full Tags editor operations now delete Aurora's same-folder `.original.backup` files as soon as the complete single-track or album operation succeeds. Album backups remain available until every track verifies so mid-batch failures can still roll back safely, and startup removes completed backups left by older Aurora versions.

## [0.17.27] - 2026-08-25

### Fixed

- Opening an album no longer probes every MP3 on the music drive before showing its tracks. Aurora checks its local pending-deletion queue first and touches the filesystem only for a queued row, preserving deleted-track filtering without delaying ordinary album details on sleeping, remote, or unavailable drives.

## [0.17.26] - 2026-08-25

### Fixed

- Albums detail now preserves and refreshes the selected album after a synchronized Tags save, so a changed per-track Artist credit appears in the track row instead of leaving the pre-edit artist visible. A superseded optimistic projection also triggers the authoritative catalog refresh rather than updating only the tag editor.

## [0.17.25] - 2026-08-25

### Added

- Universe's **Last heard** summary now shows a small album cover and the album title alongside the song, and prefers the track's exact Artist credit over its Album Artist while retaining historical metadata when the catalog track is unavailable.

## [0.17.24] - 2026-08-25

### Fixed

- Ratings completion now removes queued-and-missing deleted MP3s from its counts, **Finish what you love** shelves and album details, track-rating totals, and playback queues. Albums whose only unrated track was deleted become complete immediately, and **Play unrated tracks** can no longer enqueue that unavailable catalog row while Music Library synchronization is pending.

## [0.17.23] - 2026-08-25

### Fixed

- Rating, Love, and Release Year changes no longer restore stale Artist, title, album, or other editable metadata in the player after a vertical Tags editor save.

## [0.17.22] - 2026-08-25

### Added

- Album detail and Ratings completion now show each track's exact Artist credit beside its title, including `DISPLAY ARTIST` overrides on Various Artists releases.

## [0.17.21] - 2026-08-25

### Fixed

- A successfully deleted album track no longer reappears when an in-flight album or catalog response still contains the stale Music Library row. Aurora keeps the verified-missing file hidden while its durable update is pending and corrects the album track, rating, love, and duration counts.
- Whole-album Tags now reloads after deletion and excludes only a missing MP3 covered by Aurora's durable Music Library queue. Unrelated unavailable files still stop a batch edit instead of silently editing an incomplete album.
- New deletions queue exact filenames before filesystem removal, retaining whole-folder fallback only when several changed files in the same album require it.

## [0.17.20] - 2026-08-25

### Added

- Ratings completion details now include a **Go to Album** action that opens Albums with the chosen album loaded and selected.

## [0.17.19] - 2026-08-25

### Fixed

- Rating, Love/Ban, Release Year, inspector, and undo writes no longer wait behind Music Library's slow background bridge or pending-tag reconciliation. Foreground MP3 edits and their player projections keep their own short serialization path, while background reconciliation uses revision-guarded updates so a stale result cannot replace a newer edit.

## [0.17.18] - 2026-08-25

### Fixed

- Add Music review plans with more than two albums now use a bounded, keyboard-accessible album list, so every source-to-destination row remains scrollable inside the Verified Plan card at constrained window heights.
- Starting **Move and catalog** immediately closes the modal and continues the intake in the background, leaving browsing and playback usable while a persistent top-bar status reports completion or failure. The Add Music action remains disabled during that one active intake, and a synchronous in-flight guard prevents rapid clicks from submitting the same locked plan twice.
- The progress copy now distinguishes fast file copying from Music Library's reviewed whole-catalog snapshot apply and index rebuild instead of making a multi-minute catalog phase look like a stalled file move.
- Music Library `0.144.5` automatically archives and links embedded cover art for newly added Aurora intake albums, removing the separate manual Cover add step.

## [0.17.17] - 2026-08-25

### Added

- Album detail can permanently delete one MP3 or a Ctrl/Shift multi-selection after an explicit confirmation.
- Successful deletions durably queue complete-folder Music Library synchronization before filesystem removal, run the bridge immediately, and retain automatic retry state so the shared catalog and Music Library Updates deletion count catch up safely.

### Security

- Native deletion accepts at most 100 catalog track references from one open album, re-resolves every transient ID against its stable path key, rejects duplicates and non-regular/non-MP3 targets, and never accepts an arbitrary path from React.

## [0.17.16] - 2026-08-25

### Fixed

- The Ratings completion detail now responds to its content-pane width, keeping the cover and album metadata together above the track list while placing Play Unrated Tracks beneath large cover art on constrained screens.

## [0.17.15] - 2026-08-25

### Fixed

- Add Music preview and apply now share Aurora's Music Library bridge coordinator with background tag synchronization, so intake waits for active work instead of racing the helper's Windows workflow lock.
- Folder synchronization pauses after three consecutive failures instead of retrying every five seconds forever. Aurora reports the blocked folders clearly, and a later MP3 edit resets that folder's retry budget.

## [0.17.14] - 2026-08-24

### Fixed

- MP3 decoding, ReplayGain, and sample-rate conversion now run on dedicated producer threads that prefill bounded lock-free PCM ring buffers. The Windows audio callback only consumes ready endpoint-format samples instead of decoding or resampling under its real-time deadline.
- Current and gapless-prepared tracks each keep at most three seconds of PCM, prefill up to 500 ms before becoming playable, preserve seeking by invalidating stale generations, and count buffer starvation through the existing audio-underrun diagnostic.

## [0.17.13] - 2026-08-24

### Fixed

- Native playback now keeps one stable endpoint-format WASAPI stream across mixed-rate tracks, explicitly uses Rodio's balanced Rubato sinc/FFT resampler instead of its previous linear conversion, raises the CPAL callback thread to real-time priority on Windows, and requests a stability-focused 4,096-frame output buffer.
- Debug builds now optimize audio dependencies, reducing codec and resampler deadline pressure during development playback.
- CPAL underruns and denied real-time scheduling are counted without incorrectly treating those non-fatal notifications as device disconnects; the player output readout exposes either condition when observed.

## [0.17.12] - 2026-08-24

### Fixed

- The Track inspector now keeps the selected or playing track's Artist credit and Publisher value instead of falling back to Album Artist and `Unknown` when the track arrived through the initial library snapshot, a restored queue, or the Genres, Publishers, Years, Ratings, or Charts routes.

## [0.17.11] - 2026-08-24

### Changed

- The bottom player now draws a continuous, directly seekable purple-to-cyan waveform from all decoded frames in the active MP3. Aurora reduces the complete song to 640 peaks, visibly separates played from upcoming audio, and automatically replaces the previous sparse 64-window cache entries.

## [0.17.10] - 2026-08-24

### Fixed

- Aurora now reads the verified legacy `Default` POPM whole-star byte scale as a MusicBee-compatible rating. Editing or clearing that rating removes both recognized owner variants, writes at most one canonical `MusicBee` frame, and preserves unrelated POPM owners.
- Background catalog synchronization now preflights Music Library's explicit legacy-rating preservation capability. Music Library older than `0.144.2` leaves the verified MP3 edit durably pending instead of risking a fallback album scan that can misclassify intact `Default` ratings as removed.

### Changed

- Aurora now requires Music Library `0.144.2` or newer for post-edit tag synchronization.

## [0.17.9] - 2026-08-24

### Added

- The **Finish what you love** workspace now has an explicit Refresh action that reloads its completion candidates and the Ratings overview on demand.

### Fixed

- Rating and Love edits, including their later catalog synchronization, no longer replace the visible completion candidates automatically. The shelf stays stable until Refresh is selected.
- The decorative cover pyramids no longer capture pointer input where the tallest 5-star artwork overflows into the header, so Track ratings and Album ratings remain clickable.

## [0.17.8] - 2026-08-24

### Fixed

- Playback now requests the active MP3's native sample rate from the shared WASAPI stream while retaining Rodio's driver-selected buffer. This bypasses Rodio's documented linear sample-rate converter for ordinary playback and leaves any endpoint-rate conversion to Windows' shared audio engine.
- Explicitly loading a track with a different native rate rebuilds the output stream at that rate. A mixed-rate source already prepared for gapless handoff keeps the existing stream and remains the compatibility case.

## [0.17.7] - 2026-08-24

### Added

- Windows System Media Transport Controls now handle physical Play, Pause, Stop, Previous, and Next keys through the Windows media-session arbitration layer and publish Aurora's playback status and track metadata.

### Fixed

- Native audio output again opens with Rodio/CPAL's driver-compatible shared-mode configuration instead of forcing the MP3 sample rate and a synthetic 100 ms buffer, reversing the 0.17.5 output-path regression while retaining bounded encoded MP3 read-ahead.
- Playback snapshots now run every two seconds on a blocking worker, while the bottom progress line advances locally every 250 ms and waveform analysis waits 1.5 seconds after a track change. Ratings refreshes preserve the visible page instead of blanking it.
- Verified tag edits return before the potentially long Music Library companion process; the durable exact-file/folder journal drives the existing focused background retry and catalog refresh.
- Listening-history and saved-position checkpoints now use 30-second buckets, and OneDrive history publication no longer runs while Aurora holds the playback runtime lock.

### Changed

- Aurora is explicit that physical media keys are independent of shared/exclusive audio mode; configurable `Ctrl+Alt` shortcuts remain separate from the Windows media session.

## [0.17.6] - 2026-08-24

### Fixed

- Inline edits, inspector saves, global rating/Love shortcuts, undo, startup recovery, and focused-window retry now share one explicit Music Library `synced` or durable `pending` receipt instead of silently dropping bridge failures or omitting shortcut synchronization.
- The newly edited album folder is attempted ahead of old backlog, folders are synchronized independently behind one process gate, and token-checked completion prevents an older bridge receipt from deleting a newer edit of the same folder.
- Successful receipts refresh every revision-backed catalog view immediately; pending status remains visible and retries one folder every five seconds while Aurora is focused.
- Playback metadata is projected before the potentially long companion import, so rapid consecutive shortcuts and edits compare against the latest verified MP3 values.
- Global rating and Love shortcuts now re-read the serialized, authoritative MP3 tag state before deriving each edit, so rapid shortcuts or a concurrent inspector save cannot discard the later action.
- The complete tag write, Music Library receipt, and native playback projection now run in one edit order, while monotonic projection tokens prevent a delayed inline, inspector, or shortcut result from overwriting a newer edit in the frontend.
- External-tag reconciliation shares that same projection order, and pending overlay totals are evaluated against each live catalog track so targeted imports cannot hide edits from untouched albums or count tracks no longer in the catalog.
- Repeated successful sync receipts restart the transient success notice correctly, and a partially successful multi-folder pass refreshes committed folders immediately even while another folder remains queued.
- Aurora durably carries the exact edited filename into Music Library so ordinary one-track rating, Love/Ban, and Release Year changes scan only that MP3; multiple pending files in one album deliberately collapse to the complete-folder safety path.
- Catalog refresh uses an opaque completion-order token and the actual last-completed import ID, so an older import that finishes after a newer one still refreshes snapshots, playback queues, and tag overlays consistently.

### Changed

- Aurora now requires Music Library `0.144.1` for the legacy half-star repair, single rollback-backup path, and prompt discarded-staging cleanup used by existing-folder synchronization.
- Added the permanent developer-workflow requirement to run `cargo clean` from `src-tauri` after Rust or Tauri verification.

## [0.17.5] - 2026-08-24

### Fixed

- Native playback now preloads ordinary encoded MP3s before Rodio's real-time callback consumes them and uses a larger fixed output buffer, removing two verified deadline risks that can cause short dropouts.
- Output creation first matches the source sample rate, avoiding Rodio's linear converter on compatible Windows endpoints; explicit alternative configurations retain the same stability buffer, with the driver-compatible default kept as a final fallback.
- Waveform cache misses are serialized and generation-cancelled during rapid track changes, with sequential MP3 buffering replacing repeated storage seeks for ordinary files.
- Playback snapshot polling no longer overlaps itself or lets an older poll overwrite a newer transport-command result.

### Changed

- Encoded playback read-ahead admits at most two files of up to 96 MiB each and revalidates file size and modification time before reuse; larger files and memory-pressure cases use a 1 MiB buffered-file fallback.

## [0.17.4] - 2026-08-24

### Fixed

- Native track explorer, album-detail, playback-queue, and stable queue-restore payloads now carry Music Library's per-track `display_artist`, so the 0.17.3 Artist presentation fix works with the live catalog instead of falling back to Album Artist.

## [0.17.3] - 2026-08-24

### Fixed

- The bottom playbar and Track inspector now show the track's Artist credit instead of substituting Album Artist.
- Opening the Artist inspector from a selected track now follows that track's Artist credit, including soundtrack and compilation tracks whose performer differs from the album artist.

## [0.17.2] - 2026-08-24

### Added

- Five-star Album Rating with half-star presentation and numeric Album Score on one compact line in every album card and expanded album detail.
- A dedicated current-playback signal in track rows, distinct from the row selected for inspection or tag editing.

### Changed

- Album covers now open their bounded track panel directly beneath the selected cover row. Clicking the same cover or the close control collapses the panel with a short slide, preserving the album-grid position.
- Successful inline track-rating edits refresh the selected album summary from the existing overlay-aware catalog calculation, while Music Library remains the sole writer of the stored album rating and Album Score.

## [0.17.1] - 2026-08-24

### Added

- A validated device-local last-view snapshot that restores Aurora's active destination, explorer mode, exact query and filters, sort direction, right-inspector section, tag target kind, and selected album context on startup.

### Changed

- Last-view state is now independent of the existing sidebar layout and display-size preferences; malformed or incompatible stored state falls back safely to the Universe view.

## [0.17.0] - 2026-08-24

### Added

- A MusicBee-style vertical **Tags** inspector for Album Artist, Artist, Album, Track Title, Genre, Publisher, Track Rating, Year, Release Year, track number/total, and disc number/total.
- Track-wide and album-wide editing with shared-value aggregation, explicit **Mixed** states, checked-field write intent, and checked blank values for deliberate tag removal while preserving Music Library's required Album Artist, Album, and Track Title identity fields.
- Full-batch stale-revision preflight, same-folder atomic MP3 replacement, per-file verification, earlier-file rollback on later failure, and full editable-tag metadata in Aurora's durable recovery journal.
- A companion `syncExistingFolders` bridge operation in Music Library `0.144.0` for guarded reimport of already-cataloged album folders after Aurora writes their MP3 tags.

### Changed

- Aurora now reads editable values directly from each selected MP3 and projects verified saves into the current views immediately; album selections are bounded at 500 tracks.
- Post-save catalog synchronization requires stable album identity and a zero add/remove delta. A helper failure never misreports the MP3 write: the editor confirms the verified file save, durably retains every affected folder, and retries the pending synchronization on startup, focus, and later saves.
- The tag writer now preserves unselected ID3 frames and audio bytes while supporting both ID3v2.3 and ID3v2.4 year/release-year conventions, MusicBee POPM ratings, `DISPLAY ARTIST` overrides that leave the underlying performer credits untouched, multi-value Album Artist credits, and coupled track/disc number pairs.
- A MusicBee POPM byte of `0` is read as unrated. Aurora continues to write only supported half-star values or removes its MusicBee POPM frame when clearing a rating.

## [0.16.0] - 2026-08-24

### Added

- A top-bar **Add music** workflow for a single already-tagged album folder or a parent containing many album folders, with General music, Movie / TV / game music, and Synthwave destinations supplied by Music Library.
- A review step showing every source-to-destination mapping, album/track totals, and the exact combined catalog delta before one explicit Move and catalog confirmation.
- A versioned, file-based native bridge to Music Library `0.143.0` or newer. Aurora discovers and launches the exact installed executable without a shell, validates capability and apply receipts, bounds response size and execution time, and removes its private request/response exchange files.

### Changed

- Completed album intake now requests Aurora's existing consistent catalog refresh immediately. Concurrent polling and focus refreshes share the same queued operation so playback rebind and views cannot race each other.
- A stale or changed intake plan can be previewed again without closing the dialog, while the same locked plan remains available for a safe retry after an uncertain helper timeout.
- Intake completion distinguishes folders whose verified source was removed from folders retained for manual cleanup; Aurora never reports a partial cleanup as a complete move.
- The Music Library catalog remains strictly read-only inside Aurora. All folder transfer, database backup, staging, normalization, and atomic catalog writes remain owned by the Music Library companion.

## [0.15.20] - 2026-08-23

### Added

- Runtime detection of completed Music Library imports every five seconds and on window focus, followed by bounded refreshes of the current catalog-backed view.

### Changed

- Live playback queues now re-resolve transient catalog IDs from stable track keys inside one SQLite read snapshot before view refresh. Unchanged stable queue order preserves the current and preloaded audio sources; removed entries are remapped conservatively and a removed current track stops safely. Transient catalog errors abort without pruning the queue.
- Catalog revisions are acknowledged only when the detector, queue rebind, and refreshed base snapshot report the same completed import, so concurrent imports and transient read failures retry automatically. Track and artist inspectors refresh without replacing stable selections or discarding a stable-key tag draft.
- Import-time tag results now patch only mutable tag state onto refreshed queue rows, preventing an in-flight rating save from restoring obsolete catalog IDs. Canonical-path and bounded case-insensitive fallbacks preserve stable identity when path spelling changes.

## [0.15.19] - 2026-08-23

### Changed

- **Explore publisher** now opens Albums with the exact `publisher:` filter instead of sending the user to Songs.

## [0.15.18] - 2026-08-23

### Added

- Distinctive deterministic Aurora monograms for every publisher, replacing the repeated generic record icon while remaining complete offline.
- Device-local publisher-logo overrides with PNG, JPEG, and WebP validation, bounded resizing, immediate row/detail updates, persistence, and a one-click return to the Aurora monogram.

## [0.15.17] - 2026-08-23

### Fixed

- Publisher Release activity and Original-year activity signals now use their actual bucket years and the full responsive timeline width, so plots remain aligned with every tick through 2026 instead of visually ending around 2013.

## [0.15.16] - 2026-08-23

### Added

- A dedicated Publishers destination under Library with the selected Publisher Signal Timeline design, three activity lenses, search, case-insensitive catalog rollups, bounded release highlights, publisher playback, and exact handoff into the existing `publisher:` search.
- Publisher metadata across track tables, album cards, Genre Atlas albums, Years editions, Ratings albums, and the right-side track and album inspectors.
- An offline-safe publisher-logo slot and documented MusicBrainz → Wikidata → Wikimedia Commons enrichment route with per-file licensing and attribution requirements.

### Changed

- Track and album explorer payloads now retain Music Library's Publisher value, while publisher grouping normalizes only case and surrounding whitespace and preserves the most common stored display spelling.

## [0.15.15] - 2026-08-23

### Fixed

- Selecting an album in Albums now makes the right inspector show that album, a track from that album, and the album artist across the Album, Track, and Artist tabs instead of leaking older selections from other pages.

## [0.15.14] - 2026-08-23

### Changed

- Selecting an artist from the Artists page now opens Albums with that artist applied as an exact filter, while Universe artist planets retain their existing Songs handoff.

## [0.15.13] - 2026-08-23

### Fixed

- The active Explorer sort is now an enabled menu choice instead of a disabled select placeholder, so it can be clicked again to reverse direction after the pointer moves across other choices.

## [0.15.12] - 2026-08-23

### Changed

- Songs, Albums, and Artists now keep only Sort and Reset in the Explorer filter row. The persistent top search remains the primary catalog-filtering surface, while Reset also clears filters applied by collection handoffs.
- Re-selecting the active Explorer sort reverses its direction across Songs, Albums, and Artists, including newest/oldest, A–Z/Z–A, year, release year, rating, and track-count ordering.

## [0.15.11] - 2026-08-23

### Added

- Catalog search now shows the exact number of matching songs, albums, or artists beside the top search field. The total covers the complete filtered result set rather than only the currently loaded 50-row page.

## [0.15.10] - 2026-08-23

### Added

- `year:` and `ryear:` searches now accept inclusive closed ranges such as `year:1985..1987`, open-ended ranges such as `year:1985..` and `ryear:..1987`, inherited range alternatives after `OR`, and the existing `NOT` or leading `-` exclusions.

## [0.15.9] - 2026-08-23

### Fixed

- Song rows labelled `Year` now return and display Music Library's `Year` value instead of incorrectly displaying `Release Year`, including publisher-filtered and other field-aware search results.
- Album cards, album ordering, Genre Atlas ranges/decades/cards, and the unrated-album shelf now use `Year` without falling back to `Release Year`.

### Changed

- Song and Album year filters now default to `Year`; `Release Year` remains available only through the explicit year-basis choice, `ryear:` search field, and release-year sort.

## [0.15.8] - 2026-08-23

### Fixed

- Rust search tokenization now accepts a string slice instead of an unnecessarily mutable `String` reference, satisfying the release workflow's warnings-as-errors Clippy gate.

## [0.15.7] - 2026-08-23

### Added

- Search groups now support uppercase `OR`, `AND`, and `NOT`, plus leading `-` exclusions. Alternatives after `OR` inherit the preceding field, so `aartist:bon jovi OR def leppard OR kiss` stays scoped to Album Artist.
- Complete quoted values use exact case-insensitive matching; unquoted values keep prefix matching, allowing `aartist:\"kiss\"` to distinguish Kiss from names such as Kissing the Pink.
- Unquoted `genre:score` and `genre:scores` expand to the Music Library Scores umbrella for film, TV, animation, anime, and video-game score genres.

### Changed

- Track-search guidance now documents boolean operators, exclusions, exact quotes, and the Scores umbrella.

## [0.15.6] - 2026-08-23

### Fixed

- Aurora Album Score charts and the score shelf now use the catalog `Year` field by default instead of substituting `Release Year`.

### Added

- Charts can optionally switch Aurora Album Score period filtering to `Release Year`; the active basis is shown beside the score shelf and in the full chart summary.

## [0.15.5] - 2026-08-23

### Added

- Field-aware catalog search for `artist:` (Display Artist), `aartist:` (Album Artist display), `album:`, `genre:`, `year:` (Year), `ryear:` (Release Year), `publisher:`, and `title:`.
- Comma-separated search clauses combine with AND, including queries such as `aartist:def leppard,genre:hard rock`.

### Changed

- Track search inputs now advertise the field syntax while ordinary unscoped prefix search remains available.

## [0.15.4] - 2026-08-23

### Changed

- Developer work now ends after a successful `git push`; agents must leave CI verification and release publication to the autonomous workflow without waiting or monitoring.
- Release documentation no longer requires post-push asset verification or a manually pushed tag.

## [0.15.3] - 2026-08-23

### Fixed

- Successful `master` CI runs now publish the matching Windows GitHub Release instead of stopping after verification while waiting for a manually pushed version tag.

### Changed

- Windows release publication now runs only after the same CI workflow's verification job succeeds, then creates the SemVer tag and uploads the NSIS installer, updater bundle and signature, and `latest.json`.
- Version validation now covers both lockfiles and Aurora's user-facing version label in addition to the manifests.
- Developer instructions now require waiting for and verifying the published GitHub Release assets after every `master` push.

## [0.15.2] - 2026-08-23

### Fixed

- Moved the six default rating bindings from the number row to `Ctrl+Alt+Numpad0` through `Ctrl+Alt+Numpad5`, preventing Windows from treating Norwegian `AltGr+2` (`@`) as Aurora's rating shortcut.
- Explicitly unregister every active Aurora shortcut when the main window closes and on application exit, including programmatic exit paths.

### Changed

- Version 1 shortcut settings migrate legacy number-row rating defaults to the numeric keypad while preserving custom bindings.
- Documented that Windows cannot transfer a released registration to an already-running app automatically; MusicBee must retry its shortcut configuration or restart if registration failed while Aurora owned the key.

## [0.15.1] - 2026-08-23

### Added

- A Display Settings tab with configurable global text and cover sizes, a live preview, and a one-click restore to Aurora's readable defaults.
- Independent text and artwork-size overrides for Universe, each Library destination, Observatory, Charts, and History. Cover controls stay unavailable on views without adjustable artwork.
- Versioned, device-local persistence for display preferences, including safe validation and fallback when stored data is missing or malformed.

### Changed

- Aurora now uses shared typography tokens across every rendered surface, with a 10 px readable global floor and a larger default for the especially dense Charts view.
- Library rows, chart entries, album grids, Years shelves, Genre Atlas, Ratings Studio, History, inspectors, settings, and player chrome now respond consistently to the selected text size.
- Cover-size choices now reflow bounded album grids and resize applicable row, chart, Years, Genre, and Ratings artwork without horizontal overflow.

### Developer workflow

- Project instructions now require every code, documentation, configuration, test, or asset change to increment Aurora's SemVer version and keep every manifest, lockfile, and user-facing version label aligned.

## [0.15.0] - 2026-08-23

### Added

- A dedicated Charts page above History with Singles and Albums modes, named presets, exact week selection, custom week ranges, and a direct full-year action.
- Historical Official UK, VG Lista, Ti i Skuddet, and Norsktoppen weekly sources; annual Billboard singles and album sources; and a first-class Aurora Album Score chart.
- A polished ranked chart table with movement, last-week, peak, appearances, real cover art, library-match state, rating, Love, source history, chart-queue playback, and library handoff.
- An Aurora Album Score year shelf using Music Library's exact existing score formula.

### Data and performance

- Period charts compare #1 finish counts first, then #2, #3, and every lower position in order, with position points and appearances as deterministic final tie-breakers.
- Chart results, detail lookups, and playback queues are bounded at 100 items and keep the shared Music Library database strictly read-only.
- Billboard is treated as annual-only because the imported catalog contains annual entries rather than weekly Billboard history.

### Verification

- Added frontend coverage for exact weeks, period calculations, full-year charts, custom ranges, and Aurora Score mode, plus Rust tests for source validation and chart ordering against synthetic and live catalog data.

## [0.14.1] - 2026-08-22

### Fixed

- Replaced the Ratings constellation's tiny rectangular cover clusters with the intended tall, tapered cover pyramids.
- Restored the visual progression from silver and amber through cyan, blue, violet, and magenta, with stronger cover-edge glow and a filled constellation stage in both Track and Album Ratings.
- Expanded the representative artwork pool used by the pyramids while keeping the rating counts and band actions exact.

### Accessibility

- The new pyramids remain decorative inside the existing semantic rating-band buttons; labels, counts, pressed states, keyboard focus, and reduced-motion-safe interaction behavior remain unchanged.

## [0.14.0] - 2026-08-22

### Added

- A dedicated Ratings Studio with separate Track Ratings and effective Album Ratings constellations, clickable whole- and half-star bands, real cover samples, and the 5 Star Collection.
- Mutually exclusive Almost Complete, Partially Rated, and Unrated Album lanes with bounded cover shelves, selected-album track details, and Play Unrated Tracks.
- Music Library's exact effective-album-rating precedence and Album Score formula, including clearly labelled provisional means for incomplete albums.
- Numeric Album Score badges in Ratings and ordinary Album detail once every track on the album is rated.
- Browser preview artwork sourced read-only from the user's real cover archive, plus persistent preview star/Love edits for interaction testing.

### Changed

- Album Explorer now accepts and visibly exposes exact rounded half-star and unrated album filters, so a Ratings constellation handoff preserves the selected band.
- Ratings overview and completion-lane requests are separated; switching lanes no longer reruns the million-track overview query.
- Ratings Studio stars and Love save instantly through the existing verified MP3 and Aurora overlay pipeline, then refresh spectra, completion, provisional means, and Album Score.
- Album detail recalculates completion, effective rating, Love count, and Album Score against pending Aurora overlays without writing the shared Music Library database.
- A normalized zero rating is treated defensively as unrated, while Music Library's two raw half-star records remain represented in their exact 3.5 and 4.5 bands.

### Performance

- The live 1,096,288-track and 72,012-album Ratings overview completes in about 1.7 seconds on the current catalog; album shelves are capped at 14 and playback requests at 100 tracks.
- Completion pages, rating collections, and selected-album queues remain bounded and stale responses cannot replace newer selections.

### Accessibility

- Rating scopes, whole- and half-star bands, completion lanes, album cards, instant track controls, and playback actions use semantic tabs, buttons, pressed states, labels, and visible keyboard focus.
- The 1280 × 720 layout retains all persistent shell controls without horizontal overflow; sidebars remain independently collapsible.

### Known limits

- Album Score remains Music Library's unbounded numeric rank measure and is intentionally not converted to stars. A future Charts page may rank it but is not part of 0.14.0.
- Aurora does not write Album Rating or Album Score into `music-library.sqlite3`; imported catalog values and verified MP3/Aurora overlays are combined read-only.

## [0.13.0] - 2026-08-22

### Added

- A cinematic paired-clock Years explorer over Music Library's separate Original Year and Release Year album fields.
- Clickable album-level histograms, aggregated flows between the two clocks, and dedicated Release, Original, and Two Clocks modes.
- Bounded edition shelves grouped by the counterpart decade, separate Missing Original Year and Missing Release Year lenses, and an Album inspector that shows both dates without substitution.
- Exact handoff from a selected year into Songs and bounded Play Year and Play Album actions.

### Changed

- Track and album Explorer requests now accept an explicit Original or Release Year basis plus a separate missing-year filter.
- The Years route loads lazily and protects overview, detail, and Album-inspector requests against stale responses.
- The live catalog remains read-only; Years overview payloads contain roughly one row per year, details return at most 100 representative albums, and playback returns at most 100 tracks.

### Accessibility

- Every year mark is keyboard-selectable and exposes its year, album count, track count, and selected state. Mode tabs, missing-year lenses, year stepping, edition cards, and actions retain semantic controls and visible focus.

### Known limits

- Edition grouping is derived from the two catalog year fields. Music Library does not currently provide edition lineage, label, catalog number, or release-format relationships for this view.
- Browser preview uses labeled synthetic covers; packaged Aurora resolves the user's real cover archive through the existing contained artwork protocol.

## [0.12.0] - 2026-08-22

### Added

- A collapsible Library tree containing Songs, Albums, Artists, Genres, Years, Ratings, and Tags, with Songs as the default destination when a closed Library is opened.
- A collapsible Playlists group with the existing pinned-preview entries kept as an explicit shell for future playlist work.
- Compact Library and pinned-playlist flyouts for the icon-only rail.
- A dedicated Years placeholder page that clearly separates future year exploration from the generic song explorer.

### Changed

- Universe, Observatory, and History remain top-level destinations while catalog-shaped views now live under Library.
- Library and Playlists disclosure choices are stored with the existing device-local layout preferences and restored on the next launch.
- Version 1 layout preferences migrate safely to the version 2 shape while preserving the user's left- and right-rail choices.

### Accessibility

- Nested destinations expose the current page, disclosure triggers expose their expanded state and controlled region, and icon-only groups retain accessible names.

### Known limits

- Playlist rows are previews only in 0.12.0; creating, pinning, editing, and opening playlists remain future work.
- Years is intentionally a placeholder. No year or decade query is run until that page receives its focused implementation.

## [0.11.0] - 2026-08-22

### Added

- A dedicated Genre Atlas with a searchable, sortable index of canonical catalog genres instead of the generic track explorer previously shown by Genres.
- Bounded genre worlds with representative covers, catalog scale and year range, release-decade distribution, top albums and artists, personal listening memory, and related genres explained by shared album artists.
- Genre Radio, Shuffle, Loved, Highest Rated, Rediscover, and Unrated Expedition queues, requested in batches of at most 100 tracks and capped at Aurora's 200-track queue limit.
- Queue append and automatic genre refill below 20 remaining tracks while retaining the current track and up to 20 recently played entries.
- Instant half-star and Love controls in Genre Atlas highlights using the existing verified MP3 transaction and optimistic Aurora-state overlay.

### Changed

- Genre Atlas loads lazily only when Genres is active, with independent index/detail loading, stale-request protection, failure states, and retries.
- Rating and Love changes now update visible genre aggregates immediately while the verified file write completes.
- The live queue can be extended without replacing playback or breaking the prepared gapless successor.

### Security

- Genre requests accept an exact bounded canonical-genre value and return bounded rows; React never supplies an audio path.
- The Music Library catalog and all MusicBrainz databases remain read-only. Genre Atlas does not rename, merge, or write genre tags.

### Known limits

- Related genres are a shared-artist navigation signal, not an authoritative genre taxonomy.
- Listening memory begins with Aurora history and does not infer MusicBee or Last.fm plays. Rediscover is therefore most useful after Aurora has recorded listening history.
- Genre queues are finite within the current catalog and selected filter; Aurora reports when an expedition has exhausted its eligible tracks.

## [0.10.0] - 2026-08-22

### Added

- Device-local Windows output selection in Audio Settings using CPAL's stable endpoint IDs, including a distinct Windows-default choice and current-default labeling.
- ReplayGain Off, Track, and Album modes for MusicBee-compatible `REPLAYGAIN_TRACK_GAIN`, `REPLAYGAIN_TRACK_PEAK`, `REPLAYGAIN_ALBUM_GAIN`, and `REPLAYGAIN_ALBUM_PEAK` ID3 text frames.
- Peak-based clipping prevention for positive ReplayGain and Track fallback when Album mode encounters an MP3 without album frames.
- Gapless-capable native queue handoff that resolves, opens, and appends the next MP3 to the same Rodio player during the final 15 seconds.
- A compact now-playing readout for the active output, effective gain, clipping protection, and fallback state.
- Atomic per-computer audio preferences in `aurora-audio.json`, intentionally outside shared SQLite and OneDrive synchronization.

### Changed

- Settings now has Audio and Shortcuts sections, loaded concurrently so either native boundary can report its own failure.
- Native playback reconciles a pre-queued source transition before transport or global-shortcut actions, preserving the actual now-playing track as the rating and Love target.
- Output stream errors automatically reopen the current track at its observed position on the Windows default without changing the preferred device setting.

### Security

- The WebView receives endpoint labels and stable IDs but never supplies an audio-file path. Rust validates the selected CPAL ID and matches it only against currently enumerated output devices.
- ReplayGain reads optional ID3 frames after catalog ID plus stable path-key resolution and does not write or rewrite the MP3.

### Known limits

- Seamless handoff requires a valid next MP3 with known duration to be prepared before the current source ends. Aurora safely falls back to the ordinary transition if preparation is impossible.
- ReplayGain affects playback only. Aurora 0.10.0 does not calculate missing gain tags, edit existing ReplayGain frames, crossfade, equalize, or apply other DSP.
- An unavailable preferred output remains selected and is retried when Aurora next creates an output stream; Aurora does not switch back mid-track after falling back.

## [0.9.0] - 2026-08-22

### Added

- Configurable Windows global shortcuts for play/pause, next track, clearing or assigning a whole-star rating from 1–5, and toggling Love.
- Default bindings matching the requested MusicBee workflow: `Ctrl+Alt+P`, `Ctrl+Alt+N`, `Ctrl+Alt+0` through `Ctrl+Alt+5`, and `Ctrl+Alt+L`.
- An Aurora-styled Settings dialog with shortcut capture, duplicate validation, enable/disable, default restoration, native registration state, and actionable conflict feedback.
- Device-local, atomic shortcut persistence in `aurora-shortcuts.json` with safe fallback to defaults when the file is missing, malformed, or unsupported.

### Changed

- Rating and Love shortcuts resolve only the now-playing track from the Rust playback engine and save immediately through Aurora's verified MP3 and optimistic state-overlay transaction. Explore selection is never a shortcut target.
- Shortcut registration is all-or-none. If MusicBee or another application owns a requested binding, Aurora retains the previously registered set instead of applying a partial configuration.

### Security

- The WebView supplies only a validated action-to-accelerator configuration; the native shortcut handler obtains track identity internally and never accepts a selected track ID or filesystem path from React.
- Custom bindings require exactly one non-modifier key, reject duplicates, and are parsed again by the native global-shortcut library before registration.

### Known limits

- Windows allows only one process to own a particular global binding. MusicBee must release a conflicting default, or that Aurora binding must be changed in Settings.
- Global shortcuts are per-device settings and intentionally do not synchronize through OneDrive.

## [0.8.3] - 2026-08-22

### Fixed

- Rapid waveform seeks no longer leave a stale draft position covering the live playback clock; the final released value stays visible only until its seek completes.
- Overlapping playback commands now ignore older responses, and polling waits for active commands instead of racing them.
- Pressing Play after a track has naturally stopped at its end restarts it from the beginning in both native and browser-preview playback.

## [0.8.2] - 2026-08-22

### Added

- A wide midnight player with a real purple-to-cyan waveform, generated from 64 evenly spaced MP3 decode windows and cached as 320 bounded peaks in a separate local SQLite database.
- Instant half-star, clear-to-unrated, and Love controls in the player using the same verified MP3 tag pipeline and optimistic Aurora overlay as Explore.
- A clickable track-end time that switches between total length and a live remaining-time countdown.

### Changed

- Playback metadata, transport controls, waveform seeking, volume, and queue access now share a denser reference-matched 120 px player surface.
- Rating and Love changes immediately refresh the active queue item and current-track player state while the native write completes.

### Security

- Waveform extraction resolves catalog ID plus stable track key on the Rust side and never accepts a filesystem path from the WebView.
- The derived `aurora-waveforms.sqlite3` cache is device-local and excluded from shared state/OneDrive synchronization.

## [0.8.1] - 2026-08-22

### Added

- A three-state left sidebar that cycles between expanded, icon-only, and collapsed layouts from an accessible top-bar control.
- An independent right-inspector collapse control that returns its width to the library workspace.
- Device-local, versioned layout preferences that restore both sidebar choices on the next launch and fall back safely if browser storage is unavailable or malformed.

### Changed

- Narrow windows now respect the chosen sidebar layout instead of forcing the left navigation into icon-only mode.
- Icon-only navigation keeps accessible names and hover labels while removing visible navigation, playlist, profile, and brand text.

## [0.8.0] - 2026-08-22

### Added

- Native per-device listening journals with stable installation identity, crash recovery, and separately named OneDrive snapshots for Desktop and Laptop histories.
- A configurable 1–3600 second registered-play threshold, defaulting to 30 seconds, with active-session updates and natural-completion handling for shorter tracks.
- A bounded Listening Memory screen with all-time summary, most-played tracks, grouped timeline, text/outcome/device/date filters, keyset pagination, replay, and catalog inspection.
- Personal registered plays, listening time, and last-listened time in the track inspector, explicitly separated from imported Last.fm popularity.
- A compact listening-memory summary on Universe plus browser-preview and native regression coverage for history behavior.

### Changed

- Playback now records only observed positive forward progress; seeking resets the timing baseline instead of adding the seek distance.
- Next/previous, queue replacement/removal/clear, natural completion, clean shutdown, and abnormal-startup recovery give sessions explicit completed, skipped, or interrupted outcomes.
- Existing device settings migrate in place to include a stable device ID and computer label without changing the persistent Desktop/Laptop choice.

### Security

- High-frequency listening events do not enter the shared `aurora-state.sqlite3` conflict lineage. Each installation is the sole writer of its local history and its own device-named OneDrive snapshot.
- History snapshots use consistent SQLite copies, ownership/schema checks, `quick_check`, and atomic replacement; peer databases are query-only and corrupt or unsupported peers are skipped without risking local history.
- History and track-insight requests are validated and bounded. Old sessions retain metadata but cannot replay unless their stable identity resolves through the read-only catalog.

### Known limits

- Listening memory starts with Aurora 0.8.0; it does not infer historical personal plays from Last.fm popularity or import MusicBee playback history.
- Peer history depends on OneDrive propagation and is eventually visible rather than a live two-computer stream.

## [0.7.1] - 2026-08-22

### Added

- A monitor icon for Desktop Mode and a laptop icon for Laptop Mode, making the active device mode visible without opening the status popover.
- Semantic snapshot comparison that can reconcile same-lineage OneDrive branches when their stable and user-authored state agrees.
- Regression coverage modeled on the observed `JornComputer`/`Keiya` generation-8 split, including transient track IDs, playback position, catalog import runs, and overlay timestamps.

### Fixed

- Aurora no longer remains permanently conflicted when OneDrive gives two equivalent snapshots different snapshot IDs at the same generation.
- Passive playback-position saves, catalog-local transient track IDs, and tag-overlay reconciliation bookkeeping no longer increment the shared content revision or trigger needless OneDrive publishes.

### Security

- Equivalent-branch repair updates only local sync metadata after a read-only, bidirectional comparison. It does not replace either database or delete OneDrive conflict copies.
- Different stable queues, playback settings, desired MP3 tags, tag-operation journals, or MusicBrainz decisions remain a hard conflict and are never auto-merged.

## [0.7.0] - 2026-08-22

### Added

- Persistent per-device Laptop Mode behind an accessible icon-only top-bar control with active-root and state-sync status.
- Exact, case-insensitive runtime path translation from the desktop `D:`, `G:`, and `H:` catalog roots to the laptop `Y:`, `V:`, and `U:` roots without changing imported catalog rows or stable track keys.
- State schema version 6 with sync lineage, snapshot generations, logical content revisions, and mutation triggers for playback, tag journal/overlays, and MusicBrainz curation.
- Verified OneDrive state snapshots, previous-remote retention, first-laptop restore, pre-OneDrive local backups, and startup-only adoption of newer clean snapshots.
- Rust and React coverage for path boundaries, per-device restart persistence, v5 migration, publishing, first-run restore, clean startup update, two-device divergence, and accessible control behavior.

### Changed

- Stored queue and tag-journal paths are translated only at filesystem boundaries; Aurora continues to query the shared Music Library database using its original desktop paths.
- Aurora publishes app-state changes no more than once per minute and forces one final consistent snapshot on normal shutdown.
- Laptop Mode is stored in device-local `aurora-device.json`, so enabling it on the laptop does not switch the desktop installation.

### Security

- Aurora uses SQLite `VACUUM INTO`, `quick_check`, schema validation, staged writes, and Windows atomic replacement instead of copying a live WAL-backed database.
- Diverged or unrelated state histories are never silently merged or overwritten. Aurora retains both files and reports the conflict for manual resolution.
- A newer OneDrive database never replaces an open local SQLite database; a clean update is adopted only before Aurora opens local state.

### Known limits

- Laptop Mode has fixed roots for Jørn's current two-machine layout; there is no editable mapping UI in 0.7.0.
- Automatic synchronization assumes Aurora is not actively edited on both computers at once. Detected divergence requires choosing which retained state to keep and restarting Aurora.
- OneDrive availability and propagation remain external dependencies; Aurora continues to browse the local catalog when the mirror folder is unavailable.

## [0.6.0] - 2026-08-22

### Added

- Observatory review queue with bounded local pages, text search, conflict/unconfirmed/decided filters, and a persistent artist inspector.
- Explicit artist confirmation, ignore, clear, release-to-local-album link, not-in-scope, release ignore, and release clear actions.
- Aurora-owned MusicBrainz decision tables and append-only curation history in state schema version 5, including one-step undo across restarts.
- Complete Music Library overlay-compatible SQLite snapshot export with an Aurora manifest and preserved pre-existing overlay rows.
- Browser previews and Rust/React coverage for candidate precedence, restart persistence, undo, local-album uniqueness, release validation, and exact export values.

### Changed

- Explicit Aurora artist decisions take display precedence over imported sources while any external MBID disagreement remains visible as a conflict.
- Release decisions display their exact provenance and only become editable after an authoritative artist identity has been established.
- Album links are restricted to an album belonging to the same normalized artist; a local album can belong to at most one Aurora release decision.
- Clearing or changing an artist identity is blocked while dependent Aurora release mappings would be orphaned.

### Performance

- Review pages are capped at 100 rows and scan at most five bounded, indexed batches from the imported candidate-bearing artist-info table.
- MusicBrainz databases remain absent from startup and ordinary Explorer queries.

### Security

- The live catalog, broad cache, and shared MusicBrainz overlay remain read-only. Export first creates a consistent new snapshot and applies Aurora decisions in one SQLite transaction.
- Candidate confirmation accepts only a valid UUID currently present in the selected artist's local sources; release decisions require a visible release group and a same-artist local album.
- Export maps Aurora's internal `linked` state to Music Library's exact `include` value and uses its timestamp and tombstone contract.

### Known limits

- Observatory 0.6.0 reviews candidate-bearing artists represented in the imported MusicBrainz artist-info table; it does not enumerate every catalog artist.
- Export produces a new overlay file in Aurora's app-data folder. Aurora does not silently replace or live-sync the shared OneDrive overlay.

## [0.5.0] - 2026-08-22

### Added

- Constellations artist inspector opened from universe planets, Artist Explorer results, and the Artist tab for a selected track.
- Lazy read-only access to the broad MusicBrainz cache and curated overlay, with independent connected/unavailable source states.
- Honest artist identity states for verified overlay links, unconfirmed catalog/cache candidates, source conflicts, ignored links, and unmatched artists.
- MBID-gated artist type, active dates, area, begin area, end area, and origin country from the existing catalog import.
- Bounded MusicBrainz release-group discographies with year, primary/secondary type, status provenance, and curated release decisions.
- Browser-preview and native coverage for populated, unmatched, conflicting, loading, error, source-fallback, and 100-row truncation behavior.

### Changed

- Curated overlay identity wins when local sources disagree, but Aurora surfaces the conflict instead of silently presenting the result as uncontested.
- Verified release groups use one source at a time: external curated overlay, embedded catalog mirror fallback, then broad cache fallback. Refreshed and stale discographies are never unioned.
- Selecting a track returns the persistent inspector to Track editing; Artist context stays reachable without entering the MusicBrainz path at startup.
- Explorer invalidates late album-detail responses and clears stale load-more state when a new bounded page request begins.
- Sparse Last.fm data is labeled popularity rather than personal plays.

### Performance

- MusicBrainz work remains off the startup and Explorer hot paths and runs only when an artist context is opened.
- Live indexed identity lookups completed below timer resolution; a worst-case 6,017-group cache artist sorted and returned 101 rows in approximately 2–5 ms warm.

### Security

- All three SQLite sources open read-only with `query_only`, short busy timeouts, bound parameters, and a 100-release response cap.
- Artist keys use the Music Library normalization contract, including Unicode dash folding, Unicode lowercase, trim, and whitespace collapse.
- Cache exact-name matches are never marked verified; audited cache ambiguity and curated/cache conflicts remain visible.
- No online MusicBrainz synchronization, catalog write, MP3 write, fuzzy match acceptance, or arbitrary filesystem path is introduced by Constellations.

## [0.4.0] - 2026-08-22

### Added

- Deep Explorer views for Tracks, Albums, and Artists with opaque keyset cursors, 50-row pages, and native hard caps of 100 records.
- Exact half-star/unrated, Love/Neutral/Ban, release-year, genre, artist, and safely quoted full-text filters with validated view-specific sorts.
- Album cover grid and bounded album details with playback, keyboard row navigation, and immediate rating/Love controls.
- Artist drill-down from both Explorer results and universe planets; the exact artist focus carries across its track and album views.
- Bounded focus-time reconciliation for pending Aurora tag overlays when MusicBee changes an MP3 externally.

### Changed

- Explore now uses feature-owned responsive layouts that keep rating and Love controls visible at Aurora's default Windows size.
- A selected MP3 refreshes on application focus unless the inspector contains unsaved work.
- Browser preview tag edits now survive Explorer reloads just as native Aurora overlays do.
- Pending files that cannot currently be read rotate behind later reconciliation work instead of starving the queue.

### Performance

- Live checks on 1,096,162 tracks measured common bounded queries at approximately 26–84 ms including SQLite process startup.
- Global title A–Z remains the borderline path at approximately 120 ms because the shared catalog has no title-only index.

### Security

- Every explorer value uses bind parameters; only validated sort enums affect SQL structure, and mismatched cursor/sort pairs are rejected.
- Explorer and detail commands preserve SQLite read-only/query-only enforcement and never return more than 100 records.
- External synchronization reads only pending-overlay MP3s, never scans the library, never writes an MP3, and preserves Aurora's operation journal and undo history.
- MP3 tags remain authoritative while Music Library's imported SQLite catalog remains read-only.

## [0.3.1] - 2026-08-22

### Added

- Direct half-star and full-star hit areas on every Explore row, plus a directly clickable Love control.
- Per-track saving, pending-import, and conflict feedback for immediate MP3 tag writes.

### Changed

- Explore rating and Love clicks now save and verify through the existing safe MP3 writer immediately, without requiring the inspector's Save to MP3 button.
- Inline edits update optimistically, prevent overlapping writes to the same track, reconcile the inspector after confirmation, and roll back the row if the native save fails.

## [0.3.0] - 2026-08-22

### Added

- MusicBee-compatible MP3 editing for half-star rating, Love/Neutral/Ban, and Release Year.
- Durable tag-operation journal, same-folder working copies, retained rollback backups, startup crash recovery, and one-step verified undo.
- Aurora-owned tag overlay that reflects file edits immediately and reconciles after a later MusicBee TSV import.
- Stable normalized-path track identity for restoring playback queues across Music Library imports that replace integer track IDs.
- Recovery coverage for the crash window immediately after atomic replacement and before its journal checkpoint.
- Recovery for Windows `ReplaceFileW` partial-failure states where the original has moved to Aurora's backup but the canonical MP3 path is temporarily absent.
- Conservative conflict recovery that only completes a known Aurora file state and retains every copy instead of overwriting an ambiguous external edit.
- Browser-preview coverage for save, undo, half-stars, and stale-edit conflicts.

### Changed

- The inspector now reads current tags from the selected MP3 and exposes a compact metadata editor.
- Rating display and editing support MusicBee's complete 0.5–5.0 scale.
- Aurora state schema advances to version 4 for stable queue references, tag overlays, save history, and crash-recoverable undo.
- Half-star catalog reads fall back to validated `rating_raw` values when Music Library leaves `normalized_rating` empty.
- Queue restoration preserves surviving entries when individual files have disappeared, and tag refreshes no longer reset filtered selection.

### Security

- Rust resolves every edit target from a bounded catalog ID; React cannot submit an arbitrary file path.
- Writes preserve the existing ID3 version, non-target frames, ID3v1/trailing bytes, and MP3 audio payload.
- Aurora verifies path identity, size, timestamps, target frames, preserved frames, and audio hash around atomic `ReplaceFileW` replacement.
- Native play and tag commands require both the transient catalog ID and stable path key; Windows blocks concurrent writers during the final check and replacement.
- Undo refuses to replace a file when any unrelated ID3 frame, ID3v1/trailing byte, or audio byte changed after Aurora's edit.
- The shared Music Library catalog remains enforced read-only; only Aurora's private SQLite state and explicitly saved MP3 tags are writable.

## [0.2.0] - 2026-08-21

### Added

- Native MP3 playback with play/pause, seek, previous/next, volume, shuffle, repeat-all, and repeat-one controls.
- Durable, bounded listening queue with play-now, reorder, remove, and clear actions.
- Aurora-owned SQLite state for queue order, current item, position, volume, shuffle, and repeat state across restarts.
- Contained `aurora-cover` protocol with exact album-ID resolution and cached 64–512 px WebP thumbnails.
- Browser-preview playback simulator and interaction coverage for transport and queue behavior.

### Changed

- Project testing guidance now prefers Browser-based UI inspection and limits Computer Use to native-only behavior that Browser cannot exercise.
- Track rows and the inspector now expose direct play actions; the persistent footer is a functional player.

### Security

- Playback accepts bounded catalog track IDs and re-resolves file paths in Rust; the WebView cannot request arbitrary files.
- Album art is canonicalized beneath the configured archive and source images above 32 MiB are rejected.
- The imported catalog and audio metadata remain read-only; file-tag editing is not part of 0.2.0.

## [0.1.0] - 2026-08-21

### Added

- Tauri 2 Windows application scaffold with a React and TypeScript interface based on the supplied Aurora design.
- Read-only SQLite overview, top-artist universe, artist drill-down, and bounded five-star track page for the existing music catalog.
- Safely quoted FTS5 prefix search across the complete catalog with stale-request protection in the interface.
- Read-only track inspector that distinguishes MusicBee rating, Love, Release Year, and Last.fm popularity.
- Aurora application icon, keyboard search shortcut, reduced-motion handling, loading, empty, and source-error states.
- Signed Tauri updater checks at startup and every minute with in-app download/install progress.
- Pinned GitHub Actions CI and Windows NSIS release workflows, aligned-version validation, and updater signing secrets.
- Verified database, 98.09%-coverage album-art, and MusicBee tag contracts for the next cover, playback, and metadata-writing sections.

### Security

- The source catalog opens with SQLite read-only flags and `query_only`; Aurora does not modify the live catalog or audio files in this release.
- Release workflow actions are pinned to immutable commit SHAs and updater private material is kept outside source control.
