# Aurora

Current version: **0.90.2**

Aurora **0.90.2** shows why Music Library could not apply an album's tag edits, such as a track whose length differs from the catalog, instead of always suggesting Album Artist. This needs Music Library 0.239.2 or later, which also applies edits on variable-bitrate MP3s without a length header that used to wait forever.

## Search and badges for the weekly Hot 100

Aurora **0.89.0** adds `hot:`, a song's best week on the Billboard Hot 100. In Albums, `hot:1` finds albums with a song that was number one in any week, as `suk:1` does for the Official UK chart. `sbb:` still reads Billboard's annual list, where 1 is the song of the year. Song badges now show `HOT` instead of `BB`, so all song badges are weekly peaks. The annual rank is still in Chart info. Aurora NG 0.36.0 has both too. See [Weekly peaks and Billboard's annual rank](docs/search.md#weekly-peaks-and-billboards-annual-rank).

## Album track order

Aurora **0.88.7** treats a track without a disc number (empty or `0`) as disc 1 when ordering an album, so it keeps its place by track number in the album page, tag selection and playback queues, as in Aurora NG. Aurora **0.88.8** applies the same rule to whole-album stops in Sonic Journey and to which tracks a publisher queue includes. Aurora **0.88.9** plays the tracks of an album in disc and track order in publisher, year and rating queues; loved and higher-rated tracks still come first.

## Sort by Album Score and aligned artist identities

Aurora **0.86.1** aligns `sort:score..` / `sort:fscore..` with `sort:rank..` / `sort:afrank..` so `sort:score` and `sort:score..` put the highest Album Score first and `sort:..score` puts the lowest first (and the same for `sort:fscore` / `sort:fscore..` / `sort:..fscore` on 100%-rated albums only, putting albums still being rated and unrated albums last). This makes it easy to rank an artist's discography head-to-head across both solo releases and collaborations (for example `aartist:Hans Zimmer AND sort:fscore..`). Aurora **0.86.0** introduced `sort:score` / `sort:fscore` and fixed Songs and Artists result totals (`filtered_row_count`) when searching `arank:` / `afrank:` on split same-name artists. Aurora NG **0.35.1** matches the same `sort:score..` / `sort:fscore..` direction and `artist_identity_key` grouping. See `docs/search.md`.

## Faster album tag saves and quieter background scans

Aurora **0.88.4** also reads the discs of multi-disc Discogs releases whose tracks are numbered `1.01`/`2.01`, `CD1-1`/`CD2-1` or `CD-1`/`DVD-1`.

Aurora **0.88.3** fills **Disc total** and **Disc # override** for single-disc Discogs releases in the Album Auto-Tagger (disc 1 of 1), as it does for MusicBrainz. Renamed tracks then start with `1-01`. The fields stay blank when a multi-disc Discogs release does not show which tracks are on which disc.

Aurora **0.88.2** is released for Windows only. Releases no longer wait for a macOS build; see [macOS builds](#macos-builds-and-in-app-updates-0255).

Aurora **0.88.1** also removes Discogs' number from record labels, so `Columbia (2)` is shown and tagged as `Columbia`, and widens the Album Auto-Tagger's Tracks column so the exact, extra or missing comparison is readable.

Aurora **0.88.0** shows track counts for Discogs releases in the Album Auto-Tagger, with the same exact, extra or missing comparison as MusicBrainz, so a Discogs release with the right number of tracks can now rank first. Artist names no longer include the number Discogs adds to tell namesakes apart: `Sam Smith (12)` is shown and tagged as `Sam Smith`.

Aurora **0.87.1** lists every album that failed in an Inbox conversion with its reasons, and can select them all for a retry. It also compares each MP3's length with its source before deleting the source, so a damaged file is never replaced by a shortened MP3. Aurora **0.87.0** converts the FLAC and APE tracks of many selected Inbox albums in one run, with progress and a stop button. Aurora **0.86.11** keeps the catalog's file-to-album map for sound descriptor rollups in memory and reads only the catalog rows an import added or removed, in short chunks, instead of reading every track whenever Music Library adds descriptors. That read held a catalog snapshot for up to 50 seconds. Aurora **0.86.10** makes the chart badges in song lists look tracks up by their integer id instead of casting every track id to text, so loading them no longer scans all 1.1 million tracks (the slow-read log showed this holding a catalog snapshot for up to 5 minutes). Aurora **0.86.9** caches the library overview totals (songs, albums, artists and genres) per catalog import revision, so a library refresh no longer counts all 1.1 million tracks and 75,000 albums each time; that read took up to 8 seconds and held a catalog snapshot that blocked Music Library's backup checkpoint. Loved and rated counts are still read live. Aurora **0.86.8** fixes the slow catalog read test on macOS. Aurora **0.86.7** records slow Music Library catalog reads: any statement that keeps its catalog snapshot for 2 seconds or more is written to `aurora-timing.jsonl` as a `catalog.slow_query` event with the thread name, how long it held the snapshot, its full-scan, sort and automatic-index counts, and its SQL. A read that holds an older snapshot stops Music Library from checkpointing the catalog before an album removal or Move to Inbox backup, so these events show which Aurora query to speed up. Aurora **0.86.6** speeds up quoted exact text searches such as `album:"animal"` by routing them through `track_search_fts` (and pending live genre FTS entries) with exact `search_fold_eq` verification on the FTS content columns instead of scanning all tracks in the catalog, while expanding folded tokens for non-decomposing Latin characters (`æ`, `œ`, `ß`, `þ`, `ø`, `ð`, `đ`, `ł`, `ı`) so accent-free exact queries continue to match. Aurora **0.86.5** makes album cover loading lighter and less sensitive to disk contention: cover lookups now use lightweight read-only catalog connections (`open_catalog_for_lookup`) instead of attaching the analysis, sound-descriptor, and Disc Total databases on every cover request, and `CoverCache` now performs cached-file reads, staging writes, and throttled (60 s) `mtime` updates outside the shared index lock so all three cover workers run in parallel. Aurora **0.86.4** fixes the Inbox Album Auto-Tagger's **Choose unmatched file** list, which could fail to open in the desktop app: it is now Aurora's own list, ranked by title similarity with disc and track numbers shown. The tagger also matches local tracks whose titles carry a bracketed note the release leaves out, so `Wastelands Loader (From "the Last Ninja")` matches the release's `Wastelands Loader` automatically, across every disc. Aurora **0.86.3** eliminates a multi-minute I/O stall during browsing and album tag saves caused by `file_observations::refresh` scanning the full `tracks` table instead of probing by primary key (`CROSS JOIN`), prunes stale `aurora-file-observations.sqlite3` entries automatically, stops `aurora-state-sync` from running full `PRAGMA quick_check` scans on both local and OneDrive state databases every 5 seconds while unchanged (and pauses it during foreground tag/bridge work), and stops `TagEditor` from blocking "Saving N MP3s…" or delaying auto-rename behind unrelated catalog refreshes. Aurora **0.86.2** ensures the background Disc Total (`disc:`) pending refresh resumes where it stopped across rounds when pending folders contain more than 2,000 tracks (or when paused mid-folder by foreground work), instead of marking unchecked folders as already scanned. Aurora **0.85.1** fixes multi-minute slowdowns when saving tags across an album and syncing to Music Library: background sound-descriptor rollups now ignore metadata-only tag syncs and join the catalog sequentially in memory instead of running a cross-database random-I/O join, background folder sync waits until active foreground tag edits finish writing every track, and the background Disc Total scanner yields to foreground edits/bridge work, skips unchanged pending targets, and remembers completed catalog passes.

## Artist Rank on covers, search, and sort

Aurora **0.85.0** shows a circled **Artist Rank** in the top-left corner of album covers: each album's place by Album Score among the same artist's albums from every year. Since Aurora **0.89.1** and Aurora NG **0.36.1**, scores are ranked only against the artist's other scores, soundtracks only against their other soundtracks, and all other albums against each other. It stays hidden when no tracks are rated yet, shows in white while the album is still being rated (placed among the artist's fully rated albums without pushing finished albums down), turns green once every track is rated, and updates live as you rate tracks. Search with `arank:` (provisional or final) and `afrank:` (100% rated only), including ranges like `afrank:3..5` and `afrank:..3`, and sort Albums with `sort:arank` / `sort:..arank` and `sort:afrank` / `sort:..afrank` (such as `aartist:Hans Zimmer AND sort:afrank`). Aurora NG **0.34.0** supports the same cover badge, search fields, and sorts. See `docs/search.md`.

## Search and group by TMDB score credits

Aurora **0.84.0** searches and groups movie and TV scores using Music Library's imported TMDB credits (`actor:`, `director:`, `writer:`, `screenplay:`, `creator:`, and `book:yes` / `book:no`). Try `actor:sylvester stallone`, `director:scott`, `writer:"george lucas"`, `screenplay:akiva goldsman`, `creator:greg berlanti`, or `book:yes`. Add `group:actor`, `group:director`, `group:writer`, `group:screenplay`, `group:creator`, or `group:book` to organize Albums or Songs under headings by top-billed credit or book-adaptation status. Aurora NG **0.32.0** supports the same fields and groupings (documented in `AGENTS.md` in **0.84.1** to also tag Aurora NG releases). See `docs/search.md`.

## Updated Album Score formula

Aurora **0.83.3** aligns its live, rolling, Ratings Studio, and remote-affinity Album Score calculations with Music Library **0.222.0**: `((effective_album_rating * 0.5) + (ae_ratio * 100) + (tmoe_minutes * 0.3)) / 10 + (loved_tracks / total_tracks) * ln(1 + loved_tracks) * 30`, rewarding loved-track density alongside diminishing-returns loved count.

## Search by Disc Total

Aurora **0.83.0** searches the Disc Total tag. `disc:3` lists the albums with
three discs, `disc:2..` every multi-disc album, `disc:0` the tags with an
explicit total of 0 and `disc:none` the albums whose Disc Total is blank. Music
Library's catalog has no Disc Total, so Aurora reads it from the files in the
background into `aurora-disc-totals.sqlite3`. The first pass over a large
library takes a few hours, and an album appears in `disc:` results once its
files have been read. Edits made in Aurora count within seconds. Follow the
scan in **Settings → Metadata → Disc Total scan** (Aurora **0.83.1**), which
shows files read, a progress bar and the time left. See `docs/search.md`.

## Find and rename misnamed albums

Aurora **0.82.0** can search for the albums that show the rename icon on their
cover. `rename:yes` lists the albums whose folder or track files do not follow
their tags, and `rename:no` lists the rest. Select several albums in the Albums
view and click **Rename N albums** in the toolbar, next to **Remove N albums**,
to rename them all to match their tags in one go; albums that are already
named correctly are left alone. Try `rename:yes AND genre:scores` to work
through one part of the library at a time. See `docs/search.md`.

## Search and sort by Rank

Aurora **0.81.0** searches and sorts by the **Rank** on album cards. `rank:`
finds the Rank the card shows, provisional ranks included, and `frank:` finds
final ranks only, once every track is rated: `frank:1` lists every year's
settled #1 albums. Each year has a #1 in each of three pools: scores,
soundtracks and everything else. Add `genre:scores`, `genre:soundtrack` or
`NOT genre:scores AND NOT genre:soundtrack` to stay in one pool. `sort:rank`
and `sort:frank` put every #1 first, then the #2s, with the higher Album Score
first among equal ranks. See `docs/search.md` for more examples.

## Play from Music Library

Music Library **0.220.0** can open Aurora and play an album, track, or saved
playlist from the shared catalog. **Queue in Aurora** adds the selection at the
end of the current queue. Use **Play in Aurora** for playlists longer than the
queue capacity. Use **Open album in Music Library** in the Aurora album
inspector to return to the catalog.

## Universe

Aurora **0.79.0** makes **Universe** a listening home. Its eight planets come from registered plays across your available devices. Switch between **90 days** and **All time** to see who you’ve been listening to. Resume the saved queue at its current position, open recent Inbox imports or albums with one or two ratings left before their year Rank is final, and play loved or five-star tracks you last heard at least a year ago.

Aurora **0.78.6** runs catalog search on **Enter** or after a 450 ms pause for a complete query. The search bar's **Syntax** panel offers field examples and clickable completions for genres, countries and sound descriptors. The bar also flags unfinished quotes and common clause mistakes as you type. See the [search guide](docs/search.md).

Aurora **0.78.5** keeps Rank visible on album cards. The rating stars now sit beside the track count and length, so Score and Rank have the bottom line to themselves even when a Score passes 100.

Aurora **0.78.4** finds artists without their accents. Typing `gunther` in Artists finds Günther and `tiesto` finds Tiësto, and exact searches such as `aartist:"motley crue"` find Mötley Crüe. See [docs/search.md](docs/search.md#catalog-search-songs-albums-and-artists).

Aurora **0.78.2** makes multi-album removal steadier. With Music Library 0.218.4, Music Library's background maintenance after each removal (smart playlists and catalog optimize) makes the next album wait for it instead of failing with "database is locked". Aurora also retries an album whose preview finds the catalog busy, waiting up to 60 seconds between attempts.

Aurora **0.77.2** publishes releases faster. The release workflow now verifies and builds the installers in parallel, and the Rust build cache survives GitHub runner image updates, so a new version should reach in-app updates in about 10 minutes instead of 15 to 50.

Aurora **0.77.1** keeps a multi-album removal going when Music Library is still busy with the previous album. If the next album's catalog backup finds the database locked, nothing is removed for that album. Aurora waits 5, 15 and then 30 seconds, says so on the progress card, and tries that album again with a fresh preview. Other errors still stop the batch.

Aurora **0.77.0** removes several albums at once. In Albums, select albums with Ctrl+click or Shift+click, then choose **Remove N albums** in the toolbar, or **Remove N Albums** in the Album inspector when the open album is part of the selection. A confirmation lists every selected album. Aurora then moves them to `D:\MUSIC_NOT_ALBUMS\` one at a time, with the same verified copy and Music Library update as **Remove Album**, and refreshes the catalog once at the end. A progress card shows which album is moving; **Stop after this album** ends the batch cleanly. If an album cannot be removed, Aurora stops there and the albums after it stay in the library. Choosing a single album keeps the usual preview with its source and destination folders.

Aurora **0.76.2** brings back word-start matching in the Genre fields of the Tags editor and the Album Auto-Tagger. Typing `alt dan` suggests Alternative Dance again: each word you type matches the start of a word in the genre, in order, ignoring case and accents. Aurora now shows its own suggestion list (use the arrow keys and Enter, or click), so a WebView2 update can no longer change how genres match. Press the Down arrow in an empty Genre field to browse every genre.

Aurora **0.76.1** lets the Inbox Album Auto-Tagger recognise a 2CD release that Discogs lists as two headed sections both numbered from 1 (such as Michael McDermott's *Lighthouse On The Shore / East Jesus*). Restarting numbering, or vinyl sides going back to A, now starts the next disc. Each disc gets its own Disc Number and track count, so the disc folders merge on rename instead of failing with "Add a Disc Number tag … before merging this multi-disc release". If a release still has no disc numbers, the tagger uses the selected disc folder each track came from.

Aurora **0.76.0** adds `svg:` for the VG-lista singles chart, alongside `sbb:`, `suk:`, `sti:` and `snt:`. In Albums, `year:1985 AND svg:..10` finds 1985 albums with a track that reached the VG-lista singles top ten; `vg:` still searches the album chart. Aurora NG 0.25.0 has it too. See [Singles charts on Albums](docs/search.md#singles-charts-on-albums).

Aurora **0.75.0** gives **Published weekly** charts the same period controls as Official UK, VG Lista and Ti i Skuddet: a **Preset period** (seasons, months) and a **Custom** range with From/To Year and From/To Week or Month, plus **Advanced filters**. **Apply range** ranks a chosen chart by weeks at number one, chart weeks, then peak over the whole range, which can span up to 20 years of its yearly books, for example the Billboard Hot 100 from 1985 W1 to 1994 W53. Week *n* means the *n*th seven days of the year, as for the other weekly sources. The chart picker keeps its year and week, so **Selected week** still shows the printed week, and the **Year chart** tab reads **Period chart** while a custom range is applied.

Aurora **0.74.0** checks rare genres by sound. It knows Rate Your Music's genre list: a subgenre on as few as three albums, such as Neoclassical New Age, is now checked, and one on ten albums can be suggested. Rate Your Music's main genres (Ambient and New Age among them) count as broad and are refined to a subgenre. See [Genre check by sound](docs/genre-check.md).

Aurora **0.73.0** shows every singles chart from Music Library's **Published Charts** under **Charts → Singles → Published weekly** (formerly "US weekly"): the 88 US series plus the 20 UK series, such as the Official UK Singles Chart, NME, Melody Maker, Record Mirror, Disc and the Audio Streaming and Digital Download charts. The **Chart** list groups them under United States and United Kingdom, and **Find a chart** matches chart names or a country (`UK`). UK charts are matched to your library like the US ones, so **Library: In Library / Not In Library** filters them, and double A-sides such as "The Great Pretender / Only You" match whichever side you have.

Aurora **0.72.0** searches the singles charts in Albums. `sbb:`, `suk:`, `sti:` and `snt:` (Billboard, Official UK, Ti i skuddet and Norsktoppen singles) find albums with a track that charted as a single in the range: `year:1990 AND sti:5..10` finds 1990 albums with a track that peaked between 5th and 10th place on Ti i skuddet. They take `yes`, `no` and ranges like the other chart fields, and in Songs they read the song's own singles rank. Aurora NG 0.24.0 has them too. See [Singles charts on Albums](docs/search.md#singles-charts-on-albums).

Aurora **0.71.0** colours the seek bar by sound. The waveform shows brightness (blue dull, gold bright) or stereo width (orange narrow, cyan wide) from Music Library's per-second timelines, switchable with the palette button beside it. Faint ticks mark where the sound changes. Tracks with a long quiet intro get **Skip intro**, which jumps to where the main part starts. See [Coloured seek bar](docs/seek-bar.md).

Aurora **0.70.0** shows close genres in the genre check by sound. Each album in **Review genre changes** lists the three other genres it sounds most typical of, and the genre field offers them. Albums you check from the right-click menu now all open in the review: those that fit keep their genre and start unticked, with their next closest genres for borderline cases. A single album's message reads, for example, "Sounds like its genre. Next closest: New Wave, Synthpop." The full library check is faster, about 8 seconds. See [Genre check by sound](docs/genre-check.md).

Aurora **0.69.0** checks genres by sound from the Albums page too. Right-click an album, or a selection of albums, and choose **Check genre by sound**. Albums whose sound fits another of your genres open in **Review genre changes**; the others are reported as sounding like their genre. See [Genre check by sound](docs/genre-check.md).

Aurora **0.68.0** adds a genre check that listens. **Genres → Check genres by sound** finds albums whose genre does not match their sound and sends them to **Review genre changes**. Each album comes with a confidence, the reason it was flagged, and the songs of the suggested genre that sound most like it. It finds tag errors, such as a groove metal album tagged Rock. It also suggests a specific genre for albums with a broad one such as Rock or Pop. It only suggests genres you already use, and never checks score genres such as Drama or Video Game. See [Genre check by sound](docs/genre-check.md).

Aurora **0.66.0** adds `vibe:` to the search: describe the sound in your own words and Aurora finds what sounds most like it, as in `vibe:"dark ambient drone" AND year:1990..1999 AND cr:..50`. Add `sort:vibe` to put the best fit first. It keeps the best-fitting 2% of tracks in Songs and of albums in Albums and Artists, and uses Music Library's CLAP sound search results (Music Library 0.216.0 or newer); see [Search](docs/search.md).

Aurora **0.65.0** adds sound descriptors to the search, for film, TV and game scores whose genre tag is only "Sci-Fi" or "Video Game". `sound:` finds music by what it sounds like: `orchestral`, `choir`, `strings`, `piano`, `guitar`, `synth`, `hybrid`, `ambient`, `percussion`, `chiptune`, `jazz` or `vocals`. Try `genre:scores AND sound:synth AND year:1980..1989`, `genre:"video game" NOT sound:chiptune`, or `genre:sci-fi group:sound` to see Sci-Fi scores under headings such as "Choir" and "Synth". In Albums an album needs the descriptor on at least a third of its tracks. The descriptors are estimated from Music Library's sound search results (Music Library 0.216.0 or newer), which Aurora reads in the background; see [Sound descriptors](docs/sound-descriptors.md).

Aurora **0.64.0** lets the Assistant search the web, for example to find the genre of an obscure album on Discogs or MusicBrainz, and it names its sources. Combined with genre proposals, you can ask "Look up the genres of these albums online and propose one genre for each". It is on by default; turn it off with **Settings → Connections → AI assistant → Let the assistant search the web**.

Aurora **0.63.0** lets AI assistants control Aurora, in the app and from Claude Code or Codex in your terminal. Turn on **Settings → Connections → AI assistant → Let AI assistants control Aurora**, then ask to see something ("show me the albums with more than one genre") and Aurora opens it. Assistants can also propose genre fixes for a one-genre-per-album rule; you review them in **Review genre changes** and write them to your files yourself. The new `genres:` search finds them by hand: `genres:2..` lists albums with more than one genre. See [AI assistant and MCP server](#ai-assistant-and-mcp-server-0620).

Aurora **0.62.1** runs the Assistant on fast, inexpensive models: Claude Haiku 5.5 (`claude-haiku-5-5`) for Claude Code and GPT-6-Luna (`gpt-6-luna`) for Codex. Change either model, or leave it empty to use the CLI's own default, in Settings → Connections → AI assistant.

Aurora **0.62.0** adds an AI assistant that answers questions about your library, such as which genre tags are spelled several ways, what you played most last month, or which albums mix genres. Turn on **Settings → Connections → AI assistant → Let AI assistants read my library**, then open **Assistant** in the top bar. It runs Claude Code or OpenAI Codex in the background with your own sign-in. The same read-only tools work from your terminal: `aurora-mcp.exe` (`aurora.exe --mcp` before 0.90.0) is a local MCP server, and the settings show the `claude mcp add` and `codex mcp add` commands that register it. See [AI assistant and MCP server](#ai-assistant-and-mcp-server-0620).

Aurora **0.61.1** keeps an album under its `group:` heading after you click it; before, opening an album's details dropped its heading and moved it into the previous group's row.

Aurora **0.61.0** adds `sort:` and `group:` to the search box in Songs and Albums. `sort:` orders the results, for example `sort:random`, `sort:..year` (newest first), `sort:az` or `sort:aartist za`, and `sort:az`/`sort:za` also work in Artists. `group:` shows results under headings: `group:genre`, `group:aartist`, `group:artist`, `group:album`, `group:publisher`, `group:country`, `group:year`, `group:ryear`, `group:decade`, `group:love` and `group:ar` (album rating in half stars). Each group of albums starts on a new row, songs get a heading row, and the sort applies inside each group, as in `year:1980..1989 group:country sort:..year`. Neither clause filters anything, and both combine with any search. Aurora NG 0.19.0 has the same clauses for its cover wall. See [Sort and group in the search](docs/search.md#sort-and-group-in-the-search-sort-and-group).

Aurora **0.60.3** stops the Albums view from flagging an album named `1-01 - Artist - Title` when Music Library's catalog lists its tracks without a disc number, which happens after a disc tag is changed from `0/0` to `1/1`.

Aurora **0.60.2** lets you read a status message in the top bar that is too long to fit: hover it to see the whole text, such as the reason Music Library refused to rename an album (for example, a `.rar` or other unsupported file in the album folder).

Aurora **0.60.1** treats an empty `0/0` disc tag as no disc number when renaming, so such albums get `01 - Artist - Title.mp3` instead of `0-01 - …` and the Albums view stops flagging them after **Rename to match tags**. Renaming an album also keeps your place in the Albums view instead of jumping back to the first album.

Aurora **0.60.0** adds keyboard shortcuts to the Albums view: **Ctrl+Shift+T** opens the Album Auto-Tagger on the open album, and **Ctrl+R** renames the selected albums that the naming check flags as misnamed (or the open album when none are selected). Ctrl+R no longer reloads the window; use the refresh button instead.

Aurora 0.59.0 added an album naming check to the Albums view. An amber folder icon on a cover means the folder or its track files do not follow the album's tags (`Album Artist - Album (Year)` for the folder, `1-01 - Artist - Title` for tracks, or `01 - Artist - Title` without a disc number); hover it to see what differs. A grey question mark means a tag the names come from is missing, so the album cannot be checked. Open a flagged album and click **Rename to match tags** to fix it in place.

Aurora **0.58.0** brings the Album Auto-Tagger to the Albums view. Open an album and click **Auto-tag** to search MusicBrainz and Discogs, match its tracks to the release and move extra tracks (for example the 4 bonus tracks of a 15-track reissue of an 11-track album) to Aurora's recovery folder, without moving the album to the Inbox first. Music Library takes the new tags, track numbers and removed tracks in one update. **Rename folder after tagging** then renames the folder and its MP3s with the Inbox pattern (`Album Artist - Album (Year)`, `01 - Artist - Title.mp3`), so `D:\Music\Album Artist - Album Name (1978)` becomes `D:\Music\Album Artist - Album Name (1976)` when the year is corrected. The sidebar tag editor has a new **Auto rename folder** option, on by default, that renames an album's folder the same way after you change its Album artist, Album or Year; Release year, Genre and the other fields never rename it. Renames happen in place: play history, the queue, playlists, sonic analysis and waveforms follow the new paths. Renaming needs Music Library 0.217.0, and the library auto-tagger needs Music Library 0.218.0.

Aurora **0.57.4** reads ratings that another tagger saved on the 5-step Windows scale (153 = 3 stars, 204 = 4 stars) in both the MusicBee and the Default rating frame, so those tracks open in the tag editor and can be re-rated. Saving a rating writes a standard MusicBee rating. Music Library 0.215.7 reads them the same way.

Aurora **0.57.3** (and 0.57.2, whose release build failed) names tracks that are missing from an album's folder in the list of folders waiting for Music Library, and suggests putting them back or using **Move to Inbox**. With Music Library 0.215.1 or later, Move to Inbox works for such albums, and Aurora then clears the old folder's waiting edits.

Aurora **0.57.1** adds **Show album** to the list of folders waiting for Music Library: it opens the folder's album in Aurora so you can fix its tags straight away.

Aurora **0.57.0** shows which folders still have edits waiting for Music Library. Click the Music Library notice in the top bar to see each folder, why Music Library refused it, what to change, and when Aurora tries again; **Retry** syncs a folder right away once you have fixed it, and **Open folder** shows it in Explorer.

Aurora **0.56.4** stops tag edits from waiting forever for Music Library: a sync interrupted by a change during the sync is retried after 30 seconds, and folders Music Library refuses are retried once a day and again after every Music Library update.

Aurora **0.56.3** uses much less CPU while you rate tracks: it no longer reloads the whole library after each of its own tag edits reaches Music Library, re-checks pending tag edits only when the catalog or the edit queue changes (plus a sweep every 10 minutes), and stops logging the fast four-times-a-second playback check.

Aurora **0.56.2** fixes the tag editor refusing to save albums, titles or genres that are a single character (such as Peter Maffay's album "X") with "contains an unsupported control character".

Aurora **0.56.1** makes the Inbox cover picker (Auto-Tagger **Add cover**) open in the album's own folder.

Aurora **0.56.0** shows the album's embedded cover in the Inbox Album Auto-Tagger's top-left tile; when there is none, click the tile to choose an image, which Apply embeds in the album's MP3 files along with the tags.

Aurora **0.55.4** writes a colon as a space when Inbox renames an album or track from its tags, like the library's existing folders, and still accepts the earlier `_` spelling as ready. Aurora **0.55.3** also treats "(Single Version)" and "(Original Version)" chart titles as the same song in Track Chart info.

Aurora **0.55.0** adds an **Official singles** box to artist pages, under **Loved tracks**: the artist's confirmed singles in your library, with Play all. It uses the same Music Library 0.210.0+ data as the 💿 badge and `single:` search.

Aurora **0.54.1** labels the British charts that Music Library 0.212.0 adds to the shared chart archive as UK in artist chart history and track chart peaks, and still shows only US charts in the weekly browser. Aurora **0.54.0** adds a `single:` search field for official singles. `single:1` finds albums with at least one single (and, in Songs, lists the singles themselves), `single:3..` albums with three or more, `single:2..5` two through five, and `single:..3` at most three. It uses the data Music Library **0.210.0 or newer** collects under **Settings → Providers → Album singles**. See the [search guide](docs/search.md).

Aurora **0.53.1** is a build fix: the 0.53.0 release stopped at the Rust formatting check, so the 💿 singles badge below now ships.

Aurora **0.53.0** marks album tracks that were officially released as singles with a 💿 next to the title; hover it for the single's title and year. Aurora reads the result from the shared catalog, so update Music Library to **0.210.0 or newer** and run **Settings → Providers → Album singles** there. Only singles MusicBrainz confirms are shown; coverage is incomplete, so a missing 💿 does not prove a track was never a single.

Aurora **0.52.3** fixes the Genres index sort button, whose label (for example "Largest worlds") overflowed the button.

Aurora **0.52.2** re-triggers the release build that 0.52.1 missed, so the Genres sort changes below finally ship. Aurora **0.52.1** was a build fix: the 0.52.0 Genres sort changes (reversible, Random, remembered) now ship, after a lint error blocked the 0.52.0 release builds.

Aurora **0.52.0** makes the Genres index sort reversible and adds a shuffle: pick the active **Largest worlds**, **Highest rated**, **Most Loved** or **A–Z** again to flip it (Smallest worlds, Lowest rated, Least Loved, Z–A), and choose **Random** to shuffle the genre list. The index also remembers your sort and scroll position when you leave and come back.

Aurora **0.51.5** stops a hung audio engine from freezing tag saves: saving tags no longer waits on the playback engine, and Aurora now logs when a playback call is stuck behind another one for over 5 seconds.

Aurora **0.51.4** fixes the Album Auto-Tagger **Apply & rename** failing with "The destination album folder already exists" when the target folder was only an empty leftover; empty folders are now reused.

Aurora **0.51.2** removes the small album covers from the Genres page index, so genre names are no longer partly hidden behind them at larger UI sizes. The search box label in that panel is also hidden again.

Aurora **0.51.1** adds a **Select all extras** button to the Inbox Album Auto-Tagger, so when a folder has many "Extra local" tracks you can tick them all for removal in one click instead of one by one.

Aurora **0.51.0** adds three boxes to artist pages: **Loved tracks** (every song by the artist you have loved, with Play all), and **Charted albums** and **Charted tracks**, a complete chart overview showing each title's best peak and every UK, Norwegian and US chart it reached. Sort them by year or peak, play a charted track, or open a charted album.

Aurora **0.50.2** fixes the Songs **Plays** column: it now shows how many times you played each song, counted from your listening history on all your devices, and **Plays · most** sorts by that. Before, the column showed Last.fm's worldwide scrobble count, so songs you had played showed "—". Last.fm plays are still in the track sidebar.

Aurora **0.50.1** makes `love:` searches in Songs match each song's own heart: `aartist:madonna AND love:1` now lists only the loved Madonna songs instead of every song on an album that has one. In Albums and Artists, `love:` still counts loved tracks per album. Aurora 0.50.0 gave the Songs list proper columns you can sort, show or hide, reorder and resize.

Aurora **0.49.3** lets you press Enter in the Inbox Auto-Tagger's Album artist or Album field to run Find, instead of clicking the button.

Aurora **0.49.2** fixes missing Chart info for tracks whose chart titles carry a subtitle. A track tagged "Silent Running" now
also gets the peaks printed as "Silent Running (On Dangerous Ground)" on Billboard annual, the US weekly charts and Official UK,
matching the tracklist badges. Live, remix and other version titles stay separate recordings. Album chart ranks for artists the
library credits with "+" (such as Mike + The Mechanics) come from Music Library 0.203.3, which now also reads "+" as "&".

Aurora **0.49.1** fixes trimming an expanded edition down to one disc in the Inbox Album Auto-Tagger: extras that live
in another disc folder can now be moved to recovery (previously the apply failed with "Choose at least one field, track, or
replacement album cover"), and the emptied folder is skipped when renaming.

Aurora **0.49.0** lets the Inbox Album Auto-Tagger treat several selected albums as one release. Select
the disc folders of a multi-disc album (for example **CD1** and **CD2**) with Ctrl-click or Shift-click and press
**Ctrl+T**: Aurora orders the discs, matches the combined track list against one MusicBrainz or Discogs release,
writes each disc folder, and merges the folders in a single rename.

Aurora **0.48.0** retries MusicBrainz automatically in the Inbox Album
Auto-Tagger. When MusicBrainz answers `503 Service Temporarily Unavailable`
(or 429/502/504, or a timeout), Aurora waits 2 seconds and tries again, up to 5
times by default. Change it under **Settings → Metadata → MusicBrainz retries**
(Off, or 1–10 retries). Release lookups use the same setting.

Aurora **0.47.6** adds a **Status: OK / Status: Updating** indicator to the Inbox
Album Auto-Tagger. While an edition is loading (MusicBrainz can be slow), the
form and track table are locked, so edits are no longer silently overwritten
when the data arrives, and stale responses from earlier picks are discarded.

Aurora **0.47.5** shows Music Library's named catalog steps while an album is
added, and pairs with Music Library **0.202.0**, which adds new albums without
rewriting the whole catalog. Update Music Library to get the faster imports;
older versions keep working at the previous speed.

Aurora **0.47.4** makes Add to Library explain what it is doing. After the files
are moved, a separate **Refresh** step covers Aurora's own catalog and playback
update, the Catalog step shows elapsed time, and the dialog can be closed while
the refresh finishes. `aurora-timing.jsonl` now records Music Library's progress
messages and read/write activity during an import, so slow Catalog steps can be
diagnosed.

Aurora **0.47.3** keeps your place in Inbox after saving album tags. Refreshes
update existing rows without moving edited albums to the top; the current
selection and scroll position stay where you left them, including when you
continue browsing during a save. Auto-Tagger folder renames keep the album in
its existing position. Newly discovered albums are appended during the session.

Aurora **0.47.2** clears Inbox action messages after five seconds. Open the
compact **History** button to review the latest 100 results and errors, newest
first with timestamps, for the current app session. Dismiss a banner early with
its close button; it stays in History. Scan and configuration warnings remain
visible while they need attention.

Aurora **0.47.1** keeps its local state database open between background saves to
avoid repeated WAL cleanup locks competing with rating writes. Inspecting or
retrying a track completes an interrupted rating journal after checking the
installed MP3, retained original, other tags and audio; the verified rating is
queued for Music Library sync without rewriting the audio. Database contention
can originate inside Aurora even when Music Library is closed.

## AI assistant and MCP server (0.62.0)

Aurora answers questions about the library through a local, read-only [MCP](https://modelcontextprotocol.io) server. Music Library's catalog is included, because Aurora reads it directly; Music Library itself needs no changes.

- **Turn it on.** Settings → Connections → AI assistant → **Let AI assistants read my library**. It is off by default, and while it is off every tool call is refused, including calls from your terminal. Aurora rereads the setting on every call.
- **In Aurora.** The **Assistant** button in the top bar opens a chat panel. Choose Claude Code or OpenAI Codex. It uses Claude Haiku 5.5 or GPT-6-Luna unless you choose another model in the settings. Aurora runs the CLI in the background with its own sign-in, so it counts against your Claude or ChatGPT plan, and Aurora stores no AI keys. Follow-up questions continue the same CLI session. Click a query in an answer (shown in code style) to run it in Aurora's search. **Stop** ends a run, and runs are stopped after 10 minutes.
- **In your terminal.** Register the server once, then ask from any folder:
  - `claude mcp add --scope user aurora -- "C:\Users\<you>\AppData\Local\Aurora\aurora-mcp.exe"`
  - `codex mcp add aurora -- "C:\Users\<you>\AppData\Local\Aurora\aurora-mcp.exe"`

  The settings show both commands with your real path, ready to copy.
- **`aurora-mcp.exe` in Task Manager.** Since **0.90.0** the MCP server is its own program. Claude Code, Codex, Antigravity and apps built on them, such as T3 Code, each keep one per open session, also while Aurora is closed. It is their connection to the library and ends with the session. Updating or uninstalling Aurora closes it, and a session that was open then needs to reconnect to use Aurora's tools again. Servers registered before 0.90.0 run `aurora.exe --mcp`; that still works, but shows as `aurora.exe` until you register again (`claude mcp remove --scope user aurora` first in Claude Code). Closing Aurora also stops an Assistant answer that is still running, with the processes it started (0.89.2).
- **Tools.** `library_overview`, `search_syntax`, `search_songs`, `search_albums`, `search_artists`, `album_detail`, `artist_detail`, `list_genres`, `genre_detail`, `genre_tag_variants`, `albums_with_mixed_genres`, `albums_with_multiple_genres`, `listening_report`, `ratings_overview`, `year_overview`, `describe_sound`, `tracks_like` and `proposal_status` only read. `show_in_aurora` and `propose_genre_changes` act on Aurora (0.63.0).
- **Control Aurora (0.63.0).** Turn on **Let AI assistants control Aurora** as well. Aurora must be running; the terminal's MCP server reaches it over `127.0.0.1` with a random token. `show_in_aurora` opens Songs, Albums or Artists with a search query. `propose_genre_changes` sends genre changes, which open **Review genre changes**: check the current tags, untick or edit albums, and choose **Write genre** to write the genre to every track of each album, the same way the album tag editor does. Nothing is written until you do, and proposals do not survive a restart. For a one-genre-per-album rule, ask for example "Find the albums with more than one genre and propose one genre for each"; `albums_with_multiple_genres` finds them, and `genres:2..` lists them in the search box. If you registered the server in a terminal before 0.63.0, start a new CLI session to see the new tools. Searches use Aurora's own query language, which needs an explicit `AND` between field terms (`aartist:madonna AND love:1`).
- **Ears (0.67.0).** `describe_sound` tells an assistant what albums or tracks sound like (Orchestral, Choir, Synth and the other sound descriptors) and how well they fit a description in words, and `tracks_like` finds the tracks or albums that sound most like one, narrowed by a search such as `cr:0`. Ask for example "Find unrated albums that sound like Vangelis in the 1980s" or "Which of my Soundtrack albums are really orchestral scores?". They read Music Library's audio analysis, so they cover the music it has analyzed.
- **What leaves the device.** Tool results go to the CLI's provider and contain artist, album and track names, genres, ratings and play counts. File paths and path-derived keys are removed, and Last.fm's global play counts are never sent as your own plays.
- **Web search (0.64.0).** With **Let the assistant search the web** on (the default), the Assistant in Aurora can search and read web pages, for example Discogs or MusicBrainz for an obscure album's genre, and names its sources. Searches contain artist and album names, never file paths.
- **Locked down.** In Aurora, Claude Code runs with only Aurora's tools plus its own `WebSearch` and `WebFetch` (none while web search is off), and Codex runs in a read-only sandbox with its shell and plugins turned off and web search live only while the switch is on. Neither loads your own CLI configuration.

The contract is in [docs/ai-assistant.md](docs/ai-assistant.md).

## Playable sonic atlas (0.47.0)

Open a track inspector → Explore sonic atlas to navigate stable local sound regions, play entry points or whole regions, open albums, recenter and go back, and save reviewed playlists through Music Library 0.201.0 or newer.

Music Library owns the saved map, progress and playlist writes; Aurora supplies playback and navigation. Reload counts keeps positions and region membership fixed. Rebuild neighborhood explicitly updates the sound selection. Each atlas covers up to 180 distinct recordings, with bounded indexed retrieval, fresh analysis checks, readable brightness/average-level axes and numbered regions. The map does not establish mood, genre, musical key or LUFS. See [behavior, evidence and limits](docs/sonic-atlas.md).


Aurora **0.45.0** adds **Same sound, different world** under a track inspector's
**More like this** panel. Choose decade, album artist or catalog genre, then
**Stay close**, **Either**, or **Cross borders**. Audition up to three nearby
sounds, reveal their connections, and save the reviewed discoveries to Music
Library playlists. The challenge keeps its seed while you play candidates.
Names are concealed in the dialog; system media controls may reveal them.
See [behavior and limits](docs/same-sound-different-world.md).

Aurora **0.43.0** adds **Sonic Smart playlists** to Playlists → Create Smart
playlist / Edit rules. Enable **Sounds like these examples**, choose 1–8 analyzed
songs, set the distance and artist cap, and combine them with metadata rules.
Music Library 0.198.0 owns evaluation and publication through a capability-gated
bridge. Missing seeds retain the previous result and show the refresh error;
refreshing never starts or replaces playback. Negative examples, sound nudges and
learned tags remain future work.

Aurora 0.42.0 adds **Explore its sound** to album inspectors in Albums,
Publishers, Ratings and Years. Hear one to three real representative tracks,
play a sound group, expand its track list, or try the album’s strongest contrast.
**Find this sound on other albums** finds albums containing a matching cue and
lets you hear that cue directly. Complete usable analysis is required, and
coverage stays visible. Existing Music Library analysis is reused.
If the shared sound index is not ready, album groups stay available and
discovery asks you to retry after Music Library prepares the index.

Groups are whole-track acoustic neighborhoods. They do not label moods,
instruments or sections. Discovery checks up to 120 candidate albums from a
bounded track neighborhood and returns up to 12 complete albums; identical
audio to the seed, bans and stale files are excluded. The browser demonstration
is illustrative. See [the shared behavior and limits](https://github.com/soundtrackgeek/music_backup_v5/blob/master/docs/album-many-sides.md).

Aurora **0.41.1** fixes a macOS release verification timeout in the album/artist
navigation tests. Back restoration and artist-to-album opening are checked
separately with controlled loading, including a simulated six-second catalog
response, while keeping the normal test timeout. The rating missions from
0.41.0 are unchanged.

Aurora **0.41.0** adds **Ratings → What should I rate next?** Choose your time
and an album or mixed mission for three ways into your unrated backlog: likely
fit, close to completion, and a deliberate stretch. **Start & play** queues the
reviewed remaining tracks; use your usual rating controls, then **Reload progress**.
Music Library **0.196.0 or newer** owns missions, sonic ranking, shared completion
and playlist writing. Pending Aurora ratings update the display; shared completion
waits for catalog sync. See [rating missions](docs/rating-missions.md).

Aurora **0.40.0** adds **Ratings → Hidden favorites**, beside Tonight's Album.
Choose **Find hidden favorites** for five tracks from your own collection,
connected to several favorites, including rated rediscoveries and one broader
pick. **Play**, **Keep for later**, **Not today**, and save the kept list as a
regular playlist. Music Library **0.195.0 or newer** owns the shared shelf,
ratings-based evidence and feedback; use **Reload shelf** to see changes from
the other app. Available history is stated explicitly and recent matched plays
are excluded. See [Hidden favorites](docs/hidden-favorites.md).

Aurora **0.39.0** also raises quiet untagged tracks, mostly dynamic scores, by up to +6 dB toward −18 LUFS. A lookahead peak limiter keeps them from clipping. In **Settings → Audio**, keep **Raise quiet untagged tracks** on, below the estimate option.
- The limiter runs only on raised tracks and only touches isolated peaks. In a sample of 70 raised tracks, gain reduction above 1 dB lasted 0.00% of playing time in the typical track and 3.1% at worst.
- The player shows `+4.2 dB est. · limiter` for a raised track.
- Nothing is written to MP3 files.

On a random 360-track sample, the median loudness jump between consecutive tracks is now 1.1 dB, and jumps over 6 dB fell to 1% (32% without leveling). See [the peak limiter](docs/audio-output-contract.md#peak-limiter-for-raised-estimates-0390).

Aurora **0.38.0** levels untagged MP3s using Music Library's audio analysis. Few library MP3s carry ReplayGain tags (about 3%), so most tracks used to play at their original level. In **Settings → Audio**, choose ReplayGain **Track** or **Album** and keep **Estimate from audio analysis when tags are missing** on. Untagged tracks then use the level stored by Music Library's analysis, calibrated against EBU R128 loudness (mean error 0.89 dB on a 360-track sample).
- Estimates target −18 LUFS, the same reference as your existing tags, and only turn loud tracks down, so they never add clipping.
- Album mode uses an album estimate when at least 80% of the album is analyzed.
- Tags always win, and the player readout marks estimated gain as `est.`.
- Nothing is written to MP3 files: Aurora reads the existing databases and applies the gain during playback.

On a random sample, consecutive-track loudness jumps fell from a median of 3.9 dB to 1.4 dB (corrected in 0.39.0). See [audio output](docs/audio-output-contract.md#estimated-gain-from-audio-analysis-0380).

Aurora **0.37.6** signs in to Tonehavn with an email link. In **Settings → Connections → Tonehavn account**, enter your server and email, select **Send sign-in link**, then copy the emailed link and paste it into Aurora to complete sign-in. Request the link on the same computer; it expires after 15 minutes and works once. Requires Tonehavn **0.41.0 or newer** with email delivery configured on the PC. Confirmed rating and Love saves use the resulting trusted session.

Aurora **0.37.5** maintains the manual Mac catalog refresh helper in
`scripts/catalog_sync.py`. With Aurora and Music Library closed, it checkpoints
leftover SQLite WAL changes before checking the schema, preserving local
settings and a complete rollback copy. Open or busy catalogs, unreadable logs,
and catalog changes during the download stop replacement safely. The installed
`Refresh Music Catalog.command` uses this helper; keep both apps closed until
it reports **Refreshed**. Validate the helper with
`python3 -m unittest discover -s scripts -p test_catalog_sync.py`.

Aurora **0.37.4** keeps the add-to-library dialog informative while Music Library finishes a slow catalog commit, and checks Inbox track sequences before marking an album Ready.
Missing first or middle tracks are listed in Readiness, with a separate sequence
for each numbered disc. Track-total tags also reveal missing end tracks; without
a declared total, Aurora checks through the highest available track number.
Duplicate numbers are flagged too. Rescan Inbox to refresh existing albums.

Aurora **0.37.2** adds **Sort → Random** to Tracks and Albums. It shuffles all
matching results while keeping your search and filters. The order stays stable
while scrolling, refreshing the catalog, and restoring your workspace or a saved
view. Select **Random** again for a fresh shuffle.

Aurora **0.37.1** separates same-name artists in **Listening History**, reports,
discovery totals and artist play counts using Music Library's reviewed album
assignments. Update Music Library to **0.190.1** for matching history behavior
in both apps. Use **Artists → Split artist** there to assign albums and describe
each Creed, The Kids or other same-name profile. History shows the description
and opens the selected profile. Existing plays are recalculated when read; an
exact file match wins, and unique album/title evidence can identify moved files.
Ambiguous plays stay visible as **Unresolved artist** and contribute to the
overall history without being credited to a specific group. Original per-device
history snapshots stay intact. Compilation plays count toward Track Artist,
while album rankings retain Album Artist.

Aurora **0.37.0** supports artist splits made in **Music Library 0.190.0 or later**. Use **Artists → Split artist** in Music Library to review album assignments and give same-name profiles a distinguishing description and optional MusicBrainz ID. Aurora's Artists list, artist pages, album links, track selection, genre shelves, provider information and local listening history follow those assignments. The catalog watcher detects artist changes without requiring an import; source music tags stay unchanged. Older catalogs keep their existing browsing behavior. Unlinked ambiguous profiles wait for an identity before provider lookups; accurate identity-linked fanart.tv artwork remains available on artist pages.

Aurora 0.36.4 blinks the requested stars while a keyboard rating is saving.
For example, rating four stars immediately blinks the first four stars in
the track row and player; they become solid after the MP3 save is verified.
Rapid shortcuts keep the latest requested rating blinking until its own save
finishes. A failed save restores the last confirmed stars and retains its
error. Clearing a rating blinks the empty stars; reduced-motion settings use
a steady saving underline instead. Pending stars do not change saved ratings
or album averages.

Aurora 0.36.3 confirms keyboard rating and Love edits only after the MP3 save
has verified. The status says **Saving tags** while the ordered worker runs;
stars and playback metadata update together on confirmation, even if you
have already moved to another track or album. Temporary catalog locks and
safe Windows sharing failures retry automatically up to three attempts.
Unsuccessful saves remain visible until dismissed or the same track saves
successfully. Detailed failures are kept locally in
`%APPDATA%\com.soundtrackgeek.aurora\aurora-shortcut-errors.jsonl` and its
previous rotation, separately from the busy playback timing log. Each file
is limited to approximately 1 MiB. Conflicts and edits requiring recovery
are reported without automatic replay.

Aurora 0.36.2 adds **Fill track totals** to Inbox's toolbar and Readiness panel.
Ctrl-click or Shift-click to select any number of albums, including 50 or more,
then fill their missing totals in one step. Each album uses its current local
MP3 count, with a separate count for each numbered disc. As of 0.88.6, if existing
totals differ, review the old and new counts and choose **Update totals** only
when the local discs are complete. Mixed selections also offer **Fill missing only**.
Track checkboxes do not limit the count. A fresh scan updates readiness
without changing your selection. Other readiness issues still need attention.

Aurora 0.36.0, with Music Library **0.187.0 or newer**, sends registered plays
to Music Library's **Statistics → Listening** history. Plays from every history
source are included: this PC, other devices' OneDrive history, and Tonehavn.
Every two minutes the home PC sends new plays in batches of up to 1,000 through
the `recordPlays` bridge operation; the first run sends the whole history. Each
device has its own sent-up-to point. Every request also re-reads six hours
behind it so late OneDrive snapshots are not missed, and Music Library ignores
plays it already has. Network Mode and Laptop Mode do not send plays. After a
failure, such as an older Music Library, Aurora waits an hour and sends the same
plays again. **Listening History** shows how many plays were sent, when they
were last sent, or the latest error. The state is kept in
`aurora-library-plays.json` in Aurora's app-data folder.

Aurora 0.35.2 marks roadmap feature 3, **Context menus with Play next / Add to
queue**, complete, including Show in Windows Explorer and Add to playlist with
three recent regular playlists, Choose playlist and Create playlist. See the
[improvement roadmap](docs/improvement-roadmap.md#3-context-menus-with-play-next--add-to-queue---done).

Aurora 0.35.1 makes the Albums navigation verification deterministic across
release runners. The tests control loading timers, exercise delayed album
responses in Universe, Songs, Albums, Artists and Tags, and retain the Album
details and removal checks under the normal test timeout.

Aurora 0.35.0 adds context menus for library songs, albums and artists, matched
chart entries, history, playlist songs and queue rows. Right-click or press
Shift+F10 / the Menu key for Play, Play next, Add to queue, Add to playlist,
album/artist navigation, Show in Windows Explorer, Copy, Tags and track ratings.
Play next preserves the playing song and queues the selection ahead of shuffle
or Repeat One; Add to queue appends without starting a stopped player. Queue
edits retain deliberate repeats and reject additions beyond the 200-song limit.
Artist actions use the first 50 local songs in rating/title order.

Add to playlist offers the three most recently worked-on regular playlists,
plus Choose playlist and Create playlist. Successful shared edits in Aurora
are remembered on this device; Music Library modification times supply the
cross-app fallback. Smart playlists and mixtapes retain their own editing rules.
Explorer selects a song file or opens an album folder from its current catalog
identity. See [context menus](docs/context-menus.md) for behavior and limits.

Aurora **0.34.1**, with Music Library **0.186.2 or newer**, explains existing
albums during intake preview: identical MP3 files are labeled **Already in
library**, and different incoming files are identified before replacement.
Unchanged album metadata no longer blocks a valid replacement preview. Replacements
still require confirmation and preserve the old release in its recovery folder.

Aurora 0.34.0 adds **playlist authoring**: create empty regular playlists, rename or
delete shared playlists, and move or remove songs in their saved order. **Add to
playlist** is available on catalog song/album rows and selected Songs/Albums;
**Save queue as playlist** captures the current queue, including repeated songs.
Album cards in Artists, Years, Publishers and Ratings also support right-click or
Shift+F10 to add their songs. **Import M3U8** previews exact catalog paths before
saving; **Export M3U8** retains the full saved order, repeats and unavailable paths.
Update Music Library to **0.186.1 or newer** first. The companion remains the only
catalog writer, and both apps reject stale playlist edits. Smart rules and mixtape
sides retain their own ordering. See [Shared playlists](docs/shared-playlists.md).

Aurora 0.33.0 adds **shared Smart playlists and saved views**. In Songs or Albums,
select rows and choose **Create playlist** to save their order in Music Library,
or choose **Create Smart playlist** to save reusable library rules. Album rules
include all songs from matching albums, in album and disc/track order. Shared rules
can also be created and edited in Music Library 0.185.0. Both apps use the same
saved playlists, filters, sort, song limit, and automatic/manual refresh policy.
Aurora uses the versioned bridge for writes; Music Library remains the catalog writer.

**Save view** preserves the current explorer query, filters and sort, pins it in
the sidebar, and stores it in Aurora's synced state database. Saved views can be
renamed, updated and deleted. See [Shared playlists and saved views](docs/shared-playlists.md)
for compatibility, paging, and device limits.

The ["More like this" sonic radio roadmap item](docs/improvement-roadmap.md#6-more-like-this-sonic-radio---done)
is complete through Aurora 0.32.0 and Music Library 0.184.0, including the shared
index and scale benchmarks. See the [sonic guide](docs/sonic-analysis.md) for use.

Aurora 0.32.0 uses a persistent sonic similarity index shared by both apps.
The current 23-dimensional weighted metric keeps exact nearest-neighbor ranking.
Recent analysis and relevant catalog edits are searched alongside the saved tree;
background rebuilds and a full-scan fallback keep partial libraries usable.
Open Music Library 0.184.0 once to initialize existing analysis stores, then use similarity as usual.
The local `sonic-index.bin` cache is disposable and is rebuilt on receiving PCs;
it is not included in portable analysis backups. See the
[index and scale proof](docs/sonic-index-performance.md) for timings and reproduction.

Aurora 0.31.2 adds cross-PC reuse guidance in **Track → More like this**.
Music Library 0.181.0 can back up completed audio features to
**OneDrive\\_musicbackup\\sonic-analysis**, merge them on another computer and
verify local MP3 fingerprints without decoding again. Aurora uses each verified
result immediately for `sonic:yes`, similarity, radio and sonic journeys.
See [analysis backup and reuse](docs/sonic-analysis.md#backup-and-cross-pc-reuse).

Aurora 0.31.1 speeds up sonic album matching in partially analyzed libraries,
removes redundant metadata copies in track/radio batches, and reduces journey
allocations and empty genre-sync checks. Existing analysis is reused; see the
[native snapshot performance proof](docs/sonic-performance.md).

Aurora 0.31.0 adds **Sonic journey** in the Track sidebar. Add the selected
track or search analyzed tracks for 2–10 ordered stops, choose connectors and
filters, preview and play the journey in order, or save it in Music Library
Playlists through Music Library 0.180.0.

Aurora 0.30.0 adds **More like this album** in the Album sidebar: find, open,
and play similar albums, or start sonic radio from an album. Choose 50%, 80%,
or complete analysis coverage; results show partial and complete counts.
**More like this** and sonic radio are also available in the Track sidebar,
using Music Library 0.178.0's saved local MP3 analysis. You can use partial
results immediately; analyze albums/favorites and set idle or overnight hours
in Music Library. Search `sonic:yes` for analyzed tracks or `sonic:no` for
unanalyzed tracks. See [sonic analysis and radio](docs/sonic-analysis.md).

Aurora 0.28.32 shows both **Last.fm listeners** (distinct people) and **Last.fm plays** (total scrobbles) in the Track sidebar. Album 🔥 badges rank tracks by listeners, with plays as a tiebreaker, so a track with fewer plays but more listeners can carry the flame while another shows a higher play count.

Aurora 0.28.31 fixes Chart info in the track inspector for collaborations that charts print differently from the library credit (for example `Andy Gibb with Olivia Newton-John` against `Andy Gibb & Olivia Newton-John`): peak lookups now fall back to the chart's lead performer, exactly like the tracklist badges.

Aurora 0.28.30 keeps the current album, track, and closed details in place when a pending genre save or Music Library import finishes. Background catalog refreshes use the current selection and no longer cancel an album click while its local details are loading. Explicit album navigation from other pages still opens the requested album.

Aurora 0.28.29 speeds up Deep Catalog startup searches and album details. Verified rating and genre projections start from changed albums and tracks, avoiding full-catalog scans for a small correction set. Album searches evaluate their matching IDs once for the count and page, and `scores` exclusions inspect candidate albums. The saved search, result ordering, counts, pagination, and file-correction behavior are preserved. See [Deep Catalog performance](docs/search.md#deep-catalog-performance) for the native benchmark and verification limits.

Aurora 0.28.28 recovers state snapshots that reached OneDrive before their local acknowledgement completed. A durable device-local publication receipt identifies the exact snapshot and verifies its SHA-256 before acknowledging it on retry or restart; edits made afterward remain pending and are published next. Independently changed peer snapshots retain normal conflict protection. State-sync status changes and errors are retained in bounded local `aurora-state.sync.jsonl` diagnostics. See [State publication recovery](docs/laptop-mode-contract.md#interrupted-publication-recovery).

Aurora 0.28.27 makes the Track sidebar follow the current playback track, including restored sessions, automatic queue advances, Next/Previous, and paused playback. Browsing another track or album, late album refreshes, and chart selections no longer replace the playing track's details. History, popularity, artwork, and chart information follow playback; Album, Artist, and Tags retain their browsing context and tag drafts. When the playback queue is cleared, Track returns to the selected library or chart song.

Aurora 0.28.26 restores automatic update checks every minute, so a new release opens the compact update prompt without clicking or refocusing Aurora. Startup and manual checks remain available, and focus can catch up after a delayed timer. Failed requests retain exponential backoff from five minutes to six hours.

Aurora 0.28.25 keeps your current album and track selection when a rating or tag save finishes in the background. Save callbacks use the current album selection, and catalog refreshes preserve a newer selection or closed details instead of reopening the album selected when the update began.

Aurora 0.28.24 refreshes Last.fm popularity for every displayed track selection with a direct `track.getInfo` lookup using the track artist and title. The Track sidebar shows the returned global play count, including counts of 1,000 or fewer and zero. Fresh results take precedence over saved catalog data; network or configuration failures retain saved evidence, and late responses cannot replace another track's count.

Aurora 0.28.23 implements roadmap improvement 3: album, embedded, Inbox, and selected-cover requests use an asynchronous protocol with three decode workers and a bounded queue. Their derived WebP thumbnails share a 1 GiB disk-cache budget; startup cleanup and eviction on writes remove the least recently used thumbnails, with access ordering retained across restarts. Source artwork and MP3s are untouched, and a cache-write failure still returns a decoded image. See [Cover protocol and cache](docs/cover-cache.md) for limits and verification.

Aurora 0.28.22 allows one running instance. Launching Aurora again brings the existing window forward, including when it is minimized or hidden, without starting another playback engine, state publisher, or database writer. Launch arguments and the launching directory are forwarded through `app://second-instance` for future file and deep-link handlers. See [Single-instance startup](docs/single-instance.md) for the native verification procedure.

Aurora 0.28.21 keeps the update prompt compact: it shows the available version and the **Later** / **Install and restart** buttons without release notes, so the actions remain visible on small screens. Download progress and update errors still appear when needed.

Aurora 0.28.20 moves state-snapshot publication, catalog detection, Music Library retries, pending-tag reconciliation, playback advancement, and history refresh to independent native schedules. React subscribes to change events, so hidden or minimized windows no longer control sync or playback progress. Playback retains its local playhead clock and a 15-second recovery heartbeat. Automatic update checks run at startup, after an hour on focus, and every six hours, with exponential backoff after failures; manual checks remain available. See [Native background events](docs/native-events.md) for schedules, ordering, and lifecycle contracts.

Aurora 0.28.18 splits the frontend into domain hooks and lazy destination containers. Explorer loading, workspace restoration, inspector selection, artist navigation, catalog synchronization, and destination data now have explicit module boundaries. A small app-scoped store shares selection, navigation, and catalog invalidation; pages load on demand while retaining their existing navigation state. See [Frontend domain architecture](docs/frontend-domains.md) for ownership and extension guidance.

Aurora 0.28.17 adds [docs/improvement-roadmap.md](docs/improvement-roadmap.md): an assessment of the current codebase with 20 improvements to existing features, 20 proposed features, researched external services and libraries, and a suggested sequence. Application behavior is unchanged from 0.28.16.

Aurora 0.28.16 fixes Chart info in the track inspector showing no appearances for tracks that have chart badges: peak lookups now also match titles with version suffixes such as `(Massive version)` and collaboration credits, exactly like the tracklist badges.

Aurora 0.28.15 reports cover archiving as complete only when Music Library confirms it and refreshes cached artwork after completed batches. Use Music Library 0.157.3 or newer for indexed audio-quality caching, bounded post-import lock retries, and durable recovery of unfinished quality/cover work. Album moves and catalog imports are never repeated by this recovery.

Aurora 0.28.14 matches chart songs to library tracks credited to collaborations: `JOHN LENNON – WOMAN` finds a track tagged `John Lennon & Yoko Ono`, and `DAVE STEWART WITH BARBARA GASKIN` finds `Dave Stewart & Barbara Gaskin`. This last-resort step runs only when no full-credit match exists and requires the chart's lead artist to be a main performer of the library track; featured guests are ignored.

Aurora 0.28.13 stabilizes the Charts verification tests on slower Windows release runners. Full-chart, incremental-loading, saved-view, retry, and live-search coverage use deterministic timer control and scoped result queries, including cancellation of an earlier search while typing. Chart behavior remains as introduced in 0.28.12.

Aurora 0.28.12 lets you browse every matching Charts entry. **Show full chart** beside the count loads the complete selected chart, including periods with more than 1,000 entries. **Show next 100 entries** loads another batch; **Show top 100** returns to a compact view. **Find in this chart** filters live by song/album title or artist across the entire chosen chart, including entries outside the loaded batch, while preserving chart positions. It combines with Library and artist metadata filters. Search text and the result limit are remembered with the chart view. Previous results remain visible during updates, and failed loads can be retried.

Aurora 0.28.11 shares chart identity rules with Music Library 0.157.0: US weekly chart matching folds accents, treats "&"/"and"/"/"/"+" joins and a leading "The" as one artist credit, and Track Chart info finds US weekly peaks printed under other spellings of the same credit. Different names, such as `ELO` and `Electric Light Orchestra`, stay separate. `src-tauri/src/chart_identity.rs` must stay identical to the Music Library copy.

Aurora 0.28.10 fixes Chart info lookups for punctuation, accented letters, and artist ampersands, restoring missing UK, Norwegian, and Billboard annual entries alongside US weekly peaks.

Aurora 0.28.9 matches chart songs by full title first and retries balanced parenthetical titles when necessary, while requiring the artist match and leaving ambiguous versions unresolved.

Aurora 0.28.8 fixes release packaging for mixed changelog heading formats, with release-note extraction covered by the verification gate. It includes the verified-genre corrections from 0.28.7.

Aurora 0.28.7 makes the Genre index, details, suggestions, and playback queues use verified saved file genres while catalog synchronization is pending. Previously corrected albums no longer remain under an old genre on this page.

Aurora 0.28.3 resolves unmatched songs and albums across all supported chart archives against current library metadata. Correcting artist/title tags can now restore the library checkmark, artwork, album details, and playback after catalog synchronization, without reimporting charts. Valid existing archive matches are preserved; links to removed catalog items are resolved again. Matching also applies to newly imported chart entries when the chart reloads.

Aurora 0.28.2 adds Chart info below Last listened in the track inspector and on selected songs in Charts, with all-time peaks and ALL/US/UK/NO filters. US weekly series are listed separately; Billboard annual rankings are explicitly labeled.

Previous update: Opening Tags now requeues saved album-artist edits when the catalog still has the old artist, including previously blocked syncs. Install Music Library 0.155.1 or newer, then reopen the affected album’s Tags to synchronize its card and aartist search results without rewriting MP3s.

Aurora 0.28.0 adds **Charts → Singles → US weekly**. Search for Country, Rock, Hot 100, or any imported US series, then choose an available year and exact week-ending date. Previous/next controls move between published weeks; **Year chart** ranks songs by weeks at number one, chart weeks, and best position within that year. Printed ranks, previous positions, weeks on chart, source peaks, and entry dates stay attached to each song. Use the result controls to browse the full chart.

Weekly charts read Music Library's `published_chart_books` and `published_chart_entries` tables in the configured catalog, without modifying the database. Since 0.73.0 every `YYYY_<country>_singles` book is listed (US and UK), and the tab is called **Published weekly**. If the archive is missing, open **Published Charts** in Music Library, let preparation finish, then refresh the picker in Aurora. The older Billboard annual Singles CSV import is separate. Available series, years, and dates reflect the imported archive. Browser preview uses sample songs and dates.

Songs match conservatively against the local catalog using artist and title, including explicit LP/album-version suffixes while retaining live and remix distinctions. Matched songs support playback and library navigation; the Charts Track sidebar now includes a clickable **Album (Year)** that opens the matched album. **Back to Charts** retains your view, and the selected US series, year, date, filters, and song are saved with Charts preferences. Printed source peaks and entry dates may describe the full song run; the generated Year chart is not an official year-end ranking. Chart playback remains limited to the first 100 matched songs.

Aurora 0.27.2 fixes the macOS release verification gate's Charts scroll test. The test now models a user scroll after restoration and checks that the position is saved before navigating away; application navigation behavior is unchanged.

Aurora 0.27.1 makes the selected track's album name clickable in the Tracks sideview and adds an Album (Year) link above Publisher. Both open the album in Albums view; **Back to Songs** returns to the previous track selection and search.

Aurora 0.27.0 adds **Ratings → Tonight’s Album**. Choose Comfort, Discovery, or Finish something, a whole-album time budget, and an optional musical description. Request three album cards, play an album in order, or open it in the library. Suggestions and their original context survive navigation and restart; changing controls never silently refreshes them. **Good fit**, **Not for this**, and **None of these** remember explicit feedback per intention. **Reset album feedback** clears those preferences without changing ratings or music files.

Configure **Settings → Connections → Jev & OpenRouter** with an OpenRouter API key, then use the connection test. The key stays in the operating system credential vault; debug builds can also read `OPENROUTER_API_KEY` from `.env.local` or `.env`. These files are ignored by Git; never prefix the key with `VITE_`. Release builds use the vault. Browser preview uses labeled sample albums and cannot store or test real keys.

Tonight’s Album reads at most 180 candidates from existing library/rating queries, checks up to 36 eligible albums locally, and submits at most 12 albums in one explicit request to OpenRouter’s [Decisions API](https://openrouter.ai/docs/guides/community/jev), pinned to `typesafe/jev-1.13`. [TypeSafe Score](https://docs.typesafe.ai/primitives/score) judges intention and descriptive fit. Only bounded artist/title/genre metadata, preference/progress labels, and the requested description leave the app; paths, catalog IDs, exact ratings, and listening history stay local. There are no automatic paid retries or background refreshes. Missing keys, service errors, invalid responses, or insufficient confident evidence fall back to local ranking; turning off **Ask Jev to help** always ranks locally.

Aurora computes full running time, live rating completeness, available-history recency, and file availability. Unavailable, banned, partially deleted, over-budget, and unknown-duration albums are excluded; playback rechecks the files and time budget. Finish something means a partly rated album with ratings still to complete. The bounded shortlist may produce fewer than three matches, and absence from available Aurora history is not a claim that an album has never been heard. Feedback lives in Aurora’s state database; suggestions never mutate the catalog or tags. Jev confidence is a ranking signal, not proof of musical fit.

For an explicit live smoke test against the local catalog and development key, run `cargo test --manifest-path src-tauri/Cargo.toml live_tonight_smoke -- --ignored --nocapture --test-threads=1`; it uses temporary Aurora feedback/history databases and does not start audio. Normal tests never call OpenRouter. Run `cargo clean` in `src-tauri` after Rust checks.

Aurora 0.26.20 gives the Track and Time columns enough room in expanded Albums tracklists for their headings and full song durations, including at larger text sizes.

Aurora 0.26.19 lets Mac rating and Love global shortcuts save through Tonehavn in Network Mode. Aurora shows the confirmed result after the PC accepts the edit; Windows retains its immediate local shortcut behavior and bindings.

Aurora 0.26.12 reads saved Music Library playlists from the current catalog. Open a playlist from the sidebar or Playlists page to see its songs in saved order and play from any track. Aurora remembers the selected playlist, resolves each saved file against current catalog metadata, shows how many songs are unavailable, and continues long playlists with bounded playback queue refills. Refresh the page after editing playlists in Music Library. The browser preview has no access to the desktop catalog.

Aurora 0.26.11 adds Rating Completeness to Charts album details, showing the percentage and rated/total track count from the matched library album. Unavailable details show an em dash.

Aurora 0.26.10 remembers the Charts type, source, period/week, applied artist filters, year basis, selected entry, and scroll position across app restarts. Charts controls and results adapt to the available panel width, including when the inspector is open.

Aurora also extends safe ID3 writes to preserve non-ASCII Latin-1 fields in comments, lyrics, private frames, identifiers, links, and embedded objects/artwork, including nested chapter metadata. This fixes genre-save rollback on Air Supply's *The Christmas Album* and other MP3s with the same encoding problem. Unrelated metadata and audio verification remain strict.

Aurora 0.26.8 fixes genre and other tag saves on MP3s containing private ID3 frames with non-ASCII owner bytes. Tag and Inbox writes preserve those bytes, retaining strict checks for unrelated metadata and audio changes and the existing batch rollback protection.

Aurora 0.26.6 opens chart albums in the library with an exact album search such as `album:"Sports"`. It uses the already-matched library album's stored title when that differs from the chart title, and falls back to the chart title when unavailable. All albums with that exact title are included; artist names and longer album titles no longer create unrelated results.

Aurora 0.26.5 fixes Inbox **Apply & rename** for albums containing MP3s without ID3 tags. Audio verification now includes the entire original audio stream before adding the first tag, preventing false verification failures while retaining byte-for-byte safety checks. If a staged edit fails verification, the message identifies the track and the failed check.

Aurora 0.26.4 makes Windows release verification more reliable by splitting Charts navigation coverage into focused source and period cases with scoped DOM queries. Tests still verify both Back and sidebar return paths, selected rows, exact scroll restoration, and reuse of loaded results under the normal five-second test limit.

Aurora 0.26.3 remembers page views while you move around the app: Charts source and period, History tab and report period, timeline modes, library filters, loaded results, selections, expanded albums, and scroll position. A small **Back to…** button above every page retraces your navigation, including Artist pages and album drilldowns. Hidden pages pause their effects; explicit refreshes and catalog changes still update results. Navigation history and retained page controls last for the current app session; existing restart restoration remains available for the library workspace.

Aurora 0.26.2 fixes artist pages opened with different capitalization: `MARILLION`, `Marillion`, and `marillion` find the same local albums and release timeline, including additional album pages. Matching remains by the full artist name, so similarly named artists are kept separate.

Aurora 0.26.1 imports an Inbox selection or multiple monitored folders as one reviewed batch, including albums assigned to different music roots. Music Library creates one database recovery backup and applies the complete catalog change in one transaction. Individual destinations, replacement confirmation, verified file copies, source retention on failure, and safe stale-preview retries are preserved. This requires Music Library 0.150.1 or newer; older helpers display an update message.

Aurora 0.26.0 adds a dedicated artist page with a photographic header, biography, MusicBrainz origin and lifespan facts, local albums and tracks, a release timeline, your last twelve months of listening, Last.fm's worldwide top ten tracks, and similar artists. Album artist links and artist rows open the page directly. **Back to library** restores the previous results and selection. Play and Shuffle use the loaded local tracks; the Tracks tab loads additional pages. Popular-track titles look for an exact local title before playing and explain when it is unavailable.

Add **fanart.tv** credentials in **Settings → Metadata** using the project API key and optional personal/VIP key. Credentials are stored in the operating system vault, never synchronized or exposed to the frontend; debug builds also accept `FANART_TV` and optional `FANART_TV_PERSONAL` from `.env.local`. Artwork uses the resolved, unambiguous MusicBrainz identity. Last.fm credentials in the same panel enable biographies, similar artists, and global popularity counts; these are distinct from your registered Aurora plays. Successful provider responses are cached locally for 24 hours in `aurora-artist-cache.sqlite3`, with saved data retained when a refresh fails. **Refresh** retries providers; **Data availability** explains missing sources.

The artist page loads through React Suspense and uses View Transitions for navigation, sections, and independently arriving data. Local catalog and MusicBrainz context stay usable while online providers load. Motion respects reduced-motion preferences. The browser preview intentionally shows provider-unavailable states unless a test fixture is supplied; production credentials only run in the desktop backend.

Inbox lets you choose one **Destination for all albums** at the top of its move dialog. Select General, Scores, or Synthwave once to apply it to the entire selection; individual album destinations can still be adjusted below. The shared selector stays visible while you scroll, shows mixed destinations when individual choices differ, and requires a new preview after any destination change.

Ctrl-click individual Inbox albums or Shift-click a range, then choose **Move selected (N)** to review destinations and move only those albums. Unselected albums stay in Inbox. Readiness checks apply to the selection, and existing folder-wide actions remain available.

Aurora adds subtle React 19.3 View Transitions to artist selection and independently loaded inspector sections, Genres, Years, Publishers, Universe, Observatory, and Ratings collections. Album details animate opening, closing, and replacement across cover rows without keeping a stale closing panel alive. Rating and love edits remain immediate; reduced-motion preferences and older WebViews bypass animated updates.

Listening Report and Charts retain their existing transitions. Async catalog results activate transitions when they arrive, with request guards retained. Artist catalog and MusicBrainz requests reveal independently without introducing a Suspense data cache.

Aurora speeds up album and artist searches such as `genre:soundtrack AND year:1997` by collecting matching album IDs once instead of repeating a year lookup for every album. Initial results use the local catalog and saved corrections; pending file reconciliation runs separately.

Opening an album loads saved file corrections only for that album through indexed identities, avoiding whole-library scans before displaying its tracks.

Album-detail track rows reserve the full width of chart rankings before displaying the popularity flame and artist name, preventing overlapping TI ranks.

Pending tag recovery restores orphaned retry entries and gives previously blocked folders one fresh attempt. Guarded per-file metadata sync can import ratings even when missing bonus tracks prevent whole-album reconciliation; unresolved folder differences remain queued for review. Use Aurora 0.25.12 with Music Library 0.145.23 or newer for this recovery.

Title corrections made in Aurora are saved and verified in the MP3 files themselves. Music Library 0.145.20 or later imports these titles and subsequent ratings automatically, including title search updates. Previously exhausted sync entries need a retry after updating Music Library.

## macOS builds and in-app updates (0.25.5)

From 0.88.2, releases are **Windows only**: no macOS DMG or updater archive is built or published, and `latest.json` lists only Windows. A Mac copy that is already installed keeps working but gets no further updates, and **Check for updates** on it reports an error. For a newer version on a Mac, build it locally as described below. The signing notes are kept in case macOS releases return.

Use the toolbar’s **Check for updates** button to check from inside the app. Available updates download, install, and restart the app. Automatic checks remain enabled according to the app’s existing settings. App data and the music catalog remain outside the application bundle. Aurora saves pending playback/history before installing.

The repositories already have their Tauri updater signing keys. Standard Mac distribution additionally needs a **Developer ID Application** certificate and Apple notarization credentials. These are different from an App Store Apple Distribution certificate. The release workflow does not currently use them.

To configure both repositories from a local `.p12` export, run this helper in either repository:

```sh
python3 scripts/configure-macos-signing.py /absolute/path/DeveloperID.p12 --repo soundtrackgeek/aurora --repo soundtrackgeek/music_backup_v5
```

It prompts privately for the export password and an Apple app-specific password, validates the certificate type, and sends values directly to GitHub secrets. It does not print secret values. Required secrets: `APPLE_CERTIFICATE` (base64 `.p12`), `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_ID`, `APPLE_PASSWORD` (app-specific), and `APPLE_TEAM_ID`. Alternatively, notarization can use `APPLE_API_KEY`, `APPLE_API_ISSUER`, and `APPLE_API_PRIVATE_KEY` (the `.p8` contents), with the same certificate secrets. Keep signing files outside the repository.

Reference: [Tauri macOS signing](https://v2.tauri.app/distribute/sign/macos/) and [Tauri updater artifacts](https://v2.tauri.app/plugin/updater/). Do not rotate the existing Tauri updater keys: installed apps trust their current public keys.

For an unsigned local development build only, use `npm run tauri -- build --debug --bundles app --config '{"bundle":{"createUpdaterArtifacts":false}}'`. This is not a distributable notarized release.

## Remote rating and Love edits (0.25.4)

With **Network Mode** enabled, sign in under **Settings → Connections → Tonehavn account**, then use a song’s inline stars or heart. Tonehavn **0.38.5 or newer** resolves the exact Windows file path inside its approved roots, checks the expected rating/Love values, verifies the MP3 edit, and updates the authoritative PC Music Library catalog. Aurora then mirrors the confirmed values into the local Mac catalog and recalculates that album’s rating metrics in one transaction. The Mac never directly modifies the remote MP3.

Song edits accept whole stars (1–5), unrated, and Love on/off. The player can clear its current rating. Album averages may be fractional. Global rating and Love shortcuts also use this verified remote edit path while Aurora plays a track. General tag editing, Ban, and remote undo remain unavailable. The PC remains authoritative; unrelated PC edits and imports still require the existing catalog refresh. Reopen or refresh Music Library views to see local catalog changes.

Conflicting edits are rejected. If no receipt arrives, the PC may have applied the edit: reload the track before retrying. If the PC succeeds but the local catalog cannot be updated, Aurora preserves a tag overlay and reports that a catalog refresh is needed; it does not reapply the MP3 edit automatically. Tonehavn may need its background catalog publication to finish before another edit to the same file is accepted. Keep the catalog on local Mac storage.


Verified on macOS against Tonehavn 0.38.5: inline four-star and Love edits reached the PC MP3, the consistent PC Music Library snapshot, and the Mac catalog with matching album aggregates. At this library size, Tonehavn’s full serving-catalog refresh took about 16 minutes; another edit to the same file can be rejected until publication finishes.

## Tonehavn email-link authentication (0.37.6)

Open **Settings → Connections → Tonehavn account** and enter your HTTPS server address and the owner email configured in Tonehavn. Select **Send sign-in link**, copy the complete HTTPS link from the email, and paste it into **Sign-in link** in Aurora, then select **Complete sign-in**. Use a link requested in Aurora on this computer; links requested on your phone or another computer cannot complete this request. The email landing page currently opens the Tonehavn iPhone app, so copy the emailed link directly for Aurora. Links expire after 15 minutes and work once. **Start again** clears the pending local request so you can request a fresh link or change the address. Tonehavn **0.41.0 or newer** and configured SMTP delivery are required.

Aurora stores the device-bound pending request, session cookie and CSRF token in macOS Keychain (Windows Credential Manager on Windows). Pending sign-in survives restarting Aurora. Only the server address and the existing device ID are stored in local `tonehavn-auth.json`; the email and pasted link are not saved there, and sign-in data is never synchronized through OneDrive. HTTPS certificates are verified, redirects are rejected, and links must match the exact configured server and sign-in path. The trusted personal session lasts up to ten years unless revoked by Tonehavn.

Opening Connections verifies a saved session and refreshes its anti-forgery token. **Verify saved session** retries after connection failures. Expired or revoked sessions require a new email sign-in link. A rejected rating-save session is cleared locally and reports how to sign in again; the rejected edit is not replayed automatically. **Sign out of Tonehavn** revokes the session on the server before removing its local credential; if the server is unavailable, reconnect and retry. The connection works without restarting Aurora. Authentication supports the remote rating/Love workflow described above.


## Playback history correction (0.25.1)

Skipping to a preloaded song now waits for the audio queue to retire the previous source before reading its position. This prevents the previous song’s elapsed time from inflating the new song’s listening time or registering a play before the configured threshold. Existing history is preserved.

## macOS Network Mode (0.25.0)

For local Mac builds, use the development build command in the macOS installation section above; production releases require the signing credentials described there.

In **Settings → Connections**, choose Network Mode, enter an absolute **local catalog file** path, a mounted `_musicbackup` **sync folder**, and source-to-mounted music/artwork roots. For each SMB music root, also enter its stable share URL, such as `smb://HomePC/D` for `D:\MUSIC` mapped to `/Volumes/HomePC/MUSIC`. Existing mappings under `/Volumes/<IPv4 address>` (including numbered suffixes) infer the matching drive-letter share automatically. Save and restart Aurora after changing connections. Aurora asks Finder to connect configured music shares on launch and finds their current mount points by server and share name. **Connect music shares** retries without opening each drive manually; Finder may ask you to sign in. The sync folder still needs its own mount. Original Windows catalog identities remain unchanged. Add the `C:\_code\music_backup_v5\AlbumCovers` archive root if you use it.

The default catalog on Mac is `~/Library/Application Support/com.local.musiclibrary/music-library.sqlite3`. Copy a consistent, closed SQLite snapshot locally before opening it. The catalog is separate from Aurora state synchronization and is not automatically refreshed from the PC in this version. Close both apps before replacing its local working copy.

Opening an album displays the local catalog, saved rating/Love edits, and previously verified file corrections immediately. Pending music files reconcile in the background for that album, so a slow mounted share does not hold the track list behind “Opening the deep catalog”. Album timing stages are recorded in `aurora-timing.jsonl`.

Library searches (including saved startup searches) immediately include saved rating-completeness changes and verified deletions/genres. Corrections persist in the device-local `aurora-file-observations.sqlite3` cache beside Aurora state, independently of catalog and state snapshot replacement. Only matching track paths and import revisions reuse observations; a new import invalidates older evidence. Background checks update the cache when files return or genres change. An unreadable or unavailable album folder never counts as proof of deletion and leaves prior observations intact. Unseen file changes still need one successful background check; results, counts, and cursors then update together, and a newer request supersedes older background results.

On Mac a blank sync folder disables sync, while playback/history remain local. Mac snapshot validation and sealing run in local temporary files; only complete snapshots are transferred to SMB. A configured SMB folder reuses verified Aurora state snapshots and per-device history snapshots; newer state is applied only at startup and conflicting branches remain untouched. Mount shares before launch. Missing shares preserve local data and show unavailable status. Mac snapshot downloads have a three-second wait limit and at most four outstanding workers. Network Mode saves on quit locally; snapshot publication resumes during the next running session instead of blocking quit on SMB. Keep the working catalog off SMB. OneDrive need only run on the home PC.

macOS SMB servers may reject full-disk flush with “Operation not supported.” Version 0.25.2 falls back to a normal `fsync` only for that specific error, retaining snapshot validation and atomic replacement. All other flush errors still stop publication. Conflicting changes on two devices remain protected; resolve which player state to retain before continuing sync. Mac validation covered playback, artwork, local catalog refresh, startup with an unavailable sync folder, PC-to-Mac state restoration, and matching state/history revisions after Mac publication to the Windows SMB share. The PC then restored the Mac-published track at its saved position without a reported conflict.

Network Mode blocks direct music-file writes: supported rating/Love changes, including global shortcuts, are delegated to Tonehavn; general tag edits, intake, conversion, deletion, local companion mutations and tag recovery are blocked. Listening history and player state still save locally and synchronize. macOS Now Playing handles physical media keys when Aurora has a current track, with title, artist, album, duration, and playback progress. The companion defaults to `/Applications/Music Library.app/Contents/MacOS/music-library`; `AURORA_MUSIC_LIBRARY_EXE` can override its path.

On macOS, global shortcut defaults use `Command+Option+P` for play/pause, `Command+Option+N` for next, `Command+Option+L` for Love, and `Command+Option+Numpad0` through `Numpad5` for ratings. The numeric keypad defaults suit full-size keyboards; every binding can be recorded with number-row keys in Settings. Existing Mac settings migrate only untouched Windows defaults. Windows retains its `Ctrl+Alt` bindings.

Aurora is a fast, local-first Windows 11 explorer and player for a personal music universe. Version 0.24.41 adds catalog search for artist lifespans, duration, decimal album ratings, and chart ranks. See [the search guide](docs/search.md) for syntax and examples.

![Aurora design reference](Aurora.png)

## Current 0.24.41 slice

- Playback captures session IDs, start/end/play-registration times, and listening positions in memory, then persists cumulative history and queue-state snapshots on one ordered background worker. Slow database writes no longer hold the playback lock. Failed writes are retained and retried in order, with redundant queued checkpoints coalesced; playback reports persistence errors while continuing.
- Closing Aurora and installing an update pause playback and drain pending local writes outside the playback lock. If local storage cannot finish within 30 seconds, normal close/update is cancelled and the app retains the queued work for retry. Unwritten in-memory events can still be lost after a forced termination, power loss, or process crash; already committed history remains durable.

- Album removal preview and confirmation take priority over subsequent background bridge requests. A currently running request finishes safely; background retries release the bridge between individual requests instead of holding it across an album's retry loop. Structural metadata-only catalog mismatches stop automatically until another file edit requeues that folder, while transient conflicts retain their retry behavior.
- Pair with Music Library **0.145.14** for album-scoped removal previews and atomic catalog deletion without whole-library TSV staging or comparisons. The full recovery backup and independently verified file move remain. An existing preview created by an older companion retains its original guarded workflow.
- Removal displays queue wait separately from preparation, recovery backup, catalog update, search entries, totals, chart links, and commit. Bridge wait, execution, and phase durations use the existing nonblocking `%APPDATA%\com.soundtrackgeek.aurora\aurora-timing.jsonl` diagnostics. Waiting for another bridge request is distinct from time spent processing the selected album.

- Playback diagnostics are written automatically to `%APPDATA%\com.soundtrackgeek.aurora\aurora-timing.jsonl` after starting this version. The previous rotation is `aurora-timing.previous.jsonl`; each file is limited to about 5 MiB. Records include UTC Unix timestamps in milliseconds, process/span IDs, version, shortcut keys or track keys (which can contain local music paths), stage timings, and outcomes. They remain local and are not part of OneDrive state synchronization.
- The trace distinguishes shortcut dispatch, playback lock waits, playback/history/state work, tag-service and sync-coordinator waits, and MP3 copy, tag write, flush, replacement, verification, and cleanup. Log I/O runs on a dedicated thread; a bounded queue drops diagnostics rather than waiting, with loss counts reported on subsequent records. The final in-memory records may be lost on exit or a crash. After another delay, capture both log files promptly and note the track and approximate local time. History persistence also records database open, transaction, write, revision, and commit timings on its background worker, so further storage delays can be investigated without blocking playback.

- Aurora remembers window size, screen position, and maximized state. Restarting reloads previously loaded explorer pages, reopens the album and selected track, and restores the saved scroll offset after content is ready. Update installation saves window geometry before exiting. These saved positions are local to this device.

- Opening or reloading Tags projects the verified file metadata into the current library views. If the file genre or album title differs from the catalog, Aurora queues those files for Music Library synchronization without rewriting the MP3s, including an earlier blocked album rename. Music Library 0.151.2 or later applies a complete album title change to album cards and search; partial or ambiguous renames still require review. Complete album refreshes preserve the genre shared by their tracks.

- Every catalog search field accepts either `:` or `=`. Aurora documents `:` as the convention, so `cr:50..80`, `love:1..3`, and `country:norway` are preferred, while their `=` forms remain valid. Completeness and loved-track counts support the same inclusive closed and open `..` ranges as years.

- Expanded Album Detail and the Albums sidebar inspector show rating values with two decimal places, such as Album Rating **4.33** and Album Score **5.39**. Album cards show the Album Rating as stars only, so the stars, Score and Rank fit on one line; hover over the stars for the exact value.
- Album cards and Album Detail show the album's **Rank** next to its Score, such as **Rank 4**: its place by Album Score alone (never the Album Rating) among the fully rated albums (every track rated) of its original year, not its release year. An album still being rated is placed among those finished albums, so its Rank moves as you rate it without pushing finished albums down. Rank shows in green once every track is rated; until then it is provisional. Albums under the Scores umbrella (`genre:scores`: Action, Animation, Comedy, Documentary, Drama, Fantasy, Horror, Sci-Fi, Thriller, TV, Video Game, Western, Anime) are ranked only against other scores, Soundtrack albums only against other soundtracks, and every other album against the rest of the library with scores and soundtracks left out. Equal scores share a rank (1, 2, 2, 4). Albums without an Album Score or a year show **Rank —**. Rank follows rating and genre edits as they happen: when an album's Score changes, every album of that year on screen is ranked again.
- Album cards recalculate pending rating and deletion metrics from surviving tracks during refreshes, including unrated albums whose rating and score must clear. Successful track deletion also updates the open album immediately.

- Local development and both Windows CI jobs use Rust 1.98.1 instead of floating `stable`. Trusted master and manual runs may retain dependency caches after a later failure, while pull requests remain restore-only.

- Inbox preview and move actions now show the live companion stage: scan, analysis, fingerprinting, transfer, verification, catalog update, artwork, and final cleanup. Transfer reports exact completed files, bytes, and percentage while retaining the existing rollback-safe workflow.

- The native bridge progress reader now uses the current Rust conditional-chain form, keeping the intake behavior unchanged while passing the release workflow's warnings-as-errors Clippy gate.

- Reviewed folder intake applies the already-approved plan immediately and only rebuilds the preview after a real stale-plan response. The Music Library companion reuses released SQLite staging pages instead of synchronously rewriting the complete multi-gigabyte database after every small Aurora batch, and immediate duplicate destination hash passes were replaced by exact structure checks while the independent pre-commit and post-commit SHA-256 checks remain.

- Catalog changes made from Inbox, Ratings, and other dedicated pages no longer consume the hidden Explorer's pending refresh-preservation state. Returning to Albums keeps the same album expanded, its lazy-loaded results, selection, and scroll position even when work elsewhere refreshed the catalog.

- Visiting Inbox, Charts, History, or another dedicated page no longer switches the hidden Library explorer to Tracks. Returning to Albums keeps the same album expanded, including its loaded detail and selection state.

- The album sidebar Format row now shows the database-backed audio type and rounded album-average bitrate together, such as **MP3 · 320 kbps**. Albums without quality data retain the existing format-only or **Unknown** fallback.

- Rating a track inside an expanded album now keeps the existing track table rendered while Aurora refreshes catalog data, preventing the album from collapsing and preserving the exact scroll position.

- Switching between Albums, History, and other destinations now preserves an independent scroll position for each page. The Albums workspace remains mounted while it is hidden, so lazy-loaded batches, expanded album details, selections, filters, and sort state return immediately instead of reloading the first 50 results.

- Listening Report now charts the top five genres actually played in the selected date and device scope. Stable per-genre sparklines show activity over time, Share uses all registered plays as its denominator, Change compares percentage-point share with the previous equal period, and missing genre metadata remains explicit instead of inflating known genres.

- Inbox Auto-Tagger refresh coverage now opens the tagger only after the selected album action is ready, removing a runner-speed race without changing product behavior.

- Listening Report artist links keep their full available width; circular sizing is scoped only to track play controls.

- Artist names in Albums, album and track inspectors, the player, Listening Report, History, and Charts now open the Albums view with an exact `aartist:"Artist Name"` search. Smart links stop their click before the surrounding album, history, or chart row can activate, and quoted artist names remain searchable through doubled-quote escaping.

- Artists-page portrait cache misses now use Tauri's asynchronous protocol responder. Last.fm requests, image decoding, and WebP caching no longer block WebView resource handling while a search updates or an artist is opened.

- Artist rows now combine registered plays from Aurora's available device histories and show both the personal play total and latest play timestamp. Artists without a registered play retain the explicit **No play history** state.

- Populated top-bar searches now use a Windows WebView2-safe focus handoff for both pointer clicks and `Ctrl+K`. The saved query is restored on the next frame with its caret at the end, avoiding the upstream text-services deadlock while preserving normal typing and filtering.

- The unmatched-track recovery confirmation now occupies a dedicated overlay above the complete Auto-Tagger panel. Sticky reconciliation and track headers cannot obscure it, its content scrolls when vertical space is limited, and Escape dismisses only the confirmation instead of closing the Auto-Tagger.

- Album Auto-Tagger canonicalizes dotted and spaced initialisms before reconciling release tracks, so `Lust`, `L.U.S.T`, `L. U. S. T.`, and `L U S T` resolve to the same exact match without weakening unrelated title comparisons.
- When titles really differ because of a typo or provider error, an unresolved release row offers the unmatched local files and a reversible **Confirm match** action. Confirmed pairs receive the release title and track number during tagging and count toward safe extra-track cleanup.

- Album Auto-Tagger uses one vertically scrollable content area for search, release matches, editable metadata, and track reconciliation while keeping its action footer visible. The release table reserves room for at least five results, and responsive grids keep search, field-selection, metadata, and footer text inside the dialog at lower resolutions and Maximum text size.

- Album Auto-Tagger now defaults to **Prefer the original edition**. MusicBrainz results use the release group's earliest date, concrete editions show separate Original and Edition years plus track-count fit, and the selected values write Aurora's distinct Year and Release Year tags correctly.
- Auto-Tagger reconciles files to release tracks by normalized title, duration, and numbering instead of array position. Confidently unmatched local bonus tracks can be selected for removal; Aurora copies and SHA-256 verifies them in app-managed Inbox recovery before changing the album, then rolls tags and files back together if removal or renaming fails.

- A complete album selection in the Albums or Inbox **Tags** editor shows its cover above Album Artist. Clicking the cover opens an image picker in that album's folder; the chosen JPG, PNG, GIF, BMP, or WebP remains a draft until **Save**, which embeds one normalized front cover in every album MP3.
- Cover-only and combined tag/cover saves use the existing verified batch pipelines. Library saves also replace the exact `C:\_code\music_backup_v5\AlbumCovers` file indexed for the album, transcoding only when needed to preserve its indexed image format. Aurora preserves non-front pictures, other unselected frames, and audio bytes; if the archive swap fails, it restores the old archive image and every changed MP3. In Inbox, the cover always applies to the complete album even when tag fields are scoped to selected tracks.

- Opened albums show each track's duration in a compact **Time** column between **Track** and **Rating**.

- Inbox discovers FLAC- and APE-only album folders and blocks Ready until their lossless tracks are converted. **Convert to 320 kbps MP3** writes each MP3 beside its source with FFmpeg, verifies the output format, 320 kbps bitrate, and that its length matches the source within half a second, and only then deletes that source file. Existing same-name MP3s are never overwritten. Select several albums (Shift-click or Ctrl-click) to convert them in one run: albums are converted one at a time, a failure does not stop the rest, **Stop after this album** ends the run early, and it continues if you leave the Inbox page. **Failed conversions** lists every failed album with its reasons, and **Select failed albums** selects them for another attempt. Aurora finds FFmpeg beside the app, on `PATH`, or at `C:\ffmpeg\bin\ffmpeg.exe`.

- Inbox scans staged MP3 format, size, bitrate, and duration, caches unchanged probes, and blocks intake when audio properties cannot be read. The selected-album inspector shows the resulting aggregate before the move.
- Successful reviewed intake writes the final published files' quality into Music Library's existing Music Doctor tables. The completed historical Music Doctor scan remains the baseline; Aurora owns new additions from this release onward.
- The album sidebar inspector now displays the database-backed format aggregate, including mixed-format albums, without adding density beneath Album Detail covers.

- The tag editor now accepts MusicBee `LOVE RATING`, Release Time, and display-artist user-text values that end with an ID3 null terminator. Valid loved tracks no longer make the containing album fail to open.

- Inbox `Ctrl+R` verification now waits for the asynchronously loaded album selection to make Rename available before exercising the shortcut, eliminating a runner-speed-dependent false failure.

- Available album chart rankings now sit between the track-duration line and rating line on album cards, keeping ratings and scores visible even when all three rankings exist.
- Album chart ranks use the shared United States, United Kingdom, and Norway SVG flags followed by their numeric position. Single chart ranks retain the `BB`, `UK`, `VG`, `TI`, and `NT` abbreviations.

- Albums now show Music Library's bundled SVG origin-country flag beside the Album Artist on each album card, in opened album detail, and in the Album inspector. Track rows remain deliberately unchanged.
- Catalog search now supports `country:` by imported origin-country name or two-letter code, including boolean and inherited alternatives such as `country:norway OR sweden`, exact values, `NOT`, and leading `-` exclusions.

- Album cards and detail show only their available US, UK, and Norway chart ranks. Track rows and the Track inspector show only the available Billboard Hot 100, Official UK, VG Lista, Ti i Skuddet, and Norsktoppen abbreviations, such as `HOT:#37`; missing charts take no space.
- Aurora reads Music Library's materialized rank columns directly, preserving its one canonical rank per album or song instead of recalculating weekly chart history.

- Inbox album intake now retries a bounded number of times when Music Library reports that an apply-time plan became stale. Every retry rebuilds the plan and verifies that the reviewed albums, actions, and destinations are still identical before applying it.

- Album Auto-Tagger gives Genre the same wide field length as Album. Disc total and Disc # override now use compact neighboring inputs on the top metadata row.

- Opening an album immediately uses cached Last.fm evidence, then fills missing album tracks through `track.getInfo` in the background. Aurora ranks positive listener counts, breaks ties by global play count, and marks the top three with 🔥 without writing to Music Library's catalog.

- Listening Report shows small Last.fm portraits for top artists and local album covers for top tracks. The Artists page uses the same portrait component by default and retains its initials fallback when Last.fm has no usable image.
- Metadata Settings accepts a Last.fm API key and shared secret. Aurora keeps both in the operating-system credential vault, uses only the key for unsigned artist lookups, proxies bounded Last.fm images through a local protocol, and caches resized WebP portraits without exposing credentials to React.

- Inbox `Ctrl+R` now coordinates selected sibling discs as one filesystem transaction. `CD1`, `CD2`, and a partially renamed canonical child are flattened into `Album Artist - Album (Year)` with `1-01`, `2-01`, and later disc prefixes, cover files are preserved, empty disc folders are removed, and any failure rolls the staged moves back.

- Global rating and Love shortcuts now project the chosen state into Aurora immediately, then persist MP3 and catalog work through an ordered background queue. Global playback shortcuts deliver their native snapshot directly to the player UI, and the next track is prepared asynchronously so background synchronization cannot leave stale player chrome or impose avoidable decoder startup delay.

- Inbox **Rename from tags** and `Ctrl+R` now rename every selected album, aggregate the renamed track and folder counts, and identify any album that could not be renamed while continuing the remaining selection.

- Inbox destination previews discard only Aurora-owned `.tmp.mp3` tag-staging copies that are at least five minutes old before Music Library scans the selected folder. A recent staging file blocks preview until the edit finishes; recovery backups and ordinary MP3s are preserved.
- Inbox albums cannot become ready for Add to Library until Year is valid, the folder is `Album Artist - Album (Year)`, and track filenames match the tag-derived naming rule. **Rename from tags** fixes the organization and the next scan unlocks intake.
- A same-named destination is reviewed as a replacement only when Album Artist, Album, and Year match. Aurora displays track/rating/Love comparison counts and requires explicit confirmation; Music Library keeps the stable album identity and retains the verified old release in a hidden recovery folder.
- Album detail includes **Move to Inbox**. The destination must be one of Aurora's monitored Inbox folders; Music Library copies and verifies it first, commits the catalog removal through its snapshot importer, and removes the old library folder only after commit.

- The Inbox Tags editor combines tracks from every selected album, shows the complete MP3 and album counts, and saves the shared field changes safely as one native batch per album folder.

- Inbox album rows support plain-click replacement, Ctrl-click toggling, Shift-click ranges, and Ctrl+Shift additive ranges without selecting webpage text. The active album remains clearly marked for the inspector, while selection-wide actions apply to every selected album.

- Genre fields in the vertical Tags editor and Album Auto-Tagger suggest the catalog's existing canonical genres as you type while still allowing a new free-form value.

- Clicking an already-open album cover in Albums closes its track detail, so the cover acts as a direct open/close toggle.

- Tracks, Albums, and Artists automatically load the next bounded 50-item page near the bottom of their result scroller; there is no separate load-more button.
- Background catalog refreshes retain the continuation cursor for every already-loaded page, preventing an earlier alphabetical page from being appended after an open album detail.

- The Tags inspector scrolls vertically only; long values remain contained and horizontally navigable inside their own text inputs without moving the entire sidebar.
- Every Tags editor grid track, including Reset and Save, is capped to the card's available width.

- Long Tags text inputs keep their own horizontal viewport, so arrow-key caret movement and mouse drag-selection reveal the full value without moving the sidebar or hiding its checkboxes.
- Tags Reset and Save actions stay stacked at every application width, keeping the complete Save control reachable inside the narrow inspector.

- Tauri 2, Rust, React, TypeScript, and Vite Windows application.
- Selecting another **Finish what you love** album no longer redirects an open track Tags editor to the album batch. The Tags sidebar stays on the current song until **Play unrated tracks** starts the newly selected album queue.
- History discovers sanitized Tonehavn peer journals from `%APPDATA%\com.local.musiclibrary\tonehavn-history`, validates and atomically backs them up to OneDrive's `_musicbackup\tonehavn-history` directory, and prefers the live local copy over its backup. Registered plays appear as **Tonehavn local** or **Tonehavn iOS** in the existing device dropdown and roll into **All devices** Listening report totals.
- Ratings **Play unrated tracks** now replaces the Tags inspector with the playing unrated track even when an album selection remains stored from the Albums page. Explorer selections still control Tags while their own pages are visible.
- Long Tags values once again autoscroll while they are selected with a left-mouse drag, without allowing the editor to grow beyond the right sidebar. At narrow window widths, Reset and Save stack so their full labels remain visible.
- **Finish what you love** now advances the selected track with the unrated playback queue, keeping the Tags inspector on the song that is actually playing while preserving deliberate album or unrelated track selections.
- Exact **Finish what you love** filters with zero live matches now say so directly and suggest another count or a later Refresh, while continuing to exclude completed ratings and confirmed-missing MP3s.
- Listening Report resolves every distinct catalog track in safe bounded batches, so reports with more than 200 plays retain their complete Year-based decade distribution.
- Listening Rhythm uses a compact 24-hour activity ribbon, and Music by Decade always uses Aurora's **Year** field rather than **Release Year**.
- CI enforces warning-free Rust with Clippy; the Listening Report history ordering uses the preferred keyed descending sort.
- History now opens with a dedicated **Listening report** page for 7, 30, or 90 days and all time. It aggregates every matching session across all available device-history databases—not the 50 visible timeline rows—and reports period comparisons, daily activity, top artists (ranked by each track's Artist, not Album Artist)/albums/tracks, listening hour, a personal listening fingerprint, release decades, discovery, and quick facts. The original searchable timeline remains available as the adjacent **History** page.
- Listening report keeps each displayed report's data and chart axes together while a new period or device loads. Completed results and Report/History tab changes use short content transitions. The report module continues to load through Suspense; database requests retain cancellation guards and explicit loading/error states. Failed refreshes keep the previous report visible and offer retry.
- A dedicated [search guide](docs/search.md) covers every search surface, field, operator, range, exclusion, exact match, shortcut, limitation, and practical query recipe.
- Library search waits for a two-second pause after typing before filtering, so complete expressions such as `aartist:dolly parton` run once instead of repeatedly filtering partial input. Clearing search remains immediate.
- Music Library folder retries run in their own single-flight loop, continue while Aurora is unfocused, and select the most recently edited folder first. Pending-tag reconciliation remains focus-aware but can no longer starve a newly rated album's companion import.
- Opened albums show every track in the library's natural page scroll instead of trapping the first rows in a second scrollbar. Their compact table replaces the repeated Year column with track number and constrains the delete action so title and per-track Artist use the remaining width.
- Background Music Library imports refresh metadata without replacing the visible Library list: the active view, loaded row order, open album, selected track, and scroll position stay in place while newly discovered items join the loaded results.
- The finite PCM ordering test now waits for its background producer to finish filling before consuming faster than real-time, eliminating a Windows CI race that caused three consecutive otherwise-clean releases to fail verification.
- Top-bar sync, intake, and catalog status messages now use a dedicated line beneath search instead of competing with the search field beside **Add music**.
- **Finish what you love** now has one **Partially rated** shelf for every incomplete album with at least one rating. Filter it to any exact positive number of tracks left, with quick choices for 1, 2, and 3 plus a custom value such as 7.
- Library track rows, album cards, and opened-album track rows follow Windows selection conventions: plain click replaces, Ctrl-click toggles, and Shift-click selects a contiguous range without browser-style text highlighting. Multi-track and multi-album selections flow into the Tags sidebar for verified batch editing of up to 500 MP3 files.
- Album Auto-Tagger replaces Discogs track positions outside the release's track total with their sequential release-order number, so hidden-track positions such as `41` on a 13-track CD become track 13.
- Album Auto-Tagger preserves MusicBrainz artist-credit join phrases such as `featuring`, `&`, and commas when applying Artist metadata and building renamed track filenames.
- The Tags editor cannot horizontally scroll or grow beyond the right sidebar; long values retain native scrolling inside their fixed-width inputs.
- Album Auto-Tagger places Genre in a wide metadata slot matching Album, while Disc total and Disc # override use compact neighboring inputs on the top row with matching visual and keyboard order.
- The **Finish what you love** Refresh button now reacts immediately, spins while its overview and active shelf reload, and prevents duplicate refresh requests until the cycle finishes.
- The Album Auto-Tagger grows up to 1100 px tall when the window allows it, giving release matches and track comparisons more visible room without sacrificing the viewport margin or fixed action footer.
- All-folders Inbox intake re-previews each monitored root immediately before its apply, preventing an earlier folder's catalog update from making the next Music Library plan stale. Aurora compares that fresh plan with the reviewed album and destination list and stops for a new review if the source contents actually changed.
- Ratings completion details reflow the selected album above its tracks at a wider content-pane threshold, so Maximum (+8 px) text remains readable with the right inspector open in smaller windows.
- Every monitored Inbox folder now has an **Add to Library** action, as does **All folders**. A single reviewed dialog can assign General, Scores, or Synthwave independently to each non-empty monitored folder, refuses scopes containing albums with unresolved readiness issues, previews exact destinations, and then delegates moving, embedded-cover archiving, catalog updates, and added-date recording to the existing Music Library bridge.
- Inbox's selected-album inspector now has Album and Tags tabs. The Tags tab reuses Aurora's vertical field-selecting editor for one selected track or a multi-track/whole-album batch, while keeping writes in Inbox's verified, rollback-safe MP3 pipeline and outside the Music Library catalog.
- The Album Auto-Tagger keeps its Rename after tagging, Cancel, and Apply & rename footer visible while release and track results scroll within the available dialog height.
- Whole-album Tags saves immediately project the verified Album, Album Artist, Year, Release Year, Genre, and Publisher values into both the Album card and Album Detail. Partial or mixed track results never overwrite an album summary by guesswork.
- Album covers use five compact text lines: title, artist, `Year — Genre — Publisher`, `track count — album length`, and Album Rating/Score. Album Detail presents Genre and Publisher together with explicit unknown-value fallbacks.
- While an album is open, its card and Album Detail derive a rolling Album Rating and Album Score immediately from the complete track list already on screen. Partial results remain view-local and provisional; global album-rating filters and charts continue to use Music Library-compatible effective ratings.
- A dedicated **Inbox** between Universe and Observatory. Up to ten device-local folders are scanned every 15 seconds and whenever Aurora regains focus; folders containing MP3s become staged albums without entering the Music Library catalog.
- Inbox album rows and the selected-album inspector show the first usable embedded front cover found in track order, serve bounded WebP thumbnails through the local cover protocol, and fall back to the existing disc mark when the album has no usable embedded image.
- Inbox readiness reports missing or inconsistent album identity, track titles, track/disc numbering, genre, publisher context, and embedded front art before promotion. Every MP3 must contain exactly one valid front cover with image bytes matching the rest of the album. The inspector reports embedded coverage and can propagate the displayed cover across every track or let the user choose a JPG, PNG, GIF, BMP, or WebP when no embedded source exists.
- `Ctrl+T` (or `Ctrl+Shift+T`) opens a dense Album Auto-Tagger that searches concrete MusicBrainz and Discogs releases, compares their track lists, allows per-field inclusion and manual Genre/title correction, and applies one verified album batch. With several albums selected (such as CD1 and CD2) they are tagged together as one release, ordered by disc. Background Inbox rescans preserve the open tagger's selected release and comparison state.
- Auto-Tagger renaming is enabled by default for a full album, and `Ctrl+R` applies the same rename rules to manually tagged Inbox albums. Album folders become `Album Artist - Album (Year)`; tracks become `Disc-01 - Artist - Title.mp3` when a disc tag exists or `01 - Artist - Title.mp3` when it does not. Inbox track checkboxes can scope Auto-Tagger to one CD at a time, with Disc # and total overrides for separate CD1/CD2 releases. Windows-invalid characters and collisions are handled safely, and Discogs vinyl positions such as A1/A2/B1 are normalized to continuous 01/02/03 numbering.
- MusicBrainz requests use Aurora's identifying User-Agent and a process-wide one-request-per-second gate. Discogs accepts either a personal access token or a consumer key plus secret stored only in the operating-system credential vault; saved values are never returned to React or written to Aurora JSON/SQLite state. Debug builds may read `DISCOGS` and `DISCOGS_SECRET` (or `DISCOGS_TOKEN`) from the ignored `.env.local` for local endpoint testing.
- Inbox tag and artwork writes stay outside the catalog workflow: Rust canonicalizes every selected album path, stages same-folder MP3 copies, verifies parsed tags or the exact front-cover digest plus preserved non-cover frames and post-ID3 audio SHA-256, creates safety backups, installs atomically, and restores earlier tracks if a later write fails.
- Album-level **Move to library** and folder-level **Add to Library** reuse Add Music's exact preview/apply bridge and its General, Scores, and Synthwave roots. Music Library remains the sole filesystem mover, cover archiver, and catalog writer; Inbox albums disappear from staging only after that reviewed bridge operation completes.
- Ratings **Play unrated tracks** scopes pending-deletion reconciliation to the selected album instead of rescanning the million-track catalog for every pending Music Library target before playback.
- Rust's strict warning-as-error CI lint passes for the optimized album snapshot path without changing its deletion projection or runtime behavior.
- Album detail reads pending deletion state once, scopes missing-file verification to the selected album, and reuses that result for its rows, rating, Love, duration, and track counts. It never runs Ratings' global deletion scan or opens the state database once per track during an ordinary album open.
- Album detail reads Aurora's local pending-deletion queue before checking an MP3 path, so ordinary album opens avoid synchronous probes across sleeping, remote, or unavailable music drives while queued-and-missing deleted tracks remain hidden.
- Albums detail refreshes its selected track rows after a synchronized Tags save, so the displayed per-track Artist credit matches both the verified MP3 and the tag editor without collapsing the selected album.
- Universe's compact Listening Memory strip shows the last-heard song's exact per-track Artist credit, album title, and small cover image, with historical metadata retained when its live catalog track cannot be resolved.
- Ratings completion counts, **Finish what you love** shelves and details, rating-band totals, and **Play unrated tracks** queues exclude verified-missing MP3s covered by Aurora's durable Music Library synchronization queue. An album whose only unrated track was deleted becomes complete immediately instead of retaining an unplayable card.
- Inline rating, Love, and Release Year updates refresh only those tag fields in the native playback queue, so a later star click cannot restore stale Artist, title, album, or other metadata after a vertical Tags editor save.
- Album and Ratings album-detail track lists show the exact per-track Artist credit as a muted, MusicBee-style suffix beside the title. `DISPLAY ARTIST` overrides remain preferred, so Various Artists compilations identify every performer without sacrificing the compact album layout.
- Album detail supports standard click, Ctrl+click, and Shift+click track selection, a bulk **Delete selected** action, and an explicit permanent-deletion confirmation. Aurora re-resolves every bounded catalog identity before deleting only regular MP3 files, durably queues the exact affected files, and asks Music Library to rescan immediately so its catalog and Updates deletion count reflect the removed tracks. While a failed or locked bridge update remains queued, stale catalog reads cannot restore a verified-missing deleted row, and whole-album Tags safely excludes only that queued missing file.
- A top-bar **Add music** workflow for one already-tagged album folder or a parent containing many album folders. Choose General music, Movie / TV / game music, or Synthwave; preview every unchanged folder name and exact destination in a bounded, keyboard-scrollable plan before one explicit batch apply. Apply closes the modal and continues under a persistent top-bar status so browsing and playback remain available; the intake action stays disabled until completion, and a synchronous guard prevents duplicate requests. Music Library `0.144.5` then runs its cover-archive/embedded-art workflow only for the added albums, writing embedded front art to the configured `AlbumCovers` folder without a manual full-library Cover add.
- A dedicated **Tags** tab in the right inspector for album artwork, Album Artist, Artist, Album, Track Title, Genre, Publisher, Track Rating, Year, Release Year, track number/total, and disc number/total. Album artwork appears only for one complete album selection.
- Player stars, global rating/Love shortcuts, inline edits, inspector saves, and undo no longer queue behind slow Music Library bridge work. Background reconciliation reserves an older projection token before it starts and conditionally updates only the exact pending-overlay revision it inspected, so foreground changes appear promptly and always win stale-result races.
- The playbar and Track inspector prefer the selected track's Artist credit, and the Artist tab follows that credit instead of the album-level Album Artist. Track Publisher and Artist metadata remain available through library snapshots, restored queues, and specialized Genres, Publishers, Years, Ratings, and Charts playback routes.
- Track and album selection semantics model MusicBee's vertical editor: common values are shown once, differing values are labelled **Mixed**, and only checked or edited fields are written. A checked blank value is an explicit clear except for Album Artist, Album, and Track Title, which Music Library requires for safe catalog identity.
- Artist edits MusicBee's `DISPLAY ARTIST` override while preserving the underlying multi-value performer credits; Album Artist retains semicolon-separated multi-value `TPE2` credits.
- Album saves preflight every selected MP3 and its revision before the first write. Aurora then performs verified same-folder atomic writes, rolls back earlier completed files if a later file fails, and retains recovery evidence for ambiguous Windows replacement failures.
- Aurora invokes Music Library `0.144.2` or newer through a versioned, file-based local bridge. Music Library remains the sole filesystem mover and catalog writer; Aurora never opens the shared catalog for writes.
- After a verified inline, inspector, global-shortcut, or undo tag edit, Aurora durably queues the exact MP3 and returns the interaction result without waiting for Music Library. An independent background retry asks Music Library `0.144.2` to scan only that file for an ordinary rating, Love/Ban, or Release Year edit, then applies a guarded album-only transaction; broader identity or text edits and multiple pending files in one album retain the safe complete-folder/full-catalog fallback. Aurora first requires the companion's explicit legacy-`Default` POPM preservation capability, so an older helper leaves the durable update pending instead of rebuilding an album unsafely.
- Folder synchronization and Add Music intake share one bridge coordinator, so preview or apply waits behind active background work instead of racing Music Library's Windows workflow lock. Folder synchronization is token-protected: one invalid old folder cannot poison a new edit, an older receipt cannot erase a newer edit queued for the same folder, and neither a delayed edit response nor external-tag reconciliation can project over newer tag state. Pending overlays are reconciled per live track, so a targeted album import does not hide edits still awaiting synchronization in another album. The independent retry loop selects the oldest ready folder every five seconds even while Aurora is unfocused. Busy, locked, unavailable, timed-out, and companion-upgrade failures stay durably scheduled until they succeed; only permanent folder validation failures pause after three attempts, and a later MP3 edit reopens them. Startup backfills any live tag-overlay folder missing from the durable queue, and a whole-folder validation failure still gets a guarded exact-file attempt for each verified overlay MP3. The Ratings completion shelf deliberately waits for its explicit Refresh action.
- The top-bar Add Music flow still assumes already-prepared folders. Identification and metadata preparation now live deliberately in Inbox; Aurora does not perform audio-fingerprint matching.
- Native folder selection, strict bridge/category/receipt validation, bounded helper timeouts, and clear update guidance when the installed Music Library does not yet support album intake. Source paths are passed in private request files rather than command-line arguments, and post-edit bridge work never blocks the rating or tag interaction that queued it.
- Truthful batch completion distinguishes fully moved albums from verified catalog copies whose source cleanup needs attention. A successful import triggers Aurora's existing revision check, stable queue rebind, and bounded view refresh immediately.
- A lightweight completed-import revision check every five seconds and whenever Aurora regains focus remains as a fallback. Its opaque completion-order token changes even when imports finish out of ID order. Successful edit and recovery receipts request the same guarded catalog refresh immediately. Queue rebinding and the base view each use one consistent SQLite read snapshot, and Aurora refreshes only after their reported revisions match the detected completed import. Stable normalized path keys keep replaced catalog row IDs from becoming playback identity.
- Catalog refreshes preserve the playing source, current track, and preloaded successor when stable queue order is unchanged. Removed queue entries are dropped; a removed current track stops safely and selects the next surviving entry in a paused state.
- Import-time rating/tag completions update only tag fields on the freshly rebound queue row, selected tracks follow their stable file key, and an unsaved inspector draft remains mounted across transient catalog-ID changes.
- Device-local Windows output selection using stable endpoint IDs, with automatic continuation on the Windows default when the preferred device is missing, cannot open, or disconnects.
- A two-entry, signature-checked encoded-MP3 read-ahead cache loads ordinary current and prepared-next tracks sequentially before the real-time callback can request them. Files above the 96 MiB admission cap or allocation failures retain a 1 MiB buffered-file fallback.
- ReplayGain Off, Track, and Album modes based on MusicBee-compatible `REPLAYGAIN_*` ID3 text frames. Album mode falls back to Track tags, positive gain is capped by the tagged peak, and MP3 files are never modified.
- One stable shared Windows output stream at the endpoint format, with CPAL real-time callback scheduling and a stability-focused 4,096-frame device buffer. Dedicated producer threads decode, apply ReplayGain, and run Rodio's balanced Rubato sinc/FFT resampler into per-track lock-free PCM rings holding at most three seconds; playback pre-fills up to 500 ms and reports observed starvation, device underruns, or denied real-time scheduling in the player output readout.
- Gapless-capable queue transitions: Aurora opens and appends the next resolved MP3 to the same native player during the final 15 seconds, so audio handoff does not wait for React polling. Missing, invalid, or unknown-duration files retain the safe ordinary transition.
- An Audio Settings tab beside Global Shortcuts, atomic per-computer persistence in `%APPDATA%\com.soundtrackgeek.aurora\aurora-audio.json`, and a compact player readout for the active output and applied gain.
- A Windows media session for physical Play/Pause, Stop, Previous, and Next keyboard buttons, with native now-playing metadata and Windows arbitration between active players. This is independent of audio shared/exclusive mode.
- Windows global shortcuts for play/pause, next, whole-star ratings 0–5, and Love. The rating defaults use `Ctrl+Alt+Numpad0` through `Ctrl+Alt+Numpad5` so number-row AltGr characters remain available; playback, next, and Love remain `Ctrl+Alt+P`, `Ctrl+Alt+N`, and `Ctrl+Alt+L`.
- A native Settings editor that captures replacement key combinations, rejects duplicates and modifierless keys, restores defaults, and enables or disables the complete shortcut set.
- A Display Settings tab with global Compact through Maximum text presets, readable minimum sizes, and Compact through Extra Large library-cover presets.
- Independent text and cover overrides for Universe, every Library destination, Observatory, Charts, and History. Views inherit the global choices until explicitly overridden; Charts starts at the larger text preset, and cover controls are disabled where a view has no adjustable artwork.
- Device-local display preferences in versioned browser storage, restored before Aurora renders and kept outside MP3s, the read-only catalog, and shared OneDrive state.
- Shortcut actions always resolve Aurora's now-playing track from the Rust playback runtime. Explore selection never becomes the rating or Love target, and tag shortcuts return after the same verified MP3 plus optimistic Aurora-state update as the player while catalog synchronization continues in the background.
- Device-local shortcut persistence in `%APPDATA%\com.soundtrackgeek.aurora\aurora-shortcuts.json`; these Windows bindings are intentionally excluded from Laptop Mode and OneDrive state synchronization.
- Aurora unregisters all active shortcuts during both window close and application exit. Another running app must still retry or restart if its own registration previously failed while Aurora owned the same binding.
- A persistent left-sidebar cycle with expanded, icon-only, and fully collapsed modes, plus an independently collapsible right inspector. Layout choices stay local to each computer and restore before the first rendered frame.
- A separate device-local **last view** snapshot restores the active destination, explorer mode, exact search and filter expression, sort direction, right-inspector section, and selected album context after quitting and reopening Aurora. Invalid or obsolete snapshots fall back safely to Universe.
- A collapsible Library tree containing Songs, Albums, Artists, Publishers, Genres, Years, Ratings, and Tags. Opening a closed Library enters Songs by default; Library and Playlists disclosure choices persist per computer.
- A dedicated Publisher Signal Timeline with bounded case-insensitive catalog rollups, Release activity, Original-year activity, and Catalog share lenses, publisher search, selected-publisher metrics, decade highlights, publisher playback, and exact handoff into a publisher-filtered Albums collection. Every signal uses its activity years on the same responsive axis, including the final 2026 interval.
- Publisher metadata in Songs, Albums, Genre, Years, Ratings, Publishers, and the right-side track or album inspector. Album-level views read `albums.publisher`; track views retain `tracks.publisher` without schema mutation.
- Offline-safe publisher identity slots use distinctive deterministic Aurora monograms. A selected publisher can use a bounded device-local PNG, JPEG, or WebP override and return to its generated monogram at any time; optional future enrichment retains the documented MusicBrainz → Wikidata → Wikimedia Commons provenance and licensing route.
- Compact Library and pinned-playlist flyouts in icon-only mode, with active nested destinations still visible on the parent Library icon.
- A paired-clock Years explorer that preserves Music Library's distinct Original Year and Release Year fields, with clickable album-level histograms and aggregated edition flows between them.
- Release, Original, and Two Clocks modes; exact missing-year lenses; previous/next year movement; and bounded edition shelves grouped by the counterpart decade.
- A dedicated Album inspector for selected editions, exact Original/Release Year handoff into Songs, and bounded year or album playback without exposing file paths to React.
- Lazy, stale-safe Years queries: overview payloads contain roughly one row per year, year details return at most 100 representative albums, and playback returns at most 100 tracks.
- A dedicated Ratings Studio with separate track and effective-album constellations, clickable whole- and half-star bands, an exact 5 Star Collection, and tall real-cover pyramids with a silver-to-magenta constellation palette.
- Selected albums in Ratings completion details include a **Go to Album** action that opens Albums with that exact album selected, even when it is outside the first album page.
- Almost Complete, Partially Rated, and Unrated Album lanes with mutually exclusive catalog counts, at most 14 album candidates per request, bounded track details, and Play Unrated Tracks.
- Ratings completion details respond to the available content-pane width, keeping the cover and album metadata together above the track list while placing Play Unrated Tracks beneath large cover art.
- Music Library-compatible effective album ratings: explicit MusicBee Album Rating wins; otherwise a rounded normalized track mean becomes valid only after every track is rated. Partial means are labelled provisional and never enter album-rating counts.
- Music Library's exact unbounded Album Score formula, kept numeric rather than converted to stars. Fully track-rated albums show the current score in Ratings and ordinary Album detail; future Charts can rank by the same value without changing its meaning.
- A dedicated Charts page above History with Singles and Albums modes, direct weekly drill-down, named period presets, editable custom week ranges, and one-click full-year charts.
- Charts keeps the previous titled result visible while a new period, source, or filter loads, then transitions to the completed chart. Source comparisons update independently; rapid navigation ignores superseded responses, and catalog refreshes preserve selection and inspector mode. Existing rows continue to refer to their displayed chart while an update is pending.
- Historical Official UK, VG Lista, Ti i Skuddet, and Norsktoppen weekly charts plus the catalog's annual Billboard singles and album charts. Unsupported source/type combinations are never presented as data.
- Calculated period charts rank by number of #1 finishes, then #2 finishes, then each lower position in order; chart points and appearances provide deterministic final tie-breaks.
- A first-class Aurora Album Score chart and year shelf reuse Music Library's exact numeric formula without converting it to stars, use `Year` by default, and can switch explicitly to `Release Year`.
- Library-matched chart entries expose real cover art, rating, Love, movement, peak, source history, direct playback, chart-queue playback, and handoff into the ordinary library inspector. Requests and playback queues remain capped at 100 items.
- Instant Ratings Studio star and Love controls reuse the verified MP3 transaction and Aurora overlay while keeping the visible completion candidates stable. The explicit Refresh action reloads the Ratings overview and completion shelf when the rating pass is finished; switching completion lanes still avoids rerunning the full overview.
- Persistent icon-only device mode: a monitor identifies Desktop Mode, a laptop identifies Laptop Mode, and each computer remembers its own choice in `aurora-device.json` outside the shared state database.
- Exact runtime-only drive translation from `D:\MUSIC`, `G:\_BACKUP\SCORES`, and `H:\Synthwave` to `Y:\MUSIC`, `V:\_BACKUP\SCORES`, and `U:\Synthwave`; the catalog and stable track identities remain unchanged.
- Verified SQLite state snapshots at `%USERPROFILE%\OneDrive\_musicbackup\aurora-state.sqlite3`, published at most once per minute and once more on clean shutdown.
- Per-device listening journals in local `aurora-history.sqlite3` databases, mirrored as separately named, validated OneDrive snapshots so Desktop and Laptop sessions can be combined without creating shared-state conflicts.
- A configurable 1–3600 second played threshold, defaulting to 30 seconds. Only observed forward playback counts; seeking does not inflate listening time, a shorter track counts when it naturally finishes, and active listening is checkpointed in 30-second buckets rather than every 10 seconds.
- A bounded History timeline with outcome, device, date, and text filters; registered-play, listening-time, unique-track, skip, and most-played summaries; and direct replay/inspection actions.
- Personal registered plays, listening time, and last-listened time in the selected-track inspector, kept distinct from imported Last.fm popularity.
- First-run laptop recovery copies a valid OneDrive snapshot into Aurora app data before SQLite opens. Newer clean snapshots are also applied only before open, with a retained local safety copy.
- Sync lineage, generations, and logical revisions detect two-computer divergence. Aurora reports a conflict and preserves both files instead of using unsafe newest-file-wins behavior. Album-addition records are the narrow exception: Aurora safely merges the newer per-album record from the shared snapshot so **Added · newest** remains consistent without resolving or overwriting unrelated conflicting state.
- Equivalent OneDrive branches reconcile automatically when only transient catalog IDs, playback position, import-run markers, or retry timestamps differ. Stable queue identity and user-authored tag, journal, playback-setting, and curation differences still block automatic replacement.
- Strictly read-only access to `%APPDATA%\com.local.musiclibrary\music-library.sqlite3`.
- A dedicated Genre Atlas over all canonical catalog genres, with search and sorts for scale, rating, Love, recent listening, unexplored worlds, and name.
- Bounded genre details with representative album covers, `Year` decades, personal listening memory, top albums and artists, shared-artist connections, and editable track highlights.
- Genre Radio, Shuffle, Loved, Highest Rated, Rediscover, and Unrated Expedition actions that load at most 100 tracks per batch, auto-refill below 20 remaining tracks, and never exceed the 200-track queue.
- Bounded startup payload: summary, eight high-volume artists, and 50 five-star tracks.
- Keyset-paged Tracks, Albums, and Artists views that request 50 rows at a time and never hold a million-row result in the WebView.
- The top search reports the exact filtered Songs, Albums, or Artists total even when only the current 50-row page is loaded.
- Songs, Albums, and Artists keep a compact Sort and Reset row while catalog filtering happens through the persistent top search. Songs and Albums can sort by when they were added. Successful Add Music batches record a durable, synchronized album-added timestamp; older albums fall back to the newest catalog track's insertion order. The active sort remains an enabled menu choice, so re-selecting it always reverses newest/oldest or A–Z/Z–A direction even after moving across other choices. Existing collection handoffs can still apply exact rating, Love, year, genre, and artist scopes, and Reset clears them.
- Field-aware search supports `artist:` (Display Artist), `aartist:` (Album Artist display), `album:`, `genre:`, `year:` (Year), `ryear:` (Release Year), `publisher:`, `country:` (Album Artist origin), `title:`, album-wide `cr:` completeness, and `love:` filters. In Albums and Artists, `love:` counts an album's loved tracks (`love:2..` finds albums with at least two); in Songs it checks each track's own heart, so `love:1` lists only loved songs and `love:0` only the rest. `single:` works the same way for official singles from Music Library's MusicBrainz data (`single:1`, `single:2..5`, `single:..3`; `singles:` is an alias). Every field also accepts `=` as an equivalent separator. Country accepts imported names or two-letter codes. Numeric fields accept inclusive closed or open ranges such as `year:1985..1987`, `cr:50..80`, `cr:..85`, and `love:1..3`; a single `cr:` value is exact (`cr:100` means 100% rated; use `cr:..85` or `cr:0..85` for 0–85%), while `love:1` and `love:0` retain their established shorthand meanings. Commas or uppercase `AND` combine groups; uppercase `OR` adds alternatives and inherits the preceding field; `NOT` or a leading `-` excludes a group. A complete quoted value is exact, while unquoted text remains prefix-based. `genre:scores` expands to the Music Library film, TV, animation, anime, and game-score genres.
- Validated sorts for newest, title, artist, album, year, release year, rating, and artist track count; opaque cursors cannot be reused with a different sort.
- Clickable artist planets open an exact artist focus in Songs, while artist results open the artist's Albums by default; both retain an exact artist scope that can be switched between Songs and Albums.
- A functional Constellations artist inspector opened from universe planets, Artist results, the selected track, or the Observatory review queue.
- A bounded, searchable Observatory for candidate-bearing artists, with Needs review, Conflicts, Unconfirmed, Aurora decisions, and All candidates filters.
- Explicit artist candidate confirmation, ignore, and clear actions. Aurora decisions are durable, undoable, and take presentation precedence without hiding disagreements in the imported sources.
- Local release-group curation for linking a visible MusicBrainz group to an album from the same artist, marking it not in scope, ignoring it, or clearing the decision.
- Lazy local MusicBrainz identity resolution with verified, unconfirmed, conflict, ignored, and unmatched states; verified external overlay links and explicit Aurora confirmations are labeled with their exact provenance.
- MBID-gated artist type, active dates, area, birthplace, and origin-country context from the existing catalog import.
- Source-precedence release-group discographies capped at 100 rows: curated overlay first for verified identities, catalog mirror fallback, then the broad cache without mixing stale and refreshed sources.
- Visible local provenance and source availability for the catalog, curated overlay, and broad cache; missing optional databases never block normal library browsing.
- Explicit overlay export creates a new, complete Music Library-compatible SQLite snapshot in Aurora's app-data `exports` folder. Aurora never mutates the live shared overlay; publishing the exported file remains a deliberate user step.
- Album cover grids with a MusicBee-style inline track panel directly beneath the selected cover row. Clicking the same cover or the close control collapses the panel without replacing the grid or losing the browsing position.
- Album cards show the catalog Album Rating and numeric Album Score, with surviving-track calculations replacing stale metrics while ratings or verified deletions are pending. Expanded details also recalculate from the complete track list, with half-star visuals. The currently playing track has its own animated left signal, independent from the selected row used for inspection or editing.
- Bounded album track details retain playback activation, keyboard row navigation, inline tag controls, and a right inspector whose Album, Track, and Artist tabs stay scoped to the selected album.
- A vertical multi-file inspector tag editor plus existing inline half-star rating and Love/Neutral/Ban controls, with read-only duration and optional Last.fm popularity in the Track view.
- Direct Explore-row rating and Love controls: click either half of a star for an exact 0.5 step or click the heart to toggle Love, and Aurora saves to the MP3 immediately with per-row verification feedback.
- Native MP3 playback with play/pause, seek, previous/next, volume, shuffle, and repeat-one/repeat-all controls.
- A real MP3-derived, purple-to-cyan waveform timeline. Native builds decode every audio frame into a 640-peak whole-song overview, cache it in device-local `aurora-waveforms.sqlite3`, and never accept an arbitrary WebView path. The continuous envelope distinguishes played from upcoming audio and remains directly seekable. Cache misses use one cancellable sequential decode slot, so rapid skips do not multiply competing analysis jobs; older 320-peak sparse cache entries are discarded automatically.
- Race-safe seeking and a local player clock: the exact released range value is committed, older overlapping seek responses cannot replace newer state, and the progress line continues at 250 ms cadence between two-second native snapshots.
- Bottom-player half-star rating (including clear-to-unrated) and Love controls that reuse Aurora's verified instant MP3 tag-write and optimistic state-overlay workflow.
- A clickable end-time readout that toggles between total duration and a live negative remaining-time display.
- A bounded 200-track queue with play-now, reorder, remove, and clear actions.
- Durable queue, current track, position, volume, shuffle, and repeat state in Aurora's own SQLite database.
- Stable queue identity based on the normalized MP3 path, verified alongside every transient track ID so queue items survive Music Library catalog imports without being retargeted.
- Transactional same-folder MP3 writes using standard ID3 text/position frames, MusicBee's exact POPM byte map, legacy whole-star `Default` POPM fallback, `LOVE RATING`, Release Time, and existing `DISPLAY ARTIST` conventions. A rating edit replaces either recognized owner with one canonical `MusicBee` frame while preserving unrelated POPM owners.
- Conflict detection, post-write tag/audio verification, Windows atomic replacement, and crash recovery. Original backups remain available while a single-file or album operation is in progress, then are deleted after the complete operation verifies; ambiguous or failed recovery files remain untouched for manual recovery.
- Aurora-owned tag overlays update rating, Love, and Release Year immediately while the verified save asks Music Library to reimport the existing album folder. The normal catalog-revision watcher then refreshes every affected view.
- Focus-time reconciliation remains as a recovery path for pending overlays: it reads only bounded pending MP3s, treats their tags as authoritative, clears caught-up overlays, and rotates unavailable files so they cannot starve later work.
- Half-star track reconciliation reads Music Library's raw rating when its older normalized field is null; removed-track overlays are excluded from library totals.
- Album covers served through a narrow Rust protocol that resolves exact album IDs, contains canonical paths to the configured archive, rejects oversized sources, and caches 64–512 px WebP thumbnails.
- Packaged-app update checks at startup and every 60 seconds, with an Aurora-styled install prompt.
- Windows NSIS release workflow with mandatory Tauri updater signatures.

The MP3 is authoritative for Aurora tag edits. Aurora never writes the shared Music Library SQLite database; the companion performs a guarded existing-folder reimport after verified saves, while Aurora's private overlay covers the short interval before the catalog catches up. Aurora's MusicBrainz decisions are stored in Aurora's app-owned database, but they are independent of MP3 tags and the imported catalog. Listening events deliberately use a separate per-device database instead of the single shared state snapshot. All OneDrive copies are consistent SQLite snapshots rather than copies of live WAL-backed files. See [docs/audio-output-contract.md](docs/audio-output-contract.md), [docs/charts-contract.md](docs/charts-contract.md), [docs/genre-atlas-contract.md](docs/genre-atlas-contract.md), [docs/global-shortcuts-contract.md](docs/global-shortcuts-contract.md), [docs/inbox-contract.md](docs/inbox-contract.md), [docs/listening-history-contract.md](docs/listening-history-contract.md), [docs/laptop-mode-contract.md](docs/laptop-mode-contract.md), [docs/publisher-logos.md](docs/publisher-logos.md), [docs/ratings-studio-contract.md](docs/ratings-studio-contract.md), [docs/sidebar-navigation-contract.md](docs/sidebar-navigation-contract.md), [docs/tag-editing-contract.md](docs/tag-editing-contract.md), [docs/musicbee-tags.md](docs/musicbee-tags.md), [docs/playback-contract.md](docs/playback-contract.md), and [docs/years-explorer-contract.md](docs/years-explorer-contract.md).

## Data model

The primary catalog currently contains 1,096,288 MP3 tracks, 72,012 albums, and approximately 20,000 album artists across 687 canonical genres. Of those albums, 12,434 have an effective album rating, 678 need only 1–3 more track ratings, 5,723 are partially rated, and 59,578 are unrated. The live full Ratings overview, including overlay-aware album recalculation and bounded shelves, measured about 1.7 seconds; completion-lane changes reuse that overview. Aurora opens the active WAL-backed database with SQLite read-only flags and `query_only`; it does not use immutable mode and does not write ratings back into this imported catalog. Common bounded explorer paths remain approximately 26–84 ms including SQLite process startup. Global title A–Z is the known slower path at approximately 120 ms because the shared catalog has no title-only index.

The broad MusicBrainz cache and curated overlay are deferred from startup and opened independently only when the Artist inspector or Observatory requests context. The audited cache contains 20,208 artist-name rows and 483,675 release groups; the curated overlay contains 493 verified artist links and 9,658 release groups. Cache-only identities remain unconfirmed because 44 audited exact-name candidates conflict with verified links and many MBIDs are shared by multiple names. Observatory pages are capped at 100 rows and intentionally cover candidate-bearing artists already present in the imported MusicBrainz artist-info table; they are not a claim to enumerate all 20,392 catalog artists. See [docs/database-contract.md](docs/database-contract.md) for verified responsibilities, limits, and authority rules.

The album-cover archive at `C:\_code\music_backup_v5\AlbumCovers` contains 76,329 images and maps to current albums through `album_covers.album_id` with 98.09% coverage. Rust now resolves and decodes those images outside the WebView; missing or invalid art falls back to Aurora's generated artwork.

## Requirements

- Windows 11 with WebView2
- Node.js 22+
- Rust stable with the MSVC target and Windows C++ build tools
- The music catalog at the default `%APPDATA%` path above
- Music Library `0.144.2` or newer installed at `%LOCALAPPDATA%\Music Library\music-library.exe` for album intake and background post-edit catalog synchronization
- The referenced MP3 files and album-cover archive mounted at their cataloged paths for playback and real artwork
- For Laptop Mode, the equivalent library roots mounted at `Y:\MUSIC`, `V:\_BACKUP\SCORES`, and `U:\Synthwave`
- A locally available `%USERPROFILE%\OneDrive\_musicbackup` directory for Aurora state and per-device history mirroring; catalog browsing and local history still work and report a sync warning when it is unavailable
- Optional local MusicBrainz sources under `%USERPROFILE%\OneDrive\_musicbackup` for Constellations enrichment; Aurora remains usable when either source is missing

## Develop and verify

```powershell
npm ci
npm run check:version
npm run lint
npm test
npm run build
python -m unittest discover -s scripts -p test_catalog_sync.py
cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
npm run tauri -- dev
```

Browser development uses clearly labelled preview records and serves matching read-only artwork directly from the configured local cover archive. Prefer the Browser plugin for UI testing and visual inspection; reserve Computer Use for native-only behavior that Browser cannot exercise. Only the Tauri runtime exercises the real SQLite and verified MP3-write boundaries.

Build a local NSIS installer with:

```powershell
npm run tauri -- build
```

## Releases and in-app updates

Every successful push to `master` that changes the version runs the verification gate on Windows while it builds and signs the Windows NSIS setup executable in parallel. The build job also lists the finished installer with 7-Zip and fails if `aurora.exe` or `aurora-mcp.exe` is missing (`scripts/check-installer-programs.mjs`). Only when both jobs pass does it create the matching SemVer tag and GitHub Release, and upload `latest.json`. The Rust caches leave out rust-cache's environment hash, so a runner image that ships a newer preinstalled Rust does not force a full rebuild; the pinned `rust-toolchain.toml` is still part of each key. The workflow can also be started manually to retry publication of the current version.

Before pushing a new version:

1. Update every manifest, lockfile, and user-facing version label to the same version, including the "Current version" line at the top of this file.
2. Move the relevant changelog notes from `Unreleased` into a dated version section.
3. Run `npm run check:version` and the full verification commands above.
4. Commit and push to `master`. CI verifies and publishes the release autonomously; no manual tag or post-push monitoring is required.

The repository already has `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` Actions secrets. The local encrypted key material is under `%USERPROFILE%\.tauri`:

- `aurora-updater.key` — encrypted private updater key
- `aurora-updater.key.pub` — public updater key
- `aurora-updater-password.dpapi.xml` — passphrase protected for the current Windows account

Back up the private key and passphrase separately and securely. Losing either prevents installed Aurora copies from accepting future updates. This updater signature proves artifact integrity; it is separate from optional Windows Authenticode signing, so installers may still show an Unknown publisher/SmartScreen warning.

## Architecture brief

The behavioral scope, performance target, source-of-truth decisions, and next sections are captured in [docs/app-brief.md](docs/app-brief.md).

**Remove Album** is available in expanded album details beside **Move to Inbox**, and at the bottom of the Album inspector. The inspector works in every library Albums view, including Universe, Songs, Artists, and Tags. Removal moves the complete album folder to `D:\MUSIC_NOT_ALBUMS\`, outside `D:\MUSIC`, verifies the copy, removes the album through Music Library’s transactional importer, and cleans the source only after commit. The current Albums view immediately removes the row and refreshes. To remove several albums, select them in Albums and use **Remove N albums** in the toolbar (or **Remove N Albums** in the inspector); Aurora reviews the list once, then removes the albums one after another, because Music Library holds one pending removal plan at a time. A confirmation shows the destination; collisions and changed sources are rejected, and cleanup warnings retain recovery information. The new destination requires Aurora 0.26.7 and Music Library 0.150.7 or newer; Aurora rejects previews from helpers still using the old location.

Album moves now retain their preview, confirmation, progress, and errors when navigating away. Music Library 0.145.10 fixes ordinary/verbatim Windows path resolution for both Remove Album and Move to Inbox. Aurora 0.24.30 keeps the original target and preserves any newly selected album when the move completes.

Automatic catalog sync stays album-sized with Music Library 0.145.14. Albums requiring broader reconciliation remain blocked with their file edits and local overlays retained; review an import in Music Library before retrying sync. Background sync no longer starts a whole-catalog import that holds up removal previews.
Aurora checks the companion bounded-sync capability before automatic tag sync; older Music Library helpers leave queued edits pending with an update message.

Until 0.88.2, the macOS release gate verified both architectures with `xcrun lipo "$executable" -verify_arch arm64` and `xcrun lipo "$executable" -verify_arch x86_64`, followed by signature and notarization validation.

Release-note comparisons normalize Windows and Unix line endings; version, note content, artifact and signature checks remain required.

Windows settings/snapshot replacement retries temporary sharing conflicts for up to one second. Release verification runs Rust tests serially to reduce disk contention; playback tests retain their content assertions with a longer test-only storage deadline.

### Verified Aurora track deletions

Aurora sends saved, still-missing MP3 identities to Music Library. Music Library verifies the complete surviving album and commits catalog removals, album metrics, search cleanup, and Updates history atomically. Restored files, unavailable folders, unknown tracks, and changed catalog data prevent deletion sync. Older identity-set failures receive a fresh guarded retry after upgrading Aurora; Music Library must also support verified deletion sync. Empty albums still require the reviewed album-removal workflow.

Charts offers a remembered Library filter: Both (default), In Library, or Not In Library. Chart ranks are preserved and filtering applies before result limits.

Inbox Rename and auto-tag rename now move nested albums to their monitored root, retaining collision checks, sidecars, and rollback.

Frontend verification uses two test workers to avoid CPU contention on shared release runners. Charts refresh coverage includes delayed app startup and waits for readiness before exercising tag synchronization.

### Chart song title matching

Chart song matching tries the full artist/title first, then existing title aliases, then a fallback that removes balanced parenthetical groups from either the chart title or the library title. For example, `In And Out Of Love (Edit)` can match `In And Out Of Love` by Bon Jovi, and `We Don't Need Another Hero (Thunderdome)` can match the shorter Tina Turner title. Artist matching remains required; printed chart titles and audio-file tags are unchanged.

An exact title always takes priority. Different parenthetical versions are not matched to each other by stripping both titles; a bare title that could select several different versions stays unmatched. Duplicate copies of the same title retain the usual album preference. Empty or malformed parenthetical titles do not gain fallback matches.

A double A-side printed as `Side A / Side B` (common on UK charts) first tries the full printed title, then each side in printed order, and matches the first side found in the library. A library file titled with both sides therefore wins over either side alone.

### A journey that fits your time

Open **Track sidebar > Sonic journey > Fit my time**, choose 1-720 minutes and
optional source-audio storage, then add the beginning, middle and ending tracks.
An interior stop can include its whole album. The preview shows actual time,
unused time, file bytes and the ending. Play preserves the preview order; save
requires Music Library 0.199.0 with `timedSonicJourneysV1`. Identical analyzed
audio cannot repeat. Tonehavn 0.52.0 can carry the published playlist through
Trip Tape. The planner packs a bounded sonic shortlist, without cutting tracks
or promising a globally optimal route, semantic moods or beat-matched handoffs.
Existing playback gain settings apply; no estimated leveling is introduced.


### Blind tasting

Listen to a familiar seed and two concealed acoustic neighbors in Aurora or Tonehavn, then reveal, save a discovery or hear its album. Choices do not become ratings. Tonehavn iPhone can retain and download one round for offline play; new rounds and playlist saves need a connection. See [Blind tasting](docs/blind-tasting.md) for entry points, level handling and verification limits.
