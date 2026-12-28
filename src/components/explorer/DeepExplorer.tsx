import { useAlbumCoverUrl } from "../../albumArtwork";
import {
  Album,
  AlertTriangle,
  AudioLines,
  ChevronDown,
  ChevronRight,
  ChevronUp,
  CircleHelp,
  Columns3Cog,
  Disc3,
  Gauge,
  FolderOutput,
  FolderPen,
  Heart,
  LoaderCircle,
  Music2,
  RefreshCw,
  SlidersHorizontal,
  Star,
  Tags,
  Trash2,
  UsersRound,
  X,
} from "lucide-react";
import {
  type CSSProperties,
  type KeyboardEvent,
  type MouseEvent,
  type PointerEvent as ReactPointerEvent,
  type ReactNode,
  Fragment,
  useCallback,
  useContext,
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { createPortal } from "react-dom";
import { albumRankPool, displayTrackArtist, formatCount, formatDuration, officialSingleLabel, type AlbumNamingCheck, type AlbumRankPool, type Artist, type CatalogGroupHeading, type Track, type YearBasis } from "../../library";
import { Artwork } from "../Artwork";
import { ArtistSmartLink } from "../ArtistSmartLink";
import { ArtistPortrait } from "../ArtistPortrait";
import { InlineLoveControl, InlineRatingControl } from "../InlineTagControls";
import type { CatalogChartRank } from "../../charts";
import { CatalogChartRanks } from "../charts/CatalogChartRanks";
import { CountryFlag } from "../CountryFlag";
import { applyWindowsSelection, type SelectionModifiers } from "./windowsSelection";
import { ContentTransition } from "../ContentTransition";
import "./DeepExplorer.css";
import { AddToPlaylistButton, PlaylistRow } from "../playlists/PlaylistAuthoring";
import { PlaylistAuthoringContext } from "../playlists/playlistAuthoringContext";
import { nextRandomSortSeed } from "../../randomSort";
import {
  clampTrackColumnWidth,
  defaultTrackColumnLayout,
  loadTrackColumnLayout,
  moveTrackColumn,
  saveTrackColumnLayout,
  setTrackColumnWidth,
  toggleTrackColumn,
  trackColumnDefinition,
  visibleTrackColumns,
  type TrackColumnId,
  type TrackColumnLayout,
} from "./trackColumns";

export type ExplorerView = "tracks" | "albums" | "artists";
export type ExplorerRatingFilter = "all" | "unrated" | 0.5 | 1 | 1.5 | 2 | 2.5 | 3 | 3.5 | 4 | 4.5 | 5;
export type ExplorerLoveFilter = "all" | Track["loveState"];
export type ExplorerSort =
  | "random"
  | "newest"
  | "oldest"
  | "titleAsc"
  | "titleDesc"
  | "artistAsc"
  | "artistDesc"
  | "albumAsc"
  | "albumDesc"
  | "yearAsc"
  | "yearDesc"
  | "releaseYearAsc"
  | "releaseYearDesc"
  | "ratingAsc"
  | "ratingDesc"
  | "genreAsc"
  | "genreDesc"
  | "publisherAsc"
  | "publisherDesc"
  | "durationAsc"
  | "durationDesc"
  | "playsAsc"
  | "playsDesc"
  | "loveAsc"
  | "loveDesc"
  | "trackCountAsc"
  | "trackCountDesc";
export type ExplorerLoadState = "loading" | "ready" | "error";

export interface ExplorerFilters {
  query: string;
  rating: ExplorerRatingFilter;
  love: ExplorerLoveFilter;
  yearFrom: number | null;
  yearTo: number | null;
  yearBasis: YearBasis;
  yearMissing: boolean;
  genre: string | null;
  artist: string | null;
  sort: ExplorerSort;
  randomSeed?: number;
}

export interface ExplorerAlbum {
  /** The `group:` heading the album is under. */
  catalogGroup?: CatalogGroupHeading;
  id: string;
  title: string;
  artist: string;
  originalYear?: number | null;
  releaseYear: number | null;
  publisher?: string | null;
  originCountryCode?: string | null;
  originCountryName?: string | null;
  rating: number | null;
  totalTracks: number;
  durationSeconds: number | null;
  genre: string | null;
  lovedTracks: number;
  ratedTracks: number;
  albumScore: number | null;
  /** Place by Album Score among the original year's fully rated albums in the same genre pool. */
  yearRank?: number | null;
  /** Place by Album Score among the artist's fully rated albums, shown on the cover once at least one track is rated. */
  artistRank?: number | null;
  naming?: AlbumNamingCheck;
}

export interface ExplorerPageInfo {
  loaded: number;
  hasMore: boolean;
  isLoadingMore: boolean;
}

export type ExplorerSelection =
  | { kind: "tracks"; tracks: readonly Track[] }
  | { kind: "albums"; albums: readonly ExplorerAlbum[] };

export interface DeepExplorerProps {
  view: ExplorerView;
  filters: ExplorerFilters;
  tracks: readonly Track[];
  albums: readonly ExplorerAlbum[];
  artists: readonly Artist[];
  selectedTrackId: string | null;
  currentTrackKey?: string | null;
  playbackActive?: boolean;
  selectedAlbumId: string | null;
  selectedArtistId: string | null;
  albumTracks: readonly Track[];
  trackChartRanks?: Readonly<Record<string, readonly CatalogChartRank[]>>;
  albumChartRanks?: Readonly<Record<string, readonly CatalogChartRank[]>>;
  albumTracksTruncated?: boolean;
  loadState: ExplorerLoadState;
  errorMessage?: string | null;
  albumDetailState?: ExplorerLoadState;
  pageInfo: ExplorerPageInfo;
  busyTrackKeys?: ReadonlySet<string>;
  onViewChange: (view: ExplorerView) => void;
  onFiltersChange: (filters: ExplorerFilters) => void;
  onSelectTrack: (track: Track) => void;
  onActivateTrack?: (track: Track) => void;
  onSelectAlbum: (album: ExplorerAlbum | null) => void;
  onSelectArtist: (artist: Artist | null) => void;
  onOpenArtistAlbums: (artist: string) => void;
  onLoadMore?: () => void;
  onRetry?: () => void;
  onClearFilters?: () => void;
  onRatingChange?: (track: Track, rating: number) => void;
  onLoveChange?: (track: Track, loveState: Track["loveState"]) => void;
  onDeleteTracks?: (tracks: readonly Track[]) => Promise<void>;
  onRequestMoveToInbox?: (album: ExplorerAlbum) => void;
  onRequestAutoTag?: (album: ExplorerAlbum) => void;
  onRequestRename?: (album: ExplorerAlbum) => void;
  onRequestRemoveAlbum?: (album: ExplorerAlbum) => void;
  /** Removes every selected album; offered in the Albums view toolbar. */
  onRequestRemoveAlbums?: (albums: readonly ExplorerAlbum[]) => void;
  /** Renames the selected albums that show the rename icon; offered in the Albums view toolbar. */
  onRequestRenameAlbums?: (albums: readonly ExplorerAlbum[]) => void;
  albumMoveBusy?: boolean;
  onSelectionChange?: (selection: ExplorerSelection) => void;
  onCreatePlaylist?: (selection: ExplorerSelection, smart: boolean) => void;
  savedViewControl?: ReactNode;
}

const EMPTY_BUSY_TRACK_KEYS: ReadonlySet<string> = new Set();

const viewTabs: ReadonlyArray<{ id: ExplorerView; label: string; icon: typeof Music2 }> = [
  { id: "tracks", label: "Tracks", icon: Music2 },
  { id: "albums", label: "Albums", icon: Album },
  { id: "artists", label: "Artists", icon: UsersRound },
];

type ExplorerSortCriterion = "added" | "title" | "artist" | "album" | "year" | "releaseYear" | "genre" | "publisher" | "duration" | "plays" | "rating" | "love" | "trackCount" | "random";

interface ExplorerSortOption {
  value: ExplorerSortCriterion;
  primary: ExplorerSort;
  primaryLabel: string;
  reverse: ExplorerSort;
  reverseLabel: string;
}

const sortOptions: Record<ExplorerView, readonly ExplorerSortOption[]> = {
  tracks: [
    { value: "added", primary: "newest", primaryLabel: "Added · newest", reverse: "oldest", reverseLabel: "Added · oldest" },
    { value: "title", primary: "titleAsc", primaryLabel: "Title · A–Z", reverse: "titleDesc", reverseLabel: "Title · Z–A" },
    { value: "artist", primary: "artistAsc", primaryLabel: "Artist · A–Z", reverse: "artistDesc", reverseLabel: "Artist · Z–A" },
    { value: "album", primary: "albumAsc", primaryLabel: "Album · A–Z", reverse: "albumDesc", reverseLabel: "Album · Z–A" },
    { value: "year", primary: "yearDesc", primaryLabel: "Year · newest", reverse: "yearAsc", reverseLabel: "Year · oldest" },
    { value: "releaseYear", primary: "releaseYearDesc", primaryLabel: "Release year · newest", reverse: "releaseYearAsc", reverseLabel: "Release year · oldest" },
    { value: "genre", primary: "genreAsc", primaryLabel: "Genre · A–Z", reverse: "genreDesc", reverseLabel: "Genre · Z–A" },
    { value: "publisher", primary: "publisherAsc", primaryLabel: "Publisher · A–Z", reverse: "publisherDesc", reverseLabel: "Publisher · Z–A" },
    { value: "duration", primary: "durationDesc", primaryLabel: "Time · longest", reverse: "durationAsc", reverseLabel: "Time · shortest" },
    { value: "plays", primary: "playsDesc", primaryLabel: "Plays · most", reverse: "playsAsc", reverseLabel: "Plays · fewest" },
    { value: "rating", primary: "ratingDesc", primaryLabel: "Rating · high first", reverse: "ratingAsc", reverseLabel: "Rating · low first" },
    { value: "love", primary: "loveDesc", primaryLabel: "Love · loved first", reverse: "loveAsc", reverseLabel: "Love · banned first" },
    { value: "random", primary: "random", primaryLabel: "Random", reverse: "random", reverseLabel: "Random" },
  ],
  albums: [
    { value: "added", primary: "newest", primaryLabel: "Added · newest", reverse: "oldest", reverseLabel: "Added · oldest" },
    { value: "year", primary: "yearDesc", primaryLabel: "Year · newest", reverse: "yearAsc", reverseLabel: "Year · oldest" },
    { value: "releaseYear", primary: "releaseYearDesc", primaryLabel: "Release year · newest", reverse: "releaseYearAsc", reverseLabel: "Release year · oldest" },
    { value: "title", primary: "titleAsc", primaryLabel: "Album · A–Z", reverse: "titleDesc", reverseLabel: "Album · Z–A" },
    { value: "artist", primary: "artistAsc", primaryLabel: "Artist · A–Z", reverse: "artistDesc", reverseLabel: "Artist · Z–A" },
    { value: "rating", primary: "ratingDesc", primaryLabel: "Rating · high first", reverse: "ratingAsc", reverseLabel: "Rating · low first" },
    { value: "random", primary: "random", primaryLabel: "Random", reverse: "random", reverseLabel: "Random" },
  ],
  artists: [
    { value: "artist", primary: "artistAsc", primaryLabel: "Artist · A–Z", reverse: "artistDesc", reverseLabel: "Artist · Z–A" },
    { value: "trackCount", primary: "trackCountDesc", primaryLabel: "Most tracks", reverse: "trackCountAsc", reverseLabel: "Fewest tracks" },
  ],
};

function activeSortOption(view: ExplorerView, sort: ExplorerSort): ExplorerSortOption {
  return sortOptions[view].find((option) => option.primary === sort || option.reverse === sort)
    ?? sortOptions[view][0];
}

function nextSort(view: ExplorerView, current: ExplorerSort, criterion: ExplorerSortCriterion): ExplorerSort {
  const option = sortOptions[view].find((candidate) => candidate.value === criterion)
    ?? sortOptions[view][0];
  if (current === option.primary) return option.reverse;
  if (current === option.reverse) return option.primary;
  return option.primary;
}

interface SortControlProps {
  view: ExplorerView;
  current: ExplorerSort;
  onChange: (sort: ExplorerSort) => void;
}

function SortControl({ view, current, onChange }: SortControlProps) {
  const [open, setOpen] = useState(false);
  const rootRef = useRef<HTMLDivElement>(null);
  const triggerRef = useRef<HTMLButtonElement>(null);
  const selectedOption = activeSortOption(view, current);
  const selectedLabel = current === selectedOption.reverse
    ? selectedOption.reverseLabel
    : selectedOption.primaryLabel;

  useEffect(() => {
    if (!open) return undefined;

    rootRef.current
      ?.querySelector<HTMLButtonElement>('[role="menuitemradio"][aria-checked="true"]')
      ?.focus();

    function closeOnOutsidePointer(event: PointerEvent) {
      if (!rootRef.current?.contains(event.target as Node)) setOpen(false);
    }

    function closeOnEscape(event: globalThis.KeyboardEvent) {
      if (event.key !== "Escape") return;
      setOpen(false);
      triggerRef.current?.focus();
    }

    document.addEventListener("pointerdown", closeOnOutsidePointer);
    document.addEventListener("keydown", closeOnEscape);
    return () => {
      document.removeEventListener("pointerdown", closeOnOutsidePointer);
      document.removeEventListener("keydown", closeOnEscape);
    };
  }, [open]);

  function moveMenuFocus(event: KeyboardEvent<HTMLDivElement>) {
    if (!["ArrowDown", "ArrowUp", "Home", "End"].includes(event.key)) return;
    const items = [...event.currentTarget.querySelectorAll<HTMLButtonElement>('[role="menuitemradio"]')];
    if (items.length === 0) return;

    event.preventDefault();
    const currentIndex = items.findIndex((item) => item === document.activeElement);
    if (event.key === "Home") {
      items[0].focus();
      return;
    }
    if (event.key === "End") {
      items[items.length - 1].focus();
      return;
    }
    const offset = event.key === "ArrowDown" ? 1 : -1;
    const nextIndex = currentIndex < 0
      ? (offset > 0 ? 0 : items.length - 1)
      : (currentIndex + offset + items.length) % items.length;
    items[nextIndex].focus();
  }

  function chooseSort(criterion: ExplorerSortCriterion) {
    onChange(nextSort(view, current, criterion));
    setOpen(false);
    triggerRef.current?.focus();
  }

  return (
    <div className="deep-explorer-sort-control" ref={rootRef}>
      <span>Sort</span>
      <button
        type="button"
        className="deep-explorer-sort-trigger"
        ref={triggerRef}
        aria-haspopup="menu"
        aria-expanded={open}
        aria-controls="deep-explorer-sort-menu"
        aria-label={`Sort: ${selectedLabel}`}
        onClick={() => setOpen((value) => !value)}
      >
        <span>{selectedLabel}</span>
        <ChevronDown aria-hidden="true" />
      </button>
      {open ? (
        <div
          className="deep-explorer-sort-menu"
          id="deep-explorer-sort-menu"
          role="menu"
          aria-label="Sort options"
          onKeyDown={moveMenuFocus}
        >
          {sortOptions[view].map((option) => {
            const isActive = option.primary === current || option.reverse === current;
            const label = isActive && current === option.reverse
              ? option.reverseLabel
              : option.primaryLabel;
            return (
              <button
                type="button"
                role="menuitemradio"
                aria-checked={isActive}
                onClick={() => chooseSort(option.value)}
                key={option.value}
              >
                {label}
              </button>
            );
          })}
        </div>
      ) : null}
    </div>
  );
}

function AlbumArtwork({ album, detail = false }: { album: ExplorerAlbum; detail?: boolean }) {
  const source = useAlbumCoverUrl(album.id, detail ? 512 : 256);
  const [failedSource, setFailedSource] = useState<string | null>(null);
  const { initials, seed } = useMemo(() => {
    const nextSeed = [...album.artist].reduce(
      (sum, character) => sum + (character.codePointAt(0) ?? 0),
      0,
    );
    const words = album.artist.match(/[\p{L}\p{N}]+/gu) ?? ["?"];
    const nextInitials = words.length === 1
      ? words[0].slice(0, 2).toLocaleUpperCase()
      : words.slice(0, 2).map((word) => word[0]).join("").toLocaleUpperCase();
    return { initials: nextInitials, seed: nextSeed };
  }, [album.artist]);

  return (
    <span
      className={`deep-explorer-album-artwork${detail ? " is-detail" : ""}`}
      style={{ "--art-seed": seed } as CSSProperties}
      aria-label={`${album.title} cover`}
    >
      {source && source !== failedSource ? (
        <img src={source} alt="" onError={() => setFailedSource(source)} />
      ) : (
        <>
          <strong aria-hidden="true">{initials}</strong>
          <AudioLines aria-hidden="true" />
        </>
      )}
      <AlbumArtistRankBadge album={album} />
    </span>
  );
}

/** Circled artist rank in the top-left corner of the album cover: white while provisional, green once 100% rated. */
function AlbumArtistRankBadge({ album }: { album: ExplorerAlbum }) {
  const rank = album.artistRank ?? null;
  if (rank === null || album.ratedTracks <= 0) return null;
  const complete = album.totalTracks > 0 && album.ratedTracks >= album.totalTracks;
  const label = `Artist Rank ${rank} by Album Score among ${album.artist}'s fully rated ${RANK_POOL_LABELS[albumRankPool(album.genre)]}${complete ? "" : " (provisional until every track is rated)"}`;
  return (
    <span
      className={`deep-explorer-album-artist-rank${complete ? " is-complete" : ""}`}
      aria-label={label}
      title={label}
    >
      {rank}
    </span>
  );
}

function StaticRating({ rating }: { rating: number | null }) {
  return (
    <span className="deep-explorer-rating" aria-label={rating === null ? "Unrated" : `${rating} stars`}>
      <Star aria-hidden="true" className={rating !== null ? "is-rated" : undefined} />
      <span>{rating === null ? "—" : rating.toFixed(1)}</span>
    </span>
  );
}

/** The tooltip for an album whose names do not follow its tags, or `null` when there is nothing to show. */
function albumNamingTooltip(naming: AlbumNamingCheck | undefined): string | null {
  if (!naming || naming.status === "organized") return null;
  if (naming.status === "unchecked") return `Naming not checked: ${naming.reason}`;
  return ["Not named after its tags:", ...naming.issues].join("\n");
}

/** A small mark on the cover: amber when a rename would change names, grey when tags are missing. */
function AlbumNamingBadge({ naming }: { naming: AlbumNamingCheck | undefined }) {
  const tooltip = albumNamingTooltip(naming);
  if (!naming || !tooltip) return null;
  const misnamed = naming.status === "misnamed";
  return (
    <span
      className={`deep-explorer-album-naming${misnamed ? " is-misnamed" : " is-unchecked"}`}
      role="img"
      aria-label={tooltip}
      title={tooltip}
    >
      {misnamed ? <FolderPen aria-hidden="true" /> : <CircleHelp aria-hidden="true" />}
    </span>
  );
}

/** Album cards show the stars alone; the exact value stays in the label and tooltip. */
function AlbumRatingStars({ rating, showValue = true }: { rating: number | null; showValue?: boolean }) {
  const visualRating = rating === null ? 0 : Math.round(rating * 2) / 2;
  const label = rating === null ? "Album unrated" : `Album rating ${rating.toFixed(2)} out of 5 stars`;
  return (
    <span
      className={`deep-explorer-album-rating${rating === null ? " is-unrated" : ""}`}
      aria-label={label}
      title={showValue ? undefined : label}
    >
      <span className="deep-explorer-album-rating__stars" aria-hidden="true">
        {[1, 2, 3, 4, 5].map((star) => {
          const fill = visualRating >= star ? "is-full" : visualRating === star - 0.5 ? "is-half" : "";
          return (
            <span className={`deep-explorer-album-rating__star ${fill}`} key={star}>
              <Star className="deep-explorer-album-rating__empty" />
              {fill ? <Star className="deep-explorer-album-rating__fill" /> : null}
            </span>
          );
        })}
      </span>
      {showValue ? <span>{rating === null ? "—" : rating.toFixed(2)}</span> : null}
    </span>
  );
}

const RANK_POOL_LABELS: Record<AlbumRankPool, string> = {
  scores: "scores",
  soundtrack: "soundtracks",
  general: "albums, excluding scores and soundtracks",
};

/** The album's place by Album Score among its original year's fully rated albums in the same genre pool. */
function AlbumYearRank({ album }: { album: ExplorerAlbum }) {
  const rank = album.yearRank ?? null;
  const year = album.originalYear ?? null;
  const label = rank === null || year === null
    ? "Rank unavailable"
    : `Rank ${rank} by Album Score among fully rated ${year} ${RANK_POOL_LABELS[albumRankPool(album.genre)]}`;
  // Green once every track is rated, so a final Rank stands apart from a provisional one.
  const complete = album.totalTracks > 0 && album.ratedTracks >= album.totalTracks;
  const fullLabel = rank === null ? label : `${label}${complete ? "" : " (provisional until every track is rated)"}`;
  return (
    <span
      className={`deep-explorer-album-rank${complete && rank !== null ? " is-complete" : ""}`}
      aria-label={fullLabel}
      title={fullLabel}
    >
      Rank {rank === null ? "—" : rank}
    </span>
  );
}

type TrackTableColumnId = TrackColumnId | "track";

const compactColumns: readonly TrackTableColumnId[] = ["title", "track", "time", "rating", "love"];

const columnSortCriterion: Partial<Record<TrackColumnId, ExplorerSortCriterion>> = {
  title: "title",
  artist: "artist",
  album: "album",
  year: "year",
  genre: "genre",
  publisher: "publisher",
  time: "duration",
  plays: "plays",
  rating: "rating",
  love: "love",
};

function columnLabel(id: TrackTableColumnId): string {
  return id === "track" ? "Track" : trackColumnDefinition(id).label;
}

function columnClassName(id: TrackTableColumnId): string | undefined {
  const classes: string[] = [`deep-explorer-col--${id}`];
  if (id === "track" || id === "year") classes.push("deep-explorer-table__position");
  if (id === "time") classes.push("deep-explorer-table__time");
  if (id === "rating") classes.push("deep-explorer-table__rating");
  if (id === "love") classes.push("deep-explorer-table__love");
  if (id === "charts") classes.push("deep-explorer-table__charts");
  if (id === "track" || trackColumnDefinition(id).numeric) classes.push("is-numeric");
  return classes.join(" ");
}

function TrackColumnsMenu({
  layout,
  anchor,
  onChange,
  onClose,
}: {
  layout: TrackColumnLayout;
  anchor: DOMRect;
  onChange: (layout: TrackColumnLayout) => void;
  onClose: () => void;
}) {
  const rootRef = useRef<HTMLDivElement>(null);
  const visibleCount = visibleTrackColumns(layout).length;

  useEffect(() => {
    rootRef.current?.querySelector<HTMLInputElement>("input")?.focus();
    function closeOnOutsidePointer(event: PointerEvent) {
      const target = event.target as Element | null;
      if (rootRef.current?.contains(target) || target?.closest?.(".deep-explorer-columns-button")) return;
      onClose();
    }
    function closeOnEscape(event: globalThis.KeyboardEvent) {
      if (event.key === "Escape") onClose();
    }
    function closeOnOutsideScroll(event: Event) {
      if (!rootRef.current?.contains(event.target as Node)) onClose();
    }
    document.addEventListener("pointerdown", closeOnOutsidePointer);
    document.addEventListener("keydown", closeOnEscape);
    document.addEventListener("scroll", closeOnOutsideScroll, true);
    window.addEventListener("resize", onClose);
    return () => {
      document.removeEventListener("pointerdown", closeOnOutsidePointer);
      document.removeEventListener("keydown", closeOnEscape);
      document.removeEventListener("scroll", closeOnOutsideScroll, true);
      window.removeEventListener("resize", onClose);
    };
  }, [onClose]);

  return createPortal(
    <div
      className="deep-explorer-columns-menu"
      role="dialog"
      aria-label="Song columns"
      ref={rootRef}
      // Fixed to the window so the scrolling song list never clips it, even with only a few rows.
      style={{
        top: `${anchor.bottom + 4}px`,
        right: `${Math.max(8, window.innerWidth - anchor.right)}px`,
        maxHeight: `${Math.max(160, window.innerHeight - anchor.bottom - 16)}px`,
      }}
    >
      <strong>Columns</strong>
      <span className="deep-explorer-columns-menu__hint">Drag headers to reorder · drag edges to resize</span>
      {layout.order.map((id) => {
        const shown = !layout.hidden.includes(id);
        return (
          <label key={id}>
            <input
              type="checkbox"
              checked={shown}
              disabled={shown && visibleCount <= 1}
              onChange={() => onChange(toggleTrackColumn(layout, id))}
            />
            {trackColumnDefinition(id).label}
          </label>
        );
      })}
      <div className="deep-explorer-columns-menu__actions">
        <button type="button" onClick={() => onChange({ ...layout, widths: {} })}>Reset widths</button>
        <button type="button" onClick={() => onChange(defaultTrackColumnLayout())}>Reset all</button>
      </div>
    </div>,
    document.body,
  );
}

function TrackTable({
  tracks,
  selectedTrackId,
  currentTrackKey,
  playbackActive,
  busyTrackKeys,
  onSelectTrack,
  onActivateTrack,
  onRatingChange,
  onLoveChange,
  onDeleteTrack,
  multiSelectedTrackKeys,
  onSelectionGesture,
  compact = false,
  chartRanks,
  columnLayout,
  onColumnLayoutChange,
  sort,
  onSortChange,
}: {
  tracks: readonly Track[];
  selectedTrackId: string | null;
  currentTrackKey?: string | null;
  playbackActive?: boolean;
  busyTrackKeys: ReadonlySet<string>;
  onSelectTrack: (track: Track) => void;
  onActivateTrack?: (track: Track) => void;
  onRatingChange?: (track: Track, rating: number) => void;
  onLoveChange?: (track: Track, loveState: Track["loveState"]) => void;
  onDeleteTrack?: (track: Track) => void;
  multiSelectedTrackKeys?: ReadonlySet<string>;
  onSelectionGesture?: (track: Track, index: number, modifiers: { ctrl: boolean; shift: boolean }) => void;
  compact?: boolean;
  chartRanks?: Readonly<Record<string, readonly CatalogChartRank[]>>;
  columnLayout?: TrackColumnLayout;
  onColumnLayoutChange?: (layout: TrackColumnLayout) => void;
  sort?: ExplorerSort;
  onSortChange?: (sort: ExplorerSort) => void;
}) {
  const rowRefs = useRef(new Map<string, HTMLTableRowElement>());
  const wrapRef = useRef<HTMLDivElement>(null);
  const tableRef = useRef<HTMLTableElement>(null);
  const colRefs = useRef(new Map<TrackTableColumnId, HTMLTableColElement>());
  const suppressHeaderClickRef = useRef(false);
  const [columnsMenuAnchor, setColumnsMenuAnchor] = useState<DOMRect | null>(null);
  const columnsMenuOpen = columnsMenuAnchor !== null;
  const [dragState, setDragState] = useState<{ id: TrackColumnId; dropIndex: number; indicatorLeft: number } | null>(null);
  const selectionIsVisible = tracks.some((track) => multiSelectedTrackKeys?.has(track.trackKey) || track.id === selectedTrackId);
  const customizable = Boolean(columnLayout && onColumnLayoutChange && !compact);
  const columns: readonly TrackTableColumnId[] = customizable && columnLayout ? visibleTrackColumns(columnLayout) : compactColumns;
  const widths = customizable ? columnLayout?.widths ?? {} : {};

  function columnWidth(id: TrackTableColumnId, override?: Partial<Record<TrackColumnId, number>>): number | null {
    if (!customizable || id === "track") return null;
    return override?.[id] ?? widths[id] ?? trackColumnDefinition(id).defaultWidth;
  }

  const flexColumn = columns.find((id) => columnWidth(id) === null) ?? null;

  function tableMinWidth(override?: Partial<Record<TrackColumnId, number>>): number {
    const fixed = columns.reduce((sum, id) => sum + (columnWidth(id, override) ?? 0), 0);
    // Signal stripe, playlist button and a usable minimum for the flexible column.
    return fixed + 6 + 44 + (flexColumn ? trackColumnDefinition(flexColumn as TrackColumnId).minWidth : 0);
  }

  const closeColumnsMenu = useCallback(() => setColumnsMenuAnchor(null), []);

  function selectTrack(track: Track, index: number, event?: Pick<MouseEvent | KeyboardEvent, "ctrlKey" | "metaKey" | "shiftKey">) {
    onSelectTrack(track);
    onSelectionGesture?.(track, index, {
      ctrl: Boolean(event?.ctrlKey || event?.metaKey),
      shift: Boolean(event?.shiftKey),
    });
  }

  function handleRowKeyDown(event: KeyboardEvent<HTMLTableRowElement>, track: Track, index: number) {
    if (event.key === "ArrowDown" || event.key === "ArrowUp" || event.key === "Home" || event.key === "End") {
      event.preventDefault();
      const nextIndex = event.key === "Home"
        ? 0
        : event.key === "End"
          ? tracks.length - 1
          : Math.min(tracks.length - 1, Math.max(0, index + (event.key === "ArrowDown" ? 1 : -1)));
      const nextTrack = tracks[nextIndex];
      if (nextTrack) {
        selectTrack(nextTrack, nextIndex, event);
        rowRefs.current.get(nextTrack.id)?.focus();
      }
      return;
    }
    if (event.key === " " || event.key === "Enter") {
      event.preventDefault();
      selectTrack(track, index, event);
      if (event.key === "Enter") onActivateTrack?.(track);
    }
  }

  function headerCells(): HTMLElement[] {
    return [...(tableRef.current?.querySelectorAll<HTMLElement>("thead th[data-column]") ?? [])];
  }

  function startColumnDrag(event: ReactPointerEvent<HTMLButtonElement>, id: TrackColumnId) {
    if (!customizable || event.button !== 0) return;
    const startX = event.clientX;
    const target = event.currentTarget;
    let dragging = false;
    let dropIndex = columns.indexOf(id);

    function dropTarget(clientX: number): { index: number; left: number } {
      const cells = headerCells();
      const wrapLeft = wrapRef.current?.getBoundingClientRect().left ?? 0;
      for (let index = 0; index < cells.length; index += 1) {
        const rect = cells[index].getBoundingClientRect();
        if (clientX < rect.left + rect.width / 2) return { index, left: rect.left - wrapLeft };
      }
      const last = cells[cells.length - 1]?.getBoundingClientRect();
      return { index: cells.length, left: (last ? last.right : 0) - wrapLeft };
    }

    function move(moveEvent: PointerEvent) {
      if (!dragging && Math.abs(moveEvent.clientX - startX) < 6) return;
      dragging = true;
      const next = dropTarget(moveEvent.clientX);
      dropIndex = next.index;
      setDragState({ id, dropIndex: next.index, indicatorLeft: next.left });
    }

    function finish() {
      target.removeEventListener("pointermove", move);
      target.removeEventListener("pointerup", finish);
      target.removeEventListener("pointercancel", cancel);
      setDragState(null);
      if (!dragging || !columnLayout || !onColumnLayoutChange) return;
      suppressHeaderClickRef.current = true;
      window.setTimeout(() => { suppressHeaderClickRef.current = false; }, 0);
      onColumnLayoutChange(moveTrackColumn(columnLayout, id, dropIndex));
    }

    function cancel() {
      dragging = false;
      finish();
    }

    target.setPointerCapture?.(event.pointerId);
    target.addEventListener("pointermove", move);
    target.addEventListener("pointerup", finish);
    target.addEventListener("pointercancel", cancel);
  }

  function startColumnResize(event: ReactPointerEvent<HTMLSpanElement>, id: TrackColumnId) {
    if (!columnLayout || !onColumnLayoutChange || event.button !== 0) return;
    event.preventDefault();
    event.stopPropagation();
    const handle = event.currentTarget;
    const header = handle.closest("th");
    const startX = event.clientX;
    const startWidth = header?.getBoundingClientRect().width ?? columnWidth(id) ?? 120;
    let width = startWidth;

    function move(moveEvent: PointerEvent) {
      width = clampTrackColumnWidth(id, startWidth + moveEvent.clientX - startX);
      // Update the DOM directly while dragging so the 50+ rows do not re-render on every pixel.
      const col = colRefs.current.get(id);
      if (col) col.style.width = `${width}px`;
      if (tableRef.current) tableRef.current.style.minWidth = `${tableMinWidth({ [id]: width })}px`;
    }

    function finish() {
      handle.removeEventListener("pointermove", move);
      handle.removeEventListener("pointerup", finish);
      handle.removeEventListener("pointercancel", finish);
      suppressHeaderClickRef.current = true;
      window.setTimeout(() => { suppressHeaderClickRef.current = false; }, 0);
      if (columnLayout && onColumnLayoutChange) onColumnLayoutChange(setTrackColumnWidth(columnLayout, id, width));
    }

    handle.setPointerCapture?.(event.pointerId);
    handle.addEventListener("pointermove", move);
    handle.addEventListener("pointerup", finish);
    handle.addEventListener("pointercancel", finish);
  }

  function resetColumnWidth(id: TrackColumnId) {
    if (!columnLayout || !onColumnLayoutChange) return;
    const nextWidths = { ...columnLayout.widths };
    delete nextWidths[id];
    onColumnLayoutChange({ ...columnLayout, widths: nextWidths });
  }

  function headerKeyDown(event: KeyboardEvent<HTMLButtonElement>, id: TrackColumnId) {
    if (!columnLayout || !onColumnLayoutChange || !event.altKey) return;
    if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return;
    event.preventDefault();
    const index = columns.indexOf(id);
    const target = event.key === "ArrowLeft" ? Math.max(0, index - 1) : Math.min(columns.length, index + 2);
    onColumnLayoutChange(moveTrackColumn(columnLayout, id, target));
    window.requestAnimationFrame(() => {
      tableRef.current?.querySelector<HTMLButtonElement>(`th[data-column="${id}"] .deep-explorer-th-button`)?.focus();
    });
  }

  function renderHeader(id: TrackTableColumnId) {
    const label = columnLabel(id);
    const criterion = id === "track" ? undefined : columnSortCriterion[id];
    const option = criterion ? sortOptions.tracks.find((candidate) => candidate.value === criterion) : undefined;
    const sortable = Boolean(option && onSortChange && sort && !compact);
    const direction = sortable && option && sort
      ? sort === option.primary
        ? (option.primary.endsWith("Desc") ? "descending" : "ascending")
        : sort === option.reverse
          ? (option.reverse.endsWith("Desc") ? "descending" : "ascending")
          : null
      : null;
    if (!customizable || id === "track") {
      return (
        <th key={id} className={columnClassName(id)}>
          {id === "love" ? <span className="sr-only">Love</span> : label}
        </th>
      );
    }
    const SortIcon = direction === "ascending" ? ChevronUp : ChevronDown;
    return (
      <th
        key={id}
        data-column={id}
        className={`${columnClassName(id)}${dragState?.id === id ? " is-dragging" : ""}`}
        aria-sort={direction ?? (sortable ? "none" : undefined)}
      >
        <button
          type="button"
          className={`deep-explorer-th-button${direction ? " is-sorted" : ""}`}
          title={sortable ? `Sort by ${label} · drag to move` : `Drag to move ${label}`}
          onPointerDown={(event) => startColumnDrag(event, id)}
          onKeyDown={(event) => headerKeyDown(event, id)}
          onClick={() => {
            if (suppressHeaderClickRef.current) {
              suppressHeaderClickRef.current = false;
              return;
            }
            if (sortable && option && sort && onSortChange) onSortChange(nextSort("tracks", sort, option.value));
          }}
        >
          <span>{label}</span>
          {direction ? <SortIcon aria-hidden="true" /> : null}
        </button>
        <span
          className="deep-explorer-col-resizer"
          role="separator"
          aria-orientation="vertical"
          aria-label={`Resize ${label} column`}
          title="Drag to resize · double-click to reset"
          onPointerDown={(event) => startColumnResize(event, id)}
          onClick={(event) => event.stopPropagation()}
          onDoubleClick={() => resetColumnWidth(id)}
        />
      </th>
    );
  }

  function renderCell(id: TrackTableColumnId, track: Track, busy: boolean) {
    const className = columnClassName(id);
    switch (id) {
      case "title":
        return (
          <td key={id} className={className}>
            <span className="deep-explorer-track-title">
              <Artwork track={track} />
              <span>
                <span className="deep-explorer-track-heading">
                  <strong title={track.title}>{track.title}</strong>
                  {compact ? <CatalogChartRanks kind="track" ranks={chartRanks?.[track.id]} /> : null}
                  {compact && track.lastFmAlbumRank ? (
                    <span
                      className="deep-explorer-track-popular"
                      aria-label={`Number ${track.lastFmAlbumRank} of this album's top 3 Last.fm tracks`}
                      title={`#${track.lastFmAlbumRank} on Last.fm`}
                    >
                      🔥
                    </span>
                  ) : null}
                  {compact && track.officialSingle ? (
                    <span
                      className="deep-explorer-track-single"
                      role="img"
                      aria-label={officialSingleLabel(track.officialSingle)}
                      title={officialSingleLabel(track.officialSingle)}
                    >
                      💿
                    </span>
                  ) : null}
                  {compact ? <small className="deep-explorer-track-artist">[{displayTrackArtist(track)}]</small> : null}
                </span>
                {track.tagSyncState ? <small>Pending tag import</small> : null}
              </span>
            </span>
          </td>
        );
      case "artist":
        return <td key={id} className={className}>{displayTrackArtist(track)}</td>;
      case "album":
        return <td key={id} className={className}>{track.album}</td>;
      case "track":
        return (
          <td key={id} className={className}>
            {track.trackNumber === null || track.trackNumber === undefined ? "—" : String(track.trackNumber).padStart(2, "0")}
          </td>
        );
      case "year":
        return <td key={id} className={className}>{track.originalYear ?? "—"}</td>;
      case "genre":
        return <td key={id} className={className}>{track.genre ?? "—"}</td>;
      case "publisher":
        return <td key={id} className={className}>{track.publisher ?? "—"}</td>;
      case "charts":
        return <td key={id} className={className}><CatalogChartRanks kind="track" ranks={chartRanks?.[track.id]} /></td>;
      case "time":
        return <td key={id} className={className}>{formatDuration(track.durationSeconds)}</td>;
      case "plays":
        return <td key={id} className={className}>{formatCount(track.registeredPlays ?? 0)}</td>;
      case "rating":
        return (
          <td key={id} className={className}>
            {onRatingChange ? (
              <InlineRatingControl trackKey={track.trackKey}
                title={track.title}
                rating={track.rating}
                busy={busy}
                onRatingChange={(rating) => {
                  if (rating !== null) onRatingChange(track, rating);
                }}
              />
            ) : (
              <StaticRating rating={track.rating} />
            )}
          </td>
        );
      case "love":
        return (
          <td key={id} className={className}>
            {onLoveChange ? (
              <InlineLoveControl
                title={track.title}
                loveState={track.loveState}
                busy={busy}
                onLoveChange={(loveState) => onLoveChange(track, loveState)}
              />
            ) : (
              <Heart className={track.loved ? "is-loved" : undefined} aria-label={track.loved ? "Loved" : "Not loved"} />
            )}
          </td>
        );
    }
  }

  const showSpacer = customizable && flexColumn === null;

  return (
    <div
      ref={wrapRef}
      className={`deep-explorer-table-wrap${compact ? " is-compact" : ""}${customizable ? " is-customizable" : ""}${dragState ? " is-reordering" : ""}`}
    >
      <table
        ref={tableRef}
        className="deep-explorer-table"
        role="grid"
        aria-label={compact ? "Album tracks" : "Library tracks"}
        style={customizable ? { minWidth: `${tableMinWidth()}px` } : undefined}
      >
        <colgroup>
          <col className="deep-explorer-col--signal" />
          {columns.map((id) => {
            const width = columnWidth(id);
            return (
              <col
                key={id}
                className={`deep-explorer-col--${id}`}
                ref={(node) => {
                  if (node) colRefs.current.set(id, node);
                  else colRefs.current.delete(id);
                }}
                style={width === null ? undefined : { width: `${width}px` }}
              />
            );
          })}
          {showSpacer ? <col className="deep-explorer-col--spacer" /> : null}
          <col className="deep-explorer-col--playlist" />
          {onDeleteTrack ? <col className="deep-explorer-col--delete" /> : null}
        </colgroup>
        <thead>
          <tr>
            <th aria-label="Selection" />
            {columns.map((id) => renderHeader(id))}
            {showSpacer ? <th aria-hidden="true" /> : null}
            <th className="deep-explorer-table__playlist">
              {customizable && columnLayout && onColumnLayoutChange ? (
                <>
                  <button
                    type="button"
                    className="deep-explorer-columns-button"
                    aria-label="Choose columns"
                    aria-expanded={columnsMenuOpen}
                    title="Choose columns"
                    onClick={(event) => {
                      const rect = event.currentTarget.getBoundingClientRect();
                      setColumnsMenuAnchor((current) => (current ? null : rect));
                    }}
                  >
                    <Columns3Cog aria-hidden="true" />
                  </button>
                  {columnsMenuAnchor ? (
                    <TrackColumnsMenu layout={columnLayout} anchor={columnsMenuAnchor} onChange={onColumnLayoutChange} onClose={closeColumnsMenu} />
                  ) : null}
                </>
              ) : <span className="sr-only">Add to playlist</span>}
            </th>
            {onDeleteTrack ? <th className="deep-explorer-table__delete-heading" aria-label="Delete" /> : null}
          </tr>
        </thead>
        <tbody>
          {tracks.map((track, index) => {
            const selected = multiSelectedTrackKeys
              ? multiSelectedTrackKeys.has(track.trackKey)
              : track.id === selectedTrackId;
            const current = track.trackKey === currentTrackKey;
            const busy = busyTrackKeys.has(track.trackKey);
            const heading = track.catalogGroup && track.catalogGroup.key !== tracks[index - 1]?.catalogGroup?.key
              ? track.catalogGroup.label
              : null;
            return (
              <Fragment key={track.trackKey}>
              {heading !== null ? (
                <tr className="deep-explorer-group-row">
                  <td colSpan={columns.length + 2 + (showSpacer ? 1 : 0) + (onDeleteTrack ? 1 : 0)}>{heading}</td>
                </tr>
              ) : null}
              <PlaylistRow key={track.trackKey} selection={{ tracks: multiSelectedTrackKeys?.has(track.trackKey) ? tracks.filter(item => multiSelectedTrackKeys.has(item.trackKey)) : [track], label: multiSelectedTrackKeys?.has(track.trackKey) && multiSelectedTrackKeys.size > 1 ? `${multiSelectedTrackKeys.size} selected songs` : track.title }}><tr
                key={track.trackKey}
                ref={(node) => {
                  if (node) rowRefs.current.set(track.id, node);
                  else rowRefs.current.delete(track.id);
                }}
                className={`${selected ? "is-selected" : ""}${current ? " is-current-track" : ""}${current && playbackActive ? " is-playing" : ""}`.trim() || undefined}
                aria-selected={selected}
                aria-current={current ? "true" : undefined}
                tabIndex={selected || (!selectionIsVisible && index === 0) ? 0 : -1}
                onClick={(event) => selectTrack(track, index, event)}
                onDoubleClick={() => onActivateTrack?.(track)}
                onKeyDown={(event) => handleRowKeyDown(event, track, index)}
              >
                <td className="deep-explorer-table__signal">
                  <span aria-hidden="true" />
                  {current ? <span className="sr-only">{playbackActive ? "Currently playing" : "Current playback track"}</span> : null}
                </td>
                {columns.map((id) => renderCell(id, track, busy))}
                {showSpacer ? <td aria-hidden="true" /> : null}
                <td className="deep-explorer-table__playlist"><AddToPlaylistButton track={track} label={track.title} /></td>
                {onDeleteTrack ? (
                  <td className="deep-explorer-table__delete">
                    <button
                      type="button"
                      aria-label={`Delete ${track.title}`}
                      disabled={busy}
                      onClick={(event) => {
                        event.stopPropagation();
                        onDeleteTrack(track);
                      }}
                    >
                      <Trash2 aria-hidden="true" />
                    </button>
                  </td>
                ) : null}
              </tr></PlaylistRow>
              </Fragment>
            );
          })}
        </tbody>
      </table>
      {dragState ? <span className="deep-explorer-col-drop-indicator" style={{ left: `${dragState.indicatorLeft}px` }} aria-hidden="true" /> : null}
    </div>
  );
}

function ExplorerFeedback({
  kind,
  message,
  onRetry,
  onClear,
}: {
  kind: "loading" | "empty" | "error";
  message?: string | null;
  onRetry?: () => void;
  onClear?: () => void;
}) {
  if (kind === "loading") {
    return (
      <div className="deep-explorer-feedback" role="status" aria-live="polite">
        <LoaderCircle className="is-spinning" aria-hidden="true" />
        <strong>Opening the deep catalog…</strong>
        <span>Fetching one bounded page from your library.</span>
      </div>
    );
  }
  if (kind === "error") {
    return (
      <div className="deep-explorer-feedback is-error" role="alert">
        <AlertTriangle aria-hidden="true" />
        <strong>Explorer could not load</strong>
        <span>{message || "The library source did not return this page."}</span>
        {onRetry ? <button type="button" onClick={onRetry}><RefreshCw aria-hidden="true" />Retry</button> : null}
      </div>
    );
  }
  return (
    <div className="deep-explorer-feedback">
      <Disc3 aria-hidden="true" />
      <strong>No matches in this orbit</strong>
      <span>Try widening the year, rating, artist, or Love filters.</span>
      {onClear ? <button type="button" onClick={onClear}><X aria-hidden="true" />Clear filters</button> : null}
    </div>
  );
}

function AlbumGrid({
  albums,
  selectedAlbumId,
  selectedAlbumIds,
  onSelectAlbum,
  onSelectionGesture,
  detailAlbumId,
  detail,
  chartRanks,
  onOpenArtistAlbums,
}: {
  albums: readonly ExplorerAlbum[];
  selectedAlbumId: string | null;
  selectedAlbumIds?: ReadonlySet<string>;
  onSelectAlbum: (album: ExplorerAlbum | null) => void;
  onSelectionGesture?: (album: ExplorerAlbum, index: number, modifiers: SelectionModifiers) => boolean;
  detailAlbumId: string | null;
  detail: ReactNode;
  chartRanks?: Readonly<Record<string, readonly CatalogChartRank[]>>;
  onOpenArtistAlbums: (artist: string) => void;
}) {
  const rootRef = useRef<HTMLDivElement>(null);
  const [columnCount, setColumnCount] = useState(1);

  const updateColumnCount = useCallback(() => {
    const root = rootRef.current;
    if (!root) return;
    const styles = getComputedStyle(root);
    const horizontalPadding = (Number.parseFloat(styles.paddingLeft) || 0) + (Number.parseFloat(styles.paddingRight) || 0);
    const gap = Number.parseFloat(styles.columnGap) || 1;
    const minimum = Number.parseFloat(styles.getPropertyValue("--aurora-album-grid-min")) || 145;
    const available = Math.max(0, root.clientWidth - horizontalPadding);
    const next = Math.max(1, Math.floor((available + gap) / (minimum + gap)));
    setColumnCount((current) => current === next ? current : next);
  }, []);

  useLayoutEffect(() => updateColumnCount());
  useEffect(() => {
    if (!rootRef.current || typeof ResizeObserver === "undefined") return undefined;
    const observer = new ResizeObserver(updateColumnCount);
    observer.observe(rootRef.current);
    return () => observer.disconnect();
  }, [updateColumnCount]);

  const rows = useMemo(() => {
    const next: Array<{ albums: ExplorerAlbum[]; heading: string | null }> = [];
    // With `group:`, each group starts on a new row under its heading.
    let start = 0;
    while (start < albums.length) {
      const key = albums[start].catalogGroup?.key;
      let end = start + 1;
      while (end < albums.length && albums[end].catalogGroup?.key === key) end += 1;
      const heading = albums[start].catalogGroup?.label ?? null;
      const previousKey = start > 0 ? albums[start - 1].catalogGroup?.key : undefined;
      for (let index = start; index < end; index += columnCount) {
        next.push({
          albums: albums.slice(index, Math.min(index + columnCount, end)),
          heading: index === start && heading !== null && previousKey !== key ? heading : null,
        });
      }
      start = end;
    }
    return next;
  }, [albums, columnCount]);

  return (
    <div className="deep-explorer-albums" aria-label="Albums" ref={rootRef}>
      {rows.map(({ albums: row, heading }) => (
        <Fragment key={row[0].id}>
        {heading !== null ? <h3 className="deep-explorer-group-heading">{heading}</h3> : null}
        <div
          className="deep-explorer-album-row"
          style={{ "--album-columns": columnCount } as CSSProperties}
        >
          {row.map((album) => {
            const index = albums.indexOf(album);
            const selected = selectedAlbumIds ? selectedAlbumIds.has(album.id) : selectedAlbumId === album.id;
            const expanded = selectedAlbumId === album.id;
            return (
              <div className="playlist-album-row" key={album.id}><PlaylistRow selection={{ albumIds: selectedAlbumIds?.has(album.id) ? albums.filter(item => selectedAlbumIds.has(item.id)).map(item => item.id) : [album.id], artistName: album.artist, label: selectedAlbumIds?.has(album.id) && selectedAlbumIds.size > 1 ? `${selectedAlbumIds.size} selected albums` : album.title }}><button
                type="button"
                className={`deep-explorer-album${selected ? " is-selected" : ""}`}
                aria-pressed={selected}
                aria-expanded={expanded}
                onClick={(event) => {
                  const remainsSelected = onSelectionGesture?.(album, index, {
                    ctrl: event.ctrlKey || event.metaKey,
                    shift: event.shiftKey,
                  }) ?? true;
                  onSelectAlbum(remainsSelected ? album : null);
                }}
              >
                <AlbumArtwork album={album} />
                <AlbumNamingBadge naming={album.naming} />
                <span className="deep-explorer-album__copy">
                  <strong>{album.title}</strong>
                  <span className="deep-explorer-album__artist">
                    <CountryFlag code={album.originCountryCode} name={album.originCountryName} />
                    <ArtistSmartLink artist={album.artist} albumId={album.id} onOpen={onOpenArtistAlbums} nested />
                  </span>
                  <small className="deep-explorer-album__metadata">
                    {album.originalYear ?? "Year unknown"} <span aria-hidden="true">·</span> {album.genre ?? "Genre unknown"} <span aria-hidden="true">·</span> {album.publisher ?? "Publisher unknown"}
                  </small>
                  <small className="deep-explorer-album__length">
                    {formatCount(album.totalTracks)} tracks <span aria-hidden="true">·</span> {formatDuration(album.durationSeconds)} <span aria-hidden="true">·</span>{" "}
                    <AlbumRatingStars rating={album.rating} showValue={false} />
                  </small>
                  {chartRanks?.[album.id]?.length ? <span className="deep-explorer-album__charts"><CatalogChartRanks kind="album" ranks={chartRanks[album.id]} /></span> : null}
                  <span className="deep-explorer-album__metrics">
                    <span aria-label={album.albumScore === null ? "Album Score unavailable" : `Album Score ${album.albumScore.toFixed(2)}`}>
                      Score {album.albumScore === null ? "—" : album.albumScore.toFixed(2)}
                    </span>
                    <span aria-hidden="true">·</span>
                    <AlbumYearRank album={album} />
                  </span>
                </span>
                <ChevronRight aria-hidden="true" />
              </button></PlaylistRow>
              <AddToPlaylistButton albumId={album.id} label={album.title} /></div>
            );
          })}
          {row.some((album) => album.id === detailAlbumId) ? detail : null}
        </div>
        </Fragment>
      ))}
    </div>
  );
}

function AlbumDetail({
  album,
  tracks,
  tracksTruncated,
  state,
  selectedTrackId,
  currentTrackKey,
  playbackActive,
  busyTrackKeys,
  onClose,
  onSelectTrack,
  onActivateTrack,
  onRetry,
  onRatingChange,
  onLoveChange,
  onDeleteTracks,
  onRequestMoveToInbox,
  onRequestAutoTag,
  onRequestRename,
  onRequestRemoveAlbum,
  albumMoveBusy,
  onSelectionChange,
  trackChartRanks,
  onOpenArtistAlbums,
  albumChartRanks,
}: {
  album: ExplorerAlbum;
  tracks: readonly Track[];
  tracksTruncated: boolean;
  state: ExplorerLoadState;
  selectedTrackId: string | null;
  currentTrackKey?: string | null;
  playbackActive?: boolean;
  busyTrackKeys: ReadonlySet<string>;
  onClose: () => void;
  onSelectTrack: (track: Track) => void;
  onActivateTrack?: (track: Track) => void;
  onRetry?: () => void;
  onRatingChange?: (track: Track, rating: number) => void;
  onLoveChange?: (track: Track, loveState: Track["loveState"]) => void;
  onDeleteTracks?: (tracks: readonly Track[]) => Promise<void>;
  onRequestMoveToInbox?: (album: ExplorerAlbum) => void;
  onRequestAutoTag?: (album: ExplorerAlbum) => void;
  onRequestRename?: (album: ExplorerAlbum) => void;
  onRequestRemoveAlbum?: (album: ExplorerAlbum) => void;
  albumMoveBusy?: boolean;
  onSelectionChange?: (selection: ExplorerSelection) => void;
  trackChartRanks?: Readonly<Record<string, readonly CatalogChartRank[]>>;
  onOpenArtistAlbums: (artist: string) => void;
  albumChartRanks?: Readonly<Record<string, readonly CatalogChartRank[]>>;
}) {
  const [selectedTrackKeys, setSelectedTrackKeys] = useState<ReadonlySet<string>>(() => new Set(
    tracks.filter((track) => track.id === selectedTrackId).map((track) => track.trackKey),
  ));
  const [selectionAnchorKey, setSelectionAnchorKey] = useState<string | null>(() => (
    tracks.find((track) => track.id === selectedTrackId)?.trackKey ?? null
  ));
  const [deleteTargets, setDeleteTargets] = useState<readonly Track[]>([]);
  const [deleteBusy, setDeleteBusy] = useState(false);
  const renameTooltip = album.naming?.status === "misnamed" ? albumNamingTooltip(album.naming) : null;
  const renameOffer = onRequestRename && renameTooltip ? { onRename: onRequestRename, tooltip: renameTooltip } : null;
  const [deleteError, setDeleteError] = useState<string | null>(null);

  const visibleSelectedTrackKeys = useMemo(() => {
    const visibleKeys = new Set(tracks.map((track) => track.trackKey));
    return new Set([...selectedTrackKeys].filter((key) => visibleKeys.has(key)));
  }, [selectedTrackKeys, tracks]);

  function selectWithModifiers(track: Track, _index: number, modifiers: { ctrl: boolean; shift: boolean }) {
    const next = applyWindowsSelection(
      tracks.map((candidate) => candidate.trackKey),
      selectedTrackKeys,
      selectionAnchorKey,
      track.trackKey,
      modifiers,
    );
    setSelectedTrackKeys(next.selectedKeys);
    setSelectionAnchorKey(next.anchorKey);
    onSelectionChange?.({
      kind: "tracks",
      tracks: tracks.filter((candidate) => next.selectedKeys.has(candidate.trackKey)),
    });
  }

  function requestDelete(track?: Track) {
    if (!onDeleteTracks) return;
    if (track && !visibleSelectedTrackKeys.has(track.trackKey)) {
      setDeleteTargets([track]);
      return;
    }
    const selected = tracks.filter((candidate) => visibleSelectedTrackKeys.has(candidate.trackKey));
    if (selected.length > 0) setDeleteTargets(selected);
  }

  async function confirmDelete() {
    if (deleteTargets.length === 0 || !onDeleteTracks || deleteBusy) return;
    setDeleteBusy(true);
    setDeleteError(null);
    try {
      await onDeleteTracks(deleteTargets);
      const deletedKeys = new Set(deleteTargets.map((track) => track.trackKey));
      setSelectedTrackKeys((current) => new Set([...current].filter((key) => !deletedKeys.has(key))));
      setDeleteTargets([]);
    } catch (error) {
      setDeleteError(error instanceof Error ? error.message : String(error));
    } finally {
      setDeleteBusy(false);
    }
  }

  return (
    <aside className="deep-explorer-album-detail" aria-label={`${album.title} album details`}>
      <header>
        <AlbumArtwork album={album} detail />
        <div>
          <span className="deep-explorer-kicker">Album detail</span>
          <h3>{album.title}</h3>
          <p className="deep-explorer-album-detail__artist">
            <CountryFlag code={album.originCountryCode} name={album.originCountryName} />
            <ArtistSmartLink artist={album.artist} albumId={album.id} onOpen={onOpenArtistAlbums} />
          </p>
          <span className="deep-explorer-album-publisher">
            {album.genre ?? "Genre unknown"} <span aria-hidden="true">—</span> {album.publisher ?? "Publisher unknown"}
          </span>
          <small>
            {album.originalYear ?? "Year unknown"} · {formatCount(album.totalTracks)} tracks · {formatDuration(album.durationSeconds)}
            {tracksTruncated ? " · first 100 shown" : ""}
            <CatalogChartRanks kind="album" ranks={albumChartRanks?.[album.id]} />
          </small>
          <span className="deep-explorer-album-score">
            <AlbumRatingStars rating={album.rating} />
            <span aria-hidden="true">·</span>
            <span><Gauge aria-hidden="true" /> Album Score {album.albumScore === null ? "—" : album.albumScore.toFixed(2)}</span>
            <span aria-hidden="true">·</span>
            <AlbumYearRank album={album} />
          </span>
        </div>
        {onRequestRemoveAlbum || onRequestMoveToInbox || onRequestAutoTag || renameOffer ? <div className="deep-explorer-album-actions">
          {onRequestAutoTag ? <button type="button" className="deep-explorer-move-inbox" disabled={albumMoveBusy} onClick={() => onRequestAutoTag(album)}><Tags aria-hidden="true" />Auto-tag</button> : null}
          {renameOffer ? <button type="button" className="deep-explorer-move-inbox deep-explorer-rename" disabled={albumMoveBusy} title={renameOffer.tooltip} onClick={() => renameOffer.onRename(album)}><FolderPen aria-hidden="true" />Rename to match tags</button> : null}
          {onRequestRemoveAlbum ? <button type="button" className="deep-explorer-move-inbox" disabled={albumMoveBusy} onClick={() => onRequestRemoveAlbum(album)}><FolderOutput aria-hidden="true" />Remove Album</button> : null}
          {onRequestMoveToInbox ? <button type="button" className="deep-explorer-move-inbox" disabled={albumMoveBusy} onClick={() => onRequestMoveToInbox(album)}><FolderOutput aria-hidden="true" />Move to Inbox</button> : null}
        </div> : null}
        <button type="button" className="deep-explorer-icon-button" aria-label="Close album details" onClick={onClose}>
          <X aria-hidden="true" />
        </button>
      </header>

        {state === "loading" ? (
          <ExplorerFeedback kind="loading" />
        ) : state === "error" ? (
          <ExplorerFeedback kind="error" onRetry={onRetry} />
        ) : tracks.length === 0 ? (
          <ExplorerFeedback kind="empty" />
        ) : (
          <>
            {visibleSelectedTrackKeys.size > 1 ? (
              <div className="deep-explorer-selection-bar" role="status">
                <strong>{formatCount(visibleSelectedTrackKeys.size)} tracks selected</strong>
                <span>Use Ctrl to toggle or Shift to extend the range.</span>
                <button type="button" onClick={() => requestDelete()}><Trash2 aria-hidden="true" />Delete selected</button>
                <button type="button" onClick={() => setSelectedTrackKeys(new Set())}>Clear</button>
              </div>
            ) : null}
            <TrackTable
              tracks={tracks}
              selectedTrackId={selectedTrackId}
              currentTrackKey={currentTrackKey}
              playbackActive={playbackActive}
              busyTrackKeys={busyTrackKeys}
              onSelectTrack={onSelectTrack}
              onActivateTrack={onActivateTrack}
              onRatingChange={onRatingChange}
              onLoveChange={onLoveChange}
              onDeleteTrack={onDeleteTracks ? requestDelete : undefined}
              multiSelectedTrackKeys={visibleSelectedTrackKeys}
              onSelectionGesture={selectWithModifiers}
              chartRanks={trackChartRanks}
              compact
            />
          </>
        )}

      {deleteTargets.length > 0 ? (
        <dialog
          className="deep-explorer-delete-dialog"
          open
          role="alertdialog"
          aria-modal="true"
          aria-labelledby="delete-track-title"
          aria-describedby="delete-track-description"
          onKeyDown={(event) => {
            if (event.key === "Escape" && !deleteBusy) setDeleteTargets([]);
          }}
          onCancel={(event) => {
            event.preventDefault();
            if (!deleteBusy) setDeleteTargets([]);
          }}
        >
          <span className="deep-explorer-delete-dialog__icon"><Trash2 aria-hidden="true" /></span>
          <div>
            <h4 id="delete-track-title">{deleteTargets.length === 1 ? `Delete “${deleteTargets[0].title}”?` : `Delete ${deleteTargets.length} selected tracks?`}</h4>
            <p id="delete-track-description">This permanently deletes {deleteTargets.length === 1 ? "the MP3" : `${deleteTargets.length} MP3 files`} from disk. Music Library will remove {deleteTargets.length === 1 ? "it" : "them"} from the catalog and record {deleteTargets.length === 1 ? "one deleted track" : `${deleteTargets.length} deleted tracks`} in Updates.</p>
            {deleteError ? <p className="deep-explorer-delete-dialog__error" role="alert">{deleteError}</p> : null}
          </div>
          <div className="deep-explorer-delete-dialog__actions">
            <button type="button" disabled={deleteBusy} onClick={() => setDeleteTargets([])}>Cancel</button>
            <button type="button" className="is-destructive" disabled={deleteBusy} autoFocus onClick={() => void confirmDelete()}>
              {deleteBusy ? <LoaderCircle className="is-spinning" aria-hidden="true" /> : <Trash2 aria-hidden="true" />}
              {deleteBusy ? "Deleting…" : deleteTargets.length === 1 ? "Delete track" : `Delete ${deleteTargets.length} tracks`}
            </button>
          </div>
        </dialog>
      ) : null}
    </aside>
  );
}

function ArtistList({
  artists,
  selectedArtistId,
  onSelectArtist,
}: {
  artists: readonly Artist[];
  selectedArtistId: string | null;
  onSelectArtist: (artist: Artist | null) => void;
}) {
  const formatLastPlayed = (timestamp: number) => new Intl.DateTimeFormat(undefined, {
    year: "numeric",
    month: "short",
    day: "numeric",
    hour: "2-digit",
    minute: "2-digit",
  }).format(new Date(timestamp));
  let largestTrackCount = 1;
  for (const artist of artists) largestTrackCount = Math.max(largestTrackCount, artist.trackCount);

  return (
    <ol className="deep-explorer-artists" aria-label="Artists">
      {artists.map((artist, index) => (
        <li key={artist.id}>
          <PlaylistRow selection={{ artistName: artist.id, artistOnly: true, label: artist.name }}><button
            type="button"
            className={selectedArtistId === artist.id ? "is-selected" : undefined}
            aria-pressed={selectedArtistId === artist.id}
            onClick={() => onSelectArtist(artist)}
          >
            <span className="deep-explorer-artist__rank">{String(index + 1).padStart(2, "0")}</span>
            <ArtistPortrait artist={artist.name} artistId={artist.id} className="deep-explorer-artist__avatar" />
            <span className="deep-explorer-artist__copy">
              <strong>{artist.name}</strong>
              {artist.disambiguation ? <small>{artist.disambiguation}</small> : null}
              <small>{formatCount(artist.albumCount)} albums · {formatCount(artist.trackCount)} tracks</small>
              <span aria-hidden="true"><i style={{ width: `${Math.max(4, (artist.trackCount / largestTrackCount) * 100)}%` }} /></span>
            </span>
            <span className="deep-explorer-artist__plays">
              {artist.playCount === null || artist.lastPlayedAtMs === null ? (
                "No play history"
              ) : (
                <>
                  <strong>{formatCount(artist.playCount)} {artist.playCount === 1 ? "play" : "plays"}</strong>
                  <small>Last played {formatLastPlayed(artist.lastPlayedAtMs)}</small>
                </>
              )}
            </span>
            <ChevronRight aria-hidden="true" />
          </button></PlaylistRow>
        </li>
      ))}
    </ol>
  );
}

function resultCountForView(view: ExplorerView, props: Pick<DeepExplorerProps, "tracks" | "albums" | "artists">): number {
  if (view === "tracks") return props.tracks.length;
  if (view === "albums") return props.albums.length;
  return props.artists.length;
}

export function DeepExplorer(props: DeepExplorerProps) {
  const addToPlaylist=useContext(PlaylistAuthoringContext);
  const {
    view,
    filters,
    tracks,
    albums,
    artists,
    selectedTrackId,
    currentTrackKey = null,
    playbackActive = false,
    selectedAlbumId,
    selectedArtistId,
    albumTracks,
    trackChartRanks = {},
    albumChartRanks = {},
    albumTracksTruncated = false,
    loadState,
    errorMessage,
    albumDetailState = "ready",
    pageInfo,
    busyTrackKeys = EMPTY_BUSY_TRACK_KEYS,
    onViewChange,
    onFiltersChange,
    onSelectTrack,
    onActivateTrack,
    onSelectAlbum,
    onSelectArtist,
    onOpenArtistAlbums,
    onLoadMore,
    onRetry,
    onClearFilters,
    onRatingChange,
    onLoveChange,
    onDeleteTracks,
    onRequestMoveToInbox,
    onRequestAutoTag,
    onRequestRename,
    onRequestRemoveAlbum,
    onRequestRemoveAlbums,
    onRequestRenameAlbums,
    albumMoveBusy,
    onSelectionChange,
  } = props;
  const selectedAlbum = albums.find((album) => album.id === selectedAlbumId) ?? null;
  const detailAlbum = selectedAlbum;
  const resultCount = resultCountForView(view, props);
  const [selectedTrackKeys, setSelectedTrackKeys] = useState<ReadonlySet<string>>(() => new Set(
    tracks.filter((track) => track.id === selectedTrackId).map((track) => track.trackKey),
  ));
  const [trackSelectionAnchorKey, setTrackSelectionAnchorKey] = useState<string | null>(() => (
    tracks.find((track) => track.id === selectedTrackId)?.trackKey ?? null
  ));
  const [selectedAlbumIds, setSelectedAlbumIds] = useState<ReadonlySet<string>>(() => new Set(
    selectedAlbumId ? [selectedAlbumId] : [],
  ));
  const [albumSelectionAnchorId, setAlbumSelectionAnchorId] = useState<string | null>(selectedAlbumId);
  const selectionScopeRef = useRef<{ filters: ExplorerFilters; view: ExplorerView } | null>(null);
  const loadMoreSentinelRef = useRef<HTMLDivElement>(null);
  const loadMoreCallbackRef = useRef(onLoadMore);
  const lastRequestedLoadedRef = useRef<number | null>(null);

  useEffect(() => {
    loadMoreCallbackRef.current = onLoadMore;
  }, [onLoadMore]);

  useEffect(() => {
    lastRequestedLoadedRef.current = null;
  }, [filters, view]);

  useEffect(() => {
    if (loadState !== "ready") lastRequestedLoadedRef.current = null;
  }, [loadState]);

  useEffect(() => {
    const previous = selectionScopeRef.current;
    selectionScopeRef.current = { filters, view };
    if (!previous || (previous.filters === filters && previous.view === view)) return;
    setSelectedTrackKeys(new Set());
    setTrackSelectionAnchorKey(null);
    setSelectedAlbumIds(new Set());
    setAlbumSelectionAnchorId(null);
  }, [filters, view]);

  useEffect(() => {
    const sentinel = loadMoreSentinelRef.current;
    if (
      !sentinel
      || loadState !== "ready"
      || !pageInfo.hasMore
      || pageInfo.isLoadingMore
      || !loadMoreCallbackRef.current
      || typeof IntersectionObserver === "undefined"
    ) return;
    const observer = new IntersectionObserver(([entry]) => {
      if (!entry?.isIntersecting || lastRequestedLoadedRef.current === pageInfo.loaded) return;
      lastRequestedLoadedRef.current = pageInfo.loaded;
      loadMoreCallbackRef.current?.();
    }, { rootMargin: "0px 0px 160px", threshold: 0 });
    observer.observe(sentinel);
    return () => observer.disconnect();
  }, [loadState, pageInfo.hasMore, pageInfo.isLoadingMore, pageInfo.loaded]);

  function selectOrToggleAlbum(album: ExplorerAlbum | null) {
    onSelectAlbum(album);
  }

  function selectTracks(track: Track, _index: number, modifiers: SelectionModifiers) {
    const next = applyWindowsSelection(
      tracks.map((candidate) => candidate.trackKey),
      selectedTrackKeys,
      trackSelectionAnchorKey,
      track.trackKey,
      modifiers,
    );
    setSelectedTrackKeys(next.selectedKeys);
    setTrackSelectionAnchorKey(next.anchorKey);
    onSelectionChange?.({
      kind: "tracks",
      tracks: tracks.filter((candidate) => next.selectedKeys.has(candidate.trackKey)),
    });
  }

  function selectAlbums(album: ExplorerAlbum, _index: number, modifiers: SelectionModifiers): boolean {
    if (!modifiers.ctrl && !modifiers.shift && selectedAlbumId === album.id) {
      setSelectedAlbumIds(new Set());
      setAlbumSelectionAnchorId(null);
      onSelectionChange?.({ kind: "albums", albums: [] });
      return false;
    }
    const next = applyWindowsSelection(
      albums.map((candidate) => candidate.id),
      selectedAlbumIds,
      albumSelectionAnchorId,
      album.id,
      modifiers,
    );
    setSelectedAlbumIds(next.selectedKeys);
    setAlbumSelectionAnchorId(next.anchorKey);
    onSelectionChange?.({
      kind: "albums",
      albums: albums.filter((candidate) => next.selectedKeys.has(candidate.id)),
    });
    return next.selectedKeys.has(album.id);
  }

  const [trackColumnLayout, setTrackColumnLayout] = useState<TrackColumnLayout>(() => loadTrackColumnLayout());
  useEffect(() => {
    saveTrackColumnLayout(trackColumnLayout);
  }, [trackColumnLayout]);

  function updateFilters(patch: Partial<ExplorerFilters>) {
    onFiltersChange({ ...filters, ...patch });
  }

  return (
    <section className="deep-explorer" aria-labelledby="deep-explorer-title">
      <header className="deep-explorer__header">
        <div>
          <span className="deep-explorer-kicker">Deep Explorer</span>
          <h2 id="deep-explorer-title">Move through the whole library</h2>
          <p>Dense, bounded pages built for a million-track collection.</p>
        </div>
        <div className="deep-explorer__result" aria-live="polite">
          <strong>{formatCount(pageInfo.loaded)}</strong>
          <span>{view} loaded</span>
        </div>
      </header>

      <div className="deep-explorer-tabs" role="tablist" aria-label="Explorer views">
        {viewTabs.map((tab) => {
          const Icon = tab.icon;
          return (
            <button
              type="button"
              role="tab"
              id={`deep-explorer-tab-${tab.id}`}
              aria-controls={`deep-explorer-panel-${tab.id}`}
              aria-selected={view === tab.id}
              onClick={() => onViewChange(tab.id)}
              key={tab.id}
            >
              <Icon aria-hidden="true" />
              {tab.label}
            </button>
          );
        })}
      </div>

      <div className="deep-explorer-filters" aria-label="Explorer filters">
        {props.savedViewControl}
        {props.onCreatePlaylist && view !== "artists" && <>
          {addToPlaylist&&<button type="button" disabled={loadState!=="ready"||(view==="tracks"?selectedTrackKeys.size===0:selectedAlbumIds.size===0)} onClick={()=>addToPlaylist(view==="tracks"?{tracks:tracks.filter(t=>selectedTrackKeys.has(t.trackKey)),label:"Selected songs"}:{albumIds:albums.filter(a=>selectedAlbumIds.has(a.id)).map(a=>a.id),label:"Selected albums"})}>Add to playlist</button>}
          <button type="button" onClick={() => props.onCreatePlaylist?.(view === "tracks" ? { kind: "tracks", tracks: tracks.filter(t => selectedTrackKeys.has(t.trackKey)) } : { kind: "albums", albums: albums.filter(a => selectedAlbumIds.has(a.id)) }, false)} disabled={loadState !== "ready" || (view === "tracks" ? selectedTrackKeys.size === 0 : selectedAlbumIds.size === 0)}>Create playlist</button>
          <button type="button" onClick={() => props.onCreatePlaylist?.(view === "tracks" ? { kind: "tracks", tracks: [] } : { kind: "albums", albums: [] }, true)}>Create Smart playlist</button>
        </>}
        {onRequestRemoveAlbums && view === "albums" ? (() => {
          // Removed albums leave `albums`, so the count never includes an album that is already gone.
          const selectedAlbums = albums.filter((album) => selectedAlbumIds.has(album.id));
          return <button type="button" className="deep-explorer-remove-selected" disabled={loadState !== "ready" || albumMoveBusy || selectedAlbums.length === 0} onClick={() => onRequestRemoveAlbums(selectedAlbums)}>
            <FolderOutput aria-hidden="true" />{selectedAlbums.length > 1 ? `Remove ${selectedAlbums.length} albums` : "Remove album"}
          </button>;
        })() : null}
        {onRequestRenameAlbums && view === "albums" ? (() => {
          // Only albums with the rename icon; the rest are already named after their tags or cannot be checked.
          const misnamed = albums.filter((album) => selectedAlbumIds.has(album.id) && album.naming?.status === "misnamed");
          return <button type="button" className="deep-explorer-remove-selected deep-explorer-rename-selected" disabled={loadState !== "ready" || albumMoveBusy || misnamed.length === 0} title={selectedAlbumIds.size > 0 && misnamed.length === 0 ? "No selected album needs renaming" : "Rename the folders and files to match the tags (Ctrl+R)"} onClick={() => onRequestRenameAlbums(misnamed)}>
            <FolderPen aria-hidden="true" />{misnamed.length > 1 ? `Rename ${misnamed.length} albums` : "Rename album"}
          </button>;
        })() : null}
        <SortControl
          view={view}
          current={filters.sort}
          onChange={(sort) => updateFilters({ sort, ...(sort === "random" ? { randomSeed: nextRandomSortSeed(filters.randomSeed) } : {}) })}
        />
        {onClearFilters ? (
          <button type="button" className="deep-explorer-clear" onClick={onClearFilters}>
            <SlidersHorizontal aria-hidden="true" />Reset
          </button>
        ) : null}
      </div>

      <div
        className={`deep-explorer__body${view === "albums" && selectedAlbum ? " has-album-detail" : ""}`}
        id={`deep-explorer-panel-${view}`}
        role="tabpanel"
        aria-labelledby={`deep-explorer-tab-${view}`}
      >
        {loadState === "loading" ? (
          <ExplorerFeedback kind="loading" />
        ) : loadState === "error" ? (
          <ExplorerFeedback kind="error" message={errorMessage} onRetry={onRetry} />
        ) : resultCount === 0 ? (
          <ExplorerFeedback kind="empty" onClear={onClearFilters} />
        ) : view === "tracks" ? (
          <TrackTable
            tracks={tracks}
            selectedTrackId={selectedTrackId}
            currentTrackKey={currentTrackKey}
            playbackActive={playbackActive}
            busyTrackKeys={busyTrackKeys}
            onSelectTrack={onSelectTrack}
            onActivateTrack={onActivateTrack}
            onRatingChange={onRatingChange}
            onLoveChange={onLoveChange}
            multiSelectedTrackKeys={selectedTrackKeys}
            onSelectionGesture={selectTracks}
            chartRanks={trackChartRanks}
            columnLayout={trackColumnLayout}
            onColumnLayoutChange={setTrackColumnLayout}
            sort={filters.sort}
            onSortChange={(sort) => updateFilters({ sort, ...(sort === "random" ? { randomSeed: nextRandomSortSeed(filters.randomSeed) } : {}) })}
          />
        ) : view === "albums" ? (
          <AlbumGrid
            albums={albums}
            selectedAlbumId={selectedAlbumId}
            selectedAlbumIds={selectedAlbumIds}
            onSelectAlbum={selectOrToggleAlbum}
            onSelectionGesture={selectAlbums}
            detailAlbumId={detailAlbum?.id ?? null}
            chartRanks={albumChartRanks}
            onOpenArtistAlbums={onOpenArtistAlbums}
            detail={detailAlbum ? (
              <ContentTransition type="album-detail" name="expanded-album-detail" enter exit>
                <AlbumDetail
                  key={detailAlbum.id}
                  album={detailAlbum}
                  tracks={albumTracks}
                  tracksTruncated={albumTracksTruncated}
                  state={albumDetailState}
                  selectedTrackId={selectedTrackId}
                  currentTrackKey={currentTrackKey}
                  playbackActive={playbackActive}
                  busyTrackKeys={busyTrackKeys}
                  onClose={() => selectOrToggleAlbum(null)}
                  onSelectTrack={onSelectTrack}
                  onActivateTrack={onActivateTrack}
                  onRetry={onRetry}
                  onRatingChange={onRatingChange}
                  onLoveChange={onLoveChange}
                  onDeleteTracks={onDeleteTracks}
                  onRequestRemoveAlbum={onRequestRemoveAlbum}
                  onRequestMoveToInbox={onRequestMoveToInbox}
                  onRequestAutoTag={onRequestAutoTag}
                  onRequestRename={onRequestRename}
                  albumMoveBusy={albumMoveBusy}
                  onSelectionChange={onSelectionChange}
                  trackChartRanks={trackChartRanks}
                  onOpenArtistAlbums={onOpenArtistAlbums}
                  albumChartRanks={albumChartRanks}
                />
              </ContentTransition>
            ) : null}
          />
        ) : (
          <ArtistList artists={artists} selectedArtistId={selectedArtistId} onSelectArtist={onSelectArtist} />
        )}
        {loadState === "ready" && resultCount > 0 && pageInfo.hasMore && onLoadMore ? (
          <div className="deep-explorer-load-sentinel" ref={loadMoreSentinelRef} aria-hidden="true" />
        ) : null}
      </div>

      {loadState === "ready" && resultCount > 0 ? (
        <footer className="deep-explorer-pagination">
          <span>
            Loaded <strong>{formatCount(pageInfo.loaded)}</strong>{pageInfo.hasMore ? " · more available" : ""}
          </span>
          {pageInfo.hasMore && onLoadMore ? (
            <span className="deep-explorer-pagination__loading" aria-live="polite">
              {pageInfo.isLoadingMore ? <><LoaderCircle className="is-spinning" aria-hidden="true" />Loading next 50…</> : "Scroll for the next 50"}
            </span>
          ) : (
            <span className="deep-explorer-pagination__end">End of this result set</span>
          )}
        </footer>
      ) : null}
    </section>
  );
}
