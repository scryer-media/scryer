import { useTitleDiscImport } from "@/components/containers/optical-disc-import";
import * as React from "react";
import {
  RefreshScoresButton,
  scoreRefreshMenuEntries,
  useScoreRefresh,
} from "@/components/common/refresh-scores-button";
import { useAuth } from "@/lib/hooks/use-auth";
import { canManageLibrarySubtitles } from "@/lib/utils/permissions";
import { useEpisodeSubtitleSearch } from "@/lib/hooks/use-episode-subtitle-search";
import { episodeSelectionActions } from "@/lib/utils/episode-subtitle-search";
import { FolderOpen, Trash2, X, Captions } from "lucide-react";
import { Button } from "@/components/ui/button";
import { IconButton } from "@/components/ui/icon-button";
import {
  useItemMenu,
  useItemMenuGesture,
  type ItemMenuEntry,
} from "@/components/ui/item-menu";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Clapperboard } from "lucide-react";
import { useNavigate } from "react-router";
import { useClient } from "urql";
import { useGrab } from "@/lib/hooks/use-grab";
import type { Release } from "@/lib/types";
import { useTranslate } from "@/lib/context/translate-context";
import { facetById } from "@/lib/facets/registry";
import { titleFilesPath } from "@/lib/utils/library-files-url";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import { useDownloadConflictConfirmation } from "@/components/common/download-conflict-confirmation";
import { grabErrorMessage } from "@/lib/utils/http-release-error-message";
import { isAbortError } from "@/lib/graphql/urql-client";
import {
  runIterativeReleaseSearch,
  titleReleaseSearchInput,
  type InteractiveSearchIndexerProgress,
} from "@/lib/graphql/release-search";
import {
  hasPrimaryMediaFile,
  releaseQueueScopeInput,
} from "@/lib/utils/release-queue-scope";
import { TitlePosterSlot } from "@/components/title-poster-slot";
import {
  SERIES_OVERVIEW_DELETE_SELECTED_EPISODES_ID,
  seriesOverviewSeriesMovieRowId,
} from "@/lib/utils/dom-ids";
import {
  assertNoReplaceConflict,
  retryWithReplaceOnConflict,
} from "@/lib/utils/download-conflicts";
import type {
  CollectionEpisode,
  EpisodeMediaFile,
  SeriesMovieLink,
  TitleCollection,
  TitleDetail,
  TitleHistoryEvent,
  TitleReleaseBlocklistEntry,
} from "@/components/containers/series-overview-container";
import type {
  DownloadDisplayState,
  DownloadQueueItem,
} from "@/lib/types/download-queue";
import { TitleHistoryModal } from "@/components/common/title-history-modal";
import { TitleSearchDownloadClientNotice } from "@/components/common/title-search-download-client-notice";
import { TitleBlockedReleasesSection } from "@/components/common/title-blocked-releases-section";
import {
  TitleManualImportButton,
  type ManualImportLauncher,
} from "@/components/common/manual-import-launcher";
import {
  TitleRenamePlan,
  TitleRenamePreviewButton,
} from "@/components/common/title-rename-controls";
import type { TitleRenameController } from "@/lib/hooks/use-title-rename";
import {
  episodePanelReducer,
  initialEpisodePanelState,
} from "./episode-panel-reducer";
import {
  buildSeriesTimelineItems,
  sortDbCollections,
  seasonHeading,
  findLatestSeasonKey,
  compareEpisodesNewestFirst,
  isSpecialsCollection,
  formatDate,
  formatFileSize,
} from "./helpers";
import {
  TitleDiscImportAction,
  TitleOverviewActions,
} from "../title-overview-actions";
import { OverviewBackLink } from "../overview-back-link";
import {
  TitleMoreLikeThisStrip,
  type TitleMoreLikeThisStripActions,
} from "../title-more-like-this-strip";
import { TitleCastStrip } from "../title-cast-strip";
import { HorizontalRailScrollGroup } from "@/components/common/horizontal-scroll-fade";
import { TitleDubCastStrip } from "../title-dub-cast-strip";
import { titleCastOriginalCredits } from "@/lib/utils/title-cast";
import { TitleRatingsStrip } from "../title-ratings-strip";
import { TitleListProvenance } from "@/components/common/title-list-provenance";
import { TitleSettingsPanel } from "../title-settings-panel";
import { TitleOverviewPosterEdit } from "../title-overview-poster-edit";
import { useTitleSettingsFocusRequest } from "@/lib/hooks/use-title-settings-focus";
import { movieTitlePlacesByLink } from "@/lib/utils/same-film";
import { SeasonSection, SeriesMovieTimelineSection } from "./season-section";
import type { TitleOptionUpdates } from "@/lib/types/title-options";
import type { LibraryRecord } from "@/lib/types/titles";
import { localizedTitleStatus } from "../overview-localization";
import type { ExternalSubtitleRecord } from "@/lib/types/subtitles";
import {
  AnidbExternalLink,
  AnilistExternalLink,
  ImdbExternalLink,
  MalExternalLink,
  TmdbExternalLink,
  TvdbSeriesExternalLink,
} from "@/components/common/external-media-links";
import { titleGenreLabels } from "@/lib/utils/title-genres";
import { resolveQueuedSeasonSelections } from "@/lib/utils/season-selection";
import {
  collectActiveDownloadEpisodeIds,
  coveredEpisodeIdsForQueueItem,
} from "@/lib/utils/episode-download-activity";
import { LoadingMark } from "@/components/common/loading-mark";
import {
  joinMenuGroups,
  SERIES_MENU_ITEM_SELECTOR,
  type RegisterSeriesItemMenu,
  type SeriesItemMenu,
} from "./series-item-menu";

const TIMELINE_MENU_ITEMS = { items: SERIES_MENU_ITEM_SELECTOR };

/** The states an episode shows first; every other one ranks after them. */
const EPISODE_QUEUE_PRECEDENCE: Partial<Record<DownloadDisplayState, number>> =
  {
    DOWNLOADING: 0,
    POST_PROCESSING: 1,
    QUEUED: 2,
    PAUSED: 3,
    IMPORT_PENDING: 4,
    IMPORTING: 5,
  };

function compareEpisodeQueueItems(
  left: DownloadQueueItem,
  right: DownloadQueueItem,
): number {
  const leftRank =
    EPISODE_QUEUE_PRECEDENCE[left.displayState] ?? Number.MAX_SAFE_INTEGER;
  const rightRank =
    EPISODE_QUEUE_PRECEDENCE[right.displayState] ?? Number.MAX_SAFE_INTEGER;
  if (leftRank !== rightRank) {
    return leftRank - rightRank;
  }

  const leftUpdatedAt = Date.parse(left.lastUpdatedAt ?? "");
  const rightUpdatedAt = Date.parse(right.lastUpdatedAt ?? "");
  if (
    Number.isFinite(leftUpdatedAt) &&
    Number.isFinite(rightUpdatedAt) &&
    leftUpdatedAt !== rightUpdatedAt
  ) {
    return rightUpdatedAt - leftUpdatedAt;
  }

  return right.progressPercent - left.progressPercent;
}

type Props = {
  canManageTitle: boolean;
  fullBleedHero?: boolean;
  /** Sits in the top left corner of the hero. */
  heroLeadingAction?: React.ReactNode;
  loading: boolean;
  hydrating: boolean;
  title: TitleDetail | null;
  collections: TitleCollection[];
  seriesMovieLinks: SeriesMovieLink[];
  events: TitleHistoryEvent[];
  episodesByCollection: Record<string, CollectionEpisode[]>;
  collectionEpisodesLoading?: Record<string, boolean>;
  onLoadCollectionEpisodes?: (collectionId: string) => Promise<void> | void;
  mediaFilesByEpisode: Record<string, EpisodeMediaFile[]>;
  mediaFilesBySeriesMovieLink: Record<string, EpisodeMediaFile[]>;
  onLoadEpisodeDetail?: (episodeId: string) => Promise<void> | void;
  onLoadSeriesMovieDetail?: (link: SeriesMovieLink) => Promise<void> | void;
  downloadQueueItems?: DownloadQueueItem[];
  subtitleDownloads?: ExternalSubtitleRecord[];
  onRefreshSubtitles?: () => Promise<void> | void;
  releaseBlocklistEntries: TitleReleaseBlocklistEntry[];
  clearingReleaseBlocklistEntryId?: string | null;
  onClearReleaseBlocklistEntry?: (entryId: string) => Promise<void> | void;
  onTitleChanged?: () => Promise<void>;
  onBackToList?: () => void;
  onSetCollectionMonitored?: (
    collectionId: string,
    monitored: boolean,
  ) => Promise<void>;
  onSetEpisodeMonitored?: (
    episodeId: string,
    monitored: boolean,
  ) => Promise<void>;
  onSetSeriesMovieMonitored?: (
    seriesMovieLinkId: string,
    monitored: boolean,
  ) => Promise<void>;
  onSeriesMovieTagsChanged?: () => Promise<void> | void;
  onSetTitleMonitored?: (monitored: boolean) => Promise<void>;
  /** `qualityProfileKey` is undefined for the main quality profile. */
  onSearchMonitored?: (qualityProfileKey?: string) => Promise<void> | void;
  onRefreshAndScan?: () => Promise<void> | void;
  onAutoSearchEpisode?: (episode: CollectionEpisode) => Promise<void> | void;
  onAutoSearchSeriesMovie?: (link: SeriesMovieLink) => Promise<void> | void;
  rename?: TitleRenameController;
  /**
   * Every library the settings panel's move workflow may offer as a
   * destination. Empty falls back to the title's own library and its roots,
   * which is a same-library move and never a cross-library transfer.
   */
  libraries?: LibraryRecord[];
  onUpdateTitleOptions?: (options: TitleOptionUpdates) => Promise<void>;
  completedDownloads?: DownloadQueueItem[];
  manualImport?: ManualImportLauncher;
  initialEpisodeId?: string | null;
  initialSeriesMovieLinkId?: string | null;
  seasonSearchResultsByCollection?: Record<string, Release[]>;
  seasonSearchLoadingByCollection?: Record<string, boolean>;
  /** `qualityProfileKey` is undefined for the main quality profile. */
  onRunSeasonSearch?: (
    collection: TitleCollection,
    qualityProfileKey?: string,
  ) => Promise<void> | void;
  seasonInteractiveSearchLoadingByCollection?: Record<string, boolean>;
  seasonSearchIndexerProgressByCollection?: Record<
    string,
    InteractiveSearchIndexerProgress[]
  >;
  /** Interactive search of a whole season; its results list under the season header. */
  onRunSeasonInteractiveSearch?: (collection: TitleCollection) => void;
  onQueueFromSeasonSearch?: (
    collection: TitleCollection,
    release: Release,
  ) => Promise<void> | void;
  monitoredUpdating?: boolean;
  searchMonitoredLoading?: boolean;
  hasDownloadClients: boolean;
  showSearchPrerequisiteNotice: boolean;
  refreshAndScanLoading?: boolean;
  onRequestDeleteTitle?: () => void;
  deleteLoading?: boolean;
  onDeleteFile?: (fileId: string) => void;
  onMakePrimaryFile?: (
    fileId: string,
    episodeId?: string,
  ) => Promise<void> | void;
  onAssignFileToEpisode?: (fileId: string) => void;
  primaryMovieFileUpdatingId?: string | null;
  /**
   * Open the confirm flow for deleting the media files of the selected
   * episodes. Only supplied when the viewer can manage the title.
   */
  onRequestDeleteEpisodeFiles?: (episodeIds: string[]) => void;
  /**
   * Bumped by the container each time a deletion job is accepted; the selection
   * is cleared whenever it changes.
   */
  episodeSelectionResetToken?: number;
  /**
   * Episodes whose media files an in-flight deletion job is working through.
   * Their rows cannot be selected until that run finishes.
   */
  pendingEpisodeIds?: ReadonlySet<string>;
  onOpenFixMatch?: () => void;
  moreLikeThisActions?: TitleMoreLikeThisStripActions;
};

function SeriesOverviewViewImpl({
  canManageTitle,
  fullBleedHero = false,
  heroLeadingAction,
  loading,
  hydrating,
  title,
  collections,
  seriesMovieLinks,
  events: _events,
  episodesByCollection,
  collectionEpisodesLoading,
  onLoadCollectionEpisodes,
  mediaFilesByEpisode,
  mediaFilesBySeriesMovieLink,
  onLoadEpisodeDetail,
  onLoadSeriesMovieDetail,
  downloadQueueItems = [],
  subtitleDownloads,
  onRefreshSubtitles,
  releaseBlocklistEntries,
  clearingReleaseBlocklistEntryId,
  onClearReleaseBlocklistEntry,
  onTitleChanged,
  onBackToList,
  onSetCollectionMonitored,
  onSetEpisodeMonitored,
  onSetSeriesMovieMonitored,
  onSeriesMovieTagsChanged,
  onSetTitleMonitored,
  onSearchMonitored,
  onRefreshAndScan,
  onAutoSearchEpisode,
  onAutoSearchSeriesMovie,
  rename,
  libraries,
  onUpdateTitleOptions,
  completedDownloads,
  manualImport,
  initialEpisodeId,
  initialSeriesMovieLinkId,
  seasonSearchResultsByCollection,
  seasonSearchLoadingByCollection,
  onRunSeasonSearch,
  seasonInteractiveSearchLoadingByCollection,
  seasonSearchIndexerProgressByCollection,
  onRunSeasonInteractiveSearch,
  onQueueFromSeasonSearch,
  monitoredUpdating = false,
  searchMonitoredLoading = false,
  hasDownloadClients,
  showSearchPrerequisiteNotice,
  refreshAndScanLoading = false,
  onRequestDeleteTitle,
  deleteLoading = false,
  onDeleteFile,
  onMakePrimaryFile,
  onAssignFileToEpisode,
  primaryMovieFileUpdatingId = null,
  onRequestDeleteEpisodeFiles,
  episodeSelectionResetToken,
  pendingEpisodeIds,
  onOpenFixMatch,
  moreLikeThisActions,
}: Props) {
  const emptyEpisodes = React.useMemo<CollectionEpisode[]>(() => [], []);
  const setGlobalStatus = useGlobalStatus();
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const client = useClient();
  const grab = useGrab();
  const { confirmReplaceConflict, replaceConflictDialog } =
    useDownloadConflictConfirmation();
  const backLabel = title?.facet === "ANIME" ? t("nav.anime") : t("nav.series");
  const sortedCollections = React.useMemo(
    () => sortDbCollections(collections),
    [collections],
  );

  const latestKey = React.useMemo(
    () => findLatestSeasonKey(sortedCollections),
    [sortedCollections],
  );

  const sortedEpisodesByCollection = React.useMemo(
    () =>
      Object.fromEntries(
        sortedCollections.map((collection) => [
          collection.id,
          [...(episodesByCollection[collection.id] ?? emptyEpisodes)].sort(
            compareEpisodesNewestFirst,
          ),
        ]),
      ) as Record<string, CollectionEpisode[]>,
    [emptyEpisodes, episodesByCollection, sortedCollections],
  );

  const timelineItems = React.useMemo(
    () => buildSeriesTimelineItems(sortedCollections, seriesMovieLinks),
    [seriesMovieLinks, sortedCollections],
  );
  const sameFilmPlacesByLink = React.useMemo(
    () => movieTitlePlacesByLink(title?.sameFilmElsewhere, title?.id ?? ""),
    [title?.id, title?.sameFilmElsewhere],
  );

  const [expandedKeys, setExpandedKeys] = React.useState<Set<string>>(
    new Set(),
  );
  const [selectedEpisodeIds, setSelectedEpisodeIds] = React.useState<
    Set<string>
  >(() => new Set());
  const selectedSeasons = Object.entries(episodesByCollection).filter(
    ([, episodes]) =>
      episodes.length > 0 &&
      episodes.every((episode) => selectedEpisodeIds.has(episode.id)),
  );
  const selectedSeasonEpisodes = new Set(
    selectedSeasons.flatMap(([, episodes]) =>
      episodes.map((episode) => episode.id),
    ),
  );
  const wholeSeasonsSelected =
    selectedSeasonEpisodes.size === selectedEpisodeIds.size &&
    selectedSeasons.length > 0;
  const [historyOpen, setHistoryOpen] = React.useState(false);
  const [historyEpisodeScope, setHistoryEpisodeScope] = React.useState<{
    episodeId: string;
    episodeLabel: string;
  } | null>(null);
  const [historyCollectionScope, setHistoryCollectionScope] = React.useState<{
    titleId: string;
    collectionId: string;
    collectionLabel: string;
  } | null>(null);
  const [episodePanel, dispatchEpisodePanel] = React.useReducer(
    episodePanelReducer,
    initialEpisodePanelState,
  );
  const [searchBlockedByEpisode, setSearchBlockedByEpisode] = React.useState<
    Record<string, boolean>
  >({});
  const [searchBlockedByCollection, setSearchBlockedByCollection] =
    React.useState<Record<string, boolean>>({});
  const [searchBlockedBySeriesMovie, setSearchBlockedBySeriesMovie] =
    React.useState<Record<string, boolean>>({});
  const [seriesMovieSearchResultsByLink, setSeriesMovieSearchResultsByLink] =
    React.useState<Record<string, Release[]>>({});
  const [seriesMovieSearchLoadingByLink, setSeriesMovieSearchLoadingByLink] =
    React.useState<Record<string, boolean>>({});
  const [
    seriesMovieSearchAttemptedByLink,
    setSeriesMovieSearchAttemptedByLink,
  ] = React.useState<Record<string, boolean>>({});
  const [
    autoSearchSeriesMovieLoadingByLink,
    setAutoSearchSeriesMovieLoadingByLink,
  ] = React.useState<Record<string, boolean>>({});
  const episodeSearchAbortByIdRef = React.useRef<
    Record<string, AbortController>
  >({});
  const seriesMovieSearchAbortByLinkRef = React.useRef<
    Record<string, AbortController>
  >({});
  React.useEffect(() => {
    return () => {
      Object.values(episodeSearchAbortByIdRef.current).forEach((controller) =>
        controller.abort(),
      );
      Object.values(seriesMovieSearchAbortByLinkRef.current).forEach(
        (controller) => controller.abort(),
      );
      episodeSearchAbortByIdRef.current = {};
      seriesMovieSearchAbortByLinkRef.current = {};
    };
  }, []);
  // Seasons ticked while collapsed, before their episodes loaded. Each is
  // selected once its episodes arrive.
  const [queuedSeasonSelections, setQueuedSeasonSelections] = React.useState<
    Set<string>
  >(() => new Set());
  const titleId = title?.id ?? null;
  React.useEffect(() => {
    setSelectedEpisodeIds(new Set());
    setQueuedSeasonSelections(new Set());
  }, [titleId]);

  React.useEffect(() => {
    if (!episodeSelectionResetToken) {
      return;
    }
    setSelectedEpisodeIds(new Set());
    setQueuedSeasonSelections(new Set());
  }, [episodeSelectionResetToken]);

  React.useEffect(() => {
    if (queuedSeasonSelections.size === 0) {
      return;
    }
    const resolved = resolveQueuedSeasonSelections(
      queuedSeasonSelections,
      episodesByCollection,
      pendingEpisodeIds,
    );
    if (!resolved) {
      return;
    }
    setQueuedSeasonSelections(resolved.remaining);
    if (resolved.episodeIds.length > 0) {
      setSelectedEpisodeIds((current) => {
        const next = new Set(current);
        for (const episodeId of resolved.episodeIds) {
          next.add(episodeId);
        }
        return next;
      });
    }
  }, [episodesByCollection, pendingEpisodeIds, queuedSeasonSelections]);

  const handleToggleUnloadedSeasonSelected = React.useCallback(
    (collectionId: string) => {
      setQueuedSeasonSelections((current) => {
        const next = new Set(current);
        if (next.has(collectionId)) {
          next.delete(collectionId);
        } else {
          next.add(collectionId);
        }
        return next;
      });
      void onLoadCollectionEpisodes?.(collectionId);
    },
    [onLoadCollectionEpisodes],
  );

  const handleToggleEpisodeSelected = React.useCallback((episodeId: string) => {
    setSelectedEpisodeIds((current) => {
      const next = new Set(current);
      if (next.has(episodeId)) {
        next.delete(episodeId);
      } else {
        next.add(episodeId);
      }
      return next;
    });
  }, []);

  const handleSetSeasonSelected = React.useCallback(
    (episodeIds: string[], selected: boolean) => {
      setSelectedEpisodeIds((current) => {
        const next = new Set(current);
        for (const episodeId of episodeIds) {
          if (selected) {
            next.add(episodeId);
          } else {
            next.delete(episodeId);
          }
        }
        return next;
      });
    },
    [],
  );

  const handleClearEpisodeSelection = React.useCallback(() => {
    setSelectedEpisodeIds(new Set());
    // A season still loading would otherwise select its episodes on arrival.
    setQueuedSeasonSelections(new Set());
  }, []);

  const handleDeleteSelectedEpisodeFiles = React.useCallback(() => {
    if (!onRequestDeleteEpisodeFiles || selectedEpisodeIds.size === 0) {
      return;
    }
    onRequestDeleteEpisodeFiles([...selectedEpisodeIds]);
  }, [onRequestDeleteEpisodeFiles, selectedEpisodeIds]);

  const { user } = useAuth();
  // The series' import opens for its episodes to be mapped; it never starts
  // a read on its own.
  const discImport = useTitleDiscImport(
    title
      ? { id: title.id, facet: title.facet, libraryId: title.libraryId }
      : null,
  );
  const episodeActions = episodeSelectionActions(
    canManageTitle && Boolean(onRequestDeleteEpisodeFiles),
    canManageLibrarySubtitles(user, title?.libraryId),
  );
  const episodeSelectionEnabled = episodeActions.enabled || canManageTitle;
  const subtitleBatch = useEpisodeSubtitleSearch(onRefreshSubtitles);

  // While episodes are selected, the panel header (and its bulk actions)
  // sticks to the top of the scroller. `docked` is true once it has left its
  // natural spot, so it can take the floating bar styling.
  const episodesCardRef = React.useRef<HTMLElement>(null);
  const episodesHeaderRef = React.useRef<HTMLDivElement>(null);
  const episodesHeaderSticky =
    episodeSelectionEnabled && selectedEpisodeIds.size > 0;
  const [episodesHeaderDocked, setEpisodesHeaderDocked] = React.useState(false);
  React.useEffect(() => {
    if (!episodesHeaderSticky) {
      setEpisodesHeaderDocked(false);
      return;
    }
    let frame = 0;
    const measure = () => {
      frame = 0;
      const card = episodesCardRef.current;
      const header = episodesHeaderRef.current;
      if (!card || !header) return;
      const naturalTop = card.getBoundingClientRect().top + card.clientTop;
      setEpisodesHeaderDocked(
        header.getBoundingClientRect().top - naturalTop > 0.5,
      );
    };
    const schedule = () => {
      if (!frame) frame = requestAnimationFrame(measure);
    };
    measure();
    // Capture so scrolls of the inner main scroller are seen as well.
    window.addEventListener("scroll", schedule, {
      capture: true,
      passive: true,
    });
    window.addEventListener("resize", schedule, { passive: true });
    return () => {
      if (frame) cancelAnimationFrame(frame);
      window.removeEventListener("scroll", schedule, { capture: true });
      window.removeEventListener("resize", schedule);
    };
  }, [episodesHeaderSticky]);

  const searchPrerequisiteNotice =
    canManageTitle && !hasDownloadClients && showSearchPrerequisiteNotice ? (
      <TitleSearchDownloadClientNotice />
    ) : null;
  const { activeDownloadEpisodeIds, primaryQueueItemByEpisodeId } =
    React.useMemo(() => {
      const queueItemsByEpisodeId: Record<string, DownloadQueueItem[]> = {};

      for (const item of downloadQueueItems) {
        for (const episodeId of coveredEpisodeIdsForQueueItem(
          item,
          sortedEpisodesByCollection,
        )) {
          (queueItemsByEpisodeId[episodeId] ??= []).push(item);
        }
      }

      const primaryByEpisodeId = Object.fromEntries(
        Object.entries(queueItemsByEpisodeId).map(([episodeId, items]) => [
          episodeId,
          [...items].sort(compareEpisodeQueueItems)[0],
        ]),
      ) as Record<string, DownloadQueueItem | undefined>;

      return {
        activeDownloadEpisodeIds: collectActiveDownloadEpisodeIds(
          downloadQueueItems,
          sortedEpisodesByCollection,
        ),
        primaryQueueItemByEpisodeId: primaryByEpisodeId,
      };
    }, [downloadQueueItems, sortedEpisodesByCollection]);

  React.useEffect(() => {
    setSearchBlockedByEpisode({});
    setSearchBlockedByCollection({});
    setSearchBlockedBySeriesMovie({});
    setSeriesMovieSearchResultsByLink({});
    setSeriesMovieSearchLoadingByLink({});
    setSeriesMovieSearchAttemptedByLink({});
    setAutoSearchSeriesMovieLoadingByLink({});
  }, [title?.id]);

  React.useEffect(() => {
    if (hasDownloadClients) {
      setSearchBlockedByEpisode({});
      setSearchBlockedByCollection({});
    }
  }, [hasDownloadClients]);

  const handleOpenTitleHistory = React.useCallback(() => {
    setHistoryCollectionScope(null);
    setHistoryEpisodeScope(null);
    setHistoryOpen(true);
  }, []);

  const handleOpenEpisodeHistory = React.useCallback(
    (episode: CollectionEpisode) => {
      setHistoryCollectionScope(null);
      setHistoryEpisodeScope({
        episodeId: episode.id,
        episodeLabel:
          episode.title?.trim() ||
          episode.episodeLabel?.trim() ||
          episode.episodeNumber ||
          episode.id,
      });
      setHistoryOpen(true);
    },
    [],
  );

  const handleOpenSeasonHistory = React.useCallback(
    (collection: TitleCollection) => {
      setHistoryEpisodeScope(null);
      setHistoryCollectionScope({
        titleId: collection.titleId,
        collectionId: collection.id,
        collectionLabel: seasonHeading(collection, t),
      });
      setHistoryOpen(true);
    },
    [t],
  );

  const navigate = useNavigate();
  const filesTitleId = title?.id;
  const filesViewId = title ? facetById(title.facet)?.viewId : undefined;
  const handleManageFiles = React.useCallback(
    (seasonNumber?: number) => {
      if (!filesTitleId || !filesViewId) return;
      void navigate(titleFilesPath(filesViewId, filesTitleId, seasonNumber));
    },
    [filesTitleId, filesViewId, navigate],
  );

  const defaultExpandedRef = React.useRef(false);
  const lastDeepLinkedEpisodeIdRef = React.useRef<string | null>(null);
  const lastDeepLinkedMovieRef = React.useRef<string | null>(null);

  React.useEffect(() => {
    lastDeepLinkedMovieRef.current = null;
  }, [initialSeriesMovieLinkId, title?.id]);

  React.useEffect(() => {
    if (!initialSeriesMovieLinkId) return;
    if (lastDeepLinkedMovieRef.current === initialSeriesMovieLinkId) return;
    const item = timelineItems.find(
      (entry) =>
        entry.kind === "seriesMovie" &&
        entry.link.id === initialSeriesMovieLinkId,
    );
    if (!item) return;
    if (!expandedKeys.has(item.key)) {
      setExpandedKeys((current) => new Set(current).add(item.key));
      return;
    }
    const frame = requestAnimationFrame(() => {
      const element = document.getElementById(
        seriesOverviewSeriesMovieRowId(initialSeriesMovieLinkId),
      );
      if (!element) return;
      element.scrollIntoView({ behavior: "smooth", block: "center" });
      lastDeepLinkedMovieRef.current = initialSeriesMovieLinkId;
    });
    return () => cancelAnimationFrame(frame);
  }, [expandedKeys, initialSeriesMovieLinkId, timelineItems]);

  React.useEffect(() => {
    defaultExpandedRef.current = false;
  }, [title?.id]);

  React.useEffect(() => {
    lastDeepLinkedEpisodeIdRef.current = null;
  }, [initialEpisodeId, title?.id]);

  React.useEffect(() => {
    if (!initialEpisodeId) return;

    let targetCollectionKey: string | null = null;
    for (const [collectionId, episodes] of Object.entries(
      episodesByCollection,
    )) {
      if (episodes.some((episode) => episode.id === initialEpisodeId)) {
        targetCollectionKey = `s-${collectionId}`;
        break;
      }
    }

    if (!targetCollectionKey) {
      return;
    }

    setExpandedKeys((current) => {
      if (current.has(targetCollectionKey)) {
        return current;
      }
      const next = new Set(current);
      next.add(targetCollectionKey);
      return next;
    });

    if (lastDeepLinkedEpisodeIdRef.current === initialEpisodeId) {
      return;
    }

    requestAnimationFrame(() => {
      requestAnimationFrame(() => {
        const episodeElement = Array.from(
          document.querySelectorAll<HTMLElement>("[data-episode-id]"),
        ).find((element) => element.dataset.episodeId === initialEpisodeId);
        if (!episodeElement) {
          return;
        }
        lastDeepLinkedEpisodeIdRef.current = initialEpisodeId;
        episodeElement.scrollIntoView({ behavior: "smooth", block: "center" });
      });
    });
  }, [expandedKeys, initialEpisodeId, episodesByCollection]);

  React.useEffect(() => {
    if (
      initialEpisodeId ||
      initialSeriesMovieLinkId ||
      defaultExpandedRef.current ||
      !latestKey
    ) {
      return;
    }

    defaultExpandedRef.current = true;
    const nextExpanded = new Set<string>();
    nextExpanded.add(latestKey);
    setExpandedKeys(nextExpanded);
  }, [initialEpisodeId, initialSeriesMovieLinkId, latestKey]);

  // Seasons hydrate lazily: fetch a collection's episodes once its section is
  // expanded (default latest-season expansion included) and nothing is cached
  // for it yet.
  React.useEffect(() => {
    if (!onLoadCollectionEpisodes) {
      return;
    }
    for (const item of timelineItems) {
      if (item.kind !== "collection" || !expandedKeys.has(item.key)) {
        continue;
      }
      const collectionId = item.collection.id;
      if (collectionId in episodesByCollection) {
        continue;
      }
      if (collectionEpisodesLoading?.[collectionId]) {
        continue;
      }
      void onLoadCollectionEpisodes(collectionId);
    }
  }, [
    collectionEpisodesLoading,
    episodesByCollection,
    expandedKeys,
    onLoadCollectionEpisodes,
    timelineItems,
  ]);

  const toggleKey = React.useCallback((key: string) => {
    setExpandedKeys((prev) => {
      const next = new Set(prev);
      if (next.has(key)) {
        next.delete(key);
      } else {
        next.add(key);
      }
      return next;
    });
  }, []);

  const toggleActionByKey = React.useMemo(
    () =>
      new Map(
        timelineItems.map((item) => [item.key, () => toggleKey(item.key)]),
      ),
    [timelineItems, toggleKey],
  );
  const seasonActionsByKey = React.useCallback(
    (
      run:
        | ((
            collection: TitleCollection,
            qualityProfileKey?: string,
          ) => Promise<void> | void)
        | undefined,
      options: { expandOnRun?: boolean } = {},
    ) => {
      const actions = new Map<
        string,
        ((qualityProfileKey?: string) => void) | undefined
      >();
      for (const item of timelineItems) {
        if (item.kind === "seriesMovie") {
          continue;
        }
        const { collection } = item;
        actions.set(
          item.key,
          canManageTitle && run
            ? (qualityProfileKey?: string) => {
                if (!hasDownloadClients) {
                  setSearchBlockedByCollection((previous) => ({
                    ...previous,
                    [collection.id]: true,
                  }));
                  return;
                }
                setSearchBlockedByCollection((previous) => {
                  if (!previous[collection.id]) {
                    return previous;
                  }
                  const next = { ...previous };
                  delete next[collection.id];
                  return next;
                });
                if (options.expandOnRun) {
                  // The results list inside the season's section, so a
                  // collapsed season would run the search and show nothing.
                  setExpandedKeys((current) => {
                    if (current.has(item.key)) {
                      return current;
                    }
                    const next = new Set(current);
                    next.add(item.key);
                    return next;
                  });
                }
                void run(collection, qualityProfileKey);
              }
            : undefined,
        );
      }
      return actions;
    },
    [canManageTitle, hasDownloadClients, timelineItems],
  );
  const seasonSearchActionByKey = React.useMemo(
    () => seasonActionsByKey(onRunSeasonSearch),
    [onRunSeasonSearch, seasonActionsByKey],
  );
  const seasonInteractiveSearchActionByKey = React.useMemo(
    () =>
      seasonActionsByKey(onRunSeasonInteractiveSearch, { expandOnRun: true }),
    [onRunSeasonInteractiveSearch, seasonActionsByKey],
  );

  const handleRunEpisodeSearch = React.useCallback(
    (episode: CollectionEpisode) => {
      if (!title) return;
      const episodeId = episode.id;

      if (!hasDownloadClients) {
        episodeSearchAbortByIdRef.current[episodeId]?.abort();
        delete episodeSearchAbortByIdRef.current[episodeId];
        setSearchBlockedByEpisode((prev) => ({ ...prev, [episodeId]: true }));
        dispatchEpisodePanel({ type: "RESET_SEARCH", episodeId });
        dispatchEpisodePanel({
          type: "SET_SEARCH_LOADING",
          episodeId,
          loading: false,
        });
        return;
      }

      setSearchBlockedByEpisode((prev) => {
        if (!prev[episodeId]) return prev;
        const next = { ...prev };
        delete next[episodeId];
        return next;
      });
      episodeSearchAbortByIdRef.current[episodeId]?.abort();
      const abortController = new AbortController();
      episodeSearchAbortByIdRef.current[episodeId] = abortController;
      dispatchEpisodePanel({ type: "RESET_SEARCH", episodeId });
      dispatchEpisodePanel({
        type: "SET_SEARCH_LOADING",
        episodeId,
        loading: true,
      });

      const collection = collections.find((c) => c.id === episode.collectionId);
      const seasonNum =
        episode.seasonNumber?.trim().replace(/\D+/g, "") ||
        collection?.collectionIndex?.trim().replace(/\D+/g, "") ||
        "1";
      const episodeNum =
        episode.episodeNumber?.trim().replace(/\D+/g, "") || "1";

      runIterativeReleaseSearch(
        client,
        titleReleaseSearchInput(title.id, {
          kind: "episode",
          season: seasonNum,
          episode: episodeNum,
        }),
        {
          signal: abortController.signal,
          onUpdate: (snapshot) => {
            if (abortController.signal.aborted) return;
            dispatchEpisodePanel({
              type: "SET_SEARCH_SNAPSHOT",
              episodeId,
              results: snapshot.releases,
              indexers: snapshot.indexers,
            });
          },
        },
      )
        .catch((error) => {
          if (isAbortError(error) || abortController.signal.aborted) return;
          dispatchEpisodePanel({ type: "RESET_SEARCH", episodeId });
        })
        .finally(() => {
          if (
            episodeSearchAbortByIdRef.current[episodeId] === abortController
          ) {
            delete episodeSearchAbortByIdRef.current[episodeId];
            dispatchEpisodePanel({
              type: "SET_SEARCH_LOADING",
              episodeId,
              loading: false,
            });
          }
        });
    },
    [client, hasDownloadClients, title, collections],
  );

  const handleQueueFromEpisodeSearch = React.useCallback(
    (episode: CollectionEpisode, release: Release) => {
      if (!title) return Promise.resolve();

      if (!release.candidateToken) {
        const message = t("status.releaseMissingCandidateToken");
        setGlobalStatus(message);
        return Promise.reject(new Error(message));
      }

      const input = {
        titleId: title.id,
        scope: { episode: episode.id },
        candidateToken: release.candidateToken,
        sizeBytes: release.sizeBytes ?? null,
      };
      const replacesPrimary = hasPrimaryMediaFile(
        mediaFilesByEpisode[episode.id],
      );
      return retryWithReplaceOnConflict(
        input,
        async (nextInput) => {
          const outcome = await grab(
            replacesPrimary
              ? { replacement: nextInput }
              : { existing: nextInput },
          );
          return outcome.queued;
        },
        "A download is already in progress for this episode.",
        confirmReplaceConflict,
      )
        .then(async (payload) => {
          assertNoReplaceConflict(
            payload,
            "A download is already in progress for this episode.",
          );
          const queuedMessage = t("status.queuedLatest", { name: title.name });
          setGlobalStatus(queuedMessage, { level: "SUCCESS" });
          await onTitleChanged?.();
        })
        .catch((error: unknown) => {
          setGlobalStatus(grabErrorMessage(error, t, t("status.queueFailed")), {
            level: "ERROR",
          });
          // The release row stays queueable only if it hears of the failure.
          throw error;
        });
    },
    [
      onTitleChanged,
      grab,
      confirmReplaceConflict,
      mediaFilesByEpisode,
      setGlobalStatus,
      t,
      title,
    ],
  );

  const handleQueueAdditionalFromEpisodeSearch = React.useCallback(
    async (episode: CollectionEpisode, release: Release) => {
      if (!title) return;

      if (!release.candidateToken) {
        const message = t("status.releaseMissingCandidateToken");
        setGlobalStatus(message);
        throw new Error(message);
      }

      try {
        const outcome = await grab({
          existing: {
            titleId: title.id,
            scope: { episode: episode.id },
            candidateToken: release.candidateToken,
            sizeBytes: release.sizeBytes ?? null,
            purpose: "ADDITIONAL_FILE",
          },
        });
        assertNoReplaceConflict(
          outcome.queued,
          "A download is already in progress for this episode.",
        );
        setGlobalStatus(t("status.queuedLatest", { name: title.name }), {
          level: "SUCCESS",
        });
        await onTitleChanged?.();
      } catch (error: unknown) {
        setGlobalStatus(grabErrorMessage(error, t, t("status.queueFailed")), {
          level: "ERROR",
        });
        throw error;
      }
    },
    [onTitleChanged, grab, setGlobalStatus, t, title],
  );

  const handleAutoSearchEpisode = React.useCallback(
    (episode: CollectionEpisode) => {
      if (!hasDownloadClients) {
        const episodeId = episode.id;
        dispatchEpisodePanel({ type: "RESET_SEARCH", episodeId });
        setSearchBlockedByEpisode((prev) => ({ ...prev, [episodeId]: true }));
        return;
      }
      if (!onAutoSearchEpisode) return;
      const episodeId = episode.id;
      setSearchBlockedByEpisode((prev) => {
        if (!prev[episodeId]) return prev;
        const next = { ...prev };
        delete next[episodeId];
        return next;
      });
      dispatchEpisodePanel({
        type: "SET_AUTO_SEARCH_LOADING",
        episodeId,
        loading: true,
      });
      Promise.resolve(onAutoSearchEpisode(episode))
        .catch((error: unknown) => {
          setGlobalStatus(grabErrorMessage(error, t, t("status.queueFailed")), {
            level: "ERROR",
          });
        })
        .finally(() => {
          dispatchEpisodePanel({
            type: "SET_AUTO_SEARCH_LOADING",
            episodeId,
            loading: false,
          });
        });
    },
    [hasDownloadClients, onAutoSearchEpisode, setGlobalStatus, t],
  );

  const handleRunSeriesMovieSearch = React.useCallback(
    (link: SeriesMovieLink) => {
      if (!title) return;

      if (!hasDownloadClients) {
        setSearchBlockedBySeriesMovie((prev) => ({ ...prev, [link.id]: true }));
        setSeriesMovieSearchLoadingByLink((prev) => ({
          ...prev,
          [link.id]: false,
        }));
        return;
      }

      setSearchBlockedBySeriesMovie((prev) => {
        if (!prev[link.id]) return prev;
        const next = { ...prev };
        delete next[link.id];
        return next;
      });
      setSeriesMovieSearchLoadingByLink((prev) => ({
        ...prev,
        [link.id]: true,
      }));
      setSeriesMovieSearchAttemptedByLink((prev) => ({
        ...prev,
        [link.id]: true,
      }));

      seriesMovieSearchAbortByLinkRef.current[link.id]?.abort();
      const abortController = new AbortController();
      seriesMovieSearchAbortByLinkRef.current[link.id] = abortController;
      runIterativeReleaseSearch(
        client,
        {
          titleId: title.id,
          seriesMovieLinkId: link.id,
        },
        {
          signal: abortController.signal,
          onUpdate: (snapshot) => {
            if (abortController.signal.aborted) return;
            setSeriesMovieSearchResultsByLink((prev) => ({
              ...prev,
              [link.id]: snapshot.releases,
            }));
          },
        },
      )
        .then((results) => {
          if (abortController.signal.aborted) return;
          setSeriesMovieSearchResultsByLink((prev) => ({
            ...prev,
            [link.id]: results,
          }));
        })
        .catch((error) => {
          if (isAbortError(error) || abortController.signal.aborted) return;
          setSeriesMovieSearchResultsByLink((prev) => ({
            ...prev,
            [link.id]: [],
          }));
        })
        .finally(() => {
          if (
            seriesMovieSearchAbortByLinkRef.current[link.id] === abortController
          ) {
            delete seriesMovieSearchAbortByLinkRef.current[link.id];
            setSeriesMovieSearchLoadingByLink((prev) => ({
              ...prev,
              [link.id]: false,
            }));
          }
        });
    },
    [client, hasDownloadClients, title],
  );

  const handleQueueFromSeriesMovieSearch = React.useCallback(
    (link: SeriesMovieLink, release: Release) => {
      if (!title) return Promise.resolve();

      if (!release.candidateToken) {
        const message = t("status.releaseMissingCandidateToken");
        setGlobalStatus(message);
        return Promise.reject(new Error(message));
      }

      const input = {
        titleId: title.id,
        scope: releaseQueueScopeInput(release, { seriesMovie: link.id }),
        candidateToken: release.candidateToken,
        sizeBytes: release.sizeBytes ?? null,
      };
      const replacesPrimary = hasPrimaryMediaFile(
        mediaFilesBySeriesMovieLink[link.id],
      );
      return retryWithReplaceOnConflict(
        input,
        async (nextInput) => {
          const outcome = await grab(
            replacesPrimary
              ? { replacement: nextInput }
              : { existing: nextInput },
          );
          return outcome.queued;
        },
        "A download is already in progress for this series movie.",
        confirmReplaceConflict,
      )
        .then(async (payload) => {
          assertNoReplaceConflict(
            payload,
            "A download is already in progress for this series movie.",
          );
          setGlobalStatus(
            t("status.queuedLatest", { name: link.movie.title }),
            { level: "SUCCESS" },
          );
          await onTitleChanged?.();
        })
        .catch((error: unknown) => {
          setGlobalStatus(grabErrorMessage(error, t, t("status.queueFailed")), {
            level: "ERROR",
          });
          // The release row stays queueable only if it hears of the failure.
          throw error;
        });
    },
    [
      grab,
      confirmReplaceConflict,
      mediaFilesBySeriesMovieLink,
      onTitleChanged,
      setGlobalStatus,
      t,
      title,
    ],
  );

  const handleQueueAdditionalFromSeriesMovieSearch = React.useCallback(
    async (link: SeriesMovieLink, release: Release) => {
      if (!title) return;

      if (!release.candidateToken) {
        const message = t("status.releaseMissingCandidateToken");
        setGlobalStatus(message);
        throw new Error(message);
      }

      try {
        const outcome = await grab({
          existing: {
            titleId: title.id,
            scope: releaseQueueScopeInput(release, { seriesMovie: link.id }),
            candidateToken: release.candidateToken,
            sizeBytes: release.sizeBytes ?? null,
            purpose: "ADDITIONAL_FILE",
          },
        });
        assertNoReplaceConflict(
          outcome.queued,
          "A download is already in progress for this series movie.",
        );
        setGlobalStatus(t("status.queueSuccess", { name: release.title }), {
          level: "SUCCESS",
        });
        await onTitleChanged?.();
      } catch (error: unknown) {
        setGlobalStatus(grabErrorMessage(error, t, t("status.queueFailed")), {
          level: "ERROR",
        });
        throw error;
      }
    },
    [grab, onTitleChanged, setGlobalStatus, t, title],
  );

  const handleAutoSearchSeriesMovie = React.useCallback(
    (link: SeriesMovieLink) => {
      if (!hasDownloadClients) {
        setSearchBlockedBySeriesMovie((prev) => ({ ...prev, [link.id]: true }));
        return;
      }
      if (!onAutoSearchSeriesMovie) return;
      setSearchBlockedBySeriesMovie((prev) => {
        if (!prev[link.id]) return prev;
        const next = { ...prev };
        delete next[link.id];
        return next;
      });
      setAutoSearchSeriesMovieLoadingByLink((prev) => ({
        ...prev,
        [link.id]: true,
      }));
      Promise.resolve(onAutoSearchSeriesMovie(link))
        .catch((error: unknown) => {
          setGlobalStatus(grabErrorMessage(error, t, t("status.queueFailed")), {
            level: "ERROR",
          });
        })
        .finally(() => {
          setAutoSearchSeriesMovieLoadingByLink((prev) => ({
            ...prev,
            [link.id]: false,
          }));
        });
    },
    [hasDownloadClients, onAutoSearchSeriesMovie, setGlobalStatus, t],
  );

  const itemMenu = useItemMenu();
  const itemMenusByKeyRef = React.useRef(new Map<string, SeriesItemMenu>());
  const registerItemMenu = React.useCallback<RegisterSeriesItemMenu>(
    (key, menu) => {
      const menus = itemMenusByKeyRef.current;
      menus.set(key, menu);
      return () => {
        if (menus.get(key) === menu) menus.delete(key);
      };
    },
    [],
  );
  const selectionScoreRefresh = useScoreRefresh();
  const scoreSelection = wholeSeasonsSelected
    ? { seasonIds: selectedSeasons.map(([id]) => id) }
    : { episodeIds: [...selectedEpisodeIds] };
  const handleSearchSelectedSubtitles = () => {
    if (!title) return;
    void subtitleBatch.start(
      title.id,
      [...selectedEpisodeIds],
      handleClearEpisodeSelection,
    );
  };
  // The bulk bar's actions, in its order, for the menu of a selected episode.
  const selectionMenuEntries = (): ItemMenuEntry[] =>
    joinMenuGroups([
      [
        ...(canManageTitle
          ? scoreRefreshMenuEntries(t, selectionScoreRefresh, scoreSelection)
          : []),
        ...(episodeActions.canSearchSubtitles
          ? [
              {
                kind: "action",
                id: "bulk-subtitles",
                label: t("subtitle.batchSearch"),
                icon: Captions,
                disabled: subtitleBatch.pending,
                onSelect: handleSearchSelectedSubtitles,
              } as const,
            ]
          : []),
      ],
      episodeActions.canDelete
        ? [
            {
              kind: "action",
              id: "bulk-delete",
              label: t("seriesOverview.deleteSelectedEpisodeFiles", {
                count: selectedEpisodeIds.size,
              }),
              icon: Trash2,
              tone: "danger",
              onSelect: handleDeleteSelectedEpisodeFiles,
            },
          ]
        : [],
    ]);
  const timelineMenuGesture = useItemMenuGesture((ask) => {
    const key = ask.target
      .closest(SERIES_MENU_ITEM_SELECTOR)
      ?.getAttribute("data-series-menu-item");
    const menu = key ? itemMenusByKeyRef.current.get(key) : undefined;
    if (!menu) return;
    itemMenu.open({
      ...menu.contents({
        selecting: episodeSelectionEnabled && selectedEpisodeIds.size > 0,
        count: selectedEpisodeIds.size,
        entries: selectionMenuEntries(),
      }),
      label: t("title.menuActionsFor", { name: menu.name }),
      anchor: ask.anchor,
      byKeyboard: ask.byKeyboard,
      opener: document.getElementById(menu.openerId),
    });
  }, TIMELINE_MENU_ITEMS);

  const settingsFocus = useTitleSettingsFocusRequest(title?.id ?? "");
  const canEditTitleSettings = canManageTitle && Boolean(onUpdateTitleOptions);

  if (loading) {
    return (
      <div className="space-y-4">
        <div className="h-8 w-48 animate-pulse rounded bg-muted" />
        <div className="h-32 animate-pulse rounded-lg bg-muted" />
        <div className="h-48 animate-pulse rounded-lg bg-muted" />
      </div>
    );
  }

  if (!title) {
    return (
      <div className="space-y-4">
        <OverviewBackLink
          id="series-overview-back-link"
          label={t("title.backToFacet", { facet: backLabel })}
          onClick={() => onBackToList?.()}
        />
        <Card>
          <CardContent className="pt-6">
            <p className="text-muted-foreground">{t("title.notFound")}</p>
          </CardContent>
        </Card>
      </div>
    );
  }

  const overviewBackdropUrl = title.backgroundUrl;
  const seriesOverviewPoster = (
    <TitlePosterSlot
      id="title-overview-poster"
      src={title.posterUrl}
      metadataFetchedAt={title.metadataFetchedAt}
      createdAt={title.createdAt}
      alt={title.name}
      className="block h-[300px] w-[200px] rounded-lg object-cover shadow-lg"
      placeholderClassName="flex h-[300px] w-[200px] items-center justify-center rounded-lg bg-muted text-sm text-muted-foreground/60"
      emptyLabel={t("title.noPoster")}
    />
  );
  const overviewBackdropGround = fullBleedHero
    ? "var(--scry-bg)"
    : "var(--card)";

  return (
    <>
      <div data-ui="title-overview" className="space-y-4">
        <Card
          data-ui="title-overview-hero"
          data-full-bleed={fullBleedHero || undefined}
          className={
            fullBleedHero
              ? "relative -mx-4 max-sm:-mx-2 -mt-4 overflow-hidden rounded-none border-0 p-0 sm:-mx-5 sm:-mt-5"
              : "relative overflow-hidden p-0"
          }
          style={{
            ...(overviewBackdropUrl
              ? { backdropFilter: "none", WebkitBackdropFilter: "none" }
              : null),
            ...(fullBleedHero ? { boxShadow: "none" } : null),
          }}
        >
          {overviewBackdropUrl ? (
            <div
              aria-hidden="true"
              className="pointer-events-none absolute inset-0"
              style={{ position: "absolute", inset: 0, zIndex: 0 }}
            >
              <div
                id="title-overview-backdrop"
                data-backdrop-url={overviewBackdropUrl}
                className="absolute -inset-1 scale-[1.03] bg-cover bg-no-repeat blur-[2px] saturate-[0.9] dark:brightness-[0.82]"
                style={{
                  backgroundImage: `url(${overviewBackdropUrl})`,
                  backgroundPosition: "center top",
                }}
              />
              <div
                className="absolute inset-0"
                style={{
                  background: `linear-gradient(to top, ${
                    fullBleedHero
                      ? `color-mix(in srgb, ${overviewBackdropGround} var(--scry-hero-scrim-strong), transparent)`
                      : `${overviewBackdropGround} 0%, ${overviewBackdropGround} 5%, color-mix(in srgb, ${overviewBackdropGround} 82%, transparent)`
                  }, color-mix(in srgb, ${overviewBackdropGround} var(--scry-hero-scrim), transparent)), linear-gradient(135deg, rgba(255, 255, 255, 0.03), rgba(255, 255, 255, 0.012) 40%, transparent 100%)`,
                }}
              />
              {fullBleedHero ? (
                <div className="absolute inset-x-0 bottom-0 h-1/4 bg-gradient-to-b from-transparent to-[var(--scry-bg)]" />
              ) : null}
            </div>
          ) : null}
          <CardContent className="relative p-4">
            {heroLeadingAction ? (
              <div className="absolute left-2.5 top-2.5 z-20">
                {heroLeadingAction}
              </div>
            ) : null}
            {onBackToList ? (
              <div className="absolute right-2.5 top-2.5 z-20 sm:right-4 sm:top-4">
                <IconButton
                  label={t("label.close")}
                  tone="neutral"
                  className="size-10 rounded-[11px] border border-[var(--scry-border2)] bg-[var(--scry-card2)] text-[var(--scry-ink2)] shadow-[0_12px_30px_rgba(0,0,0,0.35)] backdrop-blur-sm transition hover:bg-[var(--scry-hover)] hover:text-[var(--scry-ink2)]"
                  onClick={() => onBackToList()}
                >
                  <X className="h-5 w-5" />
                </IconButton>
              </div>
            ) : null}
            <div className="flex flex-col gap-4 sm:flex-row sm:gap-5">
              <div
                className={
                  heroLeadingAction
                    ? "relative mx-auto shrink-0 sm:mx-0 sm:mt-8"
                    : "relative mx-auto shrink-0 sm:mx-0"
                }
              >
                {canEditTitleSettings ? (
                  <TitleOverviewPosterEdit
                    className="rounded-lg"
                    onEdit={() => settingsFocus.focusRow("artwork")}
                  >
                    {seriesOverviewPoster}
                  </TitleOverviewPosterEdit>
                ) : (
                  seriesOverviewPoster
                )}
              </div>

              <div className="relative min-w-0 flex-1 flex flex-col">
                <h1 className="text-xl font-bold text-foreground sm:min-h-10 sm:pr-12 sm:text-2xl">
                  {title.name}
                  {title.year ? (
                    <span className="block text-base font-normal text-muted-foreground sm:ml-2 sm:inline sm:text-lg">
                      ({title.year})
                    </span>
                  ) : null}
                </h1>

                <div className="mt-2 flex flex-wrap items-center gap-2">
                  <span
                    className={`inline-flex items-center rounded-full px-2.5 py-0.5 text-xs font-medium ${
                      title.monitored
                        ? "bg-[var(--scry-success-bg)] text-[var(--scry-success-text)]"
                        : "bg-accent text-muted-foreground"
                    }`}
                  >
                    {title.monitored
                      ? t("title.monitored")
                      : t("search.monitorType.unmonitored")}
                  </span>
                  {localizedTitleStatus(t, title.contentStatus) ? (
                    <span className="inline-flex items-center rounded-full border border-border px-2.5 py-0.5 text-xs font-medium capitalize text-muted-foreground">
                      {localizedTitleStatus(t, title.contentStatus)}
                    </span>
                  ) : null}
                  {title.network ? (
                    <span className="inline-flex items-center gap-1 text-xs text-muted-foreground">
                      <Clapperboard className="h-3.5 w-3.5" />
                      {title.network}
                    </span>
                  ) : null}
                  {typeof title.sizeBytes === "number" &&
                  title.sizeBytes >= 0 ? (
                    <span className="text-xs tabular-nums text-muted-foreground">
                      {formatFileSize(title.sizeBytes)}
                    </span>
                  ) : null}
                </div>

                {titleGenreLabels(title).length > 0 ? (
                  <div className="mt-2 flex flex-wrap gap-1.5">
                    {titleGenreLabels(title).map((genre) => (
                      <span
                        key={genre}
                        className="rounded bg-muted px-2 py-0.5 text-xs text-muted-foreground"
                      >
                        {genre}
                      </span>
                    ))}
                  </div>
                ) : null}

                <TitleRatingsStrip ratings={title.ratings} />
                <TitleListProvenance titleId={title.id} className="mt-2" />

                {title.overview ? (
                  <p className="mt-4 text-sm leading-relaxed text-foreground/70">
                    {title.overview}
                  </p>
                ) : null}

                <div className="mt-auto flex flex-wrap items-center gap-2 pt-3">
                  {(() => {
                    const externalIds = title.externalIds ?? [];
                    return (
                      <>
                        <ImdbExternalLink
                          imdbId={
                            externalIds.find((e) => e.source === "imdb")?.value
                          }
                          size="compact"
                        />
                        <TvdbSeriesExternalLink
                          tvdbId={
                            externalIds.find((e) => e.source === "tvdb")?.value
                          }
                          slug={title.slug}
                          size="compact"
                        />
                        <TmdbExternalLink
                          mediaType="tv"
                          tmdbId={
                            externalIds.find((e) => e.source === "tmdb")?.value
                          }
                          size="compact"
                        />
                      </>
                    );
                  })()}
                  {title.facet === "ANIME" ? (
                    <>
                      {(() => {
                        const externalIds = title.externalIds ?? [];
                        return (
                          <>
                            <MalExternalLink
                              malId={
                                externalIds.find((e) => e.source === "mal")
                                  ?.value
                              }
                              size="compact"
                            />
                            <AnilistExternalLink
                              anilistId={
                                externalIds.find((e) => e.source === "anilist")
                                  ?.value
                              }
                              size="compact"
                            />
                            <AnidbExternalLink
                              anidbId={
                                externalIds.find((e) => e.source === "anidb")
                                  ?.value
                              }
                              size="compact"
                            />
                          </>
                        );
                      })()}
                    </>
                  ) : null}
                  <span className="ml-auto text-xs text-muted-foreground/60">
                    {t("title.addedAt", {
                      date: formatDate(title.createdAt, dateTimeFormat),
                    })}
                  </span>
                </div>
              </div>
            </div>
          </CardContent>
        </Card>

        {canManageTitle ? (
          <div>
            <TitleOverviewActions
              key={title.id}
              monitored={title.monitored}
              monitoredUpdating={monitoredUpdating}
              onToggleMonitoring={
                onSetTitleMonitored
                  ? () => void onSetTitleMonitored(!title.monitored)
                  : undefined
              }
              searchLoading={searchMonitoredLoading}
              onSearch={(qualityProfileKey) =>
                void onSearchMonitored?.(qualityProfileKey)
              }
              qualityProfiles={title.qualityProfiles}
              searchNotice={searchPrerequisiteNotice}
              refreshLoading={refreshAndScanLoading}
              onRefresh={() => void onRefreshAndScan?.()}
              onHistory={handleOpenTitleHistory}
              onManageFiles={() => handleManageFiles()}
              openSettingsRequest={settingsFocus.request?.nonce ?? null}
              settingsPanel={
                onUpdateTitleOptions ? (
                  <TitleSettingsPanel
                    id="series-overview-title-settings"
                    idPrefix="series-overview-settings"
                    title={title}
                    focusRequest={settingsFocus.request}
                    onFocusRequestHandled={settingsFocus.handled}
                    libraries={libraries ?? []}
                    onUpdateTitleOptions={onUpdateTitleOptions}
                    onTitleChanged={onTitleChanged}
                    onOpenFixMatch={onOpenFixMatch}
                    footerActions={
                      rename ? (
                        <TitleRenamePreviewButton
                          rename={rename}
                          id="series-overview-rename-preview"
                          dataUi="series-overview-rename-preview"
                        />
                      ) : null
                    }
                    footerContent={
                      rename?.plan ? (
                        <TitleRenamePlan
                          rename={rename}
                          applyButtonId="series-overview-rename-apply"
                        />
                      ) : null
                    }
                  />
                ) : undefined
              }
              deleteLoading={deleteLoading}
              onDelete={onRequestDeleteTitle}
              discImport={
                discImport.available ? { onClick: discImport.open } : null
              }
            />
            {discImport.dialogs}
          </div>
        ) : discImport.available ? (
          // A viewer who may resolve imports here but not manage the title.
          <div>
            <TitleDiscImportAction onClick={discImport.open} />
            {discImport.dialogs}
          </div>
        ) : null}

        <div>
          <Card
            ref={episodesCardRef}
            data-ui="series-episodes"
            className="relative max-sm:p-2"
          >
            <CardHeader
              ref={episodesHeaderRef}
              data-sticky={episodesHeaderSticky || undefined}
              data-docked={episodesHeaderDocked || undefined}
            >
              {/* min-h matches the action buttons so the header keeps one
                height whether or not the selection controls are showing. */}
              <div className="flex min-h-9 flex-col gap-3 max-sm:justify-center sm:flex-row sm:items-center sm:justify-between">
                <CardTitle className="flex items-center gap-2 text-base">
                  <FolderOpen className="h-4 w-4" />
                  {t("title.seasonsAndEpisodes")}
                </CardTitle>
                <div className="flex flex-wrap items-center gap-2 max-sm:empty:hidden sm:justify-end [&_button]:h-9">
                  {episodeSelectionEnabled && selectedEpisodeIds.size > 0 ? (
                    <>
                      {canManageTitle ? (
                        <RefreshScoresButton
                          selection={scoreSelection}
                          refresh={selectionScoreRefresh}
                        />
                      ) : null}
                      {episodeActions.canSearchSubtitles && title ? (
                        <Button
                          id="series-overview-search-selected-subtitles"
                          type="button"
                          variant="outline"
                          size="sm"
                          disabled={subtitleBatch.pending}
                          onClick={handleSearchSelectedSubtitles}
                        >
                          <Captions className="mr-1.5 h-4 w-4" />
                          {t("subtitle.batchSearch")}
                        </Button>
                      ) : null}
                      {episodeActions.canDelete ? (
                        <Button
                          id={SERIES_OVERVIEW_DELETE_SELECTED_EPISODES_ID}
                          type="button"
                          variant="destructive"
                          size="sm"
                          onClick={handleDeleteSelectedEpisodeFiles}
                        >
                          <Trash2 className="mr-1.5 h-4 w-4" />
                          {t("seriesOverview.deleteSelectedEpisodeFiles", {
                            count: selectedEpisodeIds.size,
                          })}
                        </Button>
                      ) : null}
                    </>
                  ) : null}
                  {manualImport ? (
                    <TitleManualImportButton
                      launcher={manualImport}
                      completedDownloads={completedDownloads ?? []}
                      canManageTitle={canManageTitle}
                    />
                  ) : null}
                </div>
              </div>
            </CardHeader>
            <CardContent className="space-y-4" {...timelineMenuGesture}>
              {timelineItems.length > 0 ? (
                <>
                  {timelineItems.map((item) => {
                    if (item.kind === "seriesMovie") {
                      return (
                        <SeriesMovieTimelineSection
                          key={item.key}
                          registerItemMenu={registerItemMenu}
                          link={item.link}
                          sameFilmPlaces={sameFilmPlacesByLink.get(
                            item.link.id,
                          )}
                          sameFilmPairings={title?.sameFilmElsewhere?.filter(
                            (pairing) =>
                              pairing.seriesMovieLinkId === item.link.id &&
                              pairing.seriesTitleId === title.id &&
                              pairing.movieTitleId !== null,
                          )}
                          onFilmLinkChanged={
                            canManageTitle
                              ? onSeriesMovieTagsChanged
                              : undefined
                          }
                          expanded={expandedKeys.has(item.key)}
                          onToggle={toggleActionByKey.get(item.key)!}
                          mediaFilesByEpisode={mediaFilesByEpisode}
                          mediaFilesBySeriesMovieLink={
                            mediaFilesBySeriesMovieLink
                          }
                          onLoadSeriesMovieDetail={onLoadSeriesMovieDetail}
                          subtitleDownloads={subtitleDownloads}
                          libraryId={title?.libraryId ?? null}
                          onRefreshSubtitles={onRefreshSubtitles}
                          seriesMovieSearchResultsByLink={
                            seriesMovieSearchResultsByLink
                          }
                          seriesMovieSearchLoadingByLink={
                            seriesMovieSearchLoadingByLink
                          }
                          seriesMovieSearchAttemptedByLink={
                            seriesMovieSearchAttemptedByLink
                          }
                          searchBlockedBySeriesMovie={
                            searchBlockedBySeriesMovie
                          }
                          onRunSeriesMovieSearch={
                            canManageTitle
                              ? handleRunSeriesMovieSearch
                              : undefined
                          }
                          onQueueFromSeriesMovieSearch={
                            canManageTitle
                              ? handleQueueFromSeriesMovieSearch
                              : undefined
                          }
                          onQueueAdditionalFromSeriesMovieSearch={
                            canManageTitle
                              ? handleQueueAdditionalFromSeriesMovieSearch
                              : undefined
                          }
                          onAutoSearchSeriesMovie={
                            canManageTitle && onAutoSearchSeriesMovie
                              ? handleAutoSearchSeriesMovie
                              : undefined
                          }
                          onSetSeriesMovieMonitored={
                            canManageTitle
                              ? onSetSeriesMovieMonitored
                              : undefined
                          }
                          onSeriesMovieTagsChanged={
                            canManageTitle
                              ? onSeriesMovieTagsChanged
                              : undefined
                          }
                          onDeleteFile={
                            canManageTitle ? onDeleteFile : undefined
                          }
                          onMakePrimaryFile={
                            canManageTitle ? onMakePrimaryFile : undefined
                          }
                          primaryMovieFileUpdatingId={
                            primaryMovieFileUpdatingId
                          }
                          autoSearchSeriesMovieLoadingByLink={
                            autoSearchSeriesMovieLoadingByLink
                          }
                        />
                      );
                    }

                    const { collection } = item;
                    const sortedEpisodes =
                      sortedEpisodesByCollection[collection.id] ??
                      emptyEpisodes;

                    if (
                      isSpecialsCollection(collection) &&
                      (collection.episodeRecordsTotal ?? 0) === 0 &&
                      sortedEpisodes.length === 0
                    ) {
                      return null;
                    }

                    return (
                      <SeasonSection
                        key={item.key}
                        registerItemMenu={registerItemMenu}
                        onOpenItemMenu={itemMenu.open}
                        collection={collection}
                        episodes={sortedEpisodes}
                        episodesReady={collection.id in episodesByCollection}
                        facet={title.facet}
                        expanded={expandedKeys.has(item.key)}
                        onToggle={toggleActionByKey.get(item.key)!}
                        initiallyOpenEpisodeId={initialEpisodeId}
                        mediaFilesByEpisode={mediaFilesByEpisode}
                        onLoadEpisodeDetail={onLoadEpisodeDetail}
                        activeDownloadEpisodeIds={activeDownloadEpisodeIds}
                        downloadQueueItemByEpisodeId={
                          primaryQueueItemByEpisodeId
                        }
                        subtitleDownloads={subtitleDownloads}
                        libraryId={title?.libraryId ?? null}
                        onRefreshSubtitles={onRefreshSubtitles}
                        onMakePrimaryFile={
                          canManageTitle ? onMakePrimaryFile : undefined
                        }
                        onAssignFileToEpisode={
                          canManageTitle ? onAssignFileToEpisode : undefined
                        }
                        primaryMovieFileUpdatingId={primaryMovieFileUpdatingId}
                        releaseBlocklistEntries={releaseBlocklistEntries}
                        clearingReleaseBlocklistEntryId={
                          clearingReleaseBlocklistEntryId
                        }
                        onClearReleaseBlocklistEntry={
                          canManageTitle
                            ? onClearReleaseBlocklistEntry
                            : undefined
                        }
                        searchResultsByEpisode={
                          episodePanel.searchResultsByEpisode
                        }
                        searchIndexerProgressByEpisode={
                          episodePanel.searchIndexerProgressByEpisode
                        }
                        searchLoadingByEpisode={
                          episodePanel.searchLoadingByEpisode
                        }
                        searchBlockedByEpisode={searchBlockedByEpisode}
                        autoSearchLoadingByEpisode={
                          episodePanel.autoSearchLoadingByEpisode
                        }
                        onRunEpisodeSearch={
                          canManageTitle ? handleRunEpisodeSearch : undefined
                        }
                        onOpenEpisodeHistory={
                          canManageTitle ? handleOpenEpisodeHistory : undefined
                        }
                        onOpenSeasonHistory={
                          canManageTitle ? handleOpenSeasonHistory : undefined
                        }
                        onManageSeasonFiles={
                          canManageTitle ? handleManageFiles : undefined
                        }
                        onQueueFromEpisodeSearch={
                          canManageTitle
                            ? handleQueueFromEpisodeSearch
                            : undefined
                        }
                        onQueueAdditionalFromEpisodeSearch={
                          canManageTitle
                            ? handleQueueAdditionalFromEpisodeSearch
                            : undefined
                        }
                        onAutoSearchEpisode={
                          canManageTitle ? handleAutoSearchEpisode : undefined
                        }
                        onSetCollectionMonitored={
                          canManageTitle ? onSetCollectionMonitored : undefined
                        }
                        onSetEpisodeMonitored={
                          canManageTitle ? onSetEpisodeMonitored : undefined
                        }
                        seasonSearchResults={
                          seasonSearchResultsByCollection?.[collection.id]
                        }
                        seasonSearchLoading={
                          seasonSearchLoadingByCollection?.[collection.id] ===
                          true
                        }
                        onRunSeasonSearch={seasonSearchActionByKey.get(
                          item.key,
                        )}
                        qualityProfiles={title.qualityProfiles}
                        seasonInteractiveSearchLoading={
                          seasonInteractiveSearchLoadingByCollection?.[
                            collection.id
                          ] === true
                        }
                        onRunSeasonInteractiveSearch={seasonInteractiveSearchActionByKey.get(
                          item.key,
                        )}
                        seasonSearchIndexerProgress={
                          seasonSearchIndexerProgressByCollection?.[
                            collection.id
                          ]
                        }
                        searchBlocked={
                          searchBlockedByCollection[collection.id] === true
                        }
                        onQueueFromSeasonSearch={
                          canManageTitle ? onQueueFromSeasonSearch : undefined
                        }
                        onDeleteFile={canManageTitle ? onDeleteFile : undefined}
                        selectedEpisodeIds={
                          episodeSelectionEnabled
                            ? selectedEpisodeIds
                            : undefined
                        }
                        pendingEpisodeIds={
                          episodeSelectionEnabled
                            ? pendingEpisodeIds
                            : undefined
                        }
                        onToggleEpisodeSelected={
                          episodeSelectionEnabled
                            ? handleToggleEpisodeSelected
                            : undefined
                        }
                        onSetSeasonSelected={
                          episodeSelectionEnabled
                            ? handleSetSeasonSelected
                            : undefined
                        }
                        onToggleUnloadedSeasonSelected={
                          episodeSelectionEnabled && onLoadCollectionEpisodes
                            ? handleToggleUnloadedSeasonSelected
                            : undefined
                        }
                        seasonSelectionQueued={queuedSeasonSelections.has(
                          collection.id,
                        )}
                      />
                    );
                  })}
                </>
              ) : (
                <p className="text-sm text-muted-foreground">
                  {t("title.noTrackedSeasons")}
                </p>
              )}
            </CardContent>
            {hydrating ? (
              <div className="absolute inset-0 z-10 flex items-center justify-center bg-background/75 backdrop-blur-sm">
                <div className="flex items-center gap-3 rounded-full border border-border bg-card/95 px-4 py-2 text-sm font-medium text-foreground shadow-lg">
                  <LoadingMark className="h-4 w-4" />
                  <span>{t("title.fetchingData")}</span>
                </div>
              </div>
            ) : null}
          </Card>
        </div>

        <TitleMoreLikeThisStrip
          items={title.moreLikeThis ?? []}
          fallbackYearLabel={
            title.facet === "ANIME" ? t("nav.anime") : t("nav.series")
          }
          {...moreLikeThisActions}
        />

        <HorizontalRailScrollGroup>
          <TitleCastStrip credits={titleCastOriginalCredits(title.credits)} />

          <TitleDubCastStrip credits={title.credits} />
        </HorizontalRailScrollGroup>

        <TitleBlockedReleasesSection
          key={title.id}
          entries={releaseBlocklistEntries}
          canManageTitle={
            canManageTitle && Boolean(onClearReleaseBlocklistEntry)
          }
          clearingEntryId={clearingReleaseBlocklistEntryId ?? null}
          onClear={(entryId) => onClearReleaseBlocklistEntry?.(entryId)}
        />

        {title ? (
          <TitleHistoryModal
            open={historyOpen}
            onOpenChange={setHistoryOpen}
            titleId={historyCollectionScope?.titleId ?? title.id}
            titleName={title.name}
            scopedEpisode={historyEpisodeScope}
            scopedCollection={historyCollectionScope}
          />
        ) : null}
        {replaceConflictDialog}
        {itemMenu.element}
      </div>
    </>
  );
}

export const SeriesOverviewView = React.memo(SeriesOverviewViewImpl);
