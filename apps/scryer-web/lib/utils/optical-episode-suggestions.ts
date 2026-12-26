/**
 * The episode suggestions for a series disc, from TheDiscDB and from the text
 * of its menu's buttons, as the server placed them on the series' episodes in
 * Scryer. A suggestion is shown, never applied: the operator links each one,
 * alone or all at once.
 */

import type { OpticalEpisodeAssignments } from "./optical-mapping.ts";

/** Where an import's episode suggestions stand, as the server says. */
export type OpticalEpisodeSuggestionStatus =
  | "OFF"
  | "NOT_SERIES"
  | "NO_RECORD"
  | "NO_COMPARABLE_ID"
  | "OTHER_TITLE"
  | "UNAVAILABLE"
  | "AVAILABLE";

/** Where the text of the disc's menu buttons stands, as the server says. */
export type OpticalMenuTextStatus =
  | "NOT_SERIES"
  | "NO_MENU"
  | "NO_TITLES"
  | "NOT_READY"
  | "UNAVAILABLE"
  | "READ"
  | "FAILED";

/**
 * What a suggestion comes from: TheDiscDB, a menu button that plays the
 * title, or one that leads to a page that plays only the title.
 */
export type OpticalEpisodeSuggestionSource =
  "THE_DISC_DB" | "MENU_TEXT" | "MENU_PAGE_LINK";

/** One suggestion as the server sends it: a series episode for a title. */
export type OpticalEpisodeSuggestion = {
  titleId: string;
  episodeId: string;
  sources: readonly OpticalEpisodeSuggestionSource[];
};

/** What the suggestions come from: one source, or TheDiscDB and the menu. */
export type SuggestionOrigin = OpticalEpisodeSuggestionSource | "BOTH";

/**
 * What each suggestion in `suggested` comes from, by title id. A suggestion
 * whose sources are none known here has no entry.
 */
export function suggestionOrigins(
  suggestions: readonly OpticalEpisodeSuggestion[],
  suggested: ReadonlyMap<string, string>,
): Map<string, SuggestionOrigin> {
  const origins = new Map<string, SuggestionOrigin>();
  for (const { titleId, episodeId, sources } of suggestions) {
    if (suggested.get(titleId) !== episodeId) continue;
    const discDb = sources.includes("THE_DISC_DB");
    const menuText = sources.includes("MENU_TEXT");
    const pageLink = sources.includes("MENU_PAGE_LINK");
    if (discDb && (menuText || pageLink)) origins.set(titleId, "BOTH");
    else if (discDb) origins.set(titleId, "THE_DISC_DB");
    else if (menuText) origins.set(titleId, "MENU_TEXT");
    else if (pageLink) origins.set(titleId, "MENU_PAGE_LINK");
  }
  return origins;
}

/** Whether any suggestion in `origins` comes from TheDiscDB. */
export function suggestedByDiscDb(
  origins: ReadonlyMap<string, SuggestionOrigin>,
): boolean {
  return [...origins.values()].some(
    (origin) => origin === "THE_DISC_DB" || origin === "BOTH",
  );
}

/** Whether any suggestion in `origins` comes from the text of the menu. */
export function suggestedByMenu(
  origins: ReadonlyMap<string, SuggestionOrigin>,
): boolean {
  return [...origins.values()].some((origin) => origin !== "THE_DISC_DB");
}

/**
 * Whether asking again may answer more: the menu's text comes with its pages,
 * and those are here or the disc is read. Before either there is nothing to
 * ask for.
 */
export function menuTextPending(
  menuText: OpticalMenuTextStatus | null,
  menuExpected: boolean,
): boolean {
  return menuText === "NOT_READY" && menuExpected;
}

/**
 * The episode each disc title is suggested to hold, by title id. A
 * suggestion counts only for an episode among `episodeIds`, the series'
 * episodes the mapping offers; a title's second suggestion, and an episode
 * two titles would get, suggest nothing.
 */
export function suggestedEpisodes(
  suggestions: readonly OpticalEpisodeSuggestion[],
  episodeIds: ReadonlySet<string>,
): Map<string, string> {
  const found = new Map<string, string>();
  const claims = new Map<string, number>();
  for (const { titleId, episodeId } of suggestions) {
    if (!episodeIds.has(episodeId) || found.has(titleId)) continue;
    found.set(titleId, episodeId);
    claims.set(episodeId, (claims.get(episodeId) ?? 0) + 1);
  }
  for (const [titleId, episodeId] of found) {
    if ((claims.get(episodeId) ?? 0) > 1) found.delete(titleId);
  }
  return found;
}

/** One suggestion "Use suggestions" linked. */
export type AppliedSuggestion = { titleId: string; episodeId: string };

/**
 * Link every suggestion that fits as things stand: the title is listed and
 * holds no episode, and the episode is on no title. Every other title and
 * episode stays as the operator left it. Returns what was linked, in
 * suggestion order.
 */
export function applySuggestions(
  assignments: OpticalEpisodeAssignments,
  suggested: ReadonlyMap<string, string>,
  listed: ReadonlySet<string>,
): { next: OpticalEpisodeAssignments; applied: AppliedSuggestion[] } {
  const linked = new Set<string>();
  for (const episodeIds of assignments.values()) {
    for (const episodeId of episodeIds) linked.add(episodeId);
  }
  const next = new Map(assignments);
  const applied: AppliedSuggestion[] = [];
  for (const [titleId, episodeId] of suggested) {
    if (!listed.has(titleId) || linked.has(episodeId)) continue;
    if ((next.get(titleId) ?? []).length > 0) continue;
    next.set(titleId, [episodeId]);
    linked.add(episodeId);
    applied.push({ titleId, episodeId });
  }
  return { next: applied.length > 0 ? next : assignments, applied };
}

/**
 * Reverse "Use suggestions": each episode it linked leaves the title it
 * put it on, if it is still there. Everything changed since stays.
 */
export function undoSuggestions(
  assignments: OpticalEpisodeAssignments,
  applied: readonly AppliedSuggestion[],
): OpticalEpisodeAssignments {
  const next = new Map(assignments);
  for (const { titleId, episodeId } of applied) {
    const held = next.get(titleId);
    if (!held?.includes(episodeId)) continue;
    const kept = held.filter((id) => id !== episodeId);
    if (kept.length > 0) next.set(titleId, kept);
    else next.delete(titleId);
  }
  return next;
}

/** The suggestions not yet followed: those whose title lacks the episode. */
export function openSuggestions(
  assignments: OpticalEpisodeAssignments,
  suggested: ReadonlyMap<string, string>,
): Map<string, string> {
  return new Map(
    [...suggested].filter(
      ([titleId, episodeId]) =>
        !(assignments.get(titleId) ?? []).includes(episodeId),
    ),
  );
}
