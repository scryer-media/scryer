import type { TvSeason } from "./tv-app.ts";

/** A show's season as its card on the TV reads it. */
export type TvSeasonCard = TvSeason & {
  /** Episodes that have aired, monitored or not, plus any with a file. */
  episodesAired: number | null;
};

/** Episodes on disk out of the ones that have aired. */
export type TvEpisodeCount = { have: number; aired: number };

/**
 * A season's count. Unmonitored episodes are in it, so a season nobody asked
 * for reads "0 / 8" and one with a few files never reads as complete.
 */
export function tvSeasonCount(season: TvSeasonCard): TvEpisodeCount {
  const have = season.episodesOnDisk ?? 0;
  return { have, aired: Math.max(have, season.episodesAired ?? 0) };
}

/** A show's count: its seasons' counts added up. */
export function tvShowCount(seasons: readonly TvSeasonCard[]): TvEpisodeCount {
  let have = 0;
  let aired = 0;
  for (const season of seasons) {
    const count = tvSeasonCount(season);
    have += count.have;
    aired += count.aired;
  }
  return { have, aired };
}

/** How many monitored episodes have aired and are not on disk. */
export function tvWantedCount(seasons: readonly TvSeasonCard[]): number {
  let wanted = 0;
  for (const season of seasons) {
    wanted += Math.max(
      0,
      (season.episodesExpected ?? 0) - (season.episodesOnDisk ?? 0),
    );
  }
  return wanted;
}

/** What the first button of a title does, or nothing when it needs none. */
export type TvPrimaryAction = "watch" | "search" | "none";

export function tvPrimaryAction({
  links,
  canManage,
  onDisk,
  wanted,
}: {
  /** Servers the title can be watched on. */
  links: number;
  canManage: boolean;
  /** Files, or episodes, on disk. */
  onDisk: number;
  /** Episodes still to be found; a film has none. */
  wanted: number;
}): TvPrimaryAction {
  if (links > 0) return "watch";
  return canManage && (onDisk === 0 || wanted > 0) ? "search" : "none";
}
