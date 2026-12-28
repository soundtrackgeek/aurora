import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { Artist, Track } from "../../library";
import {
  DeepExplorer,
  type DeepExplorerProps,
  type ExplorerAlbum,
  type ExplorerFilters,
} from "./DeepExplorer";
import { resolveExplorerAlbumInspectorContext } from "./inspectorContext";
import { RememberedPage } from "../navigation/RememberedPage";

const tracks: Track[] = [
  {
    id: "track-1",
    trackKey: "file:track-1",
    albumId: "album-1",
    title: "Signal One",
    artist: "Aurora Lines",
    album: "Night Geometry",
    originalYear: 1985,
    releaseYear: null,
    rating: 5,
    loved: true,
    loveState: "loved",
    tagSyncState: null,
    canUndoTagEdit: false,
    durationSeconds: 243,
    genre: "Synthwave",
    playCount: 84,
    trackNumber: 1,
  },
  {
    id: "track-2",
    trackKey: "file:track-2",
    albumId: "album-1",
    title: "Second Light",
    artist: "Aurora Lines",
    album: "Night Geometry",
    originalYear: 2023,
    releaseYear: 2024,
    rating: null,
    loved: false,
    loveState: "neutral",
    tagSyncState: null,
    canUndoTagEdit: false,
    durationSeconds: 198,
    genre: "Synthwave",
    playCount: null,
    trackNumber: 2,
  },
];

const artists: Artist[] = [
  { id: "artist-1", name: "Aurora Lines", trackCount: 28, albumCount: 3, playCount: 512, lastPlayedAtMs: 1_777_680_540_000 },
];

const albums: ExplorerAlbum[] = [
  {
    id: "album-1",
    title: "Night Geometry",
    artist: "Aurora Lines",
    originalYear: 1985,
    releaseYear: 2024,
    publisher: "EMI Records",
    originCountryCode: "NO",
    originCountryName: "Norway",
    rating: 4.33,
    totalTracks: 12,
    durationSeconds: 2_844,
    genre: "Synthwave",
    lovedTracks: 4,
    ratedTracks: 9,
    albumScore: 412.49,
  },
];

const filters: ExplorerFilters = {
  query: "",
  rating: "all",
  love: "all",
  yearFrom: null,
  yearTo: null,
  yearBasis: "original",
  yearMissing: false,
  genre: null,
  artist: null,
  sort: "newest",
};

afterEach(cleanup);

function explorerProps(overrides: Partial<DeepExplorerProps> = {}): DeepExplorerProps {
  return {
    view: "tracks",
    filters,
    tracks,
    albums,
    artists,
    selectedTrackId: null,
    selectedAlbumId: null,
    selectedArtistId: null,
    albumTracks: [],
    loadState: "ready",
    pageInfo: { loaded: 2, hasMore: true, isLoadingMore: false },
    onViewChange: vi.fn(),
    onFiltersChange: vi.fn(),
    onSelectTrack: vi.fn(),
    onSelectAlbum: vi.fn(),
    onSelectArtist: vi.fn(),
    onOpenArtistAlbums: vi.fn(),
    ...overrides,
  };
}

describe("DeepExplorer", () => {
  it.each(["tracks", "albums"] as const)("offers Random and reshuffles the %s view on reselection", (view) => {
    const onFiltersChange = vi.fn();
    const props = explorerProps({ view, onFiltersChange });
    const { rerender } = render(<DeepExplorer {...props} />);
    fireEvent.click(screen.getByRole("button", { name: /^Sort:/ }));
    fireEvent.click(screen.getByRole("menuitemradio", { name: "Random" }));
    const shuffled = onFiltersChange.mock.lastCall![0] as ExplorerFilters;
    expect(shuffled).toEqual({ ...filters, sort: "random", randomSeed: expect.any(Number) });
    rerender(<DeepExplorer {...props} filters={shuffled} />);
    fireEvent.click(screen.getByRole("button", { name: "Sort: Random" }));
    expect(screen.getByRole("menuitemradio", { name: "Random" })).toHaveAttribute("aria-checked", "true");
    fireEvent.click(screen.getByRole("menuitemradio", { name: "Random" }));
    expect(onFiltersChange.mock.lastCall![0].sort).toBe("random");
    expect(onFiltersChange.mock.lastCall![0].randomSeed).not.toBe(shuffled.randomSeed);
  });

  it("retains multi-selection when a remembered page resumes its effects", () => {
    const props = explorerProps();
    const { rerender } = render(<RememberedPage active><DeepExplorer {...props} /></RememberedPage>);
    fireEvent.click(screen.getByRole("row", { name: /Signal One/ }));
    fireEvent.click(screen.getByRole("row", { name: /Second Light/ }), { shiftKey: true });
    rerender(<RememberedPage active={false}><DeepExplorer {...props} view="albums" filters={{ ...props.filters, query: "another page" }} /></RememberedPage>);
    rerender(<RememberedPage active><DeepExplorer {...props} /></RememberedPage>);
    expect(screen.getByRole("row", { name: /Signal One/ })).toHaveAttribute("aria-selected", "true");
    expect(screen.getByRole("row", { name: /Second Light/ })).toHaveAttribute("aria-selected", "true");
    rerender(<RememberedPage active><DeepExplorer {...props} filters={{ ...props.filters, query: "new search" }} /></RememberedPage>);
    expect(screen.getByRole("row", { name: /Signal One/ })).toHaveAttribute("aria-selected", "false");
  });

  it("removes closed details immediately and never retains a stale closing copy", () => {
    const props = explorerProps({ view: "albums", selectedAlbumId: "album-1", albumTracks: tracks });
    const { rerender } = render(<DeepExplorer {...props} />);
    fireEvent.click(screen.getByRole("button", { name: "Close album details" }));
    expect(props.onSelectAlbum).toHaveBeenCalledWith(null);
    rerender(<DeepExplorer {...props} selectedAlbumId={null} albumTracks={[]} />);
    expect(screen.queryByRole("complementary", { name: "Night Geometry album details" })).not.toBeInTheDocument();
    rerender(<DeepExplorer {...props} />);
    expect(screen.getAllByRole("complementary", { name: "Night Geometry album details" })).toHaveLength(1);
  });

  it("marks misnamed albums on the cover and offers the rename in their details", () => {
    const misnamed: ExplorerAlbum = {
      ...albums[0],
      naming: { status: "misnamed", issues: ["Folder should be “Aurora Lines - Night Geometry (1985)”"] },
    };
    const unchecked: ExplorerAlbum = {
      ...albums[0], id: "album-2", title: "Untagged", naming: { status: "unchecked", reason: "Add Year tags to check the album's naming." },
    };
    const organized: ExplorerAlbum = { ...albums[0], id: "album-3", title: "Tidy", naming: { status: "organized" } };
    const onRequestRename = vi.fn();
    render(<DeepExplorer {...explorerProps({
      view: "albums", albums: [misnamed, unchecked, organized], selectedAlbumId: "album-1", albumTracks: tracks, onRequestRename,
    })} />);
    const marks = screen.getAllByRole("img", { name: /^(Not named|Naming not checked)/ });
    expect(marks).toHaveLength(2);
    expect(marks[0]).toHaveAttribute("title", "Not named after its tags:\nFolder should be “Aurora Lines - Night Geometry (1985)”");
    expect(marks[1]).toHaveAttribute("title", "Naming not checked: Add Year tags to check the album's naming.");
    fireEvent.click(screen.getByRole("button", { name: "Rename to match tags" }));
    expect(onRequestRename).toHaveBeenCalledWith(misnamed);
  });

  it("offers no rename for an album already named after its tags", () => {
    const organized: ExplorerAlbum = { ...albums[0], naming: { status: "organized" } };
    render(<DeepExplorer {...explorerProps({
      view: "albums", albums: [organized], selectedAlbumId: "album-1", albumTracks: tracks, onRequestRename: vi.fn(),
    })} />);
    expect(screen.queryByRole("button", { name: "Rename to match tags" })).not.toBeInTheDocument();
    expect(screen.queryByRole("img", { name: /Not named/ })).not.toBeInTheDocument();
  });

  it("shows the listener's registered plays in the Songs Plays column, not Last.fm scrobbles", () => {
    const played = { ...tracks[0], playCount: 987_654, registeredPlays: 7 };
    const unplayed = { ...tracks[0], id: "track-9", trackKey: "file:track-9", title: "Never Played", playCount: 123_456, registeredPlays: 0 };
    render(<DeepExplorer {...explorerProps({ tracks: [played, unplayed] })} />);
    const playsIndex = screen.getAllByRole("columnheader").findIndex((header) => /^pl/i.test(header.textContent ?? ""));
    const playsCell = (title: RegExp) => within(screen.getByRole("row", { name: title })).getAllByRole("cell")[playsIndex];
    expect(playsCell(/Signal One/)).toHaveTextContent(/^7$/);
    expect(playsCell(/Never Played/)).toHaveTextContent(/^0$/);
    expect(screen.queryByText(/987/)).not.toBeInTheDocument();
  });

  it("shows total plays and the latest play timestamp for artists with history", () => {
    const noHistoryArtist: Artist = {
      id: "artist-2",
      name: "Silent Orbit",
      trackCount: 4,
      albumCount: 1,
      playCount: null,
      lastPlayedAtMs: null,
    };
    render(<DeepExplorer {...explorerProps({ view: "artists", artists: [...artists, noHistoryArtist] })} />);

    const artistRow = screen.getByRole("button", { name: /Aurora Lines/ });
    expect(artistRow).toHaveTextContent("512 plays");
    expect(artistRow).toHaveTextContent("Last played");
    expect(artistRow).not.toHaveTextContent("No play history");
    expect(screen.getByRole("button", { name: /Silent Orbit/ })).toHaveTextContent("No play history");
  });

  it("keeps album, track, and artist inspector context on the selected album", () => {
    const staleTrack: Track = {
      ...tracks[0],
      id: "stale-track",
      trackKey: "file:stale-track",
      albumId: "another-album",
      artist: "Another Artist",
      album: "Another Album",
    };

    expect(resolveExplorerAlbumInspectorContext(albums, "album-1", tracks, staleTrack)).toEqual({
      album: albums[0],
      track: tracks[0],
      artistName: "Aurora Lines",
    });
    expect(resolveExplorerAlbumInspectorContext(albums, "album-1", [], staleTrack)).toEqual({
      album: albums[0],
      track: null,
      artistName: "Aurora Lines",
    });
  });

  it("uses the selected track artist for the Artist inspector", () => {
    const soundtrackTrack: Track = {
      ...tracks[1],
      artist: "Mark Mancina",
      displayArtist: "Billy Idol",
      album: "Speed",
    };

    expect(resolveExplorerAlbumInspectorContext(
      albums,
      "album-1",
      [tracks[0], soundtrackTrack],
      soundtrackTrack,
    )).toEqual({
      album: albums[0],
      track: soundtrackTrack,
      artistName: "Billy Idol",
    });
  });

  it.each(["tracks", "albums", "artists"] as const)("keeps only Sort and Reset in the %s filter bar", (view) => {
    const onClearFilters = vi.fn();
    render(<DeepExplorer {...explorerProps({ view, onClearFilters })} />);

    const filterBar = screen.getByLabelText("Explorer filters");
    expect(filterBar).toHaveTextContent("Sort");
    expect(filterBar).toHaveTextContent("Reset");
    expect(filterBar.querySelectorAll("select")).toHaveLength(0);
    expect(filterBar.querySelectorAll("input")).toHaveLength(0);
    expect(screen.getByRole("button", { name: /^Sort:/ })).toBeVisible();
    fireEvent.click(screen.getByRole("button", { name: "Reset" }));
    expect(onClearFilters).toHaveBeenCalledOnce();
  });

  it("heads each group: of songs once, where the group changes", () => {
    const grouped = [
      { ...tracks[0], catalogGroup: { key: "0synthwave", label: "Synthwave" } },
      { ...tracks[1], catalogGroup: { key: "0synthwave", label: "Synthwave" } },
      { ...tracks[0], id: "track-3", trackKey: "file:track-3", title: "Third", catalogGroup: { key: "1", label: "No genre" } },
    ];
    render(<DeepExplorer {...explorerProps({ tracks: grouped })} />);

    expect(screen.getAllByRole("row", { name: "Synthwave" })).toHaveLength(1);
    expect(screen.getAllByRole("row", { name: "No genre" })).toHaveLength(1);
    const rows = screen.getAllByRole("row").map((row) => row.textContent ?? "");
    expect(rows.findIndex((row) => row === "No genre")).toBeGreaterThan(rows.findIndex((row) => row.includes("Second Light")));
  });

  it("starts each album group: on a new row under its heading", () => {
    const grouped: ExplorerAlbum[] = [
      { ...albums[0], catalogGroup: { key: "0norway", label: "Norway" } },
      { ...albums[0], id: "album-2", title: "Second", catalogGroup: { key: "0sweden", label: "Sweden" } },
    ];
    const { container } = render(<DeepExplorer {...explorerProps({ view: "albums", albums: grouped })} />);

    expect(screen.getByRole("heading", { name: "Norway" })).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "Sweden" })).toBeInTheDocument();
    expect(container.querySelectorAll(".deep-explorer-album-row")).toHaveLength(2);
  });

  it("renders Year without substituting Release Year", () => {
    render(<DeepExplorer {...explorerProps()} />);

    expect(screen.getByRole("row", { name: /Signal One/ })).toHaveTextContent("1985");
    expect(screen.getByRole("row", { name: /Second Light/ })).toHaveTextContent("2023");
  });

  it("keeps the active sort clickable after another choice is hovered, then reverses it", () => {
    const onViewChange = vi.fn();
    const onFiltersChange = vi.fn();
    const { rerender } = render(<DeepExplorer {...explorerProps({ onViewChange, onFiltersChange })} />);

    fireEvent.click(screen.getByRole("tab", { name: "Albums" }));
    expect(onViewChange).toHaveBeenCalledWith("albums");

    fireEvent.click(screen.getByRole("button", { name: "Sort: Added · newest" }));
    fireEvent.click(screen.getByRole("menuitemradio", { name: "Artist · A–Z" }));
    expect(onFiltersChange).toHaveBeenLastCalledWith({ ...filters, sort: "artistAsc" });

    rerender(<DeepExplorer {...explorerProps({ filters: { ...filters, sort: "artistAsc" }, onViewChange, onFiltersChange })} />);
    fireEvent.click(screen.getByRole("button", { name: "Sort: Artist · A–Z" }));
    fireEvent.mouseEnter(screen.getByRole("menuitemradio", { name: "Title · A–Z" }));
    const activeArtistSort = screen.getByRole("menuitemradio", { name: "Artist · A–Z" });
    expect(activeArtistSort).toBeEnabled();
    fireEvent.click(activeArtistSort);
    expect(onFiltersChange).toHaveBeenLastCalledWith({ ...filters, sort: "artistDesc" });

    rerender(<DeepExplorer {...explorerProps({ filters: { ...filters, sort: "yearDesc" }, onViewChange, onFiltersChange })} />);
    fireEvent.click(screen.getByRole("button", { name: "Sort: Year · newest" }));
    fireEvent.click(screen.getByRole("menuitemradio", { name: "Year · newest" }));
    expect(onFiltersChange).toHaveBeenLastCalledWith({ ...filters, sort: "yearAsc" });
  });

  it("offers added order for albums and reverses it to oldest", () => {
    const onFiltersChange = vi.fn();
    render(<DeepExplorer {...explorerProps({ view: "albums", onFiltersChange })} />);

    fireEvent.click(screen.getByRole("button", { name: "Sort: Added · newest" }));
    expect(screen.getByRole("menuitemradio", { name: "Added · newest" })).toBeVisible();
    fireEvent.click(screen.getByRole("menuitemradio", { name: "Added · newest" }));

    expect(onFiltersChange).toHaveBeenLastCalledWith({ ...filters, sort: "oldest" });
  });

  it("supports arrow-key selection and Enter activation in track rows", () => {
    const onSelectTrack = vi.fn();
    const onActivateTrack = vi.fn();
    render(<DeepExplorer {...explorerProps({ onSelectTrack, onActivateTrack })} />);

    const firstRow = screen.getByRole("row", { name: /Signal One/ });
    const secondRow = screen.getByRole("row", { name: /Second Light/ });
    firstRow.focus();
    fireEvent.keyDown(firstRow, { key: "ArrowDown" });
    expect(onSelectTrack).toHaveBeenLastCalledWith(tracks[1]);
    expect(secondRow).toHaveFocus();

    fireEvent.keyDown(secondRow, { key: "Enter" });
    expect(onActivateTrack).toHaveBeenCalledWith(tracks[1]);
  });

  it("uses Windows Ctrl and Shift selection in the main track list", () => {
    const onSelectionChange = vi.fn();
    render(<DeepExplorer {...explorerProps({ onSelectionChange })} />);

    const firstRow = screen.getByRole("row", { name: /Signal One/ });
    const secondRow = screen.getByRole("row", { name: /Second Light/ });
    fireEvent.click(firstRow);
    fireEvent.click(secondRow, { shiftKey: true });
    expect(firstRow).toHaveAttribute("aria-selected", "true");
    expect(secondRow).toHaveAttribute("aria-selected", "true");
    expect(onSelectionChange).toHaveBeenLastCalledWith({ kind: "tracks", tracks });

    fireEvent.click(firstRow, { ctrlKey: true });
    expect(firstRow).toHaveAttribute("aria-selected", "false");
    expect(secondRow).toHaveAttribute("aria-selected", "true");
    expect(onSelectionChange).toHaveBeenLastCalledWith({ kind: "tracks", tracks: [tracks[1]] });
  });

  it("renders album detail under the selected cover row and closes it when the cover is clicked again", () => {
    const onSelectAlbum = vi.fn();
    const onSelectTrack = vi.fn();
    render(
      <DeepExplorer
        {...explorerProps({
          view: "albums",
          selectedAlbumId: "album-1",
          albumTracks: tracks,
          onSelectAlbum,
          onSelectTrack,
          pageInfo: { loaded: 1, hasMore: false, isLoadingMore: false },
        })}
      />,
    );

    expect(screen.getAllByLabelText("Night Geometry cover")).toHaveLength(2);
    const albumButton = screen.getByRole("button", { expanded: true });
    const albumRow = albumButton.closest(".deep-explorer-album-row");
    expect(albumRow).not.toBeNull();
    expect(within(albumRow as HTMLElement).getByRole("complementary", { name: "Night Geometry album details" })).toBeInTheDocument();
    expect(within(albumRow as HTMLElement).getAllByRole("img", { name: "Norway origin country" })).toHaveLength(2);
    fireEvent.click(albumButton);
    expect(onSelectAlbum).toHaveBeenCalledWith(null);
  });

  it("keeps album charts on their own card row before rating", () => {
    render(<DeepExplorer {...explorerProps({
      view: "albums",
      albumChartRanks: {
        "album-1": [{ source: "billboard", label: "Billboard", shortLabel: "US", rank: 1 }],
      },
      pageInfo: { loaded: 1, hasMore: false, isLoadingMore: false },
    })} />);

    const albumButton = screen.getByRole("button", { name: /Night Geometry/ });
    const lengthRow = albumButton.querySelector(".deep-explorer-album__length");
    const chartRow = albumButton.querySelector(".deep-explorer-album__charts");
    const ratingRow = albumButton.querySelector(".deep-explorer-album__metrics");
    expect(chartRow?.previousElementSibling).toBe(lengthRow);
    expect(chartRow?.nextElementSibling).toBe(ratingRow);
  });

  it("uses Windows Ctrl and Shift selection in the album grid", () => {
    const extraAlbums = [
      ...albums,
      { ...albums[0], id: "album-2", title: "Electric Dawn" },
      { ...albums[0], id: "album-3", title: "Violet Static" },
    ];
    const onSelectionChange = vi.fn();
    render(<DeepExplorer {...explorerProps({
      view: "albums",
      albums: extraAlbums,
      onSelectionChange,
      pageInfo: { loaded: 3, hasMore: false, isLoadingMore: false },
    })} />);

    const first = screen.getByRole("button", { name: /Night Geometry/ });
    const third = screen.getByRole("button", { name: /Violet Static/ });
    fireEvent.click(first);
    fireEvent.click(third, { shiftKey: true });
    expect(first).toHaveAttribute("aria-pressed", "true");
    expect(third).toHaveAttribute("aria-pressed", "true");
    expect(onSelectionChange).toHaveBeenLastCalledWith({ kind: "albums", albums: extraAlbums });

    fireEvent.click(first, { ctrlKey: true });
    expect(first).toHaveAttribute("aria-pressed", "false");
    expect(onSelectionChange).toHaveBeenLastCalledWith({ kind: "albums", albums: extraAlbums.slice(1) });
  });

  it("renames only the misnamed albums in the selection from the toolbar", () => {
    const misnamed = { status: "misnamed" as const, issues: ["Folder should be renamed"] };
    const namedAlbums = [
      albums[0],
      { ...albums[0], id: "album-2", title: "Electric Dawn" },
      { ...albums[0], id: "album-3", title: "Violet Static" },
    ].map((album, index) => ({ ...album, naming: index === 1 ? { status: "organized" as const } : misnamed }));
    const onRequestRenameAlbums = vi.fn();
    render(<DeepExplorer {...explorerProps({
      view: "albums",
      albums: namedAlbums,
      onRequestRenameAlbums,
      pageInfo: { loaded: 3, hasMore: false, isLoadingMore: false },
    })} />);
    expect(screen.getByRole("button", { name: "Rename album" })).toBeDisabled();

    fireEvent.click(screen.getByRole("button", { name: /Night Geometry/ }));
    fireEvent.click(screen.getByRole("button", { name: /Violet Static/ }), { shiftKey: true });
    fireEvent.click(screen.getByRole("button", { name: "Rename 2 albums" }));
    expect(onRequestRenameAlbums).toHaveBeenCalledWith([namedAlbums[0], namedAlbums[2]]);

    fireEvent.click(screen.getByRole("button", { name: /Night Geometry/ }), { ctrlKey: true });
    fireEvent.click(screen.getByRole("button", { name: /Violet Static/ }), { ctrlKey: true });
    const button = screen.getByRole("button", { name: "Rename album" });
    expect(button).toBeDisabled();
    expect(button).toHaveAttribute("title", "No selected album needs renaming");
  });

  it("shows each track's display artist beside its title in album detail", () => {
    const soundtrackTrack: Track = {
      ...tracks[0],
      artist: "Various Artists",
      displayArtist: "Andrea & Hot Mink",
    };
    render(
      <DeepExplorer
        {...explorerProps({
          view: "albums",
          selectedAlbumId: albums[0].id,
          albumTracks: [soundtrackTrack],
          pageInfo: { loaded: 1, hasMore: false, isLoadingMore: false },
        })}
      />,
    );

    const albumDetail = screen.getByRole("complementary", { name: "Night Geometry album details" });
    expect(within(albumDetail).getByText("[Andrea & Hot Mink]")).toBeVisible();
    expect(within(albumDetail).queryByText("[Various Artists]")).not.toBeInTheDocument();
  });

  it("shows track numbers and durations before rating in album detail", () => {
    render(
      <DeepExplorer
        {...explorerProps({
          view: "albums",
          selectedAlbumId: albums[0].id,
          albumTracks: tracks,
          pageInfo: { loaded: 1, hasMore: false, isLoadingMore: false },
        })}
      />,
    );

    const albumTracks = within(screen.getByRole("grid", { name: "Album tracks" }));
    expect(albumTracks.getByRole("columnheader", { name: "Track" })).toBeVisible();
    expect(albumTracks.queryByRole("columnheader", { name: "Year" })).not.toBeInTheDocument();
    expect(albumTracks.getByText("01")).toBeVisible();
    expect(albumTracks.getByText("02")).toBeVisible();
    expect(albumTracks.getByRole("columnheader", { name: "Time" })).toHaveClass("deep-explorer-table__time");
    expect(albumTracks.getByText("4:03")).toHaveClass("deep-explorer-table__time");
    expect(albumTracks.getByText("3:18")).toHaveClass("deep-explorer-table__time");
    const trackHeader = albumTracks.getByRole("columnheader", { name: "Track" });
    const timeHeader = albumTracks.getByRole("columnheader", { name: "Time" });
    const ratingHeader = albumTracks.getByRole("columnheader", { name: "Rating" });
    expect(trackHeader.compareDocumentPosition(timeHeader) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    expect(timeHeader.compareDocumentPosition(ratingHeader) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  });

  it("marks the three album tracks with the highest available Last.fm popularity", () => {
    const popularityTracks = [
      { ...tracks[0], id: "track-1", trackKey: "file:track-1", title: "First", playCount: 84, lastFmAlbumRank: null },
      { ...tracks[0], id: "track-2", trackKey: "file:track-2", title: "Second", playCount: 210, lastFmAlbumRank: 1 },
      { ...tracks[0], id: "track-3", trackKey: "file:track-3", title: "Third", playCount: null },
      { ...tracks[0], id: "track-4", trackKey: "file:track-4", title: "Fourth", playCount: 109, lastFmAlbumRank: 2 },
      { ...tracks[0], id: "track-5", trackKey: "file:track-5", title: "Fifth", playCount: 97, lastFmAlbumRank: 3 },
    ];
    render(
      <DeepExplorer
        {...explorerProps({
          view: "albums",
          selectedAlbumId: albums[0].id,
          albumTracks: popularityTracks,
          pageInfo: { loaded: 1, hasMore: false, isLoadingMore: false },
        })}
      />,
    );

    const albumTracks = within(screen.getByRole("grid", { name: "Album tracks" }));
    expect(albumTracks.getAllByLabelText(/of this album's top 3 Last.fm tracks/)).toHaveLength(3);
    expect(albumTracks.getByRole("row", { name: /Second/ })).toHaveTextContent("🔥");
    expect(albumTracks.getByRole("row", { name: /Fourth/ })).toHaveTextContent("🔥");
    expect(albumTracks.getByRole("row", { name: /Fifth/ })).toHaveTextContent("🔥");
    expect(albumTracks.getByRole("row", { name: /First/ })).not.toHaveTextContent("🔥");
    expect(albumTracks.getByRole("row", { name: /Third/ })).not.toHaveTextContent("🔥");
  });

  it("marks tracks that were officially released as singles with a disc and the single's details", () => {
    const singleTracks = [
      { ...tracks[0], id: "track-1", trackKey: "file:track-1", title: "First", officialSingle: { title: "First (Radio Edit)", year: 1991 } },
      { ...tracks[0], id: "track-2", trackKey: "file:track-2", title: "Second", officialSingle: { title: "Second", year: null } },
      { ...tracks[0], id: "track-3", trackKey: "file:track-3", title: "Third", officialSingle: null },
    ];
    render(
      <DeepExplorer
        {...explorerProps({
          view: "albums",
          selectedAlbumId: albums[0].id,
          albumTracks: singleTracks,
          pageInfo: { loaded: 1, hasMore: false, isLoadingMore: false },
        })}
      />,
    );

    const albumTracks = within(screen.getByRole("grid", { name: "Album tracks" }));
    expect(albumTracks.getAllByRole("img", { name: /Official single/ })).toHaveLength(2);
    expect(albumTracks.getByRole("img", { name: "Official single: First (Radio Edit) (1991)" })).toHaveTextContent("💿");
    expect(albumTracks.getByRole("img", { name: "Official single: Second" })).toBeInTheDocument();
    expect(albumTracks.getByRole("row", { name: /Third/ })).not.toHaveTextContent("💿");
  });

  it("shows Rank in green only once every track of the album is rated", () => {
    const partial: ExplorerAlbum = { ...albums[0], yearRank: 3 };
    const { rerender } = render(<DeepExplorer {...explorerProps({ view: "albums", albums: [partial] })} />);
    const rank = () => document.querySelector(".deep-explorer-album__metrics .deep-explorer-album-rank");
    expect(rank()).toHaveTextContent("Rank 3");
    expect(rank()).not.toHaveClass("is-complete");
    expect(rank()).toHaveAttribute("title", expect.stringContaining("provisional"));

    rerender(<DeepExplorer {...explorerProps({ view: "albums", albums: [{ ...partial, ratedTracks: partial.totalTracks }] })} />);
    expect(rank()).toHaveClass("is-complete");
    expect(rank()).toHaveAttribute("title", expect.not.stringContaining("provisional"));
  });

  it("shows circled artist rank on the cover: hidden when unrated, white when partial, green when complete", () => {
    const unrated: ExplorerAlbum = { ...albums[0], ratedTracks: 0, artistRank: null };
    const { rerender } = render(<DeepExplorer {...explorerProps({ view: "albums", albums: [unrated] })} />);
    const badge = () => document.querySelector(".deep-explorer-album-artwork .deep-explorer-album-artist-rank");
    expect(badge()).toBeNull();

    const partial: ExplorerAlbum = { ...albums[0], ratedTracks: 3, artistRank: 2 };
    rerender(<DeepExplorer {...explorerProps({ view: "albums", albums: [partial] })} />);
    expect(badge()).toHaveTextContent("2");
    expect(badge()).not.toHaveClass("is-complete");
    expect(badge()).toHaveAttribute("title", expect.stringContaining("provisional"));

    rerender(<DeepExplorer {...explorerProps({ view: "albums", albums: [{ ...partial, ratedTracks: partial.totalTracks }] })} />);
    expect(badge()).toHaveTextContent("2");
    expect(badge()).toHaveClass("is-complete");
    expect(badge()).toHaveAttribute("title", expect.not.stringContaining("provisional"));
  });

  it("shows two-decimal Album Rating and Album Score together on album cards and detail", () => {
    render(
      <DeepExplorer
        {...explorerProps({
          view: "albums",
          filters: { ...filters, rating: 4.5, sort: "ratingDesc" },
          selectedAlbumId: albums[0].id,
          pageInfo: { loaded: 1, hasMore: false, isLoadingMore: false },
        })}
      />,
    );

    expect(screen.getAllByLabelText("Album rating 4.33 out of 5 stars")).toHaveLength(2);
    expect(document.querySelectorAll(".deep-explorer-album-rating__star.is-half")).toHaveLength(2);
    // The card shows only the stars, beside the track count and length, so Score and Rank fit on their own line.
    expect(document.querySelector(".deep-explorer-album__length .deep-explorer-album-rating")).not.toHaveTextContent("4.33");
    expect(document.querySelector(".deep-explorer-album__metrics .deep-explorer-album-rating")).toBeNull();
    expect(document.querySelector(".deep-explorer-album-score .deep-explorer-album-rating")).toHaveTextContent("4.33");
    expect(screen.getByText("Score 412.49")).toBeInTheDocument();
    expect(screen.getByText("Album Score 412.49")).toBeInTheDocument();
    expect(screen.getByText((_, element) => (
      element?.classList.contains("deep-explorer-album__metadata") === true
      && element.textContent?.replace(/\s+/g, " ").trim() === "1985 · Synthwave · EMI Records"
    ))).toBeVisible();
    expect(screen.getByText((_, element) => (
      element?.classList.contains("deep-explorer-album__length") === true
      && element.textContent?.replace(/\s+/g, " ").trim() === "12 tracks · 47:24 ·"
    ))).toBeVisible();
    const albumDetail = screen.getByRole("complementary", { name: "Night Geometry album details" });
    expect(within(albumDetail).getByText((_, element) => (
      element?.classList.contains("deep-explorer-album-publisher") === true
      && element.textContent?.replace(/\s+/g, " ").trim() === "Synthwave — EMI Records"
    ))).toBeVisible();
  });

  it("requires confirmation before deleting an album track", async () => {
    const onDeleteTracks = vi.fn().mockResolvedValue(undefined);
    render(
      <DeepExplorer
        {...explorerProps({
          view: "albums",
          selectedAlbumId: albums[0].id,
          albumTracks: tracks,
          onDeleteTracks,
          pageInfo: { loaded: 1, hasMore: false, isLoadingMore: false },
        })}
      />,
    );

    fireEvent.click(screen.getByRole("button", { name: "Delete Signal One" }));
    const dialog = screen.getByRole("alertdialog", { name: "Delete “Signal One”?" });
    expect(dialog).toHaveTextContent("permanently deletes the MP3 from disk");
    expect(dialog).toHaveTextContent("record one deleted track in Updates");
    expect(onDeleteTracks).not.toHaveBeenCalled();

    fireEvent.click(within(dialog).getByRole("button", { name: "Delete track" }));
    await waitFor(() => expect(onDeleteTracks).toHaveBeenCalledWith([tracks[0]]));
    await waitFor(() => expect(screen.queryByRole("alertdialog")).not.toBeInTheDocument());
  });

  it("supports Ctrl toggles and Shift ranges for bulk album-track deletion", async () => {
    const onDeleteTracks = vi.fn().mockResolvedValue(undefined);
    render(
      <DeepExplorer
        {...explorerProps({
          view: "albums",
          selectedAlbumId: albums[0].id,
          albumTracks: tracks,
          onDeleteTracks,
          pageInfo: { loaded: 1, hasMore: false, isLoadingMore: false },
        })}
      />,
    );

    const firstRow = screen.getByRole("row", { name: /Signal One/ });
    const secondRow = screen.getByRole("row", { name: /Second Light/ });
    fireEvent.click(firstRow);
    fireEvent.click(secondRow, { shiftKey: true });
    expect(firstRow).toHaveAttribute("aria-selected", "true");
    expect(secondRow).toHaveAttribute("aria-selected", "true");
    fireEvent.click(secondRow, { ctrlKey: true });
    expect(secondRow).toHaveAttribute("aria-selected", "false");
    fireEvent.click(secondRow, { ctrlKey: true });
    expect(firstRow).toHaveAttribute("aria-selected", "true");
    expect(secondRow).toHaveAttribute("aria-selected", "true");
    expect(screen.getByText("2 tracks selected")).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "Delete selected" }));
    const dialog = screen.getByRole("alertdialog", { name: "Delete 2 selected tracks?" });
    fireEvent.click(within(dialog).getByRole("button", { name: "Delete 2 tracks" }));
    await waitFor(() => expect(onDeleteTracks).toHaveBeenCalledWith(tracks));
  });

  it("marks the current playback track independently from the selected row", () => {
    render(
      <DeepExplorer
        {...explorerProps({
          view: "albums",
          selectedAlbumId: albums[0].id,
          selectedTrackId: tracks[0].id,
          currentTrackKey: tracks[1].trackKey,
          playbackActive: true,
          albumTracks: tracks,
          pageInfo: { loaded: 1, hasMore: false, isLoadingMore: false },
        })}
      />,
    );

    const selectedRow = screen.getByRole("row", { name: /Signal One/ });
    const playingRow = screen.getByRole("row", { name: /Second Light/ });
    expect(selectedRow).toHaveAttribute("aria-selected", "true");
    expect(selectedRow).not.toHaveAttribute("aria-current");
    expect(playingRow).toHaveAttribute("aria-current", "true");
    expect(playingRow).toHaveTextContent("Currently playing");
  });

  it("loads the next bounded page when the scroll sentinel enters view", () => {
    const onLoadMore = vi.fn();
    const onRetry = vi.fn();
    let intersect: (entries: IntersectionObserverEntry[]) => void = () => undefined;
    const observe = vi.fn();
    const disconnect = vi.fn();
    vi.stubGlobal("IntersectionObserver", vi.fn(function (callback: IntersectionObserverCallback) {
      intersect = (entries) => callback(entries, {} as IntersectionObserver);
      return { observe, disconnect, unobserve: vi.fn(), takeRecords: () => [], root: null, rootMargin: "", thresholds: [] };
    }));
    const { rerender } = render(<DeepExplorer {...explorerProps({ onLoadMore })} />);

    expect(screen.queryByRole("button", { name: "Load 50 more" })).not.toBeInTheDocument();
    expect(screen.getByText("Scroll for the next 50")).toBeInTheDocument();
    expect(observe).toHaveBeenCalledOnce();
    intersect([{ isIntersecting: true } as IntersectionObserverEntry]);
    expect(onLoadMore).toHaveBeenCalledOnce();

    intersect([{ isIntersecting: true } as IntersectionObserverEntry]);
    expect(onLoadMore).toHaveBeenCalledOnce();

    rerender(<DeepExplorer {...explorerProps({
      onLoadMore,
      filters: { ...filters, query: "new result set" },
    })} />);
    intersect([{ isIntersecting: true } as IntersectionObserverEntry]);
    expect(onLoadMore).toHaveBeenCalledTimes(2);

    rerender(<DeepExplorer {...explorerProps({ loadState: "error", errorMessage: "Database busy", onRetry })} />);
    expect(screen.getByRole("alert")).toHaveTextContent("Database busy");
    fireEvent.click(screen.getByRole("button", { name: "Retry" }));
    expect(onRetry).toHaveBeenCalledOnce();

    rerender(<DeepExplorer {...explorerProps({ loadState: "loading" })} />);
    expect(screen.getByRole("status")).toHaveTextContent("Opening the deep catalog");

    rerender(<DeepExplorer {...explorerProps({ tracks: [], pageInfo: { loaded: 0, hasMore: false, isLoadingMore: false } })} />);
    expect(screen.getByText("No matches in this orbit")).toBeInTheDocument();
    vi.unstubAllGlobals();
  });

  it("shows album detail with track table and supports track playback", () => {
    const onActivateTrack = vi.fn();
    const multiAlbums: ExplorerAlbum[] = [
      albums[0],
      {
        id: "album-2",
        title: "Daylight Echoes",
        artist: "Aurora Lines",
        originalYear: 1987,
        releaseYear: 2024,
        publisher: "EMI Records",
        originCountryCode: "NO",
        originCountryName: "Norway",
        rating: 4.5,
        totalTracks: 10,
        durationSeconds: 2400,
        genre: "Synthwave",
        lovedTracks: 2,
        ratedTracks: 8,
        albumScore: 390.1,
      },
    ];

    render(
      <DeepExplorer
        {...explorerProps({
          view: "albums",
          albums: multiAlbums,
          selectedAlbumId: multiAlbums[0].id,
          albumTracks: tracks,
          onActivateTrack,
          pageInfo: { loaded: 2, hasMore: false, isLoadingMore: false },
        })}
      />,
    );

    const detailAside = screen.getByRole("complementary", { name: `${multiAlbums[0].title} album details` });
    expect(within(detailAside).getByRole("heading", { level: 3, name: multiAlbums[0].title })).toBeInTheDocument();
    expect(within(detailAside).getByRole("button", { name: `Open artist page for ${multiAlbums[0].artist}` })).toBeInTheDocument();
    expect(within(detailAside).getByText(tracks[0].title)).toBeInTheDocument();

    const trackRow = within(detailAside).getByRole("row", { name: new RegExp(tracks[0].title) });
    fireEvent.doubleClick(trackRow);
    expect(onActivateTrack).toHaveBeenCalledWith(tracks[0]);
  });

  describe("song columns", () => {
    afterEach(() => window.localStorage.clear());

    it("keeps chart ranks out of the title and hides Charts and Publisher by default", () => {
      render(<DeepExplorer {...explorerProps({ trackChartRanks: { "track-1": [{ source: "publishedUs", label: "Billboard Hot 100", shortLabel: "HOT", rank: 2 }] } as DeepExplorerProps["trackChartRanks"] })} />);
      const table = screen.getByRole("grid", { name: "Library tracks" });
      expect(within(table).queryByLabelText(/Chart rankings/)).not.toBeInTheDocument();
      expect(within(table).queryByRole("columnheader", { name: /Publisher/ })).not.toBeInTheDocument();
      expect(within(table).getByRole("button", { name: "Love" })).toBeInTheDocument();

      fireEvent.click(screen.getByRole("button", { name: "Choose columns" }));
      fireEvent.click(screen.getByRole("checkbox", { name: "Charts" }));
      expect(within(table).getByLabelText(/Chart rankings: Billboard Hot 100 number 2/)).toBeInTheDocument();
      expect(JSON.parse(window.localStorage.getItem("aurora:songs-columns:v1")!).hidden).toEqual(["publisher"]);
    });

    it("sorts by clicking a column header and flips direction on the second click", () => {
      const onFiltersChange = vi.fn();
      const { rerender } = render(<DeepExplorer {...explorerProps({ onFiltersChange })} />);
      fireEvent.click(screen.getByRole("button", { name: "Rating" }));
      expect(onFiltersChange).toHaveBeenLastCalledWith({ ...filters, sort: "ratingDesc" });

      rerender(<DeepExplorer {...explorerProps({ onFiltersChange, filters: { ...filters, sort: "ratingDesc" } })} />);
      expect(screen.getByRole("columnheader", { name: /Rating/ })).toHaveAttribute("aria-sort", "descending");
      fireEvent.click(screen.getByRole("button", { name: "Rating" }));
      expect(onFiltersChange).toHaveBeenLastCalledWith({ ...filters, sort: "ratingAsc" });

      fireEvent.click(screen.getByRole("button", { name: "Love" }));
      expect(onFiltersChange).toHaveBeenLastCalledWith({ ...filters, sort: "loveDesc" });
    });

    it("restores a saved column order after reopening", () => {
      window.localStorage.setItem("aurora:songs-columns:v1", JSON.stringify({ order: ["artist", "love", "title", "album", "year", "genre", "publisher", "charts", "time", "plays", "rating"], hidden: ["publisher", "charts"], widths: { artist: 240 } }));
      render(<DeepExplorer {...explorerProps()} />);
      const headers = within(screen.getByRole("grid", { name: "Library tracks" })).getAllByRole("columnheader").map((header) => header.textContent);
      expect(headers.slice(1, 4)).toEqual(["Artist", "Love", "Title"]);
    });
  });
});
