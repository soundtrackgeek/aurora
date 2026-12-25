# Inbox contract

Aurora 0.24.6 provides Inbox as a device-local preparation area. Its files are ordinary audio folders outside Aurora's catalog until conversion and an explicit Music Library intake succeed.

## Action messages

- Completed rename, track-total, cover-repair, conversion, auto-tag and intake results, plus operation errors, enter one Inbox message history. Each banner expires five seconds after its own result arrives, including repeated identical messages; closing a banner dismisses it early. Up to three recent banners are shown at once.
- **History** opens a bounded, scrollable list of the latest 100 messages with local timestamps, newest first. Expiry and dismissal leave history intact. History stays in memory while Inbox is mounted (including ordinary navigation away and back), and resets on app restart or reload; it is not a durable audit log.
- Rescans do not erase operation results or partial failures. Scan errors, settings warnings, readiness issues and in-progress operation displays keep their existing lifetime.

## Monitoring and identity

- Inbox stores at most ten canonical folder paths in `%APPDATA%\com.soundtrackgeek.aurora\aurora-inbox.json`. The setting is device-local and is not copied into Aurora's shared state or OneDrive snapshots.
- Aurora performs a bounded recursive scan on entry, every 15 seconds while visible, and whenever the window regains focus. Directory symlinks and reparse-style links are not followed; one directory containing MP3, FLAC, or APE files is one staged album.
- The first scan uses newest-modified order. Subsequent scans update existing rows in place, remove departed albums and append new arrivals in scan order, so tag writes do not reorder the working list or move its scroll anchor. This working order lasts while Inbox is mounted, including navigation away and back. Save completion preserves the latest selection; it does not restore a scroll offset captured before an asynchronous save. Auto-Tagger uses the returned destination path to retain the renamed album's row position, selection and Shift-selection anchor.
- Scanning never opens the Music Library database for writes and never moves, renames, or catalogs a file. A SHA-256 of the canonical album path provides React's stable selection identity without exposing it as catalog identity.
- Aurora scans every track's embedded ID3 pictures and uses the first usable front cover in disc/track/filename order as the album display and repair source, falling back to another valid embedded picture only as a repair source. Bounded cached WebP thumbnails still pass through the contained local cover protocol.
- Readiness requires exactly one valid embedded front cover in every MP3 and identical image bytes across the album. It also reports missing or inconsistent Album Artist/Artist, Album, Track Title, track number/total, Genre, and Publisher. Disc numbering is optional, but a partially numbered multidisc album is reported as incomplete. Genre and Publisher are preparation requirements rather than Music Library identity fields, and can be overridden before promotion.
- Track sequences must start at 1 and contain no gaps or duplicate numbers. Aurora checks each numbered disc separately, or the whole album when disc tags are absent, and lists missing numbers/ranges in Readiness (for example, `Missing track 1 on disc 1`). The expected end is the highest available track number or declared track total; absent totals cannot establish missing end tracks. Missing/zero track numbers require tag repair before gaps are inferred within that disc; partial disc assignments require repair before grouping tracks. Sequence warnings block Ready and intake without changing any files. Extreme tag values are represented as ranges rather than expanded into individual missing tracks.

## Lossless conversion

- Any FLAC or APE track blocks Ready and keeps the MP3-only tag, artwork, rename, and intake tools disabled until conversion completes.
- **Convert to 320 kbps MP3** has no format options. Aurora finds FFmpeg beside the executable, on `PATH`, or at the standard local `C:\ffmpeg\bin\ffmpeg.exe` location, then maps the first audio stream, source metadata, and optional attached artwork into a 320 kbps `libmp3lame` output beside the source.
- Aurora writes a uniquely named same-folder temporary MP3 with FFmpeg's fixed `-b:a 320k` setting and requires a non-empty, readable output with duration and a measured bitrate in the narrow range expected around 320 kbps (including short-track container overhead). The MP3 length must also match the length in the source header within 0.5 seconds; a mismatch, or a source with no readable length, keeps the source and leaves no MP3. It never overwrites a same-name MP3. Only after the verified temporary file is installed does Aurora delete the corresponding FLAC or APE source; if source deletion fails, Aurora removes the new MP3 to keep that track unchanged.
- Conversion is isolated per track. Successful tracks stay converted and have their sources removed, while a failed track retains its source and reports the first actionable FFmpeg or filesystem error in Inbox.

- With several albums selected, one run converts every selected album that has FLAC or APE tracks, sequentially and through the same per-album command. A failed album does not stop later ones. **Stop after this album** lets the current album finish and leaves the remaining albums untouched. The run is held in memory: it survives leaving the Inbox page but not closing Aurora.
- **Failed conversions** lists every failed album of the latest run with all its track or album errors until dismissed or a new run starts. **Select failed albums** shows All folders and selects the failed albums still in Inbox.

## Metadata providers

- MusicBrainz release search and lookup use the public JSON API, a meaningful Aurora/version User-Agent, a 20-second request timeout, and one process-wide request per second.
- Discogs search and release lookup accept either a personal access token or a consumer key plus matching secret. Production saves those credentials through the operating-system credential vault under Aurora's credential namespace. React receives only configuration status and the active authentication mode; it never receives a saved credential.
- Ignored `.env.local` values named `DISCOGS` and `DISCOGS_SECRET` (or `DISCOGS_TOKEN` for personal-token authentication) are read only by debug builds for local provider testing. They are never copied into an artifact, frontend environment, settings JSON, SQLite database, log, or error message.
- Search results identify concrete releases while retaining the containing release group's earliest known year as Original Year. **Prefer the original edition** removes the old exact-track-count search restriction, prioritizes a concrete edition whose date equals that earliest year, then uses track-count distance and provider score to break ties.
- Original Year and Release Year remain distinct. MusicBrainz supplies the release-group first-release date and concrete release date; a selected Discogs release resolves its master year when one exists. Provider values are proposals: the user chooses a release, chooses fields, and may correct either year, Genre, or any matched track title before applying.
- React reconciles the chosen release to local files by normalized title first, including canonicalization of dotted or spaced initialisms such as `L.U.S.T` and `L U S T` to `lust`. It uses numbering and duration to disambiguate duplicates and a conservative same-position similarity fallback. The comparison exposes exact, likely, user-confirmed, extra local, missing local, and ambiguous states. For a real typo or provider error, the user may assign one unmatched local file to an unresolved release row; this reversible confirmation writes the selected release title and numbering. An extra can be removed automatically only when every release track has one confident or explicitly confirmed local match.
- The final unmatched-track recovery confirmation is rendered in a bounded overlay above the Auto-Tagger's sticky reconciliation and track headers. It remains centered and independently scrollable on short screens; Escape closes this confirmation while retaining the selected release review.

## Tag transaction

**Fill track totals** in the toolbar and Readiness panel applies to every selected
album, independently of track checkboxes. A native worker reads each album's
current regular MP3 files, counts all tracks in each numbered disc (or the whole
album when no discs are numbered), and fills missing track totals. Replacing
mismatched totals requires explicit confirmation after reviewing per-disc counts.
The worker rejects replacement if numbering is incomplete or duplicated. Albums with lossless audio or partially missing disc numbers
report a failure before any tags change. Paths must remain inside monitored roots;
duplicate album paths are processed once. The action uses the same verified,
rollback-capable tag transaction below with only Track Total selected and no
rename or removal. Albums are processed sequentially; successes remain updated if
another album fails. A fresh Inbox scan updates readiness and retains the latest
selection. Other preparation requirements continue to block intake when needed.

The Auto-Tagger submits one canonical album path, one bounded list of its visible MP3 paths, selected editable fields, and desired per-track values. Rust re-canonicalizes every path and rejects any track whose direct parent is not the selected album.

Before replacing originals, Aurora:

1. Reads every MP3 and merges only selected fields through the same MusicBee-compatible frame functions as the catalog tag editor.
2. Copies each file to a uniquely named same-folder working MP3 and writes the proposed ID3 values there.
3. Reopens the working copy, compares the complete parsed editable value set, and verifies the SHA-256 of all bytes after ID3v2 against the original.
4. Creates same-folder safety backups for every changed track.
5. Atomically replaces each original. If a later replacement fails, earlier installed files are restored in reverse order from their backups.
6. Removes working files and backups only after the complete album succeeds.

When the reviewed comparison also selects unmatched local tracks for removal, Aurora validates that those paths are distinct regular MP3s in the same album and that none is also a tag target. Before installing tags it copies every extra to `%APPDATA%\com.soundtrackgeek.aurora\inbox-recovery`, flushes the copy, and verifies the complete-file SHA-256. Only then does it install tags, remove the selected originals, and run the optional rename. A removal or rename failure restores installed tags and removed tracks; an incomplete restoration retains the verified recovery directory and reports manual attention. Successful recovery copies are deliberately retained outside monitored folders.

Inbox files are not cataloged, so this transaction does not queue an existing-folder Music Library sync. The files remain staged for further edits or promotion.

## Artwork transaction

- When some tracks already contain artwork, **Embed cover in all tracks** uses the displayed first valid embedded image. When the album has no usable embedded source, **Choose album cover** accepts a user-selected JPG, PNG, GIF, BMP, or WebP within the 32 MiB and 100-megapixel safety bounds.
- The Tags editor exposes the selected album cover above Album Artist. Clicking it opens the same bounded native picker in the album folder and stages the image until Save. Artwork always targets every MP3 in that album, even when ordinary tag-field edits are scoped to selected tracks.
- Aurora removes only front-cover frames, writes one normalized front-cover frame to every MP3, and preserves other pictures and all non-cover frames.
- Each changed MP3 is copied to a uniquely named same-folder working file. Aurora reopens it, verifies one exact front-cover image digest, compares every preserved non-front-cover frame, and verifies the SHA-256 of all bytes after ID3v2.
- The complete changed set receives same-folder safety backups and atomic replacement. A later install failure restores every earlier track in reverse order. Intake remains blocked until a fresh album scan confirms matching artwork on every track.

## Rename transaction

- Auto-Tagger offers a default-on **Rename after tagging** option. `Ctrl+R` runs the same operation from the selected Inbox album's existing tags without contacting a metadata provider.
- Inbox track checkboxes scope `Ctrl+Shift+T` to a subset. Release matching and track numbering use only that ordered selection, while Disc # and Disc total overrides allow separate CD1/CD2 releases to become one correctly numbered multidisc album. Partial selections do not auto-rename; after every disc is tagged, `Ctrl+R` renames the complete album together.
- The album directory is renamed in place, under its current parent, to `Album Artist - Album (Year)`. MP3 files become `Disc-01 - Artist - Title.mp3` when a disc number exists, or `01 - Artist - Title.mp3` when it does not. Track numbers use at least two digits.
- Discogs vinyl positions such as A1, A2, B1, and B2 are treated as one continuous sequence rather than separate discs. Explicit numeric multidisc positions such as `2-03` retain their disc number.
- Aurora replaces Windows-invalid filename characters, rejects missing required tags and existing destinations before mutation, stages every changed filename through unique temporary names, and reverses the batch if any file or folder rename fails.

## Promotion

Album-level **Move to library** and the monitored-folder/**All folders** **Add to Library** actions use the existing Music Library bridge without a second mover implementation. Folder intake assigns a General, Scores, or Synthwave destination independently to each non-empty monitored root, previews every root for review, and blocks the complete scope when any contained Inbox album is not ready. Because every successful Music Library apply changes the active catalog and invalidates later plans, Aurora obtains a fresh preview immediately before each root's apply and verifies that its albums, track counts, and destinations still match the reviewed preview.

```text
staged album folder
        ↓
General / Scores / Synthwave selection
        ↓
Music Library preview with exact destination and catalog delta
        ↓
explicit move-and-catalog apply
        ↓
Music Library archives embedded front art in AlbumCovers
        ↓
catalog revision refresh + Inbox rescan
```

The Inbox toolbar's **Move selected (N)** action opens this same reviewed intake dialog with one target per selected album folder. Ctrl-click toggles individual albums and Shift-click selects a range; selections in All folders may span monitored roots. **Destination for all albums** sets every target's destination in one step and remains above the scrolling list. Individual targets can override that choice; differing destinations show a mixed state in the shared selector. Any destination change clears the previous preview and replacement confirmation. Each selected album receives its own readiness check. Unselected sibling albums are not submitted to the bridge and do not block preview. Each preview must contain exactly the selected album source path, preventing recursive scans from including extra nested albums. With no selection, the action is disabled. Folder-wide intake remains available separately.

Music Library 0.186.2 supplies `identicalTrackFiles` on intake preview albums.
Aurora 0.34.1 labels a replacement **Already in library** only when every MP3's
relative filename, byte size, and SHA-256 digest matches the existing release.
Sidecars are compared separately by the mover and do not change this music-file
label. Different MP3 files are identified explicitly; older bridge responses
omit the label. Both cases still require replacement confirmation and preserve
the old release in recovery. A changed equality result during a stale-plan retry
requires another review. Replacing files may leave the catalog's album summary
unchanged, so the validated replacement count and the changed-album delta can differ.

The readiness gate prevents promotion while required identity, numbering, organization, or embedded-artwork issues remain. Music Library remains the only component that moves folders and writes the shared catalog.
