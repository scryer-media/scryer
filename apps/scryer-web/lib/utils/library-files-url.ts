import type { Facet } from "@/lib/types/titles";
import type {
  LibraryFileSort,
  LibraryFileSortDirection,
  LibraryMediaFilesVariables,
  MediaFileRole,
} from "@/lib/types/library-files";

export const LIBRARY_FILES_PAGE_SIZE = 100;

/** Everything the Files page keeps in its address. `page` is zero-based. */
export type LibraryFilesUrlState = {
  titleId: string | null;
  /** Only meaningful with a title. Zero is the specials season. */
  season: number | null;
  search: string;
  libraryIds: string[];
  qualityLabels: string[];
  releaseGroups: string[];
  roles: MediaFileRole[];
  unassignedOnly: boolean;
  sort: LibraryFileSort;
  direction: LibraryFileSortDirection;
  page: number;
};

const PARAM = {
  title: "title",
  season: "season",
  search: "q",
  library: "library",
  quality: "quality",
  releaseGroup: "group",
  role: "version",
  unassigned: "unassigned",
  sort: "sort",
  direction: "dir",
  page: "page",
} as const;

const SORT_TOKEN = {
  TITLE: "title",
  SIZE: "size",
  QUALITY: "quality",
  RELEASE_GROUP: "group",
  ADDED: "added",
} as const satisfies Record<LibraryFileSort, string>;

const DIRECTION_TOKEN = {
  ASC: "asc",
  DESC: "desc",
} as const satisfies Record<LibraryFileSortDirection, string>;

const ROLE_TOKEN = {
  PRIMARY: "primary",
  ADDITIONAL: "additional",
} as const satisfies Record<MediaFileRole, string>;

const FLAG_ON = "1";

export const MEDIA_FILE_ROLES = Object.keys(ROLE_TOKEN) as MediaFileRole[];
export const LIBRARY_FILE_SORTS = Object.keys(SORT_TOKEN) as LibraryFileSort[];
export const LIBRARY_FILE_SORT_DIRECTIONS = Object.keys(
  DIRECTION_TOKEN,
) as LibraryFileSortDirection[];

/** The direction a column sorts in when it is first picked. */
const FIRST_DIRECTION: Record<LibraryFileSort, LibraryFileSortDirection> = {
  TITLE: "ASC",
  SIZE: "DESC",
  QUALITY: "DESC",
  RELEASE_GROUP: "ASC",
  ADDED: "DESC",
};

const DEFAULT_SORT: LibraryFileSort = "TITLE";

function fromToken<K extends string>(
  tokens: Record<K, string>,
  token: string | null,
): K | null {
  return (
    (Object.keys(tokens) as K[]).find((key) => tokens[key] === token) ?? null
  );
}

function wholeNumber(value: string | null): number | null {
  return value !== null && /^\d{1,9}$/.test(value) ? Number(value) : null;
}

function values(params: URLSearchParams, name: string): string[] {
  return [
    ...new Set(
      params
        .getAll(name)
        .map((value) => value.trim())
        .filter((value) => value.length > 0),
    ),
  ];
}

/** Read the page's state from its address; anything unknown is the default. */
export function parseLibraryFilesUrl(
  params: URLSearchParams,
): LibraryFilesUrlState {
  const titleId = params.get(PARAM.title)?.trim() || null;
  const sort = fromToken(SORT_TOKEN, params.get(PARAM.sort)) ?? DEFAULT_SORT;
  const page = wholeNumber(params.get(PARAM.page)) ?? 1;
  return {
    titleId,
    season: titleId ? wholeNumber(params.get(PARAM.season)) : null,
    search: params.get(PARAM.search)?.trim() ?? "",
    libraryIds: values(params, PARAM.library),
    qualityLabels: values(params, PARAM.quality),
    releaseGroups: values(params, PARAM.releaseGroup),
    roles: values(params, PARAM.role).flatMap(
      (token) => fromToken(ROLE_TOKEN, token) ?? [],
    ),
    unassignedOnly: params.get(PARAM.unassigned) === FLAG_ON,
    sort,
    direction:
      fromToken(DIRECTION_TOKEN, params.get(PARAM.direction)) ??
      FIRST_DIRECTION[sort],
    page: Math.max(0, page - 1),
  };
}

/** The address without the Files page's own parameters. */
export function withoutLibraryFilesParams(
  params: URLSearchParams,
): URLSearchParams {
  const next = new URLSearchParams(params.toString());
  for (const name of Object.values(PARAM)) next.delete(name);
  return next;
}

/** Write the state over an address, leaving out every default. */
export function writeLibraryFilesUrl(
  params: URLSearchParams,
  state: LibraryFilesUrlState,
): URLSearchParams {
  const next = withoutLibraryFilesParams(params);
  if (state.titleId) {
    next.set(PARAM.title, state.titleId);
    if (state.season !== null) next.set(PARAM.season, String(state.season));
  }
  if (state.search) next.set(PARAM.search, state.search);
  for (const id of state.libraryIds) next.append(PARAM.library, id);
  for (const label of state.qualityLabels) next.append(PARAM.quality, label);
  for (const group of state.releaseGroups) {
    next.append(PARAM.releaseGroup, group);
  }
  for (const role of state.roles) next.append(PARAM.role, ROLE_TOKEN[role]);
  if (state.unassignedOnly) next.set(PARAM.unassigned, FLAG_ON);
  if (state.sort !== DEFAULT_SORT) next.set(PARAM.sort, SORT_TOKEN[state.sort]);
  if (state.direction !== FIRST_DIRECTION[state.sort]) {
    next.set(PARAM.direction, DIRECTION_TOKEN[state.direction]);
  }
  if (state.page > 0) next.set(PARAM.page, String(state.page + 1));
  return next;
}

/**
 * Apply a change. Anything but a page change starts again from the first page,
 * and a season never outlives the title it belongs to.
 */
export function changeLibraryFilesState(
  state: LibraryFilesUrlState,
  change: Partial<LibraryFilesUrlState>,
): LibraryFilesUrlState {
  const next = { ...state, page: 0, ...change };
  if (
    next.titleId === null ||
    (next.titleId !== state.titleId && change.season === undefined)
  ) {
    next.season = null;
  }
  return next;
}

/** Pick a sort column: the active one turns around, another starts its own way. */
export function sortLibraryFilesBy(
  state: LibraryFilesUrlState,
  sort: LibraryFileSort,
): LibraryFilesUrlState {
  const direction =
    state.sort !== sort
      ? FIRST_DIRECTION[sort]
      : state.direction === "ASC"
        ? "DESC"
        : "ASC";
  return changeLibraryFilesState(state, { sort, direction });
}

const NO_FILTERS = {
  titleId: null,
  season: null,
  search: "",
  libraryIds: [],
  qualityLabels: [],
  releaseGroups: [],
  roles: [],
  unassignedOnly: false,
} satisfies Partial<LibraryFilesUrlState>;

export function clearLibraryFilesFilters(
  state: LibraryFilesUrlState,
): LibraryFilesUrlState {
  return changeLibraryFilesState(state, NO_FILTERS);
}

export function hasLibraryFilesFilters(state: LibraryFilesUrlState): boolean {
  return (
    state.titleId !== null ||
    state.search !== "" ||
    state.libraryIds.length > 0 ||
    state.qualityLabels.length > 0 ||
    state.releaseGroups.length > 0 ||
    state.roles.length > 0 ||
    state.unassignedOnly
  );
}

/** How many conditions are set, leaving out the search, which has its own box. */
export function libraryFilesConditionCount(
  state: LibraryFilesUrlState,
): number {
  return [
    state.titleId !== null,
    state.season !== null,
    state.libraryIds.length > 0,
    state.qualityLabels.length > 0,
    state.releaseGroups.length > 0,
    state.roles.length > 0,
    state.unassignedOnly,
  ].filter(Boolean).length;
}

/**
 * Whether an address says what to show: a filter, a sort or a title. A page
 * number alone does not.
 */
export function libraryFilesAddressNamesList(params: URLSearchParams): boolean {
  return (
    hasLibraryFilesFilters(parseLibraryFilesUrl(params)) ||
    fromToken(SORT_TOKEN, params.get(PARAM.sort)) !== null ||
    fromToken(DIRECTION_TOKEN, params.get(PARAM.direction)) !== null
  );
}

const orNull = <T>(list: T[]): T[] | null => (list.length > 0 ? list : null);

export function libraryFilesVariables(
  facet: Facet,
  state: LibraryFilesUrlState,
): LibraryMediaFilesVariables {
  return {
    facet,
    libraryIds: orNull(state.libraryIds),
    titleId: state.titleId,
    seasonNumber: state.season,
    search: state.search || null,
    qualityLabels: orNull(state.qualityLabels),
    releaseGroups: orNull(state.releaseGroups),
    roles: orNull(state.roles),
    unassignedOnly: state.unassignedOnly,
    sort: state.sort,
    direction: state.direction,
    limit: LIBRARY_FILES_PAGE_SIZE,
    offset: state.page * LIBRARY_FILES_PAGE_SIZE,
  };
}

/**
 * The request for the totals of `state`'s filters. Order and page do not
 * change a total, so they are fixed here and two states that differ only in
 * them ask the same thing.
 */
export function libraryFilesTotalsVariables(
  facet: Facet,
  state: LibraryFilesUrlState,
): LibraryMediaFilesVariables {
  return {
    ...libraryFilesVariables(facet, state),
    sort: "TITLE",
    direction: "ASC",
    limit: 1,
    offset: 0,
  };
}

/** The Files page of a catalog, narrowed to one title or one of its seasons. */
export function titleFilesPath(
  viewId: string,
  titleId: string,
  season: number | null = null,
): string {
  const params = new URLSearchParams({ [PARAM.title]: titleId });
  if (season !== null) params.set(PARAM.season, String(season));
  return `/${viewId}/files?${params.toString()}`;
}

/** A season collection's number, or null for one that is not a season. */
export function seasonNumberOfCollection(
  collectionIndex: string,
): number | null {
  return wholeNumber(collectionIndex.trim());
}
