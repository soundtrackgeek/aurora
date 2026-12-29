mod album_naming;
mod album_rank;
mod artist_discovery;
mod artist_identity;
mod artwork;
mod assistant;
mod audio_settings;
mod catalog;
mod catalog_trace;
mod catalog_view;
mod chart_identity;
mod chart_song_match;
mod charts;
mod child_lifetime;
mod connections;
mod control;
mod cover_cache;
mod cover_protocol;
mod curation;
mod curation_store;
mod desktop_reveal;
mod device_mode;
mod disc_totals;
mod explorer;
mod fanart;
mod file_observations;
mod genre_check;
mod genre_rule;
mod genres;
mod hidden_favorites;
mod history;
mod hot_100;
mod id3_write;
mod inbox;
mod jev;
mod laptop_mode;
mod lastfm;
mod library_bridge;
mod library_naming;
mod library_plays;
mod library_rename;
mod library_sync;
mod live_genres;
mod mcp;
mod media_controls;
mod musicbrainz;
mod native_events;
mod own_catalog_imports;
mod pcm_buffer;
mod peak_limiter;
mod playback;
mod playback_persistence;
mod playlist_authoring;
mod playlists;
mod publishers;
mod rating_missions;
mod ratings;
mod remote_affinity;
mod replay_gain;
mod rym_genres;
mod saved_views;
mod shortcuts;
mod single_instance;
mod singles;
mod snapshot_io;
mod sonic;
mod sonic_album_sides;
mod sonic_albums;
mod sonic_atlas;
mod sonic_gain;
mod sonic_index;
mod sonic_journey;
#[cfg(test)]
mod sonic_performance;
mod sonic_worlds;
mod sound_catalog;
mod sound_descriptors;
mod sound_map;
mod sound_tools;
mod state_store;
mod state_sync;
mod tag_model;
mod tagging;
mod timing;
mod tonehavn;
mod tonight;
mod track_deletion;
mod vibe;
mod waveform;
mod years;

use audio_settings::{AudioSettingsRequest, AudioSettingsStatus, AudioSettingsStore};
use catalog::{LibrarySnapshot, TrackReference, TrackSummary};
use charts::{
    CatalogChartRankRequest, CatalogChartRankings, ChartItemDetail, ChartItemDetailRequest,
    ChartPage, ChartPageRequest,
};
use curation::{ArtistDecisionRequest, CurationExportResult, ReleaseDecisionRequest};
use explorer::{
    AlbumDetail, AlbumPage, AlbumPageRequest, ArtistDetail, ArtistPage, ArtistPageRequest,
    TrackPage, TrackPageRequest,
};
use genres::{GenreDetail, GenreQueueRequest, GenreSummary};
use history::{
    HistoryPage, HistoryPageRequest, HistoryReport, HistoryReportRequest, HistoryStore,
    TrackHistoryInsight,
};
use inbox::{
    DiscogsCredentialsRequest, InboxBatchRenameRequest, InboxBatchRenameResult,
    InboxConvertRequest, InboxConvertResult, InboxCoverEmbedRequest, InboxCoverEmbedResult,
    InboxRenameRequest, InboxRenameResult, InboxRuntime, InboxSettingsStatus, InboxSnapshot,
    InboxTagApplyRequest, InboxTagApplyResult, InboxTrackTotalsRequest, InboxTrackTotalsResult,
    ReleaseCandidateDetail, ReleaseDetailRequest, ReleaseSearchRequest, ReleaseSearchResult,
};
use laptop_mode::{LaptopModeRuntime, LaptopModeStatus};
use lastfm::{AlbumPopularity, LastFmCredentialsRequest};
use library_bridge::{
    apply_library_intake_batch, library_bridge_capabilities, preview_library_intake_batch,
    preview_library_intake_selection, preview_library_move_to_inbox, select_library_intake_folder,
};
use library_sync::{CatalogSync, LibrarySyncCoordinator};
use musicbrainz::{ArtistIntelligence, ArtistReviewPage, ArtistReviewPageRequest};
use playback::{PlaybackCatalogRebind, PlaybackRuntime, PlaybackSnapshot, RepeatMode};
use publishers::{PublisherDetail, PublisherOverview, PublisherQueueRequest};
use ratings::{
    CompletionKind, RatingAlbumPage, RatingAlbumQueueRequest, RatingCollectionRequest,
    RatingsOverview,
};
use state_store::{LibrarySyncFolder, StateStore};
use std::sync::Mutex;
use tag_model::{
    EditableTagField, EditableTagValues, TagEditRequest, TagEditorTarget, TagEditorUpdateRequest,
    TagEditorUpdateResult,
};
use tagging::{TagReconciliationReport, TagService, TrackTagSnapshot};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_dialog::DialogExt;
use waveform::{FileSignature, WaveformSnapshot, WaveformStore, WaveformWorkCoordinator};
use years::{YearDetail, YearOverview, YearQueueRequest, YearSelection};

type PlaybackState = Mutex<PlaybackRuntime>;
type TagState = Mutex<TagService>;
type LaptopState = Mutex<LaptopModeRuntime>;
type WaveformState = Mutex<WaveformStore>;
type GlobalShortcutState = Mutex<shortcuts::GlobalShortcutRuntime>;
type InboxState = Mutex<InboxRuntime>;
type ArtworkSelectionState = Mutex<artwork::ArtworkSelectionRegistry>;

#[derive(serde::Deserialize)]
#[serde(
    tag = "source",
    rename_all = "lowercase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
enum AlbumCoverPickerRequest {
    Library { target: TagEditorTarget },
    Inbox { album_path: String },
}

const PLAYBACK_LOCK_STALL_REPORT: std::time::Duration = std::time::Duration::from_secs(5);

async fn with_playback<T: Send + 'static>(
    app: AppHandle,
    name: &'static str,
    operation: impl FnOnce(&mut PlaybackRuntime) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let mut timing = timing::Span::new(name, "");
    timing.stage("worker_queue");
    tauri::async_runtime::spawn_blocking(move || {
        timing.stage("playback_lock_wait");
        let state = app.state::<PlaybackState>();
        let started = std::time::Instant::now();
        let mut reported = false;
        let mut runtime = loop {
            match state.try_lock() {
                Ok(runtime) => break runtime,
                Err(std::sync::TryLockError::Poisoned(_)) => {
                    return Err("Aurora's playback engine stopped unexpectedly.".to_owned());
                }
                Err(std::sync::TryLockError::WouldBlock) => {
                    // Watchdog: leave a trace in the timing log when another
                    // playback call has been holding the lock for too long.
                    if !reported && started.elapsed() >= PLAYBACK_LOCK_STALL_REPORT {
                        reported = true;
                        timing.note("playback lock held by another call for over 5s");
                    }
                    std::thread::sleep(std::time::Duration::from_millis(2));
                }
            }
        };
        timing.stage("playback_lock_held");
        let result = operation(&mut runtime);
        drop(runtime);
        timing.finish(result.is_ok());
        result
    })
    .await
    .map_err(|error| format!("Aurora's playback worker stopped unexpectedly: {error}"))?
}

fn flush_playback_for_exit(app: &AppHandle) -> Result<(), String> {
    let pending = {
        let state = app.state::<PlaybackState>();
        let mut runtime = state
            .lock()
            .map_err(|_| "Aurora's playback engine stopped unexpectedly.".to_owned())?;
        runtime.prepare_for_shutdown()?
    };
    if let Err(error) = pending.flush(std::time::Duration::from_secs(30)) {
        cancel_playback_shutdown(app.clone())?;
        return Err(error);
    }
    // Remote mirroring is independent of the playback lock and local durability.
    let _ = app.state::<HistoryStore>().publish_if_due(true);
    Ok(())
}

#[tauri::command]
async fn prepare_playback_shutdown(app: AppHandle) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || flush_playback_for_exit(&app))
        .await
        .map_err(|error| format!("Aurora's playback save worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
fn restart_after_update(app: AppHandle) {
    app.restart();
}

#[tauri::command]
fn cancel_playback_shutdown(app: AppHandle) -> Result<(), String> {
    app.state::<PlaybackState>()
        .lock()
        .map_err(|_| "Aurora's playback engine stopped unexpectedly.".to_owned())?
        .cancel_shutdown();
    Ok(())
}

fn show_playback_save_error(app: &AppHandle, error: String) {
    app.dialog().message(format!(
        "Aurora stayed open to keep pending listening history and playback state. {error} Close the window again after storage recovers."
    )).title("Playback updates are still pending").show(|_| {});
}

async fn with_playback_snapshot(
    app: AppHandle,
    name: &'static str,
    operation: impl FnOnce(&mut PlaybackRuntime) -> Result<PlaybackSnapshot, String> + Send + 'static,
) -> Result<PlaybackSnapshot, String> {
    let publish_app = app.clone();
    let snapshot = with_playback(app, name, operation).await?;
    media_controls::publish(&publish_app, &snapshot);
    Ok(snapshot)
}

#[tauri::command]
async fn inbox_snapshot(app: AppHandle) -> Result<InboxSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<InboxState>();
        state
            .lock()
            .map_err(|_| "Aurora's Inbox stopped unexpectedly.".to_owned())?
            .scan()
    })
    .await
    .map_err(|error| format!("Aurora's Inbox scan stopped unexpectedly: {error}"))?
}

#[tauri::command]
fn inbox_settings(app: AppHandle) -> Result<InboxSettingsStatus, String> {
    app.state::<InboxState>()
        .lock()
        .map_err(|_| "Aurora's Inbox stopped unexpectedly.".to_owned())
        .map(|runtime| runtime.status())
}

#[tauri::command]
async fn select_inbox_monitor_folder(app: AppHandle) -> Result<Option<String>, String> {
    library_bridge::select_library_intake_folder(app).await
}

#[tauri::command]
fn add_inbox_monitor_folder(app: AppHandle, folder: String) -> Result<InboxSettingsStatus, String> {
    app.state::<InboxState>()
        .lock()
        .map_err(|_| "Aurora's Inbox stopped unexpectedly.".to_owned())?
        .add_folder(folder)
}

#[tauri::command]
fn remove_inbox_monitor_folder(
    app: AppHandle,
    folder: String,
) -> Result<InboxSettingsStatus, String> {
    app.state::<InboxState>()
        .lock()
        .map_err(|_| "Aurora's Inbox stopped unexpectedly.".to_owned())?
        .remove_folder(&folder)
}

#[tauri::command]
fn update_discogs_credentials(
    app: AppHandle,
    request: DiscogsCredentialsRequest,
) -> Result<InboxSettingsStatus, String> {
    inbox::save_discogs_credentials(request)?;
    inbox_settings(app)
}

#[tauri::command]
fn update_last_fm_credentials(
    app: AppHandle,
    request: LastFmCredentialsRequest,
) -> Result<InboxSettingsStatus, String> {
    lastfm::save_credentials(request)?;
    inbox_settings(app)
}

#[tauri::command]
fn update_musicbrainz_retries(app: AppHandle, retries: u8) -> Result<InboxSettingsStatus, String> {
    app.state::<InboxState>()
        .lock()
        .map_err(|_| "Aurora's Inbox stopped unexpectedly.".to_owned())?
        .set_musicbrainz_retries(retries)
}

fn musicbrainz_retries(app: &AppHandle) -> Result<u8, String> {
    app.state::<InboxState>()
        .lock()
        .map_err(|_| "Aurora's Inbox stopped unexpectedly.".to_owned())
        .map(|runtime| runtime.musicbrainz_retries())
}

#[tauri::command]
async fn search_inbox_releases(
    app: AppHandle,
    request: ReleaseSearchRequest,
) -> Result<ReleaseSearchResult, String> {
    let retries = musicbrainz_retries(&app)?;
    tauri::async_runtime::spawn_blocking(move || inbox::search_releases(request, retries))
        .await
        .map_err(|error| format!("Aurora's metadata search stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn inbox_release_detail(
    app: AppHandle,
    request: ReleaseDetailRequest,
) -> Result<ReleaseCandidateDetail, String> {
    let retries = musicbrainz_retries(&app)?;
    tauri::async_runtime::spawn_blocking(move || inbox::release_detail(request, retries))
        .await
        .map_err(|error| format!("Aurora's release lookup stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn apply_inbox_tags(
    app: AppHandle,
    request: InboxTagApplyRequest,
) -> Result<InboxTagApplyResult, String> {
    connections::require_music_writes()?;
    let monitored_roots = app
        .state::<InboxState>()
        .lock()
        .map_err(|_| "Aurora's Inbox stopped unexpectedly.".to_owned())?
        .monitored_roots();
    let cover = artwork::selected_cover(&app, request.artwork_token.as_deref())?;
    let recovery_root = app
        .path()
        .app_data_dir()
        .map_err(|error| format!("Aurora could not locate its Inbox recovery folder: {error}"))?
        .join("inbox-recovery");
    tauri::async_runtime::spawn_blocking(move || {
        inbox::apply_tags(request, cover.as_ref(), &recovery_root, &monitored_roots)
    })
    .await
    .map_err(|error| format!("Aurora's Inbox tag worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn fill_inbox_track_totals(
    app: AppHandle,
    request: InboxTrackTotalsRequest,
) -> Result<InboxTrackTotalsResult, String> {
    connections::require_music_writes()?;
    let monitored_roots = app
        .state::<InboxState>()
        .lock()
        .map_err(|_| "Aurora's Inbox stopped unexpectedly.".to_owned())?
        .monitored_roots();
    let recovery_root = app
        .path()
        .app_data_dir()
        .map_err(|error| format!("Aurora could not locate its Inbox recovery folder: {error}"))?
        .join("inbox-recovery");
    tauri::async_runtime::spawn_blocking(move || {
        inbox::fill_track_totals(request, &monitored_roots, &recovery_root)
    })
    .await
    .map_err(|error| format!("Aurora's Inbox track-total worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn select_album_cover_image(
    app: AppHandle,
    request: AlbumCoverPickerRequest,
) -> Result<Option<artwork::SelectedArtwork>, String> {
    let directory = match request {
        AlbumCoverPickerRequest::Library { target } => {
            let state = app.state::<TagState>();
            let service = state
                .lock()
                .map_err(|_| "Aurora's tag reader stopped unexpectedly.".to_owned())?;
            service.editor_album_directory(&target)?
        }
        AlbumCoverPickerRequest::Inbox { album_path } => app
            .state::<InboxState>()
            .lock()
            .map_err(|_| "Aurora's Inbox stopped unexpectedly.".to_owned())?
            .resolve_album_directory(&album_path)?,
    };
    let selected = app
        .dialog()
        .file()
        .set_title("Choose an album cover")
        .set_directory(&directory)
        .add_filter("Images", &["jpg", "jpeg", "png", "gif", "bmp", "webp"])
        .blocking_pick_file();
    selected
        .map(|path| {
            let path = path
                .into_path()
                .map_err(|error| format!("Aurora could not read the selected image: {error}"))?;
            artwork::register_selected_artwork(&app, path)
        })
        .transpose()
}

#[tauri::command]
async fn select_inbox_cover_image(
    app: AppHandle,
    start_directory: Option<String>,
) -> Result<Option<String>, String> {
    let mut dialog = app
        .dialog()
        .file()
        .set_title("Choose an album cover")
        .add_filter("Images", &["jpg", "jpeg", "png", "gif", "bmp", "webp"]);
    // Open in the album's own folder, where a loose cover image usually sits.
    if let Some(directory) = start_directory
        .map(std::path::PathBuf::from)
        .filter(|path| path.is_dir())
    {
        dialog = dialog.set_directory(directory);
    }
    let selected = dialog.blocking_pick_file();
    selected
        .map(|path| {
            path.into_path()
                .map_err(|error| format!("Aurora could not read the selected image: {error}"))?
                .into_os_string()
                .into_string()
                .map_err(|_| "The selected image path is not valid Unicode.".to_owned())
        })
        .transpose()
}

#[tauri::command]
async fn embed_inbox_album_cover(
    app: AppHandle,
    request: InboxCoverEmbedRequest,
) -> Result<InboxCoverEmbedResult, String> {
    connections::require_music_writes()?;
    let monitored_roots = app
        .state::<InboxState>()
        .lock()
        .map_err(|_| "Aurora's Inbox stopped unexpectedly.".to_owned())?
        .monitored_roots();
    tauri::async_runtime::spawn_blocking(move || {
        inbox::embed_album_cover(request, &monitored_roots)
    })
    .await
    .map_err(|error| format!("Aurora's embedded-cover worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn rename_inbox_album(
    app: AppHandle,
    request: InboxRenameRequest,
) -> Result<InboxRenameResult, String> {
    connections::require_music_writes()?;
    let monitored_roots = app
        .state::<InboxState>()
        .lock()
        .map_err(|_| "Aurora's Inbox stopped unexpectedly.".to_owned())?
        .monitored_roots();
    tauri::async_runtime::spawn_blocking(move || inbox::rename_album(request, &monitored_roots))
        .await
        .map_err(|error| format!("Aurora's Inbox rename worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn rename_inbox_albums(
    app: AppHandle,
    request: InboxBatchRenameRequest,
) -> Result<InboxBatchRenameResult, String> {
    connections::require_music_writes()?;
    let monitored_roots = app
        .state::<InboxState>()
        .lock()
        .map_err(|_| "Aurora's Inbox stopped unexpectedly.".to_owned())?
        .monitored_roots();
    tauri::async_runtime::spawn_blocking(move || inbox::rename_albums(request, &monitored_roots))
        .await
        .map_err(|error| format!("Aurora's Inbox rename worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn convert_inbox_lossless(
    app: AppHandle,
    request: InboxConvertRequest,
) -> Result<InboxConvertResult, String> {
    connections::require_music_writes()?;
    let monitored_roots = app
        .state::<InboxState>()
        .lock()
        .map_err(|_| "Aurora's Inbox stopped unexpectedly.".to_owned())?
        .monitored_roots();
    tauri::async_runtime::spawn_blocking(move || {
        inbox::convert_lossless_album(request, &monitored_roots)
    })
    .await
    .map_err(|error| format!("Aurora's Inbox converter stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn library_snapshot(app: AppHandle) -> Result<LibrarySnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<StateStore>();
        catalog::load_default_snapshot(&store)
    })
    .await
    .map_err(|error| format!("The catalog worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
fn acknowledge_catalog_revision(app: AppHandle, revision: String) {
    app.state::<native_events::NativeBackgroundTasks>()
        .acknowledge_catalog(revision);
}

#[tauri::command]
async fn catalog_revision() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(catalog::completed_import_revision)
        .await
        .map_err(|error| format!("The catalog revision worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn list_music_library_playlists() -> Result<Vec<playlists::SavedPlaylistSummary>, String> {
    tauri::async_runtime::spawn_blocking(playlists::list)
        .await
        .map_err(|error| format!("The playlist worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn music_library_playlist(
    app: AppHandle,
    id: i64,
    after: Option<i64>,
    expected_revision: Option<String>,
    shuffle_seed: Option<i64>,
) -> Result<playlists::SavedPlaylistDetail, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<StateStore>();
        playlists::detail(
            id,
            &store,
            after,
            expected_revision.as_deref(),
            shuffle_seed,
        )
    })
    .await
    .map_err(|error| format!("The playlist worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn artist_tracks(app: AppHandle, artist: String) -> Result<Vec<TrackSummary>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<StateStore>();
        catalog::load_artist_tracks(artist, &store)
    })
    .await
    .map_err(|error| format!("The artist worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn search_tracks(app: AppHandle, query: String) -> Result<Vec<TrackSummary>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<StateStore>();
        catalog::load_search_tracks(query, &store)
    })
    .await
    .map_err(|error| format!("The search worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn explore_tracks(
    app: AppHandle,
    request: TrackPageRequest,
    local_only: Option<bool>,
) -> Result<TrackPage, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<StateStore>();
        let registered_plays = app.state::<HistoryStore>().registered_plays_by_track()?;
        explorer::load_track_page(
            request,
            &store,
            local_only.unwrap_or(false),
            &registered_plays,
        )
    })
    .await
    .map_err(|error| format!("The track explorer stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn explore_albums(
    app: AppHandle,
    request: AlbumPageRequest,
    local_only: Option<bool>,
) -> Result<AlbumPage, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<StateStore>();
        explorer::load_album_page(request, &store, local_only.unwrap_or(false))
    })
    .await
    .map_err(|error| format!("The album explorer stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn explore_artists(
    app: AppHandle,
    request: ArtistPageRequest,
    local_only: Option<bool>,
) -> Result<ArtistPage, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<StateStore>();
        let mut page = explorer::load_artist_page(request, &store, local_only.unwrap_or(false))?;
        let history = app.state::<HistoryStore>();
        let insights = history.artist_insights()?;
        for artist in &mut page.items {
            if let Some(insight) = insights.get(&history::artist_identity(&artist.id)) {
                artist.play_count = Some(insight.plays);
                artist.last_played_at_ms = insight.last_played_at_ms;
            } else {
                artist.play_count = Some(0);
                artist.last_played_at_ms = None;
            }
        }
        Ok(page)
    })
    .await
    .map_err(|error| format!("The artist explorer stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn album_detail(
    app: AppHandle,
    album_id: String,
    local_only: Option<bool>,
) -> Result<AlbumDetail, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<StateStore>();
        let mut span = timing::Span::new("album_detail", &album_id);
        let mut detail = if local_only.unwrap_or(false) {
            span.stage("local_catalog");
            explorer::load_local_album_detail(album_id, &store)?
        } else {
            span.stage("live_file_refresh");
            explorer::load_album_detail(album_id, &store)?
        };
        detail.popularity =
            lastfm::cached_album_popularity(&detail.album.artist, &detail.tracks, &store);
        span.finish(true);
        Ok(detail)
    })
    .await
    .map_err(|error| format!("The album detail worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn album_year_ranks(
    app: AppHandle,
    album_ids: Vec<String>,
) -> Result<std::collections::HashMap<String, Option<u32>>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<StateStore>();
        explorer::load_album_year_ranks(album_ids, &store)
    })
    .await
    .map_err(|error| format!("The album rank worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn album_ranks(
    app: AppHandle,
    album_ids: Vec<String>,
) -> Result<std::collections::HashMap<String, album_rank::AlbumRanks>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<StateStore>();
        explorer::load_album_ranks(album_ids, &store)
    })
    .await
    .map_err(|error| format!("The album rank worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn album_popularity(app: AppHandle, album_id: String) -> Result<AlbumPopularity, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<StateStore>();
        let detail = explorer::load_local_album_detail(album_id, &store)?;
        Ok(lastfm::refresh_album_popularity(
            &detail.album.artist,
            &detail.tracks,
            &store,
        ))
    })
    .await
    .map_err(|error| format!("The Last.fm album worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn track_popularity(
    app: AppHandle,
    artist: String,
    title: String,
) -> Result<lastfm::TrackPopularity, String> {
    tauri::async_runtime::spawn_blocking(move || {
        lastfm::refresh_track_popularity(&artist, &title, &app.state::<StateStore>())
    })
    .await
    .map_err(|error| format!("The Last.fm track worker stopped unexpectedly: {error}"))?
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct TrackDeletionResult {
    deleted_track_keys: Vec<String>,
    failures: Vec<TrackDeletionFailure>,
    #[serde(skip_serializing_if = "Option::is_none")]
    catalog_sync: Option<library_sync::CatalogSync>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct TrackDeletionFailure {
    track_key: String,
    title: String,
    message: String,
}

#[tauri::command]
async fn delete_album_track(
    app: AppHandle,
    album_id: String,
    track_references: Vec<TrackReference>,
) -> Result<TrackDeletionResult, String> {
    connections::require_music_writes()?;
    tauri::async_runtime::spawn_blocking(move || {
        let coordinator = app.state::<LibrarySyncCoordinator>();
        let (result, projection_token) = coordinator.serialize_tag_edit(|| {
            if track_references.is_empty() || track_references.len() > 100 {
                return Err("Choose between 1 and 100 album tracks to delete.".to_owned());
            }
            let store = app.state::<StateStore>();
            let mut resolved_tracks = Vec::with_capacity(track_references.len());
            let mut seen = std::collections::HashSet::new();
            for reference in track_references {
                let resolved = catalog::resolve_track(&reference.id, &reference.track_key, &store)?;
                if resolved.summary.album_id.as_deref() != Some(album_id.as_str()) {
                    return Err(
                        "Every selected track must still belong to the open album.".to_owned()
                    );
                }
                if !seen.insert(resolved.summary.track_key.clone()) {
                    return Err("The track deletion selection contains a duplicate MP3.".to_owned());
                }
                resolved_tracks.push(resolved);
            }
            let changed_files = resolved_tracks
                .iter()
                .map(|resolved| {
                    (
                        resolved.summary.directory.clone(),
                        resolved.summary.filename.clone(),
                    )
                })
                .collect::<Vec<_>>();

            // Queue every selected file before the destructive filesystem step. If Aurora exits
            // after any deletion, the next background retry still tells Music Library about it.
            store.queue_library_file_syncs(&changed_files)?;
            let mut deleted_track_keys = Vec::with_capacity(resolved_tracks.len());
            let mut failures = Vec::new();
            let mut changed_directories = std::collections::HashSet::new();
            for resolved in resolved_tracks {
                match track_deletion::remove_verified_mp3(&resolved.audio_path) {
                    Ok(()) => {
                        if let Err(message) = file_observations::record_deleted(&store, &resolved.summary) {
                            failures.push(TrackDeletionFailure {
                                track_key: resolved.summary.track_key.clone(),
                                title: resolved.summary.title.clone(),
                                message: format!("The MP3 was deleted, but its local correction could not be saved: {message}"),
                            });
                        }
                        deleted_track_keys.push(resolved.summary.track_key);
                        changed_directories.insert(resolved.summary.directory);
                    }
                    Err(message) => failures.push(TrackDeletionFailure {
                        track_key: resolved.summary.track_key,
                        title: resolved.summary.title,
                        message,
                    }),
                }
            }

            let catalog_sync = if changed_directories.is_empty() {
                None
            } else {
                let changed_directories = changed_directories.into_iter().collect::<Vec<_>>();
                Some(
                    coordinator
                        .sync_directories(&app, &changed_directories)
                        .catalog_sync,
                )
            };
            Ok::<TrackDeletionResult, String>(TrackDeletionResult {
                deleted_track_keys,
                failures,
                catalog_sync,
            })
        });
        let mut result = result?;
        if let Some(sync) = &mut result.catalog_sync {
            sync.projection_token = Some(projection_token);
        }
        Ok(result)
    })
    .await
    .map_err(|error| format!("The track deletion worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn artist_detail(app: AppHandle, artist: String) -> Result<ArtistDetail, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<StateStore>();
        explorer::load_artist_detail(artist, &store)
    })
    .await
    .map_err(|error| format!("The artist detail worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn artist_identity_for_album(album_id: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || artist_identity::album_reference(&album_id))
        .await
        .map_err(|_| "The artist identity worker stopped.".to_owned())?
}

#[tauri::command]
async fn artist_discovery(
    app: AppHandle,
    artist: String,
    refresh: bool,
) -> Result<artist_discovery::ArtistDiscovery, String> {
    tauri::async_runtime::spawn_blocking(move || {
        artist_discovery::load(&artist, refresh, &app.state::<StateStore>())
    })
    .await
    .map_err(|_| "The artist discovery worker stopped.".to_owned())?
}

#[tauri::command]
async fn artist_artwork(
    app: AppHandle,
    artist: String,
    refresh: bool,
) -> Result<fanart::ArtistArtwork, String> {
    tauri::async_runtime::spawn_blocking(move || {
        fanart::load(&artist, refresh, &app.state::<StateStore>())
    })
    .await
    .map_err(|_| "The artist artwork worker stopped.".to_owned())?
}

#[tauri::command]
async fn artist_listening(
    app: AppHandle,
    artist: String,
) -> Result<history::ArtistListening, String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<HistoryStore>().artist_listening(&artist)
    })
    .await
    .map_err(|_| "The artist history worker stopped.".to_owned())?
}

#[tauri::command]
async fn disc_total_scan_status() -> Result<disc_totals::ScanStatus, String> {
    tauri::async_runtime::spawn_blocking(disc_totals::status)
        .await
        .map_err(|_| "The Disc Total status worker stopped.".to_owned())?
}

#[tauri::command]
fn fanart_settings() -> fanart::Status {
    fanart::status()
}

#[tauri::command]
fn open_music_library_album(album_id: String) -> Result<(), String> {
    if album_id.trim().is_empty() || album_id.len() > 2048 || album_id.chars().any(char::is_control)
    {
        return Err("Choose a valid Music Library album.".into());
    }
    let mut url = url::Url::parse("musiclibrary://album/").map_err(|error| error.to_string())?;
    url.path_segments_mut()
        .map_err(|_| "Could not open the Music Library album.".to_owned())?
        .pop_if_empty()
        .push(&album_id);
    url.query_pairs_mut()
        .append_pair("request", &uuid::Uuid::new_v4().to_string());
    tauri_plugin_opener::open_url(url.as_str(), None::<&str>).map_err(|_| {
        "Could not open Music Library. Install Music Library 0.220.0 or later on this computer."
            .into()
    })
}

#[tauri::command]
fn open_artist_link(url: String) -> Result<(), String> {
    artist_discovery::open_link(&url)
}

#[tauri::command]
fn update_fanart_credentials(
    request: fanart::CredentialsRequest,
) -> Result<fanart::Status, String> {
    fanart::save(request)
}

#[tauri::command]
async fn genre_index(app: AppHandle) -> Result<Vec<GenreSummary>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let history = app.state::<HistoryStore>();
        let store = app.state::<StateStore>();
        genres::load_genre_index(&history, &store)
    })
    .await
    .map_err(|error| format!("The genre-atlas worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn genre_names(app: AppHandle) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<StateStore>();
        genres::load_genre_names(&store)
    })
    .await
    .map_err(|error| format!("The genre-suggestion worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn genre_detail(app: AppHandle, genre: String) -> Result<GenreDetail, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let history = app.state::<HistoryStore>();
        let store = app.state::<StateStore>();
        genres::load_genre_detail(genre, &history, &store)
    })
    .await
    .map_err(|error| format!("The genre-detail worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn genre_queue_tracks(
    app: AppHandle,
    request: GenreQueueRequest,
) -> Result<Vec<TrackSummary>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let history = app.state::<HistoryStore>();
        let store = app.state::<StateStore>();
        genres::load_genre_queue(request, &history, &store)
    })
    .await
    .map_err(|error| format!("The genre-queue worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn sonic_matches(
    app: AppHandle,
    request: sonic::SonicRequest,
) -> Result<sonic::SonicResponse, String> {
    tauri::async_runtime::spawn_blocking(move || sonic::query(request, &app.state::<StateStore>()))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn sonic_worlds(
    app: AppHandle,
    request: sonic_worlds::WorldRequest,
) -> Result<sonic_worlds::WorldResponse, String> {
    tauri::async_runtime::spawn_blocking(move || {
        sonic_worlds::query(request, &app.state::<StateStore>())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn sonic_album_matches(
    app: AppHandle,
    request: sonic_albums::SonicAlbumRequest,
) -> Result<sonic_albums::SonicAlbumMatches, String> {
    tauri::async_runtime::spawn_blocking(move || {
        sonic::album_query(request, &app.state::<StateStore>())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn sonic_album_sides(
    app: AppHandle,
    request: sonic_album_sides::AlbumSidesRequest,
) -> Result<sonic_album_sides::AlbumSidesResponse, String> {
    tauri::async_runtime::spawn_blocking(move || {
        sonic::album_sides_query(request, &app.state::<StateStore>())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn sonic_journey(
    app: AppHandle,
    request: sonic_journey::JourneyRequest,
) -> Result<sonic_journey::JourneyResponse, String> {
    tauri::async_runtime::spawn_blocking(move || {
        sonic::journey_query(request, &app.state::<StateStore>())
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn sonic_journey_search(
    app: AppHandle,
    text: String,
) -> Result<Vec<sonic_journey::JourneyTrack>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        sonic::journey_search(&text, &app.state::<StateStore>())
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn sonic_save_journey(
    app: AppHandle,
    input: sonic_journey::SaveJourneyRequest,
) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        sonic::validate_journey_save(&input, &app.state::<StateStore>())?;
        app.state::<LibrarySyncCoordinator>()
            .serialize_bridge_work(|| library_bridge::save_sonic_journey(&app, input))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn sonic_analyze_seed(
    app: AppHandle,
    track_key: String,
) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let coordinator = app.state::<LibrarySyncCoordinator>();
        coordinator.serialize_bridge_work(|| library_bridge::analyze_sonic_seed(&app, &track_key))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn year_overview() -> Result<YearOverview, String> {
    tauri::async_runtime::spawn_blocking(years::load_year_overview)
        .await
        .map_err(|error| format!("The Years overview worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn year_detail(selection: YearSelection) -> Result<YearDetail, String> {
    tauri::async_runtime::spawn_blocking(move || years::load_year_detail(selection))
        .await
        .map_err(|error| format!("The year-detail worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn year_queue_tracks(
    app: AppHandle,
    request: YearQueueRequest,
) -> Result<Vec<TrackSummary>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<StateStore>();
        years::load_year_queue(request, &store)
    })
    .await
    .map_err(|error| format!("The year-playback worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn published_chart_series() -> Result<Vec<charts::PublishedSeries>, String> {
    tauri::async_runtime::spawn_blocking(charts::load_published_chart_series)
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn published_chart_weeks(chart: String, year: i32) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || charts::load_published_chart_weeks(chart, year))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn chart_page(request: ChartPageRequest) -> Result<ChartPage, String> {
    tauri::async_runtime::spawn_blocking(move || charts::load_chart_page(request))
        .await
        .map_err(|error| format!("The chart-page worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn chart_item_detail(request: ChartItemDetailRequest) -> Result<ChartItemDetail, String> {
    tauri::async_runtime::spawn_blocking(move || charts::load_chart_item_detail(request))
        .await
        .map_err(|error| format!("The chart-detail worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn track_chart_peaks(
    artist: String,
    title: String,
) -> Result<Vec<charts::track_peaks::TrackChartPeak>, String> {
    tauri::async_runtime::spawn_blocking(move || charts::track_peaks::load(artist, title))
        .await
        .map_err(|error| format!("The chart-peak worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn artist_chart_history(
    artist: String,
) -> Result<charts::artist_history::ArtistChartHistory, String> {
    tauri::async_runtime::spawn_blocking(move || charts::artist_history::load(artist))
        .await
        .map_err(|error| format!("The artist-chart worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn catalog_chart_rankings(
    request: CatalogChartRankRequest,
) -> Result<CatalogChartRankings, String> {
    tauri::async_runtime::spawn_blocking(move || charts::load_catalog_chart_rankings(request))
        .await
        .map_err(|error| format!("The catalog-chart worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn chart_entry_track(app: AppHandle, track_id: String) -> Result<TrackSummary, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<StateStore>();
        charts::load_chart_entry_track(track_id, &store)
    })
    .await
    .map_err(|error| format!("The chart-track worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn chart_queue_tracks(
    app: AppHandle,
    request: ChartPageRequest,
) -> Result<Vec<TrackSummary>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<StateStore>();
        charts::load_chart_queue(request, &store)
    })
    .await
    .map_err(|error| format!("The chart-playback worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn ratings_overview(app: AppHandle) -> Result<RatingsOverview, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<StateStore>();
        ratings::load_ratings_overview(&store)
    })
    .await
    .map_err(|error| format!("The Ratings overview worker stopped unexpectedly: {error}"))?
}

/// Open genre proposals from AI assistants, for the review dialog.
#[tauri::command]
fn assistant_proposals(app: AppHandle) -> Result<Vec<control::GenreProposal>, String> {
    app.state::<control::AssistantProposals>().list()
}

/// Applies the approved albums of a proposal, one album at a time, through
/// the same verified writer, journal and Music Library sync as the tag editor.
#[tauri::command]
async fn apply_assistant_proposal(
    app: AppHandle,
    proposal_id: String,
    changes: Vec<control::ProposedChange>,
) -> Result<control::GenreProposal, String> {
    connections::require_music_writes()?;
    tauri::async_runtime::spawn_blocking(move || {
        let proposals = app.state::<control::AssistantProposals>();
        let (changes, state) = proposals.begin(&proposal_id, changes)?;
        let _ = app.emit(control::PROPOSAL_EVENT, &state);
        for change in &changes {
            let outcome = apply_album_genre(&app, &change.album_id, &change.genre);
            if let Ok(state) = proposals.record(&proposal_id, change, outcome) {
                let _ = app.emit(control::PROPOSAL_EVENT, &state);
            }
        }
        let state = proposals.finish(&proposal_id)?;
        let _ = app.emit(control::PROPOSAL_EVENT, &state);
        Ok(state)
    })
    .await
    .map_err(|error| format!("The tag writer stopped unexpectedly: {error}"))?
}

/// Runs the genre check that listens on the whole library, or on
/// `album_ids`, and opens its findings for review.
#[tauri::command]
async fn check_genres_by_sound(
    app: AppHandle,
    album_ids: Option<Vec<String>>,
) -> Result<genre_check::SoundCheck, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<StateStore>();
        let result = genre_check::check(
            &store,
            &app.state::<control::AssistantProposals>(),
            album_ids.as_deref(),
        )?;
        if let Some(proposal) = &result.proposal {
            let _ = app.emit(control::PROPOSAL_EVENT, proposal);
        }
        Ok(result)
    })
    .await
    .map_err(|error| format!("The genre check stopped unexpectedly: {error}"))?
}

#[tauri::command]
fn dismiss_assistant_proposal(
    app: AppHandle,
    proposal_id: String,
) -> Result<control::GenreProposal, String> {
    let state = app
        .state::<control::AssistantProposals>()
        .dismiss(&proposal_id)?;
    let _ = app.emit(control::PROPOSAL_EVENT, &state);
    Ok(state)
}

/// Sets one genre on every track of an album, as the album tag editor does.
fn apply_album_genre(app: &AppHandle, album_id: &str, genre: &str) -> Result<(), String> {
    let coordinator = app.state::<LibrarySyncCoordinator>();
    let (result, _) = coordinator.serialize_tag_edit(|| {
        let result = {
            let state = app.state::<TagState>();
            let service = state
                .lock()
                .map_err(|_| "Aurora's tag writer stopped unexpectedly.".to_owned())?;
            let target = TagEditorTarget::Album {
                album_id: album_id.to_owned(),
                label: None,
            };
            let current = service.inspect_editor(target.clone())?;
            service.update_editor(
                TagEditorUpdateRequest {
                    target,
                    expected: current.state,
                    fields: vec![EditableTagField::Genre],
                    values: EditableTagValues {
                        genre: Some(genre.to_owned()),
                        ..EditableTagValues::default()
                    },
                    artwork_token: None,
                },
                None,
            )?
        };
        let directories = result
            .tracks
            .iter()
            .filter(|track| track.tag_sync_state.is_some())
            .map(|track| track.directory.clone())
            .collect::<Vec<_>>();
        coordinator.queue_after_edit(app, &directories);
        for track in &result.tracks {
            refresh_playback_track_metadata(app, track);
        }
        Ok::<(), String>(())
    });
    result
}

fn assistant_directory(app: &AppHandle) -> Result<std::path::PathBuf, String> {
    app.path()
        .app_data_dir()
        .map_err(|error| format!("Aurora's settings folder is unavailable: {error}"))
}

#[tauri::command]
async fn assistant_status(app: AppHandle) -> Result<assistant::AssistantStatus, String> {
    let directory = assistant_directory(&app)?;
    tauri::async_runtime::spawn_blocking(move || assistant::status(&directory))
        .await
        .map_err(|_| "The assistant settings worker stopped.".to_owned())
}

#[tauri::command]
async fn update_assistant_settings(
    app: AppHandle,
    settings: assistant::AssistantSettings,
) -> Result<assistant::AssistantStatus, String> {
    let directory = assistant_directory(&app)?;
    tauri::async_runtime::spawn_blocking(move || assistant::update_settings(&directory, settings))
        .await
        .map_err(|_| "The assistant settings worker stopped.".to_owned())?
}

#[tauri::command]
async fn test_assistant_backend(
    app: AppHandle,
    backend: assistant::Backend,
) -> Result<String, String> {
    let directory = assistant_directory(&app)?;
    tauri::async_runtime::spawn_blocking(move || assistant::test_backend(&directory, backend))
        .await
        .map_err(|_| "The assistant test worker stopped.".to_owned())?
}

#[tauri::command]
fn assistant_send(app: AppHandle, request: assistant::SendRequest) -> Result<String, String> {
    let directory = assistant_directory(&app)?;
    let runs = app
        .state::<std::sync::Arc<assistant::AssistantRuns>>()
        .inner()
        .clone();
    assistant::send(app, runs, &directory, request)
}

#[tauri::command]
fn assistant_cancel(app: AppHandle, run_id: String) {
    app.state::<std::sync::Arc<assistant::AssistantRuns>>()
        .cancel(&run_id);
}

#[tauri::command]
async fn jev_settings() -> Result<jev::Status, String> {
    tauri::async_runtime::spawn_blocking(jev::status)
        .await
        .map_err(|_| "The Jev settings worker stopped.")?
}

#[tauri::command]
async fn update_jev_credentials(request: jev::CredentialsRequest) -> Result<jev::Status, String> {
    tauri::async_runtime::spawn_blocking(move || jev::save(request))
        .await
        .map_err(|_| "The Jev credential worker stopped.")?
}

#[tauri::command]
async fn test_jev_connection() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(jev::test_connection)
        .await
        .map_err(|_| "The Jev connection worker stopped.")?
}

#[tauri::command]
async fn tonight_suggestions(
    app: AppHandle,
    request: tonight::Request,
) -> Result<tonight::ResultSet, String> {
    tauri::async_runtime::spawn_blocking(move || {
        tonight::suggest(
            request,
            &app.state::<StateStore>(),
            &app.state::<HistoryStore>(),
        )
    })
    .await
    .map_err(|_| "The Tonight's Album worker stopped.")?
}

#[tauri::command]
async fn tonight_feedback(app: AppHandle, request: tonight::FeedbackRequest) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        tonight::save_feedback(request, &app.state::<StateStore>())
    })
    .await
    .map_err(|_| "The album feedback worker stopped.")?
}

#[tauri::command]
async fn tonight_reset_feedback(app: AppHandle) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        tonight::reset_feedback(&app.state::<StateStore>())
    })
    .await
    .map_err(|_| "The album feedback worker stopped.")?
}

#[tauri::command]
async fn tonight_album_queue(
    app: AppHandle,
    album_id: String,
    minutes: u32,
) -> Result<Vec<TrackSummary>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        tonight::queue(&album_id, minutes, &app.state::<StateStore>())
    })
    .await
    .map_err(|_| "The album playback worker stopped.")?
}

#[tauri::command]
async fn publisher_overview(search: Option<String>) -> Result<PublisherOverview, String> {
    tauri::async_runtime::spawn_blocking(move || publishers::load_publisher_overview(search))
        .await
        .map_err(|error| format!("The publisher overview worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn publisher_detail(publisher: String) -> Result<PublisherDetail, String> {
    tauri::async_runtime::spawn_blocking(move || publishers::load_publisher_detail(publisher))
        .await
        .map_err(|error| format!("The publisher detail worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn publisher_queue_tracks(
    app: AppHandle,
    request: PublisherQueueRequest,
) -> Result<Vec<TrackSummary>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<StateStore>();
        publishers::load_publisher_queue(request, &store)
    })
    .await
    .map_err(|error| format!("The publisher queue worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn rating_album_page(
    app: AppHandle,
    kind: CompletionKind,
    remaining_tracks: Option<i64>,
) -> Result<RatingAlbumPage, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<StateStore>();
        ratings::load_rating_album_page(kind, remaining_tracks, &store)
    })
    .await
    .map_err(|error| format!("The album-rating worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn rating_collection_tracks(
    app: AppHandle,
    request: RatingCollectionRequest,
) -> Result<Vec<TrackSummary>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<StateStore>();
        ratings::load_rating_collection(request, &store)
    })
    .await
    .map_err(|error| format!("The rating-collection worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn rating_album_queue_tracks(
    app: AppHandle,
    request: RatingAlbumQueueRequest,
) -> Result<Vec<TrackSummary>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<StateStore>();
        ratings::load_rating_album_queue(request, &store)
    })
    .await
    .map_err(|error| format!("The album-rating queue worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn artist_intelligence(app: AppHandle, artist: String) -> Result<ArtistIntelligence, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<StateStore>();
        musicbrainz::load_artist_intelligence_with_store(artist, &store)
    })
    .await
    .map_err(|error| format!("The MusicBrainz worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn musicbrainz_review_page(
    app: AppHandle,
    request: ArtistReviewPageRequest,
) -> Result<ArtistReviewPage, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<StateStore>();
        musicbrainz::load_artist_review_page(request, &store)
    })
    .await
    .map_err(|error| format!("The MusicBrainz review worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn update_artist_identity_decision(
    app: AppHandle,
    request: ArtistDecisionRequest,
) -> Result<ArtistIntelligence, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<StateStore>();
        curation::update_artist_decision(&store, request)
    })
    .await
    .map_err(|error| format!("The artist curation worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn update_release_group_decision(
    app: AppHandle,
    request: ReleaseDecisionRequest,
) -> Result<ArtistIntelligence, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<StateStore>();
        curation::update_release_decision(&store, request)
    })
    .await
    .map_err(|error| format!("The release curation worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn undo_musicbrainz_curation(app: AppHandle) -> Result<Option<ArtistIntelligence>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<StateStore>();
        curation::undo_latest(&store)
    })
    .await
    .map_err(|error| format!("The curation undo worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn export_musicbrainz_curation(app: AppHandle) -> Result<CurationExportResult, String> {
    let app_for_worker = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let store = app_for_worker.state::<StateStore>();
        curation::export_overlay_snapshot(&app_for_worker, &store)
    })
    .await
    .map_err(|error| format!("The curation export worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn playback_state(app: AppHandle) -> Result<PlaybackSnapshot, String> {
    with_playback_snapshot(app, "playback_state", |runtime| Ok(runtime.snapshot())).await
}

#[tauri::command]
async fn playback_rebind_catalog(app: AppHandle) -> Result<PlaybackCatalogRebind, String> {
    let publish_app = app.clone();
    let rebind = with_playback(
        app,
        "playback_rebind_catalog",
        PlaybackRuntime::rebind_catalog,
    )
    .await?;
    media_controls::publish(&publish_app, &rebind.playback);
    Ok(rebind)
}

#[tauri::command]
async fn playback_blind_tasting(
    app: AppHandle,
    track_reference: Option<TrackReference>,
    label: Option<String>,
) -> Result<PlaybackSnapshot, String> {
    with_playback_snapshot(app, "playback_blind_tasting", move |runtime| {
        runtime.blind_tasting(track_reference, label)
    })
    .await
}

#[tauri::command]
async fn playback_replace_queue(
    app: AppHandle,
    track_references: Vec<TrackReference>,
    start_track_key: String,
) -> Result<PlaybackSnapshot, String> {
    with_playback_snapshot(app, "playback_replace_queue", move |runtime| {
        runtime.replace_queue(track_references, start_track_key)
    })
    .await
}

#[tauri::command]
async fn playback_append_queue(
    app: AppHandle,
    track_references: Vec<TrackReference>,
) -> Result<PlaybackSnapshot, String> {
    with_playback_snapshot(app, "playback_append_queue", move |runtime| {
        runtime.append_queue(track_references)
    })
    .await
}

#[tauri::command]
async fn playback_enqueue(
    app: AppHandle,
    track_references: Vec<TrackReference>,
    next: bool,
) -> Result<PlaybackSnapshot, String> {
    with_playback_snapshot(app, "playback_enqueue", move |runtime| {
        runtime.enqueue(track_references, next)
    })
    .await
}

#[tauri::command]
async fn playback_toggle(app: AppHandle) -> Result<PlaybackSnapshot, String> {
    with_playback_snapshot(app, "playback_toggle", PlaybackRuntime::toggle).await
}

#[tauri::command]
async fn playback_next(app: AppHandle) -> Result<PlaybackSnapshot, String> {
    with_playback_snapshot(app, "playback_next", PlaybackRuntime::next).await
}

#[tauri::command]
async fn playback_previous(app: AppHandle) -> Result<PlaybackSnapshot, String> {
    with_playback_snapshot(app, "playback_previous", PlaybackRuntime::previous).await
}

#[tauri::command]
async fn playback_stop(app: AppHandle) -> Result<PlaybackSnapshot, String> {
    with_playback_snapshot(app, "playback_stop", PlaybackRuntime::stop).await
}

#[tauri::command]
async fn playback_seek(app: AppHandle, position_seconds: f64) -> Result<PlaybackSnapshot, String> {
    with_playback_snapshot(app, "playback_seek", move |runtime| {
        runtime.seek(position_seconds)
    })
    .await
}

#[tauri::command]
async fn playback_set_volume(app: AppHandle, volume: f32) -> Result<PlaybackSnapshot, String> {
    with_playback_snapshot(app, "playback_set_volume", move |runtime| {
        runtime.set_volume(volume)
    })
    .await
}

#[tauri::command]
async fn playback_set_shuffle(app: AppHandle, enabled: bool) -> Result<PlaybackSnapshot, String> {
    with_playback_snapshot(app, "playback_set_shuffle", move |runtime| {
        runtime.set_shuffle(enabled)
    })
    .await
}

#[tauri::command]
async fn playback_set_repeat_mode(
    app: AppHandle,
    repeat_mode: RepeatMode,
) -> Result<PlaybackSnapshot, String> {
    with_playback_snapshot(app, "playback_set_repeat_mode", move |runtime| {
        runtime.set_repeat_mode(repeat_mode)
    })
    .await
}

#[tauri::command]
async fn playback_remove_queue_item(
    app: AppHandle,
    index: usize,
) -> Result<PlaybackSnapshot, String> {
    with_playback_snapshot(app, "playback_remove_queue_item", move |runtime| {
        runtime.remove_queue_item(index)
    })
    .await
}

#[tauri::command]
async fn playback_move_queue_item(
    app: AppHandle,
    from: usize,
    to: usize,
) -> Result<PlaybackSnapshot, String> {
    with_playback_snapshot(app, "playback_move_queue_item", move |runtime| {
        runtime.move_queue_item(from, to)
    })
    .await
}

#[tauri::command]
async fn playback_clear_queue(app: AppHandle) -> Result<PlaybackSnapshot, String> {
    with_playback_snapshot(app, "playback_clear_queue", PlaybackRuntime::clear_queue).await
}

/// Brightness, stereo width, sections and the main part's start for the
/// coloured seek bar, from Music Library's per-second timeline. None when the
/// track has no current timeline.
#[tauri::command]
async fn track_sound_map(
    app: AppHandle,
    track_id: String,
    track_key: String,
) -> Result<Option<sound_map::SoundMap>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let store = app.state::<StateStore>();
        sound_map::for_track(&track_id, &track_key, &store)
    })
    .await
    .map_err(|error| format!("The sound map stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn track_waveform(
    app: AppHandle,
    track_id: String,
    track_key: String,
) -> Result<WaveformSnapshot, String> {
    let generation = app.state::<WaveformWorkCoordinator>().begin();
    let worker_app = app.clone();
    let work = app.state::<WaveformWorkCoordinator>();
    work.run_serialized(generation, || async move {
        tauri::async_runtime::spawn_blocking(move || {
            let work = worker_app.state::<WaveformWorkCoordinator>();
            let cancellation = work.cancellation(generation)?;
            let resolved = {
                let store = worker_app.state::<StateStore>();
                catalog::resolve_track(&track_id, &track_key, &store)?
            };
            cancellation.checkpoint()?;
            let signature = FileSignature::read(&resolved.audio_path)?;
            if let Some(cached) = {
                let cache = worker_app.state::<WaveformState>();
                let store = cache
                    .lock()
                    .map_err(|_| "Aurora's waveform cache stopped unexpectedly.".to_owned())?;
                store.load(&resolved.summary.track_key, signature)?
            } {
                cancellation.checkpoint()?;
                return Ok(cached);
            }

            let snapshot = waveform::decode_mp3_waveform(
                &resolved.audio_path,
                &resolved.summary.track_key,
                resolved.summary.duration_seconds,
                &cancellation,
            )?;
            cancellation.checkpoint()?;
            let cache = worker_app.state::<WaveformState>();
            let store = cache
                .lock()
                .map_err(|_| "Aurora's waveform cache stopped unexpectedly.".to_owned())?;
            signature.verify_unchanged(&resolved.audio_path)?;
            cancellation.checkpoint()?;
            store.save(&snapshot, signature)?;
            Ok(snapshot)
        })
        .await
        .map_err(|error| format!("The waveform worker stopped unexpectedly: {error}"))?
    })
    .await
}

/// Apply a best-effort playback refresh without letting the caller wait on the
/// playback lock. If the lock is busy (or hung), the refresh finishes on a
/// detached thread, so a tag save can never be held hostage by the audio engine.
fn refresh_playback_detached(
    app: &AppHandle,
    refresh: impl FnOnce(&mut PlaybackRuntime) + Send + 'static,
) {
    let playback = app.state::<PlaybackState>();
    match playback.try_lock() {
        Ok(mut runtime) => refresh(&mut runtime),
        Err(std::sync::TryLockError::Poisoned(_)) => {}
        Err(std::sync::TryLockError::WouldBlock) => {
            let app = app.clone();
            let _ = std::thread::Builder::new()
                .name("aurora-playback-refresh".to_owned())
                .spawn(move || {
                    if let Ok(mut runtime) = app.state::<PlaybackState>().lock() {
                        refresh(&mut runtime);
                    }
                });
        }
    }
}

fn refresh_playback_track_tags(app: &AppHandle, track: &TrackSummary) {
    let track = track.clone();
    refresh_playback_detached(app, move |runtime| runtime.refresh_track_tags(&track));
}

fn refresh_playback_track_metadata(app: &AppHandle, track: &TrackSummary) {
    let track = track.clone();
    refresh_playback_detached(app, move |runtime| runtime.refresh_track_metadata(&track));
}

#[tauri::command]
async fn track_tag_state(
    app: AppHandle,
    track_id: String,
    track_key: String,
) -> Result<TrackTagSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let result = {
            let state = app.state::<TagState>();
            let service = state
                .lock()
                .map_err(|_| "Aurora's tag writer stopped unexpectedly.".to_owned())?;
            service.inspect(&track_id, &track_key)?
        };
        refresh_playback_track_tags(&app, &result.track);
        Ok(result)
    })
    .await
    .map_err(|error| format!("The tag reader stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn update_track_tags(
    app: AppHandle,
    request: TagEditRequest,
) -> Result<TrackTagSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let coordinator = app.state::<LibrarySyncCoordinator>();
        let (result, projection_token) = coordinator.serialize_tag_edit(|| {
            let mut result = {
                let state = app.state::<TagState>();
                let service = state
                    .lock()
                    .map_err(|_| "Aurora's tag writer stopped unexpectedly.".to_owned())?;
                service.update(request)?
            };
            refresh_playback_track_tags(&app, &result.track);
            if connections::network_mode() {
                return Ok::<TrackTagSnapshot, String>(result);
            }
            let directory = result.track.directory.clone();
            let sync = coordinator.queue_after_edit(&app, std::slice::from_ref(&directory));
            if sync.completed(&directory) {
                result.track.tag_sync_state = None;
                result.tag_state.sync_state = None;
            }
            result.catalog_sync = Some(sync.catalog_sync);
            refresh_playback_track_tags(&app, &result.track);
            Ok::<TrackTagSnapshot, String>(result)
        });
        let mut result = result?;
        if let Some(sync) = &mut result.catalog_sync {
            sync.projection_token = Some(projection_token);
        }
        Ok(result)
    })
    .await
    .map_err(|error| format!("The tag writer stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn tag_editor_state(
    app: AppHandle,
    target: TagEditorTarget,
) -> Result<TagEditorUpdateResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let coordinator = app.state::<LibrarySyncCoordinator>();
        let (result, projection_token) = coordinator.serialize_tag_edit(|| {
            let mut result = {
                let state = app.state::<TagState>();
                let service = state
                    .lock()
                    .map_err(|_| "Aurora's tag reader stopped unexpectedly.".to_owned())?;
                service.inspect_editor(target)?
            };
            let directories = result
                .tracks
                .iter()
                .filter(|track| track.tag_sync_state.is_some())
                .map(|track| track.directory.clone())
                .collect::<Vec<_>>();
            result.catalog_sync = Some(
                coordinator
                    .queue_after_edit(&app, &directories)
                    .catalog_sync,
            );
            Ok::<TagEditorUpdateResult, String>(result)
        });
        let mut result = result?;
        if let Some(sync) = &mut result.catalog_sync {
            sync.projection_token = Some(projection_token);
        }
        Ok(result)
    })
    .await
    .map_err(|error| format!("The tag reader stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn update_tag_editor(
    app: AppHandle,
    request: TagEditorUpdateRequest,
) -> Result<TagEditorUpdateResult, String> {
    let selected_cover = artwork::selected_cover(&app, request.artwork_token.as_deref())?;
    tauri::async_runtime::spawn_blocking(move || {
        let coordinator = app.state::<LibrarySyncCoordinator>();
        let (result, projection_token) = coordinator.serialize_tag_edit(|| {
            let mut result = {
                let state = app.state::<TagState>();
                let service = state
                    .lock()
                    .map_err(|_| "Aurora's tag writer stopped unexpectedly.".to_owned())?;
                service.update_editor(request, selected_cover)?
            };

            for track in &result.tracks {
                refresh_playback_track_metadata(&app, track);
            }
            let directories = result
                .tracks
                .iter()
                .filter(|track| track.tag_sync_state.is_some())
                .map(|track| track.directory.clone())
                .collect::<Vec<_>>();
            let sync = coordinator.queue_after_edit(&app, &directories);
            for track in &mut result.tracks {
                if sync.completed(&track.directory) {
                    track.tag_sync_state = None;
                }
            }
            result.catalog_sync = Some(sync.catalog_sync);
            for track in &result.tracks {
                refresh_playback_track_metadata(&app, track);
            }
            Ok::<TagEditorUpdateResult, String>(result)
        });
        let mut result = result?;
        if let Some(sync) = &mut result.catalog_sync {
            sync.projection_token = Some(projection_token);
        }
        Ok(result)
    })
    .await
    .map_err(|error| format!("The tag writer stopped unexpectedly: {error}"))?
}

/// Renames a library album folder and its MP3s after their tags (`Album Artist - Album (Year)`).
#[tauri::command]
async fn rename_library_album(
    app: AppHandle,
    album_id: String,
) -> Result<library_rename::LibraryAlbumRenameResult, String> {
    connections::require_music_writes()?;
    tauri::async_runtime::spawn_blocking(move || {
        let coordinator = app.state::<LibrarySyncCoordinator>();
        let (result, _) =
            coordinator.serialize_tag_edit(|| library_rename::rename_album_locked(&app, &album_id));
        result
    })
    .await
    .map_err(|error| format!("The album rename worker stopped unexpectedly: {error}"))?
}

/// Reads a library album's files for the auto-tagger.
#[tauri::command]
async fn library_auto_tag_album(
    app: AppHandle,
    album_id: String,
) -> Result<inbox::InboxAlbum, String> {
    tauri::async_runtime::spawn_blocking(move || library_rename::auto_tag_album(&app, &album_id))
        .await
        .map_err(|error| format!("The album reader stopped unexpectedly: {error}"))?
}

/// Applies a release reviewed in the auto-tagger to a library album.
#[tauri::command]
async fn apply_library_auto_tags(
    app: AppHandle,
    request: library_rename::LibraryAutoTagRequest,
) -> Result<library_rename::LibraryAutoTagResult, String> {
    connections::require_music_writes()?;
    let cover = artwork::selected_cover(&app, request.tags.artwork_token.as_deref())?;
    let recovery_root = app
        .path()
        .app_data_dir()
        .map_err(|error| format!("Aurora could not locate its recovery folder: {error}"))?
        .join("library-recovery");
    tauri::async_runtime::spawn_blocking(move || {
        let coordinator = app.state::<LibrarySyncCoordinator>();
        let (result, projection_token) = coordinator.serialize_tag_edit(|| {
            library_rename::apply_auto_tags_locked(&app, request, cover.as_ref(), &recovery_root)
        });
        let mut result = result?;
        result.catalog_sync.projection_token = Some(projection_token);
        Ok(result)
    })
    .await
    .map_err(|error| format!("The auto-tag worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn undo_track_tag_edit(
    app: AppHandle,
    track_id: String,
    track_key: String,
) -> Result<TrackTagSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let coordinator = app.state::<LibrarySyncCoordinator>();
        let (result, projection_token) = coordinator.serialize_tag_edit(|| {
            let mut result = {
                let state = app.state::<TagState>();
                let service = state
                    .lock()
                    .map_err(|_| "Aurora's tag writer stopped unexpectedly.".to_owned())?;
                service.undo(&track_id, &track_key)?
            };
            refresh_playback_track_tags(&app, &result.track);
            let directory = result.track.directory.clone();
            let sync = coordinator.queue_after_edit(&app, std::slice::from_ref(&directory));
            if sync.completed(&directory) {
                result.track.tag_sync_state = None;
                result.tag_state.sync_state = None;
            }
            result.catalog_sync = Some(sync.catalog_sync);
            refresh_playback_track_tags(&app, &result.track);
            Ok::<TrackTagSnapshot, String>(result)
        });
        let mut result = result?;
        if let Some(sync) = &mut result.catalog_sync {
            sync.projection_token = Some(projection_token);
        }
        Ok(result)
    })
    .await
    .map_err(|error| format!("The tag undo worker stopped unexpectedly: {error}"))?
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct TagReconciliationProjection {
    #[serde(flatten)]
    report: TagReconciliationReport,
    projection_token: u64,
}

#[tauri::command]
async fn refresh_external_tag_changes(
    app: AppHandle,
) -> Result<TagReconciliationProjection, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let coordinator = app.state::<LibrarySyncCoordinator>();
        let projection_token = coordinator.reserve_background_projection_token();
        let report = {
            let state = app.state::<TagState>();
            let service = state
                .lock()
                .map_err(|_| "Aurora's tag reader stopped unexpectedly.".to_owned())?
                .clone();
            service.reconcile_pending_overlays(100)
        };
        Ok(TagReconciliationProjection {
            report: report?,
            projection_token,
        })
    })
    .await
    .map_err(|error| format!("The external-tag refresh stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn library_sync_status(app: AppHandle) -> Result<CatalogSync, String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<LibrarySyncCoordinator>()
            .status(&app.state::<StateStore>())
    })
    .await
    .map_err(|error| format!("The Music Library status reader stopped: {error}"))?
}

#[tauri::command]
async fn retry_pending_library_sync(app: AppHandle) -> Result<CatalogSync, String> {
    connections::require_music_writes()?;
    tauri::async_runtime::spawn_blocking(move || {
        let coordinator = app.state::<LibrarySyncCoordinator>();
        let projection_token = coordinator.reserve_background_projection_token();
        let mut sync = coordinator.retry_one(&app).catalog_sync;
        sync.projection_token = Some(projection_token);
        Ok(sync)
    })
    .await
    .map_err(|error| format!("The Music Library retry worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn library_sync_folders(app: AppHandle) -> Result<Vec<LibrarySyncFolder>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut folders = app.state::<StateStore>().library_sync_folders()?;
        // The album link is a convenience: without a readable catalog the list still shows.
        if let Ok(connection) =
            catalog::default_catalog_path().and_then(|path| catalog::open_catalog_for_lookup(&path))
        {
            for folder in &mut folders {
                if let Ok(Some((album_id, album_title))) =
                    explorer::album_for_directory(&connection, &folder.directory)
                {
                    folder.missing_tracks =
                        explorer::missing_album_tracks(&connection, &album_id).unwrap_or_default();
                    folder.album_id = Some(album_id);
                    folder.album_title = Some(album_title);
                }
            }
        }
        Ok(folders)
    })
    .await
    .map_err(|error| format!("The Music Library folder reader stopped: {error}"))?
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct LibrarySyncFolderRetry {
    completed: bool,
    catalog_sync: CatalogSync,
}

#[tauri::command]
async fn retry_library_sync_folder(
    app: AppHandle,
    directory: String,
) -> Result<LibrarySyncFolderRetry, String> {
    connections::require_music_writes()?;
    tauri::async_runtime::spawn_blocking(move || {
        let queued = app
            .state::<StateStore>()
            .library_sync_folders()?
            .into_iter()
            .any(|folder| folder.directory == directory);
        if !queued {
            return Err("This folder is no longer waiting for Music Library.".to_owned());
        }
        let coordinator = app.state::<LibrarySyncCoordinator>();
        let projection_token = coordinator.reserve_background_projection_token();
        let report = coordinator.retry_folder_now(&app, &directory);
        let mut catalog_sync = report.catalog_sync.clone();
        catalog_sync.projection_token = Some(projection_token);
        Ok(LibrarySyncFolderRetry {
            completed: report.completed(&directory),
            catalog_sync,
        })
    })
    .await
    .map_err(|error| format!("The Music Library retry worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn laptop_mode_status(app: AppHandle) -> Result<LaptopModeStatus, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<LaptopState>();
        let runtime = state
            .lock()
            .map_err(|_| "Aurora's Laptop Mode monitor stopped unexpectedly.".to_owned())?;
        Ok(runtime.cached_status())
    })
    .await
    .map_err(|error| format!("The Laptop Mode monitor stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn set_laptop_mode(app: AppHandle, enabled: bool) -> Result<LaptopModeStatus, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<LaptopState>();
        let mut runtime = state
            .lock()
            .map_err(|_| "Aurora's Laptop Mode setting stopped unexpectedly.".to_owned())?;
        runtime.set_enabled(enabled)
    })
    .await
    .map_err(|error| format!("The Laptop Mode setting stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn listening_history_page(
    app: AppHandle,
    request: HistoryPageRequest,
) -> Result<HistoryPage, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let history = app.state::<HistoryStore>();
        let store = app.state::<StateStore>();
        history.page(request, &store)
    })
    .await
    .map_err(|error| format!("The listening-history worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn universe_top_artists(
    app: AppHandle,
    recent_only: bool,
) -> Result<Vec<history::UniverseArtist>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<HistoryStore>()
            .universe_top_artists(recent_only)
    })
    .await
    .map_err(|error| format!("The Universe history worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn universe_rediscover(app: AppHandle) -> Result<Vec<history::RediscoverTrack>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<HistoryStore>()
            .universe_rediscover(&app.state::<StateStore>())
    })
    .await
    .map_err(|error| format!("The Rediscover worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn listening_history_report(
    app: AppHandle,
    request: HistoryReportRequest,
) -> Result<HistoryReport, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let history = app.state::<HistoryStore>();
        let store = app.state::<StateStore>();
        history.report(request, &store)
    })
    .await
    .map_err(|error| format!("The listening-report worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn track_history_insight(
    app: AppHandle,
    track_key: String,
) -> Result<TrackHistoryInsight, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let history = app.state::<HistoryStore>();
        history.track_insight(&track_key)
    })
    .await
    .map_err(|error| format!("The track-history worker stopped unexpectedly: {error}"))?
}

#[tauri::command]
async fn set_history_play_threshold(
    app: AppHandle,
    play_threshold_seconds: u32,
) -> Result<u32, String> {
    let save_app = app.clone();
    let value = tauri::async_runtime::spawn_blocking(move || {
        save_app
            .state::<HistoryStore>()
            .set_play_threshold_seconds(play_threshold_seconds)
    })
    .await
    .map_err(|error| format!("Aurora's history-settings worker stopped unexpectedly: {error}"))??;
    with_playback(app, "set_history_play_threshold", move |runtime| {
        runtime.set_play_threshold_seconds(value);
        Ok(value)
    })
    .await
}

#[tauri::command]
fn library_play_export_status(app: AppHandle) -> Result<library_plays::PlayExportStatus, String> {
    let directory = app
        .path()
        .app_data_dir()
        .map_err(|error| format!("Aurora could not locate its app-data folder: {error}"))?;
    Ok(library_plays::status(&library_plays::load_state(
        &library_plays::state_path(&directory),
    )))
}

#[tauri::command]
fn global_shortcut_settings(app: AppHandle) -> Result<shortcuts::GlobalShortcutStatus, String> {
    let state = app.state::<GlobalShortcutState>();
    let runtime = state
        .lock()
        .map_err(|_| "Aurora's global shortcut manager stopped unexpectedly.".to_owned())?;
    Ok(runtime.status())
}

#[tauri::command]
async fn audio_settings(app: AppHandle) -> Result<AudioSettingsStatus, String> {
    with_playback(app, "audio_settings", |runtime| {
        Ok(runtime.audio_settings_status())
    })
    .await
}

#[tauri::command]
async fn update_audio_settings(
    app: AppHandle,
    request: AudioSettingsRequest,
) -> Result<AudioSettingsStatus, String> {
    with_playback(app, "update_audio_settings", |runtime| {
        runtime.update_audio_settings(request)
    })
    .await
}

#[tauri::command]
fn update_global_shortcut_settings(
    app: AppHandle,
    request: shortcuts::GlobalShortcutSettingsRequest,
) -> Result<shortcuts::GlobalShortcutStatus, String> {
    let state = app.state::<GlobalShortcutState>();
    let mut runtime = state
        .lock()
        .map_err(|_| "Aurora's global shortcut manager stopped unexpectedly.".to_owned())?;
    runtime.update(&app, request)
}

fn release_global_shortcuts(app: &AppHandle) {
    let state = app.state::<GlobalShortcutState>();
    if let Ok(mut runtime) = state.lock() {
        let _ = runtime.release(app);
    }
}

#[tauri::command]
fn connection_settings(app: AppHandle) -> Result<connections::ConnectionSettings, String> {
    connections::read(&app.path().app_data_dir().map_err(|e| e.to_string())?)
}

#[tauri::command]
fn save_connection_settings(
    app: AppHandle,
    settings: connections::ConnectionSettings,
) -> Result<(), String> {
    connections::save(
        &app.path().app_data_dir().map_err(|e| e.to_string())?,
        &settings,
    )
}

#[tauri::command]
fn connection_root_statuses(app: AppHandle) -> Result<Vec<connections::RootStatus>, String> {
    let settings = connections::read(&app.path().app_data_dir().map_err(|e| e.to_string())?)?;
    Ok(connections::root_statuses(&settings.music_roots))
}

#[tauri::command]
fn connect_music_shares(app: AppHandle) -> Result<usize, String> {
    #[cfg(target_os = "macos")]
    {
        let settings = connections::read(&app.path().app_data_dir().map_err(|e| e.to_string())?)?;
        connections::connect_music_shares(&settings)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = app;
        Err("SMB share connections are available on macOS.".to_owned())
    }
}

#[tauri::command]
async fn tonehavn_status(app: AppHandle) -> Result<tonehavn::Status, String> {
    let root = app.path().app_data_dir().map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || tonehavn::status(&root))
        .await
        .map_err(|_| "Tonehavn authentication worker stopped.".to_owned())?
}

#[tauri::command]
async fn tonehavn_request_email_login(
    app: AppHandle,
    request: tonehavn::EmailLogin,
) -> Result<tonehavn::Status, String> {
    let root = app.path().app_data_dir().map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || tonehavn::request_email_login(&root, request))
        .await
        .map_err(|_| "Tonehavn authentication worker stopped.".to_owned())?
}

#[tauri::command]
async fn tonehavn_complete_email_login(
    app: AppHandle,
    request: tonehavn::EmailComplete,
) -> Result<tonehavn::Status, String> {
    let root = app.path().app_data_dir().map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || tonehavn::complete_email_login(&root, request))
        .await
        .map_err(|_| "Tonehavn authentication worker stopped.".to_owned())?
}

#[tauri::command]
async fn tonehavn_cancel_email_login(app: AppHandle) -> Result<tonehavn::Status, String> {
    let root = app.path().app_data_dir().map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || tonehavn::cancel_email_login(&root))
        .await
        .map_err(|_| "Tonehavn authentication worker stopped.".to_owned())?
}

#[tauri::command]
async fn tonehavn_logout(app: AppHandle) -> Result<tonehavn::Status, String> {
    let root = app.path().app_data_dir().map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || tonehavn::logout(&root))
        .await
        .map_err(|_| "Tonehavn authentication worker stopped.".to_owned())?
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
/// Serves Aurora's read-only MCP server over stdio (`aurora --mcp`) instead of
/// opening the window. Returns the process exit code.
pub fn run_mcp_server() -> i32 {
    mcp::run_stdio()
}

pub fn run() {
    tauri::Builder::default()
        // Reject duplicate launches before plugins or setup acquire shared resources.
        .plugin(single_instance::init())
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(
            tauri_plugin_window_state::Builder::default()
                .with_state_flags(
                    tauri_plugin_window_state::StateFlags::SIZE
                        | tauri_plugin_window_state::StateFlags::POSITION
                        | tauri_plugin_window_state::StateFlags::MAXIMIZED,
                )
                .build(),
        )
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    shortcuts::handle_shortcut(app, shortcut, event.state());
                })
                .build(),
        )
        .register_asynchronous_uri_scheme_protocol("aurora-cover", |context, request, responder| {
            cover_protocol::dispatch(context.app_handle(), request, responder);
        })
        .register_asynchronous_uri_scheme_protocol(
            "aurora-artist",
            |context, request, responder| {
                let app = context.app_handle().clone();
                tauri::async_runtime::spawn_blocking(move || {
                    responder.respond(lastfm::handle_artist_image_request(&app, &request));
                });
            },
        )
        .setup(|app| {
            #[cfg(debug_assertions)]
            {
                let _ = dotenvy::from_filename(".env.local")
                    .or_else(|_| dotenvy::from_filename("../.env.local"));
                let _ = dotenvy::dotenv();
            }
            let state_directory = app.path().app_data_dir()?;
            app.manage(cover_protocol::CoverProtocol::new(
                app.path().app_cache_dir()?,
            )?);
            connections::initialize(&state_directory).map_err(std::io::Error::other)?;
            #[cfg(target_os = "macos")]
            std::thread::spawn(|| {
                let _ = connections::connect_music_shares(&connections::active());
            });
            timing::initialize(&state_directory);
            // Before any catalog connection opens: record reads that hold a catalog snapshot
            // long enough to stall Music Library's checkpoint (album removals and moves).
            if let Ok(catalog_path) = connections::native_catalog_path() {
                catalog_trace::install(&catalog_path);
            }
            let state_path = state_directory.join("aurora-state.sqlite3");
            let remote_state_path =
                state_sync::default_remote_state_path().map_err(std::io::Error::other)?;
            let startup_sync =
                state_sync::prepare_state_before_open(&state_path, &remote_state_path);
            let store = StateStore::new(state_path).map_err(std::io::Error::other)?;
            let history_path = state_directory.join("aurora-history.sqlite3");
            let waveform_store =
                WaveformStore::new(state_directory.join("aurora-waveforms.sqlite3"))
                    .map_err(std::io::Error::other)?;
            let mut device_settings =
                device_mode::DeviceModeStore::load(state_directory.join("aurora-device.json"));
            if let Some(device_id) =
                HistoryStore::local_device_id(&history_path).map_err(std::io::Error::other)?
            {
                device_settings
                    .adopt_device_id(&device_id)
                    .map_err(std::io::Error::other)?;
            }
            let history_directory = remote_state_path
                .parent()
                .unwrap_or(std::path::Path::new(""));
            let history = HistoryStore::new(
                history_path,
                history_directory.to_path_buf(),
                device_settings.device_id().to_owned(),
                device_settings.device_name().to_owned(),
            )
            .map_err(std::io::Error::other)?;
            let laptop_runtime = LaptopModeRuntime::new(
                device_settings,
                store.clone(),
                remote_state_path,
                startup_sync,
            )
            .map_err(std::io::Error::other)?;
            let audio_store = AudioSettingsStore::load(state_directory.join("aurora-audio.json"));
            let mut runtime = PlaybackRuntime::new(store.clone(), history.clone(), audio_store)
                .map_err(std::io::Error::other)?;
            let playback_app = app.handle().clone();
            runtime.attach_events(move |snapshot| {
                let _ = playback_app.emit("playback://state", snapshot);
            });
            let initial_playback = runtime.snapshot();
            let tag_service = TagService::new(store.clone()).map_err(std::io::Error::other)?;
            app.manage(store);
            app.manage(history);
            app.manage(Mutex::new(runtime));
            app.manage(Mutex::new(tag_service));
            app.manage(Mutex::new(laptop_runtime));
            app.manage(Mutex::new(waveform_store));
            app.manage(Mutex::new(InboxRuntime::load(
                state_directory.join("aurora-inbox.json"),
            )));
            app.manage(Mutex::new(artwork::ArtworkSelectionRegistry::default()));
            app.manage(WaveformWorkCoordinator::default());
            app.manage(LibrarySyncCoordinator::default());
            app.manage(std::sync::Arc::new(assistant::AssistantRuns::default()));
            app.manage(control::AssistantProposals::default());
            app.manage(shortcuts::ShortcutTagQueue::default());
            app.manage(Mutex::new(shortcuts::GlobalShortcutRuntime::load(
                state_directory.join("aurora-shortcuts.json"),
            )));
            if let Ok(mut shortcut_runtime) = app.state::<GlobalShortcutState>().lock() {
                shortcut_runtime.initialize(app.handle());
            }
            if let Err(error) = media_controls::initialize(app.handle(), &initial_playback) {
                eprintln!("{error}");
            }
            app.manage(native_events::NativeBackgroundTasks::default());
            let background = app.state::<native_events::NativeBackgroundTasks>();
            if let Err(error) = background.start(app.handle()) {
                background.stop();
                return Err(std::io::Error::other(error).into());
            }
            // Assistants reach the running app through this channel; without it
            // only their read-only tools work.
            if let Ok(directory) = app.path().app_data_dir()
                && let Err(error) = control::start(app.handle().clone(), directory)
            {
                eprintln!("{error}");
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if let Err(error) = flush_playback_for_exit(window.app_handle()) {
                    api.prevent_close();
                    show_playback_save_error(window.app_handle(), error);
                    return;
                }
                release_global_shortcuts(window.app_handle());
                media_controls::release(window.app_handle());
                let laptop = window.state::<LaptopState>();
                if !connections::network_mode()
                    && let Ok(mut runtime) = laptop.lock()
                {
                    let _ = runtime.status(true);
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            sonic_matches,
            sonic_worlds,
            sonic_atlas::sonic_atlas,
            sonic_album_matches,
            sonic_album_sides,
            sonic_journey,
            sonic_journey_search,
            sonic_save_journey,
            hidden_favorites::hidden_favorites,
            rating_missions::rating_missions,
            sonic_analyze_seed,
            tonehavn_status,
            tonehavn_request_email_login,
            tonehavn_complete_email_login,
            tonehavn_cancel_email_login,
            tonehavn_logout,
            connection_settings,
            save_connection_settings,
            connection_root_statuses,
            connect_music_shares,
            library_snapshot,
            catalog_revision,
            acknowledge_catalog_revision,
            list_music_library_playlists,
            music_library_playlist,
            saved_views::list_saved_views,
            saved_views::save_explorer_view,
            saved_views::delete_saved_view,
            playlists::save_playlist_selection,
            playlists::save_smart_playlist,
            playlists::refresh_smart_playlist,
            playlist_authoring::author_music_library_playlist,
            playlist_authoring::preview_playlist_import,
            playlist_authoring::save_playlist_import,
            playlist_authoring::export_music_library_playlist,
            artist_tracks,
            search_tracks,
            explore_tracks,
            explore_albums,
            explore_artists,
            album_detail,
            album_year_ranks,
            album_ranks,
            album_popularity,
            track_popularity,
            delete_album_track,
            artist_detail,
            artist_identity_for_album,
            artist_discovery,
            artist_artwork,
            artist_listening,
            fanart_settings,
            disc_total_scan_status,
            open_artist_link,
            open_music_library_album,
            update_fanart_credentials,
            genre_index,
            genre_names,
            genre_detail,
            genre_queue_tracks,
            year_overview,
            year_detail,
            year_queue_tracks,
            chart_page,
            published_chart_series,
            published_chart_weeks,
            chart_item_detail,
            track_chart_peaks,
            artist_chart_history,
            catalog_chart_rankings,
            chart_entry_track,
            chart_queue_tracks,
            ratings_overview,
            jev_settings,
            assistant_status,
            update_assistant_settings,
            test_assistant_backend,
            assistant_send,
            assistant_cancel,
            assistant_proposals,
            apply_assistant_proposal,
            dismiss_assistant_proposal,
            check_genres_by_sound,
            update_jev_credentials,
            test_jev_connection,
            tonight_suggestions,
            tonight_feedback,
            tonight_reset_feedback,
            tonight_album_queue,
            rating_album_page,
            rating_collection_tracks,
            rating_album_queue_tracks,
            publisher_overview,
            publisher_detail,
            publisher_queue_tracks,
            artist_intelligence,
            musicbrainz_review_page,
            update_artist_identity_decision,
            update_release_group_decision,
            undo_musicbrainz_curation,
            export_musicbrainz_curation,
            playback_state,
            prepare_playback_shutdown,
            restart_after_update,
            cancel_playback_shutdown,
            playback_rebind_catalog,
            playback_replace_queue,
            playback_blind_tasting,
            playback_append_queue,
            playback_enqueue,
            desktop_reveal::reveal_catalog_item,
            playback_toggle,
            playback_next,
            playback_previous,
            playback_stop,
            playback_seek,
            playback_set_volume,
            playback_set_shuffle,
            playback_set_repeat_mode,
            playback_remove_queue_item,
            playback_move_queue_item,
            playback_clear_queue,
            track_waveform,
            track_sound_map,
            track_tag_state,
            update_track_tags,
            tag_editor_state,
            update_tag_editor,
            rename_library_album,
            library_auto_tag_album,
            apply_library_auto_tags,
            undo_track_tag_edit,
            refresh_external_tag_changes,
            retry_pending_library_sync,
            library_sync_status,
            library_sync_folders,
            retry_library_sync_folder,
            desktop_reveal::reveal_library_sync_folder,
            laptop_mode_status,
            set_laptop_mode,
            listening_history_page,
            listening_history_report,
            universe_top_artists,
            universe_rediscover,
            track_history_insight,
            set_history_play_threshold,
            library_play_export_status,
            global_shortcut_settings,
            update_global_shortcut_settings,
            audio_settings,
            update_audio_settings,
            library_bridge_capabilities,
            select_library_intake_folder,
            preview_library_intake_batch,
            preview_library_intake_selection,
            preview_library_move_to_inbox,
            library_bridge::preview_library_remove_album,
            apply_library_intake_batch,
            inbox_snapshot,
            inbox_settings,
            select_inbox_monitor_folder,
            add_inbox_monitor_folder,
            remove_inbox_monitor_folder,
            update_discogs_credentials,
            update_last_fm_credentials,
            update_musicbrainz_retries,
            search_inbox_releases,
            inbox_release_detail,
            apply_inbox_tags,
            fill_inbox_track_totals,
            select_album_cover_image,
            select_inbox_cover_image,
            embed_inbox_album_cover,
            rename_inbox_album,
            rename_inbox_albums,
            convert_inbox_lossless,
        ])
        .build(tauri::generate_context!())
        .expect("error while building Aurora")
        .run(|app, event| {
            if let tauri::RunEvent::ExitRequested { api, .. } = event {
                if let Err(error) = flush_playback_for_exit(app) {
                    api.prevent_exit();
                    show_playback_save_error(app, error);
                    return;
                }
                release_global_shortcuts(app);
                media_controls::release(app);
                app.state::<std::sync::Arc<assistant::AssistantRuns>>()
                    .stop_all();
                app.state::<native_events::NativeBackgroundTasks>().stop();
            }
        });
}
