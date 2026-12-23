import { requestedMinAvailability } from "@/lib/utils/queue-availability";
import { formatBytes } from "@/lib/utils/activity-utils";
import { hasGraphQlErrorReason } from "@/lib/graphql/error-message";
import { titleDeleteErrorMessage } from "@/lib/utils/title-delete-error-message";
import * as React from "react";
import {
  DiscoveryInFlight,
  DiscoveryResponseGate,
  catalogDiscoveryScope,
} from "@/lib/utils/discovery-in-flight";
import { useCatalogFilterState } from "@/lib/hooks/use-catalog-filter-state";
import { useCatalogSavedFilters } from "@/lib/hooks/use-catalog-saved-filters";
import { createCatalogPageRequestGate } from "@/lib/utils/catalog-page-request";
import { loadCatalogBulk } from "@/lib/utils/catalog-bulk-load";
import { useAutomaticSearch } from "@/lib/hooks/use-automatic-search";
import { MediaContentView } from "@/components/views/media-content-view";
import {
  AddToCatalogDialog,
  EMPTY_SEARCH_RESULT,
} from "@/components/root/add-to-catalog-dialog";
import { RequestMediaDialog } from "@/components/root/request-media-dialog";
import {
  addListExclusionMutation,
  addTitleMutation,
  buildSetTitleMonitoredBatchMutation,
  buildUpdateTitleBatchMutation,
  updateTitleMutation,
  createLibraryMutation,
  deleteLibraryMutation,
  scanLibraryMutation,
  deleteTitlesMutation,
  setPrimaryMovieFileMutation,
  setTitleMonitoredMutation,
  updateLibraryMutation,
  updateRuleSetMutation,
  updateTitleTagsMutation,
  setTitlesAddedQualityProfileEnabledMutation,
} from "@/lib/graphql/mutations";
import {
  bulkQualityProfileSwitchTitleIds,
  type BulkQualityProfileSwitch,
} from "@/lib/types/title-quality-profiles";
import {
  browsePathQuery,
  deleteTitlePreviewQuery,
  downloadClientRoutingQuery,
  indexerRoutingQuery,
  listExclusionTitleQuery,
  jobRunEventsSubscription,
  jobRunsQuery,
  librariesQuery,
  libraryDownloadClientsQuery,
  libraryIndexersQuery,
  libraryRootTitleCountsQuery,
  librarySettingsQuery,
  externalSubtitlesQuery,
  catalogDiscoveryQuery,
  discoveryItemDetailQuery,
  ruleSetsQuery,
  routingPageInitQuery,
  movieSidePanelTitleQuery,
  titleReleaseBlocklistQuery,
  titleCatalogFilterOptionsQuery,
  titleCatalogCountsQuery,
  titleCatalogManagedBytesQuery,
  buildTitlesQuery,
} from "@/lib/graphql/queries";
import { createCatalogSummaryLoader } from "@/lib/utils/catalog-summary-loader";
import {
  type ActiveCatalogListFilters,
  applyCatalogTitlesById,
  applyRefreshedCatalogTitle,
  buildActiveCatalogListFilters,
  mergePreferLoadedImageFields,
  upsertCatalogTitleRecord,
} from "@/lib/utils/catalog-title-merge";
import { selectedOverviewUsesMovieRecord } from "@/lib/utils/selected-overview-policy";
import {
  CATEGORY_SCOPE_MAP,
  QUALITY_PROFILE_INHERIT_VALUE,
  viewToFacet,
} from "@/lib/constants/settings";
import {
  CATALOG_TITLES_REFRESH_EVENT,
  catalogTitlesRefreshDetail,
} from "@/lib/events/catalog-titles";
import { isAbortError } from "@/lib/graphql/urql-client";
import {
  isInteractiveReleaseSearchLifecycleError,
  runIterativeReleaseSearch,
} from "@/lib/graphql/release-search";
import type { InteractiveSearchProgress } from "@/lib/graphql/release-search";
import { useClient } from "urql";
import { useGrab } from "@/lib/hooks/use-grab";
import type {
  ContentSettingsSection,
  OverviewTitleTarget,
  ViewId,
} from "@/components/root/types";
import { toProfileOptions } from "@/lib/utils/quality-profiles";
import { metadataResultForDiscoveryItem } from "@/lib/utils/discovery-actions";
import { useDiscoveryItemFacet, useFacets } from "@/lib/facets/use-facets";
import {
  normalizeLibraryFilterSelection,
  singleSelectedLibraryId,
} from "@/lib/utils/library-filter";
import {
  activeLibraryScanSessionsForSelection,
  didActiveLibraryScanSessionEnd,
  isLibraryScanTargetBusy,
  libraryScanProgressKey,
  libraryScanSessionIds,
} from "@/lib/utils/library-scan-sessions";
import {
  EMPTY_TITLE_QUICK_FILTERS,
  buildTitleCatalogQueryVariables,
  titleCatalogFilterInput,
  titleCatalogProjectionForGraph,
  titleCatalogProjectionForTable,
  loadTitleCatalogSelection,
  titleCatalogQueryKey,
  type TitleCatalogAdvancedFilters,
} from "@/lib/utils/title-catalog-query";
import {
  EMPTY_TITLE_TAGS_DELTA,
  isEmptyTitleTagsDelta,
} from "@/lib/utils/title-tags";
import type { TitleTagsDelta } from "@/lib/types/title-tags";
import {
  hasPrimaryMediaFile,
  releaseQueueScopeInput,
} from "@/lib/utils/release-queue-scope";
import { validateLibraryRootPaths } from "@/lib/utils/library-root-validation";
import { librarySettingsInput } from "@/lib/utils/library-settings-input";
import {
  catalogRootValidationState,
  configuredCatalogLibraries,
  resolveCatalogSurfacePhase,
  type CatalogRootValidationState,
  type CatalogSurfacePhase,
} from "@/lib/utils/catalog-bootstrap-policy";
import { isMediaSettingsSection } from "@/lib/utils/routes";
import { useBulkDelete } from "@/lib/hooks/use-bulk-delete";
import { useBulkRename } from "@/lib/hooks/use-bulk-rename";
import { useDownloadClientRouting } from "@/lib/hooks/use-download-client-routing";
import { useIndexerRouting } from "@/lib/hooks/use-indexer-routing";
import { useCatalogViewPreferences } from "@/lib/hooks/use-catalog-view-preferences";
import { useMediaSettings } from "@/lib/hooks/use-media-settings";
import { useIsMobile } from "@/lib/hooks/use-mobile";
import { useQueueFormState } from "@/lib/hooks/use-queue-form-state";
import { useTitleListReactiveRefresh } from "@/lib/hooks/use-title-list-reactive-refresh";
import { useTitleManagementState } from "@/lib/hooks/use-title-management-state";
import { fetchTitleMoreLikeThis } from "@/lib/title-overview-loader";
import type {
  DownloadClientRecord,
  DownloadClientRoutingEntry,
  IndexerRoutingEntry,
  JobRun,
  LibraryRecord,
  LibraryRootRecord,
  LibrarySettingsDraft,
  LibrarySettingsRecord,
  Release,
  RootFolderOption,
  TitleReleaseBlocklistEntry,
  TitleRecord,
  TitleCatalogFilterOptionsRecord,
  CatalogDiscoveryGroup,
  CatalogDiscoveryInput,
  CatalogDiscoveryItem,
  CatalogDiscoveryPayload,
  Facet,
  RuleSetRecord,
} from "@/lib/types";
import type { ExternalSubtitleRecord } from "@/lib/types/subtitles";
import type { RoutingIndexer } from "@/lib/utils/indexer-routing";
import {
  linkedFilmDeleteInput,
  type DeletePreview,
  type LinkedFilmChoice,
} from "@/lib/types/delete-preview";
import { Checkbox } from "@/components/ui/checkbox";
import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { useDownloadConflictConfirmation } from "@/components/common/download-conflict-confirmation";
import { LinkedFilmChoiceRadios } from "@/components/common/linked-film-delete-choice";
import { DeletePreviewSummary } from "@/components/common/delete-preview-summary";
import { BulkRenamePreviewSummary } from "@/components/common/bulk-rename-preview-summary";
import type { MetadataTvdbSearchItem } from "@/lib/graphql/smg-queries";
import { metadataResultExternalIds } from "@/lib/utils/metadata-result-external-ids";
import {
  ERROR_REASON_KEYS,
  userFacingGraphQlErrorMessage,
} from "@/lib/graphql/error-message";
import { libraryDeletionFailureReason } from "@/lib/utils/job-runs";
import { dispatchNavigationBadgesRefresh } from "@/lib/events/navigation-badges";
import { grabErrorMessage } from "@/lib/utils/http-release-error-message";
import { reportAutomaticSearchFailure } from "@/lib/utils/auto-search-outcome";
import { useTranslate } from "@/lib/context/translate-context";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useLibraryScanProgress } from "@/lib/context/library-scan-progress-context";
import { useSearchContext } from "@/lib/context/search-context";
import {
  catalogDeletionRefresh,
  deletedTitleIdsOfSettledRuns,
  titleDeletionFailedTitleIds,
  titleDeletionRunPending,
  titleDeletionRunsSettled,
  type TitleDeletionRuns,
  withPendingDeletedTitleIds,
  withQueuedTitleDeletionRun,
  withSettledTitleDeletionRun,
} from "@/lib/utils/catalog-deletion-refresh";
import {
  reactiveRefreshEpoch,
  useReactiveRefresh,
} from "@/lib/context/reactive-refresh-context";
import { useDeletePreview } from "@/lib/hooks/use-delete-preview";
import { useDeferredWsSubscription } from "@/lib/hooks/use-deferred-ws-subscription";
import { useOverviewWindowScrollRestoration } from "@/lib/hooks/use-overview-window-scroll-restoration";
import { useJobRunToasts } from "@/components/root/job-run-provider";
import { useTrackedJobRuns } from "@/lib/hooks/use-tracked-job-runs";
import type { TitleOptionUpdates } from "@/lib/types/title-options";
import { titleMatchesOptionUpdates } from "@/lib/utils/title-edit-dialog";
import { isTerminalJobRunStatus, normalizeJobRun } from "@/lib/utils/job-runs";
import { useAuth } from "@/lib/hooks/use-auth";
import {
  APP_PERMISSIONS,
  hasAppPermission,
  hasPrivilegedTitleAccess,
} from "@/lib/utils/permissions";
import {
  exclusionInputFromTitle,
  type AddListExclusionInput,
} from "@/lib/utils/lists";
import { toast } from "@/components/ui/sonner";
import { BulkTitleEditDialog } from "@/components/views/media-content/bulk-title-edit-dialog";
import { MoveTitlesDialog } from "@/components/dialogs/move-titles-dialog";
import {
  filterTitlesByQuickFilters,
  type TitleQuickFilterCounts,
  type TitleQuickFilters,
} from "@/components/views/media-content/title-quick-filters";
import {
  defaultSortDirectionForTitleKey,
  isTitleTableColumnSupportedForView,
  type TitleTableColumnKey,
  type TitleTableSortDirection,
  type TitleTableSortKey,
} from "@/components/views/media-content/title-table-shared";
import {
  assertNoReplaceConflict,
  retryWithReplaceOnConflict,
} from "@/lib/utils/download-conflicts";

const HYDRATION_POSTER_REFRESH_WINDOW_MS = 5 * 60 * 1000;
const HYDRATION_POSTER_REFRESH_INTERVAL_MS = 2_500;
const TITLE_DELETION_JOB_FALLBACK_DELAYS_MS = [
  10_000, 60_000, 180_000,
] as const;
const TITLE_CATALOG_PAGE_SIZE = 72;
// The titles query clamps a page to 300 items.
const TITLE_CATALOG_SELECT_ALL_PAGE_SIZE = 300;
const LIBRARY_SCAN_TITLE_REFRESH_THROTTLE_MS = 5_000;
// The title panel shows a recent-blocks window, not the whole blocklist.
const SELECTED_OVERVIEW_BLOCKLIST_LIMIT = 6;
const ALL_LIBRARIES_VALUE = "__all__";

const EMPTY_TITLE_CATALOG_FILTER_OPTIONS: TitleCatalogFilterOptionsRecord = {
  genres: [],
  themes: [],
  minimumYear: null,
  maximumYear: null,
};

type CatalogBootstrapState = {
  key: string;
  phase: CatalogSurfacePhase;
  error: string | null;
};

type MediaContentContainerProps = {
  view: ViewId;
  contentSettingsSection: ContentSettingsSection;
  canManageConfig: boolean;
  canManageSystemSettings: boolean;
  canManageCatalogSettings: boolean;
  canManageLibrarySettings: boolean;
  canViewCatalog: boolean;
  canManageTitle: boolean;
  canManageTitlesInLibrary: (libraryId: string | null | undefined) => boolean;
  canRequestMedia: boolean;
  authorizationSignature: string;
  onOpenOverview: (
    targetView: ViewId,
    overviewTarget: OverviewTitleTarget,
  ) => void;
  routeOverviewTitleId: string | null;
  routeOverviewPending: boolean;
  routeOverviewEpisodeId: string | null;
  onCloseOverview: () => void;
};

type TitleCatalogState = {
  queryKey: string;
  hasMore: boolean;
  nextOffset: number;
  totalCount: number;
  managedBytes: number;
  filterCounts: TitleQuickFilterCounts;
  loadingMore: boolean;
};

type CatalogReloadOptions = {
  advancedFilters?: TitleCatalogAdvancedFilters;
  mode?: "initial" | "background";
};

/** Ids per id-scoped refetch, keeping each request's IN list modest. */
const CATALOG_REFETCH_ID_CHUNK = 500;

function chunkTitleIds(ids: readonly string[], size: number): string[][] {
  const chunks: string[][] = [];
  for (let index = 0; index < ids.length; index += size) {
    chunks.push(ids.slice(index, index + size));
  }
  return chunks;
}

function markCatalogTiming(name: string) {
  if (import.meta.env.DEV && typeof performance !== "undefined") {
    performance.mark(`catalog:${name}`);
  }
}

type TitleCatalogSortState = {
  key: TitleTableSortKey;
  direction: TitleTableSortDirection;
};

const emptyTitleCatalogState: TitleCatalogState = {
  queryKey: "",
  hasMore: false,
  nextOffset: 0,
  totalCount: 0,
  managedBytes: 0,
  filterCounts: {
    all: 0,
    monitored: 0,
    unmonitored: 0,
    continuing: 0,
    ended: 0,
  },
  loadingMore: false,
};

function titleCatalogFilterCountsFromPage(
  page: { filterCounts?: Partial<TitleQuickFilterCounts> | null },
  fallback: TitleQuickFilterCounts = emptyTitleCatalogState.filterCounts,
): TitleQuickFilterCounts {
  const counts = page.filterCounts;
  const serverCount = (
    value: number | undefined,
    previous: number | undefined,
  ) => (typeof value === "number" ? value : previous);
  return {
    all: typeof counts?.all === "number" ? counts.all : fallback.all,
    monitored:
      typeof counts?.monitored === "number"
        ? counts.monitored
        : fallback.monitored,
    unmonitored:
      typeof counts?.unmonitored === "number"
        ? counts.unmonitored
        : fallback.unmonitored,
    continuing:
      typeof counts?.continuing === "number"
        ? counts.continuing
        : fallback.continuing,
    ended: typeof counts?.ended === "number" ? counts.ended : fallback.ended,
    missing: serverCount(counts?.missing, fallback.missing),
    partial: serverCount(counts?.partial, fallback.partial),
    complete: serverCount(counts?.complete, fallback.complete),
    needsAttention: serverCount(
      counts?.needsAttention,
      fallback.needsAttention,
    ),
  };
}

const defaultTitleCatalogSortState: TitleCatalogSortState = {
  key: "name",
  direction: "asc",
};

const CATALOG_DISCOVERY_LIMIT_PER_GROUP = 12;
const CATALOG_DISCOVERY_MAX_GROUPS = 6;

function mergeCatalogTitlesPreservingImages(
  currentTitles: TitleRecord[],
  incomingTitles: TitleRecord[],
): TitleRecord[] {
  const currentById = new Map(currentTitles.map((title) => [title.id, title]));

  return incomingTitles.map((title) => {
    const current = currentById.get(title.id);
    if (!current) {
      return title;
    }
    const merged = mergePreferLoadedImageFields(current, title);
    return JSON.stringify(current) === JSON.stringify(merged)
      ? current
      : merged;
  });
}

function appendCatalogTitlesPreservingImages(
  currentTitles: TitleRecord[],
  incomingTitles: TitleRecord[],
): TitleRecord[] {
  const currentById = new Map(currentTitles.map((title) => [title.id, title]));
  const next = [...currentTitles];

  for (const title of incomingTitles) {
    const current = currentById.get(title.id);
    if (current) {
      const merged = mergePreferLoadedImageFields(current, title);
      const nextTitle =
        JSON.stringify(current) === JSON.stringify(merged) ? current : merged;
      currentById.set(title.id, nextTitle);
      const index = next.findIndex((candidate) => candidate.id === title.id);
      if (index !== -1) {
        next[index] = nextTitle;
      }
      continue;
    }
    currentById.set(title.id, title);
    next.push(title);
  }

  return next;
}

function isPendingHydrationPosterTitle(
  title: TitleRecord,
  nowMs: number,
): boolean {
  if (
    title.posterUrl ||
    title.posterSourceUrl ||
    title.metadataFetchedAt != null
  ) {
    return false;
  }

  const createdAtMs = title.createdAt
    ? Date.parse(title.createdAt)
    : Number.NaN;
  if (!Number.isFinite(createdAtMs)) {
    return true;
  }

  return nowMs - createdAtMs <= HYDRATION_POSTER_REFRESH_WINDOW_MS;
}

function hasSelectedTitlePanelDetails(title: TitleRecord): boolean {
  // A title just added carries its tags but not the panel-only fields, so
  // both are checked; the rename action waits on `renameEnabled`, and the
  // search settings stay locked until their stored lists are here.
  return (
    title.canonicalTags !== undefined &&
    title.renameEnabled !== undefined &&
    title.searchLanguages !== undefined &&
    title.searchAliases !== undefined
  );
}

function hasSelectedTitleMovieMediaDetails(title: TitleRecord): boolean {
  return title.mediaFiles !== undefined;
}

function sameIdSet(
  left: ReadonlySet<string>,
  right: ReadonlySet<string>,
): boolean {
  if (left.size !== right.size) {
    return false;
  }

  for (const value of left) {
    if (!right.has(value)) {
      return false;
    }
  }

  return true;
}

function sameStringArray(left: string[], right: string[]): boolean {
  return (
    left.length === right.length &&
    left.every((value, index) => value === right[index])
  );
}

function batchItemAlias(index: number): string {
  return `item${index}`;
}

function batchFailureDetail(
  error: unknown,
  translate?: Parameters<typeof userFacingGraphQlErrorMessage>[2],
): string | null {
  return userFacingGraphQlErrorMessage(error, "", translate) || null;
}

function withFailureDetail(message: string, detail: string | null): string {
  return detail ? `${message} ${detail}` : message;
}

type BulkQualityProfileSwitchResult = {
  setTitlesAddedQualityProfileEnabled?: {
    changed: number;
    skipped: { reason: string; count: number }[];
  } | null;
};

/**
 * The titles each added quality profile switch left alone, summed by reason
 * and read from the reason code, or null when none were.
 */
function bulkQualityProfileSkippedDetail(
  skipped: ReadonlyMap<string, number>,
  t: (key: string, values?: Record<string, string | number>) => string,
): string | null {
  const lines = [...skipped].map(([reason, count]) => {
    const key = ERROR_REASON_KEYS[reason];
    return t("title.bulkQualityProfileSkipped", {
      count,
      reason: key ? t(key) : t("title.bulkQualityProfileSkippedOther"),
    });
  });
  return lines.length > 0 ? lines.join(" ") : null;
}

function libraryRootsInput(roots: RootFolderOption[]) {
  return roots
    .map((root) => ({
      ...(root.id ? { id: root.id } : {}),
      path: root.path.trim(),
      isDefault: root.isDefault,
    }))
    .filter((root) => root.path.length > 0);
}

function splitSucceededTitleIds(
  targets: TitleRecord[],
  predicate: (title: TitleRecord, index: number) => boolean,
): { succeededIds: string[]; failedIds: string[] } {
  const succeededIds: string[] = [];
  const failedIds: string[] = [];

  targets.forEach((title, index) => {
    if (predicate(title, index)) {
      succeededIds.push(title.id);
    } else {
      failedIds.push(title.id);
    }
  });

  return { succeededIds, failedIds };
}

function inferMonitoredBatchOutcome(
  targets: TitleRecord[],
  refreshedTitles: TitleRecord[],
  monitored: boolean,
): { succeededIds: string[]; failedIds: string[] } {
  const refreshedById = new Map(
    refreshedTitles.map((title) => [title.id, title]),
  );
  return splitSucceededTitleIds(
    targets,
    (title) => refreshedById.get(title.id)?.monitored === monitored,
  );
}

function inferTitleUpdateBatchOutcome(
  targets: TitleRecord[],
  refreshedTitles: TitleRecord[],
  changes: TitleOptionUpdates,
): { succeededIds: string[]; failedIds: string[] } {
  const refreshedById = new Map(
    refreshedTitles.map((title) => [title.id, title]),
  );
  return splitSucceededTitleIds(targets, (title) => {
    const refreshed = refreshedById.get(title.id);
    return (
      refreshed !== undefined && titleMatchesOptionUpdates(refreshed, changes)
    );
  });
}

function aggregateDeletePreviews(
  previews: DeletePreview[],
): DeletePreview | null {
  if (previews.length === 0) {
    return null;
  }

  const samplePaths = Array.from(
    new Set(previews.flatMap((preview) => preview.samplePaths)),
  ).slice(0, 12);
  const typedPrompt =
    previews.find((preview) => preview.requiresTypedConfirmation)
      ?.typedConfirmationPrompt ?? null;
  const mediaCount = previews.reduce(
    (sum, preview) => sum + preview.mediaCount,
    0,
  );
  const requiresTypedConfirmation =
    mediaCount > 50 ||
    previews.some((preview) => preview.requiresTypedConfirmation);

  return {
    fingerprint: "",
    totalFileCount: previews.reduce(
      (sum, preview) => sum + preview.totalFileCount,
      0,
    ),
    mediaCount,
    subtitleCount: previews.reduce(
      (sum, preview) => sum + preview.subtitleCount,
      0,
    ),
    imageCount: previews.reduce((sum, preview) => sum + preview.imageCount, 0),
    otherCount: previews.reduce((sum, preview) => sum + preview.otherCount, 0),
    directoryCount: previews.reduce(
      (sum, preview) => sum + preview.directoryCount,
      0,
    ),
    requiresTypedConfirmation,
    typedConfirmationPrompt:
      typedPrompt ??
      (requiresTypedConfirmation
        ? "Type DELETE to confirm this large delete."
        : null),
    targetLabel: "",
    samplePaths,
  };
}

export const MediaContentContainer = React.memo(function MediaContentContainer({
  view,
  contentSettingsSection,
  canManageConfig,
  canManageSystemSettings,
  canManageCatalogSettings,
  canManageLibrarySettings,
  canViewCatalog,
  canManageTitle,
  canManageTitlesInLibrary,
  canRequestMedia,
  authorizationSignature,
  onOpenOverview,
  routeOverviewTitleId,
  routeOverviewPending,
  routeOverviewEpisodeId,
  onCloseOverview,
}: MediaContentContainerProps) {
  const searchState = useSearchContext();
  const { ids: visibleFacetIds } = useFacets();
  const itemFacet = useDiscoveryItemFacet();
  const {
    addMetadataSearchResultToCatalog,
    catalogConfigLoading,
    catalogQualityProfileOptions,
    ensureCatalogConfigReady,
    librariesByFacet,
    queueFacet,
    requestableLibrariesByFacet,
    requestMetadataSearchResult,
    resolveDefaultQualityProfileIdForFacet,
    rootFoldersByFacet,
    catalogAddDefaults,
    runTvdbSearch,
    setQueueFacet,
    tvdbCandidates,
  } = searchState;
  const setGlobalStatus = useGlobalStatus();
  const t = useTranslate();
  const { startAutomaticSearch } = useAutomaticSearch();
  const client = useClient();
  const grab = useGrab();
  const auth = useAuth();
  const canManageLists = hasAppPermission(
    auth.user,
    APP_PERMISSIONS.manageLists,
  );
  const [alsoExcludeFromLists, setAlsoExcludeFromLists] = React.useState(false);
  const { registerInteractiveJobRun } = useJobRunToasts();
  const trackJobRun = useTrackedJobRuns();
  const { confirmReplaceConflict, replaceConflictDialog } =
    useDownloadConflictConfirmation();
  const { queueCatalogTitleRefresh, registerReactiveRefresh } =
    useReactiveRefresh();
  const [titleDeleteTypedConfirmation, setTitleDeleteTypedConfirmation] =
    React.useState("");
  const [titleLinkedFilmChoice, setTitleLinkedFilmChoice] =
    React.useState<LinkedFilmChoice | null>(null);
  const [pendingDeletedTitleIds, setPendingDeletedTitleIds] = React.useState<
    Set<string>
  >(() => new Set());
  const pendingDeletedTitleIdsRef = React.useRef(pendingDeletedTitleIds);
  React.useLayoutEffect(() => {
    pendingDeletedTitleIdsRef.current = pendingDeletedTitleIds;
  }, [pendingDeletedTitleIds]);
  // The deletion runs being followed, each with its own titles and outcome.
  const deletionRunsRef = React.useRef<TitleDeletionRuns>(new Map());
  const deletionFallbackTimersRef = React.useRef<
    ReturnType<typeof setTimeout>[]
  >([]);
  const [libraryScanUiStateByLibraryId, setLibraryScanUiStateByLibraryId] =
    React.useState<
      Record<
        string,
        {
          loading: boolean;
          sessionId: string | null;
          notice: string | null;
          summary: ReturnType<
            typeof useTitleManagementState
          >["libraryScanSummary"];
        }
      >
    >({});
  const libraryScanReconcileTimersRef = React.useRef(
    new Map<
      string,
      {
        refreshTimers: number[];
        releaseTimer: number;
      }
    >(),
  );
  const activeFacet = viewToFacet[view as keyof typeof viewToFacet] ?? "MOVIE";
  const canManageCatalogDiscovery =
    (librariesByFacet[activeFacet] ?? []).length > 0;
  const canRequestCatalogDiscovery =
    (requestableLibrariesByFacet[activeFacet] ?? []).length > 0;
  const manageableDiscoveryFacets = React.useMemo(
    () =>
      visibleFacetIds.filter(
        (facet) => (librariesByFacet[facet] ?? []).length > 0,
      ),
    [librariesByFacet, visibleFacetIds],
  );
  const requestableDiscoveryFacets = React.useMemo(
    () =>
      visibleFacetIds.filter(
        (facet) => (requestableLibrariesByFacet[facet] ?? []).length > 0,
      ),
    [requestableLibrariesByFacet, visibleFacetIds],
  );
  const {
    selectedLibraryIds,
    setSelectedLibraryIds,
    advancedTitleFilters,
    setAdvancedTitleFilters,
    effectiveAdvancedTitleFilters,
    titleQuickFilters,
    setTitleQuickFilters,
    titleFilter,
    setTitleFilter,
    debouncedTitleFilter,
    clearFilters: clearAdvancedTitleFilters,
    filterState: catalogFilterState,
    replaceFilters: replaceCatalogFilters,
  } = useCatalogFilterState(activeFacet);
  const [
    titleCatalogFilterOptionsByFacet,
    setTitleCatalogFilterOptionsByFacet,
  ] = React.useState<Record<Facet, TitleCatalogFilterOptionsRecord>>(() => ({
    MOVIE: EMPTY_TITLE_CATALOG_FILTER_OPTIONS,
    SERIES: EMPTY_TITLE_CATALOG_FILTER_OPTIONS,
    ANIME: EMPTY_TITLE_CATALOG_FILTER_OPTIONS,
  }));
  const [
    titleCatalogFilterOptionsErrorByFacet,
    setTitleCatalogFilterOptionsErrorByFacet,
  ] = React.useState<Record<Facet, boolean>>(() => ({
    MOVIE: false,
    SERIES: false,
    ANIME: false,
  }));
  const titleCatalogFilterOptions =
    titleCatalogFilterOptionsByFacet[activeFacet];
  const titleCatalogFilterOptionsError =
    titleCatalogFilterOptionsErrorByFacet[activeFacet];
  const titleCatalogFilterOptionsRequestIdRef = React.useRef(0);
  const reloadCatalogForAdvancedFiltersRef = React.useRef<
    ((filters: TitleCatalogAdvancedFilters) => void) | null
  >(null);
  const updateAdvancedTitleFilters = React.useCallback(
    (updates: Partial<TitleCatalogAdvancedFilters>) => {
      const nextFilters = { ...advancedTitleFilters, ...updates };
      setAdvancedTitleFilters(nextFilters);
      if (
        updates.rootFolderIds !== undefined ||
        updates.genreTagKeys !== undefined ||
        updates.themeTagKeys !== undefined ||
        updates.userTagLabels !== undefined ||
        updates.presences !== undefined ||
        updates.needsAttention !== undefined ||
        updates.excludeGenreTagKeys !== undefined ||
        updates.excludeThemeTagKeys !== undefined ||
        updates.excludeUserTagLabels !== undefined ||
        updates.values !== undefined ||
        updates.ratingsMatch !== undefined ||
        updates.ratingsIncludeUnrated !== undefined ||
        updates.seasonsMonitored !== undefined ||
        updates.episodesMonitored !== undefined ||
        updates.hasMissingSeason !== undefined
      ) {
        markCatalogTiming("filter-intent");
        reloadCatalogForAdvancedFiltersRef.current?.(nextFilters);
      }
    },
    [advancedTitleFilters, setAdvancedTitleFilters],
  );
  const catalogDiscoveryGate = React.useRef(new DiscoveryResponseGate());
  const catalogDiscoveryInFlight = React.useRef(
    new DiscoveryInFlight<CatalogDiscoveryPayload | undefined>(),
  );
  const [catalogDiscoveryGroups, setCatalogDiscoveryGroups] = React.useState<
    CatalogDiscoveryGroup[]
  >([]);
  const [addDiscoveryDialogTarget, setAddDiscoveryDialogTarget] =
    React.useState<{ result: MetadataTvdbSearchItem; facet: Facet } | null>(
      null,
    );
  const [requestDiscoveryDialogTarget, setRequestDiscoveryDialogTarget] =
    React.useState<{ result: MetadataTvdbSearchItem; facet: Facet } | null>(
      null,
    );
  const authorizationSignatureRef = React.useRef(authorizationSignature);
  React.useLayoutEffect(() => {
    authorizationSignatureRef.current = authorizationSignature;
    catalogDiscoveryGate.current.invalidate();
    catalogDiscoveryInFlight.current.clear();
    setCatalogDiscoveryGroups([]);
    setAddDiscoveryDialogTarget(null);
    setRequestDiscoveryDialogTarget(null);
  }, [authorizationSignature]);
  const {
    sessions: libraryScanSessions,
    getActiveSession,
    getSessionById,
    refreshSessions: refreshLibraryScanSessions,
  } = useLibraryScanProgress();
  const isMobile = useIsMobile();
  const activeQualityScopeId =
    CATEGORY_SCOPE_MAP[view as keyof typeof CATEGORY_SCOPE_MAP] ?? "movie";
  const isMediaView =
    view === "movies" || view === "series" || view === "anime";
  const shouldLoadCatalogTitles =
    isMediaView && contentSettingsSection === "overview";
  const shouldLoadMediaSettingsForSection =
    isMediaView && isMediaSettingsSection(contentSettingsSection);
  const refreshCatalogDiscovery = React.useCallback(
    async (refresh = false) => {
      if (
        !shouldLoadCatalogTitles ||
        (!canManageCatalogDiscovery && !canRequestCatalogDiscovery)
      ) {
        catalogDiscoveryGate.current.invalidate();
        setCatalogDiscoveryGroups([]);
        return;
      }
      setCatalogDiscoveryGroups([]);
      const libraryIds = selectedLibraryIds.filter(
        (libraryId) => libraryId !== ALL_LIBRARIES_VALUE,
      );
      const input: CatalogDiscoveryInput = {
        facet: activeFacet,
        libraryIds,
        includeUnresolved: true,
        limitPerGroup: CATALOG_DISCOVERY_LIMIT_PER_GROUP,
        maxGroups: CATALOG_DISCOVERY_MAX_GROUPS,
      };
      const scope = catalogDiscoveryScope(authorizationSignature, input);
      const ticket = catalogDiscoveryGate.current.begin(scope);
      try {
        const payload = await catalogDiscoveryInFlight.current.run(
          scope,
          async () => {
            const { data, error } = await client
              .query<{ catalogDiscovery?: CatalogDiscoveryPayload }>(
                catalogDiscoveryQuery,
                { input },
                { requestPolicy: "network-only" },
              )
              .toPromise();
            if (error) throw error;
            return data?.catalogDiscovery;
          },
          refresh,
        );
        if (catalogDiscoveryGate.current.accepts(ticket, scope)) {
          setCatalogDiscoveryGroups(payload?.groups ?? []);
        }
      } catch (error) {
        console.error("[catalog-discovery] refresh failed:", error);
        if (catalogDiscoveryGate.current.accepts(ticket, scope)) {
          setCatalogDiscoveryGroups([]);
        }
      }
    },
    [
      activeFacet,
      authorizationSignature,
      canManageCatalogDiscovery,
      canRequestCatalogDiscovery,
      client,
      selectedLibraryIds,
      shouldLoadCatalogTitles,
    ],
  );

  const refreshTitleCatalogFilterOptions = React.useCallback(async () => {
    const requestId = titleCatalogFilterOptionsRequestIdRef.current + 1;
    titleCatalogFilterOptionsRequestIdRef.current = requestId;
    if (
      !shouldLoadCatalogTitles ||
      !catalogDependentRequestsAllowedRef.current
    ) {
      return;
    }
    const libraryIds = selectedLibraryIds.filter(
      (libraryId) => libraryId !== ALL_LIBRARIES_VALUE,
    );
    try {
      const { data, error } = await client
        .query<{
          titleCatalogFilterOptions?: TitleCatalogFilterOptionsRecord;
        }>(
          titleCatalogFilterOptionsQuery,
          {
            facet: activeFacet,
            libraryIds: libraryIds.length > 0 ? libraryIds : null,
            rootFolderIds:
              advancedTitleFilters.rootFolderIds.length > 0
                ? advancedTitleFilters.rootFolderIds
                : null,
          },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (error) throw error;
      if (titleCatalogFilterOptionsRequestIdRef.current === requestId) {
        const nextOptions =
          data?.titleCatalogFilterOptions ?? EMPTY_TITLE_CATALOG_FILTER_OPTIONS;
        setTitleCatalogFilterOptionsByFacet((current) => ({
          ...current,
          [activeFacet]: nextOptions,
        }));
        setTitleCatalogFilterOptionsErrorByFacet((current) => ({
          ...current,
          [activeFacet]: false,
        }));
        const optionMinimumYear = nextOptions.minimumYear;
        const optionMaximumYear = nextOptions.maximumYear;
        if (optionMinimumYear !== null && optionMaximumYear !== null) {
          setAdvancedTitleFilters((current) => {
            let minimumYear = current.minimumYear;
            let maximumYear = current.maximumYear;
            if (
              minimumYear !== null &&
              (minimumYear <= optionMinimumYear ||
                minimumYear > optionMaximumYear)
            ) {
              minimumYear = null;
            }
            if (
              maximumYear !== null &&
              (maximumYear >= optionMaximumYear ||
                maximumYear < optionMinimumYear)
            ) {
              maximumYear = null;
            }
            if (
              minimumYear !== null &&
              maximumYear !== null &&
              minimumYear > maximumYear
            ) {
              minimumYear = null;
              maximumYear = null;
            }
            return minimumYear === current.minimumYear &&
              maximumYear === current.maximumYear
              ? current
              : { ...current, minimumYear, maximumYear };
          });
        }
      }
    } catch (error) {
      console.error("[title-catalog-filters] options refresh failed:", error);
      if (titleCatalogFilterOptionsRequestIdRef.current === requestId) {
        setTitleCatalogFilterOptionsErrorByFacet((current) => ({
          ...current,
          [activeFacet]: true,
        }));
      }
    }
  }, [
    activeFacet,
    advancedTitleFilters.rootFolderIds,
    client,
    selectedLibraryIds,
    setAdvancedTitleFilters,
    shouldLoadCatalogTitles,
  ]);

  const {
    viewMode: effectiveViewMode,
    viewModePending,
    setViewMode,
    visibleColumns: visibleTitleTableColumns,
    setColumnVisible: setTitleTableColumnVisible,
    sort: savedTitleCatalogSort,
    setSort: setTitleCatalogSort,
  } = useCatalogViewPreferences(view, t);
  const catalogSavedFilters = useCatalogSavedFilters({
    facet: activeFacet,
    enabled: shouldLoadCatalogTitles,
    filterState: catalogFilterState,
    replaceFilters: replaceCatalogFilters,
    sort: savedTitleCatalogSort,
    setSort: setTitleCatalogSort,
    viewMode: effectiveViewMode,
    setViewMode,
  });
  const [selectedTitleIds, setSelectedTitleIds] = React.useState<Set<string>>(
    () => new Set(),
  );
  const [selectedOverviewTitleId, setSelectedOverviewTitleId] = React.useState<
    string | null
  >(null);
  const selectedOverviewTitleIdRef = React.useRef<string | null>(null);
  const [selectedOverviewDetailTitle, setSelectedOverviewDetailTitle] =
    React.useState<TitleRecord | null>(null);
  const [selectedOverviewDetailLoading, setSelectedOverviewDetailLoading] =
    React.useState(false);
  const [selectedOverviewBlocklistState, setSelectedOverviewBlocklistState] =
    React.useState<{
      titleId: string | null;
      entries: TitleReleaseBlocklistEntry[];
    }>({ titleId: null, entries: [] });
  const selectedOverviewBlocklistEntries =
    selectedOverviewBlocklistState.titleId === selectedOverviewTitleId
      ? selectedOverviewBlocklistState.entries
      : [];
  const [
    selectedOverviewExternalSubtitleState,
    setSelectedOverviewExternalSubtitleState,
  ] = React.useState<{
    titleId: string | null;
    entries: ExternalSubtitleRecord[];
  }>({ titleId: null, entries: [] });
  const selectedOverviewExternalSubtitles =
    selectedOverviewExternalSubtitleState.titleId === selectedOverviewTitleId
      ? selectedOverviewExternalSubtitleState.entries
      : [];
  const titleCatalogSort: TitleCatalogSortState =
    savedTitleCatalogSort ?? defaultTitleCatalogSortState;
  const effectiveTitleCatalogSort = React.useMemo<TitleCatalogSortState>(() => {
    if (effectiveViewMode === "graph") {
      return defaultTitleCatalogSortState;
    }
    if (titleCatalogSort.key === "name") {
      return titleCatalogSort;
    }
    const columnKey = titleCatalogSort.key as TitleTableColumnKey;
    // The poster view has no columns: it sorts by any supported key.
    if (
      !isTitleTableColumnSupportedForView(columnKey, view) ||
      (effectiveViewMode !== "poster" &&
        visibleTitleTableColumns[columnKey] !== true)
    ) {
      return defaultTitleCatalogSortState;
    }
    return titleCatalogSort;
  }, [effectiveViewMode, titleCatalogSort, view, visibleTitleTableColumns]);
  const titleCatalogPageSize =
    effectiveViewMode === "graph" ? 10_000 : TITLE_CATALOG_PAGE_SIZE;
  const titleCatalogProjection = React.useMemo(
    () =>
      effectiveViewMode === "graph"
        ? titleCatalogProjectionForGraph()
        : {
            ...titleCatalogProjectionForTable({
              facet: activeFacet,
              visibleColumns:
                effectiveViewMode === "poster" ? {} : visibleTitleTableColumns,
              sort: effectiveTitleCatalogSort,
            }),
            includeSettings: effectiveViewMode !== "poster",
          },
    [
      activeFacet,
      effectiveTitleCatalogSort,
      effectiveViewMode,
      visibleTitleTableColumns,
    ],
  );
  const [bulkActionBusy, setBulkActionBusy] = React.useState(false);
  const [bulkEditDialogOpen, setBulkEditDialogOpen] = React.useState(false);
  const shouldLoadMediaSettings =
    shouldLoadMediaSettingsForSection || bulkEditDialogOpen;
  const [libraries, setLibraries] = React.useState<LibraryRecord[]>([]);
  const [librariesFacet, setLibrariesFacet] = React.useState<Facet | null>(
    null,
  );
  const effectiveLibraryScanTargetId = React.useMemo(() => {
    const explicitSelectedLibraryIds = selectedLibraryIds.filter(
      (libraryId) => libraryId !== ALL_LIBRARIES_VALUE,
    );
    const selectedLibraryId = singleSelectedLibraryId(
      explicitSelectedLibraryIds,
    );
    if (selectedLibraryId) {
      return selectedLibraryId;
    }
    return explicitSelectedLibraryIds.length === 0 && libraries.length === 1
      ? (libraries[0]?.id ?? null)
      : null;
  }, [libraries, selectedLibraryIds]);
  const activeTargetLibraryScanSession = effectiveLibraryScanTargetId
    ? getActiveSession(activeFacet, effectiveLibraryScanTargetId)
    : null;
  const activeLibraryScanUiState = effectiveLibraryScanTargetId
    ? libraryScanUiStateByLibraryId[effectiveLibraryScanTargetId]
    : undefined;
  const relevantActiveLibraryScanSessions = React.useMemo(
    () =>
      activeLibraryScanSessionsForSelection(
        libraryScanSessions,
        activeFacet,
        selectedLibraryIds.filter(
          (libraryId) => libraryId !== ALL_LIBRARIES_VALUE,
        ),
      ),
    [activeFacet, libraryScanSessions, selectedLibraryIds],
  );
  const [librariesLoading, setLibrariesLoading] = React.useState(false);
  React.useEffect(() => {
    if (librariesFacet !== activeFacet) {
      return;
    }
    const explicitLibraryIds = selectedLibraryIds.filter(
      (libraryId) => libraryId !== ALL_LIBRARIES_VALUE,
    );
    const eligibleLibraryIds = new Set(
      explicitLibraryIds.length > 0
        ? explicitLibraryIds
        : libraries.map((library) => library.id),
    );
    const validRootFolderIds = new Set(
      libraries
        .filter((library) => eligibleLibraryIds.has(library.id))
        .flatMap((library) => library.roots.map((root) => root.id)),
    );
    setAdvancedTitleFilters((current) => {
      const rootFolderIds = current.rootFolderIds.filter((rootFolderId) =>
        validRootFolderIds.has(rootFolderId),
      );
      return rootFolderIds.length === current.rootFolderIds.length
        ? current
        : { ...current, rootFolderIds };
    });
  }, [
    activeFacet,
    libraries,
    librariesFacet,
    selectedLibraryIds,
    setAdvancedTitleFilters,
  ]);
  const [libraryDownloadClients, setLibraryDownloadClients] = React.useState<
    DownloadClientRecord[]
  >([]);
  const [libraryDownloadClientsLoading, setLibraryDownloadClientsLoading] =
    React.useState(false);
  const [libraryIndexers, setLibraryIndexers] = React.useState<
    RoutingIndexer[]
  >([]);
  // Starts as loading so the routing section shows no load error before the
  // first request has been made.
  const [libraryIndexersLoading, setLibraryIndexersLoading] =
    React.useState(true);
  // True only once the list has loaded; a library's routing is neither shown
  // nor saved from a list that failed to load.
  const [libraryIndexersLoaded, setLibraryIndexersLoaded] =
    React.useState(false);
  const [catalogBootstrapState, setCatalogBootstrapState] =
    React.useState<CatalogBootstrapState>({
      key: "",
      phase: "resolving",
      error: null,
    });
  const catalogBootstrapInFlightKeyRef = React.useRef<string | null>(null);
  const catalogDependentRequestsAllowedRef = React.useRef(false);
  const [rootValidationLibraries, setRootValidationLibraries] = React.useState<
    LibraryRecord[]
  >([]);
  const [rootValidationLibrariesLoading, setRootValidationLibrariesLoading] =
    React.useState(false);
  const [, setInvalidRootLibraryIds] = React.useState<string[]>([]);
  const [invalidRootPathsByLibraryId, setInvalidRootPathsByLibraryId] =
    React.useState<Record<string, string[]>>({});
  const [rootValidationUnavailable, setRootValidationUnavailable] =
    React.useState(false);
  const [, setValidatedRootFolderSnapshotKey] = React.useState<string | null>(
    null,
  );
  const [librarySettingsSaving, setLibrarySettingsSaving] =
    React.useState(false);
  const rootFolderValidationSnapshot = React.useMemo(() => {
    if (
      !isMediaView ||
      librariesLoading ||
      contentSettingsSection !== "library"
    ) {
      return null;
    }

    const explicitSelectedLibraryIds = selectedLibraryIds.filter(
      (libraryId) => libraryId !== ALL_LIBRARIES_VALUE,
    );
    const selectedLibraryIdSet =
      explicitSelectedLibraryIds.length > 0
        ? new Set(explicitSelectedLibraryIds)
        : null;
    const relevantLibraries = libraries.filter((library) =>
      selectedLibraryIdSet ? selectedLibraryIdSet.has(library.id) : true,
    );
    const librariesWithConfiguredRoots = relevantLibraries.filter((library) =>
      library.roots.some((root) => root.path.trim().length > 0),
    );
    const key = librariesWithConfiguredRoots
      .map((library) => {
        const rootsKey = library.roots
          .map((root) => root.path.trim())
          .filter((path) => path.length > 0)
          .sort()
          .join("\u001f");
        return `${library.id}:${rootsKey}`;
      })
      .sort()
      .join("\u001e");

    return { key, librariesWithConfiguredRoots };
  }, [
    contentSettingsSection,
    isMediaView,
    libraries,
    librariesLoading,
    selectedLibraryIds,
  ]);
  const activeCatalogQueryRef = React.useRef("");
  const interactiveSearchAbortRef = React.useRef<AbortController | null>(null);
  const activeCatalogListFiltersRef = React.useRef<ActiveCatalogListFilters>({
    facet: activeFacet,
    query: "",
    libraryIds: [],
    serverFiltered: false,
  });
  const catalogTitleRequestSeqRef = React.useRef(0);
  const catalogBootstrapRequestSeqRef = React.useRef(0);
  const catalogPageLoadInFlightRef = React.useRef(false);
  const [catalogPageRequestGate] = React.useState(createCatalogPageRequestGate);
  const [catalogPageError, setCatalogPageError] = React.useState<string | null>(
    null,
  );
  const catalogQueryKeyRef = React.useRef("");
  const libraryScanTitleRefreshRef = React.useRef<{
    key: string;
    refreshedAt: number;
    sessionIds: string[];
  }>({ key: "", refreshedAt: 0, sessionIds: [] });
  const latestCriticalMutationEpochRef = React.useRef(0);
  const selectedPanelHydrationKeyRef = React.useRef<string | null>(null);
  const skipNextCatalogOverviewReloadRef = React.useRef(false);
  const [catalogPaginationState, setCatalogPaginationState] =
    React.useState<TitleCatalogState>(emptyTitleCatalogState);
  const [catalogBulkLoadedCount, setCatalogBulkLoadedCount] = React.useState(0);
  const catalogBulkGenerationRef = React.useRef(0);
  React.useEffect(() => {
    setCatalogBulkLoadedCount(0);
    return () => {
      catalogBulkGenerationRef.current += 1;
    };
  }, [effectiveViewMode, activeFacet, authorizationSignature]);

  React.useEffect(() => {
    catalogQueryKeyRef.current = catalogPaginationState.queryKey;
  }, [catalogPaginationState.queryKey]);

  React.useEffect(() => {
    return () => {
      interactiveSearchAbortRef.current?.abort();
      interactiveSearchAbortRef.current = null;
    };
  }, []);

  const {
    titleNameForQueue,
    setTitleNameForQueue,
    monitoredForQueue,
    setMonitoredForQueue,
    seasonFoldersForQueue,
    setSeasonFoldersForQueue,
    minAvailabilityForQueue,
    setMinAvailabilityForQueue,
  } = useQueueFormState();

  const {
    monitoredTitles,
    setMonitoredTitles,
    titleLoading,
    setTitleLoading,
    titleStatus,
    setTitleStatus,
    titleToDelete,
    setTitleToDelete,
    deleteFilesOnDisk,
    setDeleteFilesOnDisk,
    deleteTitleLoadingById,
    setDeleteTitleLoadingById,
  } = useTitleManagementState();
  const [titleContextTitles, setTitleContextTitles] = React.useState<
    TitleRecord[]
  >([]);
  const [
    selectedOverviewPrimaryMovieFileUpdatingId,
    setSelectedOverviewPrimaryMovieFileUpdatingId,
  ] = React.useState<string | null>(null);
  const mergeTitleContextTitles = React.useCallback(
    (incomingTitles: TitleRecord[]) => {
      const activeFacetTitles = incomingTitles.filter(
        (title) =>
          title.facet === activeFacet &&
          !pendingDeletedTitleIdsRef.current.has(title.id),
      );
      if (activeFacetTitles.length === 0) {
        return;
      }
      setTitleContextTitles((current) =>
        appendCatalogTitlesPreservingImages(
          current.filter((title) => title.facet === activeFacet),
          activeFacetTitles,
        ),
      );
    },
    [activeFacet],
  );
  const libraryScanInProgress = isLibraryScanTargetBusy(
    libraryScanUiStateByLibraryId,
    effectiveLibraryScanTargetId,
    activeTargetLibraryScanSession,
    getSessionById,
  );
  const catalogBootstrapKey = `${activeFacet}:${selectedLibraryIds.join(",")}`;
  const catalogSurfaceState =
    shouldLoadCatalogTitles && catalogBootstrapState.key === catalogBootstrapKey
      ? catalogBootstrapState
      : {
          key: catalogBootstrapKey,
          phase: "resolving" as const,
          error: null,
        };
  const catalogInitialLoadComplete =
    shouldLoadCatalogTitles && catalogSurfaceState.phase !== "resolving";
  const catalogBootstrapLoading =
    shouldLoadCatalogTitles && catalogSurfaceState.phase === "resolving";
  const catalogSurfaceAllowsDependentRequests =
    shouldLoadCatalogTitles &&
    (catalogSurfaceState.phase === "content" ||
      catalogSurfaceState.phase === "empty");
  catalogDependentRequestsAllowedRef.current =
    catalogSurfaceAllowsDependentRequests;
  // The sidebar waits for the viewer and library scope only, never for the
  // title grid, so both requests run side by side.
  // The opening default may change the libraries in view, so the sidebar and
  // the title grid both wait until it is decided.
  const catalogFiltersSettled = catalogSavedFilters.settled;
  React.useEffect(() => {
    if (!catalogFiltersSettled) return;
    if (librariesLoading || librariesFacet !== activeFacet) return;
    const gate = catalogDiscoveryGate.current;
    void refreshCatalogDiscovery();
    return () => {
      gate.invalidate();
    };
  }, [
    activeFacet,
    authorizationSignature,
    catalogFiltersSettled,
    librariesFacet,
    librariesLoading,
    refreshCatalogDiscovery,
  ]);
  React.useEffect(() => {
    if (!catalogSurfaceAllowsDependentRequests) {
      return;
    }

    void refreshTitleCatalogFilterOptions();
  }, [catalogSurfaceAllowsDependentRequests, refreshTitleCatalogFilterOptions]);
  const retryCatalogBootstrap = React.useCallback(() => {
    catalogBootstrapRequestSeqRef.current += 1;
    catalogBootstrapInFlightKeyRef.current = null;
    setCatalogBootstrapState({
      key: "",
      phase: "resolving",
      error: null,
    });
  }, []);
  const titleDeletePreviewVariables = React.useMemo(
    () =>
      titleToDelete && deleteFilesOnDisk ? { titleId: titleToDelete.id } : null,
    [deleteFilesOnDisk, titleToDelete],
  );
  const {
    preview: titleDeletePreview,
    loading: titleDeletePreviewLoading,
    error: titleDeletePreviewError,
    errorReason: titleDeletePreviewErrorReason,
  } = useDeletePreview(
    deleteTitlePreviewQuery,
    "deleteTitlePreview",
    titleDeletePreviewVariables,
    titleToDelete !== null && deleteFilesOnDisk,
  );
  const effectiveTitleQuickFilters = React.useMemo<TitleQuickFilters>(
    () => ({
      ...titleQuickFilters,
      continuing:
        activeFacet === "MOVIE" ? false : titleQuickFilters.continuing,
      ended: activeFacet === "MOVIE" ? false : titleQuickFilters.ended,
    }),
    [activeFacet, titleQuickFilters],
  );
  const libraryNameById = React.useMemo(
    () => new Map(libraries.map((library) => [library.id, library.name])),
    [libraries],
  );
  const librarySlugById = React.useMemo(
    () => new Map(libraries.map((library) => [library.id, library.slug])),
    [libraries],
  );
  const catalogSourceTitlesWithLibraries = React.useMemo(
    () =>
      monitoredTitles.map((title) => {
        const libraryName =
          title.libraryName ??
          libraryNameById.get(title.libraryId) ??
          title.libraryId;
        const librarySlug =
          title.librarySlug ?? librarySlugById.get(title.libraryId) ?? null;
        return title.libraryName === libraryName &&
          title.librarySlug === librarySlug
          ? title
          : { ...title, libraryName, librarySlug };
      }),
    [libraryNameById, librarySlugById, monitoredTitles],
  );
  const titleContextSourceTitles = React.useMemo(
    () =>
      titleContextTitles
        .filter(
          (title) =>
            title.facet === activeFacet &&
            !pendingDeletedTitleIds.has(title.id),
        )
        .map((title) => {
          const libraryName =
            title.libraryName ??
            libraryNameById.get(title.libraryId) ??
            title.libraryId;
          const librarySlug =
            title.librarySlug ?? librarySlugById.get(title.libraryId) ?? null;
          return title.libraryName === libraryName &&
            title.librarySlug === librarySlug
            ? title
            : { ...title, libraryName, librarySlug };
        }),
    [
      activeFacet,
      libraryNameById,
      librarySlugById,
      pendingDeletedTitleIds,
      titleContextTitles,
    ],
  );
  const titleQuickFilterCounts = catalogPaginationState.filterCounts;
  React.useEffect(() => {
    if (pendingDeletedTitleIds.size === 0) {
      return;
    }
    setTitleContextTitles((current) =>
      current.filter((title) => !pendingDeletedTitleIds.has(title.id)),
    );
  }, [pendingDeletedTitleIds]);
  const visibleTitles = React.useMemo(
    () =>
      filterTitlesByQuickFilters(
        catalogSourceTitlesWithLibraries.filter(
          (title) =>
            title.facet === activeFacet &&
            !pendingDeletedTitleIds.has(title.id),
        ),
        effectiveTitleQuickFilters,
      ),
    [
      activeFacet,
      catalogSourceTitlesWithLibraries,
      effectiveTitleQuickFilters,
      pendingDeletedTitleIds,
    ],
  );
  const selectedTitles = React.useMemo(
    () => visibleTitles.filter((title) => selectedTitleIds.has(title.id)),
    [selectedTitleIds, visibleTitles],
  );
  const editDialogTitles = selectedTitles;
  const selectedTitleLibraryIds = React.useMemo(
    () => Array.from(new Set(selectedTitles.map((title) => title.libraryId))),
    [selectedTitles],
  );
  // Renaming rewrites files on disk, so it needs manage rights on every library
  // the selection touches, not just on one of them.
  const canRenameSelectedTitles = React.useMemo(
    () =>
      selectedTitleLibraryIds.length > 0 &&
      selectedTitleLibraryIds.every((libraryId) =>
        canManageTitlesInLibrary(libraryId),
      ),
    [canManageTitlesInLibrary, selectedTitleLibraryIds],
  );
  // Moving rewrites files on disk, so it needs the same rights as renaming.
  // A move plans against one library's roots, so the action is offered only
  // while the selection sits in a single library.
  const canMoveSelectedTitles =
    canRenameSelectedTitles && selectedTitleLibraryIds.length === 1;
  const [bulkMoveDialogOpen, setBulkMoveDialogOpen] = React.useState(false);
  const bulkMoveLibraries = React.useMemo(
    () =>
      libraries.map((library) => ({
        id: library.id,
        name: library.name,
        roots: library.roots,
      })),
    [libraries],
  );
  const bulkMoveTitles = React.useMemo(
    () =>
      editDialogTitles.map((title) => ({
        id: title.id,
        name: title.name,
        libraryId: title.libraryId,
        libraryName: title.libraryName ?? null,
        rootFolderId: title.rootFolderId ?? null,
        rootFolderPath: title.rootFolderPath ?? null,
      })),
    [editDialogTitles],
  );

  const saveCatalogPageScroll = useOverviewWindowScrollRestoration({
    enabled: shouldLoadCatalogTitles && effectiveViewMode === "poster",
    ready: !titleLoading && visibleTitles.length > 0,
    openTitleId: routeOverviewTitleId,
    titleShowing: routeOverviewPending || selectedOverviewTitleId !== null,
    storageKeySuffix: "window",
    // Narrow screens scroll the page instead of the grid.
    anchorAttribute: "data-catalog-title-id",
    anchorRootSelector: "[data-catalog-poster-grid='true']",
  });

  React.useLayoutEffect(() => {
    if (
      !shouldLoadCatalogTitles ||
      effectiveViewMode === "poster" ||
      typeof window === "undefined"
    ) {
      return;
    }

    window.scrollTo({ top: 0, left: 0, behavior: "auto" });
  }, [effectiveViewMode, shouldLoadCatalogTitles]);

  React.useEffect(() => {
    setSelectedTitleIds(new Set());
    setSelectedOverviewTitleId(null);
    setTitleContextTitles([]);
  }, [activeFacet]);

  // The route (slug deep link / in-app navigation) is the source of truth for
  // which title is selected in the list. Mirror it into local selection state
  // so the inline overview pane reflects the URL on load and live navigation.
  React.useEffect(() => {
    if (routeOverviewPending && !routeOverviewTitleId) {
      return;
    }
    selectedOverviewTitleIdRef.current = routeOverviewTitleId;
    setSelectedOverviewTitleId(routeOverviewTitleId);
  }, [routeOverviewPending, routeOverviewTitleId]);

  React.useEffect(() => {
    selectedOverviewTitleIdRef.current = selectedOverviewTitleId;
    setSelectedOverviewDetailTitle((current) =>
      current?.id === selectedOverviewTitleId ? current : null,
    );
  }, [selectedOverviewTitleId]);

  React.useEffect(() => {
    if (!selectedOverviewTitleId) {
      return;
    }
    const selectedCatalogTitle = visibleTitles.find(
      (title) => title.id === selectedOverviewTitleId,
    );
    if (!selectedCatalogTitle) {
      return;
    }
    setSelectedOverviewDetailTitle((current) =>
      current?.id === selectedOverviewTitleId ? current : selectedCatalogTitle,
    );
  }, [selectedOverviewTitleId, visibleTitles]);

  React.useEffect(() => {
    const visibleTitleIds = new Set(visibleTitles.map((title) => title.id));
    setSelectedTitleIds((current) => {
      let changed = false;
      const next = new Set<string>();
      current.forEach((id) => {
        if (visibleTitleIds.has(id)) {
          next.add(id);
        } else {
          changed = true;
        }
      });
      return changed ? next : current;
    });
  }, [visibleTitles]);

  React.useEffect(() => {
    if (!shouldLoadCatalogTitles || contentSettingsSection !== "overview") {
      setSelectedOverviewTitleId((current) =>
        current === null ? current : null,
      );
      return;
    }

    setSelectedOverviewTitleId((current) => {
      if (current && current === routeOverviewTitleId) {
        return current;
      }
      return current &&
        titleContextSourceTitles.some((title) => title.id === current)
        ? current
        : null;
    });
  }, [
    contentSettingsSection,
    routeOverviewTitleId,
    shouldLoadCatalogTitles,
    titleContextSourceTitles,
  ]);

  React.useEffect(() => {
    activeCatalogQueryRef.current = debouncedTitleFilter;
  }, [debouncedTitleFilter]);

  React.useEffect(() => {
    if (
      effectiveViewMode === "compact" &&
      shouldLoadCatalogTitles &&
      contentSettingsSection === "overview"
    ) {
      return;
    }
    setSelectedTitleIds((current) =>
      current.size === 0 ? current : new Set(),
    );
  }, [
    contentSettingsSection,
    effectiveViewMode,
    shouldLoadCatalogTitles,
    view,
  ]);

  React.useEffect(() => {
    const visibleIdSet = new Set(visibleTitles.map((title) => title.id));
    setSelectedTitleIds((current) => {
      if (current.size === 0) {
        return current;
      }
      const next = new Set(
        [...current].filter((titleId) => visibleIdSet.has(titleId)),
      );
      return sameIdSet(current, next) ? current : next;
    });
  }, [visibleTitles]);

  const {
    moviesPath,
    setMoviesPath,
    seriesPath,
    setSeriesPath,
    saveSetting,
    mediaSettingsLoading,
    mediaSettingsSaving,
    qualityProfiles,
    qualityProfileEntries,
    qualityProfileParseError,
    globalScoringPersona,
    categoryQualityProfileOverrides,
    categoryRequiredAudioLanguages,
    saveCategoryRequiredAudioLanguages,
    categoryAudioLanguagePreferences,
    saveCategoryAudioLanguagePreferences,
    categoryPersonaSelections,
    categoryFolderTemplates,
    setCategoryFolderTemplates,
    categorySeasonFolderTemplates,
    setCategorySeasonFolderTemplates,
    categoryUseSeasonFolders,
    setCategoryUseSeasonFolders,
    categorySpecialsFolderTemplates,
    setCategorySpecialsFolderTemplates,
    categoryRenameTemplates,
    setCategoryRenameTemplates,
    categoryRenameEnabled,
    setCategoryRenameEnabled,
    categoryRenameCollisionPolicies,
    setCategoryRenameCollisionPolicies,
    categoryRenameMissingMetadataPolicies,
    setCategoryRenameMissingMetadataPolicies,
    categoryFillerPolicies,
    setCategoryFillerPolicies,
    categoryRecapPolicies,
    setCategoryRecapPolicies,
    categoryMonitorSpecials,
    setCategoryMonitorSpecials,
    categoryInterSeasonMovies,
    setCategoryInterSeasonMovies,
    categoryMonitorFillerMovies,
    setCategoryMonitorFillerMovies,
    nfoWriteOnImport,
    setNfoWriteOnImport,
    plexmatchWriteOnImport,
    setPlexmatchWriteOnImport,
    afterFileDelete,
    setAfterFileDelete,
    importMode,
    setImportMode,
    setPermissionsLinux,
    setSetPermissionsLinux,
    fileChmod,
    setFileChmod,
    folderChmod,
    setFolderChmod,
    chownGroup,
    setChownGroup,
    localPathStyle,
    saveCategoryQualityProfileOverride,
    saveCategoryScoringPersonaOverride,
    updateCategoryMediaProfileSettings,
    refreshMediaSettings,
  } = useMediaSettings({
    activeQualityScopeId,
    view,
    canReadSettings: canManageLibrarySettings,
  });

  const contentSettingsLabel =
    view === "movies"
      ? t("settings.moviesSettings")
      : view === "series"
        ? t("settings.seriesSettings")
        : t("settings.animeSettings");
  const activeFacetLabel =
    activeFacet === "MOVIE"
      ? t("nav.movies")
      : activeFacet === "SERIES"
        ? t("nav.series")
        : t("nav.anime");
  const {
    downloadClients,
    activeScopeRouting,
    activeScopeRoutingOrder,
    downloadClientRoutingLoading,
    downloadClientRoutingSaving,
    hydrateDownloadClientRouting,
    updateDownloadClientRoutingForScope,
    moveDownloadClientInScope,
  } = useDownloadClientRouting({
    activeQualityScopeId,
  });
  const {
    indexers,
    activeScopeRouting: activeScopeIndexerRouting,
    activeScopeRoutingOrder: activeScopeIndexerRoutingOrder,
    indexerRoutingLoading,
    indexerRoutingSaving,
    hydrateIndexerRouting,
    setIndexerEnabledForScope,
    updateIndexerRoutingForScope,
    moveIndexerInScope,
  } = useIndexerRouting({
    activeQualityScopeId,
  });
  const [routingInitLoading, setRoutingInitLoading] = React.useState(false);

  const [ruleSets, setRuleSets] = React.useState<RuleSetRecord[]>([]);
  const [rulesLoading, setRulesLoading] = React.useState(true);
  const [rulesSaving, setRulesSaving] = React.useState(false);
  const libraryScanNotice = activeLibraryScanUiState?.notice ?? null;
  const libraryScanSummary = activeLibraryScanUiState?.summary ?? null;
  const [titleMonitoringLoadingById, setTitleMonitoringLoadingById] =
    React.useState<Record<string, boolean>>({});

  React.useEffect(() => {
    setLibraryScanUiStateByLibraryId((current) => {
      let next = current;
      for (const [libraryId, state] of Object.entries(current)) {
        if (!state.sessionId) {
          continue;
        }
        const session = getSessionById(state.sessionId);
        if (
          !session ||
          (session.status !== "COMPLETED" &&
            session.status !== "WARNING" &&
            session.status !== "FAILED" &&
            session.status !== "CANCELED")
        ) {
          continue;
        }
        if (next === current) {
          next = { ...current };
        }
        next[libraryId] = {
          ...state,
          loading: false,
          sessionId: null,
          summary: session.summary ?? state.summary,
        };
      }
      return next;
    });
  }, [getSessionById, libraryScanSessions]);

  React.useEffect(() => {
    const unreconciledSessionIds = new Set(
      Object.values(libraryScanUiStateByLibraryId)
        .map((state) => state.sessionId)
        .filter(
          (sessionId): sessionId is string =>
            sessionId !== null && !getSessionById(sessionId),
        ),
    );

    for (const [sessionId, timers] of libraryScanReconcileTimersRef.current) {
      if (unreconciledSessionIds.has(sessionId)) {
        continue;
      }
      timers.refreshTimers.forEach((timer) => window.clearTimeout(timer));
      window.clearTimeout(timers.releaseTimer);
      libraryScanReconcileTimersRef.current.delete(sessionId);
    }

    for (const sessionId of unreconciledSessionIds) {
      if (libraryScanReconcileTimersRef.current.has(sessionId)) {
        continue;
      }
      const refreshTimers = [0, 400, 1_200].map((delayMs) =>
        window.setTimeout(() => {
          void refreshLibraryScanSessions().catch((error) => {
            console.error(
              `[library-scan] failed to reconcile started scan session ${sessionId}:`,
              error,
            );
          });
        }, delayMs),
      );
      const releaseTimer = window.setTimeout(() => {
        setLibraryScanUiStateByLibraryId((current) =>
          Object.fromEntries(
            Object.entries(current).map(([libraryId, state]) => [
              libraryId,
              state.sessionId === sessionId
                ? { ...state, loading: false, sessionId: null }
                : state,
            ]),
          ),
        );
        libraryScanReconcileTimersRef.current.delete(sessionId);
      }, 4_000);
      libraryScanReconcileTimersRef.current.set(sessionId, {
        refreshTimers,
        releaseTimer,
      });
    }
  }, [
    getSessionById,
    libraryScanUiStateByLibraryId,
    refreshLibraryScanSessions,
  ]);

  React.useEffect(
    () => () => {
      for (const timers of libraryScanReconcileTimersRef.current.values()) {
        timers.refreshTimers.forEach((timer) => window.clearTimeout(timer));
        window.clearTimeout(timers.releaseTimer);
      }
      libraryScanReconcileTimersRef.current.clear();
    },
    [],
  );

  const refreshRuleSets = React.useCallback(async () => {
    setRulesLoading(true);
    try {
      const { data, error } = await client.query(ruleSetsQuery, {}).toPromise();
      if (error) throw error;
      setRuleSets(data.ruleSets || []);
    } catch {
      // silent — rules panel is non-critical
    } finally {
      setRulesLoading(false);
    }
  }, [client]);

  const onToggleRuleFacet = React.useCallback(
    async (ruleSetId: string, enabled: boolean) => {
      const rule = ruleSets.find((r) => r.id === ruleSetId);
      if (!rule) return;

      const nextFacets = enabled
        ? [...rule.appliedFacets, activeFacet]
        : rule.appliedFacets.filter((f) => f !== activeFacet);

      setRulesSaving(true);
      try {
        const { error } = await client
          .mutation(updateRuleSetMutation, {
            input: {
              id: ruleSetId,
              appliedFacets: nextFacets,
            },
          })
          .toPromise();
        if (error) throw error;
        setGlobalStatus(
          t("status.ruleToggled", {
            name: rule.name,
            state: enabled ? t("label.enabled") : t("label.disabled"),
          }),
        );
        await refreshRuleSets();
      } catch (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.failedToUpdate"), t),
          { level: "ERROR" },
        );
      } finally {
        setRulesSaving(false);
      }
    },
    [activeFacet, client, refreshRuleSets, ruleSets, setGlobalStatus, t],
  );
  // The loaders outlive renders; read the current reporter through a ref.
  const reportSummaryFailure = React.useRef((_error: unknown) => {});
  React.useEffect(() => {
    reportSummaryFailure.current = (error: unknown) =>
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
        { level: "ERROR" },
      );
  }, [setGlobalStatus, t]);
  const summaryLoaders = React.useMemo(
    () => ({
      counts: createCatalogSummaryLoader((error) => {
        console.error("[catalog-counts] refresh failed:", error);
        reportSummaryFailure.current(error);
      }),
      bytes: createCatalogSummaryLoader((error) => {
        console.error("[catalog-bytes] refresh failed:", error);
        reportSummaryFailure.current(error);
      }),
    }),
    [],
  );
  const summaryScopesRef = React.useRef({
    counts: "",
    countsReady: false,
  });
  React.useEffect(() => {
    if (!shouldLoadCatalogTitles) return;
    summaryLoaders.counts.activate();
    summaryLoaders.bytes.activate();
    summaryScopesRef.current = { counts: "", countsReady: false };
    return () => {
      summaryLoaders.counts.dispose();
      summaryLoaders.bytes.dispose();
    };
  }, [client, authorizationSignature, shouldLoadCatalogTitles, summaryLoaders]);

  const refreshCatalogSummaries = React.useCallback(
    (
      query: string,
      libraryIds: string[],
      advancedFilters: TitleCatalogAdvancedFilters,
      invalidate = false,
    ) => {
      const {
        facet,
        filter,
        libraryIds: scopedIds,
      } = buildTitleCatalogQueryVariables({
        facet: activeFacet,
        libraryIds,
        query,
        filters: effectiveTitleQuickFilters,
        advancedFilters,
        sort: defaultTitleCatalogSortState,
        limit: 0,
        offset: 0,
      });
      const countVariables = {
        facet,
        libraryIds: [...(scopedIds ?? [])].sort(),
        query,
        filter,
      };
      const countKey = JSON.stringify(countVariables);
      // A new scope keeps the previous counts on screen until its own counts
      // land; the loader drops a superseded scope's late result.
      if (summaryScopesRef.current.counts !== countKey) {
        summaryScopesRef.current.counts = countKey;
        summaryScopesRef.current.countsReady = false;
      }
      void summaryLoaders.counts.run(
        countKey,
        async () => {
          const { data, error } = await client
            .query(titleCatalogCountsQuery, countVariables, {
              requestPolicy: "network-only",
            })
            .toPromise();
          if (error) throw error;
          const page = data?.titles;
          if (!page) throw new Error("Missing catalog counts");
          return () => {
            summaryScopesRef.current.countsReady = true;
            setCatalogPaginationState((current) => ({
              ...current,
              totalCount: page.totalCount,
              filterCounts: titleCatalogFilterCountsFromPage(page),
            }));
            setTitleStatus(
              t("title.statusTemplate", { count: page.totalCount }),
            );
          };
        },
        invalidate,
      );
      if (effectiveViewMode === "graph") return;
      void summaryLoaders.bytes.run(
        countKey,
        async () => {
          const { data, error } = await client
            .query(titleCatalogManagedBytesQuery, countVariables, {
              requestPolicy: "network-only",
            })
            .toPromise();
          if (error) throw error;
          if (!data?.titles) throw new Error("Missing catalog size");
          return () =>
            setCatalogPaginationState((current) => ({
              ...current,
              managedBytes: data.titles.managedBytes,
            }));
        },
        invalidate,
      );
    },
    [
      activeFacet,
      client,
      effectiveTitleQuickFilters,
      setTitleStatus,
      summaryLoaders,
      effectiveViewMode,
      t,
    ],
  );

  const reloadTitles = React.useCallback(
    async (
      queryOverride?: string,
      libraryIdsOverride?: string[],
      options: CatalogReloadOptions = {},
    ): Promise<TitleRecord[] | null> => {
      const isInitial = options.mode === "initial";
      if (isInitial) {
        setTitleLoading(true);
        setTitleStatus(t("title.loading"));
      }
      const query = (queryOverride ?? activeCatalogQueryRef.current).trim();
      const libraryIds = libraryIdsOverride ?? selectedLibraryIds;
      const advancedFilters =
        options.advancedFilters ?? effectiveAdvancedTitleFilters;
      const queryKey = titleCatalogQueryKey({
        facet: activeFacet,
        query,
        libraryIds,
        filters: effectiveTitleQuickFilters,
        advancedFilters,
        sort: effectiveTitleCatalogSort,
        projection: titleCatalogProjection,
      });
      activeCatalogListFiltersRef.current = buildActiveCatalogListFilters(
        activeFacet,
        query,
        libraryIds,
        titleCatalogFilterInput(effectiveTitleQuickFilters, advancedFilters) !==
          null,
      );
      const requestSeq = ++catalogTitleRequestSeqRef.current;
      setCatalogBulkLoadedCount(0);
      catalogPageRequestGate.reset();
      setCatalogPageError(null);
      catalogPageLoadInFlightRef.current = true;
      catalogQueryKeyRef.current = queryKey;
      if (isInitial) {
        setCatalogPaginationState((current) => ({
          ...current,
          queryKey,
          hasMore: false,
          nextOffset: 0,
          loadingMore: false,
        }));
      }

      refreshCatalogSummaries(
        query,
        libraryIds,
        advancedFilters,
        options.mode === undefined,
      );
      try {
        markCatalogTiming("request-dispatch");
        const { data, error } = await client
          .query(
            buildTitlesQuery(titleCatalogProjection, {
              includeAggregates: false,
            }),
            buildTitleCatalogQueryVariables({
              facet: activeFacet,
              libraryIds,
              query,
              filters: effectiveTitleQuickFilters,
              advancedFilters,
              sort: effectiveTitleCatalogSort,
              limit: titleCatalogPageSize,
              offset: 0,
            }),
            { requestPolicy: "network-only" },
          )
          .toPromise();
        markCatalogTiming("response-received");
        if (error) {
          throw error;
        }
        if (
          requestSeq !== catalogTitleRequestSeqRef.current ||
          catalogQueryKeyRef.current !== queryKey
        ) {
          return null;
        }

        const page = data?.titles ?? {};
        const nextTitles = (page.items ?? []) as TitleRecord[];
        setMonitoredTitles((current) =>
          mergeCatalogTitlesPreservingImages(current, nextTitles),
        );
        setCatalogPaginationState((current) => ({
          ...current,
          queryKey,
          hasMore: Boolean(page.hasMore),
          nextOffset: nextTitles.length,
          loadingMore: false,
        }));
        if (isInitial && !summaryScopesRef.current.countsReady) {
          setTitleStatus(
            t("title.statusTemplate", { count: nextTitles.length }),
          );
        }
        markCatalogTiming("page-commit");
        return nextTitles;
      } catch (error) {
        if (requestSeq !== catalogTitleRequestSeqRef.current) {
          return null;
        }
        if (isInitial) {
          setTitleStatus(
            userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
          );
        } else {
          console.error("[title-catalog] background refresh failed:", error);
        }
        return null;
      } finally {
        if (requestSeq === catalogTitleRequestSeqRef.current) {
          catalogPageLoadInFlightRef.current = false;
          if (isInitial) {
            setTitleLoading(false);
          }
        }
      }
    },
    [
      catalogPageRequestGate,
      activeFacet,
      client,
      effectiveAdvancedTitleFilters,
      effectiveTitleQuickFilters,
      effectiveTitleCatalogSort,
      selectedLibraryIds,
      setMonitoredTitles,
      setTitleLoading,
      setTitleStatus,
      t,
      titleCatalogProjection,
      refreshCatalogSummaries,
      titleCatalogPageSize,
    ],
  );

  React.useEffect(() => {
    reloadCatalogForAdvancedFiltersRef.current = (advancedFilters) => {
      void reloadTitles(undefined, undefined, {
        advancedFilters,
        mode: "background",
      });
    };
    return () => {
      reloadCatalogForAdvancedFiltersRef.current = null;
    };
  }, [reloadTitles]);

  const refreshTitles = React.useCallback(
    async (query?: string) => {
      await reloadTitles(query ?? titleFilter);
    },
    [reloadTitles, titleFilter],
  );

  const handleCatalogDiscoveryAction = React.useCallback(
    async (item: CatalogDiscoveryItem) => {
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
        const { data, error } = await client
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
        if (error) {
          throw error;
        }
        const detailItem =
          (data?.discoveryItemDetail as
            CatalogDiscoveryItem | null | undefined) ?? item;
        const detailFacet = itemFacet(detailItem);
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
        const target = {
          result: metadataResultForDiscoveryItem(detailItem),
          facet: detailFacet,
        };
        if (canManageDetailFacet) {
          setAddDiscoveryDialogTarget(target);
        } else {
          setRequestDiscoveryDialogTarget(target);
        }
      } catch (caught) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(caught, t("status.apiError"), t),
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

  const loadMoreCatalogTitles = React.useCallback(async () => {
    if (
      !shouldLoadCatalogTitles ||
      !catalogPaginationState.hasMore ||
      catalogPaginationState.loadingMore ||
      catalogPageRequestGate.paused ||
      catalogPageLoadInFlightRef.current
    ) {
      return;
    }

    const requestSeq = catalogTitleRequestSeqRef.current;
    const query = activeCatalogQueryRef.current.trim();
    const queryKey = titleCatalogQueryKey({
      facet: activeFacet,
      query,
      libraryIds: selectedLibraryIds,
      filters: effectiveTitleQuickFilters,
      advancedFilters: effectiveAdvancedTitleFilters,
      sort: effectiveTitleCatalogSort,
      projection: titleCatalogProjection,
    });
    if (catalogPaginationState.queryKey !== queryKey) {
      return;
    }
    const offset = catalogPaginationState.nextOffset;
    const bulkGeneration = catalogBulkGenerationRef.current;
    const isCurrent = () =>
      requestSeq === catalogTitleRequestSeqRef.current &&
      catalogQueryKeyRef.current === queryKey &&
      bulkGeneration === catalogBulkGenerationRef.current;
    if (effectiveViewMode === "graph") setCatalogBulkLoadedCount(offset);
    catalogPageLoadInFlightRef.current = true;
    setCatalogPaginationState((current) => ({ ...current, loadingMore: true }));

    try {
      const result = await catalogPageRequestGate.run(async () => {
        const loadPage = async (offset: number) => {
          const { data, error } = await client
            .query(
              buildTitlesQuery(titleCatalogProjection, {
                includeAggregates: false,
              }),
              buildTitleCatalogQueryVariables({
                facet: activeFacet,
                libraryIds: selectedLibraryIds,
                query,
                filters: effectiveTitleQuickFilters,
                advancedFilters: effectiveAdvancedTitleFilters,
                sort: effectiveTitleCatalogSort,
                limit: titleCatalogPageSize,
                offset,
              }),
              { requestPolicy: "network-only" },
            )
            .toPromise();
          if (error) throw error;
          if (!data?.titles) throw new Error(t("status.failedToLoad"));
          return {
            items: (data.titles.items ?? []) as TitleRecord[],
            hasMore: Boolean(data.titles.hasMore),
          };
        };
        if (effectiveViewMode !== "graph") return loadPage(offset);
        const items = await loadCatalogBulk({
          offset,
          pageSize: titleCatalogPageSize,
          isCurrent,
          loadPage,
          onProgress: setCatalogBulkLoadedCount,
        });
        return items ? { items, hasMore: false } : null;
      });
      if (!result) return;
      if (!isCurrent()) return;
      const page = result;
      const nextTitles = (page.items ?? []) as TitleRecord[];
      setMonitoredTitles((current) =>
        appendCatalogTitlesPreservingImages(current, nextTitles),
      );
      setCatalogPaginationState((current) => ({
        ...current,
        queryKey,
        hasMore: Boolean(page.hasMore),
        nextOffset: offset + nextTitles.length,
        loadingMore: false,
      }));
    } catch (error) {
      if (isCurrent()) {
        setCatalogPageError(
          userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
        );
      }
    } finally {
      if (
        requestSeq === catalogTitleRequestSeqRef.current &&
        catalogQueryKeyRef.current === queryKey
      ) {
        catalogPageLoadInFlightRef.current = false;
        setCatalogPaginationState((current) => ({
          ...current,
          loadingMore: false,
        }));
      }
    }
  }, [
    activeFacet,
    catalogPageRequestGate,
    catalogPaginationState.hasMore,
    catalogPaginationState.loadingMore,
    catalogPaginationState.nextOffset,
    catalogPaginationState.queryKey,
    client,
    effectiveViewMode,
    effectiveAdvancedTitleFilters,
    effectiveTitleQuickFilters,
    effectiveTitleCatalogSort,
    selectedLibraryIds,
    setMonitoredTitles,
    shouldLoadCatalogTitles,
    t,
    titleCatalogProjection,
    titleCatalogPageSize,
  ]);

  const retryCatalogPage = React.useCallback(async () => {
    if (catalogPageLoadInFlightRef.current) return;
    catalogPageRequestGate.reset();
    setCatalogPageError(null);
    await loadMoreCatalogTitles();
  }, [catalogPageRequestGate, loadMoreCatalogTitles]);

  const recordCriticalCatalogMutation = React.useCallback(() => {
    latestCriticalMutationEpochRef.current = reactiveRefreshEpoch();
  }, []);

  const clearDeletionFallbackTimers = React.useCallback(() => {
    for (const timer of deletionFallbackTimersRef.current) {
      clearTimeout(timer);
    }
    deletionFallbackTimersRef.current = [];
  }, []);

  const handleTitleDeletionJobSnapshot = React.useCallback(
    (run: JobRun | null) => {
      if (
        !run ||
        run.jobKey !== "TITLE_DELETION" ||
        !titleDeletionRunPending(deletionRunsRef.current, run.id) ||
        !isTerminalJobRunStatus(run.status)
      ) {
        return false;
      }

      deletionRunsRef.current = withSettledTitleDeletionRun(
        deletionRunsRef.current,
        run.id,
        titleDeletionFailedTitleIds(run),
      );
      if (titleDeletionRunsSettled(deletionRunsRef.current)) {
        clearDeletionFallbackTimers();
        // Only titles a run actually deleted leave the list. A title whose
        // deletion failed, or whose run did not report, shows again once the
        // pending filter is dropped.
        const deletedIds = deletedTitleIdsOfSettledRuns(
          deletionRunsRef.current,
          pendingDeletedTitleIdsRef.current,
        );
        deletionRunsRef.current = new Map();
        // Physically remove the deleted titles from the context overlay before
        // dropping the pending-id render filter, or the union with
        // titleContextTitles resurrects their cards after the delete completes.
        setTitleContextTitles((current) =>
          current.filter((title) => !deletedIds.has(title.id)),
        );
        setMonitoredTitles((current) =>
          current.filter((title) => !deletedIds.has(title.id)),
        );
        setPendingDeletedTitleIds(new Set());
      }
      // The deleted rows are already gone from the list; only the counts
      // still describe them.
      refreshCatalogSummaries(
        activeCatalogQueryRef.current.trim(),
        selectedLibraryIds,
        effectiveAdvancedTitleFilters,
        true,
      );
      return true;
    },
    [
      clearDeletionFallbackTimers,
      effectiveAdvancedTitleFilters,
      refreshCatalogSummaries,
      selectedLibraryIds,
      setMonitoredTitles,
    ],
  );

  const refreshTrackedDeletionJobs = React.useCallback(async () => {
    if (titleDeletionRunsSettled(deletionRunsRef.current)) {
      return;
    }

    try {
      const { data, error } = await client
        .query<{
          jobRuns?: unknown[];
        }>(
          jobRunsQuery,
          { jobKey: "TITLE_DELETION", limit: 10 },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (error) {
        throw error;
      }

      for (const rawRun of data?.jobRuns ?? []) {
        if (handleTitleDeletionJobSnapshot(normalizeJobRun(rawRun))) {
          break;
        }
      }
    } catch (error) {
      console.error("[title-deletion-job-runs] refresh failed:", error);
    }
  }, [client, handleTitleDeletionJobSnapshot]);

  const scheduleDeletionJobFallbackChecks = React.useCallback(() => {
    clearDeletionFallbackTimers();
    deletionFallbackTimersRef.current =
      TITLE_DELETION_JOB_FALLBACK_DELAYS_MS.map((delayMs) =>
        setTimeout(() => {
          void refreshTrackedDeletionJobs();
        }, delayMs),
      );
  }, [clearDeletionFallbackTimers, refreshTrackedDeletionJobs]);

  /**
   * Hides titles whose deletion was just queued and follows the deletion job,
   * so their rows leave the list even when the event feed cannot say which
   * titles were deleted. Every delete action in this catalog reports here.
   */
  const trackQueuedTitleDeletion = React.useCallback(
    (acceptedTitleIds: readonly string[], run: JobRun | null) => {
      if (acceptedTitleIds.length > 0) {
        recordCriticalCatalogMutation();
      }
      if (run) {
        deletionRunsRef.current = withQueuedTitleDeletionRun(
          deletionRunsRef.current,
          run.id,
          acceptedTitleIds,
        );
        scheduleDeletionJobFallbackChecks();
      }
      setPendingDeletedTitleIds((current) =>
        withPendingDeletedTitleIds(current, acceptedTitleIds),
      );
    },
    [recordCriticalCatalogMutation, scheduleDeletionJobFallbackChecks],
  );

  React.useEffect(
    () => clearDeletionFallbackTimers,
    [clearDeletionFallbackTimers],
  );

  React.useEffect(() => {
    const refreshIfTrackingDeletion = () => {
      if (!titleDeletionRunsSettled(deletionRunsRef.current)) {
        void refreshTrackedDeletionJobs();
      }
    };
    const handleVisibilityChange = () => {
      if (document.visibilityState === "visible") {
        refreshIfTrackingDeletion();
      }
    };

    window.addEventListener("focus", refreshIfTrackingDeletion);
    document.addEventListener("visibilitychange", handleVisibilityChange);
    return () => {
      window.removeEventListener("focus", refreshIfTrackingDeletion);
      document.removeEventListener("visibilitychange", handleVisibilityChange);
    };
  }, [refreshTrackedDeletionJobs]);

  const {
    bulkDeleteDialogOpen,
    setBulkDeleteDialogOpen,
    bulkDeleteFilesOnDisk,
    setBulkDeleteFilesOnDisk,
    bulkDeleteExcludeFromLists,
    setBulkDeleteExcludeFromLists,
    bulkDeleteTypedConfirmation,
    setBulkDeleteTypedConfirmation,
    bulkDeletePreviewLoading,
    setBulkDeletePreviewLoading,
    bulkDeletePreviewError,
    setBulkDeletePreviewError,
    setBulkDeletePreviewsByTitleId,
    closeBulkDeleteDialog,
    bulkDeletePreview,
    bulkDeleteConfirmDisabled,
    confirmBulkDeleteTitles,
    openBulkTitleDelete,
    bulkLinkedFilmTitleIds,
    bulkLinkedFilmChoice,
    setBulkLinkedFilmChoice,
    bulkLinkedFilmOthers,
    bulkLinkedFilmBothAllowed,
  } = useBulkDelete({
    selectedTitles,
    bulkActionBusy,
    setBulkActionBusy,
    canExcludeFromLists: canManageLists,
    client,
    t,
    setGlobalStatus,
    registerInteractiveJobRun,
    trackQueuedTitleDeletion,
    setSelectedTitleIds,
    batchFailureDetail,
    withFailureDetail,
    aggregateDeletePreviews,
  });

  const {
    bulkRenameDialogOpen,
    bulkRenamePreviewLoading,
    bulkRenamePreviewError,
    bulkRenamePlansByTitleId,
    bulkRenameSummary,
    bulkRenameConfirmDisabled,
    closeBulkRenameDialog,
    confirmBulkRenameTitles,
    openBulkTitleRename,
  } = useBulkRename({
    selectedTitles,
    canRenameSelectedTitles,
    bulkActionBusy,
    setBulkActionBusy,
    client,
    t,
    setGlobalStatus,
    recordCriticalCatalogMutation,
    registerInteractiveJobRun,
    setSelectedTitleIds,
    batchFailureDetail,
    withFailureDetail,
  });

  React.useEffect(() => {
    if (selectedTitles.length > 0) {
      return;
    }
    setBulkEditDialogOpen(false);
    setBulkDeleteDialogOpen(false);
    setBulkDeleteFilesOnDisk(false);
    setBulkDeleteTypedConfirmation("");
    setBulkDeletePreviewLoading(false);
    setBulkDeletePreviewError(null);
    setBulkDeletePreviewsByTitleId({});
    closeBulkRenameDialog();
  }, [
    selectedTitles.length,
    closeBulkRenameDialog,
    setBulkDeleteDialogOpen,
    setBulkDeleteFilesOnDisk,
    setBulkDeletePreviewError,
    setBulkDeletePreviewLoading,
    setBulkDeletePreviewsByTitleId,
    setBulkDeleteTypedConfirmation,
  ]);

  useDeferredWsSubscription<{ data?: { jobRunEvents?: unknown } }>({
    requestKey: "mediaContentTitleDeletionJobRuns",
    request: { query: jobRunEventsSubscription },
    onNext(result) {
      handleTitleDeletionJobSnapshot(
        normalizeJobRun(result.data?.jobRunEvents),
      );
    },
    onError(error) {
      console.error("[title-deletion-job-runs] subscription error:", error);
    },
  });

  const applySelectedOverviewDetail = React.useCallback(
    (titleId: string, title: TitleRecord | null, requestEpoch: number) => {
      if (requestEpoch <= latestCriticalMutationEpochRef.current) {
        return;
      }

      setSelectedOverviewDetailTitle((current) => {
        if (
          selectedOverviewTitleIdRef.current !== titleId &&
          current?.id !== titleId
        ) {
          return current;
        }
        if (!title) {
          return current?.id === titleId ? null : current;
        }
        if (current?.id !== titleId) {
          return title;
        }

        const refreshedTitle = mergePreferLoadedImageFields(current, title);
        // Catalog refreshes deliberately omit recommendation data. Keep the
        // selected panel's current response instead of treating that omission
        // as a reason to reload the rail.
        return title.moreLikeThis === undefined
          ? { ...refreshedTitle, moreLikeThis: current.moreLikeThis }
          : refreshedTitle;
      });

      setTitleContextTitles((current) => {
        const existingIndex = current.findIndex((item) => item.id === titleId);
        if (!title) {
          if (existingIndex === -1) {
            return current;
          }
          return current.filter((item) => item.id !== titleId);
        }
        if (existingIndex === -1) {
          return current;
        }
        const next = [...current];
        next[existingIndex] = mergePreferLoadedImageFields(
          next[existingIndex],
          title,
        );
        return next;
      });
    },
    [],
  );

  const applyRefreshedTitleRecord = React.useCallback(
    (
      titleId: string,
      title: TitleRecord | null,
      requestEpoch: number,
      options?: { insertIfMissing?: boolean },
    ) => {
      if (requestEpoch <= latestCriticalMutationEpochRef.current) {
        return;
      }

      applySelectedOverviewDetail(titleId, title, requestEpoch);
      if (!title) {
        // A response started before this deletion must not resurrect its row.
        latestCriticalMutationEpochRef.current = requestEpoch;
      }

      setMonitoredTitles((current) => {
        const next = [...current];
        const existingIndex = next.findIndex((item) => item.id === titleId);

        if (!title) {
          if (existingIndex !== -1) {
            next.splice(existingIndex, 1);
          }
          setTitleStatus(t("title.statusTemplate", { count: next.length }));
          return next;
        }

        // A title added elsewhere (another tab, a list import, automation)
        // arrives here first, so a match for the active filters is inserted
        // rather than waiting for the next reload.
        const upserted = applyRefreshedCatalogTitle(
          current,
          title,
          activeCatalogListFiltersRef.current,
          options?.insertIfMissing === true,
        );
        if (upserted !== current) {
          setTitleStatus(t("title.statusTemplate", { count: upserted.length }));
        }
        return upserted;
      });
    },
    [applySelectedOverviewDetail, setMonitoredTitles, setTitleStatus, t],
  );

  /**
   * Refetch just these titles under the list's own scope, filters and sort,
   * and fold them in. The server's answer settles membership, so this is the
   * per-title replacement for reloading the whole list after a change to a
   * few titles. Resolves to the titles found, or null when the request failed
   * or the list moved on while it was in flight.
   */
  const refetchCatalogTitlesById = React.useCallback(
    async (
      titleIds: readonly string[],
      options: { insertMissing?: boolean } = {},
    ): Promise<TitleRecord[] | null> => {
      const ids = [...new Set(titleIds)].filter(Boolean);
      if (ids.length === 0) {
        return [];
      }
      const requestEpoch = reactiveRefreshEpoch();
      const queryKey = catalogQueryKeyRef.current;
      const query = activeCatalogQueryRef.current.trim();
      const base = buildTitleCatalogQueryVariables({
        facet: activeFacet,
        libraryIds: selectedLibraryIds,
        query,
        filters: effectiveTitleQuickFilters,
        advancedFilters: effectiveAdvancedTitleFilters,
        sort: effectiveTitleCatalogSort,
        limit: 0,
        offset: 0,
      });
      try {
        const pages = await Promise.all(
          chunkTitleIds(ids, CATALOG_REFETCH_ID_CHUNK).map(async (chunk) => {
            const { data, error } = await client
              .query(
                buildTitlesQuery(titleCatalogProjection, {
                  includeAggregates: false,
                }),
                {
                  ...base,
                  filter: { ...(base.filter ?? {}), titleIds: chunk },
                  limit: chunk.length,
                },
                { requestPolicy: "network-only" },
              )
              .toPromise();
            if (error) {
              throw error;
            }
            return (data?.titles?.items ?? []) as TitleRecord[];
          }),
        );
        const found = pages.flat();
        if (
          catalogQueryKeyRef.current !== queryKey ||
          requestEpoch <= latestCriticalMutationEpochRef.current
        ) {
          return found;
        }
        const pendingDeleted = pendingDeletedTitleIdsRef.current;
        const listed = found.filter((title) => !pendingDeleted.has(title.id));
        for (const title of listed) {
          applySelectedOverviewDetail(title.id, title, requestEpoch);
        }
        setMonitoredTitles((current) => {
          const next = applyCatalogTitlesById(
            current,
            ids,
            listed,
            options.insertMissing === true,
          );
          if (next !== current) {
            setTitleStatus(t("title.statusTemplate", { count: next.length }));
          }
          return next;
        });
        refreshCatalogSummaries(
          query,
          selectedLibraryIds,
          effectiveAdvancedTitleFilters,
          true,
        );
        return found;
      } catch (error) {
        console.error("[title-catalog] title refetch failed:", error);
        return null;
      }
    },
    [
      activeFacet,
      applySelectedOverviewDetail,
      client,
      effectiveAdvancedTitleFilters,
      effectiveTitleCatalogSort,
      effectiveTitleQuickFilters,
      refreshCatalogSummaries,
      selectedLibraryIds,
      setMonitoredTitles,
      setTitleStatus,
      t,
      titleCatalogProjection,
    ],
  );

  /** Drop committed deletions from the list without reloading it. */
  const removeDeletedCatalogTitles = React.useCallback(
    (titleIds: readonly string[]) => {
      const removed = new Set(titleIds);
      const requestEpoch = reactiveRefreshEpoch();
      for (const titleId of removed) {
        applySelectedOverviewDetail(titleId, null, requestEpoch);
      }
      // A refresh that started before the deletion must not resurrect a row.
      latestCriticalMutationEpochRef.current = requestEpoch;
      setTitleContextTitles((current) => {
        const next = current.filter((title) => !removed.has(title.id));
        return next.length === current.length ? current : next;
      });
      setMonitoredTitles((current) => {
        const next = current.filter((title) => !removed.has(title.id));
        if (next.length === current.length) {
          return current;
        }
        setTitleStatus(t("title.statusTemplate", { count: next.length }));
        return next;
      });
    },
    [applySelectedOverviewDetail, setMonitoredTitles, setTitleStatus, t],
  );

  React.useEffect(() => {
    if (!shouldLoadCatalogTitles) return;
    const refreshCounts = () =>
      refreshCatalogSummaries(
        activeCatalogQueryRef.current.trim(),
        selectedLibraryIds,
        effectiveAdvancedTitleFilters,
        true,
      );
    return registerReactiveRefresh(
      catalogDeletionRefresh(activeFacet, {
        removed: (titleIds) => {
          removeDeletedCatalogTitles(titleIds);
          refreshCounts();
        },
        // Without the event, which titles went is unknown. Reloading the
        // whole list on every degraded tick costs far more than a deleted
        // row lingering until the feed recovers, so only the counts refresh.
        unknown: refreshCounts,
      }),
    );
  }, [
    activeFacet,
    effectiveAdvancedTitleFilters,
    refreshCatalogSummaries,
    registerReactiveRefresh,
    removeDeletedCatalogTitles,
    selectedLibraryIds,
    shouldLoadCatalogTitles,
  ]);

  React.useEffect(() => {
    const handleCatalogTitlesRefresh = (event: Event) => {
      const { facet, titleId } = catalogTitlesRefreshDetail(event);
      if (facet && facet !== activeFacet) {
        return;
      }
      if (titleId) {
        void refetchCatalogTitlesById([titleId], { insertMissing: true });
      } else {
        void refreshTitles();
      }
      void refreshCatalogDiscovery(true);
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
  }, [
    activeFacet,
    refetchCatalogTitlesById,
    refreshCatalogDiscovery,
    refreshTitles,
  ]);

  const applyTitleMoreLikeThis = React.useCallback(
    (
      titleId: string,
      moreLikeThis: CatalogDiscoveryItem[],
      requestEpoch: number,
    ) => {
      if (requestEpoch <= latestCriticalMutationEpochRef.current) {
        return;
      }

      const merge = (title: TitleRecord): TitleRecord =>
        title.id === titleId ? { ...title, moreLikeThis } : title;
      const sourceTitle = titleContextSourceTitlesRef.current.find(
        (title) => title.id === titleId,
      );

      setSelectedOverviewDetailTitle((current) => {
        const base =
          current?.id === titleId
            ? current
            : selectedOverviewTitleIdRef.current === titleId
              ? sourceTitle
              : null;
        return base ? merge(base) : current;
      });
    },
    [],
  );

  useTitleListReactiveRefresh({
    facet: activeFacet,
    pause: !shouldLoadCatalogTitles,
    projection: titleCatalogProjection,
    onTitleRefreshed: (titleId, title, requestEpoch, { added }) => {
      refreshCatalogSummaries(
        activeCatalogQueryRef.current.trim(),
        selectedLibraryIds,
        effectiveAdvancedTitleFilters,
        true,
      );
      applyRefreshedTitleRecord(titleId, title, requestEpoch, {
        insertIfMissing: added,
      });
      // Only the server knows whether a new title passes the active quick or
      // advanced filters, so it is asked about this one title.
      if (
        added &&
        title &&
        activeCatalogListFiltersRef.current.serverFiltered
      ) {
        void refetchCatalogTitlesById([titleId], { insertMissing: true });
      }
    },
  });

  React.useEffect(() => {
    if (!shouldLoadCatalogTitles) {
      libraryScanTitleRefreshRef.current = {
        key: "",
        refreshedAt: 0,
        sessionIds: [],
      };
      return;
    }

    // Each title a scan touches arrives on its own title_updated event and is
    // refetched alone, so a scan only refreshes the counts, never the list.
    const refreshScanCounts = () =>
      refreshCatalogSummaries(
        activeCatalogQueryRef.current.trim(),
        selectedLibraryIds,
        effectiveAdvancedTitleFilters,
        true,
      );

    if (relevantActiveLibraryScanSessions.length === 0) {
      if (libraryScanTitleRefreshRef.current.sessionIds.length > 0) {
        libraryScanTitleRefreshRef.current = {
          key: "",
          refreshedAt: 0,
          sessionIds: [],
        };
        refreshScanCounts();
        void refreshTitleCatalogFilterOptions();
      }
      return;
    }

    const progressKey = libraryScanProgressKey(
      relevantActiveLibraryScanSessions,
    );
    const now =
      typeof performance !== "undefined" ? performance.now() : Date.now();
    const previous = libraryScanTitleRefreshRef.current;
    const sessionIds = libraryScanSessionIds(relevantActiveLibraryScanSessions);
    if (
      didActiveLibraryScanSessionEnd(
        previous.sessionIds,
        relevantActiveLibraryScanSessions,
      )
    ) {
      libraryScanTitleRefreshRef.current = {
        key: progressKey,
        refreshedAt: now,
        sessionIds,
      };
      refreshScanCounts();
      void refreshTitleCatalogFilterOptions();
      return;
    }
    if (
      previous.key === progressKey ||
      (previous.key !== "" &&
        now - previous.refreshedAt < LIBRARY_SCAN_TITLE_REFRESH_THROTTLE_MS)
    ) {
      libraryScanTitleRefreshRef.current = { ...previous, sessionIds };
      return;
    }

    libraryScanTitleRefreshRef.current = {
      key: progressKey,
      refreshedAt: now,
      sessionIds,
    };
    refreshScanCounts();
  }, [
    effectiveAdvancedTitleFilters,
    relevantActiveLibraryScanSessions,
    refreshCatalogSummaries,
    refreshTitleCatalogFilterOptions,
    selectedLibraryIds,
    shouldLoadCatalogTitles,
  ]);

  const pendingHydrationPosterTitleIds = React.useMemo(() => {
    const nowMs = Date.now();
    return monitoredTitles
      .filter((title) => isPendingHydrationPosterTitle(title, nowMs))
      .map((title) => title.id);
  }, [monitoredTitles]);
  const pendingHydrationPosterTitleIdsKey = React.useMemo(
    () => pendingHydrationPosterTitleIds.join("|"),
    [pendingHydrationPosterTitleIds],
  );
  const selectedOverviewUsesMovieSidePanelRecord =
    selectedOverviewUsesMovieRecord(view);

  const refreshMovieSidePanelOverview = React.useCallback(
    async (titleId: string) => {
      const requestEpoch = reactiveRefreshEpoch();
      const detailResult = await client
        .query<{ title?: TitleRecord | null }>(
          movieSidePanelTitleQuery,
          { id: titleId },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (detailResult.error) {
        throw detailResult.error;
      }
      if (detailResult.data?.title) {
        applyRefreshedTitleRecord(
          titleId,
          detailResult.data.title,
          requestEpoch,
        );
      }
    },
    [applyRefreshedTitleRecord, client],
  );

  const refreshMovieTitleOptions = React.useCallback(
    async (title: TitleRecord) => {
      await Promise.all([
        refreshMovieSidePanelOverview(title.id),
        refetchCatalogTitlesById([title.id]),
      ]);
    },
    [refetchCatalogTitlesById, refreshMovieSidePanelOverview],
  );

  const updateMovieTitleOptions = React.useCallback(
    async (title: TitleRecord, options: TitleOptionUpdates) => {
      if (title.facet !== "MOVIE") {
        return;
      }
      recordCriticalCatalogMutation();
      const { error } = await client
        .mutation(updateTitleMutation, {
          input: { titleId: title.id, options },
        })
        .toPromise();
      if (error) {
        throw error;
      }
      await refreshMovieTitleOptions(title);
    },
    [client, recordCriticalCatalogMutation, refreshMovieTitleOptions],
  );

  // Movie overviews use the selected-title panel. When a slug deep link selects
  // a movie that is not part of the current catalog page, fetch its panel detail
  // so the pane can render it instead of the list bouncing back.
  const titleContextSourceTitlesRef = React.useRef(titleContextSourceTitles);
  titleContextSourceTitlesRef.current = titleContextSourceTitles;
  React.useEffect(() => {
    const titleId = routeOverviewTitleId;
    if (!titleId) {
      setSelectedOverviewDetailLoading(false);
      return;
    }
    if (!selectedOverviewUsesMovieSidePanelRecord) {
      setSelectedOverviewDetailLoading(false);
      return;
    }
    if (
      titleContextSourceTitlesRef.current.some((title) => title.id === titleId)
    ) {
      setSelectedOverviewDetailLoading(false);
      return;
    }
    let cancelled = false;
    setSelectedOverviewDetailLoading(true);
    void refreshMovieSidePanelOverview(titleId)
      .catch(() => {
        if (!cancelled) {
          onCloseOverview();
        }
      })
      .finally(() => {
        if (!cancelled) {
          setSelectedOverviewDetailLoading(false);
        }
      });
    return () => {
      cancelled = true;
    };
  }, [
    routeOverviewTitleId,
    refreshMovieSidePanelOverview,
    onCloseOverview,
    selectedOverviewUsesMovieSidePanelRecord,
  ]);

  const makeSelectedOverviewMovieFilePrimary = React.useCallback(
    async (title: TitleRecord, fileId: string) => {
      if (title.facet !== "MOVIE") {
        return;
      }
      setSelectedOverviewPrimaryMovieFileUpdatingId(fileId);
      try {
        recordCriticalCatalogMutation();
        const { error } = await client
          .mutation(setPrimaryMovieFileMutation, {
            input: {
              titleId: title.id,
              fileId,
            },
          })
          .toPromise();
        if (error) {
          throw error;
        }
        setGlobalStatus(t("status.primaryMovieFileUpdated"), {
          level: "SUCCESS",
        });
        await refreshMovieSidePanelOverview(title.id);
      } catch (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.apiError"), t),
          { level: "ERROR" },
        );
      } finally {
        setSelectedOverviewPrimaryMovieFileUpdatingId(null);
      }
    },
    [
      client,
      recordCriticalCatalogMutation,
      refreshMovieSidePanelOverview,
      setGlobalStatus,
      t,
    ],
  );

  const selectedOverviewTitleRecord = React.useMemo(() => {
    if (!selectedOverviewTitleId) {
      return null;
    }
    return (
      (selectedOverviewDetailTitle?.id === selectedOverviewTitleId
        ? selectedOverviewDetailTitle
        : null) ??
      titleContextSourceTitles.find(
        (title) => title.id === selectedOverviewTitleId,
      ) ??
      null
    );
  }, [
    selectedOverviewDetailTitle,
    selectedOverviewTitleId,
    titleContextSourceTitles,
  ]);
  const selectedPanelHydrationTitleId = selectedOverviewUsesMovieSidePanelRecord
    ? (selectedOverviewTitleRecord?.id ?? null)
    : null;
  const selectedPanelHydrationMetadataFetchedAt =
    selectedOverviewTitleRecord?.metadataFetchedAt ?? "";
  const selectedPanelHydrationCreatedAt =
    selectedOverviewTitleRecord?.createdAt ?? "";
  // The release blocklist is privileged: a viewer of this title's library is
  // refused it, so it is not asked for.
  const selectedPanelCanViewInternals = hasPrivilegedTitleAccess(
    auth.user,
    selectedOverviewTitleRecord?.libraryId,
  );
  const selectedPanelNeedsPanelDetails =
    selectedOverviewTitleRecord !== null
      ? !hasSelectedTitlePanelDetails(selectedOverviewTitleRecord)
      : false;
  const selectedPanelNeedsMovieMediaDetails =
    selectedOverviewTitleRecord !== null
      ? !hasSelectedTitleMovieMediaDetails(selectedOverviewTitleRecord)
      : false;
  const activeCatalogDiscoveryGroups = React.useMemo(() => {
    if (!canManageCatalogDiscovery && !canRequestCatalogDiscovery) {
      return [];
    }
    return catalogDiscoveryGroups.flatMap((group) => {
      const items = group.items.filter(
        (item) => itemFacet(item) === activeFacet,
      );
      if (items.length === 0) {
        return [];
      }
      return [
        {
          ...group,
          totalCount:
            items.length === group.items.length
              ? group.totalCount
              : items.length,
          items,
        },
      ];
    });
  }, [
    activeFacet,
    canManageCatalogDiscovery,
    canRequestCatalogDiscovery,
    catalogDiscoveryGroups,
    itemFacet,
  ]);

  const loadSelectedOverviewExternalSubtitles = React.useCallback(
    async (titleId: string) => {
      const { data, error } = await client
        .query<{ externalSubtitles?: ExternalSubtitleRecord[] }>(
          externalSubtitlesQuery,
          { titleId },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (error) {
        throw error;
      }
      return data?.externalSubtitles ?? [];
    },
    [client],
  );
  const refreshSelectedOverviewExternalSubtitles =
    React.useCallback(async () => {
      const titleId = selectedPanelHydrationTitleId;
      if (!shouldLoadCatalogTitles || !titleId) {
        setSelectedOverviewExternalSubtitleState({
          titleId: null,
          entries: [],
        });
        return;
      }

      try {
        const entries = await loadSelectedOverviewExternalSubtitles(titleId);
        setSelectedOverviewExternalSubtitleState((current) =>
          current.titleId === titleId ? { titleId, entries } : current,
        );
      } catch (error) {
        console.error(
          "[selected-title-external-subtitles-refresh] refresh failed:",
          error,
        );
        setSelectedOverviewExternalSubtitleState((current) =>
          current.titleId === titleId ? { titleId, entries: [] } : current,
        );
      }
    }, [
      loadSelectedOverviewExternalSubtitles,
      selectedPanelHydrationTitleId,
      shouldLoadCatalogTitles,
    ]);

  const loadSelectedOverviewBlocklist = React.useCallback(
    async (titleId: string) => {
      const { data, error } = await client
        .query<{ titleReleaseBlocklist?: TitleReleaseBlocklistEntry[] }>(
          titleReleaseBlocklistQuery,
          { titleId, limit: SELECTED_OVERVIEW_BLOCKLIST_LIMIT },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (error) {
        throw error;
      }
      return data?.titleReleaseBlocklist ?? [];
    },
    [client],
  );
  // Refetch instead of splicing: the panel shows a capped window, so clearing
  // one entry can uncover an older blocked release.
  const reloadSelectedOverviewBlocklist = React.useCallback(
    async (titleId: string) => {
      const entries = await loadSelectedOverviewBlocklist(titleId);
      setSelectedOverviewBlocklistState((current) =>
        current.titleId === titleId ? { titleId, entries } : current,
      );
    },
    [loadSelectedOverviewBlocklist],
  );

  React.useEffect(() => {
    if (!shouldLoadCatalogTitles || !selectedPanelHydrationTitleId) {
      selectedPanelHydrationKeyRef.current = null;
      setSelectedOverviewBlocklistState({ titleId: null, entries: [] });
      setSelectedOverviewExternalSubtitleState({ titleId: null, entries: [] });
      return;
    }

    const titleId = selectedPanelHydrationTitleId;
    const requestKey = [
      titleId,
      selectedPanelHydrationMetadataFetchedAt,
      selectedPanelHydrationCreatedAt,
    ].join(":");
    if (selectedPanelHydrationKeyRef.current === requestKey) {
      return;
    }
    selectedPanelHydrationKeyRef.current = requestKey;

    const needsTitleDetails =
      selectedPanelNeedsPanelDetails || selectedPanelNeedsMovieMediaDetails;
    const requestEpoch = reactiveRefreshEpoch();
    // Start every selected-title request together. Keep recommendations
    // independent, though: a slow supporting-panel request must not leave its
    // own ready response loading indefinitely.
    const titleDetailsRequest = needsTitleDetails
      ? client
          .query<{ title?: TitleRecord | null }>(
            movieSidePanelTitleQuery,
            { id: titleId },
            { requestPolicy: "network-only" },
          )
          .toPromise()
      : Promise.resolve(null);
    const recommendationsResult = fetchTitleMoreLikeThis(client, titleId).then(
      (items) => ({ status: "fulfilled" as const, items }),
      (error: unknown) => ({ status: "rejected" as const, error }),
    );

    void recommendationsResult.then((result) => {
      if (selectedPanelHydrationKeyRef.current !== requestKey) {
        return;
      }
      if (result.status === "rejected") {
        console.error(
          "[selected-title-more-like-this-refresh] refresh failed:",
          result.error,
        );
        return;
      }
      window.requestAnimationFrame(() => {
        if (selectedPanelHydrationKeyRef.current !== requestKey) {
          return;
        }
        applyTitleMoreLikeThis(titleId, result.items, requestEpoch);
      });
    });

    void Promise.allSettled([
      titleDetailsRequest,
      loadSelectedOverviewExternalSubtitles(titleId),
      selectedPanelCanViewInternals
        ? client
            .query<{ titleReleaseBlocklist?: TitleReleaseBlocklistEntry[] }>(
              titleReleaseBlocklistQuery,
              { titleId, limit: SELECTED_OVERVIEW_BLOCKLIST_LIMIT },
            )
            .toPromise()
        : Promise.resolve(null),
    ] as const).then(
      ([titleDetailsResult, externalSubtitlesResult, blocklistResult]) => {
        if (selectedPanelHydrationKeyRef.current !== requestKey) {
          return;
        }

        if (titleDetailsResult.status === "rejected") {
          console.error(
            "[selected-title-panel-refresh] refresh failed:",
            titleDetailsResult.reason,
          );
        } else if (titleDetailsResult.value?.error) {
          console.error(
            "[selected-title-panel-refresh] refresh failed:",
            titleDetailsResult.value.error,
          );
        } else if (titleDetailsResult.value?.data?.title) {
          applySelectedOverviewDetail(
            titleId,
            titleDetailsResult.value.data.title,
            requestEpoch,
          );
        }

        const externalSubtitles =
          externalSubtitlesResult.status === "fulfilled"
            ? externalSubtitlesResult.value
            : [];
        if (externalSubtitlesResult.status === "rejected") {
          console.error(
            "[selected-title-external-subtitles-refresh] refresh failed:",
            externalSubtitlesResult.reason,
          );
        }
        setSelectedOverviewExternalSubtitleState({
          titleId,
          entries: externalSubtitles,
        });

        const blocklistEntries =
          blocklistResult.status === "fulfilled" &&
          blocklistResult.value &&
          !blocklistResult.value.error
            ? (blocklistResult.value.data?.titleReleaseBlocklist ?? [])
            : [];
        if (blocklistResult.status === "rejected") {
          console.error(
            "[selected-title-blocklist-refresh] refresh failed:",
            blocklistResult.reason,
          );
        } else if (blocklistResult.value?.error) {
          console.error(
            "[selected-title-blocklist-refresh] refresh failed:",
            blocklistResult.value.error,
          );
        }
        setSelectedOverviewBlocklistState({
          titleId,
          entries: blocklistEntries,
        });
      },
    );
  }, [
    applySelectedOverviewDetail,
    applyTitleMoreLikeThis,
    client,
    loadSelectedOverviewExternalSubtitles,
    selectedPanelCanViewInternals,
    selectedPanelHydrationCreatedAt,
    selectedPanelHydrationMetadataFetchedAt,
    selectedPanelHydrationTitleId,
    selectedPanelNeedsMovieMediaDetails,
    selectedPanelNeedsPanelDetails,
    shouldLoadCatalogTitles,
  ]);

  React.useEffect(() => {
    if (
      !shouldLoadCatalogTitles ||
      pendingHydrationPosterTitleIds.length === 0
    ) {
      return;
    }

    const refreshPendingHydrationPosters = () => {
      pendingHydrationPosterTitleIds.forEach((titleId) => {
        queueCatalogTitleRefresh({
          titleId,
          projection: titleCatalogProjection,
          apply(title, requestEpoch) {
            applyRefreshedTitleRecord(titleId, title, requestEpoch);
          },
          onError(error) {
            console.error(
              "[catalog-hydration-poster-refresh] refresh failed:",
              error,
            );
          },
        });
      });
    };

    // A hidden tab skips refreshes and runs one when it becomes visible.
    let missedWhileHidden = false;
    const refreshWhileVisible = () => {
      if (document.hidden) {
        missedWhileHidden = true;
        return;
      }
      refreshPendingHydrationPosters();
    };
    const handleVisibilityChange = () => {
      if (document.visibilityState !== "visible" || !missedWhileHidden) {
        return;
      }
      missedWhileHidden = false;
      refreshPendingHydrationPosters();
    };
    document.addEventListener("visibilitychange", handleVisibilityChange);

    refreshWhileVisible();
    const intervalId = window.setInterval(
      refreshWhileVisible,
      HYDRATION_POSTER_REFRESH_INTERVAL_MS,
    );

    return () => {
      document.removeEventListener("visibilitychange", handleVisibilityChange);
      window.clearInterval(intervalId);
    };
  }, [
    applyRefreshedTitleRecord,
    pendingHydrationPosterTitleIds,
    pendingHydrationPosterTitleIdsKey,
    queueCatalogTitleRefresh,
    shouldLoadCatalogTitles,
    titleCatalogProjection,
  ]);

  const onAddSubmit = React.useCallback(
    async (event: React.FormEvent<HTMLFormElement>) => {
      event.preventDefault();
      if (!titleNameForQueue.trim()) {
        setGlobalStatus(t("status.titleRequired"));
        return;
      }
      if (!queueFacet) {
        setGlobalStatus(t("status.facetRequired"));
        return;
      }

      await runTvdbSearch(titleNameForQueue.trim());
    },
    [queueFacet, runTvdbSearch, setGlobalStatus, titleNameForQueue, t],
  );

  const addTvdbToCatalog = React.useCallback(
    async (candidate: MetadataTvdbSearchItem) => {
      const name = candidate.name.trim();
      if (!name) {
        setGlobalStatus(t("status.titleRequired"));
        return;
      }

      const tvdbId = String(candidate.tvdbId).trim();
      const imdbId = candidate.imdbId?.trim();
      // Kinded like every other add flow, so a series' TMDB id is stored as
      // `tmdb:series` and never mistaken for a movie's.
      const externalIds = metadataResultExternalIds(candidate, queueFacet);

      const monitorType = monitoredForQueue ? "ALL_EPISODES" : "NONE";
      try {
        const { data, error } = await client
          .mutation(addTitleMutation, {
            input: {
              name,
              facet: queueFacet,
              monitored: monitoredForQueue,
              tags: [],
              options: {
                monitorType,
                ...(queueFacet === "MOVIE"
                  ? {}
                  : { useSeasonFolders: seasonFoldersForQueue }),
              },
              externalIds,
              smgId: candidate.smgId ?? undefined,
              tvdbId: tvdbId || undefined,
              tmdbId: candidate.tmdbId ?? undefined,
              imdbId: imdbId || undefined,
              ...(queueFacet === "MOVIE"
                ? {
                    minAvailability: requestedMinAvailability(
                      minAvailabilityForQueue,
                    ),
                  }
                : {}),
            },
          })
          .toPromise();
        if (error) throw error;
        setTitleNameForQueue(data.addTitle.title.name);
        setGlobalStatus(
          t(
            monitoredForQueue
              ? "status.catalogAddSuccessAutoSearch"
              : "status.catalogAddSuccess",
            { name: data.addTitle.title.name },
          ),
          { level: "SUCCESS" },
        );
        if (shouldLoadCatalogTitles && data?.addTitle?.title) {
          mergeTitleContextTitles([data.addTitle.title as TitleRecord]);
          setMonitoredTitles((current) => {
            const title = data.addTitle.title as TitleRecord;
            const next = upsertCatalogTitleRecord(
              current,
              title,
              activeCatalogListFiltersRef.current,
            );
            if (next !== current) {
              setTitleStatus(t("title.statusTemplate", { count: next.length }));
            }
            return next;
          });
        }
      } catch (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.queueFailed"), t),
          { level: "ERROR" },
        );
      }
    },
    [
      minAvailabilityForQueue,
      monitoredForQueue,
      queueFacet,
      client,
      mergeTitleContextTitles,
      shouldLoadCatalogTitles,
      setMonitoredTitles,
      setGlobalStatus,
      setTitleStatus,
      t,
      seasonFoldersForQueue,
      setTitleNameForQueue,
    ],
  );

  const queueExisting = React.useCallback(
    async (title: TitleRecord) => {
      try {
        await startAutomaticSearch(title.id);
      } catch (error) {
        reportAutomaticSearchFailure(setGlobalStatus, t, error, title.name);
      }
    },
    [startAutomaticSearch, setGlobalStatus, t],
  );

  const runInteractiveSearchForTitle = React.useCallback(
    async (
      title: TitleRecord,
      onUpdate?: (snapshot: InteractiveSearchProgress) => void,
    ) => {
      interactiveSearchAbortRef.current?.abort();
      const abortController = new AbortController();
      interactiveSearchAbortRef.current = abortController;

      try {
        const results = await runIterativeReleaseSearch(
          client,
          { titleId: title.id },
          {
            signal: abortController.signal,
            onUpdate,
            onError: () => {
              if (!abortController.signal.aborted) {
                setGlobalStatus(t("nzb.searchFailed"), { level: "ERROR" });
              }
            },
          },
        );
        if (abortController.signal.aborted) {
          return [];
        }
        return results;
      } catch (error) {
        if (abortController.signal.aborted || isAbortError(error)) {
          return [];
        }
        setGlobalStatus(
          isInteractiveReleaseSearchLifecycleError(error)
            ? t("nzb.searchFailed")
            : userFacingGraphQlErrorMessage(error, t("nzb.searchFailed"), t),
          { level: "ERROR" },
        );
        return [];
      } finally {
        if (interactiveSearchAbortRef.current === abortController) {
          interactiveSearchAbortRef.current = null;
        }
      }
    },
    [client, setGlobalStatus, t],
  );

  const queueExistingFromRelease = React.useCallback(
    async (title: TitleRecord, release: Release) => {
      if (!release.candidateToken) {
        const message = t("status.releaseMissingCandidateToken");
        setGlobalStatus(message);
        throw new Error(message);
      }

      try {
        const input = {
          titleId: title.id,
          scope: releaseQueueScopeInput(release, { title: true }),
          candidateToken: release.candidateToken,
          sizeBytes: release.sizeBytes ?? null,
        };
        const replacesPrimary = hasPrimaryMediaFile(title.mediaFiles);
        const payload = await retryWithReplaceOnConflict(
          input,
          async (nextInput) => {
            const outcome = await grab(
              replacesPrimary
                ? { replacement: nextInput }
                : { existing: nextInput },
            );
            return outcome.queued;
          },
          "A download is already in progress for this title.",
          confirmReplaceConflict,
        );
        assertNoReplaceConflict(
          payload,
          "A download is already in progress for this title.",
        );
        const queuedMessage = t("status.queuedLatest", { name: title.name });
        setGlobalStatus(queuedMessage, { level: "SUCCESS" });
      } catch (error) {
        setGlobalStatus(grabErrorMessage(error, t, t("status.queueFailed")), {
          level: "ERROR",
        });
        throw error;
      }
    },
    [grab, confirmReplaceConflict, setGlobalStatus, t],
  );

  const queueAdditionalFromRelease = React.useCallback(
    async (title: TitleRecord, release: Release) => {
      if (!release.candidateToken) {
        const message = t("status.releaseMissingCandidateToken");
        setGlobalStatus(message);
        throw new Error(message);
      }

      try {
        const outcome = await grab({
          existing: {
            titleId: title.id,
            scope: releaseQueueScopeInput(release, { title: true }),
            candidateToken: release.candidateToken,
            sizeBytes: release.sizeBytes ?? null,
            purpose: "ADDITIONAL_FILE",
          },
        });
        assertNoReplaceConflict(
          outcome.queued,
          "A download is already in progress for this title.",
        );
        setGlobalStatus(t("status.queuedLatest", { name: title.name }), {
          level: "SUCCESS",
        });
      } catch (error) {
        setGlobalStatus(grabErrorMessage(error, t, t("status.queueFailed")), {
          level: "ERROR",
        });
        throw error;
      }
    },
    [grab, setGlobalStatus, t],
  );

  const toggleTitleMonitored = React.useCallback(
    async (title: TitleRecord, monitored: boolean) => {
      const titleId = title.id;
      setTitleMonitoringLoadingById((previous) => ({
        ...previous,
        [titleId]: true,
      }));
      try {
        const { error } = await client
          .mutation(setTitleMonitoredMutation, {
            input: { titleId, monitored },
          })
          .toPromise();
        if (error) throw error;
        setMonitoredTitles((previous) =>
          previous.map((item) =>
            item.id === titleId ? { ...item, monitored } : item,
          ),
        );
        setTitleContextTitles((previous) =>
          previous.map((item) =>
            item.id === titleId ? { ...item, monitored } : item,
          ),
        );
        setGlobalStatus(
          monitored
            ? t("status.titleMonitoringEnabled")
            : t("status.titleMonitoringDisabled"),
        );
      } catch (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.apiError"), t),
          { level: "ERROR" },
        );
      } finally {
        setTitleMonitoringLoadingById((previous) => {
          const next = { ...previous };
          delete next[titleId];
          return next;
        });
      }
    },
    [client, setGlobalStatus, setMonitoredTitles, t],
  );

  const toggleTitleSelection = React.useCallback((titleId: string) => {
    selectAllRequestSeqRef.current += 1;
    setSelectedTitleIds((current) => {
      const next = new Set(current);
      if (next.has(titleId)) {
        next.delete(titleId);
      } else {
        next.add(titleId);
      }
      return next;
    });
  }, []);

  const toggleTitleQuickMonitoringFilter = React.useCallback(
    (nextFilter: "monitored" | "unmonitored") => {
      React.startTransition(() => {
        setTitleQuickFilters((current) => ({
          ...current,
          monitored:
            nextFilter === "monitored" ? !current.monitored : current.monitored,
          unmonitored:
            nextFilter === "unmonitored"
              ? !current.unmonitored
              : current.unmonitored,
        }));
      });
    },
    [setTitleQuickFilters],
  );

  const toggleTitleQuickStatusFilter = React.useCallback(
    (nextFilter: "continuing" | "ended") => {
      React.startTransition(() => {
        setTitleQuickFilters((current) => ({
          ...current,
          continuing:
            nextFilter === "continuing"
              ? !current.continuing
              : current.continuing,
          ended: nextFilter === "ended" ? !current.ended : current.ended,
        }));
      });
    },
    [setTitleQuickFilters],
  );

  const clearTitleQuickFilters = React.useCallback(() => {
    React.startTransition(() => {
      setTitleQuickFilters(EMPTY_TITLE_QUICK_FILTERS);
    });
  }, [setTitleQuickFilters]);

  const updateTitleCatalogSort = React.useCallback(
    (nextKey: TitleTableSortKey) => {
      setTitleCatalogSort(
        titleCatalogSort.key === nextKey
          ? {
              key: nextKey,
              direction: titleCatalogSort.direction === "asc" ? "desc" : "asc",
            }
          : {
              key: nextKey,
              direction: defaultSortDirectionForTitleKey(nextKey),
            },
      );
    },
    [setTitleCatalogSort, titleCatalogSort],
  );

  const selectAllRequestSeqRef = React.useRef(0);
  const toggleAllVisibleTitles = React.useCallback(
    (checked: boolean) => {
      const requestSeq = ++selectAllRequestSeqRef.current;
      setSelectedTitleIds(
        checked ? new Set(visibleTitles.map((title) => title.id)) : new Set(),
      );
      if (!checked || !catalogPaginationState.hasMore) {
        return;
      }

      // Bulk actions need each selected record, including its library and
      // settings. Load the matching pages before extending the selection.
      const queryKey = catalogQueryKeyRef.current;
      const variables = buildTitleCatalogQueryVariables({
        facet: activeFacet,
        libraryIds: selectedLibraryIds,
        query: activeCatalogQueryRef.current.trim(),
        filters: effectiveTitleQuickFilters,
        advancedFilters: effectiveAdvancedTitleFilters,
        sort: effectiveTitleCatalogSort,
        limit: TITLE_CATALOG_SELECT_ALL_PAGE_SIZE,
        offset: 0,
      });
      void (async () => {
        let titles: TitleRecord[] | null;
        try {
          titles = await loadTitleCatalogSelection<TitleRecord>(
            TITLE_CATALOG_SELECT_ALL_PAGE_SIZE,
            async (offset) => {
              const { data, error } = await client
                .query(
                  buildTitlesQuery(
                    { ...titleCatalogProjection, includeSettings: true },
                    { includeAggregates: false },
                  ),
                  { ...variables, offset },
                  { requestPolicy: "network-only" },
                )
                .toPromise();
              if (error) throw error;
              const page = data?.titles;
              if (!page) throw new Error(t("status.failedToLoad"));
              return {
                items: page.items as TitleRecord[],
                hasMore: Boolean(page.hasMore),
              };
            },
            () =>
              requestSeq === selectAllRequestSeqRef.current &&
              queryKey === catalogQueryKeyRef.current,
          );
        } catch (error) {
          setGlobalStatus(
            userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
            { level: "ERROR" },
          );
          return;
        }
        if (
          !titles ||
          requestSeq !== selectAllRequestSeqRef.current ||
          queryKey !== catalogQueryKeyRef.current
        ) {
          return;
        }
        setMonitoredTitles((current) =>
          mergeCatalogTitlesPreservingImages(current, titles),
        );
        setCatalogPaginationState((current) => ({
          ...current,
          hasMore: false,
          nextOffset: titles.length,
          loadingMore: false,
        }));
        setSelectedTitleIds(
          (current) =>
            new Set([...current, ...titles.map((title) => title.id)]),
        );
      })();
    },
    [
      activeFacet,
      catalogPaginationState.hasMore,
      client,
      effectiveAdvancedTitleFilters,
      effectiveTitleCatalogSort,
      effectiveTitleQuickFilters,
      selectedLibraryIds,
      setGlobalStatus,
      setMonitoredTitles,
      t,
      titleCatalogProjection,
      visibleTitles,
    ],
  );

  const clearSelectedTitles = React.useCallback(() => {
    selectAllRequestSeqRef.current += 1;
    setSelectedTitleIds((current) =>
      current.size === 0 ? current : new Set(),
    );
  }, []);

  const selectOverviewTitle = React.useCallback((titleId: string | null) => {
    setSelectedOverviewTitleId(titleId);
  }, []);

  const clearSelectedOverviewTitle = React.useCallback(() => {
    selectedOverviewTitleIdRef.current = null;
    setSelectedOverviewTitleId(null);
    setSelectedOverviewDetailTitle(null);
  }, []);

  const handleCloseOverview = React.useCallback(() => {
    clearSelectedOverviewTitle();
    onCloseOverview();
  }, [clearSelectedOverviewTitle, onCloseOverview]);

  const bulkMonitorTitles = React.useCallback(
    async (monitored: boolean) => {
      const targets = [...selectedTitles];
      if (targets.length === 0 || bulkActionBusy) {
        return;
      }

      setBulkActionBusy(true);
      try {
        const variables = Object.fromEntries(
          targets.map((title, index) => [
            `input${index}`,
            { titleId: title.id, monitored },
          ]),
        );
        const result = await client
          .mutation<Record<string, { id: string; monitored: boolean }>>(
            buildSetTitleMonitoredBatchMutation(targets.length),
            variables,
          )
          .toPromise();
        const payload = result.data ?? {};
        const refreshedTitles = await refetchCatalogTitlesById(
          targets.map((title) => title.id),
        );
        const inferred = refreshedTitles
          ? inferMonitoredBatchOutcome(targets, refreshedTitles, monitored)
          : {
              succeededIds: [] as string[],
              failedIds: [...targets.map((title) => title.id)],
            };
        // A refreshed first page cannot report on off-page selections. Each
        // successful mutation alias is authoritative for its selected title.
        const { succeededIds, failedIds } = splitSucceededTitleIds(
          targets,
          (title, index) => {
            const updated = payload[batchItemAlias(index)];
            return (
              (updated?.id === title.id && updated.monitored === monitored) ||
              inferred.succeededIds.includes(title.id)
            );
          },
        );
        setSelectedTitleIds(new Set(failedIds));

        const detail = batchFailureDetail(result.error, t);
        if (succeededIds.length === 0) {
          setGlobalStatus(
            withFailureDetail(
              monitored
                ? t("status.bulkMonitorFailed")
                : t("status.bulkUnmonitorFailed"),
              detail,
            ),
            { level: "ERROR" },
          );
          return;
        }

        if (failedIds.length > 0) {
          setGlobalStatus(
            withFailureDetail(
              monitored
                ? t("status.bulkMonitorPartial", {
                    count: succeededIds.length,
                    failed: failedIds.length,
                  })
                : t("status.bulkUnmonitorPartial", {
                    count: succeededIds.length,
                    failed: failedIds.length,
                  }),
              detail,
            ),
            { level: "ERROR" },
          );
          return;
        }

        setGlobalStatus(
          monitored
            ? t("status.bulkMonitorSuccess", { count: succeededIds.length })
            : t("status.bulkUnmonitorSuccess", { count: succeededIds.length }),
        );
      } catch (error) {
        setGlobalStatus(
          withFailureDetail(
            monitored
              ? t("status.bulkMonitorFailed")
              : t("status.bulkUnmonitorFailed"),
            batchFailureDetail(error, t),
          ),
          { level: "ERROR" },
        );
      } finally {
        setBulkActionBusy(false);
      }
    },
    [
      bulkActionBusy,
      client,
      refetchCatalogTitlesById,
      selectedTitles,
      setGlobalStatus,
      t,
    ],
  );

  const applyBulkTitleOptions = React.useCallback(
    async (
      changes: TitleOptionUpdates,
      tagChanges: TitleTagsDelta = EMPTY_TITLE_TAGS_DELTA,
      qualityProfileSwitches: BulkQualityProfileSwitch[] = [],
    ) => {
      const targets = [...editDialogTitles];
      if (targets.length === 0 || bulkActionBusy) {
        return;
      }
      const hasOptionChanges = Object.keys(changes).length > 0;
      const hasTagChanges = !isEmptyTitleTagsDelta(tagChanges);
      if (
        !hasOptionChanges &&
        !hasTagChanges &&
        qualityProfileSwitches.length === 0
      ) {
        return;
      }

      setBulkActionBusy(true);
      try {
        // Tags travel as one call for the whole selection: every title's
        // library is authorized before the first write, so a set containing one
        // title the caller cannot manage changes nothing at all.
        if (hasTagChanges) {
          const tagResult = await client
            .mutation(updateTitleTagsMutation, {
              input: {
                titleIds: targets.map((title) => title.id),
                add: tagChanges.add,
                remove: tagChanges.remove,
              },
            })
            .toPromise();
          if (tagResult.error) {
            setGlobalStatus(
              withFailureDetail(
                t("status.bulkTitleUpdateFailed"),
                batchFailureDetail(tagResult.error, t),
              ),
              { level: "ERROR" },
            );
            return;
          }
        }

        // Each added quality profile switch is one call for the selected
        // titles in the libraries that add it; titles it does not apply to
        // come back counted by reason.
        const qualityProfileSkipped = new Map<string, number>();
        for (const qualityProfileSwitch of qualityProfileSwitches) {
          const titleIds = bulkQualityProfileSwitchTitleIds(
            targets,
            qualityProfileSwitch.libraryIds,
          );
          if (titleIds.length === 0) {
            continue;
          }
          const switchResult = await client
            .mutation<BulkQualityProfileSwitchResult>(
              setTitlesAddedQualityProfileEnabledMutation,
              {
                input: {
                  titleIds,
                  qualityProfileId: qualityProfileSwitch.qualityProfileId,
                  enabled: qualityProfileSwitch.enabled,
                },
              },
            )
            .toPromise();
          if (switchResult.error) {
            setGlobalStatus(
              withFailureDetail(
                t("status.bulkTitleUpdateFailed"),
                batchFailureDetail(switchResult.error, t),
              ),
              { level: "ERROR" },
            );
            return;
          }
          for (const skip of switchResult.data
            ?.setTitlesAddedQualityProfileEnabled?.skipped ?? []) {
            qualityProfileSkipped.set(
              skip.reason,
              (qualityProfileSkipped.get(skip.reason) ?? 0) + skip.count,
            );
          }
        }
        const qualityProfileSkippedDetail = bulkQualityProfileSkippedDetail(
          qualityProfileSkipped,
          t,
        );

        if (!hasOptionChanges) {
          await refetchCatalogTitlesById(targets.map((title) => title.id));
          setSelectedTitleIds(new Set());
          setBulkEditDialogOpen(false);
          setGlobalStatus(
            withFailureDetail(
              t("status.bulkTitleUpdateSuccess", { count: targets.length }),
              qualityProfileSkippedDetail,
            ),
            { level: qualityProfileSkippedDetail ? "WARNING" : "SUCCESS" },
          );
          return;
        }

        const variables = Object.fromEntries(
          targets.map((title, index) => [
            `input${index}`,
            {
              titleId: title.id,
              options: changes,
            },
          ]),
        );
        const result = await client
          .mutation<Record<string, { id: string }>>(
            buildUpdateTitleBatchMutation(targets.length),
            variables,
          )
          .toPromise();
        const payload = result.data ?? {};
        const refreshedTitles = await refetchCatalogTitlesById(
          targets.map((title) => title.id),
        );
        const inferred = refreshedTitles
          ? inferTitleUpdateBatchOutcome(targets, refreshedTitles, changes)
          : {
              succeededIds: [] as string[],
              failedIds: [...targets.map((title) => title.id)],
            };
        const { succeededIds, failedIds } = splitSucceededTitleIds(
          targets,
          (title, index) =>
            payload[batchItemAlias(index)]?.id === title.id ||
            inferred.succeededIds.includes(title.id),
        );
        setSelectedTitleIds(new Set(failedIds));

        const detail = batchFailureDetail(result.error, t);
        if (succeededIds.length === 0) {
          setGlobalStatus(
            withFailureDetail(t("status.bulkTitleUpdateFailed"), detail),
            { level: "ERROR" },
          );
          return;
        }

        setBulkEditDialogOpen(false);
        if (failedIds.length > 0) {
          setGlobalStatus(
            withFailureDetail(
              t("status.bulkTitleUpdatePartial", {
                count: succeededIds.length,
                failed: failedIds.length,
              }),
              detail,
            ),
            { level: "ERROR" },
          );
          return;
        }

        setGlobalStatus(
          withFailureDetail(
            t("status.bulkTitleUpdateSuccess", { count: succeededIds.length }),
            qualityProfileSkippedDetail,
          ),
          { level: qualityProfileSkippedDetail ? "WARNING" : "SUCCESS" },
        );
      } catch (error) {
        setGlobalStatus(
          withFailureDetail(
            t("status.bulkTitleUpdateFailed"),
            batchFailureDetail(error, t),
          ),
          { level: "ERROR" },
        );
      } finally {
        setBulkActionBusy(false);
      }
    },
    [
      bulkActionBusy,
      client,
      editDialogTitles,
      refetchCatalogTitlesById,
      setGlobalStatus,
      setSelectedTitleIds,
      t,
    ],
  );

  React.useEffect(() => {
    if (rootFolderValidationSnapshot === null) {
      setInvalidRootLibraryIds([]);
      setInvalidRootPathsByLibraryId({});
      setRootValidationUnavailable(false);
      setValidatedRootFolderSnapshotKey(null);
      return;
    }

    const { key, librariesWithConfiguredRoots } = rootFolderValidationSnapshot;

    if (librariesWithConfiguredRoots.length === 0) {
      setInvalidRootLibraryIds([]);
      setInvalidRootPathsByLibraryId({});
      setRootValidationUnavailable(false);
      setValidatedRootFolderSnapshotKey(key);
      return;
    }

    let cancelled = false;

    const validateRoots = async () => {
      const invalidIds = new Set<string>();
      const invalidPathsByLibraryId: Record<string, string[]> = {};
      const pathEntries = librariesWithConfiguredRoots.flatMap((library) =>
        library.roots
          .map((root) => root.path.trim())
          .filter((path) => path.length > 0)
          .map((path) => ({ libraryId: library.id, path })),
      );
      const validation = await validateLibraryRootPaths(
        pathEntries.map(({ path }) => path),
        async (path) => {
          const { error } = await client
            .query(browsePathQuery, { path }, { requestPolicy: "network-only" })
            .toPromise();
          return error;
        },
      );
      const invalidPaths = new Set(validation.invalidPaths);
      for (const { libraryId, path } of pathEntries) {
        if (!invalidPaths.has(path)) continue;
        invalidIds.add(libraryId);
        (invalidPathsByLibraryId[libraryId] ??= []).push(path);
      }

      if (!cancelled) {
        setInvalidRootLibraryIds([...invalidIds]);
        setInvalidRootPathsByLibraryId(invalidPathsByLibraryId);
        setRootValidationUnavailable(validation.unavailable);
        setValidatedRootFolderSnapshotKey(key);
      }
    };

    void validateRoots().catch((error) => {
      console.error(
        "[library-root-validation] failed to validate root folders:",
        error,
      );
      if (!cancelled) {
        setInvalidRootLibraryIds([]);
        setInvalidRootPathsByLibraryId({});
        setRootValidationUnavailable(true);
        setValidatedRootFolderSnapshotKey(key);
      }
    });

    return () => {
      cancelled = true;
    };
  }, [client, rootFolderValidationSnapshot]);

  // Edit changes per-title options and tags, saved title by title, so the
  // selection may span libraries. Only moves are limited to one library.
  const openBulkTitleEdit = React.useCallback(() => {
    if (selectedTitles.length === 0 || bulkActionBusy) {
      return;
    }
    setBulkEditDialogOpen(true);
  }, [bulkActionBusy, selectedTitles.length]);

  const openBulkTitleMove = React.useCallback(() => {
    if (
      selectedTitles.length === 0 ||
      bulkActionBusy ||
      !canMoveSelectedTitles
    ) {
      return;
    }
    setBulkMoveDialogOpen(true);
  }, [bulkActionBusy, canMoveSelectedTitles, selectedTitles.length]);

  const requestDeleteTitle = React.useCallback(
    (title: TitleRecord) => {
      setTitleToDelete(title);
      setDeleteFilesOnDisk(false);
      setTitleDeleteTypedConfirmation("");
      setTitleLinkedFilmChoice(null);
      setAlsoExcludeFromLists(false);
    },
    [setTitleDeleteTypedConfirmation, setTitleToDelete, setDeleteFilesOnDisk],
  );

  const closeDeleteTitleDialog = React.useCallback(() => {
    setTitleToDelete(null);
    setDeleteFilesOnDisk(false);
    setTitleDeleteTypedConfirmation("");
    setAlsoExcludeFromLists(false);
  }, [setDeleteFilesOnDisk, setTitleDeleteTypedConfirmation, setTitleToDelete]);

  React.useEffect(() => {
    if (!deleteFilesOnDisk) {
      setTitleDeleteTypedConfirmation("");
      setTitleLinkedFilmChoice(null);
    }
  }, [deleteFilesOnDisk]);

  const confirmDeleteTitle = React.useCallback(async () => {
    if (!titleToDelete) {
      return;
    }

    const titleId = titleToDelete.id;
    const excludeFromLists = canManageLists && alsoExcludeFromLists;
    setDeleteTitleLoadingById((previous) => ({
      ...previous,
      [titleId]: true,
    }));

    try {
      // Catalog rows may not carry external ids, so read them while the title
      // still exists. The exclusion itself is only sent after the delete.
      let exclusion: AddListExclusionInput | null = null;
      if (excludeFromLists) {
        exclusion = exclusionInputFromTitle(titleToDelete);
        if (!exclusion) {
          const lookup = await client
            .query(
              listExclusionTitleQuery,
              { id: titleId },
              { requestPolicy: "network-only" },
            )
            .toPromise()
            .catch(() => null);
          const found = lookup?.data?.title as TitleRecord | null | undefined;
          exclusion = found ? exclusionInputFromTitle(found) : null;
        }
      }

      let previewFingerprint: string | undefined;
      if (deleteFilesOnDisk) {
        if (!titleDeletePreview) {
          throw new Error("Delete preview is not ready yet.");
        }
        previewFingerprint = titleDeletePreview.fingerprint;
      }

      const result = await client
        .mutation<{
          deleteTitles?: {
            acceptedTitleIds?: string[];
            jobRun?: unknown;
          };
        }>(deleteTitlesMutation, {
          input: {
            items: [
              {
                titleId,
                ...(deleteFilesOnDisk ? { previewFingerprint } : {}),
              },
            ],
            deleteFilesOnDisk,
            ...(deleteFilesOnDisk && titleDeleteTypedConfirmation.trim()
              ? { typedConfirmation: titleDeleteTypedConfirmation.trim() }
              : {}),
            ...(deleteFilesOnDisk
              ? linkedFilmDeleteInput(
                  titleDeletePreview?.linkedFilm,
                  titleLinkedFilmChoice,
                  "title",
                )
              : {}),
          },
        })
        .toPromise();
      if (result.error) throw result.error;
      const acceptedIds = result.data?.deleteTitles?.acceptedTitleIds ?? [];
      const run = normalizeJobRun(result.data?.deleteTitles?.jobRun);
      trackQueuedTitleDeletion(acceptedIds, run);
      if (run) {
        registerInteractiveJobRun(run);
      }
      if (
        routeOverviewTitleId !== null &&
        acceptedIds.includes(routeOverviewTitleId)
      ) {
        handleCloseOverview();
      }
      setGlobalStatus(`Queued deletion for ${titleToDelete.name}.`, {
        level: "SUCCESS",
      });

      // A separate request made only after the delete was accepted, so it can
      // never change what the delete removes.
      if (excludeFromLists && acceptedIds.includes(titleId)) {
        if (!exclusion) {
          setGlobalStatus(
            t("lists.exclusions.deleteNoIds", { name: titleToDelete.name }),
            { level: "WARNING" },
          );
        } else {
          const exclusionFailed = await client
            .mutation(addListExclusionMutation, { input: exclusion })
            .toPromise()
            .then((exclusionResult) => Boolean(exclusionResult.error))
            .catch(() => true);
          if (exclusionFailed) {
            setGlobalStatus(
              t("lists.exclusions.deleteFailed", { name: titleToDelete.name }),
              { level: "ERROR" },
            );
          }
        }
      }
    } catch (error) {
      setGlobalStatus(
        titleDeleteErrorMessage(error, t, t("status.failedToDelete")),
        { level: "ERROR" },
      );
    } finally {
      setDeleteTitleLoadingById((previous) => {
        const next = { ...previous };
        delete next[titleId];
        return next;
      });
      closeDeleteTitleDialog();
    }
  }, [
    alsoExcludeFromLists,
    canManageLists,
    closeDeleteTitleDialog,
    deleteFilesOnDisk,
    client,
    handleCloseOverview,
    registerInteractiveJobRun,
    titleDeletePreview,
    titleDeleteTypedConfirmation,
    titleLinkedFilmChoice,
    t,
    titleToDelete,
    trackQueuedTitleDeletion,
    routeOverviewTitleId,
    setGlobalStatus,
    setDeleteTitleLoadingById,
  ]);

  const deleteTitleConfirmDisabled =
    deleteFilesOnDisk &&
    (titleDeletePreviewLoading ||
      !!titleDeletePreviewError ||
      !titleDeletePreview ||
      (Boolean(titleDeletePreview.linkedFilm) &&
        titleLinkedFilmChoice === null) ||
      (titleDeletePreview.requiresTypedConfirmation &&
        titleDeleteTypedConfirmation.trim() !== "DELETE"));
  const refreshLibraries = React.useCallback(async (): Promise<
    LibraryRecord[] | null
  > => {
    if (!isMediaView) {
      setLibraries([]);
      setLibrariesFacet(null);
      return [];
    }
    const permission =
      contentSettingsSection === "library" && !canManageConfig
        ? "MANAGE_LIBRARY"
        : "VIEW";
    setLibrariesLoading(true);
    try {
      const { data, error } = await client
        .query(
          librariesQuery,
          { facet: activeFacet, permission },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (error) throw error;
      const nextLibraries = (data?.libraries ?? []) as LibraryRecord[];
      setLibraries(nextLibraries);
      setLibrariesFacet(activeFacet);
      setSelectedLibraryIds((current) => {
        const normalized = normalizeLibraryFilterSelection(
          current,
          nextLibraries,
        );
        return sameStringArray(current, normalized) ? current : normalized;
      });
      return nextLibraries;
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
        { level: "ERROR" },
      );
      return null;
    } finally {
      setLibrariesLoading(false);
    }
  }, [
    activeFacet,
    canManageConfig,
    client,
    contentSettingsSection,
    isMediaView,
    setGlobalStatus,
    setSelectedLibraryIds,
    t,
  ]);

  const refreshRootValidationLibraries = React.useCallback(async (): Promise<
    LibraryRecord[] | null
  > => {
    if (!isMediaView) {
      setRootValidationLibraries([]);
      return [];
    }
    const permission =
      contentSettingsSection === "library" && !canManageConfig
        ? "MANAGE_LIBRARY"
        : "VIEW";
    setRootValidationLibrariesLoading(true);
    try {
      const { data, error } = await client
        .query(
          librariesQuery,
          { facet: null, permission },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (error) throw error;
      const nextLibraries = (data?.libraries ?? []) as LibraryRecord[];
      setRootValidationLibraries(nextLibraries);
      return nextLibraries;
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
        { level: "ERROR" },
      );
      return null;
    } finally {
      setRootValidationLibrariesLoading(false);
    }
  }, [
    canManageConfig,
    client,
    contentSettingsSection,
    isMediaView,
    setGlobalStatus,
    t,
  ]);

  // The library's roots as stored right now, with their title counts. A save
  // computes the roots it drops from this, not from the page's copy, so roots
  // added elsewhere since the page loaded are not dropped unseen. Null means
  // the read failed and the failure is already reported.
  const loadLibraryRoots = React.useCallback(
    async (libraryId: string): Promise<LibraryRootRecord[] | null> => {
      const permission =
        contentSettingsSection === "library" && !canManageConfig
          ? "MANAGE_LIBRARY"
          : "VIEW";
      try {
        const { data, error } = await client
          .query<{ libraries: Pick<LibraryRecord, "id" | "roots">[] }>(
            libraryRootTitleCountsQuery,
            { facet: null, permission },
            { requestPolicy: "network-only" },
          )
          .toPromise();
        if (error) throw error;
        const library = (data?.libraries ?? []).find(
          (candidate) => candidate.id === libraryId,
        );
        if (!library) {
          setGlobalStatus(t("settings.librarySaveFailed"), { level: "ERROR" });
          return null;
        }
        return library.roots;
      } catch (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(
            error,
            t("settings.librarySaveFailed"),
            t,
          ),
          { level: "ERROR" },
        );
        return null;
      }
    },
    [canManageConfig, client, contentSettingsSection, setGlobalStatus, t],
  );

  const loadLibrarySettings = React.useCallback(
    async (libraryId: string): Promise<LibrarySettingsRecord | null> => {
      const { data, error } = await client
        .query<{
          librarySettings: LibrarySettingsRecord;
        }>(
          librarySettingsQuery,
          { libraryId },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (error) {
        throw error;
      }
      return data?.librarySettings ?? null;
    },
    [client],
  );

  const loadFacetDownloadClientRouting = React.useCallback(
    async (
      scopeId: LibraryRecord["facet"],
    ): Promise<DownloadClientRoutingEntry[]> => {
      const { data, error } = await client
        .query<{
          downloadClientRouting: DownloadClientRoutingEntry[];
        }>(
          downloadClientRoutingQuery,
          { scopeId },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (error) {
        throw error;
      }
      return data?.downloadClientRouting ?? [];
    },
    [client],
  );

  const loadFacetIndexerRouting = React.useCallback(
    async (scopeId: LibraryRecord["facet"]): Promise<IndexerRoutingEntry[]> => {
      const { data, error } = await client
        .query<{
          indexerRouting: IndexerRoutingEntry[];
        }>(indexerRoutingQuery, { scopeId }, { requestPolicy: "network-only" })
        .toPromise();
      if (error) {
        throw error;
      }
      return data?.indexerRouting ?? [];
    },
    [client],
  );

  // A library's indexer routing is offered to catalog managers only: copying
  // the catalog's list into a library reads the catalog routing, which needs
  // that permission.
  React.useEffect(() => {
    if (
      !isMediaView ||
      contentSettingsSection !== "library" ||
      !canManageCatalogSettings
    ) {
      setLibraryIndexers([]);
      setLibraryIndexersLoading(false);
      setLibraryIndexersLoaded(false);
      return;
    }

    let cancelled = false;
    setLibraryIndexersLoading(true);
    setLibraryIndexersLoaded(false);
    void client
      .query<{ indexers: RoutingIndexer[] }>(
        libraryIndexersQuery,
        {},
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then(({ data, error }) => {
        if (cancelled) {
          return;
        }
        if (error) {
          throw error;
        }
        setLibraryIndexers(data?.indexers ?? []);
        setLibraryIndexersLoaded(true);
      })
      .catch((error) => {
        if (cancelled) {
          return;
        }
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
          { level: "ERROR" },
        );
      })
      .finally(() => {
        if (!cancelled) {
          setLibraryIndexersLoading(false);
        }
      });

    return () => {
      cancelled = true;
    };
  }, [
    canManageCatalogSettings,
    client,
    contentSettingsSection,
    isMediaView,
    setGlobalStatus,
    t,
  ]);

  React.useEffect(() => {
    const canManageDownloadClientRouting =
      canManageSystemSettings || canManageCatalogSettings;

    if (
      !isMediaView ||
      contentSettingsSection !== "library" ||
      !canManageDownloadClientRouting
    ) {
      setLibraryDownloadClients([]);
      setLibraryDownloadClientsLoading(false);
      return;
    }

    let cancelled = false;
    setLibraryDownloadClientsLoading(true);
    void client
      .query<{ downloadClientConfigs: DownloadClientRecord[] }>(
        libraryDownloadClientsQuery,
        {},
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then(({ data, error }) => {
        if (cancelled) {
          return;
        }
        if (error) {
          throw error;
        }
        setLibraryDownloadClients(data?.downloadClientConfigs ?? []);
      })
      .catch((error) => {
        if (cancelled) {
          return;
        }
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
          { level: "ERROR" },
        );
      })
      .finally(() => {
        if (!cancelled) {
          setLibraryDownloadClientsLoading(false);
        }
      });

    return () => {
      cancelled = true;
    };
  }, [
    canManageCatalogSettings,
    canManageSystemSettings,
    client,
    contentSettingsSection,
    isMediaView,
    setGlobalStatus,
    t,
  ]);

  const createLibrary = React.useCallback(
    async (input: {
      name: string;
      roots: RootFolderOption[];
      settings?: LibrarySettingsDraft;
    }) => {
      setLibrarySettingsSaving(true);
      try {
        const { data, error } = await client
          .mutation<{ createLibrary: LibraryRecord }>(createLibraryMutation, {
            input: {
              facet: activeFacet,
              name: input.name,
              roots: libraryRootsInput(input.roots),
              settings: librarySettingsInput(input.settings),
            },
          })
          .toPromise();
        if (error) throw error;
        // The library list and its roots scope the pending import badge.
        dispatchNavigationBadgesRefresh();
        const library = data?.createLibrary ?? null;
        await refreshLibraries();
        await refreshRootValidationLibraries();
        if (library) {
          setSelectedLibraryIds([library.id]);
          setGlobalStatus(t("settings.libraryCreated"), { level: "SUCCESS" });
        }
        return library;
      } catch (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(
            error,
            t("settings.librarySaveFailed"),
            t,
          ),
          { level: "ERROR" },
        );
        return null;
      } finally {
        setLibrarySettingsSaving(false);
      }
    },
    [
      activeFacet,
      client,
      refreshLibraries,
      refreshRootValidationLibraries,
      setGlobalStatus,
      setSelectedLibraryIds,
      t,
    ],
  );

  const updateLibrary = React.useCallback(
    async (
      libraryId: string,
      input: {
        name: string;
        roots: RootFolderOption[];
        /** Stored roots the operator confirmed removing with this save. */
        removedRootIds?: string[];
        settings?: LibrarySettingsDraft;
      },
    ) => {
      setLibrarySettingsSaving(true);
      try {
        const { data, error } = await client
          .mutation<{ updateLibrary: LibraryRecord }>(updateLibraryMutation, {
            input: {
              libraryId,
              name: input.name,
              roots: libraryRootsInput(input.roots),
              ...(input.removedRootIds && input.removedRootIds.length > 0
                ? { removedRootIds: input.removedRootIds }
                : {}),
              settings: librarySettingsInput(input.settings),
            },
          })
          .toPromise();
        if (error) throw error;
        // The library list and its roots scope the pending import badge.
        dispatchNavigationBadgesRefresh();
        const library = data?.updateLibrary ?? null;
        await refreshLibraries();
        await refreshRootValidationLibraries();
        if (library) {
          const removedTitleCount = library.removedTitleCount ?? 0;
          if (removedTitleCount > 0) {
            setGlobalStatus(
              t("settings.libraryRootsRemovedTitles", {
                count: removedTitleCount,
              }),
              { level: "SUCCESS" },
            );
          } else {
            setGlobalStatus(t("settings.librarySaved"), { level: "SUCCESS" });
          }
        }
        return library;
      } catch (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(
            error,
            t("settings.librarySaveFailed"),
            t,
          ),
          { level: "ERROR" },
        );
        return null;
      } finally {
        setLibrarySettingsSaving(false);
      }
    },
    [
      client,
      refreshLibraries,
      refreshRootValidationLibraries,
      setGlobalStatus,
      t,
    ],
  );

  const deleteLibrary = React.useCallback(
    async (libraryId: string) => {
      setLibrarySettingsSaving(true);
      try {
        const { data, error } = await client
          .mutation<{
            deleteLibrary?: { id?: string; jobRun?: unknown };
          }>(deleteLibraryMutation, {
            id: libraryId,
          })
          .toPromise();
        if (error) throw error;
        const run = normalizeJobRun(data?.deleteLibrary?.jobRun);
        if (!data?.deleteLibrary?.id || !run) {
          throw new Error(t("settings.libraryDeleteFailed"));
        }
        trackJobRun(run, (terminalRun) => {
          const completed = terminalRun.status === "COMPLETED";
          void Promise.resolve()
            .then(async () => {
              if (completed) {
                // The library list and its roots scope the pending import badge.
                dispatchNavigationBadgesRefresh();
                setSelectedLibraryIds((current) =>
                  current.filter(
                    (selectedLibraryId) => selectedLibraryId !== libraryId,
                  ),
                );
              }
              await refreshLibraries();
              await refreshRootValidationLibraries();
            })
            .catch((refreshError: unknown) => {
              console.error(
                "[library-settings] refresh after library deletion failed:",
                refreshError,
              );
            })
            .finally(() => {
              if (completed) {
                setGlobalStatus(t("settings.libraryDeleted"), {
                  level: "SUCCESS",
                });
                return;
              }
              const reason = libraryDeletionFailureReason(terminalRun);
              const reasonKey = reason ? ERROR_REASON_KEYS[reason] : undefined;
              setGlobalStatus(
                reasonKey
                  ? t(reasonKey)
                  : (terminalRun.errorText ??
                      t("settings.libraryDeleteFailed")),
                { level: "ERROR" },
              );
            });
        });
        setGlobalStatus(t("settings.libraryDeleteQueued"), {
          level: "SUCCESS",
        });
        return true;
      } catch (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(
            error,
            t("settings.libraryDeleteFailed"),
            t,
          ),
          { level: "ERROR" },
        );
        return false;
      } finally {
        setLibrarySettingsSaving(false);
      }
    },
    [
      client,
      refreshLibraries,
      refreshRootValidationLibraries,
      setGlobalStatus,
      setSelectedLibraryIds,
      t,
      trackJobRun,
    ],
  );

  const handleLibraryScan = React.useCallback(
    async (libraryId?: string) => {
      const targetLibraryId = libraryId ?? effectiveLibraryScanTargetId;
      if (!targetLibraryId) {
        setGlobalStatus("Choose a library to scan.");
        return;
      }
      if (getActiveSession(activeFacet, targetLibraryId)) {
        setLibraryScanUiStateByLibraryId((current) => ({
          ...current,
          [targetLibraryId]: {
            loading: false,
            sessionId: current[targetLibraryId]?.sessionId ?? null,
            notice: t("settings.libraryScanAlreadyRunning", {
              facet: activeFacetLabel,
            }),
            summary: current[targetLibraryId]?.summary ?? null,
          },
        }));
        return;
      }

      setLibraryScanUiStateByLibraryId((current) => ({
        ...current,
        [targetLibraryId]: {
          loading: true,
          sessionId: null,
          notice: null,
          summary: null,
        },
      }));
      try {
        const result = await client
          .mutation(scanLibraryMutation, {
            input: { libraryId: targetLibraryId },
          })
          .toPromise();
        if (result.error) throw result.error;
        const sessionId = result.data?.scanLibrary?.sessionId ?? null;
        setLibraryScanUiStateByLibraryId((current) => ({
          ...current,
          [targetLibraryId]: {
            ...(current[targetLibraryId] ?? {
              notice: null,
              summary: null,
            }),
            loading: false,
            sessionId,
          },
        }));
        void refreshLibraryScanSessions().catch((error) => {
          console.error(
            "[library-scan] failed to refresh active scan sessions:",
            error,
          );
        });
      } catch (error) {
        console.error("[library-scan] mutation failed:", error);
        if (
          hasGraphQlErrorReason(
            error,
            "LIBRARY_SCAN_ALREADY_RUNNING",
            "VALIDATION_ERROR",
          )
        ) {
          setLibraryScanUiStateByLibraryId((current) => ({
            ...current,
            [targetLibraryId]: {
              loading: false,
              sessionId: current[targetLibraryId]?.sessionId ?? null,
              notice: t("settings.libraryScanAlreadyRunning", {
                facet: activeFacetLabel,
              }),
              summary: current[targetLibraryId]?.summary ?? null,
            },
          }));
          return;
        }
        if (
          error != null &&
          typeof error === "object" &&
          "networkError" in error &&
          (error as { networkError?: unknown }).networkError != null
        ) {
          toast.error(
            userFacingGraphQlErrorMessage(
              error,
              t("settings.libraryScanFailed"),
              t,
            ),
          );
          setGlobalStatus(
            userFacingGraphQlErrorMessage(
              error,
              t("settings.libraryScanFailed"),
              t,
            ),
            { level: "ERROR" },
          );
          return;
        }
        setGlobalStatus(
          userFacingGraphQlErrorMessage(
            error,
            t("settings.libraryScanFailed"),
            t,
          ),
          { level: "ERROR" },
        );
      } finally {
        setLibraryScanUiStateByLibraryId((current) => ({
          ...current,
          [targetLibraryId]: {
            ...(current[targetLibraryId] ?? {
              sessionId: null,
              notice: null,
              summary: null,
            }),
            loading: false,
          },
        }));
      }
    },
    [
      activeFacet,
      activeFacetLabel,
      client,
      effectiveLibraryScanTargetId,
      getActiveSession,
      refreshLibraryScanSessions,
      setGlobalStatus,
      t,
    ],
  );

  React.useEffect(() => {
    if (!titleStatus) {
      setTitleStatus(t("title.noManaged"));
    }
  }, [t, titleStatus, setTitleStatus]);

  React.useEffect(() => {
    if (shouldLoadCatalogTitles) {
      return;
    }
    void refreshLibraries();
  }, [refreshLibraries, shouldLoadCatalogTitles]);

  React.useLayoutEffect(() => {
    if (shouldLoadCatalogTitles) {
      return;
    }

    catalogBootstrapRequestSeqRef.current += 1;
    catalogBootstrapInFlightKeyRef.current = null;
    setCatalogBootstrapState((current) =>
      current.key === "" && current.phase === "resolving"
        ? current
        : { key: "", phase: "resolving", error: null },
    );
  }, [shouldLoadCatalogTitles]);

  React.useEffect(() => {
    if (contentSettingsSection !== "library" || !isMediaView) {
      setRootValidationLibraries([]);
      setRootValidationLibrariesLoading(false);
      return;
    }
    void refreshRootValidationLibraries();
  }, [contentSettingsSection, isMediaView, refreshRootValidationLibraries]);

  // Load media settings once per view/scope change (subscription handles live updates).
  // Deferred pattern: StrictMode unmount/remount cancels the stale call.
  React.useEffect(() => {
    if (!shouldLoadMediaSettings) return;
    let cancelled = false;
    const timer = setTimeout(() => {
      if (!cancelled) void refreshMediaSettings();
    }, 0);
    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  }, [shouldLoadMediaSettings, refreshMediaSettings]);

  React.useEffect(() => {
    if (!isMediaView) {
      return;
    }

    const isGeneralSettingsSection =
      contentSettingsSection === "library" ||
      contentSettingsSection === "general";
    const isRoutingSection = contentSettingsSection === "routing";

    if (shouldLoadCatalogTitles) {
      if (!catalogFiltersSettled) return;
      if (catalogSurfaceState.phase === "resolving") {
        if (catalogBootstrapInFlightKeyRef.current === catalogBootstrapKey) {
          return;
        }

        const requestSeq = ++catalogBootstrapRequestSeqRef.current;
        catalogBootstrapInFlightKeyRef.current = catalogBootstrapKey;
        skipNextCatalogOverviewReloadRef.current = false;
        setCatalogBootstrapState({
          key: catalogBootstrapKey,
          phase: "resolving",
          error: null,
        });

        const commitBootstrapState = (
          phase: CatalogSurfacePhase,
          error: string | null = null,
        ) => {
          if (catalogBootstrapRequestSeqRef.current !== requestSeq) {
            return;
          }

          catalogBootstrapInFlightKeyRef.current = null;
          skipNextCatalogOverviewReloadRef.current = true;
          setCatalogBootstrapState({
            key: catalogBootstrapKey,
            phase,
            error,
          });
        };

        void (async () => {
          const nextLibraries = await refreshLibraries();
          if (catalogBootstrapRequestSeqRef.current !== requestSeq) {
            return;
          }
          if (nextLibraries === null) {
            commitBootstrapState("error", t("status.failedToLoad"));
            return;
          }

          const normalizedSelectedLibraryIds = normalizeLibraryFilterSelection(
            selectedLibraryIds,
            nextLibraries,
          );
          if (
            !sameStringArray(selectedLibraryIds, normalizedSelectedLibraryIds)
          ) {
            catalogBootstrapInFlightKeyRef.current = null;
            setSelectedLibraryIds(normalizedSelectedLibraryIds);
            return;
          }

          const scopedLibraries =
            normalizedSelectedLibraryIds.length === 0 ||
            normalizedSelectedLibraryIds.includes(ALL_LIBRARIES_VALUE)
              ? nextLibraries
              : nextLibraries.filter((library) =>
                  normalizedSelectedLibraryIds.includes(library.id),
                );
          const configuredLibraries =
            configuredCatalogLibraries(scopedLibraries);
          let hasConfiguredRoots = configuredLibraries.length > 0;

          // Titles are loaded even without a configured root: the root prompt
          // only replaces an empty catalog, never one that has titles.
          const nextTitles = await reloadTitles(
            debouncedTitleFilter,
            normalizedSelectedLibraryIds,
            { mode: "initial" },
          );
          if (catalogBootstrapRequestSeqRef.current !== requestSeq) {
            return;
          }
          if (nextTitles === null) {
            commitBootstrapState("error", t("status.failedToLoad"));
            return;
          }

          let rootValidationState: CatalogRootValidationState = "notRun";
          if (canManageLibrarySettings && nextTitles.length === 0) {
            const configuredRootPaths = [
              ...new Set(
                configuredLibraries.flatMap((library) =>
                  library.roots
                    .map((root) => root.path.trim())
                    .filter((path) => path.length > 0),
                ),
              ),
            ];
            const validation = await validateLibraryRootPaths(
              configuredRootPaths,
              async (path) => {
                const { error } = await client
                  .query(
                    browsePathQuery,
                    { path },
                    { requestPolicy: "network-only" },
                  )
                  .toPromise();
                return error;
              },
            );
            if (catalogBootstrapRequestSeqRef.current !== requestSeq) {
              return;
            }
            rootValidationState = catalogRootValidationState(validation);
            hasConfiguredRoots =
              configuredCatalogLibraries(
                scopedLibraries,
                validation.invalidPaths,
              ).length > 0;
          }

          commitBootstrapState(
            resolveCatalogSurfacePhase({
              canManageLibrarySettings,
              hasConfiguredRoots,
              loadedTitleCount: nextTitles.length,
              rootValidationState,
            }),
          );
        })().catch((error) => {
          console.error(
            "[catalog-bootstrap] failed to resolve catalog:",
            error,
          );
          commitBootstrapState(
            "error",
            userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
          );
        });
        setRoutingInitLoading(false);
        return;
      }

      if (
        catalogSurfaceState.phase === "rootsMissing" ||
        catalogSurfaceState.phase === "rootsInvalid" ||
        catalogSurfaceState.phase === "error"
      ) {
        setRoutingInitLoading(false);
        return;
      }

      if (skipNextCatalogOverviewReloadRef.current) {
        skipNextCatalogOverviewReloadRef.current = false;
      } else if (
        catalogQueryKeyRef.current !==
        titleCatalogQueryKey({
          facet: activeFacet,
          query: debouncedTitleFilter.trim(),
          libraryIds: selectedLibraryIds,
          filters: effectiveTitleQuickFilters,
          advancedFilters: effectiveAdvancedTitleFilters,
          sort: effectiveTitleCatalogSort,
          projection: titleCatalogProjection,
        })
      ) {
        void reloadTitles(debouncedTitleFilter, undefined, {
          mode: "background",
        });
      }
      setRoutingInitLoading(false);
      return;
    }
    if (isRoutingSection) {
      let cancelled = false;
      setRoutingInitLoading(true);
      void client
        .query(routingPageInitQuery, { scopeId: activeQualityScopeId })
        .toPromise()
        .then(({ data, error }) => {
          if (cancelled) {
            return;
          }
          if (error) {
            throw error;
          }
          hydrateDownloadClientRouting(
            data?.downloadClientConfigs || [],
            data.downloadClientRouting || [],
          );
          hydrateIndexerRouting(
            data?.indexers || [],
            data.indexerRouting || [],
          );
        })
        .catch((error) => {
          if (cancelled) {
            return;
          }
          setGlobalStatus(
            userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
            { level: "ERROR" },
          );
        })
        .finally(() => {
          if (!cancelled) {
            setRoutingInitLoading(false);
          }
        });

      return () => {
        cancelled = true;
      };
    }
    setRoutingInitLoading(false);
    if (isGeneralSettingsSection && canManageConfig) {
      void refreshRuleSets();
    }
  }, [
    activeFacet,
    activeQualityScopeId,
    catalogBootstrapKey,
    catalogFiltersSettled,
    catalogSurfaceState.phase,
    canManageConfig,
    canManageLibrarySettings,
    client,
    contentSettingsSection,
    refreshLibraries,
    hydrateDownloadClientRouting,
    hydrateIndexerRouting,
    isMediaView,
    refreshRuleSets,
    debouncedTitleFilter,
    effectiveAdvancedTitleFilters,
    effectiveTitleCatalogSort,
    effectiveTitleQuickFilters,
    reloadTitles,
    selectedLibraryIds,
    setGlobalStatus,
    setMonitoredTitles,
    setSelectedLibraryIds,
    shouldLoadCatalogTitles,
    t,
    titleCatalogProjection,
    view,
  ]);

  const addDiscoveryFacet = addDiscoveryDialogTarget?.facet ?? activeFacet;
  const addDiscoveryResult =
    addDiscoveryDialogTarget?.result ?? EMPTY_SEARCH_RESULT;
  const requestDiscoveryFacet =
    requestDiscoveryDialogTarget?.facet ?? activeFacet;
  const requestDiscoveryResult =
    requestDiscoveryDialogTarget?.result ?? EMPTY_SEARCH_RESULT;
  const handleAddDiscoveryDialogOpenChange = (open: boolean) => {
    if (!open) {
      setAddDiscoveryDialogTarget(null);
    }
  };
  const handleRequestDiscoveryDialogOpenChange = (open: boolean) => {
    if (!open) {
      setRequestDiscoveryDialogTarget(null);
    }
  };

  return (
    <>
      <MediaContentView
        state={{
          view,
          contentSettingsSection,
          canManageConfig,
          canManageSystemSettings,
          canManageCatalogSettings,
          canManageLibrarySettings,
          contentSettingsLabel,
          moviesPath,
          setMoviesPath,
          seriesPath,
          setSeriesPath,
          saveSetting,
          localPathStyle,
          mediaSettingsLoading,
          librarySettingsSaving,
          qualityProfiles: qualityProfiles,
          qualityProfileEntries,
          qualityProfileParseError,
          globalScoringPersona,
          categoryQualityProfileOverrides,
          categoryRequiredAudioLanguages,
          saveCategoryRequiredAudioLanguages,
          categoryAudioLanguagePreferences,
          saveCategoryAudioLanguagePreferences,
          categoryPersonaSelections,
          activeQualityScopeId,
          categoryFolderTemplates,
          setCategoryFolderTemplates,
          categorySeasonFolderTemplates,
          setCategorySeasonFolderTemplates,
          categoryUseSeasonFolders,
          setCategoryUseSeasonFolders,
          categorySpecialsFolderTemplates,
          setCategorySpecialsFolderTemplates,
          categoryRenameTemplates,
          setCategoryRenameTemplates,
          categoryRenameEnabled,
          setCategoryRenameEnabled,
          categoryRenameCollisionPolicies,
          setCategoryRenameCollisionPolicies,
          categoryRenameMissingMetadataPolicies,
          setCategoryRenameMissingMetadataPolicies,
          categoryFillerPolicies,
          setCategoryFillerPolicies,
          categoryRecapPolicies,
          setCategoryRecapPolicies,
          categoryMonitorSpecials,
          setCategoryMonitorSpecials,
          categoryInterSeasonMovies,
          setCategoryInterSeasonMovies,
          categoryMonitorFillerMovies,
          setCategoryMonitorFillerMovies,
          nfoWriteOnImport,
          setNfoWriteOnImport,
          plexmatchWriteOnImport,
          setPlexmatchWriteOnImport,
          afterFileDelete,
          setAfterFileDelete,
          importMode,
          setImportMode,
          setPermissionsLinux,
          setSetPermissionsLinux,
          fileChmod,
          setFileChmod,
          folderChmod,
          setFolderChmod,
          chownGroup,
          setChownGroup,
          qualityProfileInheritValue: QUALITY_PROFILE_INHERIT_VALUE,
          toProfileOptions,
          handleFacetPersonaSave: saveCategoryScoringPersonaOverride,
          saveCategoryQualityProfileOverride,
          updateCategoryMediaProfileSettings,
          mediaSettingsSaving,
          titleNameForQueue,
          setTitleNameForQueue,
          queueFacet,
          setQueueFacet,
          addTvdbCandidateToCatalog: addTvdbToCatalog,
          monitoredForQueue,
          setMonitoredForQueue,
          seasonFoldersForQueue,
          setSeasonFoldersForQueue,
          minAvailabilityForQueue,
          setMinAvailabilityForQueue,
          tvdbCandidates,
          onAddSubmit,
          titleFilter,
          setTitleFilter,
          refreshTitles,
          refetchCatalogTitles: refetchCatalogTitlesById,
          titleLoading,
          catalogTotalTitleCount: catalogPaginationState.totalCount,
          catalogBulkLoadedCount,
          catalogManagedBytes: catalogPaginationState.managedBytes,
          catalogHasMoreTitles:
            catalogPaginationState.hasMore && !catalogPageError,
          catalogPageError,
          catalogListingKey: catalogPaginationState.queryKey,
          retryCatalogPage,
          catalogLoadingMoreTitles: catalogPaginationState.loadingMore,
          loadMoreCatalogTitles,
          titleCatalogSortKey: titleCatalogSort.key,
          titleCatalogSortDirection: titleCatalogSort.direction,
          updateTitleCatalogSort,
          visibleTitleTableColumns,
          setTitleTableColumnVisible,
          catalogBootstrapLoading,
          catalogInitialLoadComplete,
          catalogSurfacePhase: catalogSurfaceState.phase,
          catalogSurfaceError: catalogSurfaceState.error,
          retryCatalogBootstrap,
          monitoredTitles: visibleTitles,
          titleContextTitles: titleContextSourceTitles,
          catalogDiscoveryGroups: activeCatalogDiscoveryGroups,
          canViewCatalog,
          canManageTitle,
          canRequestMedia,
          canManageCatalogDiscovery,
          canRequestCatalogDiscovery,
          manageableDiscoveryFacets,
          requestableDiscoveryFacets,
          onCatalogDiscoveryAction: handleCatalogDiscoveryAction,
          titleQuickFilters,
          titleQuickFilterCounts,
          advancedTitleFilters,
          titleCatalogFilterOptions,
          titleCatalogFilterOptionsError,
          retryTitleCatalogFilterOptions: refreshTitleCatalogFilterOptions,
          updateAdvancedTitleFilters,
          clearAdvancedTitleFilters,
          catalogSavedFilters,
          toggleTitleQuickMonitoringFilter,
          toggleTitleQuickStatusFilter,
          clearTitleQuickFilters,
          queueExisting,
          toggleTitleMonitored,
          runInteractiveSearchForTitle,
          queueExistingFromRelease,
          queueAdditionalFromRelease,
          isTogglingTitleMonitoredById: titleMonitoringLoadingById,
          downloadClients,
          activeScopeRouting,
          activeScopeRoutingOrder,
          downloadClientRoutingLoading:
            downloadClientRoutingLoading || routingInitLoading,
          downloadClientRoutingSaving,
          updateDownloadClientRoutingForScope,
          moveDownloadClientInScope,
          indexers,
          activeScopeIndexerRouting,
          activeScopeIndexerRoutingOrder,
          indexerRoutingLoading: indexerRoutingLoading || routingInitLoading,
          indexerRoutingSaving,
          setIndexerEnabledForScope,
          updateIndexerRoutingForScope,
          moveIndexerInScope,
          ruleSets,
          rulesLoading,
          rulesSaving,
          onToggleRuleFacet,
          libraryScanLoading: libraryScanInProgress,
          libraryScanDisabled:
            libraryScanInProgress || effectiveLibraryScanTargetId == null,
          libraryScanNotice,
          libraryScanSummary,
          libraries,
          librariesLoading,
          libraryDownloadClients,
          libraryDownloadClientsLoading,
          libraryIndexers,
          libraryIndexersLoading,
          libraryIndexersLoaded,
          rootValidationLibraries,
          rootValidationLibrariesLoading,
          rootValidationUnavailable,
          invalidRootPathsByLibraryId,
          selectedLibraryIds,
          allLibrariesValue: ALL_LIBRARIES_VALUE,
          setSelectedLibraryIds,
          loadLibrarySettings,
          loadLibraryRoots,
          loadFacetDownloadClientRouting,
          loadFacetIndexerRouting,
          createLibrary,
          updateLibrary,
          deleteLibrary,
          onOpenOverview,
          onCloseOverview: handleCloseOverview,
          updateMovieTitleOptions,
          refreshMovieTitleOptions,
          selectedOverviewTitleId,
          selectedOverviewTitle: selectedOverviewTitleRecord,
          selectedOverviewDetailLoading,
          routeOverviewPending,
          routeOverviewEpisodeId,
          saveCatalogPageScroll,
          selectedOverviewBlocklistEntries,
          reloadSelectedOverviewBlocklist,
          selectedOverviewExternalSubtitles,
          refreshSelectedOverviewExternalSubtitles,
          makeSelectedOverviewMovieFilePrimary,
          selectedOverviewPrimaryMovieFileUpdatingId,
          recordCriticalCatalogMutation,
          setSelectedOverviewTitleId: selectOverviewTitle,
          clearSelectedOverviewTitle,
          scanLibrary: handleLibraryScan,
          deleteCatalogTitle: requestDeleteTitle,
          trackQueuedTitleDeletion,
          isDeletingCatalogTitleById: deleteTitleLoadingById,
          isMobile,
          viewMode: effectiveViewMode,
          viewModePending,
          setViewMode,
          selectedTitleIds,
          toggleTitleSelection,
          toggleAllVisibleTitles,
          clearSelectedTitles,
          bulkActionBusy,
          bulkMonitorTitles,
          openBulkTitleEdit,
          openBulkTitleDelete,
          openBulkTitleRename,
          canRenameSelectedTitles,
          openBulkTitleMove,
          canMoveSelectedTitles,
        }}
      />
      {canManageTitle ? (
        <AddToCatalogDialog
          open={addDiscoveryDialogTarget !== null}
          onOpenChange={handleAddDiscoveryDialogOpenChange}
          result={addDiscoveryResult}
          facet={addDiscoveryFacet}
          catalogQualityProfileOptions={catalogQualityProfileOptions}
          catalogConfigLoading={catalogConfigLoading}
          defaultQualityProfileId={resolveDefaultQualityProfileIdForFacet(
            addDiscoveryFacet,
          )}
          manageableLibraries={librariesByFacet[addDiscoveryFacet] ?? []}
          rootFolderOptions={rootFoldersByFacet[addDiscoveryFacet] ?? []}
          monitorSpecialsByFacet={catalogAddDefaults.monitorSpecials}
          onAdd={(result, facet, options) =>
            // The catalog reload rides the catalog-titles event, same as an add
            // made from global search.
            addMetadataSearchResultToCatalog(result, facet, options)
          }
        />
      ) : null}
      {canRequestMedia ? (
        <RequestMediaDialog
          open={requestDiscoveryDialogTarget !== null}
          onOpenChange={handleRequestDiscoveryDialogOpenChange}
          result={requestDiscoveryResult}
          facet={requestDiscoveryFacet}
          requestableLibraries={
            requestableLibrariesByFacet[requestDiscoveryFacet] ?? []
          }
          qualityProfileOptions={catalogQualityProfileOptions}
          onRequest={async (result, facet, options) => {
            const accepted = await requestMetadataSearchResult(
              result,
              facet,
              options,
            );
            // A request that adds a title reaches the list through its
            // title_added event, one title at a time.
            if (accepted) {
              await refreshCatalogDiscovery(true);
            }
            return accepted;
          }}
        />
      ) : null}
      <BulkTitleEditDialog
        open={bulkEditDialogOpen}
        onOpenChange={setBulkEditDialogOpen}
        view={view}
        selectedTitles={editDialogTitles}
        qualityProfiles={qualityProfiles}
        busy={bulkActionBusy}
        onSubmit={applyBulkTitleOptions}
      />
      <MoveTitlesDialog
        open={bulkMoveDialogOpen}
        onOpenChange={setBulkMoveDialogOpen}
        titles={bulkMoveTitles}
        libraries={bulkMoveLibraries}
        initialRootId={null}
      />
      <ConfirmDialog
        open={bulkDeleteDialogOpen}
        title={t("title.bulkDeleteTitle")}
        description={t("title.bulkDeleteDescription", {
          count: selectedTitles.length,
        })}
        confirmLabel={t("label.delete")}
        cancelLabel={t("label.cancel")}
        isBusy={bulkActionBusy}
        confirmDisabled={bulkDeleteConfirmDisabled}
        onConfirm={confirmBulkDeleteTitles}
        onCancel={closeBulkDeleteDialog}
      >
        <div className="space-y-3">
          <label className="flex items-center gap-2">
            <Checkbox
              checked={bulkDeleteFilesOnDisk}
              onCheckedChange={(checked) =>
                setBulkDeleteFilesOnDisk(checked === true)
              }
              disabled={bulkActionBusy}
            />
            <span className="text-xs text-card-foreground">
              {t("title.deleteFilesOnDisk")}
            </span>
          </label>
          {canManageLists ? (
            <label className="flex items-center gap-2">
              <Checkbox
                id="bulk-delete-exclude-from-lists"
                checked={bulkDeleteExcludeFromLists}
                onCheckedChange={(checked) =>
                  setBulkDeleteExcludeFromLists(checked === true)
                }
                disabled={bulkActionBusy}
              />
              <span className="text-xs text-card-foreground">
                {t("lists.exclusions.deleteCheckbox")}
              </span>
            </label>
          ) : null}
          {bulkDeleteFilesOnDisk ? (
            <DeletePreviewSummary
              preview={bulkDeletePreview}
              loading={bulkDeletePreviewLoading}
              error={bulkDeletePreviewError}
              typedConfirmation={bulkDeleteTypedConfirmation}
              onTypedConfirmationChange={setBulkDeleteTypedConfirmation}
            />
          ) : null}
          {bulkDeleteFilesOnDisk && bulkLinkedFilmTitleIds.length > 0 ? (
            <LinkedFilmChoiceRadios
              names={t("deletePreview.linkedFilm.outsideSelection", {
                count: bulkLinkedFilmTitleIds.length,
              })}
              target="title"
              choice={bulkLinkedFilmChoice}
              onChoiceChange={setBulkLinkedFilmChoice}
              disabled={bulkActionBusy}
              bothAllowed={bulkLinkedFilmBothAllowed}
              bothPaths={bulkLinkedFilmOthers.flatMap((other) =>
                other.otherVisible && other.titleName
                  ? [
                      t("deletePreview.linkedFilm.otherTitleSummary", {
                        name: other.titleName,
                        size: formatBytes(other.sizeBytes),
                        count: other.fileCount ?? "—",
                      }),
                    ]
                  : [],
              )}
            />
          ) : null}
        </div>
      </ConfirmDialog>
      <ConfirmDialog
        open={bulkRenameDialogOpen}
        title={t("title.bulkRenameTitle")}
        description={t("title.bulkRenameDescription", {
          count: selectedTitles.length,
        })}
        confirmLabel={t("rename.applyButton")}
        cancelLabel={t("label.cancel")}
        contentClassName="max-w-4xl"
        confirmButtonVariant="primary"
        confirmButtonId="bulk-rename-apply"
        isBusy={bulkActionBusy}
        confirmDisabled={bulkRenameConfirmDisabled}
        onConfirm={confirmBulkRenameTitles}
        onCancel={closeBulkRenameDialog}
      >
        <BulkRenamePreviewSummary
          titles={selectedTitles}
          plansByTitleId={bulkRenamePlansByTitleId}
          summary={bulkRenameSummary}
          loading={bulkRenamePreviewLoading}
          error={bulkRenamePreviewError}
        />
      </ConfirmDialog>
      <ConfirmDialog
        open={titleToDelete !== null}
        title={t("label.delete")}
        description={
          titleToDelete
            ? t("status.deleteCatalogConfirm", { name: titleToDelete.name })
            : t("label.delete")
        }
        confirmLabel={t("label.delete")}
        cancelLabel={t("label.cancel")}
        isBusy={
          titleToDelete !== null
            ? !!deleteTitleLoadingById[titleToDelete.id]
            : false
        }
        contentId="title-delete-dialog"
        confirmButtonId="title-delete-confirm"
        cancelButtonId="title-delete-cancel"
        confirmDisabled={deleteTitleConfirmDisabled}
        onConfirm={confirmDeleteTitle}
        onCancel={closeDeleteTitleDialog}
      >
        <div className="space-y-3">
          <label className="flex items-center gap-2">
            <Checkbox
              id="title-delete-files-on-disk"
              checked={deleteFilesOnDisk}
              onCheckedChange={(checked) =>
                setDeleteFilesOnDisk(checked === true)
              }
              disabled={
                titleToDelete !== null
                  ? !!deleteTitleLoadingById[titleToDelete.id]
                  : false
              }
            />
            <span className="text-xs text-card-foreground">
              {t("title.deleteFilesOnDisk")}
            </span>
          </label>
          {canManageLists ? (
            <label className="flex items-center gap-2">
              <Checkbox
                id="title-delete-exclude-from-lists"
                checked={alsoExcludeFromLists}
                onCheckedChange={(checked) =>
                  setAlsoExcludeFromLists(checked === true)
                }
                disabled={
                  titleToDelete !== null
                    ? !!deleteTitleLoadingById[titleToDelete.id]
                    : false
                }
              />
              <span className="text-xs text-card-foreground">
                {t("lists.exclusions.deleteCheckbox")}
              </span>
            </label>
          ) : null}
          {deleteFilesOnDisk ? (
            <DeletePreviewSummary
              preview={titleDeletePreview}
              loading={titleDeletePreviewLoading}
              error={titleDeletePreviewError}
              errorReason={titleDeletePreviewErrorReason}
              onRemoveFromCatalogOnly={() => setDeleteFilesOnDisk(false)}
              typedConfirmation={titleDeleteTypedConfirmation}
              onTypedConfirmationChange={setTitleDeleteTypedConfirmation}
              typedConfirmationPromptId="title-delete-typed-confirmation-prompt"
              typedConfirmationInputId="title-delete-typed-confirmation"
              linkedFilm={{
                target: "title",
                choice: titleLinkedFilmChoice,
                onChoiceChange: setTitleLinkedFilmChoice,
              }}
            />
          ) : null}
        </div>
      </ConfirmDialog>
      {replaceConflictDialog}
    </>
  );
});
