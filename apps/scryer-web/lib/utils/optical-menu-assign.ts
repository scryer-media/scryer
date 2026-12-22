/**
 * Linking a series' episodes to disc titles by clicking the disc's menu:
 * the operator picks the episode, then clicks through the menu until a
 * button leads to a title. The assignments are the same ones the mapping
 * table edits: a title may hold several episodes of one season, and an
 * episode belongs to one title.
 */

import type { MenuButtonChoice } from "./optical-menu.ts";
import {
  type OpticalEpisodeAssignments,
  opticalTitleSeason,
} from "./optical-mapping.ts";

/** What a click on a menu button did to the chosen episode. */
export type MenuLinkOutcome =
  /** The episode is now on the title, which held no episode before. */
  | { kind: "LINKED"; titleId: string }
  /** The episode joined the episodes the title already held. */
  | { kind: "ADDED"; titleId: string; others: readonly string[] }
  /**
   * The episode left another title for this one, where it was at
   * `fromIndex` among that title's episodes.
   */
  | { kind: "MOVED"; titleId: string; fromTitleId: string; fromIndex: number }
  /** The title already held the episode; nothing changed. */
  | { kind: "ALREADY"; titleId: string }
  /** The title holds episodes of another season; nothing changed. */
  | { kind: "OTHER_SEASON"; titleId: string }
  /** The button plays a play-all, which one episode cannot be. */
  | { kind: "PLAY_ALL" }
  /** The button leads to no title. */
  | { kind: "NOTHING" }
  /**
   * The button leads to a title the list left out, and asking for it did
   * not list it; nothing changed.
   */
  | { kind: "NOT_IMPORTABLE"; titleId: string };

/**
 * How asking for a title the list left out ended. `LISTED`: the title is
 * listed now. `NOT_ON_DISC`: the disc's titles do not include it.
 * `FAILED`: the request failed. `STALE`: the list started again meanwhile,
 * for a new read, so the answer no longer applies.
 */
export type TitleListing = "LISTED" | "NOT_ON_DISC" | "FAILED" | "STALE";

/** Whether an outcome changed the assignments, so it can be undone. */
export function menuLinkChanged(outcome: MenuLinkOutcome): boolean {
  switch (outcome.kind) {
    case "LINKED":
    case "ADDED":
    case "MOVED":
      return true;
    case "ALREADY":
    case "OTHER_SEASON":
    case "PLAY_ALL":
    case "NOTHING":
    case "NOT_IMPORTABLE":
      return false;
  }
}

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

/** `assignments` without `episodeId` on any title. */
export function unlinkEpisode(
  assignments: OpticalEpisodeAssignments,
  episodeId: string,
): Map<string, readonly string[]> {
  const next = new Map<string, readonly string[]>();
  for (const [titleId, episodeIds] of assignments) {
    const kept = episodeIds.filter((id) => id !== episodeId);
    if (kept.length > 0) next.set(titleId, kept);
  }
  return next;
}

/**
 * Link `episodeId` to the title a menu button leads to. The episode leaves
 * any title that held it, and joins the episodes the title holds when they
 * are of its season. A play-all, a button leading nowhere, or a title of
 * another season leaves the assignments as they are.
 */
export function linkEpisodeByMenu(
  assignments: OpticalEpisodeAssignments,
  episodeId: string,
  choice: MenuButtonChoice,
  seasonOf: ReadonlyMap<string, string>,
): { next: OpticalEpisodeAssignments; outcome: MenuLinkOutcome } {
  switch (choice.kind) {
    case "PLAY_ALL":
      return { next: assignments, outcome: { kind: "PLAY_ALL" } };
    case "PAGE":
    case "NONE":
      return { next: assignments, outcome: { kind: "NOTHING" } };
    case "TITLE":
      break;
  }
  const titleId = choice.titleId;
  const held = assignments.get(titleId) ?? [];
  if (held.includes(episodeId)) {
    return { next: assignments, outcome: { kind: "ALREADY", titleId } };
  }
  const titleSeason = opticalTitleSeason(held, seasonOf);
  const episodeSeason = seasonOf.get(episodeId);
  if (
    titleSeason !== null &&
    episodeSeason !== undefined &&
    titleSeason !== episodeSeason
  ) {
    return { next: assignments, outcome: { kind: "OTHER_SEASON", titleId } };
  }
  const fromTitleId = titleOfEpisode(assignments).get(episodeId) ?? null;
  const fromIndex =
    fromTitleId !== null
      ? (assignments.get(fromTitleId) ?? []).indexOf(episodeId)
      : -1;
  const next = unlinkEpisode(assignments, episodeId);
  next.set(titleId, [...held, episodeId]);
  const outcome: MenuLinkOutcome =
    fromTitleId !== null
      ? { kind: "MOVED", titleId, fromTitleId, fromIndex }
      : held.length > 0
        ? { kind: "ADDED", titleId, others: held }
        : { kind: "LINKED", titleId };
  return { next, outcome };
}

/**
 * Reverse one menu link: the episode leaves the title the click put it on
 * and, when the click moved it, goes back to the title it came from. Every
 * other episode stays where it is now, so edits made since are kept. An
 * episode no longer on that title is left alone.
 */
export function undoMenuLink(
  assignments: OpticalEpisodeAssignments,
  episodeId: string,
  outcome: MenuLinkOutcome,
): OpticalEpisodeAssignments {
  switch (outcome.kind) {
    case "LINKED":
    case "ADDED":
    case "MOVED":
      break;
    case "ALREADY":
    case "OTHER_SEASON":
    case "PLAY_ALL":
    case "NOTHING":
    case "NOT_IMPORTABLE":
      return assignments;
  }
  if (!(assignments.get(outcome.titleId) ?? []).includes(episodeId)) {
    return assignments;
  }
  const next = unlinkEpisode(assignments, episodeId);
  if (outcome.kind === "MOVED") {
    const back = [...(next.get(outcome.fromTitleId) ?? [])];
    back.splice(Math.min(outcome.fromIndex, back.length), 0, episodeId);
    next.set(outcome.fromTitleId, back);
  }
  return next;
}

/**
 * Link `episodeId` to `titleId` once asking for that title, which the list
 * had left out, has ended. Only a listed title is linked: a title that is
 * not on the disc or could not be fetched would otherwise hold the episode
 * without a row of its own. A stale answer links nothing and says nothing.
 * `assignments` are the ones current when the answer arrived.
 */
export function linkListedTitle(
  assignments: OpticalEpisodeAssignments,
  episodeId: string,
  titleId: string,
  listing: TitleListing,
  seasonOf: ReadonlyMap<string, string>,
): { next: OpticalEpisodeAssignments; outcome: MenuLinkOutcome } | null {
  switch (listing) {
    case "LISTED":
      return linkEpisodeByMenu(
        assignments,
        episodeId,
        { kind: "TITLE", titleId, chapter: null },
        seasonOf,
      );
    case "NOT_ON_DISC":
    case "FAILED":
      return {
        next: assignments,
        outcome: { kind: "NOT_IMPORTABLE", titleId },
      };
    case "STALE":
      return null;
  }
}

/**
 * The episode to link next: the first unlinked one after `current` in
 * `episodes` order, else the first unlinked one before it; null once every
 * offered episode is linked. Only episodes of `season` are offered when it
 * is set. A disc mostly holds a regular season, so a special (season 0) is
 * next only when no regular episode offered is left to link.
 */
export function nextUnlinkedEpisode(
  episodes: readonly { id: string; season: string; seasonNumber: number }[],
  assignments: OpticalEpisodeAssignments,
  current: string | null,
  season: string | null = null,
): string | null {
  const linked = titleOfEpisode(assignments);
  const offered = episodes.filter(
    (episode) => season === null || episode.season === season,
  );
  const start =
    current === null
      ? -1
      : offered.findIndex((episode) => episode.id === current);
  const ordered = [...offered.slice(start + 1), ...offered.slice(0, start + 1)];
  const unlinked = ordered.filter((episode) => !linked.has(episode.id));
  const next =
    unlinked.find((episode) => episode.seasonNumber > 0) ?? unlinked[0];
  return next?.id ?? null;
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
