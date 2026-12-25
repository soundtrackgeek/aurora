import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import * as artworkSelection from "../../artworkSelection";
import * as inboxAdapter from "../../inbox";
import { libraryIntakeAdapter, type LibraryIntakeCategoryId, type LibraryIntakePreview } from "../../ingest";
import { Inbox } from "./Inbox";

afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.restoreAllMocks();
});

describe("Inbox", () => {
  it.each([false, true])("keeps the album list in place after a tag save (navigate during save: %s)", async (navigateDuringSave) => {
    const snapshot = await inboxAdapter.loadInboxSnapshot();
    const base = snapshot.albums[0];
    const albums = Array.from({ length: 65 }, (_, index) => {
      const album = `Scroll album ${index + 1}`;
      const path = `C:\\Music\\Inbox\\${album}`;
      return { ...base, id: `scroll-${index}`, album, path, tracks: base.tracks.map((track) => ({ ...track, album, path: track.path.replace(base.path, path) })) };
    });
    const load = vi.spyOn(inboxAdapter, "loadInboxSnapshot").mockResolvedValue({ ...snapshot, albums });
    let finish!: (result: inboxAdapter.InboxTagApplyResult) => void;
    const apply = vi.spyOn(inboxAdapter, "applyInboxTags").mockImplementation(() => new Promise((resolve) => { finish = resolve; }));
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);
    const row = await screen.findByRole("row", { name: "Scroll album 50 by Baltimoore" });
    const table = within(screen.getByRole("region", { name: "Staged albums" })).getByRole("table");
    const scroller = table.parentElement!;
    scroller.scrollTop = 2_400;
    fireEvent.scroll(scroller);
    fireEvent.click(row);
    fireEvent.click(screen.getByRole("tab", { name: "Tags" }));
    fireEvent.change(await screen.findByRole("textbox", { name: "Album" }), { target: { value: "Corrected album" } });
    fireEvent.click(screen.getByRole("button", { name: "Save 1 field to 10 MP3s" }));
    expect(apply).toHaveBeenCalledWith(expect.objectContaining({ albumPath: albums[49].path, fields: ["album"] }));
    if (navigateDuringSave) {
      scroller.scrollTop = 2_800;
      fireEvent.scroll(scroller);
      fireEvent.click(screen.getByRole("row", { name: "Scroll album 60 by Baltimoore" }));
    }
    const edited = { ...albums[49], album: "Corrected album", modifiedAtMs: Date.now(), tracks: albums[49].tracks.map((track) => ({ ...track, album: "Corrected album" })) };
    load.mockResolvedValue({ ...snapshot, albums: [edited, ...albums.filter((album) => album.id !== edited.id)] });
    await act(async () => { finish({ changedTracks: 10, renamedTracks: 0, albumPath: edited.path }); });
    expect(await screen.findByRole("row", { name: "Corrected album by Baltimoore" })).toBe(row);
    expect(within(table).getAllByRole("row")[50]).toBe(row);
    expect(scroller.scrollTop).toBe(navigateDuringSave ? 2_800 : 2_400);
    expect(screen.getByRole("row", { name: navigateDuringSave ? "Scroll album 60 by Baltimoore" : "Corrected album by Baltimoore" })).toHaveAttribute("aria-current", "true");
    expect(screen.getByRole("tab", { name: "Tags" })).toHaveAttribute("aria-selected", "true");
    fireEvent.focus(window);
    await waitFor(() => expect(load).toHaveBeenCalledTimes(3));
    expect(within(table).getAllByRole("row")[50]).toBe(row);
  });

  it("retains the album position and selection when Auto-Tagger renames its folder", async () => {
    const snapshot = await inboxAdapter.loadInboxSnapshot();
    const base = snapshot.albums[0];
    const albums = ["first", "editing", "last"].map((id) => ({ ...base, id, path: `C:\\Music\\Inbox\\${id}` }));
    const load = vi.spyOn(inboxAdapter, "loadInboxSnapshot").mockResolvedValue({ ...snapshot, albums });
    const renamed = { ...albums[1], id: "renamed", path: "C:\\Music\\Inbox\\Baltimoore - Freak (1990)" };
    vi.spyOn(inboxAdapter, "applyInboxTags").mockImplementation(async () => {
      load.mockResolvedValue({ ...snapshot, albums: [renamed, albums[0], albums[2]] });
      return { changedTracks: 10, renamedTracks: 10, albumPath: renamed.path };
    });
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);
    const rows = await screen.findAllByRole("row", { name: "Freak by Baltimoore" });
    fireEvent.click(rows[1]);
    fireEvent.keyDown(window, { key: "t", ctrlKey: true, shiftKey: true });
    await waitFor(() => expect(screen.getByRole("button", { name: "Apply & rename" })).toBeEnabled());
    fireEvent.click(screen.getByRole("button", { name: "Apply & rename" }));
    await waitFor(() => expect(screen.queryByRole("dialog", { name: "Album Auto-Tagger" })).not.toBeInTheDocument());
    expect(await screen.findByTitle(renamed.path)).toBeInTheDocument();
    const refreshedRows = screen.getAllByRole("row", { name: "Freak by Baltimoore" });
    expect(refreshedRows[1]).toHaveAttribute("aria-current", "true");
    expect(refreshedRows[1]).toHaveAttribute("aria-selected", "true");
    expect(refreshedRows[0]).toBe(rows[0]);
    expect(refreshedRows[2]).toBe(rows[2]);
    fireEvent.click(refreshedRows[2], { shiftKey: true });
    expect(refreshedRows[0]).toHaveAttribute("aria-selected", "false");
    expect(refreshedRows[1]).toHaveAttribute("aria-selected", "true");
    expect(refreshedRows[2]).toHaveAttribute("aria-selected", "true");
  });

  it("expires action banners after five seconds and reopens their results from History", async () => {
    vi.useFakeTimers();
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);
    await act(async () => { await vi.advanceTimersByTimeAsync(0); });
    expect(screen.getByRole("row", { name: /Freak by/ })).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Message history (0)" }));
    expect(screen.getByText("No messages yet. Results from Inbox actions will appear here.")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Close message history" }));
    await act(async () => { fireEvent.click(screen.getByRole("button", { name: "Rename Ctrl R" })); });
    const message = "10 tracks renamed with the album folder.";
    expect(screen.getByText(message)).toBeInTheDocument();
    act(() => vi.advanceTimersByTime(4_999));
    expect(screen.getByText(message)).toBeInTheDocument();
    act(() => vi.advanceTimersByTime(1));
    expect(screen.queryByText(message)).not.toBeInTheDocument();
    const historyButton = screen.getByRole("button", { name: "Message history (1)" });
    fireEvent.click(historyButton);
    expect(historyButton).toHaveAttribute("aria-expanded", "true");
    const history = screen.getByRole("region", { name: "Inbox message history" });
    expect(within(history).getByText(message)).toBeInTheDocument();
    expect(history.querySelector("time")).toHaveAttribute("datetime");
    fireEvent.click(historyButton);
    expect(screen.queryByRole("region", { name: "Inbox message history" })).not.toBeInTheDocument();
    await act(async () => { fireEvent.click(screen.getByRole("button", { name: "Rename Ctrl R" })); });
    fireEvent.click(screen.getByRole("button", { name: "Dismiss message" }));
    expect(screen.queryByText(message)).not.toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Message history (2)" }));
    expect(within(screen.getByRole("region", { name: "Inbox message history" })).getAllByText(message)).toHaveLength(2);
  });

  it("keeps partial rename failures through refresh and expiry while configuration warnings remain visible", async () => {
    const snapshot = await inboxAdapter.loadInboxSnapshot();
    vi.spyOn(inboxAdapter, "loadInboxSnapshot").mockResolvedValue({ ...snapshot, settings: { ...snapshot.settings, warning: "Check the monitored folder." } });
    vi.spyOn(inboxAdapter, "renameInboxAlbums").mockResolvedValue({ renamedTracks: 1, renamedAlbums: 1, renamedFolders: 0, failures: [{ albumPath: snapshot.albums[0].path, message: "File is locked." }] });
    vi.useFakeTimers();
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);
    await act(async () => { await vi.advanceTimersByTimeAsync(0); });
    expect(screen.getByRole("row", { name: /Freak by/ })).toBeInTheDocument();
    await act(async () => { fireEvent.click(screen.getByRole("button", { name: "Rename Ctrl R" })); });
    expect(screen.getByRole("alert")).toHaveTextContent("File is locked.");
    expect(screen.getByText("1 track renamed across 1 album.")).toBeInTheDocument();
    act(() => vi.advanceTimersByTime(5_000));
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();
    expect(screen.getByText("Check the monitored folder.")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Message history (2)" }));
    const entries = within(screen.getByRole("region", { name: "Inbox message history" })).getAllByRole("listitem");
    expect(entries[0]).toHaveTextContent("File is locked.");
    expect(entries[1]).toHaveTextContent("1 track renamed across 1 album.");
  });

  it("shows the missing first track and blocks intake until a rescan confirms it is present", async () => {
    const snapshot = await inboxAdapter.loadInboxSnapshot();
    const first = snapshot.albums[0];
    const tracks = first.tracks.map((track, index) => ({ ...track, discNumber: 1, trackNumber: index + 2, trackTotal: first.tracks.length + 1 }));
    const album = { ...first, artist: "Thorn.Eleven", album: "Circles", tracks, readiness: { ready: false, issues: ["Missing track 1 on disc 1"] } };
    const load = vi.spyOn(inboxAdapter, "loadInboxSnapshot").mockResolvedValue({ ...snapshot, albums: [album] });
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);

    const row = await screen.findByRole("row", { name: "Circles by Thorn.Eleven" });
    expect(row).toHaveTextContent("1 issue");
    expect(screen.getByText("Missing track 1 on disc 1")).toBeInTheDocument();
    expect(screen.getByText("Needs attention")).toBeInTheDocument();
    fireEvent.change(screen.getByRole("combobox", { name: "Library destination" }), { target: { value: "general" } });
    expect(screen.getByRole("button", { name: "Preview move" })).toBeDisabled();

    load.mockResolvedValue({ ...snapshot, albums: [{ ...album, trackCount: tracks.length + 1, tracks: [{ ...tracks[0], path: `${album.path}\\01.mp3`, trackNumber: 1 }, ...tracks], readiness: { ready: true, issues: [] } }] });
    fireEvent.click(screen.getByRole("button", { name: "Rescan" }));
    await waitFor(() => expect(row).toHaveTextContent("Ready"));
    expect(screen.queryByText("Missing track 1 on disc 1")).not.toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Preview move" })).toBeEnabled();
  });

  it("reviews a release-wide total and refreshes the open Tags panel after correcting CD1", async () => {
    const snapshot = await inboxAdapter.loadInboxSnapshot();
    const first = snapshot.albums[0];
    const tracks = Array.from({ length: 26 }, (_, index) => ({
      ...first.tracks[0], path: `${first.path}/${index}.mp3`, trackNumber: index + 1, trackTotal: 142, discNumber: 1, discTotal: 6,
    }));
    const album = { ...first, album: "Brothers In Arms", tracks, trackCount: tracks.length };
    const load = vi.spyOn(inboxAdapter, "loadInboxSnapshot").mockResolvedValue({ ...snapshot, albums: [album] });
    const fill = vi.spyOn(inboxAdapter, "fillInboxTrackTotals").mockResolvedValue({ changedTracks: 26, changedAlbums: 1, unchangedAlbums: 0, failures: [] });
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);
    fireEvent.click(await screen.findByRole("tab", { name: "Tags" }));
    expect(await screen.findByDisplayValue("142")).toBeInTheDocument();
    fireEvent.change(screen.getByRole("combobox", { name: "Genre" }), { target: { value: "Soundtrack" } });
    const button = screen.getByRole("button", { name: "Fill track totals" });
    fireEvent.click(button);
    expect(screen.getByText("Brothers In Arms · Disc 1: 142 → 26")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Cancel" }));
    expect(fill).not.toHaveBeenCalled();
    fireEvent.click(button);
    load.mockResolvedValue({ ...snapshot, albums: [{ ...album, tracks: tracks.map((track) => ({ ...track, trackTotal: 26 })) }] });
    fireEvent.click(screen.getByRole("button", { name: "Update totals" }));
    expect(fill).toHaveBeenCalledExactlyOnceWith([album.path], true);
    expect(await screen.findByDisplayValue("26")).toBeInTheDocument();
    expect(screen.getByRole("combobox", { name: "Genre" })).toHaveValue("Soundtrack");
    expect(button).toBeDisabled();
  });

  it("fills totals for 51 selected albums, rescans readiness, and keeps the latest selection", async () => {
    const snapshot = await inboxAdapter.loadInboxSnapshot();
    const first = snapshot.albums[0];
    const albums = Array.from({ length: 52 }, (_, index) => {
      const path = `C:\\Music\\Inbox\\Bulk ${index + 1}`;
      const tracks = first.tracks.slice(0, 2 + index % 3).map((track) => ({ ...track, path: track.path.replace(first.path, path), trackTotal: null }));
      return { ...first, id: `totals-${index}`, path, album: `Bulk ${index + 1}`, tracks, trackCount: tracks.length, readiness: { ready: false, issues: ["Track totals are incomplete"] } };
    });
    const load = vi.spyOn(inboxAdapter, "loadInboxSnapshot").mockResolvedValue({ ...snapshot, albums });
    let finish!: (result: inboxAdapter.InboxTrackTotalsResult) => void;
    const fill = vi.spyOn(inboxAdapter, "fillInboxTrackTotals").mockImplementation(() => new Promise((resolve) => { finish = resolve; }));
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);
    await screen.findByRole("row", { name: "Bulk 1 by Baltimoore" });
    fireEvent.click(screen.getByRole("row", { name: "Bulk 51 by Baltimoore" }), { shiftKey: true });
    fireEvent.click(screen.getByRole("button", { name: "Fill track totals (51)" }));
    expect(fill).toHaveBeenCalledExactlyOnceWith(albums.slice(0, 51).map((album) => album.path));
    expect(screen.getByRole("button", { name: "Filling track totals…" })).toBeDisabled();
    expect(screen.getByRole("button", { name: "Move selected (51)" })).toBeDisabled();
    fireEvent.click(screen.getByRole("row", { name: "Bulk 52 by Baltimoore" }));
    load.mockResolvedValue({ ...snapshot, albums: albums.map((album, index) => index < 51 ? { ...album, tracks: album.tracks.map((track) => ({ ...track, trackTotal: album.trackCount })), readiness: { ready: true, issues: [] } } : album) });
    finish({ changedTracks: 153, changedAlbums: 51, unchangedAlbums: 0, failures: [] });
    expect(await screen.findByText("Filled missing track totals in 153 tracks across 51 albums.")).toBeInTheDocument();
    expect(screen.getByRole("row", { name: "Bulk 52 by Baltimoore" })).toHaveAttribute("aria-current", "true");
    expect(screen.getByRole("row", { name: "Bulk 1 by Baltimoore" })).toHaveTextContent("Ready");
    expect(screen.getByRole("row", { name: "Bulk 52 by Baltimoore" })).toHaveTextContent("1 issue");
    fireEvent.click(screen.getByRole("row", { name: "Bulk 1 by Baltimoore" }));
    expect(screen.getByRole("button", { name: "Fill track totals" })).toBeDisabled();
  });

  it("fills from Readiness despite track exclusions and reports partial failures after rescan", async () => {
    const snapshot = await inboxAdapter.loadInboxSnapshot();
    const first = snapshot.albums[0];
    const second = { ...first, id: "totals-second", album: "Second", path: "C:\\Music\\Inbox\\Second" };
    const load = vi.spyOn(inboxAdapter, "loadInboxSnapshot").mockResolvedValue({ ...snapshot, albums: [first, second] });
    const fill = vi.spyOn(inboxAdapter, "fillInboxTrackTotals").mockResolvedValue({ changedTracks: 2, changedAlbums: 1, unchangedAlbums: 0, failures: [{ albumPath: second.path, message: "File is locked." }] });
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);
    await screen.findByRole("row", { name: /Freak by/ });
    fireEvent.click(screen.getByRole("row", { name: "Second by Baltimoore" }), { shiftKey: true });
    fireEvent.click(screen.getByRole("button", { name: "None" }));
    load.mockResolvedValue({ ...snapshot, albums: [{ ...first, tracks: first.tracks.map((track) => ({ ...track, trackTotal: 10 })), readiness: { ready: false, issues: ["Genre is missing"] } }, second] });
    fireEvent.click(screen.getByRole("button", { name: /Fill missing track totals/ }));
    expect(await screen.findByText("1 album could not have track totals filled. Second: File is locked.")).toBeInTheDocument();
    expect(fill).toHaveBeenCalledExactlyOnceWith([first.path, second.path]);
    expect(screen.getByText("Filled missing track totals in 2 tracks across 1 album.")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("row", { name: /Freak by/ }));
    expect(screen.getByText("Genre is missing")).toBeInTheDocument();
    expect(screen.queryByText("Track totals are incomplete")).not.toBeInTheDocument();
  });

  it("disables filling totals for an empty selection or lossless album and exposes worker errors", async () => {
    const snapshot = await inboxAdapter.loadInboxSnapshot();
    const first = snapshot.albums[0];
    const load = vi.spyOn(inboxAdapter, "loadInboxSnapshot").mockResolvedValue(snapshot);
    const fill = vi.spyOn(inboxAdapter, "fillInboxTrackTotals").mockRejectedValue(new Error("Music writes are unavailable."));
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);
    const row = await screen.findByRole("row", { name: /Freak by/ });
    fireEvent.click(row, { ctrlKey: true });
    expect(screen.getByRole("button", { name: "Fill track totals" })).toBeDisabled();
    fireEvent.click(row);
    fireEvent.click(screen.getByRole("button", { name: "Fill track totals" }));
    expect(await screen.findByText("Music writes are unavailable.")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Fill track totals" })).toBeEnabled();
    load.mockResolvedValue({ ...snapshot, albums: [{ ...first, losslessTrackCount: 1 }] });
    fireEvent.click(screen.getByRole("button", { name: "Rescan" }));
    await waitFor(() => expect(screen.getByRole("button", { name: "Fill track totals" })).toBeDisabled());
    expect(fill).toHaveBeenCalledTimes(1);
  });

  it("selects Inbox album ranges with Shift and toggles albums with Ctrl", async () => {
    const snapshot = await inboxAdapter.loadInboxSnapshot();
    const first = snapshot.albums[0];
    const albums = ["Freak", "Neon Nights", "Afterglow", "Static Bloom"].map((album, index) => ({
      ...first,
      id: `inbox-${index}`,
      album,
      folderName: album,
      path: `C:\\Music\\Inbox\\${album}`,
      tracks: first.tracks.map((track) => ({
        ...track,
        album,
        path: track.path.replace(first.path, `C:\\Music\\Inbox\\${album}`),
      })),
    }));
    vi.spyOn(inboxAdapter, "loadInboxSnapshot").mockResolvedValue({ ...snapshot, albums });
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);

    const freak = await screen.findByRole("row", { name: /Freak by/ });
    const neon = screen.getByRole("row", { name: /Neon Nights by/ });
    const afterglow = screen.getByRole("row", { name: /Afterglow by/ });
    const staticBloom = screen.getByRole("row", { name: /Static Bloom by/ });

    expect(freak).toHaveAttribute("aria-selected", "true");
    fireEvent.click(afterglow, { shiftKey: true });
    expect(freak).toHaveAttribute("aria-selected", "true");
    expect(neon).toHaveAttribute("aria-selected", "true");
    expect(afterglow).toHaveAttribute("aria-selected", "true");
    expect(staticBloom).toHaveAttribute("aria-selected", "false");
    expect(screen.getByText("3 selected · 4 albums outside the library")).toBeInTheDocument();
    expect(afterglow).toHaveAttribute("aria-current", "true");

    fireEvent.click(neon, { ctrlKey: true });
    expect(freak).toHaveAttribute("aria-selected", "true");
    expect(neon).toHaveAttribute("aria-selected", "false");
    expect(afterglow).toHaveAttribute("aria-selected", "true");
    expect(screen.getByText("2 selected · 4 albums outside the library")).toBeInTheDocument();

    fireEvent.click(staticBloom);
    expect(freak).toHaveAttribute("aria-selected", "false");
    expect(afterglow).toHaveAttribute("aria-selected", "false");
    expect(staticBloom).toHaveAttribute("aria-selected", "true");
  });

  it("edits and saves tracks from every selected Inbox album", async () => {
    const snapshot = await inboxAdapter.loadInboxSnapshot();
    const first = snapshot.albums[0];
    const secondPath = "C:\\Music\\Inbox\\Neon Nights";
    const second = {
      ...first,
      id: "inbox-neon",
      album: "Neon Nights",
      folderName: "Neon Nights",
      path: secondPath,
      tracks: first.tracks.map((track) => ({
        ...track,
        album: "Neon Nights",
        genre: "Electronic",
        path: track.path.replace(first.path, secondPath),
      })),
    };
    vi.spyOn(inboxAdapter, "loadInboxSnapshot").mockResolvedValue({ ...snapshot, albums: [first, second] });
    const apply = vi.spyOn(inboxAdapter, "applyInboxTags").mockImplementation(async (request) => ({
      changedTracks: request.tracks.length,
      renamedTracks: 0,
      albumPath: request.albumPath,
    }));
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);

    const firstRow = await screen.findByRole("row", { name: /Freak by/ });
    const secondRow = screen.getByRole("row", { name: /Neon Nights by/ });
    fireEvent.click(firstRow);
    fireEvent.click(secondRow, { shiftKey: true });
    fireEvent.click(screen.getByRole("tab", { name: "Tags" }));

    expect(await screen.findByRole("heading", { name: "2 albums" })).toBeInTheDocument();
    expect(screen.getByText("20 MP3s")).toBeInTheDocument();
    expect(screen.getByText("20 of 20 selected across 2 albums")).toBeInTheDocument();
    fireEvent.change(screen.getByRole("combobox", { name: "Genre" }), { target: { value: "Soundtrack" } });
    fireEvent.click(screen.getByRole("button", { name: "Save 1 field to 20 MP3s" }));

    await waitFor(() => expect(apply).toHaveBeenCalledTimes(2));
    expect(apply).toHaveBeenNthCalledWith(1, expect.objectContaining({
      albumPath: first.path,
      fields: ["genre"],
      tracks: expect.arrayContaining([expect.objectContaining({ path: expect.stringContaining("Baltimoore - Freak") })]),
    }));
    expect(apply.mock.calls[0]?.[0].tracks).toHaveLength(10);
    expect(apply).toHaveBeenNthCalledWith(2, expect.objectContaining({
      albumPath: secondPath,
      fields: ["genre"],
      tracks: expect.arrayContaining([expect.objectContaining({ path: expect.stringContaining("Neon Nights") })]),
    }));
    expect(apply.mock.calls[1]?.[0].tracks).toHaveLength(10);
  });

  it("keeps staged albums outside the library and opens Auto-Tagger from Ctrl+Shift+T", async () => {
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);

    expect(await screen.findByRole("heading", { name: "Inbox" })).toBeInTheDocument();
    expect(screen.getByText("1 selected · 1 album outside the library")).toBeInTheDocument();
    expect(screen.getByText("4 issues")).toBeInTheDocument();
    expect(screen.getByText("320 kbps average")).toBeInTheDocument();
    expect(screen.getByText(/^MP3$/)).toBeInTheDocument();
    expect(screen.getByRole("img", { name: "Freak cover" })).toHaveAttribute(
      "src",
      "/__aurora-preview-cover/preview-freak?size=128",
    );
    await waitFor(() => expect(screen.getByRole("button", { name: /Auto-tag.*Ctrl T/ })).toBeEnabled());

    fireEvent.keyDown(window, { key: "t", ctrlKey: true, shiftKey: true });

    expect(await screen.findByRole("dialog", { name: "Album Auto-Tagger" })).toBeInTheDocument();
    await waitFor(() => expect(screen.getAllByText("MusicBrainz").length).toBeGreaterThan(0));
    const genre = screen.getByRole("combobox", { name: "Genre" });
    const genreBefore = (genre as HTMLInputElement).value;
    fireEvent.change(genre, { target: { value: "elec" } });
    expect(await screen.findByRole("option", { name: "Electronic" })).toBeInTheDocument();
    fireEvent.change(genre, { target: { value: genreBefore } });
    expect(screen.getAllByText("Discogs").length).toBeGreaterThan(0);
    expect(screen.getByLabelText("Release title 1")).toHaveValue("Memories Calling");
    expect(screen.getByRole("checkbox", { name: /Rename after tagging/ })).toBeChecked();
    expect(screen.getByRole("button", { name: "Apply & rename" })).toBeEnabled();
  });

  it("converts a lossless Inbox album before enabling MP3 preparation", async () => {
    const snapshot = await inboxAdapter.loadInboxSnapshot();
    const original = snapshot.albums[0];
    const lossless = {
      ...original,
      artist: null,
      album: null,
      formats: ["FLAC", "APE"],
      losslessTrackCount: 2,
      artworkPresent: false,
      artworkSourcePath: null,
      artworkTrackCount: 0,
      artworkReady: false,
      readiness: { ready: false, issues: ["Convert 2 FLAC/APE tracks to 320 kbps MP3"] },
      tracks: original.tracks.slice(0, 2).map((track, index) => ({
        ...track,
        path: track.path.replace(/\.mp3$/u, index === 0 ? ".flac" : ".ape"),
        fileName: track.fileName.replace(/\.mp3$/u, index === 0 ? ".flac" : ".ape"),
        format: index === 0 ? "FLAC" : "APE",
      })),
      trackCount: 2,
    };
    vi.spyOn(inboxAdapter, "loadInboxSnapshot")
      .mockResolvedValueOnce({ ...snapshot, albums: [lossless] })
      .mockResolvedValue({ ...snapshot, albums: [original] });
    const convert = vi.spyOn(inboxAdapter, "convertInboxLossless").mockResolvedValue({
      convertedTracks: 2,
      deletedSources: 2,
      failures: [],
    });
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);

    expect(await screen.findByText("FLAC · APE")).toBeInTheDocument();
    expect(screen.getByRole("tab", { name: "Tags" })).toBeDisabled();
    expect(screen.getByRole("button", { name: /Auto-tag/ })).toBeDisabled();
    fireEvent.click(screen.getByRole("button", { name: /Convert to 320 kbps MP3/ }));

    await waitFor(() => expect(convert).toHaveBeenCalledWith(lossless.path));
    expect(await screen.findByText("2 tracks converted to 320 kbps MP3; 2 source files deleted.")).toBeInTheDocument();
  });

  it("converts selected lossless albums in turn, survives leaving Inbox, and reports failures", async () => {
    const snapshot = await inboxAdapter.loadInboxSnapshot();
    const base = snapshot.albums[0];
    const albums = ["One", "Two", "Three", "Four"].map((album, index) => ({ ...base, id: album, album, path: `C:\\Music\\Inbox\\${album}`, losslessTrackCount: index === 1 ? 0 : 2 }));
    vi.spyOn(inboxAdapter, "loadInboxSnapshot").mockResolvedValue({ ...snapshot, albums });
    const finish: Array<(result: inboxAdapter.InboxConvertResult) => void> = [];
    const convert = vi.spyOn(inboxAdapter, "convertInboxLossless")
      .mockImplementationOnce(() => new Promise((resolve) => { finish.push(resolve); }))
      .mockRejectedValueOnce(new Error("Folder is gone."))
      .mockResolvedValueOnce({ convertedTracks: 1, deletedSources: 1, failures: [{ fileName: "2.flac", message: "Bad data." }] });
    const view = render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);
    await screen.findByRole("row", { name: "One by Baltimoore" });
    fireEvent.click(screen.getByRole("row", { name: "Four by Baltimoore" }), { shiftKey: true });
    fireEvent.click(screen.getByRole("button", { name: /Convert 3 albums to 320 kbps MP3/ }));
    expect(screen.getByText("Converting album 1 of 3: One")).toBeInTheDocument();
    expect(convert).toHaveBeenCalledTimes(1);

    view.unmount();
    await act(async () => { finish[0]({ convertedTracks: 2, deletedSources: 2, failures: [] }); });
    await waitFor(() => expect(convert.mock.calls.map(([path]) => path)).toEqual([albums[0].path, albums[2].path, albums[3].path]));

    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);
    expect(await screen.findByText("3 tracks converted to 320 kbps MP3 across 2 albums; 3 source files deleted.")).toBeInTheDocument();
    expect(screen.getByText("1 album and 1 track could not be converted. See Failed conversions for the reasons.")).toBeInTheDocument();
    expect(screen.queryByText(/Converting album/)).not.toBeInTheDocument();

    const failures = screen.getByRole("region", { name: "Failed conversions" });
    expect(within(failures).getByText("Three").closest("li")).toHaveTextContent("Folder is gone.");
    expect(within(failures).getByText("Four").closest("li")).toHaveTextContent("2.flac: Bad data.");
    expect(within(failures).queryByText("One")).not.toBeInTheDocument();
    fireEvent.click(within(failures).getByRole("button", { name: "Select failed albums" }));
    for (const [name, selected] of [["One", "false"], ["Two", "false"], ["Three", "true"], ["Four", "true"]]) {
      expect(screen.getByRole("row", { name: `${name} by Baltimoore` })).toHaveAttribute("aria-selected", selected);
    }
    expect(screen.getByRole("button", { name: /Convert 2 albums to 320 kbps MP3/ })).toBeEnabled();
    fireEvent.click(within(failures).getByRole("button", { name: "Dismiss" }));
    expect(screen.queryByRole("region", { name: "Failed conversions" })).not.toBeInTheDocument();
  });

  it("stops batch conversion after the current album", async () => {
    const snapshot = await inboxAdapter.loadInboxSnapshot();
    const albums = ["One", "Two"].map((album) => ({ ...snapshot.albums[0], id: album, album, path: `C:\\Music\\Inbox\\${album}`, losslessTrackCount: 1 }));
    vi.spyOn(inboxAdapter, "loadInboxSnapshot").mockResolvedValue({ ...snapshot, albums });
    let finish!: (result: inboxAdapter.InboxConvertResult) => void;
    const convert = vi.spyOn(inboxAdapter, "convertInboxLossless").mockImplementation(() => new Promise((resolve) => { finish = resolve; }));
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);
    await screen.findByRole("row", { name: "One by Baltimoore" });
    fireEvent.click(screen.getByRole("row", { name: "Two by Baltimoore" }), { shiftKey: true });
    fireEvent.click(screen.getByRole("button", { name: /Convert 2 albums/ }));
    fireEvent.click(screen.getByRole("button", { name: "Stop after this album" }));
    await act(async () => { finish({ convertedTracks: 1, deletedSources: 1, failures: [] }); });
    expect(await screen.findByText("Conversion stopped; 1 album was not started.")).toBeInTheDocument();
    expect(convert).toHaveBeenCalledExactlyOnceWith(albums[0].path);
  });

  it("repairs partial embedded artwork before intake", async () => {
    const snapshot = await inboxAdapter.loadInboxSnapshot();
    const album = {
      ...snapshot.albums[0],
      artworkTrackCount: 1,
      artworkReady: false,
      readiness: {
        ready: false,
        issues: ["Embedded front cover is missing or invalid on 9 tracks"],
      },
    };
    vi.spyOn(inboxAdapter, "loadInboxSnapshot").mockResolvedValue({ ...snapshot, albums: [album] });
    const choose = vi.spyOn(inboxAdapter, "selectInboxCoverImage");
    const embed = vi.spyOn(inboxAdapter, "embedInboxAlbumCover").mockResolvedValue({
      changedTracks: 9,
      trackCount: 10,
    });
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);

    expect(await screen.findByText("1 / 10 embedded")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: /Embed cover in all tracks/ }));

    await waitFor(() => expect(embed).toHaveBeenCalledWith(album.path, null));
    expect(choose).not.toHaveBeenCalled();
    expect(await screen.findByText("Embedded the album cover in 10 tracks; 9 needed updating.")).toBeInTheDocument();
  });

  it("asks for an image when an album has no usable embedded cover", async () => {
    const snapshot = await inboxAdapter.loadInboxSnapshot();
    const album = {
      ...snapshot.albums[0],
      artworkPresent: false,
      artworkSourcePath: null,
      artworkTrackCount: 0,
      artworkReady: false,
      readiness: { ready: false, issues: ["Embedded front cover is missing"] },
    };
    vi.spyOn(inboxAdapter, "loadInboxSnapshot").mockResolvedValue({ ...snapshot, albums: [album] });
    vi.spyOn(inboxAdapter, "selectInboxCoverImage").mockResolvedValue("C:\\Pictures\\cover.png");
    const embed = vi.spyOn(inboxAdapter, "embedInboxAlbumCover").mockResolvedValue({
      changedTracks: 10,
      trackCount: 10,
    });
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);

    fireEvent.click(await screen.findByRole("button", { name: /Choose album cover/ }));

    await waitFor(() => expect(embed).toHaveBeenCalledWith(album.path, "C:\\Pictures\\cover.png"));
  });

  it("renames a manually tagged album from Ctrl+R", async () => {
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);

    await screen.findByRole("heading", { name: "Inbox" });
    await waitFor(() => expect(screen.getByRole("button", { name: /^Rename\s+Ctrl R$/u })).toBeEnabled());
    fireEvent.keyDown(window, { key: "r", ctrlKey: true });

    expect(await screen.findByText("10 tracks renamed with the album folder.")).toBeInTheDocument();
  });

  it("renames every selected Inbox album from Ctrl+R", async () => {
    const snapshot = await inboxAdapter.loadInboxSnapshot();
    const first = snapshot.albums[0];
    const secondPath = "C:\\Music\\Inbox\\Neon Nights";
    const second = {
      ...first,
      id: "inbox-neon",
      album: "Neon Nights",
      folderName: "Neon Nights",
      path: secondPath,
      tracks: first.tracks.map((track) => ({
        ...track,
        album: "Neon Nights",
        path: track.path.replace(first.path, secondPath),
      })),
    };
    vi.spyOn(inboxAdapter, "loadInboxSnapshot").mockResolvedValue({ ...snapshot, albums: [first, second] });
    const rename = vi.spyOn(inboxAdapter, "renameInboxAlbums").mockResolvedValue({
      renamedTracks: 20,
      renamedAlbums: 2,
      renamedFolders: 1,
      failures: [],
    });
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);

    const firstRow = await screen.findByRole("row", { name: /Freak by/ });
    fireEvent.click(firstRow);
    fireEvent.click(screen.getByRole("row", { name: /Neon Nights by/ }), { shiftKey: true });
    expect(screen.getByRole("button", { name: /Rename 2 albums.*Ctrl R/ })).toBeEnabled();
    expect(screen.getByText("Standardize 2 selected album folders and track filenames")).toBeInTheDocument();

    fireEvent.keyDown(window, { key: "r", ctrlKey: true });

    await waitFor(() => expect(rename).toHaveBeenCalledTimes(1));
    expect(rename).toHaveBeenCalledWith([first.path, secondPath]);
    expect(await screen.findByText("20 tracks renamed across 2 albums with 1 album folder renamed.")).toBeInTheDocument();
  });

  it("uses the vertical tag editor for album batches and individual Inbox tracks", async () => {
    const apply = vi.spyOn(inboxAdapter, "applyInboxTags").mockResolvedValue({
      changedTracks: 10,
      renamedTracks: 0,
      albumPath: "C:\\Music\\Inbox\\Baltimoore - Freak",
    });
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);

    await screen.findByRole("heading", { name: "Inbox" });
    fireEvent.click(screen.getByRole("tab", { name: "Tags" }));

    expect(await screen.findByText("10 MP3s")).toBeInTheDocument();
    fireEvent.change(screen.getByRole("combobox", { name: "Genre" }), { target: { value: "Hard Rock" } });
    fireEvent.click(screen.getByRole("button", { name: "Save 1 field to 10 MP3s" }));

    await waitFor(() => expect(apply).toHaveBeenCalledWith(expect.objectContaining({
      fields: ["genre"],
      renameAfterApply: false,
      tracks: expect.arrayContaining([expect.objectContaining({ path: expect.stringContaining("Memories Calling") })]),
    })));
    expect(apply.mock.calls[0]?.[0].tracks).toHaveLength(10);

    fireEvent.click(screen.getByRole("button", { name: "None" }));
    fireEvent.click(screen.getByRole("checkbox", { name: /01.*Memories Calling/ }));
    expect(await screen.findByText("1 MP3")).toBeInTheDocument();
    fireEvent.change(screen.getByRole("textbox", { name: "Track title" }), { target: { value: "Memories Calling (Edit)" } });
    fireEvent.click(screen.getByRole("button", { name: "Save 1 field to 1 MP3" }));

    await waitFor(() => expect(apply).toHaveBeenCalledTimes(2));
    expect(apply.mock.calls[1]?.[0]).toMatchObject({
      fields: ["title"],
      renameAfterApply: false,
      tracks: [{ path: expect.stringContaining("Memories Calling") }],
    });
  });

  it("saves a chosen Inbox cover album-wide even when one tag track is selected", async () => {
    vi.spyOn(artworkSelection, "selectAlbumCoverImage").mockResolvedValue({
      token: "selected-inbox-cover",
      previewUrl: "/__aurora-preview-cover/preview-freak?size=256",
      fileName: "better-cover.jpg",
    });
    const apply = vi.spyOn(inboxAdapter, "applyInboxTags").mockResolvedValue({
      changedTracks: 10,
      renamedTracks: 0,
      albumPath: "C:\\Music\\Inbox\\Baltimoore - Freak",
    });
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);

    await screen.findByRole("heading", { name: "Inbox" });
    fireEvent.click(screen.getByRole("tab", { name: "Tags" }));
    fireEvent.click(screen.getByRole("button", { name: "None" }));
    fireEvent.click(screen.getByRole("checkbox", { name: /01.*Memories Calling/ }));
    fireEvent.click(await screen.findByRole("button", { name: "Choose replacement album cover" }));
    fireEvent.click(await screen.findByRole("button", { name: "Save 1 change to 10 MP3s" }));

    await waitFor(() => expect(apply).toHaveBeenCalledTimes(1));
    expect(apply).toHaveBeenCalledWith(expect.objectContaining({
      fields: [],
      artworkToken: "selected-inbox-cover",
      tracks: [expect.objectContaining({ path: expect.stringContaining("Memories Calling") })],
    }));
    expect(await screen.findByText(
      "Embedded the replacement cover in all 10 album MP3s.",
    )).toBeInTheDocument();
  });

  it("auto-tags only selected disc tracks and exposes disc overrides", async () => {
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);

    await screen.findByRole("heading", { name: "Inbox" });
    fireEvent.click(screen.getByRole("button", { name: "None" }));
    fireEvent.click(screen.getByRole("checkbox", { name: /01.*Memories Calling/ }));
    fireEvent.click(screen.getByRole("checkbox", { name: /02.*Kahlua Confusion/ }));
    fireEvent.keyDown(window, { key: "t", ctrlKey: true, shiftKey: true });

    expect(await screen.findByRole("dialog", { name: "Album Auto-Tagger" })).toBeInTheDocument();
    await waitFor(() => expect(screen.getByLabelText("Release title 1")).toHaveValue("Memories Calling"));
    expect(screen.getByLabelText("Release title 2")).toHaveValue("Kahlua Confusion");
    expect(screen.queryByLabelText("Release title 3")).not.toBeInTheDocument();
    expect(screen.getByRole("checkbox", { name: /Rename after tagging/ })).toBeDisabled();
    expect(screen.getByLabelText("Disc number override")).toHaveValue("1");
    expect(screen.getByRole("button", { name: "Apply to 2 tracks" })).toBeEnabled();
  });

  it("auto-tags selected CD folders as one release with Ctrl+T, writing each disc and merging folders once", async () => {
    const snapshot = await inboxAdapter.loadInboxSnapshot();
    const base = snapshot.albums[0];
    const detail = await inboxAdapter.loadInboxReleaseDetail((await inboxAdapter.searchInboxReleases("Baltimoore", "Freak", 10, true)).candidates[0]);
    const disc = (id: string, folderName: string, discNumber: number, slice: [number, number]) => {
      const path = `C:\\Music\\Inbox\\${folderName}`;
      const tracks = base.tracks.slice(...slice).map((track) => ({ ...track, discNumber, path: track.path.replace(base.path, path) }));
      return { ...base, id, album: folderName, folderName, path, trackCount: tracks.length, tracks };
    };
    const cd1 = disc("disc-1", "Freak CD1", 1, [0, 5]);
    const cd2 = disc("disc-2", "Freak CD2", 2, [5, 10]);
    // Listed CD2-first, like the Inbox's newest-first order.
    vi.spyOn(inboxAdapter, "loadInboxSnapshot").mockResolvedValue({ ...snapshot, albums: [cd2, cd1] });
    vi.spyOn(inboxAdapter, "loadInboxReleaseDetail").mockResolvedValue({ ...detail, tracks: detail.tracks.map((track, index) => ({ ...track, discNumber: index < 5 ? 1 : 2, discTotal: 2 })), discTotal: 2 });
    const apply = vi.spyOn(inboxAdapter, "applyInboxTags").mockImplementation(async (request) => ({
      changedTracks: request.tracks.length,
      renamedTracks: 0,
      albumPath: request.albumPath,
    }));
    const rename = vi.spyOn(inboxAdapter, "renameInboxAlbums").mockResolvedValue({ renamedTracks: 10, renamedAlbums: 2, renamedFolders: 1, failures: [] });
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);

    fireEvent.click(await screen.findByRole("row", { name: /Freak CD2/ }));
    fireEvent.click(screen.getByRole("row", { name: /Freak CD1/ }), { ctrlKey: true });
    fireEvent.keyDown(window, { key: "t", ctrlKey: true });

    expect(await screen.findByRole("dialog", { name: "Album Auto-Tagger" })).toBeInTheDocument();
    await waitFor(() => expect(screen.getByLabelText("Release title 10")).toHaveValue(detail.tracks[9].title));
    fireEvent.click(await screen.findByRole("button", { name: "Apply & rename" }));

    await waitFor(() => expect(apply).toHaveBeenCalledTimes(2));
    expect(apply.mock.calls.map(([request]) => request.albumPath)).toEqual([cd1.path, cd2.path]);
    expect(apply.mock.calls.every(([request]) => request.tracks.length === 5 && !request.renameAfterApply)).toBe(true);
    expect(rename).toHaveBeenCalledTimes(1);
    expect(rename).toHaveBeenCalledWith([cd1.path, cd2.path]);
  });

  it("prefers an original edition and moves a confidently unmatched bonus track only after review", async () => {
    const searchResult = await inboxAdapter.searchInboxReleases("Baltimoore", "Freak", 10, true);
    const candidate = { ...searchResult.candidates[0], year: 2008, originalYear: 1990, trackCount: 9 };
    const fullDetail = await inboxAdapter.loadInboxReleaseDetail(candidate);
    vi.spyOn(inboxAdapter, "searchInboxReleases").mockResolvedValue({
      ...searchResult,
      candidates: [candidate],
    });
    vi.spyOn(inboxAdapter, "loadInboxReleaseDetail").mockResolvedValue({
      ...fullDetail,
      candidate,
      year: 2008,
      tracks: fullDetail.tracks.slice(0, 9).map((track) => ({ ...track, trackTotal: 9 })),
    });
    const apply = vi.spyOn(inboxAdapter, "applyInboxTags").mockResolvedValue({
      changedTracks: 9,
      renamedTracks: 9,
      removedTracks: 1,
      recoveryPath: "C:\\Aurora\\inbox-recovery\\reviewed",
      albumPath: "C:\\Music\\Inbox\\Baltimoore - Freak (1990)",
    });
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);

    await screen.findByRole("heading", { name: "Inbox" });
    const autoTag = await waitFor(() => {
      const button = screen.getByRole("button", { name: /Auto-tag.*Ctrl T/u });
      expect(button).toBeEnabled();
      return button;
    });
    fireEvent.click(autoTag);

    expect(await screen.findByRole("checkbox", { name: /Prefer the original edition/u })).toBeChecked();
    expect(await screen.findByText("9 of 9 release tracks matched")).toBeInTheDocument();
    expect(screen.getByText(/1 extra local track/u)).toBeInTheDocument();
    expect(screen.getByRole("textbox", { name: "Original year" })).toHaveValue("1990");
    expect(screen.getByRole("textbox", { name: "Release year" })).toHaveValue("2008");

    const removeShadows = screen.getByRole("checkbox", { name: /Remove unmatched.*Shadows/u });
    fireEvent.click(screen.getByRole("button", { name: "Select all extras (1)" }));
    expect(removeShadows).toBeChecked();
    fireEvent.click(screen.getByRole("button", { name: "Clear extra selection" }));
    expect(removeShadows).not.toBeChecked();
    fireEvent.click(screen.getByRole("button", { name: "Select all extras (1)" }));
    fireEvent.click(screen.getByRole("button", { name: "Apply, rename & move 1 extra" }));
    const confirmation = screen.getByRole("alertdialog", { name: "Move 1 unmatched track out of this album?" });
    expect(confirmation).toHaveTextContent("Shadows");
    expect(confirmation.parentElement).toHaveClass("inbox-extra-confirmation-backdrop");
    fireEvent.keyDown(confirmation, { key: "Escape" });
    expect(screen.queryByRole("alertdialog")).not.toBeInTheDocument();
    expect(screen.getByRole("dialog", { name: "Album Auto-Tagger" })).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Apply, rename & move 1 extra" }));
    fireEvent.click(screen.getByRole("button", { name: "Move to recovery" }));

    await waitFor(() => expect(apply).toHaveBeenCalledTimes(1));
    expect(apply).toHaveBeenCalledWith(expect.objectContaining({
      renameAfterApply: true,
      removeTrackPaths: [expect.stringContaining("Shadows")],
      tracks: expect.arrayContaining([expect.objectContaining({
        values: expect.objectContaining({ year: 1990, releaseYear: 2008, trackTotal: 9 }),
      })]),
    }));
    expect(apply.mock.calls[0]?.[0].tracks).toHaveLength(9);
    expect(await screen.findByText(/moved 1 unmatched track to Aurora recovery/u)).toBeInTheDocument();
  });

  it("lets the user confirm that a misspelled release title belongs to an unmatched local file", async () => {
    const searchResult = await inboxAdapter.searchInboxReleases("Baltimoore", "Freak", 10, true);
    const candidate = searchResult.candidates[0];
    const fullDetail = await inboxAdapter.loadInboxReleaseDetail(candidate);
    vi.spyOn(inboxAdapter, "searchInboxReleases").mockResolvedValue({ ...searchResult, candidates: [candidate] });
    vi.spyOn(inboxAdapter, "loadInboxReleaseDetail").mockResolvedValue({
      ...fullDetail,
      tracks: fullDetail.tracks.map((track, index) => index === 1 ? { ...track, title: "Kahlua Conflusion" } : track),
    });
    const apply = vi.spyOn(inboxAdapter, "applyInboxTags").mockResolvedValue({
      changedTracks: 10,
      renamedTracks: 10,
      removedTracks: 0,
      recoveryPath: null,
      albumPath: "C:\\Music\\Inbox\\Baltimoore - Freak (1990)",
    });
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);

    await screen.findByRole("heading", { name: "Inbox" });
    const autoTag = await waitFor(() => {
      const button = screen.getByRole("button", { name: /Auto-tag.*Ctrl T/u });
      expect(button).toBeEnabled();
      return button;
    });
    fireEvent.click(autoTag);

    expect(await screen.findByText("9 of 10 release tracks matched")).toBeInTheDocument();
    expect(screen.getByText(/1 extra local track/u)).toBeInTheDocument();
    const picker = screen.getByRole("combobox", { name: "Local file for Kahlua Conflusion" });
    expect(picker).toHaveTextContent("02 - Kahlua Confusion.mp3");
    fireEvent.click(picker);
    const list = screen.getByRole("listbox", { name: "Local file for Kahlua Conflusion" });
    expect(within(list).getByRole("option", { name: /Kahlua Confusion\.mp3/u })).toHaveAttribute("aria-selected", "true");
    fireEvent.click(within(list).getByRole("option", { name: /Kahlua Confusion\.mp3/u }));
    expect(screen.queryByRole("listbox")).not.toBeInTheDocument();
    expect(picker).toHaveTextContent("02 - Kahlua Confusion.mp3");
    fireEvent.click(screen.getByRole("button", { name: "Confirm match" }));

    expect(screen.getByText("10 of 10 release tracks matched")).toBeInTheDocument();
    expect(screen.getByText("Confirmed")).toBeInTheDocument();
    expect(screen.getByLabelText("Release title 2")).toHaveValue("Kahlua Conflusion");
    fireEvent.click(screen.getByRole("button", { name: "Apply & rename" }));

    await waitFor(() => expect(apply).toHaveBeenCalledTimes(1));
    expect(apply.mock.calls[0]?.[0].tracks).toHaveLength(10);
    expect(apply).toHaveBeenCalledWith(expect.objectContaining({
      tracks: expect.arrayContaining([expect.objectContaining({
        path: expect.stringContaining("Kahlua Confusion"),
        values: expect.objectContaining({ title: "Kahlua Conflusion", trackNumber: 2 }),
      })]),
    }));
  });

  it("keeps the selected release stable while the Inbox refreshes", async () => {
    const search = vi.spyOn(inboxAdapter, "searchInboxReleases");
    const loadSnapshot = vi.spyOn(inboxAdapter, "loadInboxSnapshot");
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);

    await screen.findByRole("heading", { name: "Inbox" });
    const autoTag = await waitFor(() => {
      const button = screen.getByRole("button", { name: /Auto-tag.*Ctrl T/u });
      expect(button).toBeEnabled();
      return button;
    });
    fireEvent.click(autoTag);
    await waitFor(() => expect(screen.getByLabelText("Release title 1")).toHaveValue("Memories Calling"));
    expect(search).toHaveBeenCalledTimes(1);

    fireEvent.focus(window);
    await waitFor(() => expect(loadSnapshot).toHaveBeenCalledTimes(2));

    expect(search).toHaveBeenCalledTimes(1);
    expect(screen.getByLabelText("Release title 1")).toHaveValue("Memories Calling");
    expect(screen.getByRole("button", { name: "Apply & rename" })).toBeEnabled();
  });

  it("searches again when Enter is pressed in the Album field", async () => {
    const search = vi.spyOn(inboxAdapter, "searchInboxReleases");
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);

    await screen.findByRole("heading", { name: "Inbox" });
    const autoTag = await waitFor(() => {
      const button = screen.getByRole("button", { name: /Auto-tag.*Ctrl T/u });
      expect(button).toBeEnabled();
      return button;
    });
    fireEvent.click(autoTag);
    await waitFor(() => expect(screen.getByLabelText("Release title 1")).toHaveValue("Memories Calling"));
    expect(search).toHaveBeenCalledTimes(1);

    const album = within(screen.getByRole("dialog", { name: "Album Auto-Tagger" }).querySelector<HTMLElement>(".inbox-tagger__search")!).getByRole("textbox", { name: "Album" });
    fireEvent.change(album, { target: { value: "Wrecked Again" } });
    fireEvent.submit(album);

    await waitFor(() => expect(search).toHaveBeenCalledTimes(2));
    expect(search).toHaveBeenLastCalledWith(expect.any(String), "Wrecked Again", expect.anything(), expect.anything());
  });

  it("requires readiness before previewing a library move", async () => {
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);

    await screen.findByRole("heading", { name: "Inbox" });
    fireEvent.change(screen.getByRole("combobox", { name: "Library destination" }), { target: { value: "general" } });

    expect(screen.getByRole("button", { name: "Preview move" })).toBeDisabled();
    expect(screen.getByText("Uses the same reviewed, preview-first flow as Add Music.")).toBeInTheDocument();
  });

  it.each(["same folder", "different folders", "extended Windows paths"])("moves only the selected albums using %s", async (scope) => {
    const snapshot = await inboxAdapter.loadInboxSnapshot();
    const first = snapshot.albums[0];
    const albums = ["Freak", "Unselected album", "Neon Nights"].map((album, index) => {
      const root = scope === "different folders" && index === 2 ? "D:\\Bandcamp" : "C:\\Music\\Inbox";
      const prefix = scope === "extended Windows paths" ? "\\\\?\\" : "";
      const path = `${prefix}${root}\\${album}`;
      return {
        ...first, id: `move-${index}`, album, folderName: album, path,
        readiness: { ready: index !== 1, issues: index === 1 ? ["Missing genre"] : [] },
        tracks: first.tracks.map((track) => ({ ...track, album, path: track.path.replace(first.path, path) })),
      };
    });
    const load = vi.spyOn(inboxAdapter, "loadInboxSnapshot").mockResolvedValue({ ...snapshot, albums });
    const preview = vi.spyOn(libraryIntakeAdapter, "previewSelection").mockImplementation(async ({ targets }) => ({
      ...libraryPreview("selected-batch", 80, targets[0].sourcePath, "general", targets.length),
      albums: targets.map(({ sourcePath, category }) => {
        const album = albums.find((item) => item.path === sourcePath)!;
        const displayPath = sourcePath.replace(/^\\\\\?\\/, "").toLowerCase();
        return { sourcePath: displayPath, destinationPath: `D:\\${category}\\${album.album}`, artist: first.artist!, album: album.album, year: "1990", trackCount: 10, action: "add" as const, existingTrackCount: 0, matchedTrackCount: 0, existingRatedTrackCount: 0, existingLovedTrackCount: 0 };
      }),
    }));
    const apply = vi.spyOn(libraryIntakeAdapter, "apply").mockImplementation(async ({ planId, sessionId }) => ({
      planId, sessionId, status: "completed", albumCount: 2, trackCount: 20, movedAlbumCount: 2,
      importRunId: sessionId, backupPath: "one-backup.sqlite3", cleanupWarnings: [], albums: [],
    }));
    const catalogChanged = vi.fn();
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={catalogChanged} />);

    await screen.findByRole("row", { name: /Freak by/ });
    fireEvent.click(screen.getByRole("row", { name: /Neon Nights by/ }), { shiftKey: true });
    fireEvent.click(screen.getByRole("row", { name: /Unselected album by/ }), { ctrlKey: true });
    fireEvent.click(screen.getByRole("button", { name: "Move selected (2)" }));
    expect(screen.getByRole("dialog", { name: "Add selected albums to library" })).toBeInTheDocument();
    expect(screen.queryByRole("combobox", { name: /Library destination for .*Unselected album/ })).not.toBeInTheDocument();
    expect(screen.queryByText("1 album is not ready.")).not.toBeInTheDocument();
    const bulkDestination = screen.getByRole("combobox", { name: "Destination for all albums" });
    fireEvent.change(bulkDestination, { target: { value: "general" } });
    fireEvent.change(screen.getByRole("combobox", { name: `Library destination for ${first.artist} — Neon Nights` }), { target: { value: "synthwave" } });
    expect(bulkDestination).toHaveValue("");
    expect(screen.getByRole("option", { name: "Mixed destinations" })).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Preview destinations" }));

    const add = await screen.findByRole("button", { name: "Add 2 albums" });
    expect(preview).toHaveBeenCalledExactlyOnceWith({ targets: [
      { sourcePath: albums[0].path, category: "general", albumOnly: true },
      { sourcePath: albums[2].path, category: "synthwave", albumOnly: true },
    ] });
    load.mockResolvedValue({ ...snapshot, albums: [albums[1]] });
    fireEvent.click(add);
    expect(await screen.findByText("2 albums moved and library catalog updated.")).toBeInTheDocument();
    expect(apply).toHaveBeenCalledExactlyOnceWith({ planId: "selected-batch", sessionId: 80 });
    expect(catalogChanged).toHaveBeenCalledTimes(1);
    expect(screen.getByRole("row", { name: /Unselected album by/ })).toBeInTheDocument();
    expect(screen.queryByRole("row", { name: /Freak by/ })).not.toBeInTheDocument();
    expect(screen.queryByRole("row", { name: /Neon Nights by/ })).not.toBeInTheDocument();
  });

  it("sets one destination for 24 selected albums and requires a new preview after changing it", async () => {
    const snapshot = await inboxAdapter.loadInboxSnapshot();
    const first = snapshot.albums[0];
    const albums = Array.from({ length: 25 }, (_, index) => ({
      ...first, id: `bulk-${index}`, album: `Album ${index + 1}`, path: `C:\\Music\\Inbox\\Album ${index + 1}`,
      readiness: { ready: index < 24, issues: index === 24 ? ["Missing genre"] : [] },
    }));
    const load = vi.spyOn(inboxAdapter, "loadInboxSnapshot").mockResolvedValue({ ...snapshot, albums });
    const preview = vi.spyOn(libraryIntakeAdapter, "previewSelection").mockImplementation(async ({ targets }) => ({
      ...libraryPreview(`batch-${targets[0].category}`, 100, targets[0].sourcePath, targets[0].category, targets.length),
      albums: targets.map(({ sourcePath, category }) => ({ sourcePath, destinationPath: `D:\\${category}\\${sourcePath.split("\\").pop()}`, artist: "Baltimoore", album: sourcePath, year: "1990", trackCount: 10, action: "add" as const, existingTrackCount: 0, matchedTrackCount: 0, existingRatedTrackCount: 0, existingLovedTrackCount: 0 })),
    }));
    const apply = vi.spyOn(libraryIntakeAdapter, "apply").mockImplementation(async ({ planId, sessionId }) => ({
      planId, sessionId, status: "completed", albumCount: 24, trackCount: 240, movedAlbumCount: 24,
      importRunId: sessionId, backupPath: null, cleanupWarnings: [], albums: [],
    }));
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);
    await screen.findByRole("row", { name: "Album 1 by Baltimoore" });
    fireEvent.click(screen.getByRole("row", { name: "Album 24 by Baltimoore" }), { shiftKey: true });
    fireEvent.click(screen.getByRole("button", { name: "Move selected (24)" }));
    const bulkDestination = screen.getByRole("combobox", { name: "Destination for all albums" });
    fireEvent.change(bulkDestination, { target: { value: "general" } });
    for (const select of screen.getAllByRole("combobox", { name: /^Library destination for/ })) {
      expect(select).toHaveValue("general");
    }
    fireEvent.click(screen.getByRole("button", { name: "Preview destinations" }));
    await screen.findByRole("button", { name: "Add 24 albums" });
    expect(preview).toHaveBeenCalledExactlyOnceWith({ targets: albums.slice(0, 24).map((album) => ({ sourcePath: album.path, category: "general", albumOnly: true })) });

    fireEvent.change(bulkDestination, { target: { value: "scores" } });
    expect(screen.queryByRole("button", { name: "Add 24 albums" })).not.toBeInTheDocument();
    expect(apply).not.toHaveBeenCalled();
    fireEvent.click(screen.getByRole("button", { name: "Preview destinations" }));
    const add = await screen.findByRole("button", { name: "Add 24 albums" });
    expect(preview).toHaveBeenNthCalledWith(2, { targets: albums.slice(0, 24).map((album) => ({ sourcePath: album.path, category: "scores", albumOnly: true })) });
    load.mockResolvedValue({ ...snapshot, albums: [albums[24]] });
    fireEvent.click(add);
    expect(await screen.findByText("24 albums moved and library catalog updated.")).toBeInTheDocument();
    expect(apply).toHaveBeenCalledExactlyOnceWith({ planId: "batch-scores", sessionId: 100 });
    expect(screen.getByRole("row", { name: "Album 25 by Baltimoore" })).toBeInTheDocument();
  });

  it("disables moving an empty selection and blocks a selected album that is not ready", async () => {
    const preview = vi.spyOn(libraryIntakeAdapter, "preview");
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);
    const row = await screen.findByRole("row", { name: /Freak by/ });
    fireEvent.click(row, { ctrlKey: true });
    expect(screen.getByRole("button", { name: "Move selected" })).toBeDisabled();
    fireEvent.click(row);
    fireEvent.click(screen.getByRole("button", { name: "Move selected (1)" }));
    expect(screen.getByRole("dialog", { name: "Add selected album to library" })).toBeInTheDocument();
    expect(screen.getByText("1 album is not ready.")).toBeInTheDocument();
    fireEvent.change(screen.getByRole("combobox", { name: "Library destination for Baltimoore — Freak" }), { target: { value: "general" } });
    expect(screen.getByRole("button", { name: "Preview destinations" })).toBeDisabled();
    expect(preview).not.toHaveBeenCalled();
  });

  it("rejects a selected-album preview that also includes a nested album", async () => {
    const snapshot = await inboxAdapter.loadInboxSnapshot();
    const album = { ...snapshot.albums[0], readiness: { ready: true, issues: [] } };
    vi.spyOn(inboxAdapter, "loadInboxSnapshot").mockResolvedValue({ ...snapshot, albums: [album] });
    vi.spyOn(libraryIntakeAdapter, "preview").mockResolvedValue(libraryPreview("nested-plan", 90, album.path, "general", 2));
    const apply = vi.spyOn(libraryIntakeAdapter, "apply");
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);
    fireEvent.click(await screen.findByRole("button", { name: "Move selected (1)" }));
    fireEvent.change(screen.getByRole("combobox", { name: "Library destination for Baltimoore — Freak" }), { target: { value: "general" } });
    fireEvent.click(screen.getByRole("button", { name: "Preview destinations" }));
    expect(await screen.findByText(/did not preview as only the selected album/)).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Add 1 album" })).not.toBeInTheDocument();
    expect(apply).not.toHaveBeenCalled();
  });

  it("adds a monitored folder through the reviewed library, cover, and catalog workflow", async () => {
    const snapshot = await inboxAdapter.loadInboxSnapshot();
    vi.spyOn(inboxAdapter, "loadInboxSnapshot").mockResolvedValue({
      ...snapshot,
      albums: snapshot.albums.map((album) => ({ ...album, genre: "Hard Rock", readiness: { ready: true, issues: [] } })),
    });
    let previewSequence = 0;
    const preview = vi.spyOn(libraryIntakeAdapter, "preview").mockImplementation(async ({ sourcePath, category }) => {
      previewSequence += 1;
      return libraryPreview(`folder-plan-${previewSequence}`, 40 + previewSequence, sourcePath, category, 1);
    });
    const apply = vi.spyOn(libraryIntakeAdapter, "apply").mockResolvedValue({
      planId: "folder-plan-2", sessionId: 42, status: "completed", albumCount: 1, trackCount: 10,
      movedAlbumCount: 1, importRunId: 7, backupPath: null, cleanupWarnings: [],
      albums: [{ sourcePath: "C:\\Music\\Inbox\\Baltimoore - Freak", destinationPath: "D:\\Music\\Baltimoore - Freak", action: "add", recoveryPath: null, cleanupStatus: "removed" }],
    });
    const catalogChanged = vi.fn();
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={catalogChanged} />);

    await screen.findByRole("heading", { name: "Inbox" });
    fireEvent.click(screen.getByRole("button", { name: "Add Inbox to library" }));
    expect(screen.getByRole("dialog", { name: "Add Inbox to library" })).toBeInTheDocument();
    fireEvent.change(screen.getByRole("combobox", { name: "Library destination for Inbox" }), { target: { value: "general" } });
    fireEvent.click(screen.getByRole("button", { name: "Preview destinations" }));

    await waitFor(() => expect(preview).toHaveBeenCalledWith({ sourcePath: "C:\\Music\\Inbox", category: "general" }));
    expect(await screen.findByText(/1 album · 10 tracks → D:\\Music/)).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Add 1 album" }));

    await waitFor(() => expect(apply).toHaveBeenCalledTimes(1));
    expect(preview).toHaveBeenCalledTimes(1);
    expect(apply).toHaveBeenCalledWith({ planId: "folder-plan-1", sessionId: 41 });
    expect(catalogChanged).toHaveBeenCalledTimes(1);
    expect(await screen.findByText("1 album moved and library catalog updated.")).toBeInTheDocument();
  });

  it("previews and applies every non-empty monitored folder from All folders", async () => {
    const snapshot = await inboxAdapter.loadInboxSnapshot();
    const first = { ...snapshot.albums[0], genre: "Hard Rock", readiness: { ready: true, issues: [] } };
    const second = {
      ...first,
      id: "preview-bandcamp",
      path: "D:\\Bandcamp\\Neon Nights",
      folderName: "Neon Nights",
      album: "Neon Nights",
      tracks: first.tracks.map((track) => ({ ...track, path: track.path.replace("C:\\Music\\Inbox\\Baltimoore - Freak", "D:\\Bandcamp\\Neon Nights") })),
    };
    vi.spyOn(inboxAdapter, "loadInboxSnapshot").mockResolvedValue({ ...snapshot, albums: [first, second] });
    const preview = vi.spyOn(libraryIntakeAdapter, "previewSelection").mockImplementation(async ({ targets }) => ({
      ...libraryPreview("all-batch", 51, targets[0].sourcePath, "general", 2),
      albums: [first, second].map((album, index) => ({ sourcePath: album.path, destinationPath: `D:\\${targets[index].category}\\${album.folderName}`, artist: album.artist!, album: album.album!, year: "1990", trackCount: 10, action: "add" as const, existingTrackCount: 0, matchedTrackCount: 0, existingRatedTrackCount: 0, existingLovedTrackCount: 0 })),
    }));
    const apply = vi.spyOn(libraryIntakeAdapter, "apply").mockImplementation(async ({ planId, sessionId }) => ({
      planId, sessionId, status: "completed", albumCount: 2, trackCount: 20, movedAlbumCount: 2,
      importRunId: sessionId, backupPath: null, cleanupWarnings: [], albums: [],
    }));
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);

    await screen.findByRole("heading", { name: "Inbox" });
    fireEvent.click(screen.getByRole("button", { name: "Add All folders to library" }));
    fireEvent.change(screen.getByRole("combobox", { name: "Library destination for Inbox" }), { target: { value: "general" } });
    fireEvent.change(screen.getByRole("combobox", { name: "Library destination for Bandcamp" }), { target: { value: "synthwave" } });
    fireEvent.click(screen.getByRole("button", { name: "Preview destinations" }));

    await screen.findByRole("button", { name: "Add 2 albums" });
    expect(preview).toHaveBeenCalledExactlyOnceWith({ targets: [
      { sourcePath: "C:\\Music\\Inbox", category: "general", albumOnly: false },
      { sourcePath: "D:\\Bandcamp", category: "synthwave", albumOnly: false },
    ] });
    fireEvent.click(screen.getByRole("button", { name: "Add 2 albums" }));
    await waitFor(() => expect(apply).toHaveBeenCalledExactlyOnceWith({ planId: "all-batch", sessionId: 51 }));
    expect(await screen.findByText("2 albums moved and library catalog updated.")).toBeInTheDocument();
  });

  it("retries an unchanged Inbox intake when catalog synchronization makes the fresh plan stale", async () => {
    const snapshot = await inboxAdapter.loadInboxSnapshot();
    vi.spyOn(inboxAdapter, "loadInboxSnapshot").mockResolvedValue({
      ...snapshot,
      albums: snapshot.albums.map((album) => ({ ...album, genre: "Hard Rock", readiness: { ready: true, issues: [] } })),
    });
    let previewSequence = 0;
    const preview = vi.spyOn(libraryIntakeAdapter, "preview").mockImplementation(async ({ sourcePath, category }) => {
      previewSequence += 1;
      return libraryPreview(`retry-plan-${previewSequence}`, 70 + previewSequence, sourcePath, category, 1);
    });
    const apply = vi.spyOn(libraryIntakeAdapter, "apply")
      .mockRejectedValueOnce(new Error("The source albums or active catalog changed after preview. Prepare the batch again (stalePlan)"))
      .mockResolvedValue({
        planId: "retry-plan-2", sessionId: 72, status: "completed", albumCount: 1, trackCount: 10,
        movedAlbumCount: 1, importRunId: 7, backupPath: null, cleanupWarnings: [],
        albums: [{ sourcePath: "source", destinationPath: "destination", action: "add", recoveryPath: null, cleanupStatus: "removed" }],
      });
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);

    await screen.findByRole("heading", { name: "Inbox" });
    fireEvent.click(screen.getByRole("button", { name: "Add Inbox to library" }));
    fireEvent.change(screen.getByRole("combobox", { name: "Library destination for Inbox" }), { target: { value: "general" } });
    fireEvent.click(screen.getByRole("button", { name: "Preview destinations" }));
    fireEvent.click(await screen.findByRole("button", { name: "Add 1 album" }));

    await waitFor(() => expect(apply).toHaveBeenCalledTimes(2));
    expect(preview).toHaveBeenCalledTimes(2);
    expect(apply).toHaveBeenNthCalledWith(1, { planId: "retry-plan-1", sessionId: 71 });
    expect(apply).toHaveBeenNthCalledWith(2, { planId: "retry-plan-2", sessionId: 72 });
    expect(await screen.findByText("1 album moved and library catalog updated.")).toBeInTheDocument();
  });

  it("stops when a fresh apply-time preview no longer matches the reviewed intake", async () => {
    const snapshot = await inboxAdapter.loadInboxSnapshot();
    vi.spyOn(inboxAdapter, "loadInboxSnapshot").mockResolvedValue({
      ...snapshot,
      albums: snapshot.albums.map((album) => ({ ...album, genre: "Hard Rock", readiness: { ready: true, issues: [] } })),
    });
    let previewSequence = 0;
    vi.spyOn(libraryIntakeAdapter, "preview").mockImplementation(async ({ sourcePath, category }) => {
      previewSequence += 1;
      const preview = libraryPreview(`changed-plan-${previewSequence}`, 60 + previewSequence, sourcePath, category, 1);
      return previewSequence === 1 ? preview : { ...preview, trackCount: 11 };
    });
    const apply = vi.spyOn(libraryIntakeAdapter, "apply")
      .mockRejectedValueOnce(new Error("The source albums or active catalog changed after preview. Prepare the batch again (stalePlan)"));
    render(<Inbox onOpenMetadataSettings={vi.fn()} onCatalogChanged={vi.fn()} />);

    await screen.findByRole("heading", { name: "Inbox" });
    fireEvent.click(screen.getByRole("button", { name: "Add Inbox to library" }));
    fireEvent.change(screen.getByRole("combobox", { name: "Library destination for Inbox" }), { target: { value: "general" } });
    fireEvent.click(screen.getByRole("button", { name: "Preview destinations" }));
    fireEvent.click(await screen.findByRole("button", { name: "Add 1 album" }));

    expect(await screen.findByText("Inbox changed after review. Preview destinations again before adding it to the library.")).toBeInTheDocument();
    expect(apply).toHaveBeenCalledTimes(1);
  });
});

function libraryPreview(planId: string, sessionId: number, sourcePath: string, category: LibraryIntakeCategoryId, albumCount: number): LibraryIntakePreview {
  const destinationRoot = category === "general" ? "D:\\Music" : category === "scores" ? "D:\\Scores" : "D:\\Synthwave";
  return {
    planId,
    sessionId,
    sourcePath,
    category: { id: category, label: category, destinationRoot },
    albumCount,
    trackCount: albumCount * 10,
    delta: { addedTracks: albumCount * 10, changedTracks: 0, removedTracks: 0, addedAlbums: albumCount, changedAlbums: 0, removedAlbums: 0 },
    albums: [],
    canApply: true,
  };
}
