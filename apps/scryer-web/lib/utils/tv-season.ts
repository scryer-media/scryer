import { tvMediaState } from "./tv-calendar.ts";

/** A season's episode as the TV lists it. */
export type TvEpisode = {
  id: string;
  episodeNumber: string | null;
  title: string | null;
  airDate: string | null;
  mediaAvailability: { state: string };
};

/** Where an episode stands: on disk, out but not here, or still to come. */
export type TvEpisodeMark = "have" | "missing" | "coming" | "undated";

export function tvEpisodeMark(
  episode: TvEpisode,
  todayKey: string,
): TvEpisodeMark {
  const state = tvMediaState(episode.mediaAvailability.state);
  if (state !== null) {
    switch (state) {
      case "AVAILABLE":
        return "have";
      case "PENDING_SCAN":
      case "SCAN_FAILED":
      case "REVIEW_REQUIRED":
      case "MISSING":
        break;
    }
  }
  const day = episode.airDate?.slice(0, 10);
  // Only a year or a month is known: not aired yet, as the server counts it.
  if (!day || day.length < 10) return "undated";
  return day > todayKey ? "coming" : "missing";
}

/** A season's episodes in their numbered order, the unnumbered ones last. */
export function tvEpisodes<T extends TvEpisode>(episodes: readonly T[]): T[] {
  const place = (episode: T) => {
    const number = Number(episode.episodeNumber);
    return episode.episodeNumber && Number.isFinite(number)
      ? number
      : Number.POSITIVE_INFINITY;
  };
  return episodes
    .map((episode, index) => ({ episode, index, at: place(episode) }))
    .sort((a, b) => (a.at === b.at ? a.index - b.index : a.at < b.at ? -1 : 1))
    .map(({ episode }) => episode);
}

/**
 * A season's episodes on disk out of the ones that have aired. An episode
 * nobody monitors is still one that is not here, so it counts.
 */
export function tvEpisodeCount(
  episodes: readonly TvEpisode[],
  todayKey: string,
): { have: number; aired: number } {
  let have = 0;
  let aired = 0;
  for (const episode of episodes) {
    switch (tvEpisodeMark(episode, todayKey)) {
      case "have":
        have += 1;
        aired += 1;
        break;
      case "missing":
        aired += 1;
        break;
      case "coming":
      case "undated":
        break;
    }
  }
  return { have, aired };
}
