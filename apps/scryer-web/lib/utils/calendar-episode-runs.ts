export type CalendarRunEpisode = {
  titleId: string;
  libraryId: string;
  titleFacet: string;
  seasonNumber: string | null;
  episodeNumber: string | null;
  episodeTitle: string | null;
  airDate: string | null;
  airDateEstimated?: boolean;
  monitored: boolean;
};

/** An episode, or the first of a run of consecutive ones shown as one item. */
export type WithRun<T> = T & {
  /** Every episode of the run, in order. Absent for a single episode. */
  run?: T[];
};

function wholeNumber(value: string | null): number | null {
  return value && /^\d+$/.test(value.trim()) ? Number(value) : null;
}

/**
 * Joins the consecutive episodes one season of a title releases at the same
 * time into a single item. Episodes that differ in monitoring stay apart, and
 * so do ones on either side of a gap in the numbering.
 */
export function groupEpisodeRuns<T extends CalendarRunEpisode>(
  episodes: readonly T[],
): WithRun<T>[] {
  const releases = new Map<string, { episode: T; number: number }[]>();
  const items: WithRun<T>[] = [];
  for (const episode of episodes) {
    const number = wholeNumber(episode.episodeNumber);
    if (episode.titleFacet === "movie" || !episode.airDate || number === null) {
      items.push(episode);
      continue;
    }
    const key = JSON.stringify([
      episode.titleId,
      episode.libraryId,
      episode.seasonNumber,
      episode.airDate,
      Boolean(episode.airDateEstimated),
      episode.monitored,
    ]);
    const release = releases.get(key);
    if (release) release.push({ episode, number });
    else releases.set(key, [{ episode, number }]);
  }
  for (const release of releases.values()) {
    release.sort((a, b) => a.number - b.number);
    let start = 0;
    for (let next = 1; next <= release.length; next += 1) {
      if (
        next < release.length &&
        release[next].number === release[next - 1].number + 1
      ) {
        continue;
      }
      const run = release.slice(start, next).map(({ episode }) => episode);
      items.push(run.length > 1 ? { ...run[0], run } : run[0]);
      start = next;
    }
  }
  return items;
}

/** `5`, or `5-7` for a run. */
export function episodeNumberLabel<T extends CalendarRunEpisode>(
  item: WithRun<T>,
): string | null {
  const last = item.run?.at(-1)?.episodeNumber;
  return last ? `${item.episodeNumber}-${last}` : item.episodeNumber;
}

/** Upstream text, or null when it is blank or only says "TBA". */
export function realText(text: string | null | undefined): string | null {
  const trimmed = text?.trim();
  return trimmed && !/^(tba|tbd)\.?$/i.test(trimmed) ? trimmed : null;
}

/**
 * Whether the episode's title says anything. Upstream fills unannounced ones
 * with "TBA" or with the episode's own number, as in "Episode 5".
 */
export function hasRealEpisodeTitle(
  episode: Pick<CalendarRunEpisode, "episodeTitle" | "episodeNumber">,
): boolean {
  const title = realText(episode.episodeTitle);
  if (!title) return false;
  const numbered = /^[\p{L}.]+\s*#?(\d+)$/u.exec(title);
  return (
    !numbered || Number(numbered[1]) !== wholeNumber(episode.episodeNumber)
  );
}
