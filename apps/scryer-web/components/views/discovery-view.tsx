import * as React from "react";
import { PANEL_ICON_TILE_CLASS } from "@/lib/utils/panel-styles";
import type { CSSProperties } from "react";
import type { LucideIcon } from "lucide-react";
import { Link, useLocation, useNavigate, useSearchParams } from "react-router";
import { useClient } from "urql";
import {
  ArrowLeft,
  Building2,
  CalendarDays,
  Check,
  ChevronRight,
  Disc3,
  Eye,
  Film,
  Heart,
  MonitorPlay,
  PanelRightClose,
  Plus,
  Send,
  SlidersHorizontal,
  Sparkles,
  Tag,
  ThumbsDown,
  X,
} from "lucide-react";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import { useInstanceFeatures } from "@/lib/context/instance-features-context";
import { useRequester } from "@/lib/context/requester-context";
import { HorizontalRail } from "@/components/common/horizontal-scroll-fade";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { ActionTooltip } from "@/components/ui/tooltip";
import {
  ITEM_MENU_HOLD_CLASS,
  ItemMenuButton,
  useItemMenu,
  useItemMenuGesture,
  type ItemMenuEntry,
  type ItemMenuRequest,
} from "@/components/ui/item-menu";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import {
  OWN_REQUEST_BADGE_CARD_CLASS,
  OwnRequestBadge,
} from "@/components/common/own-request-badge";
import { TitleCard } from "@/components/title-card";
import { TitleRatingsStrip } from "@/components/views/title-ratings-strip";
import { facetById } from "@/lib/facets/registry";
import { facetBadgeClass } from "@/lib/facets/style";
import {
  discoveryItemDisplayTitle,
  discoveryTopReasonKey,
  usefulDiscoveryTitle,
} from "@/lib/utils/discovery-display";
import {
  discoveryItemFacet,
  normalizedDiscoveryItemFacet,
} from "@/lib/utils/discovery-actions";
import { useDiscoveryItemFacet, useFacets } from "@/lib/facets/use-facets";
import type { HiddenFacets } from "@/lib/facets/visibility";
import {
  ANIME_EXCLUDING_PUBLIC_SECTION_TYPES,
  ANIME_ONLY_PUBLIC_SECTION_TYPES,
  FROM_YOUR_WATCHLIST_SECTION_TYPE,
  HERO_RAIL_PREFERRED_SECTION_TYPE,
  NEW_ON_PHYSICAL_SECTION_TYPE,
  NEW_ON_STREAMING_SECTION_TYPE,
  discoveryBrowseLabelTitle,
  discoveryRailLabelTitle,
  discoverySectionIsBrowse,
  discoverySectionIsUpcoming,
  discoveryWatchedRailTitle,
  orderDiscoveryHomeSectionsDetailed,
  sectionIsPublicPromotion,
  sectionsWithShownSeeds,
} from "@/lib/utils/discovery-sections";
import {
  discoverySectionKeepsHiddenTitles,
  discoveryTitleIsHidden,
  nextFeaturedCard,
  sectionsWithoutHiddenTitles,
} from "@/lib/utils/discovery-dismissals";
import {
  selectBackdropVariantUrl,
  selectPosterVariantUrl,
} from "@/lib/utils/poster-images";
import { RangeSlider } from "@/components/ui/range-slider";
import { cn } from "@/lib/utils";
import { IncludeExcludeField } from "@/components/common/filter-builder";
import { DiscoveryConditionSections } from "@/components/views/discovery-condition-sections";
import {
  CatalogSavedFiltersBar,
  type CatalogSavedFiltersBinding,
} from "@/components/views/media-content/catalog-saved-filters-bar";
import { useDiscoverySavedFilters } from "@/lib/hooks/use-discovery-saved-filters";
import {
  discoveryHomeFiltersFromState,
  emptyDiscoveryFilterState,
  type DiscoveryFilterState,
} from "@/lib/utils/discovery-filter-state";
import { buildDiscoverySectionPath } from "@/lib/utils/routing";
import type {
  CatalogDiscoveryItem,
  DiscoveryBrowseLabel,
  DiscoveryBrowseLabelFamily,
  DiscoveryHomePayload,
  DiscoveryHomeCard,
  DiscoveryHomeFilterOptions,
  DiscoveryHomeFilterOptionsInput,
  DiscoveryHomeFilters,
  DiscoveryHomeHero,
  DiscoveryHomeSection,
  DiscoverySectionKind,
  DiscoveryHomeStatus,
  DiscoverySectionSort,
  Facet,
} from "@/lib/types";
import { LoadingMark } from "@/components/common/loading-mark";
import { DiscoveryTitlePanel } from "@/components/views/discovery-title-panel";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import { discoveryPanelSubjectQuery } from "@/lib/graphql/queries";
import {
  DISCOVERY_PANEL_PARAM,
  discoveryLookUpFacet,
} from "@/lib/utils/discovery-target-keys";
import {
  nextPanelLocationState,
  openedRequestState,
  requestsStepsBack,
} from "@/lib/utils/own-request-state";

/** One section opened as a full grid, paged by the container. */
export type DiscoverySectionGridModel = {
  sectionId: string;
  /** The section's identity from its latest page; null before the first. */
  section: DiscoveryHomeSection | null;
  items: DiscoveryHomeCard[];
  /** Section total under the current query; null before the first page. */
  totalCount: number | null;
  loadingPage: boolean;
  exhausted: boolean;
  /** The last page request failed; paging waits for "load more". */
  pageFailed: boolean;
  sort: DiscoverySectionSort;
  hideOwned: boolean;
  hideRequested: boolean;
  onSortChange: (sort: DiscoverySectionSort) => void;
  onHideOwnedChange: (hideOwned: boolean) => void;
  onHideRequestedChange: (hideRequested: boolean) => void;
  onLoadMore: () => void;
};

type DiscoveryViewProps = {
  home: DiscoveryHomePayload | null;
  /** Set when a section is open as a grid; the home rails are not shown. */
  sectionGrid?: DiscoverySectionGridModel | null;
  loading: boolean;
  error: string | null;
  manageableFacets: Facet[];
  requestableFacets: Facet[];
  /** False until the two facet lists above have loaded for this sign-in. */
  facetsLoaded: boolean;
  /** True when the facet lists could not be loaded for this sign-in. */
  facetsFailed: boolean;
  filterOptions: DiscoveryHomeFilterOptions;
  /** The scope filter options are listed in; value lists follow it. */
  filterOptionsInput: DiscoveryHomeFilterOptionsInput;
  onFiltersChange: (filters: DiscoveryHomeFilters) => void;
  /**
   * Called once the opening saved-filter restore is decided, with the
   * filters to load when they differ from the last ones published (null
   * when they do not). Discover holds its first load until then.
   */
  onFiltersSettled: (filters: DiscoveryHomeFilters | null) => void;
  onRefresh: () => void;
  onAction: (item: DiscoveryHomeCard) => void;
  /** Lower-case target keys of the titles dismissed on this page. */
  hiddenKeys: ReadonlySet<string>;
  onDismissItem: (item: DiscoveryHomeCard) => void;
  onShowHidden: () => void;
  hideWatched: boolean;
  hideWatchedDisabled: boolean;
  onHideWatchedChange: (hideWatched: boolean) => void;
  /** What the featured panel shows of a card that takes it over. */
  onLoadFeatured: (item: DiscoveryHomeCard) => Promise<FeaturedDetail | null>;
};

/** What the featured panel shows beyond a card. */
export type FeaturedDetail = Omit<DiscoveryHomeHero, keyof DiscoveryHomeCard>;

const NO_FEATURED_DETAIL: FeaturedDetail = {
  backgroundUrl: null,
  overview: null,
  rating: null,
  ratingSources: [],
  externalRatings: [],
  genreTags: [],
  matchedSubjectCount: 0,
};

type DiscoveryContentType = Facet;

const DEFAULT_MINIMUM_YEAR = 1900;

/** The finer conditions the builder edits, beside the panel's own fields. */
type DiscoveryConditionState = Pick<
  DiscoveryFilterState,
  | "ratings"
  | "ratingsMatch"
  | "ratingsIncludeUnrated"
  | "values"
  | "texts"
  | "numbers"
>;

function emptyDiscoveryConditions(): DiscoveryConditionState {
  const {
    ratings,
    ratingsMatch,
    ratingsIncludeUnrated,
    values,
    texts,
    numbers,
  } = emptyDiscoveryFilterState();
  return {
    ratings,
    ratingsMatch,
    ratingsIncludeUnrated,
    values,
    texts,
    numbers,
  };
}

function emptyDiscoveryHomeFilters(): DiscoveryHomeFilters {
  return {
    contentTypes: [],
    genreTagKeys: [],
    themeTagKeys: [],
    studioSlugs: [],
  };
}

function discoveryHomeFiltersSignature(filters: DiscoveryHomeFilters) {
  return JSON.stringify(filters);
}

function discoveryFacetIcon(
  facet: DiscoveryContentType | null | undefined,
): LucideIcon | null {
  return facet ? (facetById(facet)?.icon ?? null) : null;
}

function defaultMaximumDiscoveryYear() {
  return new Date().getFullYear() + 3;
}

function itemStableKey(item: DiscoveryHomeCard) {
  return `${item.targetKind}:${item.targetKey}`;
}

/** The menu is a title's; the space around the cards keeps the browser's. */
const DISCOVERY_MENU_ITEMS = { items: "[data-discovery-item-key]" };

/**
 * Opens a card in the title panel. Cards read it from here so that every rail
 * and grid opens the same panel; outside the view a card has nothing to open.
 */
const DiscoveryOpenItemContext = React.createContext<
  ((item: DiscoveryHomeCard) => void) | null
>(null);

/** A related title as a card, or null when its kind is one no facet names. */
function relatedItemCard(item: CatalogDiscoveryItem): DiscoveryHomeCard | null {
  const targetKind = normalizedDiscoveryItemFacet(item.targetKind);
  const contentType =
    normalizedDiscoveryItemFacet(item.contentType) ?? targetKind;
  if (!targetKind || !contentType) return null;
  return {
    id: item.id,
    targetKey: item.targetKey,
    targetKind,
    displayTitle: item.displayTitle,
    originalTitle: item.originalTitle,
    sortTitle: item.sortTitle,
    year: item.year,
    posterUrl: item.posterUrl,
    contentType,
    isAdult: item.isAdult,
    // A related title in a library the viewer can read carries its title id.
    ownedInInput: item.ownedInInput || Boolean(item.resolvedTitleId),
    topReason: null,
  };
}

/** What a title's card, or the featured title, offers through its buttons. */
function discoveryItemMenuContents({
  t,
  item,
  canManageTitle,
  canRequestMedia,
  onAction,
  onDismiss,
}: {
  t: ReturnType<typeof useTranslate>;
  item: DiscoveryHomeCard;
  canManageTitle: boolean;
  canRequestMedia: boolean;
  onAction: (item: DiscoveryHomeCard) => void;
  onDismiss?: (item: DiscoveryHomeCard) => void;
}): Pick<ItemMenuRequest, "heading" | "entries"> {
  const entries: ItemMenuEntry[] = [];
  if (!item.ownedInInput && (canManageTitle || canRequestMedia)) {
    entries.push({
      kind: "action",
      id: canManageTitle ? "add" : "request",
      label: t(canManageTitle ? "discovery.add" : "discovery.request"),
      icon: canManageTitle ? Plus : Send,
      onSelect: () => onAction(item),
    });
  }
  if (onDismiss) {
    entries.push({
      kind: "action",
      id: "not-interested",
      label: t("discovery.notInterested"),
      icon: ThumbsDown,
      onSelect: () => onDismiss(item),
    });
  }
  return { heading: discoveryItemDisplayTitle(item), entries };
}

function itemIdentityKey(item: DiscoveryHomeCard) {
  return `${item.targetKind}:${item.targetKey}`;
}

// The label follows the resolved facet, so an anime film reads MOVIE while
// Anime is hidden. Items with no facet fall back to their own kind.
function itemTypeLabel(
  item: DiscoveryHomeCard,
  facet: DiscoveryContentType | null | undefined,
) {
  const raw = facet ?? (item.contentType || item.targetKind);
  return raw.replace(/[_-]+/g, " ").trim().toUpperCase();
}

function itemCalendarBadgeLabel(item: DiscoveryHomeCard) {
  return item.year ? String(item.year) : null;
}

function hashHue(value: string) {
  let hash = 0;
  for (let index = 0; index < value.length; index += 1) {
    hash = (hash * 31 + value.charCodeAt(index)) % 360;
  }
  return hash;
}

function posterFallbackStyle(item: DiscoveryHomeCard): CSSProperties {
  const hue = hashHue(item.targetKey || item.displayTitle);
  return {
    background: `radial-gradient(135% 100% at 50% 6%, hsl(${hue} 46% 33%) 0%, hsl(${(hue + 328) % 360} 52% 18%) 44%, #06080f 100%)`,
  };
}

function heroBackdropUrl(item: DiscoveryHomeHero | null): string | null {
  return selectBackdropVariantUrl(item?.backgroundUrl ?? null, "w1280") ?? null;
}

function itemMatchScore(item: DiscoveryHomeHero) {
  return item.matchedSubjectCount && item.matchedSubjectCount > 0
    ? String(item.matchedSubjectCount)
    : null;
}

// SMG's feed does not keep anime out of the general rails, so the dashboard
// narrows them (ANIME_ONLY_PUBLIC_SECTION_TYPES / ANIME_EXCLUDING_...). Section
// identity is deliberately left intact - the display name is owned by
// SECTION_DISPLAY_NAME_KEYS, so there is no need to rewrite the kind here.

function normalizedPublicHomeSections(
  home: DiscoveryHomePayload | null,
  hidden: HiddenFacets,
) {
  const publicSections = home?.publicSections ?? [];
  return publicSections.flatMap((section) => {
    const keepsOnlyAnime = ANIME_ONLY_PUBLIC_SECTION_TYPES.has(section.kind);
    if (
      !keepsOnlyAnime &&
      !ANIME_EXCLUDING_PUBLIC_SECTION_TYPES.has(section.kind)
    ) {
      return [section];
    }
    const items = section.items.filter((item) =>
      keepsOnlyAnime
        ? discoveryItemFacet(item, hidden) === "ANIME"
        : discoveryItemFacet(item, hidden) !== "ANIME",
    );
    return items.length > 0
      ? [{ ...section, totalCount: items.length, items }]
      : [];
  });
}

// Section kind -> i18n key. Preferred over SMG's raw section.title so product can
// re-word a rail purely in locale files. Unmapped types fall back to the raw title.
// This is also how provider names are kept off the dashboard: EVERGREEN_POPULAR
// arrives from SMG titled "Netflix Most Watched", and Scryer is an unbiased entry
// point, so the rail is renamed rather than pitched.
const SECTION_DISPLAY_NAME_KEYS: Partial<Record<DiscoverySectionKind, string>> =
  {
    [NEW_ON_STREAMING_SECTION_TYPE]: "discovery.section.newOnStreaming",
    [NEW_ON_PHYSICAL_SECTION_TYPE]: "discovery.section.newOnPhysical",
    EVERGREEN_POPULAR: "discovery.section.streamingFavorites",
    // Merged into a single rail; the surviving half carries the same name whichever
    // one the gateway sent.
    POPULAR_RIGHT_NOW: "discovery.section.rightNow",
    TRENDING_NOW: "discovery.section.rightNow",
    BROWSE_ALL: "nav.discovery",
    FOR_YOU: "discovery.section.fromYourTaste",
    [FROM_YOUR_WATCHLIST_SECTION_TYPE]: "discovery.section.fromYourWatchlist",
    COMPLETE_THE_COLLECTION: "discovery.section.almostComplete",
    // Sourced from MAL/AniList, so the generic SMG title lies about the content.
    UPCOMING_NEXT_SEASON: "discovery.section.nextAnimeSeason",
    // Absorbs the next-season rail when both arrive.
    MOST_ANTICIPATED_ANIME: "discovery.section.mostAnticipatedAnime",
    // ANIME_THIS_WEEK is the *weekly* rail (animecorner weekly / MAL top airing)
    // and absorbs the anime-fan-poll rail; ANIME_SEASON_STANDOUTS is the seasonal
    // one. Naming them the other way round mislabels both.
    ANIME_THIS_WEEK: "discovery.section.popularInAnime",
    POPULAR_WITH_ANIME_FANS: "discovery.section.popularInAnime",
    ANIME_SEASON_STANDOUTS: "discovery.section.thisSeasonInAnime",
    UPCOMING_MOVIES: "discovery.section.comingSoonMovies",
    UPCOMING_SERIES: "discovery.section.comingSoonSeries",
    TOP_RATED_FOR_YOU: "discovery.section.topRatedForYou",
    // Emitted by Scryer's own composer with a hardcoded English title.
    TOP_RATED: "discovery.section.topRated",
  };

const SECTION_ICONS: Partial<Record<DiscoverySectionKind, LucideIcon>> = {
  [NEW_ON_STREAMING_SECTION_TYPE]: MonitorPlay,
  [NEW_ON_PHYSICAL_SECTION_TYPE]: Disc3,
};

function sectionDisplayTitle(
  section: DiscoveryHomeSection,
  t: ReturnType<typeof useTranslate>,
) {
  // A browse section names its label with the bare noun its card showed.
  if (discoverySectionIsBrowse(section)) {
    return (
      discoveryBrowseLabelTitle(section.labelKey, t) ||
      section.title ||
      t("discovery.section.recommended")
    );
  }
  // A "because you like" rail names its label by key; a key this client does
  // not know yet falls back to the server's English title.
  if (section.labelKey) {
    return (
      discoveryRailLabelTitle(section.labelKey, t) ||
      section.title ||
      t("discovery.section.recommended")
    );
  }
  // A "because you watched" rail is named after one title of the library.
  const watchedTitle = discoveryWatchedRailTitle(section, t);
  if (watchedTitle) {
    return watchedTitle;
  }
  const key = section.kind && SECTION_DISPLAY_NAME_KEYS[section.kind];
  if (key) {
    const label = t(key);
    if (label && label !== key) {
      return label;
    }
  }
  // A rail with no mapping and no gateway title still needs a truthful heading.
  return section.title || t("discovery.section.recommended");
}

function sectionIcon(section: DiscoveryHomeSection): LucideIcon | null {
  return (section.kind && SECTION_ICONS[section.kind]) ?? null;
}

function sectionIsCompleteCollection(section: DiscoveryHomeSection) {
  return (
    section.kind === "COMPLETE_THE_COLLECTION" ||
    section.sectionId === "complete_the_collection"
  );
}

function orderedHomeSections(
  home: DiscoveryHomePayload | null,
  hidden: HiddenFacets,
) {
  if (!home) {
    return { sections: [], heroVisibilitySections: [] };
  }
  // Detailed variant: the hero's side rail is chosen from the post-dedupe
  // PRE-floor list, so it can still be one the thin-rail floor hides.
  return orderDiscoveryHomeSectionsDetailed<DiscoveryHomeSection>({
    publicSections: normalizedPublicHomeSections(home, hidden),
    personalizedSections: sectionsWithShownSeeds(
      home.personalizedSections,
      hidden,
    ),
    completeCollection: home.completeCollection,
  });
}

function uniqueDiscoveryItems(items: DiscoveryHomeCard[]) {
  const seen = new Set<string>();
  return items.filter((item) => {
    const key = itemIdentityKey(item);
    if (seen.has(key)) {
      return false;
    }
    seen.add(key);
    return true;
  });
}

function sectionWithoutItem(
  section: DiscoveryHomeSection | null,
  item: DiscoveryHomeCard | null,
) {
  if (!section || !item) {
    return section;
  }
  const itemKey = itemIdentityKey(item);
  const items = section.items.filter(
    (candidate) => itemIdentityKey(candidate) !== itemKey,
  );
  return items.length > 0 ? { ...section, items } : null;
}

function discoveryItemDisplayGenreLabels(item: DiscoveryHomeHero): string[] {
  return [
    ...new Set(item.genreTags.map((tag) => tag.name.trim()).filter(Boolean)),
  ];
}

function discoveryItemHasUsefulTitle(item: DiscoveryHomeCard) {
  return Boolean(
    usefulDiscoveryTitle(item.displayTitle) ||
    usefulDiscoveryTitle(item.sortTitle) ||
    usefulDiscoveryTitle(item.originalTitle),
  );
}

function findHeroRailSection(sections: DiscoveryHomeSection[]) {
  // Never fold a public-promotion rail into the hero column — those stay as full
  // rails in their own tier.
  const eligible = sections.filter(
    (section) => !sectionIsPublicPromotion(section),
  );
  // Preference is by section *type*, not by sniffing the gateway's raw title: a
  // text match on "trend" would silently hijack the hero for any future rail that
  // happens to be titled "Trending in ...".
  return (
    eligible.find(
      (section) => section.kind === HERO_RAIL_PREFERRED_SECTION_TYPE,
    ) ??
    eligible[0] ??
    null
  );
}

function DiscoveryRailCard({
  item,
  size = "md",
  variant = "default",
  fillHeight = false,
  canManageTitle,
  canRequestMedia: mayRequestMedia,
  onAction,
  onDismiss,
  dismissLabel,
  onOpenItemMenu,
}: {
  item: DiscoveryHomeCard;
  size?: "sm" | "md";
  variant?: "default" | "upcoming";
  fillHeight?: boolean;
  canManageTitle: boolean;
  canRequestMedia: boolean;
  onAction: (item: DiscoveryHomeCard) => void;
  onDismiss?: (item: DiscoveryHomeCard) => void;
  dismissLabel?: string;
  onOpenItemMenu?: (request: ItemMenuRequest) => void;
}) {
  const t = useTranslate();
  const compactSize = size === "sm";
  const upcoming = variant === "upcoming" && !compactSize;
  const owned = item.ownedInInput;
  const addable = !owned && canManageTitle;
  const itemFacet = useDiscoveryItemFacet();
  const facet = itemFacet(item);
  const navigate = useNavigate();
  const { state: ownState, canRequest: canRequestMedia } =
    useRequester().discoveryTitle(item, facet, mayRequestMedia);
  const requestable = !owned && !canManageTitle && canRequestMedia;
  // Nothing left to ask for: the card leads to the request instead.
  const requested =
    (ownState === "PENDING" || ownState === "APPROVED") && !requestable;
  const openItem = React.useContext(DiscoveryOpenItemContext);
  const handleOpen = React.useMemo(
    () => (openItem ? () => openItem(item) : undefined),
    [openItem, item],
  );
  const subtitle = upcoming ? itemCalendarBadgeLabel(item) : item.year;
  const topReasonKey = discoveryTopReasonKey(item.topReason);
  const handleAction = React.useCallback(
    () => onAction(item),
    [onAction, item],
  );
  const handleDismiss = React.useMemo(
    () => (onDismiss ? () => onDismiss(item) : undefined),
    [onDismiss, item],
  );
  const hasMenu =
    onOpenItemMenu !== undefined &&
    (addable || requestable || onDismiss !== undefined);
  return (
    <div
      data-discovery-item-key={hasMenu ? itemStableKey(item) : undefined}
      className={cn(
        "relative flex-none",
        hasMenu && ITEM_MENU_HOLD_CLASS,
        fillHeight
          ? "w-[152px] featured-beside:aspect-[2/3] featured-beside:h-full featured-beside:w-auto"
          : compactSize
            ? "w-[120px]"
            : "w-[152px]",
      )}
    >
      <TitleCard
        title={discoveryItemDisplayTitle(item)}
        year={subtitle}
        caption={topReasonKey ? t(topReasonKey) : null}
        facet={facet}
        facetLabel={itemTypeLabel(item, facet)}
        posterUrl={selectPosterVariantUrl(item.posterUrl, "w250")}
        isAdult={item.isAdult}
        addable={addable}
        requestable={requestable}
        requested={requested}
        compact={!fillHeight}
        onDismiss={handleDismiss}
        dismissLabel={dismissLabel}
        onAdd={addable ? handleAction : undefined}
        onRequest={requestable ? handleAction : undefined}
        onOpen={requested ? () => void navigate("/requests") : handleOpen}
        openOnClick
        menuControl={
          hasMenu ? (
            <ItemMenuButton
              menu={{ open: onOpenItemMenu }}
              label={t("title.menuActionsFor", {
                name: discoveryItemDisplayTitle(item),
              })}
              request={() =>
                discoveryItemMenuContents({
                  t,
                  item,
                  canManageTitle,
                  canRequestMedia,
                  onAction,
                  onDismiss,
                })
              }
              className="h-7 w-7 bg-[var(--scry-bg)] no-hover:h-9 no-hover:w-9"
            />
          ) : null
        }
      />
      {ownState ? (
        <OwnRequestBadge
          state={ownState}
          className={OWN_REQUEST_BADGE_CARD_CLASS}
        />
      ) : null}
    </div>
  );
}

function DiscoverySectionRail({
  section,
  manageableFacets,
  requestableFacets,
  onAction,
  onDismissItem,
  onOpenItemMenu,
  compact = false,
  fillHeight = false,
  variant = "default",
}: {
  section: DiscoveryHomeSection;
  manageableFacets: ReadonlySet<Facet>;
  requestableFacets: ReadonlySet<Facet>;
  onAction: (item: DiscoveryHomeCard) => void;
  onDismissItem?: (item: DiscoveryHomeCard) => void;
  onOpenItemMenu?: (request: ItemMenuRequest) => void;
  compact?: boolean;
  fillHeight?: boolean;
  variant?: "default" | "upcoming";
}) {
  const itemFacet = useDiscoveryItemFacet();
  const t = useTranslate();
  const items = React.useMemo(
    () => uniqueDiscoveryItems(section.items),
    [section.items],
  );
  const HeaderIcon = sectionIcon(section);
  const heading = sectionDisplayTitle(section, t);
  const dismissLabel = t("discovery.notInterested");

  return (
    <section
      className={cn(
        "mb-7",
        fillHeight &&
          "featured-beside:flex featured-beside:h-full featured-beside:min-h-0 featured-beside:flex-col",
      )}
    >
      <div className="mb-3.5 flex items-center justify-between gap-3">
        <h3 className="m-0 min-w-0 font-[family-name:var(--font-space-grotesk)] text-lg font-semibold text-[var(--scry-ink2)]">
          <Link
            to={buildDiscoverySectionPath(section.sectionId)}
            className="inline-flex items-center gap-2 rounded-[6px] text-inherit no-underline hover:text-[var(--scry-accent-text)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--scry-accent)]"
          >
            {HeaderIcon ? (
              <HeaderIcon
                className="h-4 w-4 text-[var(--scry-accent-text)]"
                aria-hidden="true"
              />
            ) : null}
            {heading}
          </Link>
        </h3>
        <Link
          to={buildDiscoverySectionPath(section.sectionId)}
          aria-label={t("discovery.section.seeAllLabel", { section: heading })}
          className="inline-flex shrink-0 items-center gap-1 rounded-[6px] text-[12.5px] font-semibold text-[var(--scry-accent-text)] no-underline hover:underline focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--scry-accent)]"
        >
          {t("discovery.section.seeAll")}
          <ChevronRight className="h-3.5 w-3.5" aria-hidden="true" />
        </Link>
      </div>
      <HorizontalRail
        className={cn(
          "flex gap-3.5 overflow-x-auto pb-1.5 [scrollbar-width:none] [&::-webkit-scrollbar]:hidden",
          fillHeight && "featured-beside:h-full",
        )}
        containerClassName={cn(
          fillHeight && "featured-beside:min-h-0 featured-beside:flex-1",
        )}
        fadeClassName="to-[var(--scry-bg)]"
        scrollControlLabel={t("discovery.railScroll.right", { heading })}
        scrollBackControlLabel={t("discovery.railScroll.left", { heading })}
      >
        {items.map((item) => {
          const facet = itemFacet(item);
          return (
            <DiscoveryRailCard
              key={itemStableKey(item)}
              item={item}
              size={compact ? "sm" : "md"}
              variant={variant}
              fillHeight={fillHeight}
              canManageTitle={facet !== null && manageableFacets.has(facet)}
              canRequestMedia={facet !== null && requestableFacets.has(facet)}
              onAction={onAction}
              onDismiss={onDismissItem}
              dismissLabel={dismissLabel}
              onOpenItemMenu={onOpenItemMenu}
            />
          );
        })}
      </HorizontalRail>
    </section>
  );
}

const BROWSE_RAIL_HEADING_KEYS: Record<DiscoveryBrowseLabelFamily, string> = {
  GENRE: "discovery.browseBy.genreHeading",
  THEME: "discovery.browseBy.themeHeading",
};

function DiscoveryBrowseRail({
  family,
  labels,
}: {
  family: DiscoveryBrowseLabelFamily;
  labels: DiscoveryBrowseLabel[];
}) {
  const t = useTranslate();
  if (labels.length === 0) {
    return null;
  }
  const heading = t(BROWSE_RAIL_HEADING_KEYS[family]);
  return (
    <section className="mb-7" data-discovery-browse-rail={family}>
      <div className="mb-3.5 flex items-center justify-between gap-3">
        <h3 className="m-0 inline-flex items-center gap-2 font-[family-name:var(--font-space-grotesk)] text-lg font-semibold text-[var(--scry-ink2)]">
          <Tag
            className="h-4 w-4 text-[var(--scry-accent-text)]"
            aria-hidden="true"
          />
          {heading}
        </h3>
      </div>
      <HorizontalRail
        className="flex gap-3 overflow-x-auto pb-1.5 [scrollbar-width:none] [&::-webkit-scrollbar]:hidden"
        fadeClassName="to-[var(--scry-bg)]"
        scrollControlLabel={t("discovery.railScroll.right", {
          heading,
        })}
        scrollBackControlLabel={t("discovery.railScroll.left", {
          heading,
        })}
      >
        {labels.map((label) => {
          const title =
            discoveryBrowseLabelTitle(label.labelKey, t) || label.title;
          return (
            <Link
              key={label.sectionId}
              to={buildDiscoverySectionPath(label.sectionId)}
              className="flex h-[84px] w-[168px] flex-none flex-col justify-between rounded-[14px] border border-[var(--scry-border2)] bg-[var(--scry-surf)] px-4 py-3 text-[var(--scry-ink2)] no-underline transition hover:border-[rgba(var(--scry-accent-rgb),0.55)] hover:bg-[var(--scry-hover)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--scry-accent)]"
            >
              <span className="line-clamp-2 font-[family-name:var(--font-space-grotesk)] text-[15px] font-semibold leading-tight">
                {title}
              </span>
              <span className="text-[11.5px] text-[var(--scry-muted3)]">
                {t("discovery.browseBy.titleCount", {
                  count: label.itemCount,
                })}
              </span>
            </Link>
          );
        })}
      </HorizontalRail>
    </section>
  );
}

const DISCOVERY_SECTION_SORTS: Array<{
  value: DiscoverySectionSort;
  labelKey: string;
}> = [
  { value: "RELEVANCE", labelKey: "discovery.section.sort.relevance" },
  { value: "POPULARITY", labelKey: "discovery.section.sort.popularity" },
  { value: "RATING", labelKey: "discovery.section.sort.rating" },
  { value: "RELEASE_DATE", labelKey: "discovery.section.sort.releaseDate" },
  { value: "TITLE", labelKey: "discovery.section.sort.title" },
];

function DiscoverySectionGrid({
  grid,
  items,
  manageableFacets,
  requestableFacets,
  onAction,
  onDismissItem,
  onOpenItemMenu,
  onBack,
}: {
  grid: DiscoverySectionGridModel;
  /** The grid's titles after the local facet and "not interested" filters. */
  items: DiscoveryHomeCard[];
  manageableFacets: ReadonlySet<Facet>;
  requestableFacets: ReadonlySet<Facet>;
  onAction: (item: DiscoveryHomeCard) => void;
  onDismissItem: (item: DiscoveryHomeCard) => void;
  onOpenItemMenu?: (request: ItemMenuRequest) => void;
  onBack: () => void;
}) {
  const t = useTranslate();
  const itemFacet = useDiscoveryItemFacet();
  const heading = grid.section
    ? sectionDisplayTitle(grid.section, t)
    : t("discovery.section.recommended");
  const HeaderIcon = grid.section ? sectionIcon(grid.section) : null;
  const dismissLabel = t("discovery.notInterested");
  const sentinelRef = React.useRef<HTMLDivElement | null>(null);
  const { exhausted, loadingPage, onLoadMore, pageFailed } = grid;
  const canLoadMore = !exhausted && !loadingPage && !pageFailed;

  React.useEffect(() => {
    const sentinel = sentinelRef.current;
    if (
      !sentinel ||
      !canLoadMore ||
      typeof IntersectionObserver === "undefined"
    ) {
      return undefined;
    }
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((entry) => entry.isIntersecting)) {
          onLoadMore();
        }
      },
      { rootMargin: "600px 0px" },
    );
    observer.observe(sentinel);
    return () => observer.disconnect();
  }, [canLoadMore, onLoadMore]);

  return (
    <section id="discovery-section-grid" data-ui="discovery-section-grid">
      <Link
        to="/discovery"
        onClick={onBack}
        className="mb-3 inline-flex items-center gap-1.5 rounded-[6px] text-[12.5px] font-semibold text-[var(--scry-muted3)] no-underline hover:text-[var(--scry-accent-text)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--scry-accent)]"
      >
        <ArrowLeft className="h-3.5 w-3.5" aria-hidden="true" />
        {t("discovery.section.backToDiscovery")}
      </Link>
      <div className="mb-5 flex flex-wrap items-end justify-between gap-4">
        <div className="min-w-0">
          <h2 className="m-0 inline-flex items-center gap-2 font-[family-name:var(--font-space-grotesk)] text-2xl font-semibold text-[var(--scry-ink2)]">
            {HeaderIcon ? (
              <HeaderIcon
                className="h-5 w-5 text-[var(--scry-accent-text)]"
                aria-hidden="true"
              />
            ) : null}
            {heading}
          </h2>
          {/* The server's section total. A title a later page repeats is
              shown once, so the grid can end a little short of it. */}
          {grid.totalCount !== null ? (
            <p
              className="mt-1 text-[12.5px] text-[var(--scry-muted3)]"
              data-discovery-section-total={grid.totalCount}
            >
              {t("discovery.section.titleCount", { count: grid.totalCount })}
            </p>
          ) : null}
        </div>
        <div className="flex flex-wrap items-center gap-4">
          <label className="inline-flex items-center gap-2 text-[12.5px] font-medium text-[var(--scry-ink2)]">
            <Checkbox
              checked={grid.hideOwned}
              onCheckedChange={(checked) =>
                grid.onHideOwnedChange(checked === true)
              }
            />
            {t("discovery.section.hideOwned")}
          </label>
          <label className="inline-flex items-center gap-2 text-[12.5px] font-medium text-[var(--scry-ink2)]">
            <Checkbox
              checked={grid.hideRequested}
              onCheckedChange={(checked) =>
                grid.onHideRequestedChange(checked === true)
              }
            />
            {t("discovery.section.hideRequested")}
          </label>
          <Select
            value={grid.sort}
            onValueChange={(value) =>
              grid.onSortChange(value as DiscoverySectionSort)
            }
          >
            <SelectTrigger
              aria-label={t("discovery.section.sortLabel")}
              className="h-9 w-[160px] rounded-[10px] border-[var(--scry-border2)] bg-[var(--scry-inset)] text-[12.5px] text-[var(--scry-body)] shadow-none"
            >
              <SelectValue placeholder={t("discovery.section.sortLabel")} />
            </SelectTrigger>
            <SelectContent>
              {DISCOVERY_SECTION_SORTS.map((sort) => (
                <SelectItem key={sort.value} value={sort.value}>
                  {t(sort.labelKey)}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </div>
      </div>
      {items.length > 0 ? (
        <div className="grid grid-cols-[repeat(auto-fill,152px)] justify-between gap-x-3.5 gap-y-5 max-sm:justify-around">
          {items.map((item) => {
            const facet = itemFacet(item);
            return (
              <DiscoveryRailCard
                key={itemStableKey(item)}
                item={item}
                canManageTitle={facet !== null && manageableFacets.has(facet)}
                canRequestMedia={facet !== null && requestableFacets.has(facet)}
                onAction={onAction}
                onDismiss={onDismissItem}
                dismissLabel={dismissLabel}
                onOpenItemMenu={onOpenItemMenu}
              />
            );
          })}
        </div>
      ) : !loadingPage && exhausted ? (
        <div className="rounded-[14px] border border-[var(--scry-border)] bg-[var(--scry-surf)] px-5 py-8 text-center text-sm text-[var(--scry-muted3)]">
          {t("discovery.section.empty")}
        </div>
      ) : null}
      <div ref={sentinelRef} aria-hidden="true" className="h-px" />
      {loadingPage ? (
        <div className="flex justify-center py-6">
          <LoadingMark className="h-6 w-6 text-[var(--scry-accent)]" />
        </div>
      ) : !exhausted ? (
        <div className="flex justify-center py-6">
          <Button type="button" variant="outline" onClick={onLoadMore}>
            {t("discovery.section.loadMore")}
          </Button>
        </div>
      ) : null}
    </section>
  );
}

function DiscoveryHero({
  item,
  canManageTitle,
  canRequestMedia,
  onAction,
  onDismiss,
}: {
  item: DiscoveryHomeHero;
  canManageTitle: boolean;
  canRequestMedia: boolean;
  onAction: (item: DiscoveryHomeCard) => void;
  onDismiss: (item: DiscoveryHomeCard) => void;
}) {
  const t = useTranslate();
  const titleLabel = discoveryItemDisplayTitle(item);
  const match = itemMatchScore(item);
  const genres = discoveryItemDisplayGenreLabels(item).slice(0, 3);
  const itemFacet = useDiscoveryItemFacet();
  const facet = itemFacet(item);
  const FacetIcon = discoveryFacetIcon(facet);
  const detailItems = [item.year ? String(item.year) : null].filter(
    (detail): detail is string => Boolean(detail),
  );
  const backdropUrl = heroBackdropUrl(item);
  const [failedBackdropUrl, setFailedBackdropUrl] = React.useState<
    string | null
  >(null);
  React.useEffect(() => {
    setFailedBackdropUrl(null);
  }, [backdropUrl]);
  const displayedBackdropUrl =
    failedBackdropUrl === backdropUrl ? null : backdropUrl;
  const { state: ownState, canRequest } = useRequester().discoveryTitle(
    item,
    facet,
    canRequestMedia,
  );
  const heroActionAvailable =
    !item.ownedInInput && (canManageTitle || canRequest);
  const openItem = React.useContext(DiscoveryOpenItemContext);
  const HeroActionIcon = canManageTitle ? Plus : Send;
  const heroActionLabel = canManageTitle
    ? t("discovery.add")
    : t("discovery.request");
  return (
    <section
      id="discovery-hero"
      data-discovery-item-key={itemStableKey(item)}
      className={cn(
        "group relative min-h-[340px] overflow-hidden rounded-[18px] border border-[var(--scry-border2)] bg-slate-950 featured-beside:h-full",
        ITEM_MENU_HOLD_CLASS,
      )}
    >
      {displayedBackdropUrl ? (
        <img
          src={displayedBackdropUrl}
          alt=""
          aria-hidden="true"
          id="discovery-hero-backdrop"
          data-discovery-hero-backdrop="true"
          className="absolute inset-0 h-full w-full object-cover transition-transform duration-200 group-hover:scale-105 group-hover:brightness-[0.6] group-has-focus-visible:scale-105 group-has-focus-visible:brightness-[0.6]"
          onError={() => setFailedBackdropUrl(displayedBackdropUrl)}
        />
      ) : (
        <div
          className="absolute inset-0"
          style={posterFallbackStyle(item)}
          data-discovery-hero-backdrop-fallback="true"
        />
      )}
      <div className="absolute inset-0 bg-gradient-to-r from-slate-950/80 via-slate-950/45 to-slate-950/0" />
      <div className="absolute inset-0 bg-gradient-to-t from-slate-950/55 via-slate-950/15 to-transparent" />
      <div
        aria-hidden="true"
        className="pointer-events-none absolute inset-0 z-30 bg-[radial-gradient(circle_at_center,rgba(var(--scry-accent-rgb),0.3),transparent_48%)] opacity-0 transition-opacity duration-200 group-hover:opacity-100 group-has-focus-visible:opacity-100"
      />
      {openItem ? (
        <button
          type="button"
          onClick={() => openItem(item)}
          id="discovery-hero-open"
          aria-label={`${t("title.menuOpen")}: ${titleLabel}`}
          className="absolute inset-0 z-20 cursor-pointer rounded-[18px] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-white/80"
        />
      ) : heroActionAvailable ? (
        <>
          <button
            type="button"
            onClick={() => onAction(item)}
            id="discovery-hero-action"
            aria-label={`${heroActionLabel}: ${titleLabel}`}
            className="absolute inset-0 z-20 cursor-pointer rounded-[18px] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-white/80"
          />
          <span
            aria-hidden="true"
            className="pointer-events-none absolute left-1/2 top-1/2 z-40 flex h-16 w-16 -translate-x-1/2 -translate-y-1/2 items-center justify-center rounded-[16px] bg-[var(--scry-accent)] text-primary-foreground opacity-0 shadow-[0_0_0_1px_rgba(var(--scry-accent-rgb),0.45),0_18px_36px_rgba(0,0,0,0.42)] transition duration-200 group-hover:opacity-100 group-focus-within:opacity-100"
          >
            <HeroActionIcon className="h-7 w-7" aria-hidden="true" />
          </span>
        </>
      ) : null}
      <ActionTooltip content={t("discovery.notInterested")}>
        <button
          type="button"
          id="discovery-hero-dismiss"
          onClick={() => onDismiss(item)}
          aria-label={`${t("discovery.notInterested")}: ${titleLabel}`}
          className="absolute right-4 top-4 z-40 flex h-9 w-9 items-center justify-center rounded-full border border-white/15 bg-[rgba(4,6,12,0.82)] text-white/80 opacity-0 transition hover:border-[var(--scry-accent)] hover:bg-[var(--scry-accent)] hover:text-primary-foreground focus-visible:opacity-100 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-white/80 group-hover:opacity-100 group-focus-within:opacity-100 no-hover:opacity-100"
        >
          <ThumbsDown className="h-4 w-4" aria-hidden="true" />
        </button>
      </ActionTooltip>
      <div className="relative flex min-h-[340px] flex-col p-6 sm:p-8 featured-beside:h-full">
        <div className="max-w-[min(78%,760px)] max-sm:max-w-full">
          <div className="mb-3.5 flex flex-wrap gap-2">
            <span className="rounded-[7px] border border-[rgba(var(--scry-accent-rgb),0.4)] bg-[rgba(var(--scry-accent-rgb),0.22)] px-2.5 py-1 text-[11px] font-bold uppercase tracking-[0.04em] text-[#c3c9ff]">
              {t("discovery.featured")}
            </span>
            <span
              className={cn(
                "inline-flex items-center gap-1.5 rounded-[8px] px-2.5 py-1 text-[11px] font-black uppercase tracking-[0.035em] shadow-[inset_0_1px_0_rgba(255,255,255,0.28),0_8px_18px_rgba(0,0,0,0.22)]",
                facet ? facetBadgeClass(facet) : "bg-white/15 text-[#cfd7ee]",
              )}
            >
              {FacetIcon ? (
                <FacetIcon className="h-3.5 w-3.5" aria-hidden="true" />
              ) : null}
              {itemTypeLabel(item, facet)}
            </span>
            {ownState ? <OwnRequestBadge state={ownState} /> : null}
          </div>
          <h2
            id="discovery-hero-title"
            className="m-0 mb-3 font-[family-name:var(--font-space-grotesk)] text-[clamp(2rem,3vw,46px)] font-bold leading-[0.96] text-white drop-shadow"
          >
            {titleLabel}
          </h2>
          <div className="mb-3.5 flex flex-wrap items-center gap-3 text-[13px] text-[var(--scry-text2)]">
            {detailItems.map((detail, index) => (
              <React.Fragment key={`${detail}-${index}`}>
                {index > 0 ? (
                  <span className="h-1 w-1 rounded-full bg-[var(--scry-faint2)]" />
                ) : null}
                <span className="font-semibold capitalize">{detail}</span>
              </React.Fragment>
            ))}
            {match ? (
              <span className="inline-flex items-center gap-1 rounded-[7px] bg-[var(--scry-success-bg)] px-2 py-0.5 font-bold text-[var(--scry-success-text-soft)]">
                <Heart className="h-3.5 w-3.5" />
                {match}
              </span>
            ) : null}
          </div>
          <TitleRatingsStrip
            ratings={{
              rating: item.rating,
              ratingSources: item.ratingSources ?? [],
              externalRatings: item.externalRatings ?? [],
            }}
            variant="overlay"
          />
          {item.overview ? (
            <p className="m-0 line-clamp-2 max-w-[620px] text-[13.5px] leading-6 text-[#b7c0dd] sm:line-clamp-3 lg:max-2xl:hidden 2xl:line-clamp-4">
              {item.overview}
            </p>
          ) : null}
          {genres.length > 0 ? (
            <div className="mt-3 flex flex-wrap gap-2 lg:max-2xl:hidden">
              {genres.map((genre) => (
                <span
                  key={genre}
                  className="rounded-[8px] border border-white/10 bg-white/10 px-3 py-1.5 text-xs text-[#cfd7ee]"
                >
                  {genre}
                </span>
              ))}
            </div>
          ) : null}
          {openItem && heroActionAvailable ? (
            <Button
              type="button"
              id="discovery-hero-action"
              className="relative z-40 mt-4"
              onClick={() => onAction(item)}
            >
              <HeroActionIcon className="h-4 w-4" aria-hidden="true" />
              {heroActionLabel}
            </Button>
          ) : null}
        </div>
      </div>
    </section>
  );
}

function discoveryFilterOptionLabel(value: string) {
  return value
    .replace(/[_-]+/g, " ")
    .replace(/\b\w/g, (character) => character.toUpperCase());
}

/**
 * Tag choices as list options, plus any chosen key the options lack, so a
 * saved pick can still be cleared.
 */
function tagListOptions(
  options: DiscoveryHomeFilterOptions["genres"],
  chosen: string[],
) {
  const known = new Set(options.map((option) => option.key));
  return [
    ...options.map((option) => ({
      code: option.key,
      name: option.name,
      nativeName: option.name,
    })),
    ...[...new Set(chosen)]
      .filter((key) => !known.has(key))
      .map((key) => {
        const name = discoveryFilterOptionLabel(key);
        return { code: key, name, nativeName: name };
      }),
  ];
}

function DiscoveryFilterLabel({
  children,
  icon,
}: {
  children: React.ReactNode;
  icon: React.ReactNode;
}) {
  return (
    <div className="mb-2.5 flex items-center gap-1.5 text-xs font-bold uppercase tracking-[0.05em] text-[var(--scry-muted2)]">
      {icon}
      {children}
    </div>
  );
}

function DiscoveryFilters({
  variant = "desktop",
  filterOptions,
  filterOptionsInput,
  filterState,
  savedFilters,
  availableContentTypes,
  selectedContentTypes,
  selectedGenres,
  excludedGenres,
  selectedThemes,
  excludedThemes,
  selectedStudioSlugs,
  minimumYear,
  maximumYear,
  onToggleContentType,
  onGenresChange,
  onThemesChange,
  onToggleStudioSlug,
  onMinimumYearChange,
  onMaximumYearChange,
  onConditionsChange,
  onClear,
  onShowHidden,
  hideWatched,
  hideWatchedDisabled,
  onHideWatchedChange,
  onCollapse,
  onRequestClose,
}: {
  variant?: "desktop" | "mobile";
  filterOptions: DiscoveryHomeFilterOptions;
  filterOptionsInput: DiscoveryHomeFilterOptionsInput;
  filterState: DiscoveryFilterState;
  savedFilters: CatalogSavedFiltersBinding;
  availableContentTypes: DiscoveryContentType[];
  selectedContentTypes: DiscoveryContentType[];
  selectedGenres: string[];
  excludedGenres: string[];
  selectedThemes: string[];
  excludedThemes: string[];
  selectedStudioSlugs: string[];
  minimumYear: number;
  maximumYear: number;
  onToggleContentType: (contentType: DiscoveryContentType) => void;
  onGenresChange: (include: string[], exclude: string[]) => void;
  onThemesChange: (include: string[], exclude: string[]) => void;
  onToggleStudioSlug: (studioSlug: string) => void;
  onMinimumYearChange: (year: number) => void;
  onMaximumYearChange: (year: number) => void;
  onConditionsChange: (updates: Partial<DiscoveryConditionState>) => void;
  onClear: () => void;
  onShowHidden: () => void;
  hideWatched: boolean;
  hideWatchedDisabled: boolean;
  onHideWatchedChange: (hideWatched: boolean) => void;
  onCollapse?: () => void;
  onRequestClose?: () => void;
}) {
  const t = useTranslate();
  const contentTypes: Array<{
    key: DiscoveryContentType;
    label: string;
  }> = availableContentTypes.map((key) => ({
    key,
    label:
      key === "MOVIE"
        ? t("discovery.type.movies")
        : key === "SERIES"
          ? t("discovery.type.series")
          : t("discovery.type.anime"),
  }));
  const { genres, themes, studioSlugs: studioSlugOptions } = filterOptions;
  const minimumYearBound = DEFAULT_MINIMUM_YEAR;
  const maximumYearBound = defaultMaximumDiscoveryYear();

  return (
    <aside
      data-slot={variant === "desktop" ? "filter-rail" : undefined}
      className={cn(
        "relative flex min-h-0 flex-col overflow-y-auto bg-[var(--scry-surf)] px-[18px] py-4",
        variant === "desktop"
          ? "w-[284px] flex-none border-l border-[var(--scry-border3)] max-xl:hidden"
          : "h-full w-full border-l border-[var(--scry-border3)] shadow-[-18px_0_38px_rgba(0,0,0,0.36)]",
      )}
    >
      <div className="mb-4 flex items-center justify-between gap-3">
        <div className="flex items-center gap-3">
          <div
            className={`flex size-9 rounded-[10px] ${PANEL_ICON_TILE_CLASS}`}
          >
            <SlidersHorizontal className="h-[18px] w-[18px]" />
          </div>
          <span className="text-[16px] font-semibold text-[var(--scry-ink2)]">
            {t("discovery.filters")}
          </span>
        </div>
        <div className="flex items-center gap-2">
          <button
            type="button"
            className="text-xs font-medium text-[var(--scry-accent-ring)]"
            onClick={onClear}
          >
            {t("discovery.clearAll")}
          </button>
          {onCollapse ? (
            <button
              type="button"
              aria-label={t("discovery.closeFilters")}
              title={t("discovery.closeFilters")}
              onClick={onCollapse}
              className="touch-target flex size-7 shrink-0 items-center justify-center rounded-[7px] border border-[var(--scry-baccent)] bg-[var(--scry-inset)] text-[var(--scry-accent-text)] transition hover:bg-[var(--scry-hover)]"
            >
              <PanelRightClose className="h-3.5 w-3.5" />
            </button>
          ) : null}
          {onRequestClose ? (
            <button
              type="button"
              aria-label={t("discovery.closeFilters")}
              onClick={onRequestClose}
              className="touch-target inline-flex h-8 w-8 items-center justify-center rounded-[8px] border border-[var(--scry-border2)] bg-well text-[var(--scry-muted)]"
            >
              <X className="h-4 w-4" />
            </button>
          ) : null}
        </div>
      </div>
      <CatalogSavedFiltersBar binding={savedFilters} />
      <DiscoveryFilterLabel
        icon={<Disc3 className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />}
      >
        {t("discovery.contentType")}
      </DiscoveryFilterLabel>
      <div className="mb-5 grid gap-2">
        {contentTypes.map((entry) => (
          <button
            key={entry.key}
            type="button"
            aria-pressed={selectedContentTypes.includes(entry.key)}
            onClick={() => onToggleContentType(entry.key)}
            data-slot="filter-rail-option"
            className="flex items-center justify-between rounded-[9px] border border-[var(--scry-border2)] bg-well px-3 py-2 text-[13px] text-[var(--scry-text2)]"
          >
            <span className="inline-flex items-center gap-2">
              <span
                className={cn(
                  "flex h-[18px] w-[18px] items-center justify-center rounded-[5px] border",
                  selectedContentTypes.includes(entry.key)
                    ? "border-[var(--scry-accent)] bg-[var(--scry-accent)]"
                    : "border-[var(--scry-border2)] bg-transparent",
                )}
              >
                {selectedContentTypes.includes(entry.key) ? (
                  <Check className="h-3 w-3 text-primary-foreground" />
                ) : null}
              </span>
              {entry.label}
            </span>
          </button>
        ))}
      </div>
      <IncludeExcludeField
        icon={<Film className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />}
        label={t("discovery.genres")}
        options={tagListOptions(genres, [...selectedGenres, ...excludedGenres])}
        include={selectedGenres}
        exclude={excludedGenres}
        onChange={onGenresChange}
        placeholder={t("discovery.selectGenres")}
      />
      <IncludeExcludeField
        icon={<Tag className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />}
        label={t("discovery.tags")}
        options={tagListOptions(themes, [...selectedThemes, ...excludedThemes])}
        include={selectedThemes}
        exclude={excludedThemes}
        onChange={onThemesChange}
        placeholder={t("discovery.selectTags")}
      />
      <div className="mb-5" />
      {studioSlugOptions.length > 0 ? (
        <>
          <DiscoveryFilterLabel
            icon={
              <Building2 className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
            }
          >
            {t("discovery.studio")}
          </DiscoveryFilterLabel>
          <div className="mb-5 flex flex-wrap gap-2">
            {studioSlugOptions.map((studioSlug) => {
              const active = selectedStudioSlugs.includes(studioSlug);
              return (
                <button
                  key={studioSlug}
                  type="button"
                  aria-pressed={active}
                  onClick={() => onToggleStudioSlug(studioSlug)}
                  className={cn(
                    "touch-target inline-flex max-w-full items-center rounded-[8px] border px-3 py-1.5 text-xs font-semibold transition",
                    active
                      ? "border-[rgba(var(--scry-accent-rgb),0.48)] bg-[rgba(var(--scry-accent-rgb),0.22)] text-[var(--scry-accent-text)]"
                      : "border-[var(--scry-border2)] bg-well text-[var(--scry-text2)] hover:border-[rgba(var(--scry-accent-rgb),0.34)]",
                  )}
                >
                  <span className="truncate">
                    {discoveryFilterOptionLabel(studioSlug)}
                  </span>
                </button>
              );
            })}
          </div>
        </>
      ) : null}
      <div className="mb-2.5 flex items-center justify-between">
        <DiscoveryFilterLabel
          icon={
            <CalendarDays className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
          }
        >
          {t("discovery.releaseYear")}
        </DiscoveryFilterLabel>
        <span className="text-[11.5px] text-[var(--scry-faint)]">
          {minimumYear} - {maximumYear}
        </span>
      </div>
      <RangeSlider
        className="mb-6"
        min={minimumYearBound}
        max={maximumYearBound}
        value={[minimumYear, maximumYear]}
        onValueChange={([low, high]) => {
          if (low !== minimumYear) onMinimumYearChange(low);
          if (high !== maximumYear) onMaximumYearChange(high);
        }}
        lowThumb={{
          id: "discovery-filters-minimum-year",
          ariaLabel: t("title.catalogFilters.minimumYear"),
        }}
        highThumb={{
          id: "discovery-filters-maximum-year",
          ariaLabel: t("title.catalogFilters.maximumYear"),
        }}
      />
      <DiscoveryConditionSections
        state={filterState}
        optionsInput={filterOptionsInput}
        onChange={onConditionsChange}
      />
      <div className="mt-6 border-t border-[var(--scry-border3)] pt-4">
        <div className="mb-2.5 text-xs font-bold uppercase tracking-[0.05em] text-[var(--scry-muted2)]">
          {t("discovery.hiddenTitles")}
        </div>
        <label className="mb-1.5 flex items-center gap-2 text-[12.5px] font-semibold text-[var(--scry-text2)]">
          <Checkbox
            checked={hideWatched}
            disabled={hideWatchedDisabled}
            aria-describedby={`discovery-hide-watched-help-${variant}`}
            onCheckedChange={(checked) => onHideWatchedChange(checked === true)}
          />
          {t("discovery.hideWatched")}
        </label>
        <p
          id={`discovery-hide-watched-help-${variant}`}
          className="mb-3 text-xs text-[var(--scry-muted2)]"
        >
          {t("discovery.hideWatchedHelp")}
        </p>
        <button
          type="button"
          onClick={onShowHidden}
          className="touch-target inline-flex w-full items-center justify-center gap-2 rounded-[9px] border border-[var(--scry-border2)] bg-well px-3 py-2 text-[12.5px] font-semibold text-[var(--scry-text2)] transition hover:border-[rgba(var(--scry-accent-rgb),0.34)]"
        >
          <Eye className="h-3.5 w-3.5 text-[var(--scry-accent-text)]" />
          {t("discovery.showHidden")}
        </button>
      </div>
    </aside>
  );
}

function sectionsForDiscoveryFacets(
  sections: DiscoveryHomeSection[],
  allowedFacets: ReadonlySet<Facet>,
  itemFacet: (item: DiscoveryHomeCard) => Facet | null,
) {
  return sections
    .map((section) => {
      const items = section.items.filter((item) => {
        const facet = itemFacet(item);
        return facet !== null && allowedFacets.has(facet);
      });
      const removedCount = section.items.length - items.length;
      return {
        ...section,
        totalCount: Math.max(items.length, section.totalCount - removedCount),
        items,
      };
    })
    .filter((section) => section.items.length > 0);
}

// --- Freshness indicator (SW5) ---

// Locale-aware "3 hours ago"-style phrasing without per-locale strings for the
// relative part. Falls back to null when the timestamp is missing/unparseable.
function DiscoveryPendingUpdateChip({
  status,
}: {
  status: DiscoveryHomeStatus | null | undefined;
}) {
  const t = useTranslate();
  const pendingChanges = status?.pendingContextChangeCount ?? 0;
  if (pendingChanges === 0) {
    return null;
  }
  return (
    <span
      className="inline-flex items-center gap-1.5 rounded-[8px] border border-[var(--scry-warning-border)] bg-[var(--scry-warning-bg)] px-2.5 py-1 text-[11.5px] font-medium text-[var(--scry-warning-text)]"
      title={t("discovery.updatePendingHint")}
    >
      {t("discovery.updatePending")}
    </span>
  );
}

export function DiscoveryView({
  home,
  sectionGrid = null,
  loading,
  error,
  manageableFacets,
  requestableFacets,
  facetsLoaded,
  facetsFailed,
  filterOptions,
  filterOptionsInput,
  onFiltersChange,
  onFiltersSettled,
  onRefresh,
  onAction,
  hiddenKeys,
  onDismissItem: hideItem,
  onShowHidden,
  hideWatched,
  hideWatchedDisabled,
  onHideWatchedChange,
  onLoadFeatured,
}: DiscoveryViewProps) {
  const t = useTranslate();
  const { personalizedDiscoveryEnabled } = useInstanceFeatures();
  const { ids: visibleFacetIds, hidden: hiddenFacets } = useFacets();
  const itemFacet = useDiscoveryItemFacet();
  const manageableFacetSet = React.useMemo(
    () => new Set(manageableFacets),
    [manageableFacets],
  );
  const requestableFacetSet = React.useMemo(
    () => new Set(requestableFacets),
    [requestableFacets],
  );
  const discoverableFacets = React.useMemo(
    () =>
      visibleFacetIds.filter(
        (facet) =>
          manageableFacetSet.has(facet) || requestableFacetSet.has(facet),
      ),
    [manageableFacetSet, requestableFacetSet, visibleFacetIds],
  );
  const discoverableFacetSet = React.useMemo(
    () => new Set(discoverableFacets),
    [discoverableFacets],
  );
  const [selectedContentTypes, setSelectedContentTypes] =
    React.useState<DiscoveryContentType[]>(visibleFacetIds);
  React.useEffect(() => {
    setSelectedContentTypes((current) => {
      const visibleSelection = current.filter((contentType) =>
        discoverableFacetSet.has(contentType),
      );
      const next =
        visibleSelection.length > 0
          ? visibleSelection
          : [...discoverableFacets];
      return current.length === next.length &&
        current.every((contentType, index) => contentType === next[index])
        ? current
        : next;
    });
  }, [discoverableFacetSet, discoverableFacets]);
  const [selectedGenres, setSelectedGenres] = React.useState<string[]>([]);
  const [excludedGenres, setExcludedGenres] = React.useState<string[]>([]);
  const [selectedThemes, setSelectedThemes] = React.useState<string[]>([]);
  const [excludedThemes, setExcludedThemes] = React.useState<string[]>([]);
  const [minimumYear, setMinimumYear] = React.useState(DEFAULT_MINIMUM_YEAR);
  const [maximumYear, setMaximumYear] = React.useState(
    defaultMaximumDiscoveryYear,
  );
  const [conditions, setConditions] = React.useState<DiscoveryConditionState>(
    emptyDiscoveryConditions,
  );
  const [selectedStudioSlugs, setSelectedStudioSlugs] = React.useState<
    string[]
  >([]);
  const [filtersOpen, setFiltersOpen] = React.useState(false);
  const [filterRailCollapsed, setFilterRailCollapsed] = React.useState(false);
  const orderedResult = React.useMemo(
    () => orderedHomeSections(home, hiddenFacets),
    [hiddenFacets, home],
  );
  const orderedSections = orderedResult.sections;
  const capabilitySections = React.useMemo(
    () =>
      sectionsForDiscoveryFacets(
        orderedSections,
        discoverableFacetSet,
        itemFacet,
      ),
    [discoverableFacetSet, itemFacet, orderedSections],
  );
  const rawSections = React.useMemo(
    () => sectionsWithoutHiddenTitles(capabilitySections, hiddenKeys),
    [capabilitySections, hiddenKeys],
  );
  const gridCapabilityItems = React.useMemo(
    () =>
      (sectionGrid?.items ?? []).filter((item) => {
        const facet = itemFacet(item);
        return facet !== null && discoverableFacetSet.has(facet);
      }),
    [discoverableFacetSet, itemFacet, sectionGrid?.items],
  );
  const gridItems = React.useMemo(
    () =>
      sectionGrid?.section &&
      discoverySectionKeepsHiddenTitles(sectionGrid.section)
        ? gridCapabilityItems
        : gridCapabilityItems.filter(
            (item) => !discoveryTitleIsHidden(hiddenKeys, item.targetKey),
          ),
    [gridCapabilityItems, hiddenKeys, sectionGrid?.section],
  );
  const yearBounds = React.useMemo(
    () => ({
      minimum: DEFAULT_MINIMUM_YEAR,
      maximum: defaultMaximumDiscoveryYear(),
    }),
    [],
  );
  const effectiveMaximumYear = Math.max(
    Math.min(Math.max(maximumYear, yearBounds.minimum), yearBounds.maximum),
    yearBounds.minimum,
  );
  const effectiveMinimumYear = Math.min(
    Math.max(minimumYear, yearBounds.minimum),
    effectiveMaximumYear,
  );
  const effectiveSelectedContentTypes = React.useMemo(
    () =>
      selectedContentTypes.filter((contentType) =>
        discoverableFacetSet.has(contentType),
      ),
    [discoverableFacetSet, selectedContentTypes],
  );
  const filterState = React.useMemo<DiscoveryFilterState>(() => {
    const allDiscoverableTypesSelected =
      effectiveSelectedContentTypes.length === discoverableFacets.length &&
      discoverableFacets.every((contentType) =>
        effectiveSelectedContentTypes.includes(contentType),
      );
    return {
      contentTypes: allDiscoverableTypesSelected
        ? []
        : effectiveSelectedContentTypes,
      genreTagKeys: selectedGenres,
      excludeGenreTagKeys: excludedGenres,
      themeTagKeys: selectedThemes,
      excludeThemeTagKeys: excludedThemes,
      studioSlugs: selectedStudioSlugs,
      minimumYear:
        effectiveMinimumYear > yearBounds.minimum ? effectiveMinimumYear : null,
      maximumYear:
        effectiveMaximumYear < yearBounds.maximum ? effectiveMaximumYear : null,
      ...conditions,
    };
  }, [
    conditions,
    discoverableFacets,
    effectiveMaximumYear,
    effectiveMinimumYear,
    effectiveSelectedContentTypes,
    excludedGenres,
    excludedThemes,
    selectedGenres,
    selectedStudioSlugs,
    selectedThemes,
    yearBounds.maximum,
    yearBounds.minimum,
  ]);
  const serverFilters = React.useMemo<DiscoveryHomeFilters>(
    () => discoveryHomeFiltersFromState(filterState, discoverableFacets),
    [discoverableFacets, filterState],
  );
  const serverFiltersRef = React.useRef(serverFilters);
  const serverFiltersSignature = discoveryHomeFiltersSignature(serverFilters);
  const serverFiltersSignatureRef = React.useRef(serverFiltersSignature);
  React.useEffect(() => {
    serverFiltersRef.current = serverFilters;
    serverFiltersSignatureRef.current = serverFiltersSignature;
  }, [serverFilters, serverFiltersSignature]);
  const lastPublishedFiltersSignatureRef = React.useRef(serverFiltersSignature);
  React.useEffect(() => {
    const currentSignature = serverFiltersSignatureRef.current;
    if (lastPublishedFiltersSignatureRef.current === currentSignature) {
      return;
    }
    lastPublishedFiltersSignatureRef.current = currentSignature;
    onFiltersChange(serverFiltersRef.current);
  }, [
    effectiveSelectedContentTypes,
    excludedGenres,
    excludedThemes,
    onFiltersChange,
    selectedGenres,
    selectedStudioSlugs,
    selectedThemes,
  ]);
  React.useEffect(() => {
    const expectedSignature = serverFiltersSignatureRef.current;
    if (lastPublishedFiltersSignatureRef.current === expectedSignature) {
      return;
    }
    const timeout = window.setTimeout(() => {
      const currentFilters = serverFiltersRef.current;
      const currentSignature = discoveryHomeFiltersSignature(currentFilters);
      if (lastPublishedFiltersSignatureRef.current === currentSignature) {
        return;
      }
      lastPublishedFiltersSignatureRef.current = currentSignature;
      onFiltersChange(currentFilters);
    }, 250);
    return () => window.clearTimeout(timeout);
  }, [conditions, effectiveMaximumYear, effectiveMinimumYear, onFiltersChange]);
  const sections = React.useMemo(() => rawSections, [rawSections]);
  const heroSections = React.useMemo(
    () =>
      sectionsWithoutHiddenTitles(
        sectionsForDiscoveryFacets(
          orderedResult.heroVisibilitySections,
          discoverableFacetSet,
          itemFacet,
        ),
        hiddenKeys,
      ).filter((section) => !sectionIsCompleteCollection(section)),
    [
      discoverableFacetSet,
      hiddenKeys,
      itemFacet,
      orderedResult.heroVisibilitySections,
    ],
  );
  const serverHeroItem = React.useMemo(() => {
    const configuredHeroFacet = home?.heroItem
      ? itemFacet(home.heroItem)
      : null;
    return home?.heroItem &&
      configuredHeroFacet !== null &&
      discoverableFacetSet.has(configuredHeroFacet) &&
      discoveryItemHasUsefulTitle(home.heroItem) &&
      // The server keeps the hero out of the public rails, so the hero does
      // not have to appear in one to be shown.
      !discoveryTitleIsHidden(hiddenKeys, home.heroItem.targetKey)
      ? home.heroItem
      : null;
  }, [discoverableFacetSet, hiddenKeys, home?.heroItem, itemFacet]);
  // A dismissed hero hands its place to the next card already on the page.
  const heroDismissed =
    home?.heroItem != null &&
    discoveryTitleIsHidden(hiddenKeys, home.heroItem.targetKey);
  const nextHeroCard = React.useMemo(
    () =>
      heroDismissed
        ? nextFeaturedCard(
            heroSections.filter(
              (section) =>
                !sectionIsPublicPromotion(section) &&
                !discoverySectionIsUpcoming(section),
            ),
            discoveryItemHasUsefulTitle,
          )
        : null,
    [heroDismissed, heroSections],
  );
  const nextHeroKey = nextHeroCard ? itemStableKey(nextHeroCard) : null;
  const nextHeroCardRef = React.useRef(nextHeroCard);
  React.useEffect(() => {
    nextHeroCardRef.current = nextHeroCard;
  }, [nextHeroCard]);
  const [featuredDetail, setFeaturedDetail] = React.useState<{
    key: string;
    detail: FeaturedDetail;
  } | null>(null);
  React.useEffect(() => {
    const card = nextHeroCardRef.current;
    if (nextHeroKey === null || !card) return undefined;
    let cancelled = false;
    void onLoadFeatured(card).then((detail) => {
      if (!cancelled && detail) {
        setFeaturedDetail({ key: nextHeroKey, detail });
      }
    });
    return () => {
      cancelled = true;
    };
  }, [nextHeroKey, onLoadFeatured]);
  const heroItem = React.useMemo<DiscoveryHomeHero | null>(
    () =>
      serverHeroItem ??
      (nextHeroCard
        ? {
            ...nextHeroCard,
            ...(featuredDetail?.key === nextHeroKey
              ? featuredDetail.detail
              : NO_FEATURED_DETAIL),
          }
        : null),
    [featuredDetail, nextHeroCard, nextHeroKey, serverHeroItem],
  );
  const heroFacet = heroItem ? itemFacet(heroItem) : null;
  const heroRailSection = React.useMemo(
    () => findHeroRailSection(heroSections),
    [heroSections],
  );
  const heroRailSectionWithoutHero = React.useMemo(
    () => sectionWithoutItem(heroRailSection, heroItem),
    [heroItem, heroRailSection],
  );
  const railSections = React.useMemo(
    () =>
      sections
        .filter((section) => section.sectionId !== heroRailSection?.sectionId)
        .map((section) => sectionWithoutItem(section, heroItem))
        .filter((section): section is DiscoveryHomeSection => Boolean(section)),
    [heroItem, heroRailSection, sections],
  );
  const primaryRailSections = React.useMemo(
    () =>
      railSections.filter((section) => !discoverySectionIsUpcoming(section)),
    [railSections],
  );
  const upcomingRailSections = React.useMemo(
    () => railSections.filter(discoverySectionIsUpcoming),
    [railSections],
  );
  const hasRenderableContent =
    heroItem !== null ||
    primaryRailSections.length > 0 ||
    upcomingRailSections.length > 0;
  const hasPendingDiscoveryChanges =
    (home?.status?.pendingContextChangeCount ?? 0) > 0;
  const toggleContentType = React.useCallback(
    (contentType: DiscoveryContentType) => {
      setSelectedContentTypes((current) =>
        current.includes(contentType)
          ? current.filter((item) => item !== contentType)
          : [...current, contentType],
      );
    },
    [],
  );
  const toggleStudioSlug = React.useCallback((studioSlug: string) => {
    setSelectedStudioSlugs((current) =>
      current.includes(studioSlug)
        ? current.filter((value) => value !== studioSlug)
        : [...current, studioSlug],
    );
  }, []);
  const clearFilters = React.useCallback(() => {
    const clearedFilters = emptyDiscoveryHomeFilters();
    const clearedFiltersSignature =
      discoveryHomeFiltersSignature(clearedFilters);
    if (lastPublishedFiltersSignatureRef.current !== clearedFiltersSignature) {
      lastPublishedFiltersSignatureRef.current = clearedFiltersSignature;
      onFiltersChange(clearedFilters);
    }
    setSelectedContentTypes(discoverableFacets);
    setSelectedGenres([]);
    setExcludedGenres([]);
    setSelectedThemes([]);
    setExcludedThemes([]);
    setSelectedStudioSlugs([]);
    setMinimumYear(Math.max(yearBounds.minimum, DEFAULT_MINIMUM_YEAR));
    setMaximumYear(yearBounds.maximum);
    setConditions(emptyDiscoveryConditions());
  }, [
    discoverableFacets,
    onFiltersChange,
    yearBounds.maximum,
    yearBounds.minimum,
  ]);
  React.useEffect(() => {
    if (!filtersOpen || typeof document === "undefined") {
      return undefined;
    }
    const previousOverflow = document.body.style.overflow;
    document.body.style.overflow = "hidden";
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        setFiltersOpen(false);
      }
    };
    document.addEventListener("keydown", onKeyDown);
    return () => {
      document.body.style.overflow = previousOverflow;
      document.removeEventListener("keydown", onKeyDown);
    };
  }, [filtersOpen]);
  const replaceFilterState = React.useCallback(
    (next: DiscoveryFilterState) => {
      const chosen = discoverableFacets.filter((facet) =>
        next.contentTypes.includes(facet),
      );
      setSelectedContentTypes(chosen.length > 0 ? chosen : discoverableFacets);
      setSelectedGenres(next.genreTagKeys);
      setExcludedGenres(next.excludeGenreTagKeys);
      setSelectedThemes(next.themeTagKeys);
      setExcludedThemes(next.excludeThemeTagKeys);
      setSelectedStudioSlugs(next.studioSlugs);
      setMinimumYear(next.minimumYear ?? yearBounds.minimum);
      setMaximumYear(next.maximumYear ?? yearBounds.maximum);
      setConditions({
        ratings: next.ratings,
        ratingsMatch: next.ratingsMatch,
        ratingsIncludeUnrated: next.ratingsIncludeUnrated,
        values: next.values,
        texts: next.texts,
        numbers: next.numbers,
      });
    },
    [discoverableFacets, yearBounds.maximum, yearBounds.minimum],
  );
  const savedFilters = useDiscoverySavedFilters({
    state: filterState,
    replaceState: replaceFilterState,
    discoverableFacets,
    ready: facetsLoaded,
    readyFailed: facetsFailed,
  });
  // The restore and `settled` land in one render, so the filters it restored
  // are published at once rather than after the conditions' debounce, and
  // the first load asks for them alone.
  const filtersSettled = savedFilters.settled;
  React.useEffect(() => {
    if (!filtersSettled) return;
    const currentSignature = serverFiltersSignatureRef.current;
    const changed =
      lastPublishedFiltersSignatureRef.current !== currentSignature;
    lastPublishedFiltersSignatureRef.current = currentSignature;
    onFiltersSettled(changed ? serverFiltersRef.current : null);
  }, [filtersSettled, onFiltersSettled]);
  const changeConditions = React.useCallback(
    (updates: Partial<DiscoveryConditionState>) =>
      setConditions((current) => ({ ...current, ...updates })),
    [],
  );
  const filterProps = {
    filterOptions,
    filterOptionsInput,
    filterState,
    savedFilters,
    availableContentTypes: discoverableFacets,
    selectedContentTypes: effectiveSelectedContentTypes,
    selectedGenres,
    excludedGenres,
    selectedThemes,
    excludedThemes,
    selectedStudioSlugs,
    minimumYear: effectiveMinimumYear,
    maximumYear: effectiveMaximumYear,
    onToggleContentType: toggleContentType,
    onGenresChange: (include: string[], exclude: string[]) => {
      setSelectedGenres(include);
      setExcludedGenres(exclude);
    },
    onThemesChange: (include: string[], exclude: string[]) => {
      setSelectedThemes(include);
      setExcludedThemes(exclude);
    },
    onToggleStudioSlug: toggleStudioSlug,
    onMinimumYearChange: setMinimumYear,
    onMaximumYearChange: setMaximumYear,
    onConditionsChange: changeConditions,
    onClear: clearFilters,
    onShowHidden,
    hideWatched,
    hideWatchedDisabled,
    onHideWatchedChange,
  };

  const { requestOnly, discoveryTitle } = useRequester();
  const itemMenu = useItemMenu();
  const openItemMenu = itemMenu.open;
  const showsGrid = sectionGrid !== null;
  const menuItemsByKey = React.useMemo(() => {
    const shown: DiscoveryHomeCard[] = showsGrid
      ? gridItems
      : [
          ...(heroItem ? [heroItem] : []),
          ...(heroRailSectionWithoutHero?.items ?? []),
          ...railSections.flatMap((section) => section.items),
        ];
    return new Map(shown.map((item) => [itemStableKey(item), item]));
  }, [
    gridItems,
    heroItem,
    heroRailSectionWithoutHero,
    railSections,
    showsGrid,
  ]);
  const menuGesture = useItemMenuGesture((ask) => {
    const element = ask.target.closest("[data-discovery-item-key]");
    const key = element?.getAttribute("data-discovery-item-key");
    const item = key ? menuItemsByKey.get(key) : undefined;
    if (!element || !item) return;
    const facet = itemFacet(item);
    openItemMenu({
      ...discoveryItemMenuContents({
        t,
        item,
        canManageTitle: facet !== null && manageableFacetSet.has(facet),
        canRequestMedia: discoveryTitle(
          item,
          facet,
          facet !== null && requestableFacetSet.has(facet),
        ).canRequest,
        onAction,
        onDismiss: hideItem,
      }),
      label: t("title.menuActionsFor", {
        name: discoveryItemDisplayTitle(item),
      }),
      anchor: ask.anchor,
      byKeyboard: ask.byKeyboard,
      opener: element.querySelector("button"),
    });
  }, DISCOVERY_MENU_ITEMS);

  // The title panel. The address names the open title, so the browser's back
  // button steps through a walk between titles and a link reopens the panel.
  // The trail is the walk; the cards are the titles seen along it.
  const [searchParams, setSearchParams] = useSearchParams();
  const { state: locationState } = useLocation();
  const navigate = useNavigate();
  const panelParam = searchParams.get(DISCOVERY_PANEL_PARAM);
  const [panelCards, setPanelCards] = React.useState<
    ReadonlyMap<string, DiscoveryHomeCard>
  >(() => new Map());
  const [panelTrail, setPanelTrail] = React.useState<string[]>([]);
  const setPanelParam = React.useCallback(
    (targetKey: string | null, replace: boolean, state: unknown = null) =>
      setSearchParams(
        (current) => {
          const next = new URLSearchParams(current);
          if (targetKey) next.set(DISCOVERY_PANEL_PARAM, targetKey);
          else next.delete(DISCOVERY_PANEL_PARAM);
          return next;
        },
        { replace, state },
      ),
    [setSearchParams],
  );
  const rememberPanelCard = React.useCallback(
    (card: DiscoveryHomeCard) =>
      setPanelCards((cards) => new Map(cards).set(card.targetKey, card)),
    [],
  );
  const openPanelItem = React.useCallback(
    (item: DiscoveryHomeCard) => {
      rememberPanelCard(item);
      setPanelTrail([item.targetKey]);
      setPanelParam(item.targetKey, false);
    },
    [rememberPanelCard, setPanelParam],
  );
  // Back to Requests when the panel was opened there, however far the walk
  // between titles went; otherwise the page stays.
  const stepsBackToRequests = requestsStepsBack(locationState);
  const closePanel = React.useCallback(() => {
    setPanelTrail([]);
    if (stepsBackToRequests === null) setPanelParam(null, true);
    else void navigate(-stepsBackToRequests);
  }, [navigate, setPanelParam, stepsBackToRequests]);
  const shownPanelCard = React.useMemo(() => {
    if (!panelParam) return null;
    for (const item of menuItemsByKey.values()) {
      if (item.targetKey === panelParam) return item;
    }
    return null;
  }, [menuItemsByKey, panelParam]);
  // The card as the page shows it now, so adding the title is reflected here.
  const panelSubject = panelParam
    ? (shownPanelCard ?? panelCards.get(panelParam) ?? null)
    : null;
  const panelTrailIndex = panelParam ? panelTrail.lastIndexOf(panelParam) : -1;
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const panelSubjectKnown = panelSubject !== null;
  // A link to a title the page is not showing: read its card.
  React.useEffect(() => {
    if (!panelParam || panelSubjectKnown) return;
    let current = true;
    void client
      .query(discoveryPanelSubjectQuery, {
        input: {
          targetKey: panelParam,
          includeUnresolved: true,
          lookUpFacet: discoveryLookUpFacet(panelParam),
        },
      })
      .toPromise()
      .then(({ data, error }) => {
        if (!current) return;
        if (error) {
          setGlobalStatus(
            userFacingGraphQlErrorMessage(error, t("status.apiError"), t),
            { level: "ERROR" },
          );
        }
        const item = data?.discoveryItemDetail as
          CatalogDiscoveryItem | null | undefined;
        const card = item ? relatedItemCard(item) : null;
        // A key naming no title the viewer may see: drop it from the address.
        if (card) rememberPanelCard(card);
        // A title found by another of its ids goes by the key it answers with.
        if (card?.targetKey !== panelParam) {
          setPanelParam(
            card?.targetKey ?? null,
            true,
            card ? locationState : null,
          );
        }
      });
    return () => {
      current = false;
    };
  }, [
    client,
    locationState,
    panelParam,
    panelSubjectKnown,
    rememberPanelCard,
    setGlobalStatus,
    setPanelParam,
    t,
  ]);
  const panelFacet = panelSubject ? itemFacet(panelSubject) : null;
  const panelOpen = panelSubject !== null;
  React.useEffect(() => {
    if (!panelOpen) return;
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== "Escape" || event.defaultPrevented) return;
      // A dialog or menu above the panel takes the key first.
      if (document.querySelector('[role="dialog"], [role="menu"]')) return;
      closePanel();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [closePanel, panelOpen]);
  const relatedFacetIn = (
    item: CatalogDiscoveryItem,
    facets: ReadonlySet<Facet>,
  ) => {
    // A title already in a library the viewer can read is neither added
    // nor requested again.
    if (item.resolvedTitleId) return false;
    const facet = itemFacet(item);
    return facet !== null && facets.has(facet);
  };
  const panelRequest = panelSubject
    ? discoveryTitle(
        panelSubject,
        panelFacet,
        panelFacet !== null && requestableFacetSet.has(panelFacet),
      )
    : null;
  // A requester's own requests are at hand. Anyone else is told of the request
  // they opened the title from. The panel itself says what is in a library.
  const panelRequestState =
    requestOnly || !panelSubject
      ? panelRequest?.state === "IN_LIBRARY"
        ? null
        : (panelRequest?.state ?? null)
      : openedRequestState(locationState, panelSubject.targetKey);
  const titlePanel = panelSubject ? (
    <DiscoveryTitlePanel
      subject={panelSubject}
      typeLabel={itemTypeLabel(panelSubject, panelFacet)}
      requestState={panelRequestState}
      canAdd={panelFacet !== null && manageableFacetSet.has(panelFacet)}
      canRequest={
        panelFacet !== null &&
        !manageableFacetSet.has(panelFacet) &&
        panelRequest?.canRequest === true
      }
      onAction={() => onAction(panelSubject)}
      onDismiss={() => {
        hideItem(panelSubject);
        closePanel();
      }}
      onClose={closePanel}
      onBack={
        panelTrailIndex > 0
          ? () =>
              setPanelParam(
                panelTrail[panelTrailIndex - 1] ?? null,
                true,
                locationState,
              )
          : undefined
      }
      onOpenRelated={(item) => {
        const card = relatedItemCard(item);
        if (!card) return;
        rememberPanelCard(card);
        setPanelTrail([
          ...panelTrail.slice(0, panelTrailIndex + 1),
          card.targetKey,
        ]);
        setPanelParam(
          card.targetKey,
          false,
          nextPanelLocationState(locationState),
        );
      }}
      canAddRelated={(item) => relatedFacetIn(item, manageableFacetSet)}
      canRequestRelated={(item) =>
        discoveryTitle(
          item,
          itemFacet(item),
          relatedFacetIn(item, requestableFacetSet),
        ).canRequest
      }
      onRelatedAction={(item) => {
        const card = relatedItemCard(item);
        if (card) onAction(card);
      }}
    />
  ) : null;

  const browseLabels = home?.browseLabels ?? [];
  const genreBrowseLabels = browseLabels.filter(
    (label) => label.family === "GENRE",
  );
  const themeBrowseLabels = browseLabels.filter(
    (label) => label.family === "THEME",
  );

  if (!sectionGrid && loading && !home) {
    return (
      <div className="flex min-h-[360px] items-center justify-center">
        <LoadingMark className="h-6 w-6 text-[var(--scry-accent)]" />
      </div>
    );
  }

  return (
    <DiscoveryOpenItemContext.Provider value={openPanelItem}>
      <div
        id="discovery-view"
        data-ui="discovery-view"
        className="flex min-h-0 flex-1"
      >
        {itemMenu.element}
        <main
          {...menuGesture}
          className="min-w-0 flex-1 overflow-y-auto px-7 py-6 pb-16 max-sm:px-2 max-sm:pt-3"
        >
          <div
            className={cn(
              "mb-5 items-center justify-between gap-3",
              // Always present below xl (holds the mobile filters button); on xl
              // only when the discovery data is waiting on an update.
              "flex max-xl:flex",
              (hasPendingDiscoveryChanges && !requestOnly) ||
                filterRailCollapsed
                ? "xl:flex"
                : "xl:hidden",
            )}
          >
            {requestOnly ? null : (
              <DiscoveryPendingUpdateChip status={home?.status} />
            )}
            <button
              type="button"
              aria-label={t("discovery.openFilters")}
              onClick={() => setFiltersOpen(true)}
              className="touch-target inline-flex h-9 shrink-0 items-center gap-2 rounded-[9px] border border-[var(--scry-border2)] bg-well px-3 text-[12.5px] font-semibold text-[var(--scry-ink2)] max-xl:inline-flex xl:hidden"
            >
              <SlidersHorizontal className="h-4 w-4 text-[var(--scry-accent-text)]" />
              {t("discovery.filters")}
            </button>
            {filterRailCollapsed ? (
              <button
                type="button"
                aria-label={t("discovery.openFilters")}
                title={t("discovery.openFilters")}
                onClick={() => setFilterRailCollapsed(false)}
                className="ml-auto hidden h-[2.8125rem] w-[2.8125rem] shrink-0 items-center justify-center rounded-[11px] border !border-[rgba(var(--scry-accent-rgb),0.55)] bg-[var(--scry-inset)] text-[var(--scry-accent-text)] shadow-none transition hover:bg-[var(--scry-hover)] xl:inline-flex"
              >
                <SlidersHorizontal className="h-[1.125rem] w-[1.125rem]" />
              </button>
            ) : null}
          </div>

          {error ? (
            <div className="mb-5 flex items-center justify-between gap-4 rounded-[12px] border border-[var(--scry-danger-border)] bg-[var(--scry-danger-bg)] px-4 py-3 text-sm text-[var(--scry-danger-text)]">
              <span>{error}</span>
              <Button
                type="button"
                size="sm"
                variant="outline"
                onClick={onRefresh}
              >
                {t("label.retry")}
              </Button>
            </div>
          ) : null}

          {personalizedDiscoveryEnabled || requestOnly ? null : (
            <p className="mb-5 text-sm text-muted-foreground">
              {t("discovery.personalizedDisabled")}
            </p>
          )}

          {sectionGrid ? (
            <DiscoverySectionGrid
              grid={sectionGrid}
              items={gridItems}
              manageableFacets={manageableFacetSet}
              requestableFacets={requestableFacetSet}
              onAction={onAction}
              onDismissItem={hideItem}
              onOpenItemMenu={openItemMenu}
              onBack={() => {
                setSelectedGenres([]);
                setSelectedThemes([]);
                onFiltersChange({
                  ...serverFilters,
                  genreTagKeys: [],
                  themeTagKeys: [],
                });
              }}
            />
          ) : null}

          {!sectionGrid && heroItem ? (
            // The rail stands beside the featured title. It goes below only while
            // the title panel is open and leaves no room for whole cards.
            <div
              className={cn("mb-7", panelOpen && "@container/featured")}
              data-title-panel-open={panelOpen}
            >
              <div className="grid grid-cols-1 items-stretch gap-5 featured-beside:grid-cols-[minmax(0,clamp(30rem,42vw,50rem))_minmax(0,1fr)] featured-beside:min-h-[clamp(440px,46vh,520px)]">
                <DiscoveryHero
                  item={heroItem}
                  canManageTitle={
                    heroFacet !== null && manageableFacetSet.has(heroFacet)
                  }
                  canRequestMedia={
                    heroFacet !== null && requestableFacetSet.has(heroFacet)
                  }
                  onAction={onAction}
                  onDismiss={hideItem}
                />
                {heroRailSectionWithoutHero ? (
                  <DiscoverySectionRail
                    section={heroRailSectionWithoutHero}
                    fillHeight
                    manageableFacets={manageableFacetSet}
                    requestableFacets={requestableFacetSet}
                    onAction={onAction}
                    onDismissItem={hideItem}
                    onOpenItemMenu={openItemMenu}
                  />
                ) : null}
              </div>
            </div>
          ) : null}

          {sectionGrid ? null : primaryRailSections.length > 0 ? (
            primaryRailSections.map((section) => (
              <DiscoverySectionRail
                key={section.sectionId}
                section={section}
                manageableFacets={manageableFacetSet}
                requestableFacets={requestableFacetSet}
                onAction={onAction}
                onDismissItem={hideItem}
                onOpenItemMenu={openItemMenu}
              />
            ))
          ) : !loading && !hasRenderableContent ? (
            <div className="rounded-[14px] border border-[var(--scry-border)] bg-[var(--scry-surf)] px-5 py-8 text-center">
              <Sparkles className="mx-auto mb-3 h-6 w-6 text-[var(--scry-accent-text)]" />
              <h2 className="mb-2 font-[family-name:var(--font-space-grotesk)] text-lg font-semibold text-[var(--scry-ink2)]">
                {t("discovery.emptyTitle")}
              </h2>
              <p className="mx-auto max-w-md text-sm leading-6 text-[var(--scry-muted3)]">
                {requestOnly
                  ? t("discovery.requesterEmpty")
                  : t("discovery.emptyDescription")}
              </p>
            </div>
          ) : null}

          {sectionGrid ? null : (
            <>
              <DiscoveryBrowseRail family="THEME" labels={themeBrowseLabels} />
              <DiscoveryBrowseRail family="GENRE" labels={genreBrowseLabels} />
            </>
          )}

          {sectionGrid
            ? null
            : upcomingRailSections.map((section) => (
                <DiscoverySectionRail
                  key={section.sectionId}
                  section={section}
                  variant="upcoming"
                  manageableFacets={manageableFacetSet}
                  requestableFacets={requestableFacetSet}
                  onAction={onAction}
                  onDismissItem={hideItem}
                  onOpenItemMenu={openItemMenu}
                />
              ))}
        </main>
        {filtersOpen ? (
          <div className="fixed inset-0 z-50 xl:hidden">
            <button
              type="button"
              aria-label={t("discovery.closeFilters")}
              className="absolute inset-0 bg-slate-950/65 backdrop-blur-sm"
              onClick={() => setFiltersOpen(false)}
            />
            <div className="absolute bottom-0 right-0 top-0 w-[min(360px,100%)]">
              <DiscoveryFilters
                {...filterProps}
                variant="mobile"
                onRequestClose={() => setFiltersOpen(false)}
              />
            </div>
          </div>
        ) : null}
        {titlePanel ? (
          <>
            {/* Wide screens: the panel takes the filter rail's place beside the
              page. Narrower ones: it slides over the page. */}
            <div className="max-xl:fixed max-xl:inset-0 max-xl:z-50 xl:flex xl:min-h-0 xl:w-[min(46rem,46vw)] xl:flex-none">
              <button
                type="button"
                aria-label={t("label.close")}
                className="absolute inset-0 bg-slate-950/65 backdrop-blur-sm xl:hidden"
                onClick={closePanel}
              />
              <div className="flex min-h-0 max-xl:absolute max-xl:bottom-0 max-xl:right-0 max-xl:top-0 max-xl:w-[min(46rem,100%)] max-xl:shadow-[-18px_0_38px_rgba(0,0,0,0.36)] xl:w-full">
                {titlePanel}
              </div>
            </div>
          </>
        ) : !filterRailCollapsed ? (
          <DiscoveryFilters
            {...filterProps}
            onCollapse={() => setFilterRailCollapsed(true)}
          />
        ) : null}
      </div>
    </DiscoveryOpenItemContext.Provider>
  );
}
