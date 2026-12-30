// The form a saved filter keeps, shared by every page that filters titles.
// Title conditions sit in one block that each page reads; what only one page
// can ask for sits in that page's own block. A page reading a filter saved
// elsewhere takes the title conditions it understands and that page's block,
// and leaves the rest out, counting what it left out so it can say so.

import type { Facet } from "../types/index.ts";
import type { SavedFilterScope } from "../types/settings.ts";
import {
  catalogFilterConditionCount,
  filterRecord,
  filterStrings,
  normalizeCatalogFilters,
  type CatalogFilterState,
} from "./catalog-filter-persistence.ts";
import {
  DISCOVERY_TEXT_FIELDS,
  DISCOVERY_VALUE_FIELDS,
  discoveryFilterConditionCount,
  emptyDiscoveryFilterState,
  normalizeDiscoveryFilterState,
  type DiscoveryFilterState,
  type DiscoveryNumberRow,
  type DiscoveryTextRow,
} from "./discovery-filter-state.ts";
import {
  libraryFilesConditionCount,
  normalizeLibraryFilesConditions,
  type LibraryFilesConditions,
} from "./library-files-saved-filter.ts";
import {
  CALENDAR_ENTRY_KINDS,
  HISTORY_ACTOR_KINDS,
  WANTED_ITEM_TYPES,
  calendarFilterConditionCount,
  calendarTextInput,
  choiceCount,
  choiceInput,
  emptyTitleConditions,
  historyEventTimeInput,
  historyFilterConditionCount,
  normalizeCalendarFilters,
  normalizeHistoryFilters,
  normalizeTitleConditions,
  normalizeWantedFilters,
  titleConditionCount,
  wantedFilterConditionCount,
  type CalendarFilterState,
  type HistoryFilterState,
  type WantedFilterState,
} from "./page-filter-state.ts";
import {
  EMPTY_TITLE_ADVANCED_FILTERS,
  TITLE_CONTENT_RATING_NUMBER_FIELDS,
  titleCatalogCompleteRows,
  titleCatalogTextInput,
  type TitleCatalogAdvancedFilters,
  type TitleContentRatingNumberField,
} from "./title-catalog-query.ts";

/** Version of the form a saved filter keeps. */
export const SAVED_FILTER_VERSION = 2;
/** The form each page kept before filters were shared between pages. */
const PAGE_ONLY_SAVED_FILTER_VERSION = 1;

/** Where a filter is read: a catalog, Discover, or a page that lists items. */
export type SavedFilterSurface =
  "CATALOG" | "DISCOVER" | "WANTED" | "CALENDAR" | "HISTORY" | "FILES";

export function savedFilterSurface(
  scope: SavedFilterScope,
): SavedFilterSurface {
  switch (scope) {
    case "MOVIES":
    case "SERIES":
    case "ANIME":
      return "CATALOG";
    case "MOVIE_FILES":
    case "SERIES_FILES":
    case "ANIME_FILES":
      return "FILES";
    default:
      return scope;
  }
}

/** The facet a catalog scope lists, or null for a page that is not a catalog. */
function catalogScopeFacet(scope: SavedFilterScope): Facet | null {
  switch (scope) {
    case "MOVIES":
      return "MOVIE";
    case "SERIES":
      return "SERIES";
    case "ANIME":
      return "ANIME";
    default:
      return null;
  }
}

type CatalogBlock = Pick<CatalogFilterState, "query" | "libraryIds" | "quick">;
type DiscoverBlock = Pick<
  DiscoveryFilterState,
  "contentTypes" | "studioSlugs"
> & {
  /** Text rows on fields only Discover has, such as the original title. */
  texts: DiscoveryTextRow[];
};
type WantedBlock = Pick<WantedFilterState, "itemTypes">;
type CalendarBlock = Pick<CalendarFilterState, "kinds" | "episodeTitles">;
type HistoryBlock = Pick<HistoryFilterState, "eventTime" | "actorKinds">;

/** A saved filter as every page reads it. */
export type PortableFilter = {
  title: TitleCatalogAdvancedFilters;
  catalog: CatalogBlock | null;
  discover: DiscoverBlock | null;
  wanted: WantedBlock | null;
  calendar: CalendarBlock | null;
  history: HistoryBlock | null;
  files: LibraryFilesConditions | null;
};

function emptyPortable(): PortableFilter {
  return {
    title: emptyTitleConditions(),
    catalog: null,
    discover: null,
    wanted: null,
    calendar: null,
    history: null,
    files: null,
  };
}

// ── Each page's state, as the shared form ─────────────────────────────────

export function portableFromCatalog(state: CatalogFilterState): PortableFilter {
  const normalized = normalizeCatalogFilters(state);
  return {
    ...emptyPortable(),
    title: normalized.advanced,
    catalog: {
      query: normalized.query,
      libraryIds: normalized.libraryIds,
      quick: normalized.quick,
    },
  };
}

/** Discover text fields the catalog's title conditions also have. */
const SHARED_DISCOVERY_TEXT_FIELDS: readonly string[] = ["TITLE"];

export function portableFromDiscover(
  state: DiscoveryFilterState,
): PortableFilter {
  const normalized = normalizeDiscoveryFilterState(state);
  const sharedTexts = normalized.texts.filter((row) =>
    SHARED_DISCOVERY_TEXT_FIELDS.includes(row.field),
  );
  const ownTexts = normalized.texts.filter(
    (row) => !SHARED_DISCOVERY_TEXT_FIELDS.includes(row.field),
  );
  return {
    ...emptyPortable(),
    title: normalizeTitleConditions({
      ...EMPTY_TITLE_ADVANCED_FILTERS,
      genreTagKeys: normalized.genreTagKeys,
      excludeGenreTagKeys: normalized.excludeGenreTagKeys,
      themeTagKeys: normalized.themeTagKeys,
      excludeThemeTagKeys: normalized.excludeThemeTagKeys,
      minimumYear: normalized.minimumYear,
      maximumYear: normalized.maximumYear,
      ratings: normalized.ratings,
      ratingsMatch: normalized.ratingsMatch,
      ratingsIncludeUnrated: normalized.ratingsIncludeUnrated,
      values: normalized.values,
      texts: sharedTexts,
      numbers: normalized.numbers,
    }),
    discover: {
      contentTypes: normalized.contentTypes,
      studioSlugs: normalized.studioSlugs,
      texts: ownTexts,
    },
  };
}

export function portableFromWanted(state: WantedFilterState): PortableFilter {
  const normalized = normalizeWantedFilters(state);
  return {
    ...emptyPortable(),
    title: normalized.title,
    wanted: { itemTypes: normalized.itemTypes },
  };
}

export function portableFromCalendar(
  state: CalendarFilterState,
): PortableFilter {
  const normalized = normalizeCalendarFilters(state);
  return {
    ...emptyPortable(),
    title: normalized.title,
    calendar: {
      kinds: normalized.kinds,
      episodeTitles: normalized.episodeTitles,
    },
  };
}

export function portableFromHistory(state: HistoryFilterState): PortableFilter {
  const normalized = normalizeHistoryFilters(state);
  return {
    ...emptyPortable(),
    title: normalized.title,
    history: {
      eventTime: normalized.eventTime,
      actorKinds: normalized.actorKinds,
    },
  };
}

export function portableFromFiles(
  state: LibraryFilesConditions,
): PortableFilter {
  return { ...emptyPortable(), files: normalizeLibraryFilesConditions(state) };
}

/** The JSON object a saved filter stores. */
export function savedFilterConditions(
  portable: PortableFilter,
): Record<string, unknown> {
  return {
    version: SAVED_FILTER_VERSION,
    title: portable.title,
    ...(portable.catalog ? { catalog: portable.catalog } : {}),
    ...(portable.discover ? { discover: portable.discover } : {}),
    ...(portable.wanted ? { wanted: portable.wanted } : {}),
    ...(portable.calendar ? { calendar: portable.calendar } : {}),
    ...(portable.history ? { history: portable.history } : {}),
    ...(portable.files ? { files: portable.files } : {}),
  };
}

// ── Reading what a filter stores ──────────────────────────────────────────

function readCatalogBlock(value: unknown): CatalogBlock {
  const state = normalizeCatalogFilters(value);
  return {
    query: state.query,
    libraryIds: state.libraryIds,
    quick: state.quick,
  };
}

function readDiscoverBlock(value: unknown): DiscoverBlock {
  const block = filterRecord(value);
  const state = normalizeDiscoveryFilterState(block);
  return {
    contentTypes: state.contentTypes,
    studioSlugs: filterStrings(block.studioSlugs),
    texts: state.texts.filter(
      (row) => !SHARED_DISCOVERY_TEXT_FIELDS.includes(row.field),
    ),
  };
}

function readWantedBlock(value: unknown): WantedBlock {
  return { itemTypes: normalizeWantedFilters(value).itemTypes };
}

function readCalendarBlock(value: unknown): CalendarBlock {
  const state = normalizeCalendarFilters(value);
  return { kinds: state.kinds, episodeTitles: state.episodeTitles };
}

function readHistoryBlock(value: unknown): HistoryBlock {
  const state = normalizeHistoryFilters(value);
  return { eventTime: state.eventTime, actorKinds: state.actorKinds };
}

/** A filter kept in the form one page used before filters were shared. */
function portableFromPageOnly(
  state: unknown,
  origin: SavedFilterScope,
): PortableFilter {
  switch (savedFilterSurface(origin)) {
    case "CATALOG":
      return portableFromCatalog(normalizeCatalogFilters(state));
    case "DISCOVER":
      return portableFromDiscover(normalizeDiscoveryFilterState(state));
    case "WANTED":
      return portableFromWanted(normalizeWantedFilters(state));
    case "CALENDAR":
      return portableFromCalendar(normalizeCalendarFilters(state));
    case "HISTORY":
      return portableFromHistory(normalizeHistoryFilters(state));
    case "FILES":
      return portableFromFiles(normalizeLibraryFilesConditions(state));
  }
}

/**
 * The shared form of what a saved filter stores; unreadable parts drop out.
 * Null for conditions this version of the web does not know how to read,
 * such as a filter saved by a newer one: it is shown but never applied, since
 * reading it as this version would apply a different filter.
 */
export function readSavedFilter(
  conditions: unknown,
  origin: SavedFilterScope,
): PortableFilter | null {
  const saved = filterRecord(conditions);
  if (saved.version === PAGE_ONLY_SAVED_FILTER_VERSION) {
    return portableFromPageOnly(saved.state, origin);
  }
  if (saved.version !== SAVED_FILTER_VERSION) return null;
  const present = (key: string) =>
    saved[key] !== undefined && saved[key] !== null;
  return {
    title: normalizeTitleConditions(saved.title),
    catalog: present("catalog") ? readCatalogBlock(saved.catalog) : null,
    discover: present("discover") ? readDiscoverBlock(saved.discover) : null,
    wanted: present("wanted") ? readWantedBlock(saved.wanted) : null,
    calendar: present("calendar") ? readCalendarBlock(saved.calendar) : null,
    history: present("history") ? readHistoryBlock(saved.history) : null,
    files: present("files")
      ? normalizeLibraryFilesConditions(saved.files)
      : null,
  };
}

// ── Counting ──────────────────────────────────────────────────────────────

/** How many conditions a filter holds across all its blocks. */
export function portableConditionCount(portable: PortableFilter): number {
  let count = titleConditionCount(portable.title);
  if (portable.catalog) {
    count += catalogFilterConditionCount({
      ...portable.catalog,
      advanced: EMPTY_TITLE_ADVANCED_FILTERS,
    });
  }
  if (portable.discover) {
    count +=
      (portable.discover.contentTypes.length > 0 ? 1 : 0) +
      (portable.discover.studioSlugs.length > 0 ? 1 : 0) +
      titleCatalogCompleteRows(portable.discover.texts, titleCatalogTextInput)
        .length;
  }
  if (portable.wanted) {
    count += choiceCount(
      choiceInput(portable.wanted.itemTypes, WANTED_ITEM_TYPES),
    );
  }
  if (portable.calendar) {
    count +=
      choiceCount(choiceInput(portable.calendar.kinds, CALENDAR_ENTRY_KINDS)) +
      titleCatalogCompleteRows(
        portable.calendar.episodeTitles,
        calendarTextInput,
      ).length;
  }
  if (portable.history) {
    count +=
      (historyEventTimeInput(portable.history.eventTime) ? 1 : 0) +
      choiceCount(
        choiceInput(portable.history.actorKinds, HISTORY_ACTOR_KINDS),
      );
  }
  if (portable.files) count += libraryFilesConditionCount(portable.files);
  return count;
}

// ── Each page's state, from the shared form ───────────────────────────────

/** A page's state from a saved filter, and how many conditions it left out. */
export type SavedFilterReading<State> = { state: State; skipped: number };

function reading<State>(
  portable: PortableFilter,
  state: State,
  count: (state: State) => number,
  leftOut = 0,
): SavedFilterReading<State> {
  return {
    state,
    skipped:
      Math.max(0, portableConditionCount(portable) - count(state)) + leftOut,
  };
}

/**
 * A catalog's filter keeps to that catalog's media type. A page that lists
 * every media type cannot keep to one, so it counts that as left out.
 */
function catalogFacetLeftOut(origin: SavedFilterScope): number {
  return catalogScopeFacet(origin) === null ? 0 : 1;
}

/**
 * The catalog state a filter holds. Its libraries belong to the catalog it
 * was saved on, so another catalog leaves them out.
 */
export function catalogStateFromPortable(
  portable: PortableFilter,
  origin: SavedFilterScope,
  scope: SavedFilterScope,
): SavedFilterReading<CatalogFilterState> {
  const catalog = portable.catalog;
  const state = normalizeCatalogFilters({
    query: catalog?.query ?? "",
    libraryIds: catalog && origin === scope ? catalog.libraryIds : [],
    quick: catalog?.quick,
    advanced: portable.title,
  });
  return reading(portable, state, catalogFilterConditionCount);
}

function isDiscoveryValueField(
  field: string,
): field is (typeof DISCOVERY_VALUE_FIELDS)[number] {
  return (DISCOVERY_VALUE_FIELDS as readonly string[]).includes(field);
}

function isContentRatingNumber(
  field: string,
): field is TitleContentRatingNumberField {
  return (TITLE_CONTENT_RATING_NUMBER_FIELDS as readonly string[]).includes(
    field,
  );
}

/**
 * Discover's state from a filter. A catalog's filter keeps to that catalog's
 * media type; title conditions Discover cannot ask for are left out.
 */
export function discoverStateFromPortable(
  portable: PortableFilter,
  origin: SavedFilterScope,
): SavedFilterReading<DiscoveryFilterState> {
  const originFacet = catalogScopeFacet(origin);
  const source: PortableFilter =
    portable.discover === null && originFacet !== null
      ? {
          ...portable,
          discover: { contentTypes: [originFacet], studioSlugs: [], texts: [] },
        }
      : portable;
  const title = source.title;
  const values: DiscoveryFilterState["values"] = {};
  for (const [field, selection] of Object.entries(title.values)) {
    if (selection && isDiscoveryValueField(field)) values[field] = selection;
  }
  const sharedTexts = title.texts.flatMap((row): DiscoveryTextRow[] =>
    (DISCOVERY_TEXT_FIELDS as readonly string[]).includes(row.field)
      ? [{ ...row, field: row.field as DiscoveryTextRow["field"] }]
      : [],
  );
  const numbers = title.numbers.flatMap((row): DiscoveryNumberRow[] =>
    isContentRatingNumber(row.field) ? [{ ...row, field: row.field }] : [],
  );
  const state: DiscoveryFilterState = {
    ...emptyDiscoveryFilterState(),
    contentTypes: source.discover?.contentTypes ?? [],
    studioSlugs: source.discover?.studioSlugs ?? [],
    genreTagKeys: title.genreTagKeys,
    excludeGenreTagKeys: title.excludeGenreTagKeys,
    themeTagKeys: title.themeTagKeys,
    excludeThemeTagKeys: title.excludeThemeTagKeys,
    minimumYear: title.minimumYear,
    maximumYear: title.maximumYear,
    ratings: title.ratings,
    ratingsMatch: title.ratingsMatch,
    ratingsIncludeUnrated: title.ratingsIncludeUnrated,
    values,
    texts: [...sharedTexts, ...(source.discover?.texts ?? [])],
    numbers,
  };
  return reading(source, state, discoveryFilterConditionCount);
}

export function wantedStateFromPortable(
  portable: PortableFilter,
  origin: SavedFilterScope,
): SavedFilterReading<WantedFilterState> {
  const state = normalizeWantedFilters({
    title: portable.title,
    itemTypes: portable.wanted?.itemTypes,
  });
  return reading(
    portable,
    state,
    wantedFilterConditionCount,
    catalogFacetLeftOut(origin),
  );
}

export function calendarStateFromPortable(
  portable: PortableFilter,
  origin: SavedFilterScope,
): SavedFilterReading<CalendarFilterState> {
  const state = normalizeCalendarFilters({
    title: portable.title,
    kinds: portable.calendar?.kinds,
    episodeTitles: portable.calendar?.episodeTitles,
  });
  return reading(
    portable,
    state,
    calendarFilterConditionCount,
    catalogFacetLeftOut(origin),
  );
}

export function historyStateFromPortable(
  portable: PortableFilter,
  origin: SavedFilterScope,
): SavedFilterReading<HistoryFilterState> {
  const state = normalizeHistoryFilters({
    title: portable.title,
    eventTime: portable.history?.eventTime,
    actorKinds: portable.history?.actorKinds,
  });
  return reading(
    portable,
    state,
    historyFilterConditionCount,
    catalogFacetLeftOut(origin),
  );
}

/** What a Files page can ask for: its facet and what the user may see there. */
export type LibraryFilesFilterReader = {
  /** The facet's libraries the user can see; null while they are unknown. */
  libraryIds: readonly string[] | null;
  /** Whether the page offers "unassigned only". */
  hasEpisodes: boolean;
  /**
   * Whether the user can see release groups on the page narrowed to these
   * libraries; none chosen means all of them.
   */
  canViewReleaseGroup: (libraryIds: readonly string[]) => boolean;
};

/**
 * A Files page's conditions from a filter. It searches titles and narrows to
 * libraries as a catalog does, so it takes those two from a catalog's filter.
 */
export function filesStateFromPortable(
  portable: PortableFilter,
  reader: LibraryFilesFilterReader,
): SavedFilterReading<LibraryFilesConditions> {
  const asked =
    portable.files ??
    normalizeLibraryFilesConditions({
      search: portable.catalog?.query,
      libraryIds: portable.catalog?.libraryIds,
    });
  const known = reader.libraryIds;
  const libraryIds = known
    ? asked.libraryIds.filter((id) => known.includes(id))
    : asked.libraryIds;
  const state: LibraryFilesConditions = {
    ...asked,
    libraryIds,
    unassignedOnly: asked.unassignedOnly && reader.hasEpisodes,
    releaseGroups: reader.canViewReleaseGroup(libraryIds)
      ? asked.releaseGroups
      : [],
  };
  // Libraries are one condition: when some of them stay, the count alone
  // would not show that others were left out.
  const someLibrariesLeftOut =
    libraryIds.length > 0 && libraryIds.length < asked.libraryIds.length;
  return reading(
    portable,
    state,
    libraryFilesConditionCount,
    someLibrariesLeftOut ? 1 : 0,
  );
}

/** How many conditions a saved filter holds, or null when it is unreadable. */
export function savedFilterConditionCount(
  conditions: unknown,
  origin: SavedFilterScope,
): number | null {
  const portable = readSavedFilter(conditions, origin);
  return portable ? portableConditionCount(portable) : null;
}
