import * as React from "react";
import {
  RefreshScoresButton,
  scoreRefreshMenuEntries,
  useScoreRefresh,
} from "@/components/common/refresh-scores-button";
import { useCanManageOverviewTitle } from "@/lib/hooks/use-title-overview-access";
import {
  ChevronDown,
  ChevronRight,
  Eye,
  EyeOff,
  HardDrive,
  History,
  Search,
  Zap,
} from "lucide-react";
import {
  Table,
  TableActionsHead,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { IconButton } from "@/components/ui/icon-button";
import { Checkbox } from "@/components/ui/checkbox";
import {
  ITEM_MENU_HOLD_CLASS,
  ItemMenuButton,
  type ItemMenuRequest,
} from "@/components/ui/item-menu";
import { SearchResultBuckets } from "@/components/common/release-search-results";
import {
  ReleaseSearchLoader,
  ReleaseSearchSummary,
} from "@/components/common/release-search-status";
import { deriveInteractiveSearchPresentation } from "@/lib/utils/interactive-search-presentation";
import { TitleSearchDownloadClientNotice } from "@/components/common/title-search-download-client-notice";
import { QualityProfileSearchMenu } from "@/components/common/quality-profile-search-menu";
import { distinctReleaseCount } from "@/lib/graphql/release-search-profiles";
import {
  qualityProfileDisplayName,
  selectableQualityProfiles,
  type TitleQualityProfile,
} from "@/lib/types/title-quality-profiles";
import { useTranslate } from "@/lib/context/translate-context";
import type { InteractiveSearchIndexerProgress } from "@/lib/graphql/release-search";
import type { Release } from "@/lib/types";
import { cn } from "@/lib/utils";
import { InteractiveSearchDialog } from "@/components/common/interactive-search-dialog";
import { useIsNarrowElement } from "@/lib/hooks/use-mobile";
import {
  selectorId,
  seriesOverviewSeasonInteractiveSearchId,
  seriesOverviewSeasonMonitorId,
  seriesOverviewSeasonSectionId,
  seriesOverviewSeasonSearchId,
  seriesOverviewSeasonSelectId,
  seriesOverviewSeasonToggleId,
} from "@/lib/utils/dom-ids";
import {
  EpisodeProgressBar,
  getCollectionEpisodeProgressPresentation,
} from "@/components/views/media-content/title-table-shared";
import type {
  CollectionEpisode,
  EpisodeMediaFile,
  TitleCollection,
  TitleReleaseBlocklistEntry,
} from "@/components/containers/series-overview-container";
import type { ExternalSubtitleRecord } from "@/lib/types/subtitles";
import type { DownloadQueueItem } from "@/lib/types/download-queue";
import { seasonNumberOfCollection } from "@/lib/utils/library-files-url";
import { sameDownloadQueueItem } from "@/lib/utils/download-queue";
import { seasonHasSelectableEpisodes } from "@/lib/utils/season-selection";
import {
  countEpisodeProgress,
  episodeProgressCounts,
  utcCalendarDay,
} from "@/lib/utils/episode-progress";
import {
  formatFileSize,
  isSpecialsCollection,
  layoutSeasonHeadings,
  seasonHeading,
} from "./helpers";
import { EpisodeRow } from "./episode-row";
import {
  EpisodeTableActionButton,
  EMPTY_EPISODE_FILES,
  EMPTY_RELEASES,
  EMPTY_SUBTITLE_DOWNLOADS,
} from "./season-section-utils";
import { LoadingMark } from "@/components/common/loading-mark";
import {
  joinMenuGroups,
  openMenuEntries,
  selectMenuEntry,
  seriesMenuItemKey,
  useRegisterSeriesItemMenu,
  type RegisterSeriesItemMenu,
} from "./series-item-menu";

const EMPTY_INDEXER_PROGRESS: InteractiveSearchIndexerProgress[] = [];
// Below this section width the episode table squeezes titles into a
// one-word column, so episodes render as cards instead.
const EPISODE_TABLE_MIN_WIDTH = 720;

export { SeriesMovieTimelineSection } from "./series-movie-row";

// The inline actions, size and progress take about 340px and the heading
// truncates into the rest, so they still fit a desktop side panel (about
// 620px at a 1440px window). Below this the heading would be squeezed to a
// few characters, so phones get the actions menu instead.
const SEASON_ACTIONS_MENU_MAX_WIDTH = 600;

type SeasonSectionProps = {
  collection: TitleCollection;
  facet: string;
  episodes: CollectionEpisode[];
  episodesReady?: boolean;
  expanded: boolean;
  onToggle: () => void;
  initiallyOpenEpisodeId?: string | null;
  mediaFilesByEpisode: Record<string, EpisodeMediaFile[]>;
  onLoadEpisodeDetail?: (episodeId: string) => Promise<void> | void;
  activeDownloadEpisodeIds?: ReadonlySet<string>;
  downloadQueueItemByEpisodeId?: Record<string, DownloadQueueItem | undefined>;
  subtitleDownloads?: ExternalSubtitleRecord[];
  /** Library the series' media files belong to; gates subtitle controls. */
  libraryId: string | null;
  onRefreshSubtitles?: () => Promise<void> | void;
  releaseBlocklistEntries: TitleReleaseBlocklistEntry[];
  clearingReleaseBlocklistEntryId?: string | null;
  searchResultsByEpisode: Record<string, Release[]>;
  searchIndexerProgressByEpisode: Record<
    string,
    InteractiveSearchIndexerProgress[]
  >;
  searchLoadingByEpisode: Record<string, boolean>;
  searchBlockedByEpisode: Record<string, boolean>;
  autoSearchLoadingByEpisode: Record<string, boolean>;
  onClearReleaseBlocklistEntry?: (entryId: string) => Promise<void> | void;
  onRunEpisodeSearch?: (episode: CollectionEpisode) => void;
  onOpenEpisodeHistory?: (episode: CollectionEpisode) => void;
  onOpenSeasonHistory?: (collection: TitleCollection) => void;
  /** Opens the Files page narrowed to one season of the title. */
  onManageSeasonFiles?: (seasonNumber: number) => void;
  onQueueFromEpisodeSearch?: (
    episode: CollectionEpisode,
    release: Release,
  ) => Promise<void> | void;
  onQueueAdditionalFromEpisodeSearch?: (
    episode: CollectionEpisode,
    release: Release,
  ) => Promise<void> | void;
  onAutoSearchEpisode?: (episode: CollectionEpisode) => void;
  onSetCollectionMonitored?: (
    collectionId: string,
    monitored: boolean,
  ) => Promise<void>;
  onSetEpisodeMonitored?: (
    episodeId: string,
    monitored: boolean,
  ) => Promise<void>;
  seasonSearchResults?: Release[];
  seasonSearchLoading?: boolean;
  searchBlocked?: boolean;
  /** `qualityProfileKey` is undefined for the main quality profile. */
  onRunSeasonSearch?: (qualityProfileKey?: string) => void;
  /** The title's quality profiles; more than one lets Search pick which. */
  qualityProfiles?: readonly TitleQualityProfile[] | null;
  seasonInteractiveSearchLoading?: boolean;
  seasonSearchIndexerProgress?: InteractiveSearchIndexerProgress[];
  /** Interactive search of the whole season, listed under this header. */
  onRunSeasonInteractiveSearch?: () => void;
  onQueueFromSeasonSearch?: (
    collection: TitleCollection,
    release: Release,
  ) => Promise<void> | void;
  onDeleteFile?: (fileId: string) => void;
  onMakePrimaryFile?: (
    fileId: string,
    episodeId?: string,
  ) => Promise<void> | void;
  onAssignFileToEpisode?: (fileId: string) => void;
  onMoveFileToQualityProfile?: (fileId: string) => void;
  primaryMovieFileUpdatingId?: string | null;
  /**
   * Episode ids currently selected for the bulk file delete. Selection is only
   * wired when the viewer can manage the title.
   */
  selectedEpisodeIds?: ReadonlySet<string>;
  /** Episodes locked by an in-flight file-deletion job; their checkboxes are disabled. */
  pendingEpisodeIds?: ReadonlySet<string>;
  onToggleEpisodeSelected?: (episodeId: string) => void;
  onSetSeasonSelected?: (episodeIds: string[], selected: boolean) => void;
  /**
   * Ticks or unticks the header checkbox of a season whose episodes have not
   * loaded yet. The owner loads them and selects the season once they arrive.
   */
  onToggleUnloadedSeasonSelected?: (collectionId: string) => void;
  /** The season was ticked before its episodes loaded and is waiting on them. */
  seasonSelectionQueued?: boolean;
  /** Hands the season's and its episodes' menus to the screen's gesture. */
  registerItemMenu?: RegisterSeriesItemMenu;
  /** Opens the screen's one item menu. */
  onOpenItemMenu?: (request: ItemMenuRequest) => void;
};

const EPISODE_SCOPED_PROPS = new Set<keyof SeasonSectionProps>([
  "activeDownloadEpisodeIds",
  "autoSearchLoadingByEpisode",
  "downloadQueueItemByEpisodeId",
  "mediaFilesByEpisode",
  "searchBlockedByEpisode",
  "searchIndexerProgressByEpisode",
  "searchLoadingByEpisode",
  "searchResultsByEpisode",
  // Compared per episode below: the Set identity changes on every selection
  // change, but only the seasons whose episodes actually changed must re-render.
  "selectedEpisodeIds",
  "pendingEpisodeIds",
]);

function sameSeasonSectionProps(
  previous: SeasonSectionProps,
  next: SeasonSectionProps,
): boolean {
  for (const key of [
    ...new Set([...Object.keys(previous), ...Object.keys(next)]),
  ] as (keyof SeasonSectionProps)[]) {
    if (
      !EPISODE_SCOPED_PROPS.has(key) &&
      !Object.is(previous[key], next[key])
    ) {
      return false;
    }
  }

  for (const episode of previous.episodes) {
    const episodeId = episode.id;
    if (
      (previous.activeDownloadEpisodeIds?.has(episodeId) ?? false) !==
        (next.activeDownloadEpisodeIds?.has(episodeId) ?? false) ||
      previous.autoSearchLoadingByEpisode[episodeId] !==
        next.autoSearchLoadingByEpisode[episodeId] ||
      previous.mediaFilesByEpisode[episodeId] !==
        next.mediaFilesByEpisode[episodeId] ||
      previous.searchBlockedByEpisode[episodeId] !==
        next.searchBlockedByEpisode[episodeId] ||
      previous.searchIndexerProgressByEpisode[episodeId] !==
        next.searchIndexerProgressByEpisode[episodeId] ||
      previous.searchLoadingByEpisode[episodeId] !==
        next.searchLoadingByEpisode[episodeId] ||
      previous.searchResultsByEpisode[episodeId] !==
        next.searchResultsByEpisode[episodeId] ||
      (previous.selectedEpisodeIds?.has(episodeId) ?? false) !==
        (next.selectedEpisodeIds?.has(episodeId) ?? false) ||
      (previous.pendingEpisodeIds?.has(episodeId) ?? false) !==
        (next.pendingEpisodeIds?.has(episodeId) ?? false)
    ) {
      return false;
    }

    const previousQueueItem =
      previous.downloadQueueItemByEpisodeId?.[episodeId];
    const nextQueueItem = next.downloadQueueItemByEpisodeId?.[episodeId];
    if (
      (previousQueueItem === undefined) !== (nextQueueItem === undefined) ||
      (previousQueueItem !== undefined &&
        nextQueueItem !== undefined &&
        !sameDownloadQueueItem(previousQueueItem, nextQueueItem))
    ) {
      return false;
    }
  }

  return true;
}

function SeasonSectionImpl({
  collection,
  episodes,
  episodesReady = true,
  expanded,
  facet,
  onToggle,
  initiallyOpenEpisodeId,
  mediaFilesByEpisode,
  onLoadEpisodeDetail,
  activeDownloadEpisodeIds,
  downloadQueueItemByEpisodeId,
  releaseBlocklistEntries,
  clearingReleaseBlocklistEntryId,
  subtitleDownloads,
  libraryId,
  onRefreshSubtitles,
  searchResultsByEpisode,
  searchIndexerProgressByEpisode,
  searchLoadingByEpisode,
  searchBlockedByEpisode,
  onRunEpisodeSearch,
  onOpenEpisodeHistory,
  onOpenSeasonHistory,
  onManageSeasonFiles,
  onQueueFromEpisodeSearch,
  onQueueAdditionalFromEpisodeSearch,
  autoSearchLoadingByEpisode,
  onAutoSearchEpisode,
  onClearReleaseBlocklistEntry,
  onSetCollectionMonitored,
  onSetEpisodeMonitored,
  seasonSearchResults,
  seasonSearchLoading,
  searchBlocked = false,
  onRunSeasonSearch,
  qualityProfiles,
  seasonInteractiveSearchLoading = false,
  seasonSearchIndexerProgress = EMPTY_INDEXER_PROGRESS,
  onRunSeasonInteractiveSearch,
  onQueueFromSeasonSearch,
  onDeleteFile,
  onMakePrimaryFile,
  onAssignFileToEpisode,
  onMoveFileToQualityProfile,
  primaryMovieFileUpdatingId = null,
  selectedEpisodeIds,
  pendingEpisodeIds,
  onToggleEpisodeSelected,
  onSetSeasonSelected,
  onToggleUnloadedSeasonSelected,
  seasonSelectionQueued = false,
  registerItemMenu,
  onOpenItemMenu,
}: SeasonSectionProps) {
  const t = useTranslate();
  const seasonSearchProfiles = selectableQualityProfiles(qualityProfiles);
  const seasonSearchPresentation = React.useMemo(
    () =>
      deriveInteractiveSearchPresentation({
        hasSnapshot: seasonSearchResults !== undefined,
        loading: seasonInteractiveSearchLoading,
        resultCount: seasonSearchResults
          ? distinctReleaseCount(seasonSearchResults)
          : 0,
        indexers: seasonSearchIndexerProgress,
      }),
    [
      seasonInteractiveSearchLoading,
      seasonSearchIndexerProgress,
      seasonSearchResults,
    ],
  );
  const canRefreshScores = useCanManageOverviewTitle(libraryId);
  const sectionRef = React.useRef<HTMLDivElement>(null);
  // The overview also renders inside a side panel, so the episode table
  // gives way to cards by the section's own width, not the window's.
  const isMobile = useIsNarrowElement(sectionRef, EPISODE_TABLE_MIN_WIDTH);
  const Chevron = expanded ? ChevronDown : ChevronRight;
  const [seasonToggling, setSeasonToggling] = React.useState(false);
  const [seasonSearchOpen, setSeasonSearchOpen] = React.useState(false);
  const actionsInMenu = useIsNarrowElement(
    sectionRef,
    SEASON_ACTIONS_MENU_MAX_WIDTH,
  );
  const stableSubtitleDownloads = subtitleDownloads ?? EMPTY_SUBTITLE_DOWNLOADS;
  const selectionEnabled = Boolean(onToggleEpisodeSelected);
  const layoutHeadings = React.useMemo(
    () => layoutSeasonHeadings(episodes, t),
    [episodes, t],
  );

  // Episodes an in-flight deletion job holds are out of the season checkbox's
  // reach, so its state reflects only the rows the operator can still act on.
  const selectableEpisodeIds = React.useMemo(
    () =>
      episodes
        .filter((episode) => !(pendingEpisodeIds?.has(episode.id) ?? false))
        .map((episode) => episode.id),
    [episodes, pendingEpisodeIds],
  );

  const seasonSelectionState: boolean | "indeterminate" = React.useMemo(() => {
    if (selectableEpisodeIds.length === 0) {
      return false;
    }
    const selectedCount = selectableEpisodeIds.filter(
      (episodeId) => selectedEpisodeIds?.has(episodeId) ?? false,
    ).length;
    if (selectedCount === 0) {
      return false;
    }
    return selectedCount === selectableEpisodeIds.length
      ? true
      : "indeterminate";
  }, [selectableEpisodeIds, selectedEpisodeIds]);

  const seasonSelectable = seasonHasSelectableEpisodes({
    episodesReady,
    selectableEpisodeCount: selectableEpisodeIds.length,
    episodeRecordsTotal: collection.episodeRecordsTotal,
  });
  const seasonCheckboxState =
    !episodesReady && seasonSelectionQueued ? true : seasonSelectionState;

  const handleToggleSeasonSelection = React.useCallback(() => {
    if (!episodesReady) {
      // A collapsed season has not loaded its episodes; the owner loads them
      // and applies the selection once they arrive.
      onToggleUnloadedSeasonSelected?.(collection.id);
      return;
    }
    if (!onSetSeasonSelected) {
      return;
    }
    onSetSeasonSelected(selectableEpisodeIds, seasonSelectionState !== true);
  }, [
    collection.id,
    episodesReady,
    onSetSeasonSelected,
    onToggleUnloadedSeasonSelected,
    seasonSelectionState,
    selectableEpisodeIds,
  ]);

  const seasonCheckedState: boolean | "indeterminate" = React.useMemo(() => {
    if (episodes.length === 0) {
      // Episodes hydrate lazily; before they load, derive the eye state from
      // the SQL aggregate counts so collapsed seasons still reflect episode
      // monitoring.
      const aggregateTotal = collection.episodesTotal;
      const aggregateMonitored = collection.episodesMonitored;
      if (
        typeof aggregateTotal === "number" &&
        aggregateTotal > 0 &&
        typeof aggregateMonitored === "number"
      ) {
        if (aggregateMonitored === 0) {
          return false;
        }
        if (aggregateMonitored >= aggregateTotal) {
          return true;
        }
        return "indeterminate";
      }
      return collection.monitored;
    }

    const monitoredCount = episodes.filter(
      (episode) => episode.monitored,
    ).length;
    if (monitoredCount === 0) {
      return false;
    }
    if (monitoredCount === episodes.length) {
      return true;
    }
    return "indeterminate";
  }, [
    collection.episodesMonitored,
    collection.episodesTotal,
    collection.monitored,
    episodes,
  ]);

  const episodeRangeLabel = React.useMemo(() => {
    if (!collection.firstEpisodeNumber && !collection.lastEpisodeNumber) {
      return null;
    }

    return t("title.episodeRange", {
      start: collection.firstEpisodeNumber ?? "?",
      end: collection.lastEpisodeNumber ?? "?",
    });
  }, [collection.firstEpisodeNumber, collection.lastEpisodeNumber, t]);

  const collectionEpisodeProgress = React.useMemo(() => {
    // The season's counts come with the response; before they do, the loaded
    // episodes are counted the same way.
    const counts =
      episodeProgressCounts(collection) ??
      countEpisodeProgress(
        episodes.map((episode) => ({
          monitored: episode.monitored,
          airDate: episode.airDate,
          hasFile:
            (mediaFilesByEpisode[episode.id] ?? EMPTY_EPISODE_FILES).length > 0,
        })),
        utcCalendarDay(new Date()),
      );
    if (counts.total === 0) {
      return null;
    }

    return getCollectionEpisodeProgressPresentation(counts, t);
  }, [collection, episodes, mediaFilesByEpisode, t]);

  const collectionSizeLabel = React.useMemo(() => {
    if (typeof collection.sizeBytes === "number" && collection.sizeBytes >= 0) {
      return formatFileSize(collection.sizeBytes);
    }

    return null;
  }, [collection.sizeBytes]);

  const isSpecials = isSpecialsCollection(collection);
  const showCollectionHeader = true;
  const showSectionContent = expanded;

  const handleToggleSeasonMonitored = () => {
    if (!onSetCollectionMonitored) {
      return;
    }

    setSeasonToggling(true);
    const nextMonitored = seasonCheckedState !== true;
    onSetCollectionMonitored(collection.id, nextMonitored).finally(() =>
      setSeasonToggling(false),
    );
  };
  const handleSeasonInteractiveSearch = () => {
    setSeasonSearchOpen(true);
    onRunSeasonInteractiveSearch?.();
  };
  const seasonSelectionDisabled =
    !seasonSelectable || (!episodesReady && !onToggleUnloadedSeasonSelected);
  const scoreRefresh = useScoreRefresh();
  const scoreSelection = { seasonIds: [collection.id] };
  const seasonName = seasonHeading(collection, t);
  const seasonNumber = seasonNumberOfCollection(collection.collectionIndex);
  const seasonMenuContents = (): Pick<
    ItemMenuRequest,
    "heading" | "entries"
  > => ({
    heading: seasonName,
    entries: joinMenuGroups([
      openMenuEntries(t, expanded, onToggle),
      [
        {
          kind: "action",
          id: "monitor",
          label: t("title.seasonMonitored"),
          icon: seasonCheckedState === false ? EyeOff : Eye,
          disabled: !onSetCollectionMonitored || seasonToggling,
          onSelect: handleToggleSeasonMonitored,
        },
        ...(canRefreshScores
          ? scoreRefreshMenuEntries(t, scoreRefresh, scoreSelection)
          : []),
        ...(onOpenSeasonHistory
          ? [
              {
                kind: "action",
                id: "history",
                label: t("history.title"),
                icon: History,
                onSelect: () => onOpenSeasonHistory(collection),
              } as const,
            ]
          : []),
        ...(onManageSeasonFiles && seasonNumber !== null
          ? [
              {
                kind: "action",
                id: "manage-files",
                label: t("libraryFiles.manage"),
                icon: HardDrive,
                onSelect: () => onManageSeasonFiles(seasonNumber),
              } as const,
            ]
          : []),
        ...(onRunSeasonSearch && seasonSearchProfiles.length > 1
          ? seasonSearchProfiles.map(
              (profile) =>
                ({
                  kind: "action",
                  id: `auto-search-${profile.key || "main"}`,
                  label: t("qualityProfiles.autoSearch.forProfile", {
                    name: qualityProfileDisplayName(profile, t),
                  }),
                  icon: Zap,
                  disabled: seasonSearchLoading === true,
                  onSelect: () =>
                    onRunSeasonSearch(profile.isMain ? undefined : profile.key),
                }) as const,
            )
          : []),
        ...(onRunSeasonSearch && seasonSearchProfiles.length <= 1
          ? [
              {
                kind: "action",
                id: "auto-search",
                label: t("label.search"),
                icon: Zap,
                disabled: seasonSearchLoading === true,
                onSelect: () => onRunSeasonSearch(),
              } as const,
            ]
          : []),
        ...(onRunSeasonInteractiveSearch && onQueueFromSeasonSearch
          ? [
              {
                kind: "action",
                id: "interactive-search",
                label: t("label.interactiveSearch"),
                icon: Search,
                disabled: seasonInteractiveSearchLoading,
                onSelect: handleSeasonInteractiveSearch,
              } as const,
            ]
          : []),
      ],
      selectionEnabled
        ? [
            selectMenuEntry(
              t,
              seasonCheckboxState === true,
              seasonSelectionDisabled,
              handleToggleSeasonSelection,
            ),
          ]
        : [],
    ]),
  });
  const headerId = seriesOverviewSeasonToggleId(collection.collectionIndex);
  const menuItemKey = seriesMenuItemKey("season", collection.id);
  useRegisterSeriesItemMenu(registerItemMenu, menuItemKey, {
    name: seasonName,
    openerId: headerId,
    contents: seasonMenuContents,
  });

  return (
    <div
      ref={sectionRef}
      id={seriesOverviewSeasonSectionId(collection.id)}
      data-timeline-kind="collection"
      data-collection-id={collection.id}
      className="overflow-hidden rounded-lg border border-border bg-background/40"
    >
      {showCollectionHeader ? (
        <div
          id={headerId}
          data-series-menu-item={registerItemMenu ? menuItemKey : undefined}
          role="button"
          tabIndex={0}
          aria-expanded={expanded}
          onClick={onToggle}
          onKeyDown={(event) => {
            if (event.key === "Enter" || event.key === " ") {
              event.preventDefault();
              onToggle();
            }
          }}
          // The section clips to its rounded border, so the focus ring is drawn
          // inset and the header takes the section's corner radius, keeping the
          // ring whole at the corners.
          className={cn(
            "flex w-full cursor-pointer flex-wrap items-center justify-between gap-3 bg-card/60 px-4 py-2 max-sm:gap-y-1 max-sm:px-3 text-left transition hover:bg-accent/80 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-[var(--scry-focus)]",
            expanded ? "rounded-t-[inherit]" : "rounded-[inherit]",
            registerItemMenu && ITEM_MENU_HOLD_CLASS,
          )}
        >
          <div className="flex min-w-0 flex-1 items-center gap-2">
            {selectionEnabled ? (
              // On desktop this mirrors the table's 40px selection column
              // (pulled back through the header's px-4) so the season and
              // episode checkboxes share one vertical line.
              <div
                className={cn(
                  "flex shrink-0 items-center justify-center",
                  !isMobile && "-ml-4 mr-2 w-10",
                )}
              >
                <Checkbox
                  id={seriesOverviewSeasonSelectId(collection.id)}
                  size="table"
                  className="shrink-0"
                  checked={seasonCheckboxState}
                  disabled={seasonSelectionDisabled}
                  aria-label={t("seriesOverview.selectSeasonForDelete", {
                    name: seasonHeading(collection, t),
                  })}
                  onClick={(event) => event.stopPropagation()}
                  onCheckedChange={handleToggleSeasonSelection}
                />
              </div>
            ) : null}
            <button
              id={seriesOverviewSeasonMonitorId(collection.id)}
              type="button"
              disabled={!onSetCollectionMonitored || seasonToggling}
              aria-label={t("title.seasonMonitored")}
              className={cn(
                "touch-target inline-flex size-6 shrink-0 items-center justify-center rounded transition-colors",
                seasonToggling && "opacity-50",
                seasonCheckedState === true
                  ? "text-[var(--scry-success-text-soft)]"
                  : seasonCheckedState === "indeterminate"
                    ? "text-[var(--scry-warning-text)]"
                    : "text-muted-foreground/60",
              )}
              onClick={(event) => {
                event.stopPropagation();
                handleToggleSeasonMonitored();
              }}
            >
              {seasonCheckedState === false ? (
                <EyeOff className="size-5" />
              ) : (
                <Eye className="size-5" />
              )}
            </button>
            <Chevron className="h-4 w-4 shrink-0 text-muted-foreground" />
            <div className="min-w-0">
              <p className="truncate text-sm font-semibold text-foreground max-sm:whitespace-normal max-sm:[overflow-wrap:anywhere]">
                {seasonHeading(collection, t)}
              </p>
              {episodeRangeLabel ? (
                <p className="text-xs text-muted-foreground">
                  {episodeRangeLabel}
                </p>
              ) : null}
            </div>
          </div>
          <div
            className={cn(
              "ml-auto flex shrink-0 items-center gap-2 empty:hidden",
              actionsInMenu && "gap-1.5 max-sm:contents",
            )}
          >
            {/* On a phone the name keeps its line; size and count sit below. */}
            <div
              className={cn(
                "contents",
                actionsInMenu &&
                  "max-sm:order-last max-sm:flex max-sm:basis-full max-sm:items-center max-sm:gap-3 max-sm:empty:hidden",
              )}
            >
              {collectionSizeLabel ? (
                <span className="text-xs tabular-nums text-muted-foreground">
                  {collectionSizeLabel}
                </span>
              ) : null}
              {!isSpecials && collectionEpisodeProgress ? (
                <EpisodeProgressBar
                  progress={collectionEpisodeProgress}
                  compact
                  className={
                    actionsInMenu
                      ? "w-20 max-sm:mx-0 max-sm:w-28"
                      : "w-[6.75rem]"
                  }
                />
              ) : null}
            </div>
            {actionsInMenu && onOpenItemMenu ? (
              // The header's own click and keys expand the season.
              <span
                className="ml-auto inline-flex shrink-0"
                onClick={(event) => event.stopPropagation()}
                onKeyDown={(event) => event.stopPropagation()}
              >
                <ItemMenuButton
                  id={selectorId("season-actions", collection.id)}
                  menu={{ open: onOpenItemMenu }}
                  label={t("title.menuActionsFor", { name: seasonName })}
                  request={seasonMenuContents}
                />
              </span>
            ) : null}
            {canRefreshScores && !actionsInMenu ? (
              <RefreshScoresButton
                appearance="icon"
                id={`season-refresh-scores-${collection.id}`}
                selection={scoreSelection}
                refresh={scoreRefresh}
              />
            ) : null}
            {onOpenSeasonHistory && !actionsInMenu ? (
              <IconButton
                id={`season-history-${collection.id}`}
                label={`${seasonHeading(collection, t)} — ${t("history.title")}`}
                onKeyDown={(event) => event.stopPropagation()}
                onClick={(event) => {
                  event.stopPropagation();
                  onOpenSeasonHistory(collection);
                }}
              >
                <History className="h-4 w-4" />
              </IconButton>
            ) : null}
            {onRunSeasonSearch && !actionsInMenu ? (
              <QualityProfileSearchMenu
                id={seriesOverviewSeasonSearchId(collection.id)}
                qualityProfiles={qualityProfiles}
                onSearch={onRunSeasonSearch}
                anchorClassName="inline-flex"
              >
                {(trigger) => (
                  <EpisodeTableActionButton
                    id={seriesOverviewSeasonSearchId(collection.id)}
                    tone="auto"
                    aria-label={t("series.searchSeason")}
                    aria-expanded={trigger.expanded}
                    aria-controls={trigger.controlsId}
                    showTitleAttribute={false}
                    disabled={seasonSearchLoading === true}
                    onClick={(event) => {
                      event.stopPropagation();
                      trigger.onClick();
                    }}
                    label={t("series.searchSeason")}
                    tooltip={t("help.seasonSearchTooltip")}
                    tooltipSide="left"
                    tooltipClassName="w-auto text-left"
                  >
                    {seasonSearchLoading === true ? (
                      <LoadingMark className="h-4 w-4" />
                    ) : (
                      <Zap className="h-4 w-4" />
                    )}
                  </EpisodeTableActionButton>
                )}
              </QualityProfileSearchMenu>
            ) : null}
            {onRunSeasonInteractiveSearch &&
            onQueueFromSeasonSearch &&
            !actionsInMenu ? (
              <EpisodeTableActionButton
                id={seriesOverviewSeasonInteractiveSearchId(collection.id)}
                tone="search"
                aria-label={t("series.interactiveSearchSeason")}
                showTitleAttribute={false}
                disabled={seasonInteractiveSearchLoading}
                onClick={(event) => {
                  event.stopPropagation();
                  handleSeasonInteractiveSearch();
                }}
                label={t("series.interactiveSearchSeason")}
                tooltip={t("help.seasonInteractiveSearchTooltip")}
                tooltipSide="left"
                tooltipClassName="w-auto text-left"
              >
                {seasonInteractiveSearchLoading ? (
                  <LoadingMark className="h-4 w-4" />
                ) : (
                  <Search className="h-4 w-4" />
                )}
              </EpisodeTableActionButton>
            ) : null}
          </div>
        </div>
      ) : null}

      {searchBlocked &&
      (onRunSeasonSearch || onRunSeasonInteractiveSearch) &&
      showCollectionHeader ? (
        <div className="border-t border-border bg-card/40 p-4">
          <TitleSearchDownloadClientNotice />
        </div>
      ) : null}

      {seasonSearchOpen && onQueueFromSeasonSearch ? (
        <InteractiveSearchDialog
          id={selectorId("series-overview-season-search-dialog", collection.id)}
          open={seasonSearchOpen}
          onOpenChange={setSeasonSearchOpen}
          title={t("seasonSection.seasonSearchResults", {
            season: seasonHeading(collection, t),
          })}
          description={t("series.interactiveSearchSeason")}
        >
          {searchBlocked ? (
            <TitleSearchDownloadClientNotice />
          ) : (
            <>
              <div className="mb-2 flex items-start gap-4">
                <ReleaseSearchSummary
                  presentation={seasonSearchPresentation}
                  results={seasonSearchResults ?? EMPTY_RELEASES}
                  dataUi="season-release-search-summary"
                />
              </div>
              {seasonSearchPresentation.showInitialLoader ? (
                <ReleaseSearchLoader />
              ) : seasonSearchResults && seasonSearchResults.length > 0 ? (
                <SearchResultBuckets
                  titleId={collection.titleId}
                  ownedScope={{ collectionId: collection.id }}
                  results={seasonSearchResults}
                  onQueue={(release) =>
                    onQueueFromSeasonSearch(collection, release)
                  }
                  requireCandidateToken
                />
              ) : (
                <p className="text-sm text-muted-foreground">
                  {t("nzb.noResultsYet")}
                </p>
              )}
            </>
          )}
        </InteractiveSearchDialog>
      ) : null}

      {showSectionContent ? (
        <>
          {!episodesReady ? (
            <div
              className={cn(
                showCollectionHeader && "border-t border-border",
                "flex items-center gap-2 px-4 py-3 text-sm text-muted-foreground",
              )}
            >
              <LoadingMark className="h-4 w-4" />
              {t("label.loading")}
            </div>
          ) : episodes.length === 0 ? (
            <div
              className={cn(
                showCollectionHeader && "border-t border-border",
                "px-4 py-3 text-sm text-muted-foreground",
              )}
            >
              {t("seasonSection.noEpisodeRecords")}
            </div>
          ) : isMobile ? (
            <div
              className={cn(
                showCollectionHeader && "border-t border-border",
                "p-2 max-sm:p-1.5",
              )}
            >
              <div className="space-y-2">
                {episodes.map((episode) => (
                  <React.Fragment key={episode.id}>
                    {layoutHeadings.has(episode.id) ? (
                      <p
                        id={selectorId(
                          "series-overview-layout-season",
                          episode.id,
                        )}
                        className="px-2 pt-2 text-xs font-semibold text-muted-foreground"
                      >
                        {layoutHeadings.get(episode.id)}
                      </p>
                    ) : null}
                    <EpisodeRow
                      autoSearching={
                        autoSearchLoadingByEpisode[episode.id] === true
                      }
                      collection={collection}
                      clearingReleaseBlocklistEntryId={
                        clearingReleaseBlocklistEntryId
                      }
                      episode={episode}
                      episodeFiles={
                        mediaFilesByEpisode[episode.id] ?? EMPTY_EPISODE_FILES
                      }
                      episodeIndexerProgress={
                        searchIndexerProgressByEpisode[episode.id] ??
                        EMPTY_INDEXER_PROGRESS
                      }
                      episodeResults={
                        searchResultsByEpisode[episode.id] ?? EMPTY_RELEASES
                      }
                      facet={facet}
                      hasSearchResults={Object.prototype.hasOwnProperty.call(
                        searchResultsByEpisode,
                        episode.id,
                      )}
                      initiallyOpen={episode.id === initiallyOpenEpisodeId}
                      isMobile={true}
                      onLoadEpisodeDetail={onLoadEpisodeDetail}
                      onAutoSearchEpisode={onAutoSearchEpisode}
                      onClearReleaseBlocklistEntry={
                        onClearReleaseBlocklistEntry
                      }
                      onDeleteFile={onDeleteFile}
                      onMakePrimaryFile={onMakePrimaryFile}
                      onAssignFileToEpisode={onAssignFileToEpisode}
                      onMoveFileToQualityProfile={onMoveFileToQualityProfile}
                      onOpenHistory={onOpenEpisodeHistory}
                      onQueueFromEpisodeSearch={onQueueFromEpisodeSearch}
                      onQueueAdditionalFromEpisodeSearch={
                        onQueueAdditionalFromEpisodeSearch
                      }
                      onRefreshSubtitles={onRefreshSubtitles}
                      onRunEpisodeSearch={onRunEpisodeSearch}
                      onSetEpisodeMonitored={onSetEpisodeMonitored}
                      onToggleSelected={onToggleEpisodeSelected}
                      registerItemMenu={registerItemMenu}
                      selected={selectedEpisodeIds?.has(episode.id) ?? false}
                      selectionPending={
                        pendingEpisodeIds?.has(episode.id) ?? false
                      }
                      downloadActive={
                        activeDownloadEpisodeIds?.has(episode.id) ?? false
                      }
                      queueItem={downloadQueueItemByEpisodeId?.[episode.id]}
                      releaseBlocklistEntries={releaseBlocklistEntries}
                      searchBlocked={
                        searchBlockedByEpisode[episode.id] === true
                      }
                      searchLoading={
                        searchLoadingByEpisode[episode.id] === true
                      }
                      subtitleDownloads={stableSubtitleDownloads}
                      libraryId={libraryId}
                      primaryMovieFileUpdatingId={primaryMovieFileUpdatingId}
                    />
                  </React.Fragment>
                ))}
              </div>
            </div>
          ) : (
            <div
              className={cn(showCollectionHeader && "border-t border-border")}
            >
              <Table overflow="clip" layout="fixed" density="dense">
                <TableHeader aria-hidden="true">
                  <TableRow className="collapse">
                    {selectionEnabled ? (
                      <TableHead className="w-10 text-center">
                        {t("seriesOverview.selectColumn")}
                      </TableHead>
                    ) : null}
                    <TableHead className="w-10 text-center" />
                    <TableHead className="w-12 text-center">
                      {t("episode.numberLabel")}
                    </TableHead>
                    <TableHead>{t("label.title")}</TableHead>
                    <TableHead className="w-32 text-center">
                      {t("episode.airDate")}
                    </TableHead>
                    <TableHead className="w-16 text-center">
                      {t("mediaInfo.size")}
                    </TableHead>
                    <TableHead className="w-32 text-center">
                      {t("episode.quality")}
                    </TableHead>
                    <TableActionsHead className="w-28">
                      {t("label.actions")}
                    </TableActionsHead>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  {episodes.map((episode) => (
                    <React.Fragment key={episode.id}>
                      {layoutHeadings.has(episode.id) ? (
                        <TableRow>
                          <TableCell
                            id={selectorId(
                              "series-overview-layout-season",
                              episode.id,
                            )}
                            colSpan={selectionEnabled ? 8 : 7}
                            className="bg-muted/40 text-xs font-semibold text-muted-foreground"
                          >
                            {layoutHeadings.get(episode.id)}
                          </TableCell>
                        </TableRow>
                      ) : null}
                      <EpisodeRow
                        autoSearching={
                          autoSearchLoadingByEpisode[episode.id] === true
                        }
                        collection={collection}
                        clearingReleaseBlocklistEntryId={
                          clearingReleaseBlocklistEntryId
                        }
                        episode={episode}
                        episodeFiles={
                          mediaFilesByEpisode[episode.id] ?? EMPTY_EPISODE_FILES
                        }
                        episodeIndexerProgress={
                          searchIndexerProgressByEpisode[episode.id] ??
                          EMPTY_INDEXER_PROGRESS
                        }
                        episodeResults={
                          searchResultsByEpisode[episode.id] ?? EMPTY_RELEASES
                        }
                        facet={facet}
                        hasSearchResults={Object.prototype.hasOwnProperty.call(
                          searchResultsByEpisode,
                          episode.id,
                        )}
                        initiallyOpen={episode.id === initiallyOpenEpisodeId}
                        isMobile={false}
                        onLoadEpisodeDetail={onLoadEpisodeDetail}
                        onAutoSearchEpisode={onAutoSearchEpisode}
                        onClearReleaseBlocklistEntry={
                          onClearReleaseBlocklistEntry
                        }
                        onDeleteFile={onDeleteFile}
                        onMakePrimaryFile={onMakePrimaryFile}
                        onAssignFileToEpisode={onAssignFileToEpisode}
                        onMoveFileToQualityProfile={onMoveFileToQualityProfile}
                        onOpenHistory={onOpenEpisodeHistory}
                        onQueueFromEpisodeSearch={onQueueFromEpisodeSearch}
                        onQueueAdditionalFromEpisodeSearch={
                          onQueueAdditionalFromEpisodeSearch
                        }
                        onRefreshSubtitles={onRefreshSubtitles}
                        onRunEpisodeSearch={onRunEpisodeSearch}
                        onSetEpisodeMonitored={onSetEpisodeMonitored}
                        onToggleSelected={onToggleEpisodeSelected}
                        registerItemMenu={registerItemMenu}
                        selected={selectedEpisodeIds?.has(episode.id) ?? false}
                        selectionPending={
                          pendingEpisodeIds?.has(episode.id) ?? false
                        }
                        downloadActive={
                          activeDownloadEpisodeIds?.has(episode.id) ?? false
                        }
                        queueItem={downloadQueueItemByEpisodeId?.[episode.id]}
                        releaseBlocklistEntries={releaseBlocklistEntries}
                        searchBlocked={
                          searchBlockedByEpisode[episode.id] === true
                        }
                        searchLoading={
                          searchLoadingByEpisode[episode.id] === true
                        }
                        subtitleDownloads={stableSubtitleDownloads}
                        libraryId={libraryId}
                        primaryMovieFileUpdatingId={primaryMovieFileUpdatingId}
                      />
                    </React.Fragment>
                  ))}
                </TableBody>
              </Table>
            </div>
          )}
        </>
      ) : null}
    </div>
  );
}

export const SeasonSection = React.memo(
  SeasonSectionImpl,
  sameSeasonSectionProps,
);
