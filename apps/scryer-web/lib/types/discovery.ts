import type { TitleExternalRating } from "@/lib/utils/title-ratings";
import type { CanonicalMediaTag } from "./canonical-tags";
import type { Facet } from "./titles";

export type DiscoveryExternalId = {
  source: string;
  kind: string;
  id: string;
  key: string;
};

export type DiscoveryHomeInput = {
  includePublic?: boolean | null;
  includePersonalized?: boolean | null;
  includeUnresolved?: boolean | null;
  limitPerSection?: number | null;
  filters?: DiscoveryHomeFilters | null;
  /** Leave out the facets the user hid in their display settings. */
  applyMyHiddenFacets?: boolean | null;
};

export type DiscoveryHomeFilters = {
  contentTypes?: Facet[] | null;
  genreTagKeys?: string[] | null;
  themeTagKeys?: string[] | null;
  studioSlugs?: string[] | null;
  minimumYear?: number | null;
  maximumYear?: number | null;
  minimumRating?: number | null;
  excludeGenreTagKeys?: string[] | null;
  excludeThemeTagKeys?: string[] | null;
  ratings?: DiscoveryRatingConditionInput[] | null;
  ratingsMatch?: "ALL" | "ANY" | null;
  ratingsIncludeUnrated?: boolean | null;
  values?: DiscoveryValueConditionInput[] | null;
  texts?: DiscoveryTextConditionInput[] | null;
  numbers?: DiscoveryNumberConditionInput[] | null;
};

/** A number Discover can compare, read from the title's content ratings. */
export type DiscoveryNumberField = "MINIMUM_AGE" | "CERTIFICATION_LEVEL";

export type DiscoveryNumberConditionInput = {
  field: DiscoveryNumberField;
  operator: "AT_LEAST" | "AT_MOST" | "EXACTLY" | "BETWEEN";
  value: number;
  maximum?: number;
};

/** A stored value Discover can include or exclude titles by. */
export type DiscoveryValueField =
  "ORIGINAL_LANGUAGE" | "COUNTRY" | "AGE_RATING";
/** A stored text Discover can match. */
export type DiscoveryTextField = "TITLE" | "ORIGINAL_TITLE";

export type DiscoveryRatingConditionInput = {
  source: string;
  operator: "AT_LEAST" | "AT_MOST" | "BETWEEN";
  value: number;
  maximum?: number;
  minimumVotes?: number;
};

export type DiscoveryValueConditionInput = {
  field: DiscoveryValueField;
  include?: string[];
  exclude?: string[];
};

export type DiscoveryTextConditionInput = {
  field: DiscoveryTextField;
  operator: string;
  value: string;
};

export type CanonicalTagFilterOption = {
  key: string;
  name: string;
};

export type DiscoveryHomeFilterOptionsInput = Pick<
  DiscoveryHomeInput,
  "includePublic" | "includePersonalized" | "includeUnresolved"
> & {
  /** Facets to list options for; empty lists every discoverable facet. */
  contentTypes?: Facet[];
};

export type DiscoveryHomeFilterOptions = {
  genres: CanonicalTagFilterOption[];
  themes: CanonicalTagFilterOption[];
  studioSlugs: string[];
};

export type DiscoverySyncState = {
  lastSuccessGenerationId: string | null;
  lastPublicFeedGenerationId: string | null;
  lastContextSnapshotCompletedAt: string | null;
  lastIncrementalReloadCompletedAt: string | null;
  lastPublicFeedCompletedAt: string | null;
  nextContextSnapshotEligibleAt: string | null;
  nextIncrementalReloadEligibleAt: string | null;
  nextPublicFeedEligibleAt: string | null;
  updatedAt: string;
};

export type DiscoverySyncStatus = {
  pendingContextChangeCount: number;
  state: DiscoverySyncState;
};

export type DiscoveryFacet = {
  name: string;
  value: string;
  smgCount: number | null;
  localCount: number | null;
};

export type DiscoveryItem = {
  id: string;
  targetKey: string;
  targetKind: string;
  resolved: boolean;
  resolvedTitleId: string | null;
  displayTitle: string;
  originalTitle: string | null;
  sortTitle: string | null;
  year: number | null;
  posterUrl: string | null;
  backgroundUrl: string | null;
  overview: string | null;
  contentType: string | null;
  isAdult: boolean;
  canonicalTags?: CanonicalMediaTag[];
  rating: number | null;
  ratingSources?: string[];
  externalRatings?: TitleExternalRating[];
  externalIds?: DiscoveryExternalId[];
  statusTags: string[];
  sourceTags: string[];
  sources: string[];
  bestSource: string | null;
  relationTypes: string[];
  relationSubtypes: string[];
  sourceCount: number | null;
  edgeCount: number | null;
  relationCount: number | null;
  sourceSubjectCount: number | null;
  rankScore: number | null;
  matchedSubjectTitles: string[];
  matchedSubjectCount: number;
  tmdbCollectionId: string | null;
  tmdbCollectionName: string | null;
  ownedInInput: boolean;
  facetTerms: string[];
  contextTerms: string[];
  studioSlug: string | null;
  personIds: number[];
  /** The neighbourhood an anchor's related title falls into; only on discoveryNeighbors items. */
  groupId?: number | null;
};

/** One neighbourhood among an anchor's related titles. */
export type DiscoveryNeighborGroup = {
  id: number;
  /** Key of the genre or theme naming the group, or null when the label is the medoid's title. */
  labelKey: string | null;
  label: string;
  /** Target key of the related title that best represents the group. */
  medoid: string;
  /** How many of the returned related titles are in the group. */
  size: number;
};

/** An anchor's related titles and the neighbourhoods they fall into. */
export type DiscoveryNeighbors = {
  items: DiscoveryItem[];
  groups: DiscoveryNeighborGroup[];
};

/** A title of the library that a personalized section is named after. */
export type DiscoverySectionSeed = {
  title: string;
  facet: Facet;
};

/** What a discovery section shows. */
export const DISCOVERY_SECTION_KINDS = [
  "TRENDING_NOW",
  "POPULAR_RIGHT_NOW",
  "POPULAR_FOR_YOU",
  "POPULAR_MOVIES",
  "POPULAR_SERIES",
  "UPCOMING_MOVIES",
  "UPCOMING_SERIES",
  "UPCOMING_NEXT_SEASON",
  "HYPE_FROM_YOUR_LIBRARY",
  "UPCOMING_YOU_MAY_LIKE",
  "BECAUSE_OF_YOUR_LIBRARY",
  "COMPLETE_THE_COLLECTION",
  "POPULAR_WITH_ANIME_FANS",
  "ANIME_THIS_WEEK",
  "ANIME_SEASON_STANDOUTS",
  "MOST_ANTICIPATED_ANIME",
  "EVERGREEN_POPULAR",
  "TOP_RATED_FOR_YOU",
  "NEW_ON_STREAMING",
  "NEW_ON_PHYSICAL",
  "CURATED",
  "FROM_YOUR_WATCHLIST",
  "BECAUSE_YOU_WATCHED",
  "BECAUSE_YOU_LIKE_TAG",
  "BECAUSE_YOU_LIKE_GENRE",
  "TOP_MOVIES_THIS_WEEK",
  "TOP_SERIES_THIS_WEEK",
  "TOP_ANIME_THIS_WEEK",
  "TOP_RATED",
  "FOR_YOU",
  "BROWSE_GENRE",
  "BROWSE_THEME",
  "BROWSE_ALL",
  "BECAUSE_YOU_HAVE",
  "MOVIES_FOR_YOU",
  "SERIES_FOR_YOU",
  "ANIME_FOR_YOU",
] as const;
export type DiscoverySectionKind = (typeof DISCOVERY_SECTION_KINDS)[number];

export type DiscoverySection = {
  sectionId: string;
  /** Null for a kind the server does not know; the section still renders. */
  kind: DiscoverySectionKind | null;
  title: string;
  /** Rail-label key of a "because you like" section; null for the rest. */
  labelKey?: string | null;
  /** The title a "because you watched" section is named after. */
  seed?: DiscoverySectionSeed | null;
  surface: string;
  totalCount: number;
  items: DiscoveryItem[];
};

export type DiscoveryHomeStatus = Pick<
  DiscoverySyncStatus,
  "pendingContextChangeCount"
>;

export type DiscoveryHomePayload = {
  status: DiscoveryHomeStatus;
  heroItem: DiscoveryHomeHero | null;
  publicSections: DiscoveryHomeSection[];
  personalizedSections: DiscoveryHomeSection[];
  completeCollection: DiscoveryHomeSection | null;
  /** "Browse by" genre and theme cards, in allowlist order. */
  browseLabels: DiscoveryBrowseLabel[];
  canViewPersonalized: boolean;
};

export type DiscoveryBrowseLabelFamily = "GENRE" | "THEME";

/** One "browse by" card: an allowlisted label the viewer's pool holds. */
export type DiscoveryBrowseLabel = {
  family: DiscoveryBrowseLabelFamily;
  /** Canonical hyphenated label key; translated, with `title` as fallback. */
  labelKey: string;
  /** Section id to page with `discoveryItems.sectionId`. */
  sectionId: string;
  title: string;
  itemCount: number;
};

export type DiscoverySectionSort =
  "RELEVANCE" | "POPULARITY" | "RATING" | "RELEASE_DATE" | "TITLE";

export type DiscoveryHomeCard = {
  id: string;
  targetKey: string;
  targetKind: Facet;
  displayTitle: string;
  originalTitle: string | null;
  sortTitle: string | null;
  year: number | null;
  posterUrl: string | null;
  contentType: Facet;
  isAdult: boolean;
  ownedInInput: boolean;
  /** Why the item is recommended; null when its ranking gives no reason. */
  topReason: DiscoveryTopReason | null;
};

/** Why a discovery item is recommended (GraphQL `DiscoveryTopReasonValue`). */
export type DiscoveryTopReason =
  | "DIRECT_RELATION"
  | "AUDIENCE_OVERLAP"
  | "SAME_COLLECTION"
  | "SHARED_COLLECTION_OR_CREATORS"
  | "SIMILAR_TASTE"
  | "SHARED_GENRES_AND_TAGS"
  | "SIMILAR_STORY"
  | "POPULAR"
  | "CHARTING"
  | "NEW_RELEASE"
  | "CURATED";

export type DiscoveryHomeHero = DiscoveryHomeCard & {
  backgroundUrl: string | null;
  overview: string | null;
  rating: number | null;
  ratingSources: string[];
  externalRatings: TitleExternalRating[];
  genreTags: CanonicalMediaTag[];
  matchedSubjectCount: number;
};

/** One title the viewer said they are not interested in. */
export type DismissedDiscoveryItem = {
  targetKey: string;
  facet: Facet;
  displayTitle: string;
  year: number | null;
};

export type DiscoveryHomeSection = {
  sectionId: string;
  /** Null for a kind the server does not know; the section still renders. */
  kind: DiscoverySectionKind | null;
  title: string;
  /** Rail-label key of a "because you like" section; null for the rest. */
  labelKey?: string | null;
  /** The title a "because you watched" section is named after. */
  seed?: DiscoverySectionSeed | null;
  surface: CatalogDiscoverySurface;
  totalCount: number;
  items: DiscoveryHomeCard[];
  /** Generations a section page was composed from; only section pages ask. */
  generationIds?: string[];
};

export type DiscoveryItemsInput = {
  query?: string | null;
  targetKinds?: string[] | null;
  sources?: string[] | null;
  relationTypes?: string[] | null;
  relationSubtypes?: string[] | null;
  genres?: string[] | null;
  statusTags?: string[] | null;
  facetTerms?: string[] | null;
  includeOwned?: boolean | null;
  includeUnresolved?: boolean | null;
  includePublic?: boolean | null;
  /** Leave out the facets the user hid in their display settings. */
  applyMyHiddenFacets?: boolean | null;
  limit?: number | null;
  offset?: number | null;
  /** Page one home section in full; see `DiscoveryItemsPayload.section`. */
  sectionId?: string | null;
  /** The home's `limitPerSection` the section was opened from. */
  sectionRailLimit?: number | null;
  homeFilters?: DiscoveryHomeFilters | null;
  sort?: DiscoverySectionSort | null;
  hideRequested?: boolean | null;
};

export type DiscoveryItemsPayload = {
  items: DiscoveryItem[];
  totalCount: number;
  canViewPersonalized: boolean;
};

/** A `discoveryItems` page of one home section, as cards. */
export type DiscoverySectionPagePayload = {
  totalCount: number;
  canViewPersonalized: boolean;
  section: DiscoveryHomeSection | null;
};

export type CatalogDiscoveryInput = {
  facet: "MOVIE" | "SERIES" | "ANIME";
  libraryIds?: string[] | null;
  includeUnresolved?: boolean | null;
  limitPerGroup?: number | null;
  maxGroups?: number | null;
};

export type CatalogDiscoveryItem = Pick<
  DiscoveryItem,
  | "id"
  | "targetKey"
  | "targetKind"
  | "resolved"
  | "resolvedTitleId"
  | "displayTitle"
  | "originalTitle"
  | "sortTitle"
  | "year"
  | "posterUrl"
  | "contentType"
  | "isAdult"
  | "statusTags"
  | "sourceTags"
  | "rankScore"
  | "ownedInInput"
> &
  Partial<
    Pick<
      DiscoveryItem,
      | "backgroundUrl"
      | "bestSource"
      | "canonicalTags"
      | "facetTerms"
      | "externalRatings"
      | "externalIds"
      | "overview"
      | "rating"
      | "sources"
    >
  >;

export type CatalogDiscoveryGroupKind =
  | "PUBLIC_TOP"
  | "PUBLIC_SECTION"
  | "GENRE_AFFINITY"
  | "THEME_AFFINITY"
  | "ACCLAIMED"
  | "COMPLETE_COLLECTION"
  | "FALLBACK";

export type CatalogDiscoverySurface = "PUBLIC" | "PERSONALIZED";

export type CatalogDiscoveryGroup = {
  id: string;
  kind: CatalogDiscoveryGroupKind;
  surface: CatalogDiscoverySurface;
  labelValue: string | null;
  labelKey?: string | null;
  totalCount: number;
  items: CatalogDiscoveryItem[];
};

export type CatalogDiscoveryPayload = {
  canViewPersonalized: boolean;
  groups: CatalogDiscoveryGroup[];
};
