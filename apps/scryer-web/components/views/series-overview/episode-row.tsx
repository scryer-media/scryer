import * as React from "react";
import {
  CalendarDays,
  CircleX,
  Clock3,
  Eye,
  EyeOff,
  Search,
  TriangleAlert,
  Zap,
} from "lucide-react";
import { TextActionButton } from "@/components/ui/text-action-button";
import { Badge } from "@/components/ui/badge";
import { Checkbox } from "@/components/ui/checkbox";
import { ITEM_MENU_HOLD_CLASS } from "@/components/ui/item-menu";
import {
  TableActionsCell,
  TableCell,
  TableCodeCell,
  TableRow,
} from "@/components/ui/table";
import { EpisodeQueueIndicator } from "@/components/common/download-queue-overview";
import { TitleDownloadActivityPill } from "@/components/common/title-download-activity";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import type { InteractiveSearchIndexerProgress } from "@/lib/graphql/release-search";
import type { Release } from "@/lib/types";
import { cn } from "@/lib/utils";
import {
  selectorId,
  seriesOverviewEpisodeAutoSearchId,
  seriesOverviewEpisodeInteractiveSearchId,
  seriesOverviewEpisodeRowId,
  seriesOverviewEpisodeSelectId,
} from "@/lib/utils/dom-ids";
import { episodeRowAvailabilityPill } from "@/lib/utils/episode-media-availability";
import type {
  CollectionEpisode,
  EpisodeMediaFile,
  TitleCollection,
  TitleReleaseBlocklistEntry,
} from "@/components/containers/series-overview-container";
import type { EpisodePanelTab } from "./episode-panel-reducer";
import type { ExternalSubtitleRecord } from "@/lib/types/subtitles";
import type { DownloadQueueItem } from "@/lib/types/download-queue";
import {
  episodeDisplayNumber,
  episodeDisplayTitle,
  episodeSearchScope,
  formatDate,
  seasonHeading,
  formatFileSize,
  formatRuntimeFromSeconds,
} from "./helpers";
import {
  EpisodePanelContent,
  EpisodeSearchResults,
} from "./episode-panel-content";
import { InteractiveSearchDialog } from "@/components/common/interactive-search-dialog";
import {
  EpisodeTableActionButton,
  type TranslateFn,
} from "./season-section-utils";
import { LoadingMark } from "@/components/common/loading-mark";
import {
  episodeMenuContents,
  openMenuEntries,
  selectMenuEntry,
  seriesMenuItemKey,
  useRegisterSeriesItemMenu,
  type RegisterSeriesItemMenu,
} from "./series-item-menu";

function renderEpisodeTypeBadges(episode: CollectionEpisode, t: TranslateFn) {
  return (
    <>
      {episode.episodeType === "OVA" ? (
        <Badge tone="info" className="px-1.5 text-[10px]">
          {t("episode.ova")}
        </Badge>
      ) : episode.episodeType === "ONA" ? (
        <Badge tone="positive" className="px-1.5 text-[10px]">
          {t("episode.ona")}
        </Badge>
      ) : episode.episodeType === "ALTERNATE" ? (
        <Badge tone="info" className="px-1.5 text-[10px]">
          {t("episode.alternate")}
        </Badge>
      ) : null}
      {episode.isFiller ? (
        <Badge tone="warning" className="px-1.5 text-[10px]">
          {t("episode.filler")}
        </Badge>
      ) : null}
      {episode.isRecap ? (
        <Badge tone="warning" className="px-1.5 text-[10px]">
          {t("episode.recap")}
        </Badge>
      ) : null}
    </>
  );
}

function renderEpisodeQualityBadge(episode: CollectionEpisode, t: TranslateFn) {
  const pill = episodeRowAvailabilityPill(episode.mediaAvailability, t);
  const Icon = pill.tone === "negative" ? CircleX : TriangleAlert;
  return (
    <Badge
      id={selectorId("series-overview-episode-availability", episode.id)}
      tone={pill.tone}
      className={cn(
        "rounded-full px-2.5 [&>svg]:size-3.5",
        pill.muted && "opacity-75",
      )}
    >
      {pill.muted ? null : <Icon aria-hidden="true" />}
      {pill.label}
    </Badge>
  );
}

function renderEpisodeQualityCell(
  episode: CollectionEpisode,
  queueItem: DownloadQueueItem | undefined,
  t: TranslateFn,
) {
  return (
    <div className="flex flex-col items-center gap-1">
      {renderEpisodeQualityBadge(episode, t)}
      {queueItem ? <EpisodeQueueIndicator item={queueItem} /> : null}
    </div>
  );
}

export type EpisodeRowProps = {
  autoSearching: boolean;
  collection: TitleCollection;
  clearingReleaseBlocklistEntryId?: string | null;
  downloadActive: boolean;
  episode: CollectionEpisode;
  episodeFiles: EpisodeMediaFile[];
  episodeIndexerProgress: InteractiveSearchIndexerProgress[];
  episodeResults: Release[];
  facet: string;
  hasSearchResults: boolean;
  initiallyOpen: boolean;
  isMobile: boolean;
  onLoadEpisodeDetail?: (episodeId: string) => Promise<void> | void;
  onAutoSearchEpisode?: (episode: CollectionEpisode) => void;
  onClearReleaseBlocklistEntry?: (entryId: string) => Promise<void> | void;
  onDeleteFile?: (fileId: string) => void;
  onMakePrimaryFile?: (
    fileId: string,
    episodeId?: string,
  ) => Promise<void> | void;
  onAssignFileToEpisode?: (fileId: string) => void;
  onMoveFileToQualityProfile?: (fileId: string) => void;
  onOpenHistory?: (episode: CollectionEpisode) => void;
  onQueueFromEpisodeSearch?: (
    episode: CollectionEpisode,
    release: Release,
  ) => Promise<void> | void;
  onQueueAdditionalFromEpisodeSearch?: (
    episode: CollectionEpisode,
    release: Release,
  ) => Promise<void> | void;
  onRefreshSubtitles?: () => Promise<void> | void;
  onRunEpisodeSearch?: (episode: CollectionEpisode) => void;
  onSetEpisodeMonitored?: (
    episodeId: string,
    monitored: boolean,
  ) => Promise<void>;
  /** Present only when the viewer can manage the title; enables the delete-selection checkbox. */
  onToggleSelected?: (episodeId: string) => void;
  selected?: boolean;
  /** True while a deletion job is working through this episode's media files. */
  selectionPending?: boolean;
  /** Hands this row's menu to the screen, whose gesture opens it. */
  registerItemMenu?: RegisterSeriesItemMenu;
  queueItem?: DownloadQueueItem;
  releaseBlocklistEntries: TitleReleaseBlocklistEntry[];
  searchBlocked: boolean;
  searchLoading: boolean;
  subtitleDownloads: ExternalSubtitleRecord[];
  /** Library the episode's media files belong to; gates subtitle controls. */
  libraryId: string | null;
  primaryMovieFileUpdatingId?: string | null;
};

export const EpisodeRow = React.memo(function EpisodeRow({
  autoSearching,
  collection,
  clearingReleaseBlocklistEntryId,
  downloadActive,
  episode,
  episodeFiles,
  episodeIndexerProgress,
  episodeResults,
  facet,
  hasSearchResults,
  initiallyOpen,
  isMobile,
  onLoadEpisodeDetail,
  onAutoSearchEpisode: onAutoSearchNumberedEpisode,
  onClearReleaseBlocklistEntry,
  onDeleteFile,
  onMakePrimaryFile,
  onAssignFileToEpisode,
  onMoveFileToQualityProfile,
  onOpenHistory,
  onQueueFromEpisodeSearch,
  onQueueAdditionalFromEpisodeSearch,
  onRefreshSubtitles,
  onRunEpisodeSearch: onRunNumberedEpisodeSearch,
  onSetEpisodeMonitored,
  onToggleSelected,
  selected = false,
  selectionPending = false,
  registerItemMenu,
  queueItem,
  releaseBlocklistEntries,
  searchBlocked,
  searchLoading,
  subtitleDownloads,
  libraryId,
  primaryMovieFileUpdatingId = null,
}: EpisodeRowProps) {
  const t = useTranslate();
  const searchable =
    episodeSearchScope(episode, collection.collectionIndex) !== null;
  const onAutoSearchEpisode = searchable
    ? onAutoSearchNumberedEpisode
    : undefined;
  const onRunEpisodeSearch = searchable
    ? onRunNumberedEpisodeSearch
    : undefined;
  const displayNumber = episodeDisplayNumber(episode);
  const officialNumberTooltip = displayNumber.official
    ? t("seriesOverview.officialEpisodeNumber", {
        number: displayNumber.official,
      })
    : undefined;
  const [isPanelOpen, setIsPanelOpen] = React.useState(initiallyOpen);
  const [activeTab, setActiveTab] = React.useState<EpisodePanelTab>("details");
  const [episodeToggling, setEpisodeToggling] = React.useState(false);
  const [searchOpen, setSearchOpen] = React.useState(false);
  const initializedDeepLinkEpisodeIdRef = React.useRef<string | null>(null);

  React.useEffect(() => {
    if (!initiallyOpen) {
      initializedDeepLinkEpisodeIdRef.current = null;
      return;
    }

    if (initializedDeepLinkEpisodeIdRef.current === episode.id) {
      return;
    }

    initializedDeepLinkEpisodeIdRef.current = episode.id;
    setIsPanelOpen(true);
    setActiveTab("details");
    void onLoadEpisodeDetail?.(episode.id);
  }, [episode.id, initiallyOpen, onLoadEpisodeDetail]);

  const dateTimeFormat = useUiDateTimeFormat();
  const formattedAirDate = React.useMemo(
    () => formatDate(episode.airDate, dateTimeFormat),
    [dateTimeFormat, episode.airDate],
  );
  const episodeRuntime = React.useMemo(
    () => formatRuntimeFromSeconds(episode.durationSeconds),
    [episode.durationSeconds],
  );
  const episodeSizeLabel = React.useMemo(
    () =>
      typeof episode.sizeBytes === "number" && episode.sizeBytes >= 0
        ? formatFileSize(episode.sizeBytes)
        : null,
    [episode.sizeBytes],
  );

  const openPanelTab = React.useCallback(
    (tab: EpisodePanelTab) => {
      setActiveTab(tab);
      setIsPanelOpen(true);
      void onLoadEpisodeDetail?.(episode.id);
    },
    [episode.id, onLoadEpisodeDetail],
  );

  const handleToggleEpisodeDetails = React.useCallback(() => {
    if (isPanelOpen && activeTab === "details") {
      setIsPanelOpen(false);
      return;
    }

    openPanelTab("details");
  }, [activeTab, isPanelOpen, openPanelTab]);

  const handleOpenEpisodeSearch = React.useCallback(() => {
    if (!onRunEpisodeSearch || !onQueueFromEpisodeSearch) {
      return;
    }
    setSearchOpen(true);
    if (searchBlocked || !hasSearchResults) {
      onRunEpisodeSearch(episode);
    }
  }, [
    episode,
    hasSearchResults,
    onQueueFromEpisodeSearch,
    onRunEpisodeSearch,
    searchBlocked,
  ]);

  const handleEpisodeTabChange = React.useCallback(
    (tab: EpisodePanelTab | "history") => {
      if (tab === "history") {
        if (!onOpenHistory) {
          return;
        }
        setIsPanelOpen(true);
        onOpenHistory(episode);
        return;
      }

      openPanelTab(tab);
    },
    [episode, onOpenHistory, openPanelTab],
  );

  const handleAutoSearchClick = React.useCallback(() => {
    onAutoSearchEpisode?.(episode);
  }, [episode, onAutoSearchEpisode]);

  const handleToggleEpisodeMonitored = React.useCallback(() => {
    if (!onSetEpisodeMonitored) {
      return;
    }

    setEpisodeToggling(true);
    onSetEpisodeMonitored(episode.id, !episode.monitored).finally(() =>
      setEpisodeToggling(false),
    );
  }, [episode.id, episode.monitored, onSetEpisodeMonitored]);

  const canInteractiveSearch = Boolean(
    onRunEpisodeSearch && onQueueFromEpisodeSearch,
  );
  const menuItemKey = seriesMenuItemKey("episode", episode.id);
  useRegisterSeriesItemMenu(registerItemMenu, menuItemKey, {
    name: episodeDisplayTitle(episode, t),
    // The table's title cell takes no focus; the card's is a button.
    openerId: selectorId(
      isMobile
        ? "series-overview-episode-details-toggle"
        : "series-overview-episode-monitor",
      episode.id,
    ),
    contents: (selection) =>
      episodeMenuContents({
        t,
        name: episodeDisplayTitle(episode, t),
        selected,
        selection,
        open: openMenuEntries(
          t,
          isPanelOpen && activeTab === "details",
          handleToggleEpisodeDetails,
        ),
        actions: [
          {
            kind: "action",
            id: "monitor",
            label: t("title.episodeMonitored"),
            icon: episode.monitored ? Eye : EyeOff,
            disabled: !onSetEpisodeMonitored || episodeToggling,
            onSelect: handleToggleEpisodeMonitored,
          },
          ...(onAutoSearchEpisode
            ? [
                {
                  kind: "action",
                  id: "auto-search",
                  label: t("label.search"),
                  icon: Zap,
                  disabled: autoSearching,
                  onSelect: handleAutoSearchClick,
                } as const,
              ]
            : []),
          ...(canInteractiveSearch
            ? [
                {
                  kind: "action",
                  id: "interactive-search",
                  label: t("label.interactiveSearch"),
                  icon: Search,
                  onSelect: handleOpenEpisodeSearch,
                } as const,
              ]
            : []),
        ],
        select: onToggleSelected
          ? [
              selectMenuEntry(t, selected, selectionPending, () =>
                onToggleSelected(episode.id),
              ),
            ]
          : [],
      }),
  });

  const panelContent = isPanelOpen ? (
    <EpisodePanelContent
      activeTab={activeTab}
      canClearBlocklistEntries={Boolean(onClearReleaseBlocklistEntry)}
      collection={collection}
      clearingReleaseBlocklistEntryId={clearingReleaseBlocklistEntryId}
      episode={episode}
      episodeFiles={episodeFiles}
      facet={facet}
      onClearReleaseBlocklistEntry={onClearReleaseBlocklistEntry}
      onDeleteFile={onDeleteFile}
      onMakePrimaryFile={onMakePrimaryFile}
      onAssignFileToEpisode={onAssignFileToEpisode}
      onMoveFileToQualityProfile={onMoveFileToQualityProfile}
      onRefreshSubtitles={onRefreshSubtitles}
      onTabChange={handleEpisodeTabChange}
      showHistoryTab={Boolean(onOpenHistory)}
      releaseBlocklistEntries={releaseBlocklistEntries}
      subtitleDownloads={subtitleDownloads}
      libraryId={libraryId}
      primaryMovieFileUpdatingId={primaryMovieFileUpdatingId}
    />
  ) : null;

  const searchDialog = searchOpen ? (
    <InteractiveSearchDialog
      id={selectorId("series-overview-episode-search-dialog", episode.id)}
      open={searchOpen}
      onOpenChange={setSearchOpen}
      title={episodeDisplayTitle(episode, t)}
      description={[
        seasonHeading(collection, t),
        episode.episodeNumber ?? episode.episodeLabel,
        t("label.interactiveSearch"),
      ]
        .filter(Boolean)
        .join(" · ")}
    >
      <EpisodeSearchResults
        collection={collection}
        episode={episode}
        episodeIndexerProgress={episodeIndexerProgress}
        episodeLoading={searchLoading}
        episodeResults={episodeResults}
        facet={facet}
        hasSearchResults={hasSearchResults}
        onQueueFromEpisodeSearch={onQueueFromEpisodeSearch}
        onQueueAdditionalFromEpisodeSearch={onQueueAdditionalFromEpisodeSearch}
        onRunEpisodeSearch={onRunEpisodeSearch}
        searchBlocked={searchBlocked}
      />
    </InteractiveSearchDialog>
  ) : null;

  const episodeTypeBadges = renderEpisodeTypeBadges(episode, t);
  const qualityCell = renderEpisodeQualityCell(episode, queueItem, t);
  // Dims a row's parts rather than the whole row, so the availability pill looks
  // the same on an unmonitored episode.
  const cardDimClass =
    !episode.monitored && "opacity-[var(--scry-unmonitored-opacity,0.6)]";
  const tableDimClass =
    !episode.monitored && "opacity-[var(--scry-unmonitored-opacity,0.5)]";

  const episodeSelectLabel = t("seriesOverview.selectEpisodeForDelete", {
    name: episodeDisplayTitle(episode, t),
  });
  const selectionCheckbox = onToggleSelected ? (
    <Checkbox
      id={seriesOverviewEpisodeSelectId(episode.id)}
      size="table"
      checked={selected}
      disabled={selectionPending}
      aria-label={episodeSelectLabel}
      onClick={(event) => event.stopPropagation()}
      onCheckedChange={() => onToggleSelected(episode.id)}
    />
  ) : null;

  if (isMobile) {
    return (
      <div
        id={seriesOverviewEpisodeRowId(
          facet,
          episode.seasonNumber,
          episode.episodeNumber,
          episode.absoluteNumber,
        )}
        data-episode-id={episode.id}
        className="@container rounded-lg border border-border bg-card/50 p-3 max-sm:p-2.5"
      >
        <div
          data-series-menu-item={registerItemMenu ? menuItemKey : undefined}
          className={cn(
            "flex items-start gap-3",
            registerItemMenu && ITEM_MENU_HOLD_CLASS,
          )}
        >
          {selectionCheckbox ? (
            <div className={cn("mt-1 shrink-0", cardDimClass)}>
              {selectionCheckbox}
            </div>
          ) : null}
          <button
            id={selectorId("series-overview-episode-monitor", episode.id)}
            type="button"
            disabled={!onSetEpisodeMonitored || episodeToggling}
            aria-label={t("title.episodeMonitored")}
            className={cn(
              "touch-target mt-0.5 inline-flex size-6 shrink-0 items-center justify-center rounded transition-colors",
              cardDimClass,
              episodeToggling && "opacity-50",
              episode.monitored
                ? "text-[var(--scry-success-text-soft)]"
                : "text-muted-foreground/60",
            )}
            onClick={handleToggleEpisodeMonitored}
          >
            {episode.monitored ? (
              <Eye className="size-5" />
            ) : (
              <EyeOff className="size-5" />
            )}
          </button>
          <div className="grid min-w-0 flex-1 grid-cols-[minmax(0,1fr)_auto] gap-x-3 @md:grid-rows-[auto_auto_1fr] @lg:grid-cols-[minmax(0,1fr)_auto_auto] @lg:grid-rows-none @lg:gap-x-4">
            <button
              id={selectorId(
                "series-overview-episode-details-toggle",
                episode.id,
              )}
              type="button"
              className={cn("min-w-0 text-left", cardDimClass)}
              onClick={handleToggleEpisodeDetails}
            >
              <div className="flex flex-wrap items-center gap-2 text-xs text-muted-foreground">
                <span
                  className="rounded bg-accent px-2 py-0.5 font-[family-name:var(--font-code)] text-card-foreground"
                  title={officialNumberTooltip}
                >
                  {displayNumber.shown}
                </span>
                {episode.absoluteNumber && facet === "anime" ? (
                  <span>#{episode.absoluteNumber}</span>
                ) : null}
              </div>
              <p className="mt-1 text-sm font-medium text-card-foreground">
                {episodeDisplayTitle(episode, t)}
              </p>
            </button>
            <div className="flex shrink-0 items-start gap-1 @md:justify-end @lg:col-start-2 @lg:row-span-3 @lg:row-start-1 @lg:items-center @lg:justify-start">
              {qualityCell}
            </div>
            <div
              className={cn(
                "col-span-2 mt-2 flex flex-wrap gap-2 max-sm:empty:hidden @md:col-span-1",
                cardDimClass,
              )}
            >
              {episodeTypeBadges}
            </div>
            <div
              className={cn(
                "col-span-2 mt-2 flex flex-wrap items-center gap-3 text-xs text-muted-foreground @md:col-span-1 @md:self-start @lg:self-auto",
                cardDimClass,
              )}
            >
              <span className="inline-flex items-center gap-1">
                <CalendarDays className="h-3.5 w-3.5" />
                {formattedAirDate}
              </span>
              {episodeRuntime ? (
                <span className="inline-flex items-center gap-1">
                  <Clock3 className="h-3 w-3" />
                  {episodeRuntime}
                </span>
              ) : null}
              {episodeSizeLabel ? <span>{episodeSizeLabel}</span> : null}
            </div>
            <div
              className={cn(
                "col-span-2 mt-3 flex flex-col gap-2 empty:hidden max-sm:mt-2 max-sm:@max-md:flex-row max-sm:@max-md:flex-wrap @md:col-span-1 @md:col-start-2 @md:row-span-2 @md:row-start-2 @md:mt-2 @md:w-44 @lg:col-start-3 @lg:row-span-3 @lg:row-start-1 @lg:mt-0 @lg:w-48 @lg:self-center",
                cardDimClass,
              )}
            >
              {onAutoSearchEpisode ? (
                <TextActionButton
                  id={seriesOverviewEpisodeAutoSearchId(
                    facet,
                    episode.seasonNumber,
                    episode.episodeNumber,
                    episode.absoluteNumber,
                  )}
                  type="button"
                  size="sm"
                  tone="auto"
                  className="w-full max-sm:@max-md:w-auto max-sm:@max-md:flex-auto max-sm:@max-md:gap-1.5 max-sm:@max-md:px-2"
                  onClick={handleAutoSearchClick}
                  disabled={autoSearching}
                  leadingIcon={
                    autoSearching ? (
                      <LoadingMark className="h-4 w-4" />
                    ) : (
                      <Zap className="h-4 w-4" />
                    )
                  }
                >
                  <span>{t("label.search")}</span>
                </TextActionButton>
              ) : null}
              {canInteractiveSearch ? (
                <TextActionButton
                  id={seriesOverviewEpisodeInteractiveSearchId(
                    facet,
                    episode.seasonNumber,
                    episode.episodeNumber,
                    episode.absoluteNumber,
                  )}
                  type="button"
                  aria-label={t("label.interactiveSearch")}
                  size="sm"
                  tone="search"
                  className="w-full max-sm:@max-md:w-auto max-sm:@max-md:flex-auto max-sm:@max-md:gap-1.5 max-sm:@max-md:px-2"
                  onClick={handleOpenEpisodeSearch}
                  leadingIcon={<Search className="h-4 w-4" />}
                >
                  <span className="hidden max-sm:@max-md:inline">
                    {t("label.interactive")}
                  </span>
                  <span className="max-sm:@max-md:hidden">
                    {t("label.interactiveSearch")}
                  </span>
                </TextActionButton>
              ) : null}
            </div>
          </div>
        </div>
        {isPanelOpen ? (
          <div
            id={selectorId("series-overview-episode-panel", episode.id)}
            className={cn("mt-3 border-t border-border pt-3", cardDimClass)}
          >
            {panelContent}
          </div>
        ) : null}
        {searchDialog}
      </div>
    );
  }

  return (
    <React.Fragment>
      <TableRow
        id={seriesOverviewEpisodeRowId(
          facet,
          episode.seasonNumber,
          episode.episodeNumber,
          episode.absoluteNumber,
        )}
        data-episode-id={episode.id}
        data-ui="episode-row"
        data-series-menu-item={registerItemMenu ? menuItemKey : undefined}
        className={cn(
          "cv-auto-row-sm",
          registerItemMenu && ITEM_MENU_HOLD_CLASS,
        )}
      >
        {selectionCheckbox ? (
          <TableCell
            className={cn("px-2 text-center align-middle", tableDimClass)}
          >
            <div className="flex items-center justify-center">
              {selectionCheckbox}
            </div>
          </TableCell>
        ) : null}
        <TableCell
          className={cn("px-2 text-center align-middle", tableDimClass)}
        >
          <div className="flex items-center justify-center">
            <button
              id={selectorId("series-overview-episode-monitor", episode.id)}
              type="button"
              disabled={episodeToggling}
              aria-label={t("title.episodeMonitored")}
              className={cn(
                "touch-target inline-flex size-6 translate-x-2 items-center justify-center rounded transition-colors",
                episodeToggling && "opacity-50",
                episode.monitored
                  ? "text-[var(--scry-success-text-soft)]"
                  : "text-muted-foreground/60",
              )}
              onClick={handleToggleEpisodeMonitored}
            >
              {episode.monitored ? (
                <Eye className="size-5" />
              ) : (
                <EyeOff className="size-5" />
              )}
            </button>
          </div>
        </TableCell>
        <TableCodeCell
          className={cn(
            "text-center align-middle text-sm text-card-foreground",
            tableDimClass,
          )}
        >
          <div className="flex flex-col items-center gap-0.5">
            <span title={officialNumberTooltip}>{displayNumber.shown}</span>
            {episode.absoluteNumber && facet === "anime" ? (
              <span className="text-[10px] text-muted-foreground">
                #{episode.absoluteNumber}
              </span>
            ) : null}
          </div>
        </TableCodeCell>
        <TableCell
          id={selectorId("series-overview-episode-details-toggle", episode.id)}
          className={cn(
            "cursor-pointer align-middle text-sm text-card-foreground hover:text-foreground",
            tableDimClass,
          )}
          onClick={handleToggleEpisodeDetails}
        >
          <div className="flex min-w-0 items-center gap-1.5">
            <span className="min-w-0 break-words">
              {episodeDisplayTitle(episode, t)}
            </span>
            {downloadActive ? <TitleDownloadActivityPill /> : null}
            {episodeTypeBadges}
          </div>
          {episodeRuntime ? (
            <span className="inline-flex items-center gap-1 text-[10px] text-muted-foreground">
              <Clock3 className="h-3 w-3" />
              {episodeRuntime}
            </span>
          ) : null}
        </TableCell>
        <TableCell
          className={cn("text-center text-muted-foreground", tableDimClass)}
        >
          <span className="inline-flex items-center justify-center gap-1">
            <CalendarDays className="h-3.5 w-3.5" />
            {formattedAirDate}
          </span>
        </TableCell>
        <TableCell
          id={selectorId("series-overview-episode-size", episode.id)}
          className={cn(
            "whitespace-nowrap text-center text-xs tabular-nums text-muted-foreground",
            tableDimClass,
          )}
        >
          {episodeSizeLabel ?? null}
        </TableCell>
        <TableCell className="text-center">
          <div className="inline-flex items-center justify-center gap-1">
            {qualityCell}
          </div>
        </TableCell>
        <TableActionsCell className={cn("w-28", tableDimClass)}>
          <div className="inline-flex items-center justify-center gap-2">
            {onAutoSearchEpisode ? (
              <EpisodeTableActionButton
                id={seriesOverviewEpisodeAutoSearchId(
                  facet,
                  episode.seasonNumber,
                  episode.episodeNumber,
                  episode.absoluteNumber,
                )}
                tone="auto"
                onClick={handleAutoSearchClick}
                disabled={autoSearching}
                label={t("label.search")}
                tooltip={t("help.autoSearchTooltip")}
                showTitleAttribute={false}
              >
                {autoSearching ? (
                  <LoadingMark className="h-4 w-4" />
                ) : (
                  <Zap className="h-4 w-4" />
                )}
              </EpisodeTableActionButton>
            ) : null}
            {canInteractiveSearch ? (
              <EpisodeTableActionButton
                id={seriesOverviewEpisodeInteractiveSearchId(
                  facet,
                  episode.seasonNumber,
                  episode.episodeNumber,
                  episode.absoluteNumber,
                )}
                tone="search"
                onClick={handleOpenEpisodeSearch}
                label={t("label.search")}
                tooltip={t("help.interactiveSearchTooltip")}
                showTitleAttribute={false}
              >
                <Search className="h-4 w-4" />
              </EpisodeTableActionButton>
            ) : null}
          </div>
        </TableActionsCell>
      </TableRow>
      {isPanelOpen ? (
        <TableRow
          id={selectorId("series-overview-episode-panel", episode.id)}
          data-ui="episode-panel-row"
        >
          <TableCell
            colSpan={selectionCheckbox ? 8 : 7}
            className="border-t border-border bg-background/40 p-0"
          >
            <div className="px-4 py-3">{panelContent}</div>
          </TableCell>
        </TableRow>
      ) : null}
      {searchDialog}
    </React.Fragment>
  );
});
