/**
 * The series mapping table's flags: which disc titles still need an episode,
 * and which episodes more than one title claims. A title may hold several
 * episodes; an episode belongs to one title.
 */

import type { OpticalTitlePart } from "./optical-piece-types.ts";

/** The episodes assigned to each disc title, by title id. */
export type OpticalEpisodeAssignments = ReadonlyMap<string, readonly string[]>;

export type OpticalMappingFlags = {
  /** Titles to import that have no episode yet. */
  needsEpisode: Set<string>;
  /** Titles holding an episode another title holds too. */
  overlapping: Set<string>;
  /** The episodes more than one title holds. */
  overlappingEpisodes: Set<string>;
};

/**
 * Flag the rows of the mapping table. `skipped` titles are not imported, so
 * they need no episode and take part in no overlap.
 */
export function opticalMappingFlags(
  titleIds: readonly string[],
  assignments: OpticalEpisodeAssignments,
  skipped: ReadonlySet<string> = new Set(),
): OpticalMappingFlags {
  const holders = new Map<string, string[]>();
  const needsEpisode = new Set<string>();
  for (const titleId of titleIds) {
    if (skipped.has(titleId)) continue;
    const episodes = assignments.get(titleId) ?? [];
    if (episodes.length === 0) {
      needsEpisode.add(titleId);
      continue;
    }
    for (const episodeId of new Set(episodes)) {
      const list = holders.get(episodeId);
      if (list) list.push(titleId);
      else holders.set(episodeId, [titleId]);
    }
  }
  const overlapping = new Set<string>();
  const overlappingEpisodes = new Set<string>();
  for (const [episodeId, titles] of holders) {
    if (titles.length < 2) continue;
    overlappingEpisodes.add(episodeId);
    for (const titleId of titles) overlapping.add(titleId);
  }
  return { needsEpisode, overlapping, overlappingEpisodes };
}

/** Assign `episodeIds` to one title, leaving the others as they are. */
export function assignOpticalEpisodes(
  assignments: OpticalEpisodeAssignments,
  titleId: string,
  episodeIds: readonly string[],
): Map<string, readonly string[]> {
  const next = new Map(assignments);
  const unique = [...new Set(episodeIds)];
  if (unique.length === 0) next.delete(titleId);
  else next.set(titleId, unique);
  return next;
}

/**
 * The titles a series disc's confirmation sends: each title given at least
 * one episode, with its episodes, in disc order. A title left without an
 * episode is not imported.
 */
export function opticalMappingSelection(
  titleIds: readonly string[],
  assignments: OpticalEpisodeAssignments,
): { discTitleId: string; episodeIds: string[] }[] {
  return titleIds.flatMap((titleId) => {
    const episodeIds = [...new Set(assignments.get(titleId) ?? [])];
    return episodeIds.length > 0 ? [{ discTitleId: titleId, episodeIds }] : [];
  });
}

/**
 * The season a title's episodes are in, by its first episode whose season
 * is known; null while it has none. One title is one file, and one file
 * lands in one season folder, so a title takes episodes of that season only.
 */
export function opticalTitleSeason(
  episodeIds: readonly string[],
  seasonOf: ReadonlyMap<string, number>,
): number | null {
  for (const episodeId of episodeIds) {
    const season = seasonOf.get(episodeId);
    if (season !== undefined) return season;
  }
  return null;
}

/**
 * What a title holds once `chosen` replaces `held` in its picker. A title
 * takes episodes of one season, so choosing one of another season drops the
 * episodes of the season it had.
 */
export function opticalEpisodesOfOneSeason(
  held: readonly string[],
  chosen: readonly string[],
  seasonOf: ReadonlyMap<string, number>,
): string[] {
  const before = new Set(held);
  const added = chosen.filter((id) => !before.has(id));
  const season =
    opticalTitleSeason(added, seasonOf) ?? opticalTitleSeason(chosen, seasonOf);
  if (season === null) return [...chosen];
  return chosen.filter((id) => (seasonOf.get(id) ?? season) === season);
}

/** The titles whose episodes are in more than one season. */
export function opticalMixedSeasonTitles(
  assignments: OpticalEpisodeAssignments,
  seasonOf: ReadonlyMap<string, number>,
): Set<string> {
  const mixed = new Set<string>();
  for (const [titleId, episodeIds] of assignments) {
    const seasons = new Set(
      episodeIds.flatMap((episodeId) => {
        const season = seasonOf.get(episodeId);
        return season === undefined ? [] : [season];
      }),
    );
    if (seasons.size > 1) mixed.add(titleId);
  }
  return mixed;
}

/** Whether a title holding episodes is not among the listed titles. */
export function opticalMappingNamesUnlisted(
  titleIds: readonly string[],
  assignments: OpticalEpisodeAssignments,
): boolean {
  const listed = new Set(titleIds);
  for (const [titleId, episodeIds] of assignments) {
    if (episodeIds.length > 0 && !listed.has(titleId)) return true;
  }
  return false;
}

/**
 * Whether a mapping can be confirmed: a title is given an episode, no
 * episode is on two titles, and no title holds episodes of two seasons.
 */
export function opticalMappingConfirmable(
  titleIds: readonly string[],
  assignments: OpticalEpisodeAssignments,
  seasonOf: ReadonlyMap<string, number> = new Map(),
): boolean {
  const chosen = opticalMappingSelection(titleIds, assignments);
  if (chosen.length === 0) return false;
  // Episodes given to a title no longer listed would not be sent, so the
  // title would silently not be imported: wait until it is listed again.
  if (opticalMappingNamesUnlisted(titleIds, assignments)) return false;
  const skipped = new Set(
    titleIds.filter((id) => !chosen.some((title) => title.discTitleId === id)),
  );
  return (
    opticalMappingFlags(titleIds, assignments, skipped).overlapping.size ===
      0 && opticalMixedSeasonTitles(assignments, seasonOf).size === 0
  );
}

/**
 * A confirmation the server refused, and the rows it concerns: the titles
 * it names, and the titles holding an episode it names.
 */
export type OpticalMappingRefusal = {
  /** What to say, in the viewer's language when the code is known. */
  message: string;
  titleIds: ReadonlySet<string>;
};

/**
 * The rows a refusal concerns, from its `titleIds` and `episodeIds` facts;
 * null when it names neither, so it is not a row's to show.
 */
export function opticalMappingRefusal(
  message: string,
  facts: { titleIds: readonly string[]; episodeIds: readonly string[] },
  assignments: OpticalEpisodeAssignments,
): OpticalMappingRefusal | null {
  const titleIds = new Set(facts.titleIds);
  if (facts.episodeIds.length > 0) {
    const episodes = new Set(facts.episodeIds);
    for (const [titleId, episodeIds] of assignments) {
      if (episodeIds.some((episodeId) => episodes.has(episodeId))) {
        titleIds.add(titleId);
      }
    }
  }
  return titleIds.size > 0 ? { message, titleIds } : null;
}

/** The assignments a confirmed selection holds, to show it again. */
export function opticalAssignmentsFrom(
  titles: readonly { discTitleId: string; episodeIds: readonly string[] }[],
): Map<string, readonly string[]> {
  return new Map(
    titles
      .filter((title) => title.episodeIds.length > 0)
      .map((title) => [title.discTitleId, [...title.episodeIds]]),
  );
}

/** A disc title the mapping lists, with the title it is a part of. */
export type OpticalMappingPart = {
  id: string;
  partOf?: OpticalTitlePart | null;
};

/** A part's place in its title: its play item, or its first chapter. */
function partPlace(part: OpticalTitlePart | null | undefined): number {
  return part?.chapters?.first ?? part?.item ?? 0;
}

/**
 * `titles` with each part of a title, a playlist's item or a run of
 * chapters, right after that title, in playing order. A part whose title is
 * not listed stays where it is; every other title keeps its place.
 */
export function opticalTitlesGrouped<T extends OpticalMappingPart>(
  titles: readonly T[],
): T[] {
  const listed = new Set(
    titles.filter((title) => !title.partOf).map((title) => title.id),
  );
  const parts = new Map<string, T[]>();
  for (const title of titles) {
    const parent = title.partOf?.titleId;
    if (parent === undefined || !listed.has(parent)) continue;
    const list = parts.get(parent);
    if (list) list.push(title);
    else parts.set(parent, [title]);
  }
  const ordered: T[] = [];
  for (const title of titles) {
    const parent = title.partOf?.titleId;
    if (parent !== undefined && listed.has(parent)) continue;
    ordered.push(title);
    const own = parts.get(title.id);
    if (own && !title.partOf) {
      own.sort((a, b) => partPlace(a.partOf) - partPlace(b.partOf));
      ordered.push(...own);
      parts.delete(title.id);
    }
  }
  return ordered;
}
