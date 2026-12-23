import {
  memo,
  useCallback,
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { useLocation } from "react-router";
import { useClient } from "urql";
import {
  AddToCatalogDialog,
  EMPTY_SEARCH_RESULT,
} from "@/components/root/add-to-catalog-dialog";
import { RequestMediaDialog } from "@/components/root/request-media-dialog";
import { DiscoveryHiddenTitlesDialog } from "@/components/views/discovery-hidden-titles-dialog";
import {
  DiscoveryView,
  type DiscoverySectionGridModel,
  type FeaturedDetail,
} from "@/components/views/discovery-view";
import {
  discoveryHomeCardsQuery,
  discoveryHomeFilterOptionsQuery,
  discoveryItemDetailQuery,
  discoveryItemHeroQuery,
  discoverySectionPageQuery,
} from "@/lib/graphql/queries";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import { CATALOG_TITLES_REFRESH_EVENT } from "@/lib/events/catalog-titles";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useDiscoveryDismissals } from "@/lib/hooks/use-discovery-dismissals";
import { useSearchContext } from "@/lib/context/search-context";
import { useDiscoveryItemFacet, useFacets } from "@/lib/facets/use-facets";
import { useTranslate } from "@/lib/context/translate-context";
import {
  uiSettingsInputFromSettings,
  useUiSettings,
} from "@/lib/context/ui-settings-context";
import type { LocaleCode } from "@/lib/i18n";
import { discoveryItemDisplayTitle } from "@/lib/utils/discovery-display";
import type { MetadataTvdbSearchItem } from "@/lib/graphql/smg-queries";
import { externalIdsFromDiscoverySignals } from "@/lib/utils/discovery-actions";
import {
  discoverySectionKeepsHiddenTitles,
  discoveryTitleIsHidden,
} from "@/lib/utils/discovery-dismissals";
import {
  appendDiscoverySectionPage,
  discoveryBrowseSectionId,
  discoverySectionPagingFor,
  discoverySectionQueryKey,
  nextDiscoverySectionPage,
  startDiscoverySectionPaging,
  type DiscoverySectionPaging,
} from "@/lib/utils/discovery-section-paging";
import { discoverySectionIdFromPath } from "@/lib/utils/routing";
import {
  browserCacheStore,
  browserCacheZstdCodec,
} from "@/lib/utils/browser-cache";
import {
  discoveryHomeCacheKey,
  discoveryHomeWithoutHiddenTitles,
  dropHiddenTitlesFromCachedHome,
  readCachedDiscoveryHome,
  writeCachedDiscoveryHome,
} from "@/lib/utils/discovery-home-cache";
import type {
  DiscoveryHomeCard,
  DiscoveryHomeFilterOptions,
  DiscoveryHomeFilterOptionsInput,
  DiscoveryHomeFilters,
  DiscoveryHomeInput,
  DiscoveryHomePayload,
  DiscoveryHomeSection,
  DiscoveryItem,
  DiscoverySectionPagePayload,
  DiscoverySectionSort,
  ExternalId,
  Facet,
} from "@/lib/types";

type DiscoveryContainerProps = {
  userId: string | null | undefined;
  uiLanguage: LocaleCode;
  authorizationSignature: string;
  canManageTitle: boolean;
  canRequestMedia: boolean;
};

const DISCOVERY_HOME_LIMIT_PER_SECTION = 24;

const DISCOVERY_HOME_INPUT: DiscoveryHomeInput = {
  includePublic: true,
  includePersonalized: true,
  includeUnresolved: true,
  limitPerSection: DISCOVERY_HOME_LIMIT_PER_SECTION,
  applyMyHiddenFacets: true,
};

/** The scope filter options, and the value lists, are read in. */
const DISCOVERY_FILTER_OPTIONS_INPUT: DiscoveryHomeFilterOptionsInput = {
  includePublic: DISCOVERY_HOME_INPUT.includePublic,
  includePersonalized: DISCOVERY_HOME_INPUT.includePersonalized,
  includeUnresolved: DISCOVERY_HOME_INPUT.includeUnresolved,
};

function externalIdsForDiscoveryItem(item: DiscoveryItem): ExternalId[] {
  return externalIdsFromDiscoverySignals(item);
}

function metadataResultForDiscoveryItem(
  item: DiscoveryItem,
): MetadataTvdbSearchItem {
  const externalIds = externalIdsForDiscoveryItem(item);
  return {
    smgId:
      Number(
        externalIds.find((externalId) => externalId.source === "smg")?.value,
      ) || null,
    tvdbId:
      externalIds.find((externalId) => externalId.source === "tvdb")?.value ??
      "",
    tmdbId:
      Number(
        externalIds.find((externalId) => externalId.source === "tmdb")?.value,
      ) || null,
    name: discoveryItemDisplayTitle(item),
    imdbId:
      externalIds.find((externalId) => externalId.source === "imdb")?.value ??
      null,
    externalIds,
    slug: null,
    type: item.contentType ?? item.targetKind,
    year: item.year,
    status: item.statusTags[0] ?? null,
    overview: item.overview,
    popularity: item.rankScore,
    posterUrl: item.posterUrl,
    backgroundUrl: item.backgroundUrl,
    language: null,
    runtimeMinutes: null,
    sortTitle: item.sortTitle,
    rating: item.rating,
    ratingSource: item.sources[0] ?? item.bestSource,
    externalRatings: item.externalRatings ?? [],
  };
}

export const DiscoveryContainer = memo(function DiscoveryContainer({
  userId,
  uiLanguage,
  authorizationSignature,
  canManageTitle,
  canRequestMedia,
}: DiscoveryContainerProps) {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const clientRef = useRef(client);
  const setGlobalStatusRef = useRef(setGlobalStatus);
  const tRef = useRef(t);
  const {
    addMetadataSearchResultToCatalog,
    catalogConfigFailed,
    catalogConfigLoaded,
    catalogConfigLoading,
    catalogQualityProfileOptions,
    ensureCatalogConfigReady,
    librariesByFacet,
    requestMetadataSearchResult,
    requestableLibrariesByFacet,
    resolveDefaultQualityProfileIdForFacet,
    rootFoldersByFacet,
    catalogAddDefaults,
  } = useSearchContext();
  const { ids: visibleFacetIds } = useFacets();
  const itemFacet = useDiscoveryItemFacet();
  const { dismissals, hiddenKeys, dismissItem } =
    useDiscoveryDismissals(userId);
  const [hiddenTitlesOpen, setHiddenTitlesOpen] = useState(false);
  const restoredTitlesRef = useRef(false);
  const manageableFacets = useMemo(
    () =>
      visibleFacetIds.filter(
        (facet) => (librariesByFacet[facet] ?? []).length > 0,
      ),
    [librariesByFacet, visibleFacetIds],
  );
  const requestableFacets = useMemo(
    () =>
      visibleFacetIds.filter(
        (facet) => (requestableLibrariesByFacet[facet] ?? []).length > 0,
      ),
    [requestableLibrariesByFacet, visibleFacetIds],
  );
  // Options are listed only for facets this user can discover, so a hidden or
  // turned-off facet never fills the pickers.
  const discoverableFacetKey = visibleFacetIds
    .filter(
      (facet) =>
        manageableFacets.includes(facet) || requestableFacets.includes(facet),
    )
    .join(",");
  const filterOptionsInput = useMemo<DiscoveryHomeFilterOptionsInput>(
    () => ({
      ...DISCOVERY_FILTER_OPTIONS_INPUT,
      contentTypes: discoverableFacetKey
        ? (discoverableFacetKey.split(",") as Facet[])
        : [],
    }),
    [discoverableFacetKey],
  );
  const [home, setHome] = useState<DiscoveryHomePayload | null>(null);
  // The home input the shown home answers; a refresh of it skips the cache.
  const shownHomeInputRef = useRef<DiscoveryHomeInput | null>(null);
  const [filters, setFilters] = useState<DiscoveryHomeFilters>({});
  // False until the view has decided its opening saved-filter restore; no
  // home or grid request goes out before then, so Discover loads once.
  const [filtersSettled, setFiltersSettled] = useState(false);
  const handleFiltersSettled = useCallback(
    (settledFilters: DiscoveryHomeFilters | null) => {
      if (settledFilters) setFilters(settledFilters);
      setFiltersSettled(true);
    },
    [],
  );
  const [filterOptions, setFilterOptions] =
    useState<DiscoveryHomeFilterOptions>({
      genres: [],
      themes: [],
      studioSlugs: [],
    });
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [selectedItem, setSelectedItem] = useState<DiscoveryItem | null>(null);
  const [addDialogOpen, setAddDialogOpen] = useState(false);
  const [requestDialogOpen, setRequestDialogOpen] = useState(false);
  const refreshRequestIdRef = useRef(0);
  const filterOptionsRequestIdRef = useRef(0);
  const mountedRef = useRef(true);
  const scopeKeyRef = useRef<string | null>(null);
  const authorizationSignatureRef = useRef(authorizationSignature);
  const location = useLocation();
  const routeSectionId = discoverySectionIdFromPath(location.pathname);
  const sectionId = discoveryBrowseSectionId(routeSectionId, filters);
  const { uiSettings, uiSettingsLoaded, setUiSettings, saveUiSettings } =
    useUiSettings();
  const [sectionSort, setSectionSort] = useState<{
    sectionId: string | null;
    sort: DiscoverySectionSort;
  }>({ sectionId: null, sort: "RELEVANCE" });
  const [sectionIdentity, setSectionIdentity] = useState<{
    sectionId: string;
    section: DiscoveryHomeSection;
  } | null>(null);
  // Bumped to reload an open grid from its first page, e.g. after an add.
  const [sectionReload, setSectionReload] = useState(0);
  const [sectionPaging, setSectionPaging] = useState<
    DiscoverySectionPaging<DiscoveryHomeCard>
  >(() => startDiscoverySectionPaging(""));
  const sectionPagingRef = useRef(sectionPaging);
  const [sectionLoadingKey, setSectionLoadingKey] = useState<string | null>(
    null,
  );
  const sectionInFlightRef = useRef<string | null>(null);
  // Whether the open grid shows titles the viewer dismissed.
  const sectionKeepsHiddenTitlesRef = useRef(false);
  // The query whose last page request failed; automatic paging stops there
  // until "load more" retries it.
  const [sectionFailedKey, setSectionFailedKey] = useState<string | null>(null);

  useLayoutEffect(() => {
    authorizationSignatureRef.current = authorizationSignature;
    filterOptionsRequestIdRef.current += 1;
    setFilterOptions({
      genres: [],
      themes: [],
      studioSlugs: [],
    });
    setSelectedItem(null);
    setAddDialogOpen(false);
    setRequestDialogOpen(false);
  }, [authorizationSignature]);

  useEffect(() => {
    clientRef.current = client;
    setGlobalStatusRef.current = setGlobalStatus;
    tRef.current = t;
  }, [client, setGlobalStatus, t]);

  useEffect(() => {
    mountedRef.current = true;
    return () => {
      mountedRef.current = false;
      refreshRequestIdRef.current += 1;
    };
  }, []);

  // The server applies these saved choices itself, so a change to one asks for
  // a new home and grid.
  const viewerChoicesKey = JSON.stringify([
    visibleFacetIds,
    uiSettings.discoveryHideWatched,
  ]);
  const homeInput = useMemo<DiscoveryHomeInput>(
    () => ({ ...DISCOVERY_HOME_INPUT, filters }),
    // eslint-disable-next-line react-hooks/exhaustive-deps -- a new input object is what reloads the home
    [filters, viewerChoicesKey],
  );

  const refreshHome = useCallback(async () => {
    const requestId = refreshRequestIdRef.current + 1;
    refreshRequestIdRef.current = requestId;
    const scopeKey = JSON.stringify({
      userId,
      uiLanguage,
      authorizationSignature,
    });
    const sameScope = scopeKeyRef.current === scopeKey;
    scopeKeyRef.current = scopeKey;
    if (!mountedRef.current || refreshRequestIdRef.current !== requestId) {
      return;
    }
    if (!sameScope) {
      setHome(null);
      shownHomeInputRef.current = null;
    }
    setLoading(true);
    setError(null);
    const current = () =>
      mountedRef.current && refreshRequestIdRef.current === requestId;
    // The last home read draws at once; the server's answer replaces it only
    // when it differs, and is kept for the next visit.
    const cacheKey = discoveryHomeCacheKey(
      userId,
      uiLanguage,
      authorizationSignature,
      viewerChoicesKey,
      filters,
    );
    const store = cacheKey ? browserCacheStore() : null;
    let answered = false;
    let shownJson: string | null = null;
    if (store && cacheKey && shownHomeInputRef.current !== homeInput) {
      void readCachedDiscoveryHome(store, cacheKey, browserCacheZstdCodec).then(
        (cached) => {
          if (!cached || answered || !current()) return;
          shownJson = JSON.stringify(cached);
          shownHomeInputRef.current = homeInput;
          setHome(cached);
        },
      );
    }
    try {
      const { data, error: queryError } = await clientRef.current
        .query(
          discoveryHomeCardsQuery,
          { input: homeInput },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      answered = true;
      if (queryError) {
        throw queryError;
      }
      if (!current()) {
        return;
      }
      const loaded = (data?.discoveryHomeCards ??
        null) as DiscoveryHomePayload | null;
      const loadedJson = JSON.stringify(loaded);
      shownHomeInputRef.current = homeInput;
      if (loadedJson !== shownJson) {
        setHome(loaded);
        if (store && cacheKey)
          window.setTimeout(() => {
            void writeCachedDiscoveryHome(
              store,
              cacheKey,
              loaded &&
                discoveryHomeWithoutHiddenTitles(loaded, dismissals.hidden()),
              browserCacheZstdCodec,
            );
          }, 0);
      }
    } catch (caught) {
      answered = true;
      if (!current()) {
        return;
      }
      const message =
        caught instanceof Error
          ? caught.message
          : tRef.current("discovery.failedToLoad");
      setError(message);
      setGlobalStatusRef.current(message, { level: "ERROR" });
    } finally {
      if (mountedRef.current && refreshRequestIdRef.current === requestId) {
        setLoading(false);
      }
    }
  }, [
    authorizationSignature,
    dismissals,
    filters,
    homeInput,
    uiLanguage,
    userId,
    viewerChoicesKey,
  ]);

  // Once the server has a dismissal, the kept home forgets the title too, so
  // the next visit does not draw it before the server answers.
  useEffect(() => {
    if (hiddenKeys.size === 0) return;
    const store = browserCacheStore();
    const cacheKey = discoveryHomeCacheKey(
      userId,
      uiLanguage,
      authorizationSignature,
      viewerChoicesKey,
      {},
    );
    if (!store || !cacheKey) return;
    void dismissals
      .settled()
      .then(() =>
        dropHiddenTitlesFromCachedHome(
          store,
          cacheKey,
          dismissals.hidden(),
          browserCacheZstdCodec,
        ),
      );
  }, [
    authorizationSignature,
    dismissals,
    hiddenKeys,
    uiLanguage,
    userId,
    viewerChoicesKey,
  ]);

  const refresh = useCallback(async () => {
    // Before the opening restore settles, the first load is still to come.
    if (!filtersSettled) {
      return;
    }
    if (sectionId !== null) {
      setSectionReload((current) => current + 1);
      return;
    }
    await refreshHome();
  }, [filtersSettled, refreshHome, sectionId]);

  useEffect(() => {
    if (sectionId === null && filtersSettled) {
      void refreshHome();
    }
  }, [filtersSettled, refreshHome, sectionId]);

  const effectiveSectionSort: DiscoverySectionSort =
    sectionSort.sectionId === sectionId ? sectionSort.sort : "RELEVANCE";
  const hideOwned = uiSettings.discoveryGridHideOwned;
  const hideRequested = uiSettings.discoveryGridHideRequested;
  // Everything that decides the grid's membership and order, plus the viewer
  // scope and an explicit reload, so any change starts over at offset zero.
  const sectionQueryKey =
    sectionId === null
      ? null
      : `${discoverySectionQueryKey({
          sectionId,
          sort: effectiveSectionSort,
          filters,
          hideOwned,
          hideRequested,
        })}|${JSON.stringify([
          userId ?? null,
          uiLanguage,
          authorizationSignature,
          viewerChoicesKey,
          sectionReload,
        ])}`;
  const sectionQueryKeyRef = useRef(sectionQueryKey);
  useLayoutEffect(() => {
    sectionQueryKeyRef.current = sectionQueryKey;
  }, [sectionQueryKey]);

  const loadNextSectionPage = useCallback(async () => {
    if (sectionId === null || sectionQueryKey === null) {
      return;
    }
    const queryKey = sectionQueryKey;
    // The offset below counts what the server left out, so it has to have
    // answered every dismissal first.
    await dismissals.settled();
    if (!mountedRef.current || sectionQueryKeyRef.current !== queryKey) {
      return;
    }
    const state = discoverySectionPagingFor(sectionPagingRef.current, queryKey);
    const hidden = dismissals.hidden();
    const dismissed = sectionKeepsHiddenTitlesRef.current
      ? 0
      : state.items.filter((item) =>
          discoveryTitleIsHidden(hidden, item.targetKey),
        ).length;
    const next = nextDiscoverySectionPage(state, undefined, dismissed);
    if (!next) {
      return;
    }
    const flightKey = `${queryKey}@${next.offset}`;
    if (sectionInFlightRef.current === flightKey) {
      return;
    }
    sectionInFlightRef.current = flightKey;
    setSectionLoadingKey(queryKey);
    setSectionFailedKey(null);
    try {
      const { data, error: queryError } = await clientRef.current
        .query(
          discoverySectionPageQuery,
          {
            input: {
              sectionId,
              sectionRailLimit: DISCOVERY_HOME_LIMIT_PER_SECTION,
              includeUnresolved: DISCOVERY_HOME_INPUT.includeUnresolved,
              applyMyHiddenFacets: DISCOVERY_HOME_INPUT.applyMyHiddenFacets,
              includeOwned: !hideOwned,
              hideRequested,
              homeFilters: filters,
              sort: effectiveSectionSort,
              limit: next.limit,
              offset: next.offset,
            },
          },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (queryError) {
        throw queryError;
      }
      if (!mountedRef.current || sectionQueryKeyRef.current !== queryKey) {
        return;
      }
      const payload = (data?.discoveryItems ??
        null) as DiscoverySectionPagePayload | null;
      const pageSection = payload?.section ?? null;
      const appended = appendDiscoverySectionPage(
        discoverySectionPagingFor(sectionPagingRef.current, queryKey),
        {
          queryKey,
          offset: next.offset,
          items: pageSection?.items ?? [],
          totalCount: payload?.totalCount ?? 0,
          generationIds: pageSection?.generationIds ?? [],
          dismissed,
        },
      );
      sectionPagingRef.current = appended;
      setSectionPaging(appended);
      if (next.offset > 0 && appended.offset === 0) {
        // The section was rebuilt between pages; reload it from the top.
        setSectionReload((current) => current + 1);
        return;
      }
      if (pageSection) {
        sectionKeepsHiddenTitlesRef.current =
          discoverySectionKeepsHiddenTitles(pageSection);
        setSectionIdentity({
          sectionId,
          section: { ...pageSection, items: [] },
        });
      }
    } catch (caught) {
      if (!mountedRef.current || sectionQueryKeyRef.current !== queryKey) {
        return;
      }
      setGlobalStatusRef.current(
        userFacingGraphQlErrorMessage(
          caught,
          tRef.current("discovery.failedToLoad"),
          tRef.current,
        ),
        { level: "ERROR" },
      );
      setSectionFailedKey(queryKey);
    } finally {
      if (sectionInFlightRef.current === flightKey) {
        sectionInFlightRef.current = null;
        setSectionLoadingKey((current) =>
          current === queryKey ? null : current,
        );
      }
    }
  }, [
    dismissals,
    effectiveSectionSort,
    filters,
    hideOwned,
    hideRequested,
    sectionId,
    sectionQueryKey,
  ]);

  // A new query (section, sort, filters, toggles, scope or reload) clears the
  // grid and asks for its first page. Toggles wait for the saved settings so
  // the first page is not fetched under the defaults and then thrown away;
  // so does the opening saved-filter restore.
  useEffect(() => {
    if (sectionQueryKey === null || !uiSettingsLoaded || !filtersSettled) {
      return;
    }
    if (sectionPagingRef.current.queryKey !== sectionQueryKey) {
      const fresh =
        startDiscoverySectionPaging<DiscoveryHomeCard>(sectionQueryKey);
      sectionPagingRef.current = fresh;
      setSectionPaging(fresh);
    }
    void loadNextSectionPage();
  }, [filtersSettled, loadNextSectionPage, sectionQueryKey, uiSettingsLoaded]);

  const saveGridPreference = useCallback(
    async (
      change: Partial<
        Pick<
          typeof uiSettings,
          | "discoveryGridHideOwned"
          | "discoveryGridHideRequested"
          | "discoveryHideWatched"
        >
      >,
    ) => {
      const previous = uiSettings;
      // The server reads this one itself, so the page may only reload for it
      // once it is saved.
      if (change.discoveryHideWatched === undefined) {
        setUiSettings({ ...uiSettings, ...change });
      }
      try {
        const result = await saveUiSettings((latest) => ({
          ...uiSettingsInputFromSettings(latest),
          ...change,
        }));
        if (result.error || !result.data?.setMyUiSettings) {
          throw (
            result.error ??
            new Error(t("discovery.section.preferenceSaveFailed"))
          );
        }
        setUiSettings(result.data.setMyUiSettings);
      } catch (caught) {
        setUiSettings(previous);
        setGlobalStatus(
          userFacingGraphQlErrorMessage(
            caught,
            t("discovery.section.preferenceSaveFailed"),
            t,
          ),
          { level: "ERROR" },
        );
      }
    },
    [saveUiSettings, setGlobalStatus, setUiSettings, t, uiSettings],
  );

  const handleSectionSortChange = useCallback(
    (sort: DiscoverySectionSort) => setSectionSort({ sectionId, sort }),
    [sectionId],
  );
  const handleHideOwnedChange = useCallback(
    (discoveryGridHideOwned: boolean) =>
      void saveGridPreference({ discoveryGridHideOwned }),
    [saveGridPreference],
  );
  const handleHideRequestedChange = useCallback(
    (discoveryGridHideRequested: boolean) =>
      void saveGridPreference({ discoveryGridHideRequested }),
    [saveGridPreference],
  );
  const [savingHideWatched, setSavingHideWatched] = useState(false);
  const handleHideWatchedChange = useCallback(
    (discoveryHideWatched: boolean) => {
      setSavingHideWatched(true);
      void saveGridPreference({ discoveryHideWatched }).finally(() =>
        setSavingHideWatched(false),
      );
    },
    [saveGridPreference],
  );
  const handleLoadMore = useCallback(() => {
    void loadNextSectionPage();
  }, [loadNextSectionPage]);

  const sectionGrid = useMemo<DiscoverySectionGridModel | null>(() => {
    if (sectionId === null || sectionQueryKey === null) {
      return null;
    }
    const paging = discoverySectionPagingFor(sectionPaging, sectionQueryKey);
    const pageFailed = sectionFailedKey === sectionQueryKey;
    return {
      sectionId,
      section:
        sectionIdentity?.sectionId === sectionId
          ? sectionIdentity.section
          : null,
      items: paging.items,
      totalCount: paging.totalCount,
      loadingPage:
        sectionLoadingKey === sectionQueryKey ||
        (paging.totalCount === null && !paging.exhausted && !pageFailed),
      exhausted: paging.exhausted,
      pageFailed,
      sort: effectiveSectionSort,
      hideOwned,
      hideRequested,
      onSortChange: handleSectionSortChange,
      onHideOwnedChange: handleHideOwnedChange,
      onHideRequestedChange: handleHideRequestedChange,
      onLoadMore: handleLoadMore,
    };
  }, [
    effectiveSectionSort,
    handleHideOwnedChange,
    handleHideRequestedChange,
    handleLoadMore,
    handleSectionSortChange,
    hideOwned,
    hideRequested,
    sectionId,
    sectionFailedKey,
    sectionIdentity,
    sectionLoadingKey,
    sectionPaging,
    sectionQueryKey,
  ]);

  useEffect(() => {
    // A global-search add leaves the panel open over this view, so the rails
    // have to hear about the new title instead of waiting for a remount.
    const handleCatalogTitlesRefresh = () => {
      void refresh();
    };

    window.addEventListener(
      CATALOG_TITLES_REFRESH_EVENT,
      handleCatalogTitlesRefresh,
    );
    return () =>
      window.removeEventListener(
        CATALOG_TITLES_REFRESH_EVENT,
        handleCatalogTitlesRefresh,
      );
  }, [refresh]);

  useEffect(() => {
    const requestId = filterOptionsRequestIdRef.current + 1;
    filterOptionsRequestIdRef.current = requestId;
    // Until the user's facets load, an empty list would read as every facet.
    if (!catalogConfigLoaded || filterOptionsInput.contentTypes?.length === 0) {
      return;
    }
    void client
      .query(
        discoveryHomeFilterOptionsQuery,
        { input: filterOptionsInput },
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then(({ data, error: queryError }) => {
        if (
          queryError ||
          !mountedRef.current ||
          filterOptionsRequestIdRef.current !== requestId
        ) {
          return;
        }
        const nextOptions = data?.discoveryHomeFilterOptions as
          DiscoveryHomeFilterOptions | null | undefined;
        if (nextOptions) {
          setFilterOptions(nextOptions);
        }
      });
  }, [
    authorizationSignature,
    catalogConfigLoaded,
    client,
    filterOptionsInput,
    uiLanguage,
    userId,
  ]);

  const selectedFacet = selectedItem
    ? (itemFacet(selectedItem) ?? "MOVIE")
    : "MOVIE";
  const selectedResult = selectedItem
    ? metadataResultForDiscoveryItem(selectedItem)
    : EMPTY_SEARCH_RESULT;

  const handleAction = useCallback(
    async (item: DiscoveryHomeCard) => {
      const actionAuthorizationSignature = authorizationSignature;
      if (item.ownedInInput) {
        return;
      }
      const facet = itemFacet(item);
      if (!facet) {
        setGlobalStatus(t("status.apiError"), { level: "ERROR" });
        return;
      }
      const canManageFacet = (librariesByFacet[facet] ?? []).length > 0;
      const canRequestFacet =
        (requestableLibrariesByFacet[facet] ?? []).length > 0;
      if (!canManageFacet && !canRequestFacet) {
        setGlobalStatus(t("status.permissionDenied"));
        return;
      }

      try {
        await ensureCatalogConfigReady(facet);
        if (
          authorizationSignatureRef.current !== actionAuthorizationSignature
        ) {
          return;
        }
        const { data, error: detailError } = await client
          .query(
            discoveryItemDetailQuery,
            {
              input: {
                targetKey: item.targetKey,
                includeUnresolved: true,
              },
            },
            { requestPolicy: "network-only" },
          )
          .toPromise();
        if (
          authorizationSignatureRef.current !== actionAuthorizationSignature
        ) {
          return;
        }
        if (detailError) {
          throw detailError;
        }
        const detail = data?.discoveryItemDetail as
          DiscoveryItem | null | undefined;
        if (!detail) {
          throw new Error(t("status.permissionDenied"));
        }
        const detailFacet = itemFacet(detail);
        if (!detailFacet || detailFacet !== facet) {
          throw new Error(t("status.permissionDenied"));
        }
        const canManageDetailFacet =
          (librariesByFacet[detailFacet] ?? []).length > 0;
        const canRequestDetailFacet =
          (requestableLibrariesByFacet[detailFacet] ?? []).length > 0;
        if (!canManageDetailFacet && !canRequestDetailFacet) {
          throw new Error(t("status.permissionDenied"));
        }
        setSelectedItem(detail);
        if (canManageDetailFacet) {
          setAddDialogOpen(true);
        } else {
          setRequestDialogOpen(true);
        }
      } catch (caught) {
        setGlobalStatus(
          caught instanceof Error ? caught.message : t("status.apiError"),
          { level: "ERROR" },
        );
      }
    },
    [
      authorizationSignature,
      client,
      ensureCatalogConfigReady,
      itemFacet,
      librariesByFacet,
      requestableLibrariesByFacet,
      setGlobalStatus,
      t,
    ],
  );

  const loadFeatured = useCallback(
    async (item: DiscoveryHomeCard): Promise<FeaturedDetail | null> => {
      // The panel draws from the card alone when the rest cannot be read.
      const { data } = await client
        .query(discoveryItemHeroQuery, {
          input: { targetKey: item.targetKey, includeUnresolved: true },
        })
        .toPromise();
      const detail = data?.discoveryItemDetail as
        | Pick<
            DiscoveryItem,
            | "backgroundUrl"
            | "overview"
            | "rating"
            | "ratingSources"
            | "externalRatings"
            | "canonicalTags"
            | "matchedSubjectCount"
          >
        | null
        | undefined;
      if (!detail) return null;
      return {
        backgroundUrl: detail.backgroundUrl,
        overview: detail.overview,
        rating: detail.rating,
        ratingSources: detail.ratingSources ?? [],
        externalRatings: detail.externalRatings ?? [],
        genreTags: (detail.canonicalTags ?? []).filter(
          (tag) => tag.category.toLowerCase() === "genre",
        ),
        matchedSubjectCount: detail.matchedSubjectCount,
      };
    },
    [client],
  );

  const handleHiddenTitlesOpenChange = useCallback(
    (open: boolean) => {
      setHiddenTitlesOpen(open);
      // Restored titles are suggested again from the next load on.
      if (!open && restoredTitlesRef.current) {
        restoredTitlesRef.current = false;
        void refresh();
      }
    },
    [refresh],
  );
  const restoreHiddenTitle = useCallback(
    async (targetKey: string) => {
      await dismissals.restore(targetKey);
      restoredTitlesRef.current = true;
    },
    [dismissals],
  );
  const restoreAllHiddenTitles = useCallback(async () => {
    await dismissals.restoreAll();
    restoredTitlesRef.current = true;
  }, [dismissals]);

  const handleAddDialogOpenChange = useCallback((open: boolean) => {
    setAddDialogOpen(open);
    if (!open) {
      setSelectedItem(null);
    }
  }, []);

  const handleRequestDialogOpenChange = useCallback((open: boolean) => {
    setRequestDialogOpen(open);
    if (!open) {
      setSelectedItem(null);
    }
  }, []);

  return (
    <>
      <DiscoveryView
        home={sectionGrid ? null : home}
        sectionGrid={sectionGrid}
        loading={loading}
        error={error}
        manageableFacets={manageableFacets}
        requestableFacets={requestableFacets}
        filterOptions={filterOptions}
        facetsLoaded={catalogConfigLoaded}
        facetsFailed={catalogConfigFailed}
        filterOptionsInput={filterOptionsInput}
        onFiltersChange={setFilters}
        onFiltersSettled={handleFiltersSettled}
        onRefresh={refresh}
        onAction={handleAction}
        hiddenKeys={hiddenKeys}
        onDismissItem={dismissItem}
        onShowHidden={() => setHiddenTitlesOpen(true)}
        hideWatched={uiSettings.discoveryHideWatched}
        hideWatchedDisabled={!uiSettingsLoaded || savingHideWatched}
        onHideWatchedChange={handleHideWatchedChange}
        onLoadFeatured={loadFeatured}
      />
      <DiscoveryHiddenTitlesDialog
        open={hiddenTitlesOpen}
        onOpenChange={handleHiddenTitlesOpenChange}
        onRestore={restoreHiddenTitle}
        onRestoreAll={restoreAllHiddenTitles}
      />
      {canManageTitle && manageableFacets.length > 0 ? (
        <AddToCatalogDialog
          open={addDialogOpen}
          onOpenChange={handleAddDialogOpenChange}
          result={selectedResult}
          facet={selectedFacet}
          catalogQualityProfileOptions={catalogQualityProfileOptions}
          catalogConfigLoading={catalogConfigLoading}
          defaultQualityProfileId={resolveDefaultQualityProfileIdForFacet(
            selectedFacet,
          )}
          manageableLibraries={librariesByFacet[selectedFacet] ?? []}
          rootFolderOptions={rootFoldersByFacet[selectedFacet] ?? []}
          monitorSpecialsByFacet={catalogAddDefaults.monitorSpecials}
          onAdd={(result, facet, options) =>
            // The rails reload on the catalog-titles event, same as an add made
            // from global search.
            addMetadataSearchResultToCatalog(result, facet, options)
          }
        />
      ) : null}
      {canRequestMedia && requestableFacets.length > 0 ? (
        <RequestMediaDialog
          open={requestDialogOpen}
          onOpenChange={handleRequestDialogOpenChange}
          result={selectedResult}
          facet={selectedFacet}
          requestableLibraries={
            requestableLibrariesByFacet[selectedFacet] ?? []
          }
          qualityProfileOptions={catalogQualityProfileOptions}
          onRequest={async (result, facet, options) => {
            const accepted = await requestMetadataSearchResult(
              result,
              facet,
              options,
            );
            if (accepted) {
              await refresh();
            }
            return accepted;
          }}
        />
      ) : null}
    </>
  );
});
