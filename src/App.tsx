import { openMusicLibraryAlbum, useMusicLibraryPlaybackLinks } from "./musicLibraryPlayback";
import { SonicAlbumPanel } from "./components/SonicAlbumPanel";
import { checkGenresBySound, listenToAssistantShow, listenToGenreProposals, loadGenreProposals, soundCheckSummary, upsertProposal, type GenreProposal } from "./assistant";
import { AlbumSidesPanel } from "./components/AlbumSidesPanel";
import { SonicJourneyPanel } from "./components/SonicJourneyPanel";
import { useSonicJourney } from "./useSonicJourney";
import { journeyPlaybackTracks } from "./sonicJourney";
import type { SonicAlbum } from "./sonic";
import { SonicPanel } from "./components/SonicPanel";
import { BlindTasting } from "./components/BlindTasting";
import { SonicAtlas } from "./components/SonicAtlas";
import { SonicWorldsPanel } from "./components/SonicWorldsPanel";
import { useSonicRadio } from "./app/domains/useSonicRadio";
import {
  Activity,
  Album,
  ArrowLeft,
  AudioLines,
  BadgeCheck,
  CircleUserRound,
  Disc3,
  Download,
  BotMessageSquare,
  FlaskConical,
  FolderPlus,
  Gauge,
  Heart,
  Music2,
  PanelLeft,
  PanelLeftClose,
  PanelLeftOpen,
  PanelRightClose,
  PanelRightOpen,
  Play,
  RefreshCw,
  Search,
  Settings,
  UsersRound,
  X,
} from "lucide-react";
import { lazy, Activity as ReactActivity, Suspense, useCallback, useEffect, useLayoutEffect, useRef, useState, type FormEvent } from "react";
import "./App.css";
import { listSavedViews, type SavedView } from "./savedViews";
import { PlaylistComposer, SaveViewControl, type PlaylistDraft } from "./components/playlists/ExplorerCuration";
import { PlaylistAuthoringDialog } from "./components/playlists/PlaylistAuthoring";
import { PlaylistAuthoringContext, type PlaylistSelection } from "./components/playlists/playlistAuthoringContext";
import { MediaContextMenuProvider } from "./components/context/MediaContextMenu";
import { ContextTagDialog } from "./components/context/ContextTagDialog";
import { LibrarySyncDialog } from "./components/LibrarySyncDialog";
import { AppStoreProvider } from "./app/AppStoreProvider";
import { useArtistNavigation } from "./app/artist/useArtistNavigation";
import { EmptyInspector } from "./app/components/EmptyInspector";
import { Universe } from "./app/components/Universe";
import type { UniversePeriod } from "./universe";
import { UpdateDialog } from "./app/components/UpdateDialog";
import { useGenresDomain } from "./app/domains/useGenresDomain";
import { useHistoryDomain } from "./app/domains/useHistoryDomain";
import { useObservatoryDomain } from "./app/domains/useObservatoryDomain";
import { usePlaylistsDomain } from "./app/domains/usePlaylistsDomain";
import { usePublishersDomain } from "./app/domains/usePublishersDomain";
import { useRatingsDomain } from "./app/domains/useRatingsDomain";
import { useYearsDomain } from "./app/domains/useYearsDomain";
import { explorerCountKey, explorerRequestKey } from "./app/explorer/explorerQueries";
import { CatalogSearchHelp, CatalogSearchHint } from "./app/explorer/CatalogSearchHelp";
import { useExplorerResults } from "./app/explorer/useExplorerResults";
import { useAlbumRankRefresh } from "./app/explorer/useAlbumRankRefresh";
import { useExplorerWorkspace } from "./app/explorer/useExplorerWorkspace";
import { useInspectorMetadata } from "./app/inspector/useInspectorMetadata";
import { useTrackPopularity } from "./app/inspector/useTrackPopularity";
import { useInspectorSelection } from "./app/inspector/useInspectorSelection";
import { useNavigationState, useWorkspaceNavigation } from "./app/navigation/useWorkspaceNavigation";
import { useWorkspaceCheckpoint, useWorkspaceRestoration } from "./app/navigation/useWorkspaceRestoration";
import {
  ArtistInspector,
  ArtistRoute,
  ChartInspector,
  ChartsRoute,
  GenresRoute,
  HistoryRoute,
  LibraryRoute,
  ObservatoryRoute,
  PlaylistsRoute,
  PublisherAlbumInspector,
  PublishersRoute,
  RatingAlbumInspector,
  RatingsRoute,
  YearAlbumInspector,
  YearsRoute
} from "./app/routes/DestinationRoutes";
import { useAppSettings } from "./app/settings/useAppSettings";
import { useTagMutations } from "./app/tags/useTagMutations";
import { ShortcutRatingSaveContext } from "./app/tags/ratingSaveContext";
import { useAppSlice, useAppStore } from "./app/useAppStore";
import { ArtistSmartLink } from "./components/ArtistSmartLink";
import { Artwork } from "./components/Artwork";
import { CatalogChartRanks } from "./components/charts/CatalogChartRanks";
import type { ChartSelectionContext } from "./components/charts/ChartStudio";
import { TrackChartInfo } from "./components/charts/TrackChartInfo";
import { ContentTransition } from "./components/ContentTransition";
import type { AlbumMoveRequest } from "./components/explorer/AlbumMoveOperation";
import type { AlbumBatchRemovalRequest, AlbumBatchRemovalSummary } from "./components/explorer/AlbumBatchRemoval";
import { AlbumBatchRemoval, AlbumMoveOperation, SettingsDialog, TagEditor } from "./app/components/LazyPanels";
import {
  type ExplorerAlbum,
  type ExplorerFilters,
  type ExplorerView
} from "./components/explorer/DeepExplorer";
import { resolveExplorerAlbumInspectorContext } from "./components/explorer/inspectorContext";
import { RemoveAlbumButton } from "./components/explorer/RemoveAlbumButton";
import { UniverseListeningMemory } from "./components/history/UniverseListeningMemory";
import { LaptopModeButton } from "./components/LaptopModeButton";
import { RememberedPage } from "./components/navigation/RememberedPage";
import {
  SidebarNavigation,
  type SidebarDestination,
} from "./components/navigation/SidebarNavigation";
import { PlayerBar } from "./components/PlayerBar";
import { QueuePanel } from "./components/QueuePanel";
import { transitionContent } from "./contentTransition";
import {
  effectiveDisplayPreferences,
  loadDisplayPreferences,
  saveDisplayPreferences,
  type DisplayViewKey,
} from "./displayPreferences";
import {
  loadLayoutPreferences,
  nextLeftSidebarMode,
  saveLayoutPreferences,
} from "./layoutPreferences";
import {
  applyAlbumTrackMetricsProjection,
  deleteAlbumTracks,
  displayTrackArtist,
  displayTrackArtistId,
  formatCount,
  formatDuration,
  loadAlbumDetail,
  loadAlbumArtistIdentity,
  loadLibrarySnapshot,
  type Artist,
  type LibrarySnapshot,
  type Track
} from "./library";
import { usePlayback } from "./playback";
import {
  type RatingAlbum,
  type RatingMode
} from "./ratings";
import { preparePopulatedInputForFocus } from "./searchFocusGuard";
import {
  tagValuesForTrack,
  trackWithReconciledTags,
  type TagReconciliationChange
} from "./tags";
import { useAuroraUpdater } from "./updater";
import {
  defaultExplorerFilters,
  defaultExplorerSort,
  explorerSorts,
  explorerViewForDestination,
  loadViewPreferences,
  saveViewPreferences,
  shouldUseExplorerTagSelection
} from "./viewPreferences";

import { catalogSyncMessage } from "./app/catalog/catalogSyncNotice";
import { useCatalogProjection } from "./app/catalog/useCatalogProjection";
import { useCatalogRevision } from "./app/catalog/useCatalogRevision";
import { usePendingLibrarySync } from "./app/catalog/usePendingLibrarySync";
import {
  chartAlbumSearchQuery,
  loadChartEntryTrack
} from "./charts";
import {
  libraryIntakeAdapter,
  type LibraryIntakeApplyRequest,
  type LibraryIntakePreview,
} from "./ingest";
import type { PlaybackSnapshot } from "./playback";
import { renameLibraryAlbum, renameSummary } from "./libraryAutoTag";
import {
  type YearSelection
} from "./years";

const LazyAssistantPanel = lazy(async () => ({ default: (await import("./components/AssistantPanel")).AssistantPanel }));
const LazyAssistantProposalsDialog = lazy(async () => ({ default: (await import("./components/AssistantProposalsDialog")).AssistantProposalsDialog }));
const AddFolderDialog = lazy(async () => {
  const module = await import("./components/AddFolderDialog");
  return { default: module.AddFolderDialog };
});

const Inbox = lazy(async () => {
  const module = await import("./components/inbox/Inbox");
  return { default: module.Inbox };
});

const LibraryAutoTagDialog = lazy(async () => {
  const module = await import("./components/inbox/LibraryAutoTagDialog");
  return { default: module.LibraryAutoTagDialog };
});

const displayViewByDestination: Record<SidebarDestination, DisplayViewKey> = {
  Universe: "universe",
  Inbox: "inbox",
  Observatory: "observatory",
  Songs: "songs",
  Albums: "albums",
  Artists: "artists",
  Publishers: "publishers",
  Genres: "genres",
  Years: "years",
  Ratings: "ratings",
  Tags: "tags",
  Charts: "charts",
  Playlists: "playlists",
  History: "history",
};

function historyDateLabel(timestamp: number | null): string {
  if (timestamp === null) return "Never";
  return new Intl.DateTimeFormat(undefined, {
    year: "numeric",
    month: "short",
    day: "numeric",
    hour: "2-digit",
    minute: "2-digit",
  }).format(new Date(timestamp));
}

function App() {
  const [savedViews, setSavedViews] = useState<SavedView[]>([]);
  const [playlistDraft, setPlaylistDraft] = useState<PlaylistDraft | null>(null);
  const [playlistSelection, setPlaylistSelection] = useState<PlaylistSelection | null>(null);
  const [tastingSeed, setTastingSeed] = useState<Track | null>(null);
  const [worldSeed, setWorldSeed] = useState<Track | null>(null);
  const [atlasSeed, setAtlasSeed] = useState<Track | null>(null);
  const [contextTags, setContextTags] = useState<PlaylistSelection | null>(null);
  const [playlistSaveMessage, setPlaylistSaveMessage] = useState<string | null>(null);
  const refreshSavedViews = useCallback(() => { void listSavedViews().then(setSavedViews).catch((error:unknown)=>setPlaylistSaveMessage(String(error))); }, []);
  useEffect(() => { refreshSavedViews(); window.addEventListener("focus",refreshSavedViews); return()=>window.removeEventListener("focus",refreshSavedViews); },[refreshSavedViews]);
  const [albumMoveRequest, setAlbumMoveRequest] = useState<AlbumMoveRequest | null>(null);
  const [albumBatchRemoval, setAlbumBatchRemoval] = useState<AlbumBatchRemovalRequest | null>(null);
  // One album operation at a time: Music Library keeps a single pending plan.
  const albumOperationBusy = albumMoveRequest !== null || albumBatchRemoval !== null;
  const [autoTagAlbum, setAutoTagAlbum] = useState<ExplorerAlbum | null>(null);
  const [renamingAlbumId, setRenamingAlbumId] = useState<string | null>(null);
  const [initialViewPreferences] = useState(loadViewPreferences);
  const explorerWorkspace = useExplorerWorkspace(initialViewPreferences);
  useAlbumRankRefresh(explorerWorkspace.explorerAlbums, explorerWorkspace.setExplorerAlbums);
  const {
    explorerView,
    setExplorerView,
    explorerFilters,
    setExplorerFilters,
    explorerTracks,
    setExplorerTracks,
    explorerAlbums,
    setExplorerAlbums,
    explorerArtists,
    explorerCursor,
    explorerCount,
    explorerLoadState,
    setExplorerLoadState,
    explorerError,
    isLoadingMore,
    setIsLoadingMore,
    explorerReloadToken,
    setExplorerReloadToken,
    explorerSelection,
    setExplorerSelection,
    exploreRequestRef,
    loadedExplorerRequestKeyRef,
    explorerRestorationPendingRef,
    preserveExplorerOnReloadRef,
    pendingExplorerAlbumIdRef
  } = explorerWorkspace;
  const {
    settingsOpen,
    setSettingsOpen,
    settingsInitialTab,
    shortcutStatus,
    shortcutSaving,
    shortcutError,
    audioStatus,
    audioSaving,
    audioError,
    laptopModeStatus,
    laptopModeBusy,
    laptopModeError,
    toggleLaptopMode,
    saveGlobalShortcuts,
    saveAudioSettings,
    openSettings
  } = useAppSettings(() => setExplorerReloadToken(value => value + 1));
  const workspaceRestoration = useWorkspaceRestoration();
  const { restoringScrollRef, scrollReadyRef, mainScrollRef, scrollPositionByDestinationRef } = workspaceRestoration;
  const navigationState = useNavigationState();
  const { artistPageName, setArtistPageName, visitedArtists, setVisitedArtists, navigationRevision, setNavigationRevision, navigationHistory } = navigationState;
  const [snapshot, setSnapshot] = useState<LibrarySnapshot | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  const selectedTrack = useAppSlice("selectedTrack");
  const { setSelectedTrack, setActiveDestination: setActiveNavState, setCatalogRevision: setChartReloadToken } = useAppStore();

  const activeNav = useAppSlice("activeDestination");

  const [layoutPreferences, setLayoutPreferences] = useState(loadLayoutPreferences);
  const [displayPreferences, setDisplayPreferences] = useState(loadDisplayPreferences);
  const [reloadToken, setReloadToken] = useState(0);
  const [selectedArtistId, setSelectedArtistId] = useState<string | null>(null);
  const [syncMessage, setSyncMessage] = useState<string | null>(null);
  const [queueOpen, setQueueOpen] = useState(false);
  const [addFolderOpen, setAddFolderOpen] = useState(false);
  const [assistantOpen, setAssistantOpen] = useState(false);
  const [backgroundIntakeNotice, setBackgroundIntakeNotice] = useState<{
    status: "running" | "completed" | "failed";
    message: string;
  } | null>(null);
  const backgroundIntakeRunningRef = useRef(false);

  const [chartSelection, setChartSelection] = useState<ChartSelectionContext | null>(null);
  const [chartPlaybackBusy, setChartPlaybackBusy] = useState(false);

  const searchRef = useRef<HTMLInputElement>(null);

  const loadedPageRequestsRef = useRef(new Map<string, string>());

  const appMountedRef = useRef(true);
  const activeNavRef = useRef(activeNav);
  const updater = useAuroraUpdater();
  const playback = usePlayback();
  const appendPlayback = playback.append;
  const rebindPlaybackCatalog = playback.rebindCatalog;

  const {
    inspectorArtistName, setInspectorArtistName, inspectorArtistNameRef,
    artistDetail, setArtistDetail, artistIntelligence, setArtistIntelligence,
    artistWorldState, setArtistWorldState, artistWorldError, setArtistWorldError,
    artistRequestRef, openArtistInspector, openArtistInspectorRef,
  } = useArtistNavigation({
    onShowArtistInspector: () => setInspectorView("artist"),
    onClearCurationError: () => setCurationError(null),
  });
  const {
    inspectorView,
    setInspectorView,
    inspectorViewRef,
    tagSelectionKind,
    setTagSelectionKind,
    selectedAlbumId,
    setSelectedAlbumId,
    selectedAlbumIdRef,
    selectedTrackRef,
    albumTracks,
    setAlbumTracks,
    albumTracksTruncated,
    setAlbumTracksTruncated,
    albumDetailState,
    setAlbumDetailState,
    setAlbumFileRefreshRequest,
    albumRequestRef,
    selectTrack,
    selectAlbum,
    playExplorerAlbum
  } = useInspectorSelection({
    initialViewPreferences, selectedTrack, setSelectedTrack, artistRequestRef, playback,
    setExplorerAlbums, endGenreQueue: () => endGenreQueue(),
    setSyncMessage: (value) => setSyncMessage(value),
  });

  const {
    genreAtlasGenres,
    setGenreAtlasGenres,
    selectedGenre,
    setSelectedGenre,
    genreDetail,
    setGenreDetail,
    genreSearch,
    setGenreSearch,
    genreIndexState,
    genreDetailState,
    genreIndexError,
    genreDetailError,
    setGenreIndexReloadToken,
    setGenreDetailReloadToken,
    genreQueueBusy,
    genreQueueMessage,
    genreRadioSession,
    endGenreQueue: endGenreOnly,
    startGenreQueue: startGenreOnly,
  } = useGenresDomain({
    activeNav,
    loadedPageRequestsRef,
    playback,
    appendPlayback,
    libraryReady: snapshot !== null,
  });
  const sonicRadio = useSonicRadio(playback);
  function endGenreQueue() { endGenreOnly(); sonicRadio.stop(); }
  function startGenreQueue(...args: Parameters<typeof startGenreOnly>) { sonicRadio.stop(); return startGenreOnly(...args); }

  const {
    savedPlaylists,
    selectedPlaylistId,
    setSelectedPlaylistId,
    playlistsLoading,
    playlistsError,
    setPlaylistsReloadToken,
    startPlaylistQueue,
    playlistPlaybackError,
  } = usePlaylistsDomain({
    playback,
    appendPlayback,
    libraryReady: snapshot !== null,
    catalogRevision: snapshot?.catalogRevision,
    endGenreQueue,
    selectTrack,
  });
  const [musicLibraryPlaybackError, setMusicLibraryPlaybackError] = useState<string | null>(null);
  useMusicLibraryPlaybackLinks({
    play: (tracks, context) => {
      setMusicLibraryPlaybackError(null);
      return startPlaylistQueue(tracks, 0, false, context);
    },
    queue: (tracks) => {
      setMusicLibraryPlaybackError(null);
      return playback.enqueue(tracks, false);
    },
  }, setMusicLibraryPlaybackError);
  const sonicJourney = useSonicJourney(() => setPlaylistsReloadToken(t => t + 1));

  const {
    publisherOverview,
    publisherDetail,
    publisherLoadState,
    publisherDetailState,
    publisherError,
    publisherDetailError,
    publisherSearch,
    setPublisherSearch,
    setPublisherReloadToken,
    publisherQueueBusy,
    publisherQueueMessage,
    selectedPublisherAlbum,
    publisherAlbumTracks,
    setPublisherAlbumTracks,
    publisherAlbumBusy,
    selectPublisher,
    openPublisherAlbum,
    playPublisher,
    playPublisherAlbum,
  } = usePublishersDomain({
    setInspectorView,
    setTagSelectionKind,
    activeNav,
    loadedPageRequestsRef,
    inspectorViewRef,
    playback,
    libraryReady: snapshot !== null,
    endGenreQueue,
    selectTrack,
  });

  const {
    yearOverview,
    yearDetail,
    yearLoadState,
    yearDetailState,
    yearError,
    yearDetailError,
    setYearReloadToken,
    yearQueueBusy,
    yearQueueMessage,
    selectedYearAlbum,
    yearAlbumTracks,
    setYearAlbumTracks,
    yearAlbumBusy,
    selectYear,
    openYearAlbum,
    playYear,
    playYearAlbum,
  } = useYearsDomain({
    setInspectorView,
    setTagSelectionKind,
    activeNav,
    inspectorViewRef,
    playback,
    libraryReady: snapshot !== null,
    endGenreQueue,
    selectTrack,
  });

  const {
    ratingsOverview,
    ratingsPage,
    ratingsLoadState,
    ratingsPageState,
    ratingsError,
    ratingsPageError,
    setRatingsReloadToken,
    ratingsRefreshing,
    setRatingsRefreshing,
    setRatingsCompletion,
    ratingsRemainingTracks,
    setRatingsRemainingTracks,
    selectedRatingAlbum,
    ratingAlbumTracks,
    setRatingAlbumTracks,
    ratingsQueueBusy,
    ratingsQueueMessage,
    openRatingAlbum,
    playRatingCollection,
    playRatingAlbumUnrated,
    playTonightAlbum,
  } = useRatingsDomain({
    setInspectorView,
    setTagSelectionKind,
    activeNav,
    loadedPageRequestsRef,
    inspectorViewRef,
    playback,
    libraryReady: snapshot !== null,
    endGenreQueue,
    selectTrack,
  });

  const {
    historyPage,
    historyLoadState,
    historyError,
    historySearch,
    setHistorySearch,
    historyOutcome,
    setHistoryOutcome,
    historyDeviceId,
    setHistoryDeviceId,
    historyDateRange,
    setHistoryDateRange,
    historyLoadingMore,
    setHistoryLoadingMore,
    historySavingThreshold,
    historyThresholdMessage,
    historyReloadToken,
    setHistoryReloadToken,
    universeHistoryPage,
    loadMoreHistory,
    savePlayedThreshold,
    playHistoryTrack,
  } = useHistoryDomain({
    activeNav,
    loadedPageRequestsRef,
    playback,
    libraryReady: snapshot !== null,
    endGenreQueue,
    selectTrack,
  });

  const {
    curationError,
    setCurationError,
    curationActionBusy,
    curationMessage,
    reviewItems,
    reviewCursor,
    reviewFilter,
    setReviewFilter,
    reviewSearch,
    setReviewSearch,
    reviewLoadState,
    reviewError,
    reviewLoadingMore,
    setReviewLoadingMore,
    setReviewReloadToken,
    applyArtistDecision,
    applyReleaseDecision,
    loadMoreReviewItems,
    undoCuration,
    exportCuration,
  } = useObservatoryDomain({
    setInspectorView,
    inspectorArtistName,
    setInspectorArtistName,
    setArtistDetail,
    setArtistIntelligence,
    setArtistWorldState,
    activeNav,
    artistRequestRef,
    loadedPageRequestsRef,
    libraryReady: snapshot !== null,
  });

  useLayoutEffect(() => { activeNavRef.current = activeNav; }, [activeNav]);

  const libraryReady = snapshot !== null;
  const {
    latestTagProjectionTokenRef,
    latestTrackProjectionTokensRef,
    acceptTrackProjectionKeys,
  } = useCatalogProjection();

  const onCatalogRefresh = useCallback((nextSnapshot: LibrarySnapshot, rebound: PlaybackSnapshot) => {
    setLoadError(null);
    setSnapshot(nextSnapshot);
    const selectedKey = selectedTrackRef.current?.trackKey;
    if (selectedKey) {
      const reboundSelection = rebound.queue.find((track) => track.trackKey === selectedKey)
        ?? nextSnapshot.tracks.find((track) => track.trackKey === selectedKey);
      if (reboundSelection) setSelectedTrack(reboundSelection);
    }

    const currentScroll = mainScrollRef.current?.scrollTop;
    if (typeof currentScroll === "number" && currentScroll > 0) {
      scrollPositionByDestinationRef.current[activeNavRef.current] = currentScroll;
    }
    restoringScrollRef.current = true;
    preserveExplorerOnReloadRef.current = true;
    setExplorerReloadToken((value) => value + 1);
    setReviewReloadToken((value) => value + 1);
    setHistoryReloadToken((value) => value + 1);
    setGenreIndexReloadToken((value) => value + 1);
    setGenreDetailReloadToken((value) => value + 1);
    setPublisherReloadToken((value) => value + 1);
    setYearReloadToken((value) => value + 1);
    setChartReloadToken((value) => value + 1);
    setSyncMessage("Music Library import detected · refreshed Aurora");
    const artistName = inspectorArtistNameRef.current;
    if (inspectorViewRef.current === "artist" && artistName) {
      openArtistInspectorRef.current(artistName);
    }
  }, [inspectorArtistNameRef, inspectorViewRef, mainScrollRef, openArtistInspectorRef, preserveExplorerOnReloadRef, restoringScrollRef, scrollPositionByDestinationRef, selectedTrackRef, setChartReloadToken, setExplorerReloadToken, setGenreDetailReloadToken, setGenreIndexReloadToken, setHistoryReloadToken, setPublisherReloadToken, setReviewReloadToken, setSelectedTrack, setYearReloadToken]);

  const { catalogRevisionRef, refreshCatalogIfChanged } = useCatalogRevision({
    libraryReady,
    latestTagProjectionTokenRef,
    rebindPlaybackCatalog,
    onCatalogRefresh,
  });

  const applyReconciliationChanges = useCallback((changes: TagReconciliationChange[]) => {
    if (changes.length === 0) return;
    const byTrackKey = new Map(changes.map((change) => [change.trackKey, change]));
    const reconcile = (track: Track) => {
      const change = byTrackKey.get(track.trackKey);
      return change ? trackWithReconciledTags(track, change) : track;
    };
    setExplorerTracks((current) => current.map(reconcile));
    setAlbumTracks((current) => current.map(reconcile));
    setYearAlbumTracks((current) => current.map(reconcile));
    setRatingAlbumTracks((current) => current.map(reconcile));
    setPublisherAlbumTracks((current) => current.map(reconcile));
    setGenreDetail((current) => current ? {
      ...current,
      highlights: current.highlights.map(reconcile),
    } : current);
    setSelectedTrack((current) => current ? reconcile(current) : current);
    setSnapshot((current) => current ? { ...current, tracks: current.tracks.map(reconcile) } : current);
  }, [setAlbumTracks, setExplorerTracks, setGenreDetail, setPublisherAlbumTracks, setRatingAlbumTracks, setSelectedTrack, setYearAlbumTracks]);

  const onChartsChanged = useCallback(() => setChartReloadToken(value => value + 1), [setChartReloadToken]);
  const [librarySyncOpen, setLibrarySyncOpen] = useState(false);
  const [genreProposals, setGenreProposals] = useState<GenreProposal[]>([]);
  const [proposalsOpen, setProposalsOpen] = useState(false);
  const [soundCheckBusy, setSoundCheckBusy] = useState(false);
  const [soundCheckMessage, setSoundCheckMessage] = useState<string | null>(null);
  const { catalogSyncNotice, handleCatalogSync } = usePendingLibrarySync({
    libraryReady,
    reloadToken,
    refreshCatalogIfChanged,
    acceptTrackProjectionKeys,
    onReconciliationChanges: applyReconciliationChanges,
    onChartsChanged,
    setSyncMessage,
  });

  const {
    inlineSavingKeys, inlineTagRevisions, tagSaveErrors, dismissTagSaveError, shortcutRatingSaves,
    applyTrackChanges, refreshTagEditorCatalogViews, saveInlineTagChange,
  } = useTagMutations({
    snapshot, setSnapshot, selectedTrack, setSelectedTrack, activeNav, setSyncMessage,
    explorer: explorerWorkspace,
    inspector: { selectedAlbumId, selectedAlbumIdRef, albumTracks, setAlbumTracks, setAlbumTracksTruncated, setAlbumDetailState, albumRequestRef },
    workspace: workspaceRestoration,
    genres: { setGenreDetail, setGenreAtlasGenres, setGenreIndexReloadToken, setGenreDetailReloadToken },
    years: { yearAlbumTracks, setYearAlbumTracks },
    ratings: { ratingAlbumTracks, setRatingAlbumTracks },
    publishers: { publisherAlbumTracks, setPublisherAlbumTracks },
    projection: { acceptTrackProjectionKeys, latestTrackProjectionTokensRef },
    handleCatalogSync,
    playback,
  });
  // A renamed folder moves every track key, so the catalog views reload from Music Library.
  const refreshAfterAlbumRename = useCallback(async () => {
    await refreshCatalogIfChanged();
  }, [refreshCatalogIfChanged]);
  // The Albums view's naming icon and Ctrl+R offer this rename; the page reloads once so the icons clear.
  const renameAlbumsToMatchTags = useCallback(async (albums: readonly ExplorerAlbum[]) => {
    const first = albums[0];
    if (!first) return;
    setRenamingAlbumId(first.id);
    const renamed: string[] = [];
    const failures: string[] = [];
    try {
      for (const album of albums) {
        setRenamingAlbumId(album.id);
        try {
          const result = await renameLibraryAlbum(album.id);
          renamed.push(renameSummary(result) ?? `${album.title} is already named after its tags.`);
        } catch (error) {
          failures.push(`${album.title} was not renamed: ${error instanceof Error ? error.message : String(error)}`);
        }
      }
      if (albums.length === 1) {
        setSyncMessage(renamed[0] ?? failures[0]);
      } else {
        const summary = `Renamed ${formatCount(renamed.length)} of ${formatCount(albums.length)} albums to match their tags.`;
        setSyncMessage(failures.length ? `${summary} ${failures[0]}` : summary);
      }
      if (renamed.length) {
        await refreshAfterAlbumRename();
        // Reload every loaded page in place, keeping the scroll position and the open album,
        // so a rename far down the list does not jump back to the first album.
        const currentScroll = mainScrollRef.current?.scrollTop;
        if (typeof currentScroll === "number" && currentScroll > 0) {
          scrollPositionByDestinationRef.current[activeNavRef.current] = currentScroll;
        }
        restoringScrollRef.current = true;
        preserveExplorerOnReloadRef.current = true;
        setExplorerReloadToken((value) => value + 1);
      }
    } finally {
      setRenamingAlbumId(null);
    }
  }, [mainScrollRef, preserveExplorerOnReloadRef, refreshAfterAlbumRename, restoringScrollRef, scrollPositionByDestinationRef, setExplorerReloadToken, setSyncMessage]);
  const renameAlbumToMatchTags = useCallback((album: ExplorerAlbum) => renameAlbumsToMatchTags([album]), [renameAlbumsToMatchTags]);

  useEffect(() => {
    appMountedRef.current = true;
    return () => {
      appMountedRef.current = false;
    };
  }, []);

  useEffect(() => {
    saveLayoutPreferences(layoutPreferences);
  }, [layoutPreferences]);

  useEffect(() => {
    saveDisplayPreferences(displayPreferences);
  }, [displayPreferences]);

  useEffect(() => {
    saveViewPreferences({
      activeNav,
      explorerView,
      explorerFilters,
      inspectorView,
      tagSelectionKind,
      selectedAlbumId,
    });
  }, [activeNav, explorerFilters, explorerView, inspectorView, selectedAlbumId, tagSelectionKind]);

  const pageKey = artistPageName ? `artist:${artistPageName}` : activeNav;
  const scrollExplorerView = explorerViewForDestination(activeNav);
  useLayoutEffect(() => {
    scrollReadyRef.current = loadError !== null || (snapshot !== null && (artistPageName !== null || scrollExplorerView === null
      || explorerLoadState === "error"
      || (explorerLoadState === "ready" && !explorerRestorationPendingRef.current && albumDetailState !== "loading"
        && loadedExplorerRequestKeyRef.current === explorerRequestKey(explorerView, explorerFilters, explorerReloadToken))));

    scrollReadyRef.current = scrollReadyRef.current && (artistPageName !== null || ({
      History: historyLoadState !== "loading",
      Observatory: reviewLoadState !== "loading",
      Genres: genreIndexState !== "loading" && genreDetailState !== "loading",
      Publishers: publisherLoadState !== "loading" && publisherDetailState !== "loading",
      Years: yearLoadState !== "loading" && yearDetailState !== "loading",
      Ratings: ratingsLoadState !== "loading" && ratingsPageState !== "loading",
    } as Partial<Record<SidebarDestination, boolean>>)[activeNav] !== false);

  });

  useWorkspaceCheckpoint({
    workspace: workspaceRestoration, explorer: explorerWorkspace, selectedTrack,
    pageKey, artistPageName, navigationRevision
  });

  useEffect(() => {
    let cancelled = false;
    void loadLibrarySnapshot()
      .then((nextSnapshot) => {
        if (cancelled) return;
        if (
          catalogRevisionRef.current !== null
          && nextSnapshot.catalogRevision !== catalogRevisionRef.current
        ) return;
        catalogRevisionRef.current ??= nextSnapshot.catalogRevision;
        setSnapshot(nextSnapshot);
        setSelectedTrack((current) => current ?? nextSnapshot.tracks[0] ?? null);
      })
      .catch((error: unknown) => {
        if (!cancelled) setLoadError(error instanceof Error ? error.message : String(error));
      });
    return () => { cancelled = true; };
  }, [catalogRevisionRef, reloadToken, setSelectedTrack]);

  useEffect(() => {
    function focusSearch(event: KeyboardEvent) {
      if ((event.ctrlKey || event.metaKey) && event.key.toLocaleLowerCase() === "k") {
        event.preventDefault();
        const input = searchRef.current;
        if (!input) return;
        preparePopulatedInputForFocus(input);
        input.focus();
      }
    }
    window.addEventListener("keydown", focusSearch);
    return () => window.removeEventListener("keydown", focusSearch);
  }, []);

  // Albums view shortcuts: Ctrl+Shift+T auto-tags the open album, Ctrl+R renames the misnamed
  // albums in the selection (or the open album). Ctrl+R never reloads the window; the top bar has a refresh button.
  useEffect(() => {
    function handleAlbumShortcut(event: KeyboardEvent) {
      if (!(event.ctrlKey || event.metaKey) || event.altKey) return;
      const key = event.key.toLocaleLowerCase();
      if (key !== "r" && key !== "t") return;
      if (key === "r") event.preventDefault();
      if (artistPageName || activeNav !== "Albums") return;
      if (autoTagAlbum || albumOperationBusy || renamingAlbumId) return;
      const openAlbum = explorerAlbums.find((album) => album.id === selectedAlbumId) ?? null;
      const selected = explorerSelection?.kind === "albums" && explorerSelection.albums.length ? explorerSelection.albums : null;
      if (key === "t" && event.shiftKey) {
        const target = openAlbum ?? (selected?.length === 1 ? selected[0] : null);
        if (!target) return;
        event.preventDefault();
        setAutoTagAlbum(target);
      } else if (key === "r" && !event.shiftKey) {
        const misnamed = (selected ?? (openAlbum ? [openAlbum] : [])).filter((album) => album.naming?.status === "misnamed");
        if (misnamed.length) void renameAlbumsToMatchTags(misnamed);
      }
    }
    window.addEventListener("keydown", handleAlbumShortcut);
    return () => window.removeEventListener("keydown", handleAlbumShortcut);
  }, [activeNav, albumOperationBusy, artistPageName, autoTagAlbum, explorerAlbums, explorerSelection, renameAlbumsToMatchTags, renamingAlbumId, selectedAlbumId]);

  const startBackgroundIntake = useCallback((
    request: LibraryIntakeApplyRequest,
    preview: LibraryIntakePreview,
  ) => {
    if (backgroundIntakeRunningRef.current) return;
    backgroundIntakeRunningRef.current = true;
    setBackgroundIntakeNotice({
      status: "running",
      message: `Adding ${formatCount(preview.albumCount)} ${preview.albumCount === 1 ? "album" : "albums"} in the background · Aurora remains usable`,
    });
    void libraryIntakeAdapter.apply(request)
      .then(async (result) => {
        const refreshed = await refreshCatalogIfChanged();
        if (!appMountedRef.current) return;
        if (result.cleanupWarnings.length > 0 || result.status === "completedWithWarnings") {
          setBackgroundIntakeNotice({
            status: "failed",
            message: `Albums cataloged with attention needed · ${result.cleanupWarnings[0] ?? "Open Add Music for details."}`,
          });
          return;
        }
        setBackgroundIntakeNotice({
          status: "completed",
          message: `${formatCount(result.albumCount)} ${result.albumCount === 1 ? "album" : "albums"} added · catalog updated and available covers checked${refreshed ? "" : " · Aurora refresh is catching up"}`,
        });
      })
      .catch((error: unknown) => {
        if (!appMountedRef.current) return;
        setBackgroundIntakeNotice({
          status: "failed",
          message: `Add Music needs attention · ${error instanceof Error ? error.message : String(error)}`,
        });
      })
      .finally(() => {
        backgroundIntakeRunningRef.current = false;
      });
  }, [refreshCatalogIfChanged]);

  useEffect(() => {
    if (backgroundIntakeNotice?.status !== "completed") return;
    const completedNotice = backgroundIntakeNotice;
    const timeout = window.setTimeout(() => {
      setBackgroundIntakeNotice((current) => current === completedNotice ? null : current);
    }, 10_000);
    return () => window.clearTimeout(timeout);
  }, [backgroundIntakeNotice]);

  const [universePeriod, setUniversePeriod] = useState<UniversePeriod>("recent");
  const [searchHelpOpen, setSearchHelpOpen] = useState(false);
  const { loadMoreExplorerResults, submitExplorerSearch } = useExplorerResults({
    explorer: explorerWorkspace, workspace: workspaceRestoration, activeNav, artistPageName, libraryReady,
    initialSelectedAlbumId: initialViewPreferences.selectedAlbumId,
    selection: {
      selectedAlbumIdRef, selectedTrackRef, albumRequestRef, setSelectedAlbumId, setSelectedTrack,
      setAlbumTracks, setAlbumTracksTruncated, setAlbumDetailState, setAlbumFileRefreshRequest
    },
  });

  function playTrack(
    track: Track,
    queue = albumTracks.some((candidate) => candidate.id === track.id)
      ? albumTracks
      : explorerTracks.length > 0
        ? explorerTracks
        : snapshot?.tracks ?? [],
  ) {
    endGenreQueue();
    selectTrack(track);
    void playback.play(queue, track.id);
  }

  function explorePublisher(publisher: string) {
    transitionContent(() => {

      setActiveNav("Albums");
      expandLibraryNavigation();
      setExplorerView("albums");
      setExplorerFilters({
        ...defaultExplorerFilters,
        query: `publisher:"${publisher.replace(/"/g, '\\"')}"`,
        sort: "releaseYearDesc",
      });
    }, "page");
  }

  function exploreYear(selection: YearSelection) {
    transitionContent(() => {

      setActiveNav("Songs");
      expandLibraryNavigation();
      setExplorerView("tracks");
      setExplorerFilters({
        ...defaultExplorerFilters,
        yearBasis: selection.basis,
        yearFrom: selection.year,
        yearTo: selection.year,
        yearMissing: selection.year === null,
        sort: selection.basis === "release" ? "releaseYearDesc" : "albumAsc",
      });
    }, "page");
  }

  async function playChartQueue(tracks: Track[]): Promise<boolean> {
    if (!tracks.length) return false;
    endGenreQueue();
    const next = await playback.play(tracks, tracks[0].id);
    if (next) selectTrack(tracks[0]);
    return Boolean(next);
  }

  async function playChartSelection() {
    if (!chartSelection || chartPlaybackBusy) return;
    setChartPlaybackBusy(true);
    try {
      if (chartSelection.kind === "singles" && chartSelection.entry.matchedTrackId) {
        const track = selectedTrack?.id === chartSelection.entry.matchedTrackId
          ? selectedTrack
          : await loadChartEntryTrack(chartSelection.entry.matchedTrackId);
        await playChartQueue([track]);
        return;
      }
      if (chartSelection.kind === "albums" && chartSelection.entry.matchedAlbumId) {
        const detail = await loadAlbumDetail(chartSelection.entry.matchedAlbumId);
        await playChartQueue(detail.tracks);
      }
    } catch (error) {
      console.warn("Aurora could not play this chart selection", error);
    } finally {
      setChartPlaybackBusy(false);
    }
  }

  function openChartSelectionInLibrary() {
    transitionContent(() => {

      if (!chartSelection) return;
      expandLibraryNavigation();
      if (chartSelection.kind === "albums") {
        setActiveNav("Albums");
        setExplorerView("albums");
        setExplorerFilters({ ...defaultExplorerFilters, query: chartAlbumSearchQuery(chartSelection.entry), sort: "yearDesc" });
        return;
      }
      setActiveNav("Songs");
      setExplorerView("tracks");
      setExplorerFilters({ ...defaultExplorerFilters, query: chartSelection.entry.title, sort: "artistAsc" });
    }, "page");
  }

  function goToRatingAlbum(album: RatingAlbum) {
    transitionContent(() => {

      pendingExplorerAlbumIdRef.current = album.id;
      setSelectedAlbumId(album.id);
      setActiveNav("Albums");
      expandLibraryNavigation();
      setExplorerView("albums");
      setExplorerFilters(defaultExplorerFilters);
    }, "page");
  }

  function openSonicAlbum(album: SonicAlbum) {
    transitionContent(() => {
      pendingExplorerAlbumIdRef.current = album.albumId;
      setSelectedAlbumId(album.albumId);
      setInspectorView("album"); setTagSelectionKind("album");
      setActiveNav("Albums"); expandLibraryNavigation(); setExplorerView("albums");
      setExplorerFilters({ ...defaultExplorerFilters, query: chartAlbumSearchQuery({ title: album.title, matchedAlbumTitle: null }), sort: "yearDesc" });
    }, "page");
  }
  async function playSonicAlbum(album: SonicAlbum) {
    const detail = await loadAlbumDetail(album.albumId);
    const tracks = detail.tracks.filter(track => track.loveState !== "banned");
    if (!tracks.length) throw new Error("This album has no eligible playable tracks.");
    endGenreQueue();
    await playback.play(tracks, tracks[0].id);
  }
  function albumSonicPanel(albumId: string) {
    return <><button type="button" className="track-album-link" onClick={() => {
      setMusicLibraryPlaybackError(null);
      void openMusicLibraryAlbum(albumId).catch((reason: unknown) => {
        setMusicLibraryPlaybackError(reason instanceof Error ? reason.message : String(reason));
      });
    }}>Open album in Music Library</button><AlbumSidesPanel key={`sides-${albumId}`} albumId={albumId} onOpenAlbum={openSonicAlbum} onPlay={async selected => {
      const detail = await loadAlbumDetail(selected[0].albumId);
      const keys = new Set(selected.map(t => t.trackKey));
      const tracks = detail.tracks.filter(t => keys.has(t.trackKey) && t.loveState !== "banned");
      if (tracks.length !== keys.size) throw new Error("Some selected tracks are no longer available. Explore the album again.");
      endGenreQueue();
      await playback.play(tracks, tracks[0].id);
    }} /><SonicAlbumPanel key={albumId} albumId={albumId} onOpenAlbum={openSonicAlbum} onPlayAlbum={playSonicAlbum}
      radioBusy={sonicRadio.busy} radioMessage={sonicRadio.message} radioActive={Boolean(sonicRadio.session)} onStopRadio={sonicRadio.stop}
      onRadio={(album, rating, genre, coverage) => { endGenreQueue(); void sonicRadio.startAlbum(album, rating, genre, coverage); }} /></>;
  }

  function openTrackAlbum(track: Track) {
    if (!track.albumId) return;
    openAlbum(track.albumId, track.album);
  }

  function openAlbum(albumId: string, albumTitle: string) {
    transitionContent(() => {
      pendingExplorerAlbumIdRef.current = albumId;
      setSelectedAlbumId(albumId);
      setInspectorView("album");
      setTagSelectionKind("album");
      setActiveNav("Albums");
      expandLibraryNavigation();
      setExplorerView("albums");
      setExplorerFilters({
        ...defaultExplorerFilters,
        query: chartAlbumSearchQuery({ title: albumTitle, matchedAlbumTitle: null }),
        sort: "yearDesc",
      });
    }, "page");
  }

  function exploreRatingCollection(mode: RatingMode, rating: number | null) {
    transitionContent(() => {

      expandLibraryNavigation();
      if (mode === "tracks") {
        setActiveNav("Songs");
        setExplorerView("tracks");
        setExplorerFilters({
          ...defaultExplorerFilters,
          rating: (rating ?? "unrated") as ExplorerFilters["rating"],
          sort: rating === null ? "newest" : "ratingDesc",
        });
        return;
      }
      setActiveNav("Albums");
      setExplorerView("albums");
      setExplorerFilters({
        ...defaultExplorerFilters,
        rating: (rating ?? "unrated") as ExplorerFilters["rating"],
        sort: rating === null ? "yearDesc" : "ratingDesc",
      });
    }, "page");
  }

  function changeExplorerView(view: ExplorerView) {
    if (view === explorerView) return;
    setExplorerSelection(null);
    setExplorerView(view);
    setExplorerFilters((current) => explorerSorts[view].includes(current.sort)
      ? current
      : { ...current, sort: defaultExplorerSort[view] });
    if (view !== "albums") setSelectedAlbumId(null);
  }

  const { rememberCurrentView, goBack, setActiveNav, navigate, openSavedExplorerView } = useWorkspaceNavigation({
    navigation: navigationState, workspace: workspaceRestoration, explorer: explorerWorkspace, activeNav, setActiveNavState,
    setHistoryLoadingMore, setReviewLoadingMore, changeExplorerView, expandLibraryNavigation,
    selection: {
      selectedAlbumId, setSelectedAlbumId, albumTracks, setAlbumTracks, albumTracksTruncated, setAlbumTracksTruncated,
      albumDetailState, setAlbumDetailState, selectedArtistId, setSelectedArtistId, selectedTrack, setSelectedTrack,
      inspectorView, setInspectorView, tagSelectionKind, setTagSelectionKind, inspectorArtistName, setInspectorArtistName,
      artistDetail, setArtistDetail, artistIntelligence, setArtistIntelligence, artistWorldState, setArtistWorldState,
      artistWorldError, setArtistWorldError, albumRequestRef, artistRequestRef
    },
  });

  // Assistants in Aurora or a terminal can open a search here and send genre changes for review.
  const openSavedExplorerViewRef = useRef(openSavedExplorerView);
  useLayoutEffect(() => { openSavedExplorerViewRef.current = openSavedExplorerView; }, [openSavedExplorerView]);
  useEffect(() => {
    let disposed = false;
    const unlisteners: (() => void)[] = [];
    const keep = (unlisten: () => void) => { if (disposed) unlisten(); else unlisteners.push(unlisten); };
    void loadGenreProposals()
      .then((proposals) => { if (!disposed) setGenreProposals(proposals.filter((proposal) => proposal.status === "pending" || proposal.status === "applying")); })
      .catch(() => undefined);
    void listenToAssistantShow(({ view, query }) => {
      const explorerView = view === "songs" ? "tracks" : view;
      openSavedExplorerViewRef.current(explorerView, { ...defaultExplorerFilters, sort: defaultExplorerSort[explorerView], query });
      setSyncMessage(`An AI assistant opened ${view}: ${query}`);
    }).then(keep).catch(() => undefined);
    void listenToGenreProposals((proposal) => {
      setGenreProposals((current) => upsertProposal(current, proposal));
      if (proposal.status === "pending" && proposal.albums.every((album) => album.status === "pending")) setProposalsOpen(true);
    }).then(keep).catch(() => undefined);
    return () => {
      disposed = true;
      unlisteners.forEach((unlisten) => unlisten());
    };
  }, []);
  const proposalsWaiting = genreProposals
    .filter((proposal) => proposal.status === "pending")
    .reduce((count, proposal) => count + proposal.albums.filter((album) => album.status === "pending" || album.status === "failed").length, 0);

  /** Checks albums by sound; findings open in Review genre changes. */
  async function checkGenres(albumIds?: readonly string[]): Promise<string> {
    const result = await checkGenresBySound(albumIds);
    const proposal = result.proposal;
    if (proposal) {
      setGenreProposals((current) => upsertProposal(current, proposal));
      setProposalsOpen(true);
    }
    return soundCheckSummary(result, Boolean(albumIds));
  }

  async function runSoundCheck() {
    setSoundCheckBusy(true);
    setSoundCheckMessage(null);
    try {
      setSoundCheckMessage(await checkGenres());
    } catch (reason) {
      setSoundCheckMessage(reason instanceof Error ? reason.message : String(reason));
    } finally {
      setSoundCheckBusy(false);
    }
  }

  function expandLibraryNavigation() {
    setLayoutPreferences((current) => current.libraryExpanded
      ? current
      : { ...current, libraryExpanded: true });
  }

  function focusArtist(artist: Pick<Artist, "id">, destination: "tracks" | "albums" = "tracks") {
    transitionContent(() => {
      setSelectedArtistId(artist.id);
      setActiveNav(destination === "albums" ? "Albums" : "Artists");
      expandLibraryNavigation();
      setExplorerView(destination);
      setExplorerFilters((current) => ({ ...current, artist: artist.id, sort: defaultExplorerSort[destination] }));
      if (destination === "albums") setSelectedAlbumId(null);
      openArtistInspector(artist.id);
    }, "artist-detail");
  }

  function exploreArtistInLibrary(artistName: string) {
    transitionContent(() => {

      setActiveNav("Artists");
      expandLibraryNavigation();
      setExplorerView("tracks");
      setExplorerFilters((current) => ({ ...current, artist: artistName, sort: "newest" }));
    }, "page");
  }

  function openArtistAlbums(artistName: string) {
    const artist = artistName.trim();
    if (!artist || artist === artistPageName) return;
    transitionContent(() => {
      rememberCurrentView(true);
      setVisitedArtists((current) => current.includes(artist) ? current : [...current, artist].slice(-50));
      setNavigationRevision((value) => value + 1);
      setArtistPageName(artist);
    }, "page");
  }

  function exploreGenreInLibrary(genre: string) {
    transitionContent(() => {

      setActiveNav("Songs");
      expandLibraryNavigation();
      setExplorerView("tracks");
      setExplorerFilters({ ...defaultExplorerFilters, genre, sort: "newest" });
    }, "page");
  }

  function dropRemovedAlbumFromView(albumId: string) {
    // Invalidate pending requests before removing the row, so stale detail/page responses cannot restore it.
    if (selectedAlbumIdRef.current === albumId) albumRequestRef.current += 1;
    exploreRequestRef.current += 1;
    setIsLoadingMore(false);
    setExplorerLoadState("ready");
    setExplorerAlbums((current) => current.filter((album) => album.id !== albumId));
    setExplorerTracks((current) => current.filter((track) => track.albumId !== albumId));
    setExplorerSelection((current) => current === null ? null : current.kind === "albums"
      ? { ...current, albums: current.albums.filter((album) => album.id !== albumId) }
      : { ...current, tracks: current.tracks.filter((track) => track.albumId !== albumId) });
    setSelectedAlbumId((current) => current === albumId ? null : current);
    setAlbumTracks((current) => current.filter((track) => track.albumId !== albumId));
    if (selectedTrackRef.current?.albumId === albumId) setSelectedTrack(null);
  }

  async function handleAlbumRemoved(albumId: string, warnings: string[], destination: string) {
    dropRemovedAlbumFromView(albumId);
    const message = warnings.length > 0
      ? `Album removed from Music Library. ${warnings.join(" ")}`
      : `Album moved to ${destination} and removed from Music Library.`;
    try {
      await refreshCatalogIfChanged();
      setSyncMessage(message);
    } catch (error) {
      setSyncMessage(`${message} Catalog refresh needs a retry: ${error instanceof Error ? error.message : String(error)}`);
      throw error;
    }
  }

  /** One album keeps the preview-first review; several are reviewed as a list and removed in turn. */
  function requestAlbumRemoval(albums: readonly ExplorerAlbum[]) {
    if (albumOperationBusy || albums.length === 0) return;
    if (albums.length === 1) setAlbumMoveRequest({ album: albums[0], mode: "remove" });
    else setAlbumBatchRemoval({ albums: albums.map(({ id, title, artist, totalTracks }) => ({ id, title, artist, totalTracks })) });
  }

  async function handleAlbumBatchFinished(summary: AlbumBatchRemovalSummary) {
    const message = summary.failure
      ? `Removed ${summary.removed} of ${summary.total} albums. Stopped at ${summary.failure}`
      : `Removed ${summary.removed} of ${summary.total} albums to D:\\MUSIC_NOT_ALBUMS.${summary.warnings.length ? ` ${summary.warnings.join(" ")}` : ""}`;
    if (summary.removed === 0) {
      setSyncMessage(message);
      return;
    }
    try {
      await refreshCatalogIfChanged();
      setSyncMessage(message);
    } catch (error) {
      setSyncMessage(`${message} Catalog refresh needs a retry: ${error instanceof Error ? error.message : String(error)}`);
      throw error;
    }
  }

  async function deleteExplorerAlbumTracks(tracks: readonly Track[]) {
    const albumId = tracks[0]?.albumId;
    if (!albumId || tracks.some((track) => track.albumId !== albumId)) {
      throw new Error("Every selected track must belong to the open album.");
    }
    try {
      const result = await deleteAlbumTracks(albumId, tracks);
      const deletedKeys = new Set(result.deletedTrackKeys);
      const deletedTracks = tracks.filter((track) => deletedKeys.has(track.trackKey));
      if (deletedTracks.length === 0) {
        throw new Error(result.failures[0]?.message ?? "Aurora could not delete the selected tracks.");
      }
      // A catalog or album request that began before deletion must not restore its stale row.
      albumRequestRef.current += 1;
      exploreRequestRef.current += 1;
      setIsLoadingMore(false);
      setExplorerLoadState("ready");
      const isDeleted = (candidate: Track) => deletedKeys.has(candidate.trackKey);
      const selectedAlbum = explorerAlbums.find((album) => album.id === albumId);
      const removesAlbum = Boolean(selectedAlbum && selectedAlbum.totalTracks <= deletedTracks.length);
      const deletedRated = deletedTracks.filter((track) => track.rating !== null).length;
      const deletedLoved = deletedTracks.filter((track) => track.loved).length;
      const deletedDuration = deletedTracks.reduce((total, track) => total + (track.durationSeconds ?? 0), 0);

      setAlbumTracks((current) => current.filter((candidate) => !isDeleted(candidate)));
      setExplorerTracks((current) => current.filter((candidate) => !isDeleted(candidate)));
      setYearAlbumTracks((current) => current.filter((candidate) => !isDeleted(candidate)));
      setRatingAlbumTracks((current) => current.filter((candidate) => !isDeleted(candidate)));
      setPublisherAlbumTracks((current) => current.filter((candidate) => !isDeleted(candidate)));
      setExplorerAlbums((current) => removesAlbum
        ? current.filter((album) => album.id !== albumId)
        : current.map((album) => album.id === albumId ? applyAlbumTrackMetricsProjection({
          ...album,
          totalTracks: Math.max(0, album.totalTracks - deletedTracks.length),
          ratedTracks: Math.max(0, album.ratedTracks - deletedRated),
          lovedTracks: Math.max(0, album.lovedTracks - deletedLoved),
          durationSeconds: album.durationSeconds === null
            ? null
            : Math.max(0, album.durationSeconds - deletedDuration),
        }, albumTracks.filter((candidate) => !isDeleted(candidate))) : album));
      setSnapshot((current) => current ? {
        ...current,
        tracks: current.tracks.filter((candidate) => !isDeleted(candidate)),
        summary: {
          ...current.summary,
          songs: Math.max(0, current.summary.songs - deletedTracks.length),
          albums: Math.max(0, current.summary.albums - (removesAlbum ? 1 : 0)),
          rated: Math.max(0, current.summary.rated - deletedRated),
          loved: Math.max(0, current.summary.loved - deletedLoved),
        },
      } : current);
      setGenreDetail((current) => current ? {
        ...current,
        highlights: current.highlights.filter((candidate) => !isDeleted(candidate)),
      } : current);
      if (selectedTrackRef.current && deletedKeys.has(selectedTrackRef.current.trackKey)) setSelectedTrack(null);
      if (removesAlbum) setSelectedAlbumId(null);

      const deletedLabel = `${formatCount(deletedTracks.length)} ${deletedTracks.length === 1 ? "track" : "tracks"}`;
      const failureLabel = result.failures.length > 0
        ? ` · ${formatCount(result.failures.length)} could not be deleted`
        : "";
      setSyncMessage(`Deleted ${deletedLabel} from disk${failureLabel} · notifying Music Library`);
      await handleCatalogSync(result.catalogSync, true);
    } catch (error) {
      setSyncMessage(`Could not delete the selected tracks: ${error instanceof Error ? error.message : String(error)}`);
      throw error;
    }
  }

  function submitSearch(event: FormEvent) {
    event.preventDefault();
    setSearchHelpOpen(false);
    if (explorerViewForDestination(activeNav)) submitExplorerSearch();
  }

  const explorerAlbumInspectorContext = artistPageName === null && explorerViewForDestination(activeNav) !== null && explorerView === "albums"
    ? resolveExplorerAlbumInspectorContext(explorerAlbums, selectedAlbumId, albumTracks, selectedTrack)
    : null;
  // The inspector's Remove button covers the whole selection when the open album is part of it.
  const inspectorRemovalAlbums: readonly ExplorerAlbum[] = !explorerAlbumInspectorContext ? []
    : explorerSelection?.kind === "albums" && explorerSelection.albums.length > 1
      && explorerSelection.albums.some((album) => album.id === explorerAlbumInspectorContext.album.id)
      ? explorerSelection.albums : [explorerAlbumInspectorContext.album];
  const selectedInspectorTrack = explorerAlbumInspectorContext
    ? explorerAlbumInspectorContext.track
    : selectedTrack;
  // Playback is the Track tab's source of truth, independent of browsing and tags.
  const inspectorTrack = playback.state.currentTrack ?? selectedInspectorTrack;
  const { trackHistory, catalogChartRanks } = useInspectorMetadata({
    selectedTrack, inspectorTrack, setSelectedTrack, selectedAlbumId, albumTracks, explorerView,
    explorerTracks, explorerAlbums, selectedYearAlbum, snapshot, yearAlbumTracks,
    ratingAlbumTracks, publisherAlbumTracks, genreDetail,
  });
  const inspectorTrackPopularity = useTrackPopularity(inspectorTrack);
  const inspectorAlbumYear = inspectorTrack?.originalYear ?? inspectorTrack?.releaseYear;
  const inspectorAlbumLabel = inspectorTrack
    ? `${inspectorTrack.album}${inspectorAlbumYear ? ` (${inspectorAlbumYear})` : ""}`
    : "";
  const inspectorAlbumAvailable = Boolean(
    explorerAlbumInspectorContext
    || (activeNav === "Publishers" && selectedPublisherAlbum)
    || (activeNav === "Years" && selectedYearAlbum)
    || (activeNav === "Ratings" && selectedRatingAlbum)
    || (activeNav === "Charts" && chartSelection?.kind === "albums"),
  );
  const inspectorArtistCandidate = explorerAlbumInspectorContext?.artistName
    ?? (selectedInspectorTrack ? displayTrackArtist(selectedInspectorTrack) : null)
    ?? inspectorArtistName;
  const albumTagTarget = explorerAlbumInspectorContext
    ? { kind: "album" as const, albumId: explorerAlbumInspectorContext.album.id, label: explorerAlbumInspectorContext.album.title }
    : activeNav === "Publishers" && selectedPublisherAlbum
      ? { kind: "album" as const, albumId: selectedPublisherAlbum.id, label: selectedPublisherAlbum.title }
      : activeNav === "Years" && selectedYearAlbum
        ? { kind: "album" as const, albumId: selectedYearAlbum.id, label: selectedYearAlbum.title }
        : activeNav === "Ratings" && selectedRatingAlbum
          ? { kind: "album" as const, albumId: selectedRatingAlbum.id, label: selectedRatingAlbum.title }
          : activeNav === "Charts" && chartSelection?.kind === "albums" && chartSelection.entry.matchedAlbumId
            ? { kind: "album" as const, albumId: chartSelection.entry.matchedAlbumId, label: chartSelection.entry.title }
            : null;
  const explorerTagTarget = !shouldUseExplorerTagSelection(activeNav)
    ? undefined
    : explorerSelection?.kind === "tracks"
      ? explorerSelection.tracks.length === 0
        ? null
        : explorerSelection.tracks.length === 1
          ? {
            kind: "track" as const,
            trackId: explorerSelection.tracks[0].id,
            trackKey: explorerSelection.tracks[0].trackKey,
            label: explorerSelection.tracks[0].title,
          }
          : {
            kind: "tracks" as const,
            tracks: explorerSelection.tracks.map((track) => ({ trackId: track.id, trackKey: track.trackKey })),
            label: `${formatCount(explorerSelection.tracks.length)} tracks selected`,
          }
      : explorerSelection?.kind === "albums"
        ? explorerSelection.albums.length === 0
          ? null
          : explorerSelection.albums.length === 1
            ? { kind: "album" as const, albumId: explorerSelection.albums[0].id, label: explorerSelection.albums[0].title }
            : {
              kind: "albums" as const,
              albumIds: explorerSelection.albums.map((album) => album.id),
              label: `${formatCount(explorerSelection.albums.length)} albums selected`,
            }
        : undefined;
  const tagEditorTarget = explorerTagTarget !== undefined
    ? explorerTagTarget
    : tagSelectionKind === "album"
      ? albumTagTarget
      : selectedInspectorTrack
        ? { kind: "track" as const, trackId: selectedInspectorTrack.id, trackKey: selectedInspectorTrack.trackKey, label: selectedInspectorTrack.title }
        : null;
  const tagEditorKey = !tagEditorTarget
    ? "none"
    : tagEditorTarget.kind === "album"
      ? `album:${tagEditorTarget.albumId}:${albumTracks.length}`
      : tagEditorTarget.kind === "track"
        ? `track:${tagEditorTarget.trackKey}:${inlineTagRevisions[tagEditorTarget.trackKey] ?? 0}`
        : tagEditorTarget.kind === "albums"
          ? `albums:${tagEditorTarget.albumIds.join("|")}`
          : `tracks:${tagEditorTarget.tracks.map((track) => `${track.trackKey}:${inlineTagRevisions[track.trackKey] ?? 0}`).join("|")}`;

  const explorerLoaded = explorerView === "tracks"
    ? explorerTracks.length
    : explorerView === "albums"
      ? explorerAlbums.length
      : explorerArtists.length;
  const currentExplorerCount = explorerCount?.key === explorerCountKey(explorerView, explorerFilters)
    ? explorerCount.total
    : null;
  const explorerCountNoun = explorerView === "tracks"
    ? ["song", "songs"] as const
    : explorerView === "albums"
      ? ["album", "albums"] as const
      : ["artist", "artists"] as const;
  const showExplorerCount = snapshot !== null
    && artistPageName === null
    && !["Inbox", "Observatory", "Charts", "Playlists", "History", "Genres", "Publishers", "Years", "Ratings"].includes(activeNav);
  const catalogSearch = explorerViewForDestination(activeNav) !== null;
  const topbarSearchValue = activeNav === "Playlists" || activeNav === "Inbox"
    ? ""
    : activeNav === "Observatory"
      ? reviewSearch
      : activeNav === "History"
        ? historySearch
        : activeNav === "Genres"
          ? genreSearch
          : activeNav === "Publishers"
            ? publisherSearch
            : activeNav === "Years"
              ? ""
              : explorerFilters.query;
  const topbarSearchPlaceholder = activeNav === "Playlists"
    ? "Playlist search is coming soon…"
    : activeNav === "Inbox"
      ? "Inbox search is coming after folder monitoring…"
      : activeNav === "Observatory"
        ? "Search artists to review…"
        : activeNav === "History"
          ? "Search listening history…"
          : activeNav === "Genres"
            ? "Search your genre atlas…"
            : activeNav === "Publishers"
              ? "Search publishers…"
              : activeNav === "Years"
                ? "Year search arrives with the timeline…"
                : explorerView === "tracks"
                  ? "Search year:1985..1987, OR, NOT…"
                  : "Search your universe…";
  const topbarSearchLabel = activeNav === "Playlists"
    ? "Playlist search is not available yet"
    : activeNav === "Inbox"
      ? "Inbox search is not available yet"
      : activeNav === "Observatory"
        ? "Search MusicBrainz review artists"
        : activeNav === "History"
          ? "Search listening history"
          : activeNav === "Genres"
            ? "Search genres"
            : activeNav === "Publishers"
              ? "Search publishers"
              : activeNav === "Years"
                ? "Year search is not available yet"
                : "Search your music universe";

  function updateTopbarSearch(value: string) {
    if (artistPageName) {
      rememberCurrentView(true);
      setNavigationRevision((revision) => revision + 1);
    }
    setArtistPageName(null);
    if (activeNav === "Inbox") return;
    if (activeNav === "Observatory") setReviewSearch(value);
    else if (activeNav === "History") setHistorySearch(value);
    else if (activeNav === "Genres") setGenreSearch(value);
    else if (activeNav === "Publishers") setPublisherSearch(value);
    else if (activeNav === "Years") return;
    else setExplorerFilters((current) => ({ ...current, query: value }));
  }

  const summary = snapshot?.summary;
  const stats = [
    { label: "Songs", value: summary?.songs, detail: "indexed", icon: Music2, tone: "violet" },
    { label: "Albums", value: summary?.albums, detail: "releases", icon: Album, tone: "cyan" },
    { label: "Artists", value: summary?.artists, detail: "worlds", icon: UsersRound, tone: "amber" },
    { label: "Loved", value: summary?.loved, detail: "favorites", icon: Heart, tone: "rose" },
  ];
  const leftSidebarAction = layoutPreferences.leftSidebar === "expanded"
    ? "Switch left sidebar to icon-only mode"
    : layoutPreferences.leftSidebar === "icons"
      ? "Collapse left sidebar"
      : "Expand left sidebar";
  const LeftSidebarIcon = layoutPreferences.leftSidebar === "expanded"
    ? PanelLeft
    : layoutPreferences.leftSidebar === "icons"
      ? PanelLeftClose
      : PanelLeftOpen;
  const rightSidebarAction = layoutPreferences.rightSidebar === "expanded"
    ? "Collapse right sidebar"
    : "Expand right sidebar";
  const RightSidebarIcon = layoutPreferences.rightSidebar === "expanded"
    ? PanelRightClose
    : PanelRightOpen;
  const activeDisplayView = displayViewByDestination[activeNav];
  const activeDisplayPreferences = effectiveDisplayPreferences(displayPreferences, activeDisplayView);
  const catalogNoticeMessage = catalogSyncNotice ? catalogSyncMessage(catalogSyncNotice) : null;

  return (
    <ShortcutRatingSaveContext value={shortcutRatingSaves}>
    <PlaylistAuthoringContext value={setPlaylistSelection}>
    <MediaContextMenuProvider playlists={savedPlaylists}
      onPlay={async tracks => { endGenreQueue(); const result = await playback.play(tracks, tracks[0].id); if (result) selectTrack(tracks[0]); return Boolean(result); }}
      onEnqueue={async (tracks, next) => Boolean(await playback.enqueue(tracks, next))}
      onOpenAlbum={openTrackAlbum} onOpenArtist={openArtistAlbums} onOpenTags={setContextTags} onCheckGenre={checkGenres}
      onRate={(track, rating) => saveInlineTagChange(track, { ...tagValuesForTrack(track), rating })}
      onPlaylistSaved={() => setPlaylistsReloadToken(value => value + 1)}>
    <div
      className="app-shell"
      data-left-sidebar={layoutPreferences.leftSidebar}
      data-right-sidebar={artistPageName || activeNav === "Playlists" ? "collapsed" : layoutPreferences.rightSidebar}
      data-inbox={activeNav === "Inbox" ? "true" : undefined}
      data-text-size={displayPreferences.global.textSize}
      data-cover-size={displayPreferences.global.coverSize}
    >
      {playlistDraft && <PlaylistComposer draft={playlistDraft} onClose={() => setPlaylistDraft(null)} onSaved={() => { setPlaylistDraft(null); setPlaylistsReloadToken(v=>v+1); setPlaylistSaveMessage("Playlist saved in Music Library and Aurora."); }} />}
      {playlistSelection && <PlaylistAuthoringDialog selection={playlistSelection} onClose={()=>setPlaylistSelection(null)} onSaved={()=>{setPlaylistSelection(null);setPlaylistsReloadToken(v=>v+1);setPlaylistSaveMessage("Playlist saved in Music Library and Aurora.");}} />}
      {contextTags && <ContextTagDialog onClose={() => setContextTags(null)}><TagEditor
        target={contextTags.albumIds?.length ? { kind: "albums", albumIds: [...contextTags.albumIds], label: contextTags.label } : { kind: "tracks", tracks: (contextTags.tracks ?? []).map(track => ({ trackId: track.id, trackKey: track.trackKey })), label: contextTags.label }}
        onTracksChange={applyTrackChanges} onCatalogSync={refreshTagEditorCatalogViews} onAlbumRenamed={refreshAfterAlbumRename} /></ContextTagDialog>}
      {proposalsOpen && <Suspense fallback={null}><LazyAssistantProposalsDialog proposals={genreProposals} onClose={() => setProposalsOpen(false)}
        onProposalChange={(proposal) => setGenreProposals((current) => upsertProposal(current, proposal))}
        onClear={(proposalId) => setGenreProposals((current) => current.filter((proposal) => proposal.id !== proposalId))}
        onApplied={(albums) => void refreshTagEditorCatalogViews({ status: "pending", pendingFolderCount: albums })} /></Suspense>}
      {librarySyncOpen && <LibrarySyncDialog onClose={() => setLibrarySyncOpen(false)} onCatalogSync={(sync) => void handleCatalogSync(sync)}
        onOpenAlbum={(albumId, albumTitle) => { setLibrarySyncOpen(false); openAlbum(albumId, albumTitle); }} />}
      {playlistSaveMessage && <div className="curation-message" role="status">{playlistSaveMessage}<button type="button" aria-label="Dismiss playlist message" onClick={()=>setPlaylistSaveMessage(null)}>×</button></div>}
      {layoutPreferences.leftSidebar !== "collapsed" && <aside className="sidebar">
        <div className="brand">
          <div className="brand__mark"><AudioLines aria-hidden="true" /></div>
          <div><strong>Aurora</strong><span>your music, your universe</span></div>
        </div>

        <p className="sidebar__label">Navigation</p>
        <SidebarNavigation
          key={layoutPreferences.leftSidebar}
          activeDestination={activeNav}
          sidebarMode={layoutPreferences.leftSidebar}
          libraryExpanded={layoutPreferences.libraryExpanded}
          playlistsExpanded={layoutPreferences.playlistsExpanded}
          playlists={savedPlaylists}
          selectedPlaylistId={selectedPlaylistId}
          playlistsLoading={playlistsLoading}
          playlistsError={playlistsError}
          onLibraryExpandedChange={(libraryExpanded) => setLayoutPreferences((current) => ({
            ...current,
            libraryExpanded,
          }))}
          onPlaylistsExpandedChange={(playlistsExpanded) => setLayoutPreferences((current) => ({
            ...current,
            playlistsExpanded,
          }))}
          onNavigate={navigate}
          onSelectPlaylist={(id) => { setSelectedPlaylistId(id); navigate("Playlists"); }}
          savedViews={savedViews}
          onSelectSavedView={(view) => openSavedExplorerView(view.view,view.filters)}
        />

        <div className="profile">
          <CircleUserRound aria-hidden="true" />
          <span><strong>Jørn</strong><small>Aurora 0.86.11</small></span>
          <Settings aria-hidden="true" />
        </div>
      </aside>}

      <header className="topbar">
        <div className="topbar__primary">
          <button
            type="button"
            className="layout-toggle"
            data-mode={layoutPreferences.leftSidebar}
            aria-label={leftSidebarAction}
            title={`${leftSidebarAction}. Current mode: ${layoutPreferences.leftSidebar}.`}
            onClick={() => setLayoutPreferences((current) => ({
              ...current,
              leftSidebar: nextLeftSidebarMode(current.leftSidebar),
            }))}
          >
            <LeftSidebarIcon aria-hidden="true" />
          </button>
          <form className={`search${activeNav === "Years" || activeNav === "Inbox" || activeNav === "Playlists" ? " is-disabled" : ""}`} role="search" onSubmit={submitSearch}
            onBlur={(event) => {
              if (!event.currentTarget.contains(event.relatedTarget)) setSearchHelpOpen(false);
            }}
            onKeyDown={(event) => {
              if (event.key !== "Escape" || !searchHelpOpen) return;
              event.stopPropagation();
              setSearchHelpOpen(false);
              searchRef.current?.focus();
            }}
          >
            <Search aria-hidden="true" />
            <input
              ref={searchRef}
              value={topbarSearchValue}
              onPointerDownCapture={(event) => {
                if (!preparePopulatedInputForFocus(event.currentTarget)) return;
                event.preventDefault();
                event.currentTarget.focus();
              }}
              onChange={(event) => updateTopbarSearch(event.target.value)}
              placeholder={topbarSearchPlaceholder}
              aria-label={topbarSearchLabel}
              aria-describedby={catalogSearch ? "catalog-search-hint" : undefined}
              disabled={activeNav === "Years" || activeNav === "Inbox" || activeNav === "Playlists"}
            />
            {topbarSearchValue
              ? <button type="button" aria-label="Clear search" onClick={() => updateTopbarSearch("")}><X aria-hidden="true" /></button>
              : activeNav !== "Years" && activeNav !== "Inbox" && activeNav !== "Playlists" ? <kbd>Ctrl K</kbd> : null}
            {catalogSearch && (
              <button type="button" className="search-help-toggle" aria-expanded={searchHelpOpen}
                aria-controls={searchHelpOpen ? "catalog-search-help" : undefined}
                onClick={() => {
                  setSearchHelpOpen((open) => !open);
                  searchRef.current?.focus();
                }}>
                Syntax
              </button>
            )}
            {catalogSearch && searchHelpOpen && (
              <CatalogSearchHelp query={topbarSearchValue} view={explorerView} onInsert={(query) => {
                updateTopbarSearch(query);
                searchRef.current?.focus();
              }} />
            )}
            {catalogSearch && !searchHelpOpen && <CatalogSearchHint query={topbarSearchValue} />}
          </form>
          {showExplorerCount ? (
            <output className="search-result-count" aria-live="polite" aria-busy={currentExplorerCount === null}>
              {currentExplorerCount === null ? (
                <>Counting {explorerCountNoun[1]}…</>
              ) : (
                <><strong>{formatCount(currentExplorerCount)}</strong> {currentExplorerCount === 1 ? explorerCountNoun[0] : explorerCountNoun[1]}</>
              )}
            </output>
          ) : null}
          <div className="topbar__status">
            {Object.entries(tagSaveErrors).map(([trackKey, message]) => (
              <span className="tag-save-error" role="alert" key={trackKey}>
                <span title={message}>{message}</span>
                <button type="button" aria-label={`Dismiss tag save error: ${message}`}
                  onClick={() => dismissTagSaveError(trackKey)}><X size={14} aria-hidden="true" /></button>
              </span>
            ))}
            {backgroundIntakeNotice && (
              <span
                className="tag-sync-message intake-background-message"
                data-intake-status={backgroundIntakeNotice.status}
                role={backgroundIntakeNotice.status === "failed" ? "alert" : "status"}
                title={backgroundIntakeNotice.message}
              >{backgroundIntakeNotice.message}</span>
            )}
            {!backgroundIntakeNotice && Object.keys(tagSaveErrors).length === 0 && syncMessage && <span className="tag-sync-message" role="status" title={syncMessage}>{syncMessage}</span>}
            {!backgroundIntakeNotice && Object.keys(tagSaveErrors).length === 0 && catalogNoticeMessage && (
              catalogSyncNotice?.status === "pending" || catalogSyncNotice?.status === "blocked" ? (
                <button
                  type="button"
                  className="tag-sync-message"
                  data-sync-status={catalogSyncNotice.status}
                  title={`${catalogNoticeMessage} Click to see the waiting folders.`}
                  onClick={() => setLibrarySyncOpen(true)}
                >{catalogNoticeMessage}</button>
              ) : (
                <span
                  className="tag-sync-message"
                  data-sync-status={catalogSyncNotice?.status}
                  role="status"
                  title={catalogNoticeMessage}
                >{catalogNoticeMessage}</span>
              )
            )}
          </div>
        </div>
        <div className="topbar__actions">
          <button type="button" className="add-music-action" disabled={backgroundIntakeNotice?.status === "running"} onClick={() => setAddFolderOpen(true)}><FolderPlus aria-hidden="true" /><span>{backgroundIntakeNotice?.status === "running" ? "Adding music" : "Add music"}</span></button>
          <LaptopModeButton
            status={laptopModeStatus}
            busy={laptopModeBusy}
            error={laptopModeError}
            onToggle={() => void toggleLaptopMode()}
          />
          <button type="button" aria-label="Audio settings" title="Audio settings" onClick={() => openSettings("audio")}><AudioLines aria-hidden="true" /></button>
          <button type="button" aria-label="Assistant" title="Assistant: ask about your library" aria-pressed={assistantOpen} className={assistantOpen ? "is-active" : undefined} onClick={() => setAssistantOpen((open) => !open)}><BotMessageSquare aria-hidden="true" /></button>
          <button type="button" aria-label="Labs" disabled><FlaskConical aria-hidden="true" /></button>
          {!updater.state.version && <button type="button" aria-label="Check for updates" title="Check for updates" onClick={() => void updater.checkForUpdate(true)}><Download aria-hidden="true" /></button>}
          {updater.state.version && <button type="button" className="update-badge" onClick={updater.showPrompt}><Download aria-hidden="true" /> Update {updater.state.version}</button>}
          {activeNav !== "Playlists" && <button
            type="button"
            className="layout-toggle"
            data-mode={layoutPreferences.rightSidebar}
            aria-label={rightSidebarAction}
            title={`${rightSidebarAction}. Current mode: ${layoutPreferences.rightSidebar}.`}
            onClick={() => setLayoutPreferences((current) => ({
              ...current,
              rightSidebar: current.rightSidebar === "expanded" ? "collapsed" : "expanded",
            }))}
          >
            <RightSidebarIcon aria-hidden="true" />
          </button>}
          <button type="button" aria-label="Settings" title="Settings" onClick={() => openSettings("display")}><Settings aria-hidden="true" /></button>
        </div>
      </header>

      <main className="main-content">
        <div className="page-navigation">
          <button type="button" onClick={goBack} disabled={navigationHistory.length === 0}
            className="page-back" title="Return to the previous page and view">
            <ArrowLeft aria-hidden="true" />
            {navigationHistory.length ? `Back to ${navigationHistory[navigationHistory.length - 1]!.artist ?? navigationHistory[navigationHistory.length - 1]!.destination}` : "Back"}
          </button>
        </div>
        <div
          className="main-scroll"
          ref={mainScrollRef}
          onScroll={workspaceRestoration.rememberScroll}
          data-page-key={pageKey}
          data-text-size={activeDisplayPreferences.textSize}
          data-cover-size={activeDisplayPreferences.coverSize}
        >
          {snapshot ? (
            <ContentTransition type="page">
              {visitedArtists.map((artist) => (
                <RememberedPage key={artist} active={artistPageName === artist}>
                  <ArtistRoute artist={artist} onOpenArtist={openArtistAlbums}
                    onOpenAlbum={(album) => {
                      transitionContent(() => {
                        pendingExplorerAlbumIdRef.current = album.id;
                        setSelectedAlbumId(album.id);
                        setInspectorView("album");
                        setTagSelectionKind("album");
                        setArtistPageName(null);
                        setActiveNav("Albums");
                        setExplorerView("albums");
                        setExplorerFilters({ ...defaultExplorerFilters, artist: album.artist, sort: "yearDesc" });
                        setExplorerReloadToken((value) => value + 1);
                      }, "page");
                    }}
                    onPlay={playChartQueue} onSettings={() => openSettings("metadata")} />
                </RememberedPage>
              ))}
              <RememberedPage active={!artistPageName && activeNav === "Inbox"}>
                <Suspense fallback={<section className="inbox-load" aria-live="polite">Opening Inbox…</section>}>
                  <Inbox
                    onOpenMetadataSettings={() => openSettings("metadata")}
                    onCatalogChanged={refreshCatalogIfChanged}
                  />
                </Suspense>
              </RememberedPage>
              <RememberedPage active={!artistPageName && activeNav === "Observatory"}>
                <ObservatoryRoute
                  items={reviewItems}
                  selectedArtistKey={artistIntelligence?.artistKey ?? null}
                  filter={reviewFilter}
                  loadState={reviewLoadState}
                  errorMessage={reviewError}
                  hasMore={reviewCursor !== null}
                  loadingMore={reviewLoadingMore}
                  actionBusy={curationActionBusy === "export" || curationActionBusy === "undo" ? curationActionBusy : null}
                  message={curationMessage}
                  onFilterChange={setReviewFilter}
                  onSelect={(item) => openArtistInspector(item.artistKey)}
                  onLoadMore={() => void loadMoreReviewItems()}
                  onRefresh={() => setReviewReloadToken((value) => value + 1)}
                  onUndo={() => void undoCuration()}
                  onExport={() => void exportCuration()}
                />
              </RememberedPage>
              <RememberedPage active={!artistPageName && activeNav === "Charts"}>
                <ChartsRoute
                  onOpenArtistAlbums={openArtistAlbums}
                  onSelectionChange={(selection, options) => {
                    setChartSelection(selection);
                    if (selection && !options?.preserveInspector) {
                      setTagSelectionKind(selection.kind === "albums" ? "album" : "track");
                      setInspectorView(selection.kind === "albums" ? "album" : "track");
                    }
                  }}
                  onSelectTrack={(track, options) => {
                    if (!options?.preserveInspector) {
                      selectTrack(track);
                      return;
                    }
                    setSelectedTrack((current) => current?.trackKey === track.trackKey ? track : current);
                  }}
                  onPlayQueue={playChartQueue}
                />
              </RememberedPage>
              <RememberedPage active={!artistPageName && activeNav === "Playlists"}>
                <PlaylistsRoute
                  active={!artistPageName && activeNav === "Playlists"}
                  playlists={savedPlaylists}
                  selectedId={selectedPlaylistId}
                  listLoading={playlistsLoading}
                  listError={playlistsError}
                  onSelect={setSelectedPlaylistId}
                  onRefresh={() => setPlaylistsReloadToken((value) => value + 1)}
                  onPlay={startPlaylistQueue}
                  playbackError={playlistPlaybackError}
                />
              </RememberedPage>
              <RememberedPage active={!artistPageName && activeNav === "History"}>
                <HistoryRoute
                  page={historyPage}
                  loadState={historyLoadState}
                  errorMessage={historyError}
                  search={historySearch}
                  outcome={historyOutcome}
                  deviceId={historyDeviceId}
                  dateRange={historyDateRange}
                  isLoadingMore={historyLoadingMore}
                  isSavingThreshold={historySavingThreshold}
                  thresholdMessage={historyThresholdMessage}
                  onSearchChange={setHistorySearch}
                  onOutcomeChange={setHistoryOutcome}
                  onDeviceChange={setHistoryDeviceId}
                  onDateRangeChange={setHistoryDateRange}
                  onSaveThreshold={(value) => void savePlayedThreshold(value)}
                  onSelectTrack={selectTrack}
                  onPlayTrack={playHistoryTrack}
                  onOpenArtistAlbums={openArtistAlbums}
                  onLoadMore={() => void loadMoreHistory()}
                  onRefresh={() => setHistoryReloadToken((value) => value + 1)}
                />
              </RememberedPage>
              <RememberedPage active={!artistPageName && activeNav === "Genres"}>
                <GenresRoute
                  genres={genreAtlasGenres}
                  selectedGenre={selectedGenre}
                  detail={genreDetail}
                  search={genreSearch}
                  indexState={genreIndexState}
                  detailState={genreDetailState}
                  indexError={genreIndexError}
                  detailError={genreDetailError}
                  queueBusy={genreQueueBusy}
                  queueMessage={genreQueueMessage}
                  radioSession={genreRadioSession}
                  busyTrackKeys={inlineSavingKeys}
                  onSearchChange={setGenreSearch}
                  onSelectGenre={(genre) => transitionContent(() => setSelectedGenre(genre), "collection")}
                  onRetryIndex={() => setGenreIndexReloadToken((value) => value + 1)}
                  onRetryDetail={() => setGenreDetailReloadToken((value) => value + 1)}
                  onQueue={(mode) => void startGenreQueue(mode)}
                  onOpenTracks={exploreGenreInLibrary}
                  onOpenArtist={(artist) => {
                    exploreArtistInLibrary(artist);
                    openArtistInspector(artist);
                  }}
                  onSelectTrack={selectTrack}
                  onPlayTrack={(track) => playTrack(track, genreDetail?.highlights ?? [track])}
                  onRatingChange={(track, rating) => void saveInlineTagChange(track, { ...tagValuesForTrack(track), rating })}
                  onLoveChange={(track, loveState) => void saveInlineTagChange(track, { ...tagValuesForTrack(track), loveState })}
                  onCheckBySound={() => void runSoundCheck()}
                  soundCheckBusy={soundCheckBusy}
                  soundCheckMessage={soundCheckMessage}
                />
              </RememberedPage>
              <RememberedPage active={!artistPageName && activeNav === "Publishers"}>
                <PublishersRoute
                  overview={publisherOverview}
                  detail={publisherDetail}
                  loadState={publisherLoadState}
                  detailState={publisherDetailState}
                  errorMessage={publisherError}
                  detailError={publisherDetailError}
                  selectedAlbumId={selectedPublisherAlbum?.id ?? null}
                  queueBusy={publisherQueueBusy}
                  queueMessage={publisherQueueMessage}
                  onSelectPublisher={selectPublisher}
                  onSelectAlbum={openPublisherAlbum}
                  onExplore={explorePublisher}
                  onPlayPublisher={(publisher) => void playPublisher(publisher)}
                  onRetry={() => setPublisherReloadToken((value) => value + 1)}
                  onRetryDetail={() => publisherDetail && selectPublisher(publisherDetail.publisher)}
                />
              </RememberedPage>
              <RememberedPage active={!artistPageName && activeNav === "Years"}>
                <YearsRoute
                  overview={yearOverview}
                  detail={yearDetail}
                  loadState={yearLoadState}
                  detailState={yearDetailState}
                  errorMessage={yearError}
                  detailError={yearDetailError}
                  selectedAlbumId={selectedYearAlbum?.id ?? null}
                  queueBusy={yearQueueBusy}
                  queueMessage={yearQueueMessage}
                  onSelect={selectYear}
                  onSelectAlbum={openYearAlbum}
                  onExplore={exploreYear}
                  onPlayYear={(selection) => void playYear(selection)}
                  onPlayAlbum={(album) => void playYearAlbum(album)}
                  onRetry={() => setYearReloadToken((value) => value + 1)}
                  onRetryDetail={() => yearDetail && selectYear(yearDetail.selection)}
                />
              </RememberedPage>
              <RememberedPage active={!artistPageName && activeNav === "Ratings"}>
                <RatingsRoute
                  tonight={{ onPlay: playTonightAlbum, onOpen: goToRatingAlbum, onSettings: () => openSettings("connections"), playbackBusy: ratingsQueueBusy }}
                  hiddenFavorites={{ onSaved: () => setPlaylistsReloadToken(t => t + 1), onOpen: track => selectTrack(journeyPlaybackTracks([track])[0]), onPlay: async track => { if (!await startPlaylistQueue(journeyPlaybackTracks([track]), 0)) throw new Error("Could not start this track. Check playback and try again."); } }}
                  ratingMissions={{ onSaved: () => setPlaylistsReloadToken(t => t + 1), onOpen: track => selectTrack(journeyPlaybackTracks([track])[0]), onPlay: async tracks => { if (!await startPlaylistQueue(journeyPlaybackTracks(tracks), 0)) throw new Error("Could not start this mission. Check playback and try again."); } }}
                  overview={ratingsOverview}
                  page={ratingsPage}
                  selectedAlbum={selectedRatingAlbum}
                  albumTracks={ratingAlbumTracks}
                  loadState={ratingsLoadState}
                  pageState={ratingsPageState}
                  errorMessage={ratingsError}
                  pageError={ratingsPageError}
                  queueBusy={ratingsQueueBusy}
                  refreshing={ratingsRefreshing}
                  queueMessage={ratingsQueueMessage}
                  busyTrackKeys={inlineSavingKeys}
                  remainingTracks={ratingsRemainingTracks}
                  onCompletionChange={(value) => transitionContent(() => setRatingsCompletion(value), "collection")}
                  onRemainingTracksChange={(value) => transitionContent(() => setRatingsRemainingTracks(value), "collection")}
                  onSelectAlbum={openRatingAlbum}
                  onGoToAlbum={goToRatingAlbum}
                  onSelectTrack={selectTrack}
                  onPlayTrack={(track) => playTrack(track, ratingAlbumTracks)}
                  onRatingChange={(track, rating) => void saveInlineTagChange(track, { ...tagValuesForTrack(track), rating })}
                  onLoveChange={(track, loveState) => void saveInlineTagChange(track, { ...tagValuesForTrack(track), loveState })}
                  onPlayCollection={(mode, rating) => void playRatingCollection(mode, rating)}
                  onExploreCollection={exploreRatingCollection}
                  onPlayUnrated={(album) => void playRatingAlbumUnrated(album)}
                  onRefresh={() => {
                    if (ratingsRefreshing) return;
                    setRatingsRefreshing(true);
                    setRatingsReloadToken((value) => value + 1);
                  }}
                  onRetry={() => setRatingsReloadToken((value) => value + 1)}
                  onRetryPage={() => setRatingsReloadToken((value) => value + 1)}
                />
              </RememberedPage>
              <ReactActivity mode={showExplorerCount ? "visible" : "hidden"}>
                {activeNav === "Universe" ? <>
                  <Universe period={universePeriod} onPeriodChange={setUniversePeriod}
                    catalogRevision={explorerReloadToken} historyRevision={historyReloadToken}
                    playback={playback.state} playbackBusy={playback.isWorking}
                    onResume={() => void playback.toggle()} onSelectArtist={focusArtist}
                    onOpenAlbum={openAlbum} onPlayTrack={playTrack}
                  />
                  <section className="stats" aria-label="Library overview">
                    {stats.map(({ label, value, detail, icon: Icon, tone }) => (
                      <article className={`stat stat--${tone}`} key={label}>
                        <div className="stat__icon"><Icon aria-hidden="true" /></div>
                        <div><span>{label}</span><strong>{formatCount(value ?? 0)}</strong><small>{detail}</small></div>
                        <Activity className="stat__spark" aria-hidden="true" />
                      </article>
                    ))}
                    <article className="source-card">
                      <Gauge aria-hidden="true" />
                      <div><span>Source</span><strong>{snapshot.sourceState === "connected" ? "Live" : "Preview"}</strong><small>{snapshot.sourceLabel}</small></div>
                      {snapshot.sourceState === "connected" && <BadgeCheck aria-label="Connected read-only" />}
                    </article>
                  </section>
                  {universeHistoryPage && <UniverseListeningMemory page={universeHistoryPage} onOpenHistory={() => navigate("History")} />}
                </> : null}

                {(["Universe", "Songs", "Albums", "Artists", "Tags"] as const).map((destination) => (
                  <RememberedPage key={destination} active={showExplorerCount && activeNav === destination}>
                    <LibraryRoute
                      view={explorerView}
                      filters={explorerFilters}
                      tracks={explorerTracks}
                      albums={explorerAlbums}
                      artists={explorerArtists}
                      currentTrackKey={playback.state.currentTrack?.trackKey ?? null}
                      playbackActive={playback.state.status === "playing"}
                      selectedAlbumId={selectedAlbumId}
                      selectedArtistId={selectedArtistId}
                      albumTracks={albumTracks}
                      albumTracksTruncated={albumTracksTruncated}
                      trackChartRanks={catalogChartRanks.tracks}
                      albumChartRanks={catalogChartRanks.albums}
                      loadState={explorerLoadState}
                      errorMessage={explorerError}
                      albumDetailState={albumDetailState}
                      pageInfo={{ loaded: explorerLoaded, hasMore: explorerCursor !== null, isLoadingMore }}
                      busyTrackKeys={inlineSavingKeys}
                      onViewChange={changeExplorerView}
                      savedViewControl={<SaveViewControl view={explorerView} filters={explorerFilters} views={savedViews} onChanged={refreshSavedViews} />}
                      onCreatePlaylist={(selection, smart) => setPlaylistDraft({ kind: smart ? "smart" : "static", selection, view: explorerView, filters: { ...explorerFilters } })}
                      onFiltersChange={(filters) => {
                        setExplorerSelection(null);
                        setExplorerFilters(filters);
                      }}
                      onSelectTrack={selectTrack}
                      onActivateTrack={(track) => playTrack(track, albumTracks.some((candidate) => candidate.id === track.id) ? albumTracks : explorerTracks)}
                      onSelectAlbum={selectAlbum}
                      onSelectArtist={(artist) => { if (artist) openArtistAlbums(artist.id); else setSelectedArtistId(null); }}
                      onOpenArtistAlbums={openArtistAlbums}
                      onLoadMore={() => void loadMoreExplorerResults()}
                      onRetry={() => {
                        if (selectedAlbumId && albumDetailState === "error") {
                          const album = explorerAlbums.find((candidate) => candidate.id === selectedAlbumId);
                          if (album) selectAlbum(album);
                        } else {
                          setExplorerReloadToken((value) => value + 1);
                        }
                      }}
                      onClearFilters={() => {
                        setExplorerSelection(null);
                        setExplorerFilters({ ...defaultExplorerFilters, sort: defaultExplorerSort[explorerView] });
                      }}
                      onRatingChange={(track, rating) => void saveInlineTagChange(track, { ...tagValuesForTrack(track), rating })}
                      onLoveChange={(track, loveState) => void saveInlineTagChange(track, { ...tagValuesForTrack(track), loveState })}
                      onDeleteTracks={deleteExplorerAlbumTracks}
                      onRequestMoveToInbox={(album) => setAlbumMoveRequest((current) => current ?? { album, mode: "inbox" })}
                      onRequestAutoTag={setAutoTagAlbum}
                      onRequestRename={(album) => void renameAlbumToMatchTags(album)}
                      onRequestRemoveAlbum={(album) => requestAlbumRemoval([album])}
                      onRequestRemoveAlbums={requestAlbumRemoval}
                      onRequestRenameAlbums={(albums) => void renameAlbumsToMatchTags(albums)}
                      albumMoveBusy={albumOperationBusy || renamingAlbumId !== null}
                      onSelectionChange={(selection) => {
                        setExplorerSelection(selection);
                        setTagSelectionKind(selection.kind === "albums" ? "album" : "track");
                      }}
                    />
                  </RememberedPage>
                ))}
              </ReactActivity>
            </ContentTransition>
          ) : loadError ? (
            <section className="load-state load-state--error" role="alert">
              <Disc3 aria-hidden="true" /><p className="eyebrow">Library unavailable</p><h1>Aurora kept your database untouched.</h1><p>{loadError}</p>
              <button type="button" className="button button--primary" onClick={() => { setLoadError(null); setReloadToken((value) => value + 1); }}><RefreshCw aria-hidden="true" /> Try again</button>
            </section>
          ) : (
            <section className="load-state" aria-live="polite"><div className="loading-orbit"><Disc3 aria-hidden="true" /></div><p>Opening your music universe read-only…</p></section>
          )}
        </div>
      </main>

      {!artistPageName && activeNav !== "Inbox" && activeNav !== "Playlists" && layoutPreferences.rightSidebar === "expanded" && <aside
        className="inspector"
        data-text-size={activeDisplayPreferences.textSize}
        data-cover-size={activeDisplayPreferences.coverSize}
      >
        <div className="inspector-tabs" role="tablist" aria-label="Library details">
          <button type="button" role="tab" aria-selected={inspectorView === "track"} disabled={!inspectorTrack} onClick={() => setInspectorView("track")}>Track</button>
          <button type="button" role="tab" aria-selected={inspectorView === "album"} disabled={!inspectorAlbumAvailable} onClick={() => setInspectorView("album")}>Album</button>
          <button
            type="button"
            role="tab"
            aria-selected={inspectorView === "artist"}
            disabled={!inspectorArtistCandidate}
            onClick={() => {
              const albumId = explorerAlbumInspectorContext?.album.id;
              if (albumId) {
                const requestId = ++artistRequestRef.current;
                void loadAlbumArtistIdentity(albumId).then((reference) => {
                  if (artistRequestRef.current === requestId) openArtistInspector(reference);
                }).catch((error: unknown) => {
                  if (artistRequestRef.current === requestId) setArtistWorldError(error instanceof Error ? error.message : String(error));
                });
                return;
              }
              const artistName = explorerAlbumInspectorContext?.artistName
                ?? (selectedInspectorTrack ? displayTrackArtistId(selectedInspectorTrack) ?? displayTrackArtist(selectedInspectorTrack) : null)
                ?? inspectorArtistName;
              if (artistName) openArtistInspector(artistName);
            }}
          >Artist</button>
          <button type="button" role="tab" aria-selected={inspectorView === "tags"} disabled={!tagEditorTarget} onClick={() => setInspectorView("tags")}>Tags</button>
        </div>
        {inspectorView === "tags" && tagEditorTarget ? (
          <div className="inspector-scroll inspector-scroll--tag-editor">
            <TagEditor
              key={tagEditorKey}
              target={tagEditorTarget}
              onTracksChange={applyTrackChanges}
              onCatalogSync={refreshTagEditorCatalogViews} onAlbumRenamed={refreshAfterAlbumRename}
            />
          </div>
        ) : activeNav === "Charts" && chartSelection && ((chartSelection.kind === "singles" && inspectorView === "track" && !playback.state.currentTrack) || (chartSelection.kind === "albums" && inspectorView === "album")) ? (
          <div className="inspector-scroll">
            <ChartInspector
              selection={chartSelection}
              track={chartSelection.kind === "singles" && selectedTrack?.id === chartSelection.entry.matchedTrackId ? selectedTrack : null}
              busy={chartPlaybackBusy || Boolean(selectedTrack && inlineSavingKeys.has(selectedTrack.trackKey))}
              onPlay={() => void playChartSelection()}
              onOpenLibrary={openChartSelectionInLibrary}
              onOpenAlbum={openTrackAlbum}
              onOpenArtistAlbums={openArtistAlbums}
              onRatingChange={(track, rating) => void saveInlineTagChange(track, { ...tagValuesForTrack(track), rating })}
              onLoveChange={(track, loveState) => void saveInlineTagChange(track, { ...tagValuesForTrack(track), loveState })}
            />
          </div>
        ) : inspectorView === "album" && explorerAlbumInspectorContext ? (
          <div className="inspector-scroll">
            <YearAlbumInspector
              album={explorerAlbumInspectorContext.album}
              busy={albumDetailState === "loading"}
              onPlay={(album) => void playExplorerAlbum(album)}
              onOpenArtistAlbums={openArtistAlbums}
              chartRanks={catalogChartRanks.albums[explorerAlbumInspectorContext.album.id]}
              ratingDigits={2}
            />
            {albumSonicPanel(explorerAlbumInspectorContext.album.id)}
            <RemoveAlbumButton disabled={albumOperationBusy} albumCount={inspectorRemovalAlbums.length} onRequest={() => requestAlbumRemoval(inspectorRemovalAlbums)} />
          </div>
        ) : inspectorView === "album" && activeNav === "Publishers" && selectedPublisherAlbum ? (
          <div className="inspector-scroll">
            <ContentTransition type="collection"><PublisherAlbumInspector album={selectedPublisherAlbum} busy={publisherAlbumBusy} onPlay={(album) => void playPublisherAlbum(album)} onOpenArtistAlbums={openArtistAlbums} /></ContentTransition>
            {albumSonicPanel(selectedPublisherAlbum.id)}
          </div>
        ) : inspectorView === "album" && activeNav === "Ratings" && selectedRatingAlbum ? (
          <div className="inspector-scroll">
            <ContentTransition type="collection"><RatingAlbumInspector album={selectedRatingAlbum} busy={ratingsQueueBusy} onPlay={(album) => void playRatingAlbumUnrated(album)} onOpenArtistAlbums={openArtistAlbums} /></ContentTransition>
            {albumSonicPanel(selectedRatingAlbum.id)}
          </div>
        ) : inspectorView === "album" && activeNav === "Years" && selectedYearAlbum ? (
          <div className="inspector-scroll">
            <ContentTransition type="collection"><YearAlbumInspector album={selectedYearAlbum} busy={yearAlbumBusy} onPlay={(album) => void playYearAlbum(album)} onOpenArtistAlbums={openArtistAlbums} chartRanks={catalogChartRanks.albums[selectedYearAlbum.id]} /></ContentTransition>
            {albumSonicPanel(selectedYearAlbum.id)}
          </div>
        ) : inspectorView === "artist" && inspectorArtistName ? (
          <div className="inspector-scroll">
            <ContentTransition type="artist-detail">
              <ArtistInspector
                key={inspectorArtistName}
                artistName={inspectorArtistName}
                catalogDetail={artistDetail}
                intelligence={artistIntelligence}
                state={artistWorldState}
                errorMessage={artistWorldError}
                curationError={curationError}
                actionBusy={curationActionBusy}
                onRetry={() => openArtistInspector(inspectorArtistName)}
                onExploreLibrary={() => exploreArtistInLibrary(inspectorArtistName)}
                onArtistDecision={(request) => void applyArtistDecision(request)}
                onReleaseDecision={(request) => void applyReleaseDecision(request)}
              />
            </ContentTransition>
          </div>
        ) : inspectorTrack ? (
          <div className="inspector-scroll">
            <Artwork track={inspectorTrack} size="large" />
            <div className="track-hero-copy">
              <div><h2>{inspectorTrack.title}</h2><p><ArtistSmartLink artist={displayTrackArtist(inspectorTrack)} artistId={displayTrackArtistId(inspectorTrack)} onOpen={openArtistAlbums} /></p>{inspectorTrack.albumId ? <button type="button" className="track-album-link" onClick={() => openTrackAlbum(inspectorTrack)} title={`Open ${inspectorTrack.album} in Albums`}>{inspectorTrack.album}</button> : <span>{inspectorTrack.album}</span>}</div>
              <button type="button" className="inspector-play" onClick={() => playTrack(inspectorTrack)}><Play aria-hidden="true" /> Play</button>
            </div>
            <dl className="metadata-list">
              {catalogChartRanks.tracks[inspectorTrack.id]?.length ? <div><dt>Charts</dt><dd><CatalogChartRanks kind="track" ranks={catalogChartRanks.tracks[inspectorTrack.id]} /></dd></div> : null}
              <div className="track-album-metadata"><dt>Album</dt><dd>{inspectorTrack.albumId ? <button type="button" className="track-album-link" onClick={() => openTrackAlbum(inspectorTrack)} title={`Open ${inspectorTrack.album} in Albums`}>{inspectorAlbumLabel}</button> : <span>{inspectorAlbumLabel}</span>}</dd></div>
              <div className="publisher-metadata"><dt>Publisher</dt><dd>{inspectorTrack.publisher ?? "Unknown"}</dd></div>
              <div><dt>Genre</dt><dd>{inspectorTrack.genre ?? "Unknown"}</dd></div>
              <div><dt>Last.fm listeners</dt><dd>{inspectorTrackPopularity?.listeners == null ? "—" : formatCount(inspectorTrackPopularity.listeners)}</dd></div>
              <div><dt>Last.fm plays</dt><dd>{inspectorTrackPopularity?.playCount == null ? "—" : formatCount(inspectorTrackPopularity.playCount)}</dd></div>
              <div><dt>Duration</dt><dd>{formatDuration(inspectorTrack.durationSeconds)}</dd></div>
              <div><dt>Your registered plays</dt><dd>{trackHistory?.trackKey === inspectorTrack.trackKey ? formatCount(trackHistory.value.plays) : "—"}</dd></div>
              <div><dt>Your listening time</dt><dd>{trackHistory?.trackKey === inspectorTrack.trackKey ? formatDuration(Math.round(trackHistory.value.listenedSeconds)) : "—"}</dd></div>
              <div><dt>Last listened</dt><dd>{trackHistory?.trackKey === inspectorTrack.trackKey ? historyDateLabel(trackHistory.value.lastListenedAtMs) : "—"}</dd></div>
            </dl>
            <TrackChartInfo artist={displayTrackArtist(inspectorTrack)} title={inspectorTrack.title} />
            <SonicPanel key={inspectorTrack.trackKey} track={inspectorTrack} onAtlas={setAtlasSeed} onWorlds={setWorldSeed} onTasting={track => { endGenreQueue(); sonicRadio.stop(); setTastingSeed(track); }} radioBusy={sonicRadio.busy} radioMessage={sonicRadio.message} radioActive={Boolean(sonicRadio.session)} onStopRadio={sonicRadio.stop} onPlay={playTrack} onRadio={(track, rating, genre) => { endGenreQueue(); void sonicRadio.start(track, rating, genre); }} />
            <SonicJourneyPanel journey={sonicJourney} currentTrack={{ trackKey: inspectorTrack.trackKey, title: inspectorTrack.title, artist: displayTrackArtist(inspectorTrack) }} onPlay={async tracks => { if (!await startPlaylistQueue(journeyPlaybackTracks(tracks), 0)) throw new Error("Could not start the journey. Check the playback error and try again."); }} />
            <div className="readonly-note"><BadgeCheck aria-hidden="true" /><span><strong>Verified file writes</strong>Use the Tags tab to edit your library selection without leaving Aurora.</span></div>
          </div>
        ) : <EmptyInspector />}
      </aside>}

      {autoTagAlbum ? (
        <Suspense fallback={<div className="modal-backdrop"><div className="settings-loading" role="status">Opening the auto-tagger…</div></div>}>
          <LibraryAutoTagDialog
            albumId={autoTagAlbum.id}
            albumTitle={autoTagAlbum.title}
            onOpenSettings={() => openSettings("metadata")}
            onClose={() => setAutoTagAlbum(null)}
            onApplied={async (message, result) => {
              setAutoTagAlbum(null);
              setSyncMessage(message);
              try {
                await handleCatalogSync(result.catalogSync);
                // A renamed folder moves every track key, so the catalog views reload from it.
                if (result.rename) await refreshCatalogIfChanged();
              } catch (error) {
                setSyncMessage(`${message} Catalog refresh needs a retry: ${error instanceof Error ? error.message : String(error)}`);
              }
            }}
          />
        </Suspense>
      ) : null}
      {albumMoveRequest ? <AlbumMoveOperation request={albumMoveRequest} onDismiss={() => setAlbumMoveRequest(null)} onRemoved={handleAlbumRemoved} /> : null}
      {albumBatchRemoval ? <AlbumBatchRemoval request={albumBatchRemoval} onDismiss={() => setAlbumBatchRemoval(null)} onAlbumRemoved={dropRemovedAlbumFromView} onFinished={handleAlbumBatchFinished} /> : null}

      {queueOpen && (
        <QueuePanel
          playback={playback.state}
          onClose={() => setQueueOpen(false)}
          onSave={()=>setPlaylistSelection({tracks:[...playback.state.queue],label:`Current queue · ${playback.state.queue.length} songs`})}
          onPlay={(trackId) => void playback.play(playback.state.queue, trackId)}
          onMove={(from, to) => void playback.move(from, to)}
          onRemove={(index) => void playback.remove(index)}
          onClear={() => {
            endGenreQueue();
            void playback.clear();
          }}
        />
      )}

      <PlayerBar
        playback={playback.state}
        isWorking={playback.isWorking}
        tagBusy={playback.state.currentTrack
          ? inlineSavingKeys.has(playback.state.currentTrack.trackKey)
          : false}
        error={musicLibraryPlaybackError ?? playback.error}
        queueOpen={queueOpen}
        onDismissError={() => {
          if (musicLibraryPlaybackError) setMusicLibraryPlaybackError(null);
          else playback.dismissError();
        }}
        onToggle={() => void playback.toggle()}
        onPrevious={() => void playback.previous()}
        onNext={() => void playback.next()}
        onSeek={(position) => playback.seek(position)}
        onVolume={(volume) => playback.setVolume(volume)}
        onShuffle={(enabled) => void playback.setShuffle(enabled)}
        onRepeat={(mode) => void playback.setRepeatMode(mode)}
        onRatingChange={(track, rating) => void saveInlineTagChange(track, {
          ...tagValuesForTrack(track),
          rating,
        })}
        onLoveChange={(track, loveState) => void saveInlineTagChange(track, {
          ...tagValuesForTrack(track),
          loveState,
        })}
        onOpenArtistAlbums={openArtistAlbums}
        onOpenAudioSettings={() => openSettings("audio")}
        onToggleQueue={() => setQueueOpen((open) => !open)}
      />

      {atlasSeed && <SonicAtlas key={atlasSeed.trackKey} initialSeed={atlasSeed} playing={playback.state.status === "playing"} onPause={() => { if (playback.state.status === "playing") void playback.toggle(); }} onClose={() => setAtlasSeed(null)} onOpenAlbum={track => openTrackAlbum(journeyPlaybackTracks([track])[0])} onSaved={() => setPlaylistsReloadToken(t => t + 1)} onPlay={async tracks => { endGenreQueue(); sonicRadio.stop(); if (!await startPlaylistQueue(journeyPlaybackTracks(tracks), 0)) throw new Error("Could not play the region. Check playback and try again."); }} />}
      {tastingSeed && <BlindTasting seed={tastingSeed} playback={playback.state} onSnapshot={playback.applySnapshot} onPause={() => void playback.toggle()} onSeek={seconds => void playback.seek(seconds)} onAlbum={async tracks => { if (!await startPlaylistQueue(tracks, 0)) throw new Error("Album playback failed"); }} onClose={() => setTastingSeed(null)} />}
      {worldSeed && <SonicWorldsPanel key={worldSeed.trackKey} track={worldSeed} onClose={() => setWorldSeed(null)} playing={playback.state.status === "playing"} playbackError={playback.error} onPause={() => { if (playback.state.status === "playing") void playback.toggle(); }} onPlay={(track, queue) => { endGenreQueue(); sonicRadio.stop(); void playback.play(queue, track.id); }} />}
      {addFolderOpen && (
        <Suspense fallback={<div className="modal-backdrop"><div className="settings-loading" role="status">Opening album intake…</div></div>}>
          <AddFolderDialog
            onClose={() => setAddFolderOpen(false)}
            onCatalogChanged={refreshCatalogIfChanged}
            onApplyInBackground={startBackgroundIntake}
          />
        </Suspense>
      )}
      {assistantOpen && (
        <Suspense fallback={null}>
          <LazyAssistantPanel
            context={`View: ${activeNav}${artistPageName ? ` (artist page: ${artistPageName})` : ""}. Search box: ${topbarSearchValue ? `"${topbarSearchValue}"` : "empty"}.`}
            onClose={() => setAssistantOpen(false)}
            onOpenSettings={() => openSettings("connections")}
            onUseQuery={(query) => {
              const view = activeNav === "Songs" ? "tracks" : activeNav === "Artists" ? "artists" : "albums";
              openSavedExplorerView(view, { ...defaultExplorerFilters, sort: defaultExplorerSort[view], query });
            }}
            reviewCount={proposalsWaiting}
            onReviewChanges={() => setProposalsOpen(true)}
          />
        </Suspense>
      )}
      {updater.state.isPromptOpen && <UpdateDialog version={updater.state.version} phase={updater.state.phase} progress={updater.state.progress} message={updater.state.message} onInstall={() => void updater.install()} onDismiss={updater.dismiss} />}
      {settingsOpen && shortcutStatus && audioStatus && (
        <SettingsDialog
          shortcutStatus={shortcutStatus}
          audioStatus={audioStatus}
          shortcutSaving={shortcutSaving}
          audioSaving={audioSaving}
          shortcutError={shortcutError}
          audioError={audioError}
          displayPreferences={displayPreferences}
          activeDisplayView={activeDisplayView}
          initialTab={settingsInitialTab}
          onSaveDisplay={setDisplayPreferences}
          onSaveShortcuts={(request) => void saveGlobalShortcuts(request)}
          onSaveAudio={(request) => void saveAudioSettings(request)}
          onClose={() => setSettingsOpen(false)}
        />
      )}
      {settingsOpen && (!shortcutStatus || !audioStatus) && (
        <div className="modal-backdrop" role="presentation" onMouseDown={(event) => {
          if (event.target === event.currentTarget) setSettingsOpen(false);
        }}>
          <div className="settings-loading" role="status">
            <span>{shortcutError ?? audioError ?? "Loading settings…"}</span>
            {(shortcutError || audioError) && <button type="button" aria-label="Close settings" onClick={() => setSettingsOpen(false)}><X aria-hidden="true" /></button>}
          </div>
        </div>
      )}
    </div>
    </MediaContextMenuProvider>
    </PlaylistAuthoringContext>
    </ShortcutRatingSaveContext>
  );
}

export default function AuroraApp() {
  return <AppStoreProvider><App /></AppStoreProvider>;
}
