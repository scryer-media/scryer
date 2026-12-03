// Filter state for the Wanted, Calendar and History pages, its wire form, and
// the form a saved filter keeps. Each page narrows its own list only: the
// conditions never change what is searched, the calendar feed, or what
// history keeps. Rows stay as typed until they reach the wire, so a row still
// being typed neither reloads the page nor draws a refusal.

import {
  catalogFilterConditionCount,
  catalogFilterRowId,
  filterRecord,
  filterRows,
  filterStrings,
  filterTextRow,
  normalizeCatalogFilters,
} from "./catalog-filter-persistence.ts";
import {
  EMPTY_TITLE_ADVANCED_FILTERS,
  EMPTY_TITLE_QUICK_FILTERS,
  TITLE_CATALOG_DATE_OPERATORS,
  titleCatalogCompleteRows,
  titleCatalogDateInput,
  titleCatalogFilterInput,
  titleCatalogFilterWithViewerDays,
  titleCatalogTextInput,
  viewerUtcOffsetMinutes,
  type TitleCatalogAdvancedFilters,
  type TitleCatalogDateOperator,
  type TitleCatalogTextRow,
} from "./title-catalog-query.ts";

export const WANTED_ITEM_TYPES = ["MOVIE", "EPISODE", "SPECIAL"] as const;
export type WantedItemType = (typeof WANTED_ITEM_TYPES)[number];

export const CALENDAR_ENTRY_KINDS = [
  "SERIES_PREMIERE",
  "SEASON_PREMIERE",
  "SEASON_FINALE",
  "SPECIAL",
] as const;
export type CalendarEntryKind = (typeof CALENDAR_ENTRY_KINDS)[number];

export const HISTORY_ACTOR_KINDS = ["USER", "ANONYMOUS", "SYSTEM"] as const;
export type HistoryActorKind = (typeof HISTORY_ACTOR_KINDS)[number];

export const CALENDAR_TEXT_FIELDS = ["EPISODE_TITLE"] as const;
export type CalendarTextField = (typeof CALENDAR_TEXT_FIELDS)[number];
export type CalendarTextRow = Omit<TitleCatalogTextRow, "field"> & {
  field: CalendarTextField;
};

/** One include and exclude choice over a short fixed list. */
export type PageChoice<Value extends string> = {
  include: Value[];
  exclude: Value[];
};

export type WantedFilterState = {
  /** Conditions on each item's title, the ones the catalog takes. */
  title: TitleCatalogAdvancedFilters;
  itemTypes: PageChoice<WantedItemType>;
};

export type CalendarFilterState = {
  title: TitleCatalogAdvancedFilters;
  kinds: PageChoice<CalendarEntryKind>;
  episodeTitles: CalendarTextRow[];
};

/** When a history event happened; days are whole UTC days. */
export type HistoryEventTimeRow = {
  id: string;
  operator: TitleCatalogDateOperator;
  days: string;
  date: string;
  endDate: string;
};

export type HistoryFilterState = {
  /** At most one row: the server takes one event-time condition. */
  eventTime: HistoryEventTimeRow | null;
  actorKinds: PageChoice<HistoryActorKind>;
};

function emptyChoice<Value extends string>(): PageChoice<Value> {
  return { include: [], exclude: [] };
}

function emptyTitleConditions(): TitleCatalogAdvancedFilters {
  return normalizeCatalogFilters({ advanced: EMPTY_TITLE_ADVANCED_FILTERS })
    .advanced;
}

export function emptyWantedFilters(): WantedFilterState {
  return { title: emptyTitleConditions(), itemTypes: emptyChoice() };
}

export function emptyCalendarFilters(): CalendarFilterState {
  return {
    title: emptyTitleConditions(),
    kinds: emptyChoice(),
    episodeTitles: [],
  };
}

export function emptyHistoryFilters(): HistoryFilterState {
  return { eventTime: null, actorKinds: emptyChoice() };
}

export function newHistoryEventTimeRow(): HistoryEventTimeRow {
  return {
    id: catalogFilterRowId(),
    operator: "IN_LAST",
    days: "",
    date: "",
    endDate: "",
  };
}

/** Stored choices kept to `allowed`; a value picked on both sides is kept out. */
function normalizeChoice<Value extends string>(
  value: unknown,
  allowed: readonly Value[],
): PageChoice<Value> {
  const record = filterRecord(value);
  const known = (entry: string): entry is Value =>
    (allowed as readonly string[]).includes(entry);
  const exclude = filterStrings(record.exclude).filter(known);
  const include = filterStrings(record.include)
    .filter(known)
    .filter((entry) => !exclude.includes(entry));
  return { include, exclude };
}

/** The title conditions read from storage, as the catalog reads its own. */
function normalizeTitleConditions(value: unknown): TitleCatalogAdvancedFilters {
  return normalizeCatalogFilters({ advanced: value }).advanced;
}

export function normalizeWantedFilters(value: unknown): WantedFilterState {
  const state = filterRecord(value);
  return {
    title: normalizeTitleConditions(state.title),
    itemTypes: normalizeChoice(state.itemTypes, WANTED_ITEM_TYPES),
  };
}

export function normalizeCalendarFilters(value: unknown): CalendarFilterState {
  const state = filterRecord(value);
  return {
    title: normalizeTitleConditions(state.title),
    kinds: normalizeChoice(state.kinds, CALENDAR_ENTRY_KINDS),
    episodeTitles: filterRows(
      state.episodeTitles,
      filterTextRow(CALENDAR_TEXT_FIELDS),
    ),
  };
}

function eventTimeRow(value: unknown): HistoryEventTimeRow | null {
  const row = filterRecord(value);
  const operator =
    typeof row.operator === "string" &&
    (TITLE_CATALOG_DATE_OPERATORS as readonly string[]).includes(row.operator)
      ? (row.operator as TitleCatalogDateOperator)
      : null;
  if (!operator) return null;
  const text = (entry: unknown) =>
    typeof entry === "string" ? entry.slice(0, 32) : "";
  return {
    id: typeof row.id === "string" && row.id ? row.id : catalogFilterRowId(),
    operator,
    days: text(row.days),
    date: text(row.date),
    endDate: text(row.endDate),
  };
}

export function normalizeHistoryFilters(value: unknown): HistoryFilterState {
  const state = filterRecord(value);
  return {
    eventTime: eventTimeRow(state.eventTime),
    actorKinds: normalizeChoice(state.actorKinds, HISTORY_ACTOR_KINDS),
  };
}

/** A choice on the wire, in `order`; null for a side left empty. */
function choiceInput<Value extends string>(
  choice: PageChoice<Value>,
  order: readonly Value[],
) {
  const include = order.filter((value) => choice.include.includes(value));
  const exclude = order.filter(
    (value) => choice.exclude.includes(value) && !include.includes(value),
  );
  return {
    include: include.length > 0 ? include : null,
    exclude: exclude.length > 0 ? exclude : null,
  };
}

/**
 * The title conditions on the wire, or null when there are none. Days they
 * count are the viewer's.
 */
function titleFilterInput(
  title: TitleCatalogAdvancedFilters,
  utcOffsetMinutes: number = viewerUtcOffsetMinutes(),
) {
  return titleCatalogFilterWithViewerDays(
    titleCatalogFilterInput(EMPTY_TITLE_QUICK_FILTERS, title),
    utcOffsetMinutes,
  );
}

/** The `wantedItems` arguments the filters add; nulls narrow nothing. */
export function wantedFilterVariables(
  state: WantedFilterState,
  utcOffsetMinutes: number = viewerUtcOffsetMinutes(),
) {
  const types = choiceInput(state.itemTypes, WANTED_ITEM_TYPES);
  return {
    titleFilter: titleFilterInput(state.title, utcOffsetMinutes),
    itemTypes: types.include,
    excludeItemTypes: types.exclude,
  };
}

/** The wire form of one episode-title row, or null while it is incomplete. */
function calendarTextInput(row: CalendarTextRow) {
  const wire = titleCatalogTextInput(row);
  return wire ? { operator: wire.operator, value: wire.value } : null;
}

/** The `calendarEpisodes` filter, or null when nothing narrows it. */
export function calendarFilterInput(
  state: CalendarFilterState,
  utcOffsetMinutes: number = viewerUtcOffsetMinutes(),
) {
  const titleFilter = titleFilterInput(state.title, utcOffsetMinutes);
  const kinds = choiceInput(state.kinds, CALENDAR_ENTRY_KINDS);
  const episodeTitle = titleCatalogCompleteRows(
    state.episodeTitles,
    calendarTextInput,
  );
  if (
    titleFilter === null &&
    kinds.include === null &&
    kinds.exclude === null &&
    episodeTitle.length === 0
  ) {
    return null;
  }
  return {
    ...(titleFilter !== null ? { titleFilter } : {}),
    ...(kinds.include ? { kinds: kinds.include } : {}),
    ...(kinds.exclude ? { excludeKinds: kinds.exclude } : {}),
    ...(episodeTitle.length > 0 ? { episodeTitle } : {}),
  };
}

/**
 * The wire form of the event-time row, or null while it is incomplete. Its
 * days are the viewer's, as the calendar's are.
 */
export function historyEventTimeInput(
  row: HistoryEventTimeRow | null,
  utcOffsetMinutes: number = viewerUtcOffsetMinutes(),
) {
  if (!row) return null;
  // The catalog's date rows share the operators and their checks.
  const wire = titleCatalogDateInput({ ...row, kind: "ADDED" });
  if (!wire) return null;
  const { kind: _kind, ...eventTime } = wire;
  return { ...eventTime, utcOffsetMinutes };
}

/** The `TitleHistoryFilterInput` fields the filters add. */
export function historyFilterFields(
  state: HistoryFilterState,
  utcOffsetMinutes: number = viewerUtcOffsetMinutes(),
) {
  const actors = choiceInput(state.actorKinds, HISTORY_ACTOR_KINDS);
  const eventTime = historyEventTimeInput(state.eventTime, utcOffsetMinutes);
  return {
    ...(eventTime ? { eventTime } : {}),
    ...(actors.include ? { actorKinds: actors.include } : {}),
    ...(actors.exclude ? { excludeActorKinds: actors.exclude } : {}),
  };
}

/**
 * Two states with one signature ask for the same rows, so a row still being
 * typed is not an unsaved change.
 */
export function wantedFilterSignature(state: WantedFilterState): string {
  return JSON.stringify(wantedFilterVariables(state));
}

export function calendarFilterSignature(state: CalendarFilterState): string {
  return JSON.stringify(calendarFilterInput(state));
}

export function historyFilterSignature(state: HistoryFilterState): string {
  return JSON.stringify(historyFilterFields(state));
}

/** Conditions in a title filter, counted the way the catalog counts its own. */
function titleConditionCount(title: TitleCatalogAdvancedFilters): number {
  return catalogFilterConditionCount({
    query: "",
    libraryIds: [],
    quick: EMPTY_TITLE_QUICK_FILTERS,
    advanced: title,
  });
}

function choiceCount(choice: { include: unknown; exclude: unknown }): number {
  return (choice.include ? 1 : 0) + (choice.exclude ? 1 : 0);
}

export function wantedFilterConditionCount(state: WantedFilterState): number {
  return (
    titleConditionCount(state.title) +
    choiceCount(choiceInput(state.itemTypes, WANTED_ITEM_TYPES))
  );
}

export function calendarFilterConditionCount(
  state: CalendarFilterState,
): number {
  return (
    titleConditionCount(state.title) +
    choiceCount(choiceInput(state.kinds, CALENDAR_ENTRY_KINDS)) +
    titleCatalogCompleteRows(state.episodeTitles, calendarTextInput).length
  );
}

export function historyFilterConditionCount(state: HistoryFilterState): number {
  return (
    (historyEventTimeInput(state.eventTime) ? 1 : 0) +
    choiceCount(choiceInput(state.actorKinds, HISTORY_ACTOR_KINDS))
  );
}

/**
 * The libraries a page's value lists are drawn from: the chosen ones, or
 * with none chosen, every library unless some belong to a facet the user
 * does not see, in which case only the libraries of the facets they do.
 */
export function pageOptionLibraryIds(
  libraries: readonly { id: string; facet: string }[],
  selectedLibraryIds: readonly string[],
  isVisible: (facet: string) => boolean,
): string[] {
  if (selectedLibraryIds.length > 0) return [...selectedLibraryIds];
  const visible = libraries.filter((library) => isVisible(library.facet));
  return visible.length === libraries.length
    ? []
    : visible.map((library) => library.id);
}

/** Version of the filter state a saved page filter carries. */
export const SAVED_PAGE_FILTER_VERSION = 1;

/** The JSON object a saved filter stores for a page's normalized state. */
export function savedPageFilterConditions<State>(
  state: State,
  normalize: (value: unknown) => State,
): Record<string, unknown> {
  return { version: SAVED_PAGE_FILTER_VERSION, state: normalize(state) };
}

/**
 * The page state a saved filter holds. Null for conditions this version of
 * the web cannot read, such as a filter saved by a newer one: it is shown but
 * never applied, since reading it as this version would apply another filter.
 */
export function pageFiltersFromSaved<State>(
  conditions: unknown,
  normalize: (value: unknown) => State,
): State | null {
  const saved = filterRecord(conditions);
  if (saved.version !== SAVED_PAGE_FILTER_VERSION) return null;
  return normalize(saved.state);
}
