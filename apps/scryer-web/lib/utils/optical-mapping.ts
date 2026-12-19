/**
 * The series mapping table's flags: which disc titles still need an episode,
 * and which episodes more than one title claims. A title may hold several
 * episodes; an episode belongs to one title.
 */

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
