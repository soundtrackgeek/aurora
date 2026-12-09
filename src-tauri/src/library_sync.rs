use crate::{
    library_bridge::{
        music_library_build_stamp, sync_existing_library_folders, sync_reviewed_library_album,
    },
    state_store::{PendingLibraryFolderSync, StateStore},
};
use serde::Serialize;
use std::{
    collections::HashSet,
    path::Path,
    sync::{
        Mutex,
        atomic::{AtomicU64, AtomicUsize, Ordering},
    },
};
use tauri::{AppHandle, Manager};

const BACKGROUND_RETRY_FOLDERS: usize = 1;
const MAX_EXACT_OVERLAY_RETRIES: usize = 100;
const TRANSIENT_RETRY_DELAY_MS: i64 = 30_000;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum CatalogSyncStatus {
    Synced,
    Pending,
    Blocked,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CatalogSync {
    pub(crate) status: CatalogSyncStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) message: Option<String>,
    pub(crate) pending_folder_count: usize,
    pub(crate) blocked_folder_count: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) projection_token: Option<u64>,
}

impl CatalogSync {
    fn synced() -> Self {
        Self {
            status: CatalogSyncStatus::Synced,
            message: Some("Music Library updated.".to_owned()),
            pending_folder_count: 0,
            blocked_folder_count: 0,
            projection_token: None,
        }
    }

    fn pending(
        retryable_folder_count: usize,
        blocked_folder_count: usize,
        detail: Option<String>,
    ) -> Self {
        let mut message =
            "Music Library update pending; Aurora will retry automatically.".to_owned();
        if let Some(detail) = detail.filter(|detail| !detail.trim().is_empty()) {
            message.push(' ');
            message.push_str(detail.trim());
        }
        if blocked_folder_count > 0 {
            message.push_str(&format!(
                " {blocked_folder_count} other folder{} needs attention; Aurora retries it once a day and after Music Library updates.",
                if blocked_folder_count == 1 { "" } else { "s" }
            ));
        }
        Self {
            status: CatalogSyncStatus::Pending,
            message: Some(message),
            pending_folder_count: retryable_folder_count + blocked_folder_count,
            blocked_folder_count,
            projection_token: None,
        }
    }

    fn blocked(blocked_folder_count: usize, detail: Option<String>) -> Self {
        let mut message = format!(
            "Music Library update needs attention for {blocked_folder_count} folder{}; automatic retries are paused, apart from one try a day and one after Music Library updates.",
            if blocked_folder_count == 1 { "" } else { "s" }
        );
        if let Some(detail) = detail.filter(|detail| !detail.trim().is_empty()) {
            message.push(' ');
            message.push_str(detail.trim());
        }
        Self {
            status: CatalogSyncStatus::Blocked,
            message: Some(message),
            pending_folder_count: blocked_folder_count,
            blocked_folder_count,
            projection_token: None,
        }
    }
}

#[derive(Debug)]
pub(crate) struct LibrarySyncReport {
    pub(crate) catalog_sync: CatalogSync,
    completed_directories: HashSet<String>,
}

impl LibrarySyncReport {
    pub(crate) fn made_progress(&self) -> bool {
        !self.completed_directories.is_empty()
    }
    pub(crate) fn completed(&self, directory: &str) -> bool {
        self.completed_directories
            .contains(&normalized_directory(directory))
    }
}

struct ActiveCounter<'a>(&'a AtomicUsize);

impl<'a> ActiveCounter<'a> {
    fn enter(counter: &'a AtomicUsize) -> Self {
        counter.fetch_add(1, Ordering::SeqCst);
        Self(counter)
    }
}

impl Drop for ActiveCounter<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

pub(crate) struct LibrarySyncCoordinator {
    edit_gate: Mutex<()>,
    bridge_gate: Mutex<()>,
    background_gate: Mutex<()>,
    foreground_waiters: AtomicUsize,
    active_tag_edits: AtomicUsize,
    active_bridge_work: AtomicUsize,
    next_projection_token: AtomicU64,
    /// The Music Library build seen last, so its file is only compared in memory.
    seen_music_library_build: Mutex<Option<String>>,
}

impl Default for LibrarySyncCoordinator {
    fn default() -> Self {
        Self {
            edit_gate: Mutex::new(()),
            bridge_gate: Mutex::new(()),
            background_gate: Mutex::new(()),
            foreground_waiters: AtomicUsize::new(0),
            active_tag_edits: AtomicUsize::new(0),
            active_bridge_work: AtomicUsize::new(0),
            next_projection_token: AtomicU64::new(1),
            seen_music_library_build: Mutex::new(None),
        }
    }
}

impl LibrarySyncCoordinator {
    pub(crate) fn status(&self, store: &StateStore) -> Result<CatalogSync, String> {
        let projection_token = self.reserve_background_projection_token();
        let (retryable, blocked) = store.library_folder_sync_counts()?;
        let mut status = if retryable > 0 {
            CatalogSync::pending(retryable, blocked, None)
        } else if blocked > 0 {
            CatalogSync::blocked(blocked, None)
        } else {
            CatalogSync::synced()
        };
        status.projection_token = Some(projection_token);
        Ok(status)
    }
    /// Keeps the authoritative MP3 write, durable queue receipt, and native playback projection in
    /// one order. The returned token lets the frontend reject an older response delivered late.
    pub(crate) fn serialize_tag_edit<T>(&self, operation: impl FnOnce() -> T) -> (T, u64) {
        self.serialize_projection_epoch(operation)
    }

    /// True while a foreground tag edit, rename, or Music Library bridge call is running.
    pub(crate) fn foreground_busy(&self) -> bool {
        self.active_tag_edits.load(Ordering::SeqCst) > 0
            || self.active_bridge_work.load(Ordering::SeqCst) > 0
    }

    /// True while a foreground tag-edit batch holds the edit gate.
    pub(crate) fn tag_edit_active(&self) -> bool {
        self.active_tag_edits.load(Ordering::SeqCst) > 0
    }

    /// Reserves a delivery token before background reconciliation starts. Foreground edits that
    /// begin later receive newer tokens without waiting for the background worker to finish.
    pub(crate) fn reserve_background_projection_token(&self) -> u64 {
        self.next_projection_token.fetch_add(1, Ordering::SeqCst)
    }

    fn serialize_projection_epoch<T>(&self, operation: impl FnOnce() -> T) -> (T, u64) {
        let _active = ActiveCounter::enter(&self.active_tag_edits);
        let _guard = self
            .edit_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let result = operation();
        let token = self.next_projection_token.fetch_add(1, Ordering::SeqCst);
        (result, token)
    }

    pub(crate) fn queue_after_edit(
        &self,
        app: &AppHandle,
        directories: &[String],
    ) -> LibrarySyncReport {
        let store = app.state::<StateStore>();
        let priorities = unique_directories(directories);
        let targets = match store.pending_library_folder_sync_for_paths(&priorities) {
            Ok(targets) => targets,
            Err(error) => {
                return LibrarySyncReport {
                    catalog_sync: CatalogSync::pending(priorities.len().max(1), 0, Some(error)),
                    completed_directories: HashSet::new(),
                };
            }
        };
        let target_keys = targets
            .iter()
            .map(|target| normalized_directory(&target.directory))
            .collect::<HashSet<_>>();
        let completed_directories = priorities
            .iter()
            .map(|directory| normalized_directory(directory))
            .filter(|directory| !target_keys.contains(directory))
            .collect::<HashSet<_>>();
        let (retryable_folder_count, blocked_folder_count) =
            match store.library_folder_sync_counts() {
                Ok(counts) => counts,
                Err(error) => {
                    return LibrarySyncReport {
                        catalog_sync: CatalogSync::pending(1, 0, Some(error)),
                        completed_directories,
                    };
                }
            };
        let catalog_sync = if targets.is_empty() {
            if blocked_folder_count > 0 {
                CatalogSync::blocked(blocked_folder_count, None)
            } else {
                CatalogSync::synced()
            }
        } else {
            CatalogSync::pending(
                retryable_folder_count.max(targets.len()),
                blocked_folder_count,
                Some("The verified MP3 edit is queued for Music Library.".to_owned()),
            )
        };
        LibrarySyncReport {
            catalog_sync,
            completed_directories,
        }
    }

    pub(crate) fn retry_one(&self, app: &AppHandle) -> LibrarySyncReport {
        // Never sync a folder mid-batch while a foreground album tag edit is still writing MP3s.
        if self.tag_edit_active() {
            let store = app.state::<StateStore>();
            let catalog_sync = match store.library_folder_sync_counts() {
                Ok((retryable, blocked)) if retryable > 0 => {
                    CatalogSync::pending(retryable, blocked, None)
                }
                Ok((_, blocked)) if blocked > 0 => CatalogSync::blocked(blocked, None),
                Ok(_) => CatalogSync::synced(),
                Err(_) => CatalogSync::pending(1, 0, None),
            };
            return LibrarySyncReport {
                catalog_sync,
                completed_directories: HashSet::new(),
            };
        }
        self.run(app, &[], false)
    }

    pub(crate) fn sync_directories(
        &self,
        app: &AppHandle,
        directories: &[String],
    ) -> LibrarySyncReport {
        self.run(app, directories, true)
    }

    /// A retry the user asked for: it waits for a running background pass instead of
    /// skipping, and for the bridge instead of yielding, so the click always tries the folder.
    pub(crate) fn retry_folder_now(&self, app: &AppHandle, directory: &str) -> LibrarySyncReport {
        let _worker = self
            .background_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        self.run_locked(app, &[directory.to_owned()], true, false, true)
    }

    /// Syncs one album the user reviewed in the library auto-tagger: Music Library may take
    /// renumbered and removed tracks together with album tag changes in one update.
    pub(crate) fn sync_reviewed_album(
        &self,
        app: &AppHandle,
        directory: &str,
    ) -> LibrarySyncReport {
        let _worker = self
            .background_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        self.run_locked(app, &[directory.to_owned()], true, true, true)
    }

    fn run(
        &self,
        app: &AppHandle,
        priority_directories: &[String],
        allow_during_tag_edit: bool,
    ) -> LibrarySyncReport {
        // A second polling worker must not repeat a target already being processed.
        let Ok(_worker) = self.background_gate.try_lock() else {
            return LibrarySyncReport {
                catalog_sync: CatalogSync::pending(1, 0, None),
                completed_directories: HashSet::new(),
            };
        };
        self.run_locked(
            app,
            priority_directories,
            false,
            false,
            allow_during_tag_edit,
        )
    }

    pub(crate) fn serialize_bridge_work<T>(&self, operation: impl FnOnce() -> T) -> T {
        let _active = ActiveCounter::enter(&self.active_bridge_work);
        self.foreground_waiters.fetch_add(1, Ordering::SeqCst);
        let _guard = self
            .bridge_gate
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        self.foreground_waiters.fetch_sub(1, Ordering::SeqCst);
        operation()
    }

    #[cfg(test)]
    fn background_bridge_work<T>(
        &self,
        operation: impl FnOnce() -> Result<T, String>,
    ) -> Result<T, String> {
        self.background_bridge_work_with_policy(false, operation)
    }

    fn background_bridge_work_with_policy<T>(
        &self,
        allow_during_tag_edit: bool,
        operation: impl FnOnce() -> Result<T, String>,
    ) -> Result<T, String> {
        let _guard = match self.bridge_gate.try_lock() {
            Ok(guard) => guard,
            Err(std::sync::TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
            Err(std::sync::TryLockError::WouldBlock) => {
                return Err("Aurora background sync yielded to a foreground operation".to_owned());
            }
        };
        if self.foreground_waiters.load(Ordering::SeqCst) > 0
            || (!allow_during_tag_edit && self.tag_edit_active())
        {
            return Err("Aurora background sync yielded to a foreground operation".to_owned());
        }
        // Release the bridge after this single request, including between exact-file retries.
        operation()
    }

    /// A new Music Library build may fix what blocked a folder, so blocked folders get
    /// one fresh attempt per build instead of waiting for their MP3s to change.
    fn reopen_blocked_after_music_library_update(&self, store: &StateStore) {
        let Some(build) = music_library_build_stamp() else {
            return;
        };
        let mut seen = self
            .seen_music_library_build
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if seen.as_deref() == Some(build.as_str()) {
            return;
        }
        if store.reopen_blocked_library_syncs_for_build(&build).is_ok() {
            *seen = Some(build);
        }
    }

    fn run_locked(
        &self,
        app: &AppHandle,
        priority_directories: &[String],
        requested_by_user: bool,
        reviewed_album: bool,
        allow_during_tag_edit: bool,
    ) -> LibrarySyncReport {
        let store = app.state::<StateStore>();
        self.reopen_blocked_after_music_library_update(&store);
        let priorities = unique_directories(priority_directories);
        let targets = if priorities.is_empty() {
            match store.pending_library_folder_sync(BACKGROUND_RETRY_FOLDERS) {
                Ok(items) => items,
                Err(error) => {
                    return LibrarySyncReport {
                        catalog_sync: CatalogSync::pending(1, 0, Some(error)),
                        completed_directories: HashSet::new(),
                    };
                }
            }
        } else {
            match store.pending_library_folder_sync_for_paths(&priorities) {
                Ok(items) => items,
                Err(error) => {
                    return LibrarySyncReport {
                        catalog_sync: CatalogSync::pending(priorities.len(), 0, Some(error)),
                        completed_directories: HashSet::new(),
                    };
                }
            }
        };

        let target_keys = targets
            .iter()
            .map(|target| normalized_directory(&target.directory))
            .collect::<HashSet<_>>();
        let mut completed_directories = priorities
            .iter()
            .map(|directory| normalized_directory(directory))
            .filter(|directory| !target_keys.contains(directory))
            .collect::<HashSet<_>>();
        let processed = process_targets(
            targets,
            |target| {
                let overlay_filenames = if target.filename.is_none() {
                    store.pending_overlay_filenames_for_directory(
                        &target.directory,
                        MAX_EXACT_OVERLAY_RETRIES,
                    )?
                } else {
                    Vec::new()
                };
                sync_target_with_overlay_fallback(target, &overlay_filenames, |changed_files| {
                    let reviewed = reviewed_album
                        || store
                            .is_reviewed_album_sync(&target.directory)
                            .unwrap_or(false);
                    let synchronize = || {
                        if reviewed {
                            sync_reviewed_library_album(app, &target.directory)
                        } else {
                            sync_existing_library_folders(
                                app,
                                vec![target.directory.clone()],
                                changed_files,
                            )
                        }
                        .map(|_| ())
                    };
                    if requested_by_user {
                        self.serialize_bridge_work(synchronize)
                    } else {
                        self.background_bridge_work_with_policy(allow_during_tag_edit, synchronize)
                    }
                })
            },
            |target| store.complete_library_folder_sync(target),
            |target, error| {
                if transient_library_sync_error(error) {
                    store.defer_transient_library_folder_sync(
                        target,
                        error,
                        TRANSIENT_RETRY_DELAY_MS,
                    )
                } else if structural_library_sync_error(error) {
                    store.block_library_folder_sync(target, error)
                } else {
                    store.defer_library_folder_sync(target, error)
                }
            },
        );
        completed_directories.extend(processed.completed_directories);
        let mut first_error = processed.first_error;

        let (retryable_folder_count, blocked_folder_count) =
            match store.library_folder_sync_counts() {
                Ok(counts) => counts,
                Err(error) => {
                    first_error.get_or_insert(error);
                    (1, 0)
                }
            };
        let catalog_sync = if retryable_folder_count > 0 {
            CatalogSync::pending(retryable_folder_count, blocked_folder_count, first_error)
        } else if blocked_folder_count > 0 {
            CatalogSync::blocked(blocked_folder_count, first_error)
        } else if let Some(error) = first_error {
            CatalogSync::pending(1, 0, Some(error))
        } else {
            CatalogSync::synced()
        };

        LibrarySyncReport {
            catalog_sync,
            completed_directories,
        }
    }
}

fn transient_library_sync_error(error: &str) -> bool {
    let error = error.to_ascii_lowercase();
    [
        "another aurora album intake is already running",
        "being used by another process",
        "could not start the music library bridge",
        "music library did not return a response",
        "music library took too long",
        "could not monitor the music library bridge",
        "database is locked",
        "background sync yielded to a foreground operation",
        "music library must be updated (or installed if missing)",
        // Music Library's guards saw the album or catalog change mid-sync.
        "background sync was interrupted",
    ]
    .iter()
    .any(|fragment| error.contains(fragment))
}

fn target_changed_file_paths(target: &PendingLibraryFolderSync) -> Vec<String> {
    target
        .filename
        .as_deref()
        .map(|filename| Path::new(&target.directory).join(filename))
        .filter(|path| path.is_file())
        .map(|path| path.to_string_lossy().into_owned())
        .into_iter()
        .collect()
}

fn sync_target_with_overlay_fallback(
    target: &PendingLibraryFolderSync,
    overlay_filenames: &[String],
    mut synchronize: impl FnMut(Vec<String>) -> Result<(), String>,
) -> Result<(), String> {
    let primary = synchronize(target_changed_file_paths(target));
    let Err(primary_error) = primary else {
        return Ok(());
    };
    if target.filename.is_some() || transient_library_sync_error(&primary_error) {
        return Err(primary_error);
    }

    let mut fallback_error = None;
    for filename in overlay_filenames {
        let exact_target = PendingLibraryFolderSync {
            directory: target.directory.clone(),
            filename: Some(filename.clone()),
            token: target.token,
        };
        let changed_files = target_changed_file_paths(&exact_target);
        if changed_files.is_empty() {
            continue;
        }
        if let Err(error) = synchronize(changed_files) {
            if transient_library_sync_error(&error) {
                return Err(error);
            }
            fallback_error.get_or_insert(error);
        }
    }
    Err(fallback_error.unwrap_or(primary_error))
}

fn structural_library_sync_error(error: &str) -> bool {
    // Retain the folder for reviewed reconciliation even after guarded per-file updates.
    error.contains("background sync requires reviewed reconciliation")
        || (error.contains("metadata-only") && error.contains("add or remove catalog rows"))
}

#[derive(Debug, Default)]
struct ProcessedTargets {
    completed_directories: HashSet<String>,
    first_error: Option<String>,
}

fn process_targets(
    targets: Vec<PendingLibraryFolderSync>,
    mut synchronize: impl FnMut(&PendingLibraryFolderSync) -> Result<(), String>,
    mut complete: impl FnMut(&PendingLibraryFolderSync) -> Result<bool, String>,
    mut defer: impl FnMut(&PendingLibraryFolderSync, &str) -> Result<bool, String>,
) -> ProcessedTargets {
    let mut processed = ProcessedTargets::default();
    for target in targets {
        match synchronize(&target) {
            Ok(()) => match complete(&target) {
                Ok(true) => {
                    processed
                        .completed_directories
                        .insert(normalized_directory(&target.directory));
                }
                Ok(false) => {}
                Err(error) => {
                    processed.first_error.get_or_insert(error);
                }
            },
            Err(error) => match defer(&target, &error) {
                Ok(_) => {
                    processed.first_error.get_or_insert(error);
                }
                Err(state_error) => {
                    processed.first_error.get_or_insert(format!(
                        "{error} Aurora also could not update the retry metadata: {state_error}"
                    ));
                }
            },
        }
    }
    processed
}

fn unique_directories(directories: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    directories
        .iter()
        .filter_map(|directory| {
            let directory = directory.trim();
            (!directory.is_empty() && seen.insert(normalized_directory(directory)))
                .then(|| directory.to_owned())
        })
        .collect()
}

fn normalized_directory(directory: &str) -> String {
    directory
        .trim()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        collections::HashMap,
        sync::{
            Arc, Barrier,
            atomic::{AtomicUsize, Ordering},
        },
        thread,
        time::Duration,
    };
    use tempfile::TempDir;

    fn pending(directory: &str, token: i64) -> PendingLibraryFolderSync {
        PendingLibraryFolderSync {
            directory: directory.to_owned(),
            filename: None,
            token,
        }
    }

    #[test]
    fn exact_pending_filename_becomes_one_changed_file_path() {
        let directory = TempDir::new().expect("temporary album");
        let path = directory.path().join("Track.mp3");
        std::fs::write(&path, b"fixture").expect("exact MP3");
        let target = PendingLibraryFolderSync {
            directory: directory.path().to_string_lossy().into_owned(),
            filename: Some("Track.mp3".to_owned()),
            token: 41,
        };
        assert_eq!(
            target_changed_file_paths(&target),
            vec![path.to_string_lossy()]
        );
        assert!(target_changed_file_paths(&pending(r"D:\Music\Artist\Album", 42)).is_empty());
    }

    #[test]
    fn unavailable_exact_file_falls_back_to_the_folder() {
        let directory = TempDir::new().expect("temporary album");
        let target = PendingLibraryFolderSync {
            directory: directory.path().to_string_lossy().into_owned(),
            filename: Some("Missing.mp3".to_owned()),
            token: 42,
        };

        assert!(target_changed_file_paths(&target).is_empty());
    }

    #[test]
    fn transient_bridge_failures_never_consume_the_terminal_retry_budget() {
        assert!(transient_library_sync_error(
            "Another Aurora album intake is already running"
        ));
        assert!(transient_library_sync_error(
            "Could not configure SQLite pragmas: database is locked"
        ));
        assert!(transient_library_sync_error(
            "Music Library must be updated (or installed if missing)"
        ));
        assert!(!transient_library_sync_error(
            "The selected folder contains more than one album"
        ));
    }

    #[test]
    fn album_changed_mid_sync_is_retried_while_unsupported_edits_still_block() {
        let interrupted = "Music Library could not complete syncExistingFolders: Could not sync \\\\?\\D:\\MUSIC\\Album: Aurora background sync was interrupted: the album's MP3s or the Music Library catalog changed while it synchronized. The file edits are retained; retry the catalog sync (importFailed)";
        assert!(transient_library_sync_error(interrupted));
        assert!(!structural_library_sync_error(interrupted));
        let unsupported = "Aurora background sync requires reviewed reconciliation: the selected album could not be safely updated with an album-sized metadata sync.";
        assert!(!transient_library_sync_error(unsupported));
        assert!(structural_library_sync_error(unsupported));
    }

    #[test]
    fn permanent_folder_failure_still_attempts_each_exact_overlay_file() {
        let directory = TempDir::new().expect("temporary album");
        std::fs::write(directory.path().join("One.mp3"), b"one").expect("first MP3");
        std::fs::write(directory.path().join("Two.mp3"), b"two").expect("second MP3");
        let target = PendingLibraryFolderSync {
            directory: directory.path().to_string_lossy().into_owned(),
            filename: None,
            token: 41,
        };
        let attempts = std::cell::RefCell::new(Vec::new());

        let result = sync_target_with_overlay_fallback(
            &target,
            &["One.mp3".to_owned(), "Two.mp3".to_owned()],
            |changed_files| {
                attempts.borrow_mut().push(changed_files.clone());
                if changed_files.is_empty() {
                    Err("The folder contains an unrelated sidecar".to_owned())
                } else {
                    Ok(())
                }
            },
        );

        assert_eq!(
            attempts.into_inner(),
            vec![
                Vec::<String>::new(),
                vec![
                    directory
                        .path()
                        .join("One.mp3")
                        .to_string_lossy()
                        .into_owned()
                ],
                vec![
                    directory
                        .path()
                        .join("Two.mp3")
                        .to_string_lossy()
                        .into_owned()
                ],
            ]
        );
        assert_eq!(
            result.unwrap_err(),
            "The folder contains an unrelated sidecar"
        );
    }

    #[test]
    fn transient_folder_failure_does_not_compete_with_exact_fallbacks() {
        let target = pending(r"D:\Music\Busy Album", 41);
        let calls = std::cell::Cell::new(0);
        let error = sync_target_with_overlay_fallback(&target, &["Track.mp3".to_owned()], |_| {
            calls.set(calls.get() + 1);
            Err("database is locked".to_owned())
        })
        .unwrap_err();

        assert_eq!(calls.get(), 1);
        assert_eq!(error, "database is locked");
    }

    #[test]
    fn structural_folder_failure_attempts_guarded_files_but_retains_folder() {
        for error in [
            "Aurora existing-folder sync is metadata-only, but the prepared delta would add or remove catalog rows",
            "Aurora background sync requires reviewed reconciliation",
        ] {
            let directory = TempDir::new().unwrap();
            for file in ["One.mp3", "Two.mp3"] {
                std::fs::write(directory.path().join(file), b"audio").unwrap();
            }
            let target = pending(&directory.path().to_string_lossy(), 42);
            let calls = std::cell::Cell::new(0);
            let result = sync_target_with_overlay_fallback(
                &target,
                &["One.mp3".into(), "Two.mp3".into()],
                |files| {
                    calls.set(calls.get() + 1);
                    if files.is_empty() {
                        Err(error.to_owned())
                    } else {
                        Ok(())
                    }
                },
            );
            assert_eq!(result.unwrap_err(), error);
            assert_eq!(calls.get(), 3);
        }
    }

    #[test]
    fn one_rejected_exact_file_does_not_starve_the_other_pending_files() {
        let directory = TempDir::new().unwrap();
        for file in ["One.mp3", "Two.mp3"] {
            std::fs::write(directory.path().join(file), b"audio").unwrap();
        }
        let target = pending(&directory.path().to_string_lossy(), 43);
        let calls = std::cell::Cell::new(0);
        let result = sync_target_with_overlay_fallback(
            &target,
            &["One.mp3".into(), "Two.mp3".into()],
            |_| {
                let call = calls.get();
                calls.set(call + 1);
                if call < 2 {
                    Err("Aurora background sync requires reviewed reconciliation".into())
                } else {
                    Ok(())
                }
            },
        );
        assert!(result.is_err());
        assert_eq!(calls.get(), 3);
    }

    #[test]
    fn background_yields_between_requests_and_never_passes_a_waiting_foreground() {
        let coordinator = Arc::new(LibrarySyncCoordinator::default());
        let gate = coordinator.bridge_gate.lock().unwrap();
        let (entered, received) = std::sync::mpsc::channel();
        let foreground = {
            let coordinator = Arc::clone(&coordinator);
            thread::spawn(move || coordinator.serialize_bridge_work(|| entered.send(()).unwrap()))
        };
        let deadline = std::time::Instant::now() + Duration::from_secs(2);
        while coordinator.foreground_waiters.load(Ordering::SeqCst) == 0 {
            assert!(
                std::time::Instant::now() < deadline,
                "foreground registered"
            );
            thread::yield_now();
        }
        let error = coordinator
            .background_bridge_work(|| -> Result<(), String> { panic!("background must yield") })
            .unwrap_err();
        assert!(transient_library_sync_error(&error));
        drop(gate);
        received.recv_timeout(Duration::from_secs(2)).unwrap();
        foreground.join().unwrap();
        assert!(coordinator.background_bridge_work(|| Ok(())).is_ok());
        // A foreground waiter retains priority even if the mutex has just become free.
        coordinator.foreground_waiters.store(1, Ordering::SeqCst);
        assert!(
            coordinator
                .background_bridge_work(|| -> Result<(), String> {
                    panic!("must not overtake foreground")
                })
                .is_err()
        );
    }

    #[test]
    fn directory_priorities_are_case_insensitive_and_stable() {
        assert_eq!(
            unique_directories(&[
                r"D:\Music\Artist\Album".to_owned(),
                r"d:/music/artist/album/".to_owned(),
                r"G:\Scores\Album".to_owned(),
            ]),
            vec![
                r"D:\Music\Artist\Album".to_owned(),
                r"G:\Scores\Album".to_owned(),
            ]
        );
    }

    #[test]
    fn pending_copy_is_explicit_about_automatic_retry() {
        let sync = CatalogSync::pending(2, 0, Some("Music Library is busy.".to_owned()));
        assert_eq!(sync.status, CatalogSyncStatus::Pending);
        assert_eq!(sync.pending_folder_count, 2);
        assert!(sync.message.unwrap().contains("retry automatically"));
    }

    #[test]
    fn blocked_copy_is_explicit_that_automatic_retry_stopped() {
        let sync = CatalogSync::blocked(2, Some("The folder is invalid.".to_owned()));
        assert_eq!(sync.status, CatalogSyncStatus::Blocked);
        assert_eq!(sync.pending_folder_count, 2);
        assert_eq!(sync.blocked_folder_count, 2);
        let message = sync.message.unwrap();
        assert!(message.contains("automatic retries are paused"));
        assert!(message.contains("The folder is invalid."));
    }

    #[test]
    fn one_failed_folder_does_not_block_a_later_folder() {
        let targets = vec![
            pending(r"D:\Music\Poisoned", 1),
            pending(r"D:\Music\Healthy", 2),
        ];
        let attempts = std::cell::RefCell::new(Vec::new());
        let deferred = std::cell::RefCell::new(Vec::new());
        let completions = HashMap::from([
            (normalized_directory(r"D:\Music\Poisoned"), false),
            (normalized_directory(r"D:\Music\Healthy"), true),
        ]);

        let processed = process_targets(
            targets,
            |target| {
                attempts.borrow_mut().push(target.directory.clone());
                if target.directory.ends_with("Poisoned") {
                    Err("scope rejected".to_owned())
                } else {
                    Ok(())
                }
            },
            |target| {
                Ok(*completions
                    .get(&normalized_directory(&target.directory))
                    .expect("completion fixture"))
            },
            |target, error| {
                deferred
                    .borrow_mut()
                    .push((target.directory.clone(), error.to_owned()));
                Ok(true)
            },
        );

        assert_eq!(
            attempts.into_inner(),
            vec![r"D:\Music\Poisoned", r"D:\Music\Healthy"]
        );
        assert_eq!(
            deferred.into_inner(),
            vec![(r"D:\Music\Poisoned".to_owned(), "scope rejected".to_owned())]
        );
        assert!(
            processed
                .completed_directories
                .contains(&normalized_directory(r"D:\Music\Healthy"))
        );
        assert_eq!(processed.first_error.as_deref(), Some("scope rejected"));
    }

    #[test]
    fn stale_completion_is_not_reported_as_synchronized() {
        let processed = process_targets(
            vec![pending(r"D:\Music\Album", 41)],
            |_| Ok(()),
            |_| Ok(false),
            |_, _| panic!("a successful bridge call must not be deferred"),
        );

        assert!(processed.completed_directories.is_empty());
        assert!(processed.first_error.is_none());
    }

    #[test]
    fn retry_metadata_failure_still_allows_the_next_folder_to_complete() {
        let attempts = std::cell::RefCell::new(Vec::new());
        let processed = process_targets(
            vec![
                pending(r"D:\Music\First", 1),
                pending(r"D:\Music\Second", 2),
            ],
            |target| {
                attempts.borrow_mut().push(target.directory.clone());
                if target.directory.ends_with("First") {
                    Err("bridge busy".to_owned())
                } else {
                    Ok(())
                }
            },
            |_| Ok(true),
            |_, _| Err("state unavailable".to_owned()),
        );

        assert_eq!(
            attempts.into_inner(),
            vec![r"D:\Music\First", r"D:\Music\Second"]
        );
        assert!(
            processed
                .completed_directories
                .contains(&normalized_directory(r"D:\Music\Second"))
        );
        assert_eq!(
            processed.first_error.as_deref(),
            Some("bridge busy Aurora also could not update the retry metadata: state unavailable")
        );
    }

    #[test]
    fn coordinator_gate_serializes_concurrent_workers() {
        let coordinator = Arc::new(LibrarySyncCoordinator::default());
        let start = Arc::new(Barrier::new(5));
        let active = Arc::new(AtomicUsize::new(0));
        let maximum = Arc::new(AtomicUsize::new(0));
        let mut workers = Vec::new();

        for _ in 0..4 {
            let coordinator = Arc::clone(&coordinator);
            let start = Arc::clone(&start);
            let active = Arc::clone(&active);
            let maximum = Arc::clone(&maximum);
            workers.push(thread::spawn(move || {
                start.wait();
                coordinator.serialize_bridge_work(|| {
                    let now_active = active.fetch_add(1, Ordering::SeqCst) + 1;
                    maximum.fetch_max(now_active, Ordering::SeqCst);
                    thread::sleep(Duration::from_millis(5));
                    active.fetch_sub(1, Ordering::SeqCst);
                });
            }));
        }

        start.wait();
        for worker in workers {
            worker.join().expect("serialized worker");
        }
        assert_eq!(maximum.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn tag_edit_gate_orders_write_bridge_projection_and_tokens() {
        let coordinator = Arc::new(LibrarySyncCoordinator::default());
        let first_inside = Arc::new(Barrier::new(2));
        let release_first = Arc::new(Barrier::new(2));
        let second_started = Arc::new(Barrier::new(2));
        let projection = Arc::new(AtomicUsize::new(0));
        let steps = Arc::new(Mutex::new(Vec::new()));

        let first = {
            let coordinator = Arc::clone(&coordinator);
            let first_inside = Arc::clone(&first_inside);
            let release_first = Arc::clone(&release_first);
            let projection = Arc::clone(&projection);
            let steps = Arc::clone(&steps);
            thread::spawn(move || {
                let ((), token) = coordinator.serialize_tag_edit(|| {
                    steps.lock().expect("steps").push("a-write");
                    first_inside.wait();
                    release_first.wait();
                    steps.lock().expect("steps").push("a-bridge");
                    projection.store(1, Ordering::SeqCst);
                    steps.lock().expect("steps").push("a-project");
                });
                token
            })
        };

        first_inside.wait();
        let second = {
            let coordinator = Arc::clone(&coordinator);
            let second_started = Arc::clone(&second_started);
            let projection = Arc::clone(&projection);
            let steps = Arc::clone(&steps);
            thread::spawn(move || {
                second_started.wait();
                let ((), token) = coordinator.serialize_tag_edit(|| {
                    steps.lock().expect("steps").push("b-write");
                    steps.lock().expect("steps").push("b-bridge");
                    projection.store(2, Ordering::SeqCst);
                    steps.lock().expect("steps").push("b-project");
                });
                token
            })
        };
        second_started.wait();

        assert!(coordinator.edit_gate.try_lock().is_err());
        assert_eq!(projection.load(Ordering::SeqCst), 0);
        release_first.wait();

        let first_token = first.join().expect("first edit");
        let second_token = second.join().expect("second edit");
        assert!(first_token < second_token);
        assert_eq!(projection.load(Ordering::SeqCst), 2);
        assert_eq!(
            *steps.lock().expect("steps"),
            vec![
                "a-write",
                "a-bridge",
                "a-project",
                "b-write",
                "b-bridge",
                "b-project",
            ]
        );
    }

    #[test]
    fn background_reconciliation_never_holds_the_foreground_edit_gate() {
        let coordinator = Arc::new(LibrarySyncCoordinator::default());
        let background_inside = Arc::new(Barrier::new(2));
        let release_background = Arc::new(Barrier::new(2));

        let background = {
            let coordinator = Arc::clone(&coordinator);
            let background_inside = Arc::clone(&background_inside);
            let release_background = Arc::clone(&release_background);
            thread::spawn(move || {
                let token = coordinator.reserve_background_projection_token();
                coordinator.serialize_bridge_work(|| {
                    background_inside.wait();
                    release_background.wait();
                });
                token
            })
        };

        background_inside.wait();
        let ((), edit_token) = coordinator.serialize_tag_edit(|| ());
        assert!(coordinator.bridge_gate.try_lock().is_err());
        assert!(coordinator.edit_gate.try_lock().is_ok());
        release_background.wait();

        let background_token = background.join().expect("background reconciliation");
        assert!(background_token < edit_token);
    }

    #[test]
    fn background_sync_yields_while_tag_edit_is_active_and_tracks_foreground_busy() {
        let coordinator = Arc::new(LibrarySyncCoordinator::default());
        assert!(!coordinator.foreground_busy());
        assert!(!coordinator.tag_edit_active());

        let inside_edit = Arc::new(Barrier::new(2));
        let release_edit = Arc::new(Barrier::new(2));
        let worker = {
            let coordinator = Arc::clone(&coordinator);
            let inside_edit = Arc::clone(&inside_edit);
            let release_edit = Arc::clone(&release_edit);
            thread::spawn(move || {
                coordinator.serialize_tag_edit(|| {
                    inside_edit.wait();
                    release_edit.wait();
                });
            })
        };

        inside_edit.wait();
        assert!(coordinator.foreground_busy());
        assert!(coordinator.tag_edit_active());
        let yielded = coordinator.background_bridge_work(|| Ok::<(), String>(()));
        assert!(
            yielded.is_err(),
            "background sync must yield during tag edit"
        );
        assert!(
            coordinator
                .background_bridge_work_with_policy(true, || Ok::<(), String>(()))
                .is_ok(),
            "in-edit deletion sync is still allowed"
        );
        release_edit.wait();
        worker.join().expect("edit worker");

        assert!(!coordinator.foreground_busy());
        assert!(!coordinator.tag_edit_active());
        assert!(
            coordinator
                .background_bridge_work(|| Ok::<(), String>(()))
                .is_ok()
        );
    }
}
