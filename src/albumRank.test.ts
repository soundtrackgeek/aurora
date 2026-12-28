import { describe, expect, it } from "vitest";
import { albumRankPool, withAlbumArtistRanks, withAlbumYearRanks, type AlbumSummary } from "./library";

function album(id: string, originalYear: number | null, genre: string, albumScore: number | null, rating = 3): AlbumSummary {
  return {
    id, title: id, artist: "Artist", releaseYear: 1990, originalYear, genre, albumScore, rating,
    totalTracks: 10, ratedTracks: 10, lovedTracks: 0, durationSeconds: 3_000,
  };
}

describe("album year ranks", () => {
  it("ranks by Album Score alone, within the original year", () => {
    const ranks = Object.fromEntries(withAlbumYearRanks([
      // A higher star rating never outranks a higher Album Score.
      album("high-rating", 2026, "Rock", 8, 5),
      album("high-score", 2026, "Rock", 9.5, 2),
      album("tie", 2026, "Synthpop", 9.5, 1),
      album("other-year", 2025, "Rock", 1),
      album("unscored", 2026, "Rock", null),
      album("no-year", null, "Rock", 50),
    ]).map((entry) => [entry.id, entry.yearRank]));
    expect(ranks).toEqual({
      "high-score": 1, tie: 1, "high-rating": 3, "other-year": 1, unscored: null, "no-year": null,
    });
  });

  it("ranks every album among the fully rated ones only", () => {
    const partial = { ...album("partial", 2026, "Rock", 400), ratedTracks: 1 };
    const ranks = Object.fromEntries(withAlbumYearRanks([
      partial,
      album("done-high", 2026, "Rock", 9),
      album("done-low", 2026, "Rock", 3),
      { ...album("partial-mid", 2026, "Rock", 5), ratedTracks: 4 },
    ]).map((entry) => [entry.id, entry.yearRank]));
    // A partly rated album never pushes a finished one down.
    expect(ranks).toEqual({ partial: 1, "done-high": 1, "done-low": 2, "partial-mid": 2 });
  });

  it("keeps scores and soundtracks in their own pools", () => {
    const ranks = Object.fromEntries(withAlbumYearRanks([
      album("pop", 2026, "Pop", 4),
      album("tv", 2026, "TV", 600),
      album("game", 2026, "Video Game", 5),
      album("ost", 2026, "Soundtrack", 300),
    ]).map((entry) => [entry.id, entry.yearRank]));
    expect(ranks).toEqual({ pop: 1, tv: 1, game: 2, ost: 1 });
    expect(albumRankPool(" drama ")).toBe("scores");
    expect(albumRankPool("Soundtrack")).toBe("soundtrack");
    expect(albumRankPool(null)).toBe("general");
  });

  it("ranks albums by artist across years within a pool, only once a track is rated", () => {
    const zimmer = (id: string, year: number | null, genre: string, score: number | null, ratedTracks = 10): AlbumSummary => ({
      ...album(id, year, genre, score),
      artist: "Hans Zimmer",
      ratedTracks,
    });
    const ranks = Object.fromEntries(withAlbumArtistRanks([
      zimmer("hz1", 2010, "Sci-Fi", 95),
      zimmer("hz2", 2000, "Soundtrack", 80),
      zimmer("hz3", null, "Drama", 80),
      zimmer("hz4", 1996, "Action", 50),
      zimmer("hz-wip", 2024, "Sci-Fi", 120, 3),
      zimmer("hz-unrated", 2025, "Drama", 99, 0),
      { ...album("other", 2024, "Pop", 10), artist: "Kim Wilde" },
    ]).map((entry) => [entry.id, entry.artistRank]));
    expect(ranks).toEqual({
      hz1: 1,
      hz2: 1,
      hz3: 2,
      hz4: 3,
      "hz-wip": 1,
      "hz-unrated": null,
      other: 1,
    });
  });

  it("leaves soundtracks and scores out of an artist's other album ranks", () => {
    const ranks = Object.fromEntries(withAlbumArtistRanks([
      album("rock", 1956, "Rock & Roll", 28.7),
      album("ost", 1958, "Soundtrack", 28.4),
      album("tv", 1968, "TV", 20),
      album("country", 1969, "Country Soul", 3.5),
    ]).map((entry) => [entry.id, entry.artistRank]));
    expect(ranks).toEqual({ rock: 1, country: 2, ost: 1, tv: 1 });
  });
});
