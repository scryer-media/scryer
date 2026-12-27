/**
 * What the disc's menu shows of the episodes given to the disc's titles, and
 * asking for a title a button leads to that the list left out.
 */

import type { OpticalEpisodeAssignments } from "./optical-mapping.ts";

/**
 * How asking for a title the list left out ended. `LISTED`: the title is
 * listed now. `NOT_ON_DISC`: the disc's titles do not include it.
 * `FAILED`: the request failed. `STALE`: the list started again meanwhile,
 * for a new read, so the answer no longer applies.
 */
export type TitleListing = "LISTED" | "NOT_ON_DISC" | "FAILED" | "STALE";

/** The title holding each episode, by episode id. */
export function titleOfEpisode(
  assignments: OpticalEpisodeAssignments,
): Map<string, string> {
  const holders = new Map<string, string>();
  for (const [titleId, episodeIds] of assignments) {
    for (const episodeId of episodeIds) {
      if (!holders.has(episodeId)) holders.set(episodeId, titleId);
    }
  }
  return holders;
}

/**
 * The tags of the episodes each title holds, by title id: what the menu
 * shows on the buttons leading to it. Only titles holding a tagged episode
 * are present.
 */
export function menuTitleTags(
  assignments: OpticalEpisodeAssignments,
  tagOf: ReadonlyMap<string, string>,
): Map<string, string[]> {
  const tags = new Map<string, string[]>();
  for (const [titleId, episodeIds] of assignments) {
    const list = episodeIds.flatMap((id) => {
      const tag = tagOf.get(id);
      return tag === undefined ? [] : [tag];
    });
    if (list.length > 0) tags.set(titleId, list);
  }
  return tags;
}
