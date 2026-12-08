import { useEffect, useLayoutEffect, useRef, type Dispatch, type SetStateAction } from "react";
import { loadAlbumRanks, type AlbumSummary } from "../../library";

/** Wait for the rating save behind a Score change before asking for fresh ranks. */
export const ALBUM_RANK_REFRESH_DELAY_MS = 900;

function artistKey(album: Pick<AlbumSummary, "artist" | "artistId">): string {
  return album.artistId?.trim() || album.artist.trim().toLowerCase() || "unknown";
}

/**
 * Keeps each visible album's year Rank and artist Rank current. When an album's
 * Score or rated-track count changes, every visible album of the same original
 * year or the same artist is re-ranked, since one album moving can push its
 * neighbours up or down.
 */
export function useAlbumRankRefresh(
  albums: readonly AlbumSummary[],
  setAlbums: Dispatch<SetStateAction<AlbumSummary[]>>,
) {
  const stateRef = useRef(new Map<string, { score: number | null; ratedTracks: number }>());
  const pendingYearsRef = useRef(new Set<number>());
  const pendingArtistsRef = useRef(new Set<string>());
  const timerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const albumsRef = useRef(albums);
  useLayoutEffect(() => {
    albumsRef.current = albums;
  }, [albums]);

  useEffect(() => {
    const previous = stateRef.current;
    const next = new Map<string, { score: number | null; ratedTracks: number }>();
    for (const album of albums) {
      next.set(album.id, { score: album.albumScore, ratedTracks: album.ratedTracks });
      const prev = previous.get(album.id);
      if (prev && (prev.score !== album.albumScore || prev.ratedTracks !== album.ratedTracks)) {
        if (album.originalYear != null) pendingYearsRef.current.add(album.originalYear);
        pendingArtistsRef.current.add(artistKey(album));
      }
    }
    stateRef.current = next;
    if (pendingYearsRef.current.size === 0 && pendingArtistsRef.current.size === 0) return;
    if (timerRef.current) clearTimeout(timerRef.current);
    timerRef.current = setTimeout(() => {
      timerRef.current = null;
      const years = new Set(pendingYearsRef.current);
      const artists = new Set(pendingArtistsRef.current);
      pendingYearsRef.current.clear();
      pendingArtistsRef.current.clear();
      const ids = albumsRef.current
        .filter((album) => (album.originalYear != null && years.has(album.originalYear))
          || artists.has(artistKey(album)))
        .map((album) => album.id);
      if (ids.length === 0) return;
      loadAlbumRanks(ids).then((ranks) => {
        setAlbums((current) => {
          let changed = false;
          const updated = current.map((album) => {
            if (!(album.id in ranks)) return album;
            const fresh = ranks[album.id];
            if ((album.yearRank ?? null) === fresh.yearRank && (album.artistRank ?? null) === fresh.artistRank) {
              return album;
            }
            changed = true;
            return { ...album, yearRank: fresh.yearRank, artistRank: fresh.artistRank };
          });
          return changed ? updated : current;
        });
      }).catch((error: unknown) => {
        console.warn("Aurora could not refresh album ranks", error);
      });
    }, ALBUM_RANK_REFRESH_DELAY_MS);
  }, [albums, setAlbums]);

  useEffect(() => () => {
    if (timerRef.current) clearTimeout(timerRef.current);
  }, []);
}
