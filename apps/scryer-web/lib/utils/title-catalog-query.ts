import { userTitleTags } from "./title-tags.ts";

/** Keep selection atomic: callers receive every matching record or none. */
export async function loadTitleCatalogSelection<T>(
  pageSize: number,
  loadPage: (offset: number) => Promise<{ items: T[]; hasMore: boolean }>,
  isCurrent: () => boolean,
): Promise<T[] | null> {
  const titles: T[] = [];
  for (let offset = 0; ; offset += pageSize) {
    const page = await loadPage(offset);
    if (!isCurrent()) return null;
    titles.push(...page.items);
    if (!page.hasMore) return titles;
    // Let the caller supply its localized load-failure message.
    if (page.items.length === 0) throw new Error();
  }
}

export type TitleCatalogQuickFilters = {
  monitored: boolean;
  unmonitored: boolean;
  continuing: boolean;
  ended: boolean;
};

/**
 * How much of a title is on disk. The states are toggles an operator combines, so
 * the filter carries a list rather than one value.
 */
export type TitleCatalogPresence = "MISSING" | "PARTIAL" | "COMPLETE";

export type TitleCatalogAdvancedFilters = {
  rootFolderIds: string[];
  genreTagKeys: string[];
  themeTagKeys: string[];
  /**
   * Administrator-defined user tags, any-of. Distinct from the two canonical
   * tag key lists above: those are SMG-derived genre and theme keys, these are
   * labels from the title-tag registry and travel as
   * `TitleCatalogFilterInput.tags`.
   */
  userTagLabels: string[];
  minimumYear: number | null;
  maximumYear: number | null;
  minimumRating: number | null;
  /** Selected file-presence states, any-of; empty means no presence filter. */
  presences: TitleCatalogPresence[];
  /**
   * Keep titles holding a file whose scan failed or that needs review. A boolean
   * rather than a state because the two scan statuses are one question.
   */
  needsAttention: boolean;
  /** Genre, theme and user tags to leave out, any-of. */
  excludeGenreTagKeys: string[];
  excludeThemeTagKeys: string[];
  excludeUserTagLabels: string[];
  /** Rating rows, each on its source's own scale. */
  ratings: TitleCatalogRatingRow[];
  ratingsMatch: TitleCatalogMatch;
  /** Let a title a row's source has not rated pass that row. */
  ratingsIncludeUnrated: boolean;
  /** Include and exclude lists over stored values, keyed by field. */
  values: Partial<Record<TitleCatalogValueField, TitleCatalogValueSelection>>;
  dates: TitleCatalogDateRow[];
  texts: TitleCatalogTextRow[];
  numbers: TitleCatalogNumberRow[];
  seasonsMonitored: TitleCatalogMonitoredShare[];
  episodesMonitored: TitleCatalogMonitoredShare[];
  /** True keeps series with a missing season, false the rest; null both. */
  hasMissingSeason: boolean | null;
};

export type TitleCatalogMatch = "ALL" | "ANY";
export type TitleCatalogMonitoredShare = "ALL" | "SOME" | "NONE";
export const TITLE_CATALOG_MONITORED_SHARES: readonly TitleCatalogMonitoredShare[] =
  ["ALL", "SOME", "NONE"];

export const TITLE_CATALOG_VALUE_FIELDS = [
  "ORIGINAL_LANGUAGE",
  "COUNTRY",
  "STUDIO",
  "NETWORK",
  "AGE_RATING",
  "MINIMUM_AVAILABILITY",
  "QUALITY_PROFILE",
  "RELEASE_GROUP",
  "RESOLUTION",
  "HDR_FORMAT",
  "AUDIO_CODEC",
] as const;
export type TitleCatalogValueField =
  (typeof TITLE_CATALOG_VALUE_FIELDS)[number];
export type TitleCatalogValueSelection = {
  include: string[];
  exclude: string[];
};

export type TitleCatalogRatingOperator = "AT_LEAST" | "AT_MOST" | "BETWEEN";
export const TITLE_CATALOG_RATING_OPERATORS: readonly TitleCatalogRatingOperator[] =
  ["AT_LEAST", "AT_MOST", "BETWEEN"];
/** One rating condition as typed: values stay text until they reach the wire. */
export type TitleCatalogRatingRow = {
  id: string;
  source: string;
  operator: TitleCatalogRatingOperator;
  value: string;
  maximum: string;
  /** Null when the row asks for no vote count. */
  minimumVotes: string | null;
};

/** Rating sources the catalog filters on, with each one's native scale. */
export const TITLE_CATALOG_RATING_SCALES: Readonly<Record<string, number>> = {
  imdb: 10,
  tomatoes: 100,
  audience: 100,
  metacritic: 100,
  mcuser: 10,
  letterboxd: 5,
  tmdb: 10,
  tvdb: 10,
  trakt: 10,
  mal: 10,
  anilist: 100,
  anidb: 10,
  mdblist: 100,
};

export const TITLE_CATALOG_DATE_KINDS = [
  "RELEASE",
  "DIGITAL_RELEASE",
  "FIRST_AIRED",
  "EPISODE_AIRED",
  "ADDED",
] as const;
export type TitleCatalogDateKind = (typeof TITLE_CATALOG_DATE_KINDS)[number];
export const TITLE_CATALOG_DATE_OPERATORS = [
  "IN_NEXT",
  "IN_LAST",
  "NOT_IN_NEXT",
  "NOT_IN_LAST",
  "BEFORE",
  "AFTER",
  "BETWEEN",
] as const;
export type TitleCatalogDateOperator =
  (typeof TITLE_CATALOG_DATE_OPERATORS)[number];
export type TitleCatalogDateRow = {
  id: string;
  kind: TitleCatalogDateKind;
  operator: TitleCatalogDateOperator;
  days: string;
  /** `YYYY-MM-DD`. */
  date: string;
  endDate: string;
};

export const TITLE_CATALOG_TEXT_FIELDS = [
  "TITLE",
  "PATH",
  "RELEASE_GROUP",
  "FILE_NAME",
] as const;
export type TitleCatalogTextField = (typeof TITLE_CATALOG_TEXT_FIELDS)[number];
export const TITLE_CATALOG_TEXT_OPERATORS = [
  "CONTAINS",
  "DOES_NOT_CONTAIN",
  "STARTS_WITH",
  "DOES_NOT_START_WITH",
  "ENDS_WITH",
  "DOES_NOT_END_WITH",
  "IS",
  "IS_NOT",
] as const;
export type TitleCatalogTextOperator =
  (typeof TITLE_CATALOG_TEXT_OPERATORS)[number];
export type TitleCatalogTextRow = {
  id: string;
  field: TitleCatalogTextField;
  operator: TitleCatalogTextOperator;
  value: string;
};

export const TITLE_CATALOG_NUMBER_FIELDS = [
  "SIZE_ON_DISK",
  "AVERAGE_EPISODE_SIZE",
  "SEASON_COUNT",
  "EPISODE_PROGRESS",
  "RUNTIME",
  "MINIMUM_AGE",
  "CERTIFICATION_LEVEL",
] as const;
export type TitleCatalogNumberField =
  (typeof TITLE_CATALOG_NUMBER_FIELDS)[number];

/** Number fields read from a title's content ratings, which Discover shares. */
export const TITLE_CONTENT_RATING_NUMBER_FIELDS = [
  "MINIMUM_AGE",
  "CERTIFICATION_LEVEL",
] as const;
export type TitleContentRatingNumberField =
  (typeof TITLE_CONTENT_RATING_NUMBER_FIELDS)[number];

/**
 * The US certification ladder the server compares levels on, lowest first.
 * Each level lists the labels it holds.
 */
export const TITLE_CERTIFICATION_LEVELS: readonly {
  level: number;
  labels: readonly string[];
}[] = [
  { level: 0, labels: ["G", "TV-Y", "TV-Y7", "TV-G"] },
  { level: 1, labels: ["PG", "TV-PG"] },
  { level: 2, labels: ["PG-13", "TV-14"] },
  { level: 3, labels: ["R"] },
  { level: 4, labels: ["NC-17", "TV-MA"] },
];
/** The oldest age a minimum-age bound may name. */
export const TITLE_MINIMUM_AGE_CEILING = 99;
export const TITLE_CATALOG_NUMBER_OPERATORS = [
  "AT_LEAST",
  "AT_MOST",
  "EXACTLY",
  "BETWEEN",
] as const;
export type TitleCatalogNumberOperator =
  (typeof TITLE_CATALOG_NUMBER_OPERATORS)[number];
/** Sizes are typed in GiB and sent in bytes. */
export type TitleCatalogNumberRow = {
  id: string;
  field: TitleCatalogNumberField;
  operator: TitleCatalogNumberOperator;
  value: string;
  maximum: string;
};

/** Sizes are typed in GiB, the binary unit the catalog shows sizes in. */
export const TITLE_CATALOG_SIZE_UNIT_BYTES = 1024 ** 3;
/** The server's per-kind and per-list ceilings. */
export const TITLE_CATALOG_MAX_CONDITIONS_PER_KIND = 64;
export const TITLE_CATALOG_MAX_VALUES_PER_LIST = 500;
export const TITLE_CATALOG_MAX_VALUE_CHARS = 512;
export const TITLE_CATALOG_MAX_RELATIVE_DAYS = 36_500;

export type TitleCatalogSortStateLike = {
  key: string;
  direction: string;
};

export type TitleCatalogProjection = {
  graph?: boolean;
  includeSettings?: boolean;
  library: boolean;
  quality: boolean;
  profile: boolean;
  size: boolean;
  episodes: boolean;
  runtime: boolean;
  root: boolean;
  ratings: boolean;
  movieMedia: boolean;
  popularity: boolean;
  /** The title's provider ids, which the library graph joins on. */
  externalIds?: boolean;
  /** The lifecycle deletion countdown drawn over the title's poster. */
  posterCountdown?: boolean;
};

export type TitleCatalogQueryOptions = {
  facet: string;
  libraryIds: string[];
  query: string;
  filters: TitleCatalogQuickFilters;
  advancedFilters?: TitleCatalogAdvancedFilters;
  sort: TitleCatalogSortStateLike;
  projection?: TitleCatalogProjection;
  limit: number;
  offset: number;
};

export const EMPTY_TITLE_QUICK_FILTERS: TitleCatalogQuickFilters = {
  monitored: false,
  unmonitored: false,
  continuing: false,
  ended: false,
};

export const EMPTY_TITLE_ADVANCED_FILTERS: TitleCatalogAdvancedFilters = {
  rootFolderIds: [],
  genreTagKeys: [],
  themeTagKeys: [],
  userTagLabels: [],
  minimumYear: null,
  maximumYear: null,
  minimumRating: null,
  presences: [],
  needsAttention: false,
  excludeGenreTagKeys: [],
  excludeThemeTagKeys: [],
  excludeUserTagLabels: [],
  ratings: [],
  ratingsMatch: "ALL",
  ratingsIncludeUnrated: false,
  values: {},
  dates: [],
  texts: [],
  numbers: [],
  seasonsMonitored: [],
  episodesMonitored: [],
  hasMissingSeason: null,
};

const EMPTY_TITLE_CATALOG_PROJECTION: TitleCatalogProjection = {
  library: false,
  quality: false,
  profile: false,
  size: false,
  episodes: false,
  runtime: false,
  root: false,
  ratings: false,
  movieMedia: false,
  popularity: false,
};

const TITLE_CATALOG_SORT_KEYS: Record<string, string> = {
  name: "TITLE",
  library: "LIBRARY",
  monitored: "MONITORED",
  quality: "QUALITY",
  profile: "PROFILE",
  episodes: "EPISODES",
  status: "STATUS",
  added: "ADDED",
  size: "SIZE",
  year: "YEAR",
  runtime: "RUNTIME",
  root: "ROOT",
  popularity: "POPULARITY",
  resolution: "MEDIA_RESOLUTION",
  hdr: "MEDIA_HDR",
  audioCodec: "MEDIA_AUDIO_CODEC",
  ratingScryer: "RATING_SCRYER",
  ratingImdb: "RATING_IMDB",
  ratingRottenTomatoes: "RATING_ROTTEN_TOMATOES",
  ratingPopcornmeter: "RATING_POPCORNMETER",
  ratingMetacritic: "RATING_METACRITIC",
  ratingMetacriticUser: "RATING_METACRITIC_USER",
  ratingLetterboxd: "RATING_LETTERBOXD",
  ratingTmdb: "RATING_TMDB",
  ratingTvdb: "RATING_TVDB",
  ratingTrakt: "RATING_TRAKT",
  ratingMyanimelist: "RATING_MYANIMELIST",
  ratingAnilist: "RATING_ANILIST",
  ratingAnidb: "RATING_ANIDB",
  ratingMdblist: "RATING_MDBLIST",
};

const SHARED_RATING_COLUMN_KEYS = new Set([
  "ratingImdb",
  "ratingRottenTomatoes",
  "ratingPopcornmeter",
  "ratingMetacritic",
  "ratingMetacriticUser",
  "ratingLetterboxd",
  "ratingTmdb",
  "ratingTvdb",
  "ratingTrakt",
  "ratingMdblist",
]);

const ANIME_RATING_COLUMN_KEYS = new Set([
  "ratingImdb",
  "ratingTmdb",
  "ratingTvdb",
  "ratingTrakt",
  "ratingMyanimelist",
  "ratingAnilist",
  "ratingAnidb",
  "ratingMdblist",
]);

function normalizedFacet(facet: string) {
  const lowered = facet.toLowerCase();
  return lowered === "movie" || lowered === "series" || lowered === "anime"
    ? lowered
    : null;
}

export function titleCatalogSortInput(sort: TitleCatalogSortStateLike) {
  const key = TITLE_CATALOG_SORT_KEYS[sort.key] ?? "SIZE";

  return {
    key,
    // Normalize here so stale persisted sort state (pre-0.17 lowercase) can
    // never reach the SortDirectionValue enum argument.
    direction: sort.direction.toUpperCase() === "DESC" ? "DESC" : "ASC",
  };
}

/** A typed bound as a finite, non-negative number, or null. */
function parseBound(text: string, ceiling: number): number | null {
  const trimmed = text.trim().replace(",", ".");
  if (!/^\d+(\.\d+)?$|^\.\d+$/.test(trimmed)) return null;
  const value = Number(trimmed);
  return Number.isFinite(value) && value >= 0 && value <= ceiling
    ? value
    : null;
}

function parseWholeNumber(text: string, ceiling: number): number | null {
  const trimmed = text.trim();
  if (!/^\d+$/.test(trimmed)) return null;
  const value = Number(trimmed);
  return Number.isSafeInteger(value) && value <= ceiling ? value : null;
}

const DAY_PATTERN = /^\d{4}-\d{2}-\d{2}$/;

function isDay(text: string): boolean {
  if (!DAY_PATTERN.test(text)) return false;
  const parsed = new Date(`${text}T00:00:00Z`);
  return (
    !Number.isNaN(parsed.getTime()) &&
    parsed.toISOString().slice(0, 10) === text
  );
}

/** The wire form of one rating row, or null while it is incomplete. */
export function titleCatalogRatingInput(row: TitleCatalogRatingRow) {
  const scale = TITLE_CATALOG_RATING_SCALES[row.source];
  if (scale === undefined) return null;
  const value = parseBound(row.value, scale);
  if (value === null) return null;
  let maximum: number | null = null;
  if (row.operator === "BETWEEN") {
    maximum = parseBound(row.maximum, scale);
    if (maximum === null || maximum < value) return null;
  }
  let minimumVotes: number | null = null;
  if (row.minimumVotes !== null && row.minimumVotes.trim() !== "") {
    minimumVotes = parseWholeNumber(row.minimumVotes, 2_147_483_647);
    if (minimumVotes === null) return null;
  }
  return {
    source: row.source,
    operator: row.operator,
    value,
    ...(maximum !== null ? { maximum } : {}),
    ...(minimumVotes ? { minimumVotes } : {}),
  };
}

/** The wire form of one date row, or null while it is incomplete. */
export function titleCatalogDateInput(row: TitleCatalogDateRow) {
  switch (row.operator) {
    case "IN_NEXT":
    case "IN_LAST":
    case "NOT_IN_NEXT":
    case "NOT_IN_LAST": {
      const days = parseWholeNumber(row.days, TITLE_CATALOG_MAX_RELATIVE_DAYS);
      return days === null
        ? null
        : { kind: row.kind, operator: row.operator, days };
    }
    case "BEFORE":
    case "AFTER":
      return isDay(row.date)
        ? { kind: row.kind, operator: row.operator, date: row.date }
        : null;
    case "BETWEEN":
      return isDay(row.date) && isDay(row.endDate) && row.endDate >= row.date
        ? {
            kind: row.kind,
            operator: row.operator,
            date: row.date,
            endDate: row.endDate,
          }
        : null;
  }
}

/** The wire form of one text row, or null while it is blank or too long. */
export function titleCatalogTextInput<Field extends string>(
  row: Pick<TitleCatalogTextRow, "operator" | "value"> & { field: Field },
) {
  const value = row.value.trim();
  return value.length > 0 && [...value].length <= TITLE_CATALOG_MAX_VALUE_CHARS
    ? { field: row.field, operator: row.operator, value }
    : null;
}

function numberUnit(field: TitleCatalogNumberField): {
  factor: number;
  ceiling: number;
} {
  switch (field) {
    case "SIZE_ON_DISK":
    case "AVERAGE_EPISODE_SIZE":
      // About a petabyte in GiB, far past any library.
      return { factor: TITLE_CATALOG_SIZE_UNIT_BYTES, ceiling: 1_000_000 };
    case "EPISODE_PROGRESS":
      return { factor: 1, ceiling: 100 };
    case "SEASON_COUNT":
    case "RUNTIME":
      return { factor: 1, ceiling: 1_000_000 };
    case "MINIMUM_AGE":
      return { factor: 1, ceiling: TITLE_MINIMUM_AGE_CEILING };
    case "CERTIFICATION_LEVEL":
      return {
        factor: 1,
        ceiling: TITLE_CERTIFICATION_LEVELS.length - 1,
      };
  }
}

/** The wire form of one size or count row, or null while it is incomplete. */
export function titleCatalogNumberInput<Field extends TitleCatalogNumberField>(
  row: Omit<TitleCatalogNumberRow, "field"> & { field: Field },
) {
  const { factor, ceiling } = numberUnit(row.field);
  // Ages and certification levels are whole numbers.
  const parse =
    row.field === "MINIMUM_AGE" || row.field === "CERTIFICATION_LEVEL"
      ? parseWholeNumber
      : parseBound;
  const value = parse(row.value, ceiling);
  if (value === null) return null;
  if (row.operator !== "BETWEEN") {
    return {
      field: row.field,
      operator: row.operator,
      value: Math.round(value * factor),
    };
  }
  const maximum = parse(row.maximum, ceiling);
  if (maximum === null || maximum < value) return null;
  return {
    field: row.field,
    operator: row.operator,
    value: Math.round(value * factor),
    maximum: Math.round(maximum * factor),
  };
}

/** A list as sent: blanks and repeats dropped, capped and sorted. */
export function titleCatalogSortedUnique(values: readonly string[]): string[] {
  return [...new Set(values.filter((value) => value.trim().length > 0))]
    .slice(0, TITLE_CATALOG_MAX_VALUES_PER_LIST)
    .sort();
}

/** The complete rows of one kind on the wire, up to the server's ceiling. */
export function titleCatalogCompleteRows<Row, Wire>(
  rows: readonly Row[],
  toWire: (row: Row) => Wire | null,
): Wire[] {
  return rows
    .map(toWire)
    .filter((wire): wire is Wire => wire !== null)
    .slice(0, TITLE_CATALOG_MAX_CONDITIONS_PER_KIND);
}

/** The value conditions on the wire, in `fields` order, skipping empty ones. */
export function titleCatalogValueConditions<Field extends string>(
  values: Partial<Record<Field, TitleCatalogValueSelection>>,
  fields: readonly Field[],
) {
  return fields.flatMap((field) => {
    const selection = values[field];
    const include = titleCatalogSortedUnique(selection?.include ?? []);
    const exclude = titleCatalogSortedUnique(selection?.exclude ?? []);
    return include.length > 0 || exclude.length > 0
      ? [
          {
            field,
            ...(include.length > 0 ? { include } : {}),
            ...(exclude.length > 0 ? { exclude } : {}),
          },
        ]
      : [];
  });
}

/**
 * The finer conditions on the wire. Only complete rows are sent, so a row
 * still being typed neither reloads the catalog nor draws a refusal.
 */
function titleCatalogConditionInput(advanced: TitleCatalogAdvancedFilters) {
  const excludeGenreTagKeys = titleCatalogSortedUnique(
    advanced.excludeGenreTagKeys,
  );
  const excludeThemeTagKeys = titleCatalogSortedUnique(
    advanced.excludeThemeTagKeys,
  );
  const excludeTags = userTitleTags(advanced.excludeUserTagLabels);
  const ratings = titleCatalogCompleteRows(
    advanced.ratings,
    titleCatalogRatingInput,
  );
  const values = titleCatalogValueConditions(
    advanced.values,
    TITLE_CATALOG_VALUE_FIELDS,
  );
  const dates = titleCatalogCompleteRows(advanced.dates, titleCatalogDateInput);
  const texts = titleCatalogCompleteRows(advanced.texts, titleCatalogTextInput);
  const numbers = titleCatalogCompleteRows(
    advanced.numbers,
    titleCatalogNumberInput,
  );
  const seasonsMonitored = TITLE_CATALOG_MONITORED_SHARES.filter((share) =>
    advanced.seasonsMonitored.includes(share),
  );
  const episodesMonitored = TITLE_CATALOG_MONITORED_SHARES.filter((share) =>
    advanced.episodesMonitored.includes(share),
  );
  return {
    ...(excludeGenreTagKeys.length > 0 ? { excludeGenreTagKeys } : {}),
    ...(excludeThemeTagKeys.length > 0 ? { excludeThemeTagKeys } : {}),
    ...(excludeTags.length > 0 ? { excludeTags } : {}),
    ...(ratings.length > 0
      ? {
          ratings,
          ...(advanced.ratingsMatch === "ANY" ? { ratingsMatch: "ANY" } : {}),
          ...(advanced.ratingsIncludeUnrated
            ? { ratingsIncludeUnrated: true }
            : {}),
        }
      : {}),
    ...(values.length > 0 ? { values } : {}),
    ...(dates.length > 0 ? { dates } : {}),
    ...(texts.length > 0 ? { texts } : {}),
    ...(numbers.length > 0 ? { numbers } : {}),
    ...(seasonsMonitored.length > 0 ? { seasonsMonitored } : {}),
    ...(episodesMonitored.length > 0 ? { episodesMonitored } : {}),
    ...(advanced.hasMissingSeason !== null
      ? { hasMissingSeason: advanced.hasMissingSeason }
      : {}),
  };
}

/** Whether any advanced filter narrows the catalog. */
export function titleCatalogAdvancedFiltersActive(
  advanced: TitleCatalogAdvancedFilters,
): boolean {
  return titleCatalogFilterInput(EMPTY_TITLE_QUICK_FILTERS, advanced) !== null;
}

export function titleCatalogFilterInput(
  filters: TitleCatalogQuickFilters,
  advancedFilters: TitleCatalogAdvancedFilters = EMPTY_TITLE_ADVANCED_FILTERS,
) {
  const monitored =
    filters.monitored === filters.unmonitored
      ? null
      : filters.monitored
        ? true
        : false;
  const contentStatuses = [
    filters.continuing ? "CONTINUING" : null,
    filters.ended ? "ENDED" : null,
  ].filter((value): value is string => Boolean(value));

  const rootFolderIds = [...advancedFilters.rootFolderIds].sort();
  const genreTagKeys = [...advancedFilters.genreTagKeys].sort();
  const themeTagKeys = [...advancedFilters.themeTagKeys].sort();
  // User tags reach the wire in the registry's own normal form, so a stale
  // persisted filter and a freshly picked one produce the same query key.
  const tags = userTitleTags(advancedFilters.userTagLabels);
  const presences = [...advancedFilters.presences].sort();
  const minimumRating =
    advancedFilters.minimumRating != null && advancedFilters.minimumRating > 0
      ? advancedFilters.minimumRating
      : null;
  const conditions = titleCatalogConditionInput(advancedFilters);

  if (
    Object.keys(conditions).length === 0 &&
    monitored === null &&
    contentStatuses.length === 0 &&
    rootFolderIds.length === 0 &&
    genreTagKeys.length === 0 &&
    themeTagKeys.length === 0 &&
    tags.length === 0 &&
    advancedFilters.minimumYear === null &&
    advancedFilters.maximumYear === null &&
    minimumRating === null &&
    advancedFilters.presences.length === 0 &&
    !advancedFilters.needsAttention
  ) {
    return null;
  }

  return {
    monitored,
    contentStatuses,
    ...(rootFolderIds.length > 0 ? { rootFolderIds } : {}),
    ...(genreTagKeys.length > 0 ? { genreTagKeys } : {}),
    ...(themeTagKeys.length > 0 ? { themeTagKeys } : {}),
    ...(tags.length > 0 ? { tags } : {}),
    ...(advancedFilters.minimumYear !== null
      ? { minimumYear: advancedFilters.minimumYear }
      : {}),
    ...(advancedFilters.maximumYear !== null
      ? { maximumYear: advancedFilters.maximumYear }
      : {}),
    ...(minimumRating !== null ? { minimumRating } : {}),
    // Sorted so that picking the same two states in either order is one filter, the
    // way the tag and root lists above already behave.
    ...(presences.length > 0 ? { presences } : {}),
    ...(advancedFilters.needsAttention ? { needsAttention: true } : {}),
    ...conditions,
  };
}

type TitleCatalogFilterWire = NonNullable<
  ReturnType<typeof titleCatalogFilterInput>
>;

/** Minutes this browser's clock is ahead of UTC, now. */
export function viewerUtcOffsetMinutes(): number {
  // `0 -` keeps UTC at 0 rather than -0.
  return 0 - new Date().getTimezoneOffset();
}

/** Whether a filter's conditions count days: dates, episode progress or missing seasons. */
function titleCatalogFilterCountsDays(filter: TitleCatalogFilterWire): boolean {
  return (
    (filter.dates?.length ?? 0) > 0 ||
    filter.hasMissingSeason !== undefined ||
    (filter.numbers ?? []).some((row) => row.field === "EPISODE_PROGRESS")
  );
}

/**
 * A catalog filter as sent. One whose conditions count days carries the
 * viewer's offset from UTC, so "today" and the added date's days are the
 * viewer's, as the calendar's are.
 */
export function titleCatalogFilterWithViewerDays(
  filter: TitleCatalogFilterWire | null,
  utcOffsetMinutes: number = viewerUtcOffsetMinutes(),
) {
  if (!filter || !titleCatalogFilterCountsDays(filter)) return filter;
  return { ...filter, utcOffsetMinutes };
}

export function titleCatalogProjectionSignature(
  projection: TitleCatalogProjection | undefined,
) {
  const normalized = projection ?? EMPTY_TITLE_CATALOG_PROJECTION;
  return [
    normalized.includeSettings === false && "poster",
    normalized.graph && "graph",
    normalized.library && "library",
    normalized.quality && "quality",
    normalized.profile && "profile",
    normalized.size && "size",
    normalized.episodes && "episodes",
    normalized.runtime && "runtime",
    normalized.root && "root",
    normalized.ratings && "ratings",
    normalized.movieMedia && "movieMedia",
    normalized.popularity && "popularity",
    normalized.externalIds && "externalIds",
    normalized.posterCountdown && "posterCountdown",
  ]
    .filter(Boolean)
    .join(":");
}

/**
 * What the catalog fetches while the library graph is shown: the provider ids
 * the graph joins on and every value a node can be sized by. The graph shows
 * no settings or table columns, so it asks for none.
 */
export function titleCatalogProjectionForGraph(): TitleCatalogProjection {
  return {
    ...EMPTY_TITLE_CATALOG_PROJECTION,
    graph: true,
    includeSettings: false,
    ratings: true,
    popularity: true,
    externalIds: true,
  };
}

export function titleCatalogProjectionForTable({
  facet,
  visibleColumns,
  sort,
}: {
  facet: string;
  visibleColumns: Partial<Record<string, boolean>>;
  sort: TitleCatalogSortStateLike;
}): TitleCatalogProjection {
  const next = { ...EMPTY_TITLE_CATALOG_PROJECTION };
  const activeFacet = normalizedFacet(facet);
  const supportedRatingColumnKeys =
    activeFacet === "anime"
      ? ANIME_RATING_COLUMN_KEYS
      : SHARED_RATING_COLUMN_KEYS;
  const selectedOrSorted = (key: string) =>
    visibleColumns[key] === true || sort.key === key;
  const anyRatingSelectedOrSorted =
    Object.keys(visibleColumns).some(
      (key) =>
        supportedRatingColumnKeys.has(key) && visibleColumns[key] === true,
    ) || supportedRatingColumnKeys.has(sort.key);

  next.library = selectedOrSorted("library");
  next.quality = activeFacet === "movie" && selectedOrSorted("quality");
  next.profile = selectedOrSorted("profile");
  next.size = selectedOrSorted("size");
  next.episodes = activeFacet !== "movie" && selectedOrSorted("episodes");
  next.runtime = selectedOrSorted("runtime");
  next.root = selectedOrSorted("root");
  next.ratings = anyRatingSelectedOrSorted;
  next.movieMedia =
    activeFacet === "movie" &&
    (selectedOrSorted("resolution") ||
      selectedOrSorted("hdr") ||
      selectedOrSorted("audioCodec"));
  next.popularity = activeFacet === "movie" && selectedOrSorted("popularity");

  return next;
}

export function titleCatalogQueryKey({
  facet,
  query,
  libraryIds,
  filters,
  advancedFilters,
  sort,
  projection,
}: Pick<
  TitleCatalogQueryOptions,
  | "facet"
  | "query"
  | "libraryIds"
  | "filters"
  | "advancedFilters"
  | "sort"
  | "projection"
>) {
  return JSON.stringify({
    facet,
    query: query.trim(),
    libraryIds: [...libraryIds].sort(),
    filter: titleCatalogFilterInput(filters, advancedFilters),
    sort: titleCatalogSortInput(sort),
    projection: titleCatalogProjectionSignature(projection),
  });
}

export function buildTitleCatalogQueryVariables({
  facet,
  libraryIds,
  query,
  filters,
  advancedFilters,
  sort,
  limit,
  offset,
}: TitleCatalogQueryOptions) {
  return {
    facet,
    libraryIds: libraryIds.length > 0 ? libraryIds : null,
    query: query.trim() || null,
    filter: titleCatalogFilterWithViewerDays(
      titleCatalogFilterInput(filters, advancedFilters),
    ),
    sort: titleCatalogSortInput(sort),
    limit,
    offset,
  };
}
