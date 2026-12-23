/**
 * The app as a television shows it: where its screens live, how the poster
 * grid pages, and the few choices its library offers. Nothing here reads
 * settings or the network, so it is all checked by plain tests.
 */

/** The TV screens live under one root; everything else is the full app. */
export const TV_APP_ROOT = "/tv";

export type TvRoute =
  | { kind: "home" }
  | { kind: "library"; view: string }
  | { kind: "title"; view: string; id: string }
  | { kind: "activity" }
  | { kind: "search" }
  | { kind: "calendar" }
  | { kind: "settings" }
  | { kind: "share" }
  | { kind: "unknown" };

/**
 * Which TV screen a path is. `views` are the library views this viewer has
 * (`movies`, `series`, `anime`), so a hidden one is never opened as a library.
 * A title keeps opening whichever view it is under: it is a fact the viewer
 * has, not a choice being offered.
 */
export function parseTvRoute(
  pathname: string,
  views: readonly string[],
  isLibraryView: (view: string) => boolean,
): TvRoute {
  const parts = pathname.split("/").filter(Boolean);
  if (parts[0] !== TV_APP_ROOT.slice(1)) return { kind: "unknown" };
  if (parts.length === 1) return { kind: "home" };
  if (parts.length === 3 && parts[1] === "shares" && parts[2] === "new") {
    return { kind: "share" };
  }
  const view = parts[1].toLowerCase();
  if (parts.length === 2 && view === TV_ACTIVITY_SEGMENT) {
    return { kind: "activity" };
  }
  if (parts.length === 2 && view === TV_SEARCH_SEGMENT) {
    return { kind: "search" };
  }
  if (parts.length === 2 && view === TV_CALENDAR_SEGMENT) {
    return { kind: "calendar" };
  }
  if (parts.length === 2 && view === TV_SETTINGS_SEGMENT) {
    return { kind: "settings" };
  }
  if (parts.length === 2) {
    return views.includes(view)
      ? { kind: "library", view }
      : { kind: "unknown" };
  }
  if (parts.length === 3 && isLibraryView(view)) {
    return { kind: "title", view, id: decodeURIComponent(parts[2]) };
  }
  return { kind: "unknown" };
}

/** Where a network share is added. */
export const TV_SHARE_PATH = `${TV_APP_ROOT}/shares/new`;

const TV_ACTIVITY_SEGMENT = "activity";
/** The search screen's place under the root; `tv-search.ts` builds its path. */
export const TV_SEARCH_SEGMENT = "search";
/** The calendar's place under the root; `tv-calendar.ts` builds its path. */
export const TV_CALENDAR_SEGMENT = "calendar";
/** The settings screen's place under the root; `tv-settings.ts` builds its path. */
export const TV_SETTINGS_SEGMENT = "settings";

/** Where the downloads in hand are listed. */
export const TV_ACTIVITY_PATH = `${TV_APP_ROOT}/${TV_ACTIVITY_SEGMENT}`;

/** How many downloads the activity screen reads. */
export const TV_ACTIVITY_LIMIT = 30;

/** The downloads the activity screen asks for: everything still in hand. */
export const TV_ACTIVITY_FILTERS = [
  "DOWNLOADING",
  "QUEUED",
  "PAUSED",
  "POST_PROCESSING",
  "WARNING",
] as const;

/** What a download is doing, as the server names it. */
export const TV_DOWNLOAD_STATES = [
  "QUEUED",
  "DOWNLOADING",
  "PAUSED",
  "POST_PROCESSING",
  "COMPLETED",
  "IMPORTED_SEEDING",
  "FAILED",
  "WARNING",
  "IMPORTING",
] as const;
export type TvDownloadState = (typeof TV_DOWNLOAD_STATES)[number];

/** The state a server value names; null for one this build does not know. */
export function tvDownloadState(value: string): TvDownloadState | null {
  return (TV_DOWNLOAD_STATES as readonly string[]).includes(value)
    ? (value as TvDownloadState)
    : null;
}

export const TV_DOWNLOAD_STATE_KEYS: Record<TvDownloadState, string> = {
  QUEUED: "queue.state.queued",
  DOWNLOADING: "queue.state.downloading",
  PAUSED: "queue.state.paused",
  POST_PROCESSING: "queue.state.postProcessing",
  COMPLETED: "queue.state.completed",
  IMPORTED_SEEDING: "queue.state.importedSeeding",
  FAILED: "queue.state.failed",
  WARNING: "queue.state.warning",
  IMPORTING: "queue.state.importing",
};

/** How a download's row is coloured. */
export type TvDownloadTone = "active" | "done" | "idle" | "warn" | "bad";

export function tvDownloadTone(state: TvDownloadState): TvDownloadTone {
  switch (state) {
    case "DOWNLOADING":
    case "POST_PROCESSING":
    case "IMPORTING":
      return "active";
    case "COMPLETED":
    case "IMPORTED_SEEDING":
      return "done";
    case "QUEUED":
    case "PAUSED":
      return "idle";
    case "WARNING":
      return "warn";
    case "FAILED":
      return "bad";
  }
}

export function tvLibraryPath(view: string): string {
  return `${TV_APP_ROOT}/${view}`;
}

export function tvTitlePath(view: string, id: string): string {
  return `${TV_APP_ROOT}/${view}/${encodeURIComponent(id)}`;
}

/** The full app's pages a TV opens at its own start instead. */
export function opensTvHome(pathname: string): boolean {
  const trimmed = pathname.replace(/\/+$/, "").toLowerCase();
  return trimmed === "" || trimmed === "/dashboard";
}

/** Posters across the library grid, and how many one read brings. */
export const TV_GRID_COLUMNS = 7;
export const TV_GRID_PAGE = TV_GRID_COLUMNS * 9;
/** Posters in one row of the home screen. */
export const TV_ROW_SIZE = 14;

/** The next page is read once the remote is within two rows of the end. */
export function needsNextPage(
  focusIndex: number,
  loaded: number,
  columns: number = TV_GRID_COLUMNS,
): boolean {
  return focusIndex >= 0 && focusIndex >= loaded - columns * 2;
}

export const TV_LIBRARY_FILTERS = [
  "all",
  "missing",
  "monitored",
  "unmonitored",
] as const;
export type TvLibraryFilter = (typeof TV_LIBRARY_FILTERS)[number];

export const TV_LIBRARY_FILTER_KEYS: Readonly<Record<TvLibraryFilter, string>> =
  {
    all: "dashboard.viewAll",
    missing: "episode.missing",
    monitored: "title.monitored",
    unmonitored: "title.unmonitored",
  };

export type TvTitleFilterInput = {
  monitored?: boolean;
  presences?: Array<"MISSING" | "PARTIAL" | "COMPLETE">;
};

export function tvLibraryFilterInput(
  filter: TvLibraryFilter,
): TvTitleFilterInput | null {
  switch (filter) {
    case "all":
      return null;
    case "missing":
      return { presences: ["MISSING", "PARTIAL"] };
    case "monitored":
      return { monitored: true };
    case "unmonitored":
      return { monitored: false };
  }
}

export const TV_LIBRARY_SORTS = ["title", "added", "year"] as const;
export type TvLibrarySort = (typeof TV_LIBRARY_SORTS)[number];

export const TV_LIBRARY_SORT_KEYS: Readonly<Record<TvLibrarySort, string>> = {
  title: "tvApp.sortTitle",
  added: "tvApp.sortAdded",
  year: "tvApp.sortYear",
};

export type TvTitleSortInput = {
  key: "TITLE" | "ADDED" | "YEAR";
  direction: "ASC" | "DESC";
};

export function tvLibrarySortInput(sort: TvLibrarySort): TvTitleSortInput {
  switch (sort) {
    case "title":
      return { key: "TITLE", direction: "ASC" };
    case "added":
      return { key: "ADDED", direction: "DESC" };
    case "year":
      return { key: "YEAR", direction: "DESC" };
  }
}

/** The sort after this one; the sort button steps through them in a ring. */
export function nextTvLibrarySort(sort: TvLibrarySort): TvLibrarySort {
  const at = TV_LIBRARY_SORTS.indexOf(sort);
  return TV_LIBRARY_SORTS[(at + 1) % TV_LIBRARY_SORTS.length];
}

/** The newest title among the home rows; it is the one shown large. */
export function newestTitle<T extends { createdAt: string }>(
  rows: ReadonlyArray<readonly T[]>,
): T | null {
  let newest: T | null = null;
  for (const row of rows) {
    for (const title of row) {
      if (!newest || title.createdAt > newest.createdAt) newest = title;
    }
  }
  return newest;
}

/** The short facts drawn as badges, in a fixed order, blanks left out. */
export function tvBadges(
  ...facts: ReadonlyArray<string | null | undefined>
): string[] {
  const badges: string[] = [];
  for (const fact of facts) {
    const text = fact?.trim();
    if (text && !badges.includes(text)) badges.push(text);
  }
  return badges;
}

export type TvSeason = {
  id: string;
  collectionType: string;
  collectionIndex: string;
  label: string | null;
  /** The season's own poster; null when it has none. */
  posterUrl?: string | null;
  monitored: boolean;
  episodesOnDisk: number | null;
  episodesExpected: number | null;
};

/** A show's seasons in order, the specials last. */
export function tvSeasons<T extends TvSeason>(collections: readonly T[]): T[] {
  const order = (season: T) => {
    const index = Number(season.collectionIndex);
    const special = season.collectionType === "SPECIALS" || index === 0;
    return [special ? 1 : 0, Number.isFinite(index) ? index : 0] as const;
  };
  return collections
    .filter(
      (season) =>
        season.collectionType === "SEASON" ||
        season.collectionType === "SPECIALS",
    )
    .slice()
    .sort((a, b) => {
      const [aSpecial, aIndex] = order(a);
      const [bSpecial, bIndex] = order(b);
      return aSpecial - bSpecial || aIndex - bIndex;
    });
}

/** A season's number for a search, or null when it has none (the specials). */
export function tvSeasonNumber(season: TvSeason): number | null {
  if (season.collectionType !== "SEASON") return null;
  const index = Number(season.collectionIndex);
  return Number.isInteger(index) && index > 0 ? index : null;
}

/** The file's own name, without the folders it sits in. */
export function fileNameOf(path: string): string {
  const parts = path.split(/[\\/]/).filter(Boolean);
  return parts[parts.length - 1] ?? path;
}
