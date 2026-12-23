import { useSyncExternalStore } from "react";
import { convertInboxLossless, type InboxAlbum } from "./inbox";

export interface InboxConversionProgress {
  /** 1-based position of the album being converted. */
  current: number;
  total: number;
  albumName: string;
  stopping: boolean;
}

export interface InboxConversionFailedAlbum {
  albumPath: string;
  albumName: string;
  /** One reason per failed track, or a single reason when the whole album failed. */
  reasons: string[];
}

export interface InboxConversionOutcome {
  convertedTracks: number;
  deletedSources: number;
  convertedAlbums: number;
  failedTracks: number;
  failedAlbums: number;
  /** Albums never started because the user stopped the run. */
  skippedAlbums: number;
}

interface InboxConversionState {
  progress: InboxConversionProgress | null;
  outcome: InboxConversionOutcome | null;
  /** Failures of the latest run, kept until dismissed or a new run starts. */
  failedAlbums: InboxConversionFailedAlbum[];
}

// Kept outside the Inbox component so a long run survives leaving the page.
let state: InboxConversionState = { progress: null, outcome: null, failedAlbums: [] };
const listeners = new Set<() => void>();

function update(next: Partial<InboxConversionState>) {
  state = { ...state, ...next };
  listeners.forEach((listener) => listener());
}

function stopRequested() {
  return state.progress?.stopping ?? false;
}

function subscribe(listener: () => void) {
  listeners.add(listener);
  return () => { listeners.delete(listener); };
}

export function useInboxConversion(): InboxConversionState {
  return useSyncExternalStore(subscribe, () => state);
}

/** Returns a finished run's outcome once, so it is reported only once. */
export function takeInboxConversionOutcome(): InboxConversionOutcome | null {
  const { outcome } = state;
  if (outcome) update({ outcome: null });
  return outcome;
}

export function dismissInboxConversionFailures() {
  update({ failedAlbums: [] });
}

/** Stops after the current album; its tracks still finish. */
export function stopInboxConversion() {
  if (state.progress && !state.progress.stopping) update({ progress: { ...state.progress, stopping: true } });
}

/** Converts albums one at a time; a failing album does not stop the others. */
export async function startInboxConversion(albums: InboxAlbum[]): Promise<void> {
  const targets = albums.filter((album) => album.losslessTrackCount > 0);
  if (!targets.length || state.progress) return;
  const outcome: InboxConversionOutcome = {
    convertedTracks: 0,
    deletedSources: 0,
    convertedAlbums: 0,
    failedTracks: 0,
    failedAlbums: 0,
    skippedAlbums: 0,
  };
  const failedAlbums: InboxConversionFailedAlbum[] = [];
  update({ failedAlbums: [] });
  for (const [index, album] of targets.entries()) {
    if (stopRequested()) {
      outcome.skippedAlbums = targets.length - index;
      break;
    }
    const albumName = album.album ?? album.folderName;
    update({ progress: { current: index + 1, total: targets.length, albumName, stopping: false } });
    try {
      const result = await convertInboxLossless(album.path);
      outcome.convertedTracks += result.convertedTracks;
      outcome.deletedSources += result.deletedSources;
      if (result.convertedTracks) outcome.convertedAlbums += 1;
      if (result.failures.length) {
        outcome.failedTracks += result.failures.length;
        failedAlbums.push({ albumPath: album.path, albumName, reasons: result.failures.map(({ fileName, message }) => `${fileName}: ${message}`) });
      }
    } catch (error) {
      outcome.failedAlbums += 1;
      failedAlbums.push({ albumPath: album.path, albumName, reasons: [error instanceof Error ? error.message : String(error)] });
    }
  }
  update({ progress: null, outcome, failedAlbums });
}
