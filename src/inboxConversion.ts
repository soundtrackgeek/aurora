import { useSyncExternalStore } from "react";
import { convertInboxLossless, type InboxAlbum } from "./inbox";

export interface InboxConversionProgress {
  /** 1-based position of the album being converted. */
  current: number;
  total: number;
  albumName: string;
  stopping: boolean;
}

export interface InboxConversionOutcome {
  convertedTracks: number;
  deletedSources: number;
  convertedAlbums: number;
  failedTracks: number;
  failedAlbums: number;
  firstFailure: string | null;
  /** Albums never started because the user stopped the run. */
  skippedAlbums: number;
}

interface InboxConversionState {
  progress: InboxConversionProgress | null;
  outcome: InboxConversionOutcome | null;
}

// Kept outside the Inbox component so a long run survives leaving the page.
let state: InboxConversionState = { progress: null, outcome: null };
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
    firstFailure: null,
    skippedAlbums: 0,
  };
  for (const [index, album] of targets.entries()) {
    if (stopRequested()) {
      outcome.skippedAlbums = targets.length - index;
      break;
    }
    const albumName = album.album ?? album.folderName;
    update({ progress: { current: index + 1, total: targets.length, albumName, stopping: false } });
    const failurePrefix = targets.length > 1 ? `${albumName}: ` : "";
    try {
      const result = await convertInboxLossless(album.path);
      outcome.convertedTracks += result.convertedTracks;
      outcome.deletedSources += result.deletedSources;
      if (result.convertedTracks) outcome.convertedAlbums += 1;
      if (result.failures.length) {
        const first = result.failures[0];
        outcome.failedTracks += result.failures.length;
        outcome.firstFailure ??= `${failurePrefix}${first.fileName}: ${first.message}`;
      }
    } catch (error) {
      outcome.failedAlbums += 1;
      outcome.firstFailure ??= `${failurePrefix}${error instanceof Error ? error.message : String(error)}`;
    }
  }
  update({ progress: null, outcome });
}
