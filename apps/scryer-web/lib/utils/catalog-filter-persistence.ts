import type { Facet } from "../types/index.ts";
import {
  EMPTY_TITLE_ADVANCED_FILTERS,
  EMPTY_TITLE_QUICK_FILTERS,
  TITLE_CATALOG_DATE_KINDS,
  TITLE_CATALOG_DATE_OPERATORS,
  TITLE_CATALOG_MAX_CONDITIONS_PER_KIND,
  TITLE_CATALOG_MAX_VALUES_PER_LIST,
  TITLE_CATALOG_MONITORED_SHARES,
  TITLE_CATALOG_NUMBER_FIELDS,
  TITLE_CATALOG_NUMBER_OPERATORS,
  TITLE_CATALOG_RATING_OPERATORS,
  TITLE_CATALOG_RATING_SCALES,
  TITLE_CATALOG_TEXT_FIELDS,
  TITLE_CATALOG_TEXT_OPERATORS,
  TITLE_CATALOG_VALUE_FIELDS,
  titleCatalogFilterInput,
  type TitleCatalogAdvancedFilters,
  type TitleCatalogDateRow,
  type TitleCatalogMonitoredShare,
  type TitleCatalogNumberRow,
  type TitleCatalogQuickFilters,
  type TitleCatalogRatingRow,
  type TitleCatalogTextRow,
  type TitleCatalogValueSelection,
} from "./title-catalog-query.ts";

export type CatalogFilterState = {
  query: string;
  libraryIds: string[];
  quick: TitleCatalogQuickFilters;
  advanced: TitleCatalogAdvancedFilters;
};

export const CATALOG_FILTER_FACETS: Facet[] = ["MOVIE", "SERIES", "ANIME"];
const STORAGE_PREFIX = "scryer:catalog-filters:v1:";

/** An object read from storage, or an empty one for anything else. */
export function filterRecord(value: unknown): Record<string, unknown> {
  return value !== null && typeof value === "object" && !Array.isArray(value)
    ? (value as Record<string, unknown>)
    : {};
}

function strings(value: unknown): string[] {
  return Array.isArray(value)
    ? [
        ...new Set(
          value.filter(
            (entry): entry is string =>
              typeof entry === "string" && entry.length > 0,
          ),
        ),
      ]
    : [];
}

export function filterNumberInRange(
  value: unknown,
  maximum: number,
  integer = false,
): number | null {
  return typeof value === "number" &&
    Number.isFinite(value) &&
    value >= 0 &&
    value <= maximum &&
    (!integer || Number.isInteger(value))
    ? value
    : null;
}

function text(value: unknown): string {
  return typeof value === "string" ? value.slice(0, 1024) : "";
}

function oneOf<T extends string>(
  value: unknown,
  allowed: readonly T[],
): T | null {
  return typeof value === "string" &&
    (allowed as readonly string[]).includes(value)
    ? (value as T)
    : null;
}

let generatedRowId = 0;

/** A row key for React; never shown and never sent. */
export function catalogFilterRowId(): string {
  generatedRowId += 1;
  return `row-${Date.now().toString(36)}-${generatedRowId}`;
}

/** Stored rows of one kind, each normalized, with unique ids. */
export function filterRows<T>(
  value: unknown,
  normalize: (row: Record<string, unknown>, id: string) => T | null,
): T[] {
  if (!Array.isArray(value)) return [];
  const seen = new Set<string>();
  const normalized: T[] = [];
  for (const entry of value.slice(0, TITLE_CATALOG_MAX_CONDITIONS_PER_KIND)) {
    const row = filterRecord(entry);
    let id = typeof row.id === "string" && row.id ? row.id : "";
    if (!id || seen.has(id)) id = catalogFilterRowId();
    seen.add(id);
    const next = normalize(row, id);
    if (next) normalized.push(next);
  }
  return normalized;
}

export function filterRatingRow(
  row: Record<string, unknown>,
  id: string,
): TitleCatalogRatingRow | null {
  const source = typeof row.source === "string" ? row.source : "";
  const operator = oneOf(row.operator, TITLE_CATALOG_RATING_OPERATORS);
  if (!(source in TITLE_CATALOG_RATING_SCALES) || !operator) return null;
  return {
    id,
    source,
    operator,
    value: text(row.value),
    maximum: text(row.maximum),
    minimumVotes:
      typeof row.minimumVotes === "string" ? text(row.minimumVotes) : null,
  };
}

function dateRow(
  row: Record<string, unknown>,
  id: string,
): TitleCatalogDateRow | null {
  const kind = oneOf(row.kind, TITLE_CATALOG_DATE_KINDS);
  const operator = oneOf(row.operator, TITLE_CATALOG_DATE_OPERATORS);
  if (!kind || !operator) return null;
  return {
    id,
    kind,
    operator,
    days: text(row.days),
    date: text(row.date),
    endDate: text(row.endDate),
  };
}

/** A reader for stored text rows over `fields`. */
export function filterTextRow<Field extends string>(fields: readonly Field[]) {
  return (
    row: Record<string, unknown>,
    id: string,
  ): (Omit<TitleCatalogTextRow, "field"> & { field: Field }) | null => {
    const field = oneOf(row.field, fields);
    const operator = oneOf(row.operator, TITLE_CATALOG_TEXT_OPERATORS);
    if (!field || !operator) return null;
    return { id, field, operator, value: text(row.value) };
  };
}

const textRow = filterTextRow(TITLE_CATALOG_TEXT_FIELDS);

function numberRow(
  row: Record<string, unknown>,
  id: string,
): TitleCatalogNumberRow | null {
  const field = oneOf(row.field, TITLE_CATALOG_NUMBER_FIELDS);
  const operator = oneOf(row.operator, TITLE_CATALOG_NUMBER_OPERATORS);
  if (!field || !operator) return null;
  return {
    id,
    field,
    operator,
    value: text(row.value),
    maximum: text(row.maximum),
  };
}

/** Unique non-empty strings, capped at the server's list ceiling. */
export function filterStrings(value: unknown): string[] {
  return strings(value).slice(0, TITLE_CATALOG_MAX_VALUES_PER_LIST);
}

/** Stored include and exclude lists for `fields`, empty ones dropped. */
export function filterValueSelections<Field extends string>(
  value: unknown,
  fields: readonly Field[],
): Partial<Record<Field, TitleCatalogValueSelection>> {
  const source = filterRecord(value);
  const selections: Partial<Record<Field, TitleCatalogValueSelection>> = {};
  for (const field of fields) {
    const selection = filterRecord(source[field]);
    const include = filterStrings(selection.include);
    const exclude = filterStrings(selection.exclude);
    if (include.length > 0 || exclude.length > 0) {
      selections[field] = { include, exclude };
    }
  }
  return selections;
}

function shares(value: unknown): TitleCatalogMonitoredShare[] {
  return strings(value).filter((entry): entry is TitleCatalogMonitoredShare =>
    (TITLE_CATALOG_MONITORED_SHARES as readonly string[]).includes(entry),
  );
}

export function normalizeCatalogFilters(value: unknown): CatalogFilterState {
  const state = filterRecord(value);
  const quick = filterRecord(state.quick);
  const advanced = filterRecord(state.advanced);
  return {
    query: typeof state.query === "string" ? state.query : "",
    libraryIds: strings(state.libraryIds),
    quick: {
      monitored: quick.monitored === true,
      unmonitored: quick.unmonitored === true,
      continuing: quick.continuing === true,
      ended: quick.ended === true,
    },
    advanced: {
      rootFolderIds: strings(advanced.rootFolderIds),
      genreTagKeys: strings(advanced.genreTagKeys),
      themeTagKeys: strings(advanced.themeTagKeys),
      userTagLabels: strings(advanced.userTagLabels),
      minimumYear: filterNumberInRange(advanced.minimumYear, 9999, true),
      maximumYear: filterNumberInRange(advanced.maximumYear, 9999, true),
      minimumRating: filterNumberInRange(advanced.minimumRating, 10),
      presences: strings(advanced.presences).filter(
        (value): value is TitleCatalogAdvancedFilters["presences"][number] =>
          value === "MISSING" || value === "PARTIAL" || value === "COMPLETE",
      ),
      needsAttention: advanced.needsAttention === true,
      excludeGenreTagKeys: filterStrings(advanced.excludeGenreTagKeys),
      excludeThemeTagKeys: filterStrings(advanced.excludeThemeTagKeys),
      excludeUserTagLabels: filterStrings(advanced.excludeUserTagLabels),
      ratings: filterRows(advanced.ratings, filterRatingRow),
      ratingsMatch: advanced.ratingsMatch === "ANY" ? "ANY" : "ALL",
      ratingsIncludeUnrated: advanced.ratingsIncludeUnrated === true,
      values: filterValueSelections(
        advanced.values,
        TITLE_CATALOG_VALUE_FIELDS,
      ),
      dates: filterRows(advanced.dates, dateRow),
      texts: filterRows(advanced.texts, textRow),
      numbers: filterRows(advanced.numbers, numberRow),
      seasonsMonitored: shares(advanced.seasonsMonitored),
      episodesMonitored: shares(advanced.episodesMonitored),
      hasMissingSeason:
        typeof advanced.hasMissingSeason === "boolean"
          ? advanced.hasMissingSeason
          : null,
    },
  };
}

/**
 * What the catalog would ask for. Two states with one signature show the same
 * titles, so a row still being typed is not an unsaved change.
 */
export function catalogFilterSignature(state: CatalogFilterState): string {
  return JSON.stringify({
    query: state.query.trim(),
    libraryIds: [...state.libraryIds].sort(),
    filter: titleCatalogFilterInput(state.quick, state.advanced),
  });
}

/**
 * How many conditions a filter state applies, for a short summary: each row
 * and each narrowed field counts once.
 */
export function catalogFilterConditionCount(state: CatalogFilterState): number {
  const filter: Record<string, unknown> =
    titleCatalogFilterInput(state.quick, state.advanced) ?? {};
  let count =
    (state.query.trim() ? 1 : 0) + (state.libraryIds.length > 0 ? 1 : 0);
  for (const [key, value] of Object.entries(filter)) {
    if (key === "ratingsMatch" || key === "ratingsIncludeUnrated") continue;
    if (Array.isArray(value)) {
      const perRow =
        key === "ratings" ||
        key === "values" ||
        key === "dates" ||
        key === "texts" ||
        key === "numbers";
      count += perRow ? value.length : value.length > 0 ? 1 : 0;
    } else if (value !== null && value !== undefined) {
      count += 1;
    }
  }
  return count;
}

/** Version of the filter state a saved filter carries. */
export const SAVED_CATALOG_FILTER_VERSION = 1;

/** The JSON object a saved filter stores for the catalog's filter state. */
export function savedCatalogFilterConditions(
  state: CatalogFilterState,
): Record<string, unknown> {
  return {
    version: SAVED_CATALOG_FILTER_VERSION,
    state: normalizeCatalogFilters(state),
  };
}

/**
 * The catalog filter state a saved filter holds; unreadable parts drop out.
 * Null for conditions this version of the web does not know how to read, such
 * as a filter saved by a newer one: they are shown but never applied, since
 * reading them as this version would apply a different filter.
 */
export function catalogFiltersFromSaved(
  conditions: unknown,
): CatalogFilterState | null {
  const saved = filterRecord(conditions);
  if (saved.version !== SAVED_CATALOG_FILTER_VERSION) return null;
  return normalizeCatalogFilters(saved.state);
}

export function emptyCatalogFilters(): CatalogFilterState {
  return normalizeCatalogFilters({
    quick: EMPTY_TITLE_QUICK_FILTERS,
    advanced: EMPTY_TITLE_ADVANCED_FILTERS,
  });
}

export function readCatalogFilters(facet: Facet): CatalogFilterState {
  try {
    if (typeof window !== "undefined") {
      return normalizeCatalogFilters(
        JSON.parse(
          window.localStorage.getItem(STORAGE_PREFIX + facet) ?? "null",
        ),
      );
    }
  } catch {
    // Unavailable or stale browser storage must not prevent catalog access.
  }
  return emptyCatalogFilters();
}

export function writeCatalogFilters(
  facet: Facet,
  state: CatalogFilterState,
): void {
  if (typeof window === "undefined") return;
  try {
    const serialized = JSON.stringify(normalizeCatalogFilters(state));
    if (serialized === JSON.stringify(emptyCatalogFilters())) {
      window.localStorage.removeItem(STORAGE_PREFIX + facet);
    } else {
      window.localStorage.setItem(STORAGE_PREFIX + facet, serialized);
    }
  } catch {
    // Keep filters usable in memory when browser storage is unavailable.
  }
}
