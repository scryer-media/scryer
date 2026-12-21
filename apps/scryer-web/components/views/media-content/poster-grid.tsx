import * as React from "react";
import { useLocation } from "react-router";
import { useTranslate } from "@/lib/context/translate-context";
import type { OverviewTitleTarget, ViewId } from "@/components/root/types";
import {
  persistOverviewWindowScroll,
  useOverviewElementScrollRestoration,
} from "@/lib/hooks/use-overview-window-scroll-restoration";
import type { TitleRecord } from "@/lib/types";
import { selectPosterVariantUrl } from "@/lib/utils/poster-images";
import { TitleCard } from "@/components/title-card";
import { titleDownloadActivityCornerBadge } from "@/components/common/title-download-activity";
import {
  titleOverviewOpenButtonId,
  titleOverviewSelectId,
} from "@/lib/utils/dom-ids";
import { Checkbox } from "@/components/ui/checkbox";
import { cn } from "@/lib/utils";
import { useScrollOverflow } from "@/components/views/media-content/catalog-filters-panel";
import {
  TitleCollectionEmptyState,
  TitleCollectionLoadingState,
} from "./title-table-shared";

type PosterGridProps = {
  titles: TitleRecord[];
  catalogInitialLoadComplete?: boolean;
  catalogHasMoreTitles?: boolean;
  catalogLoadingMoreTitles?: boolean;
  onCatalogEndReached?: () => Promise<void> | void;
  onOpenOverview: (
    targetView: ViewId,
    overviewTarget: OverviewTitleTarget,
  ) => void;
  selectedTitleId?: string | null;
  contextPanelId?: string;
  onSelectTitle?: (title: TitleRecord) => void;
  onDelete: (title: TitleRecord) => void;
  onAutoQueue: (title: TitleRecord) => void;
  isDeletingById: Record<string, boolean>;
  overviewTargetView: ViewId;
  showScanLibraryAction?: boolean;
  showConfigureRootsAction?: boolean;
  configureRootsReason?: "missing" | "invalid";
  configureRootsHref?: string;
  onScanLibrary?: () => Promise<void> | void;
  scanLibraryLoading?: boolean;
  scanLibraryDisabled?: boolean;
  scanLibraryNotice?: string | null;
  scrollContainer?: boolean;
  /** Titles with live, pending download work — shown as a pulsing card badge. */
  activeDownloadTitleIds?: ReadonlySet<string>;
  /** Bulk selection shared with the table views; omitted = no selection. */
  selectedTitleIds?: ReadonlySet<string>;
  onToggleSelected?: (titleId: string) => void;
  /** While on, activating a card toggles its selection instead of opening it. */
  selectionMode?: boolean;
  bulkActionBusy?: boolean;
};

export const PosterGrid = React.memo(function PosterGrid({
  titles,
  catalogInitialLoadComplete = true,
  catalogHasMoreTitles = false,
  catalogLoadingMoreTitles = false,
  onCatalogEndReached,
  onOpenOverview,
  selectedTitleId,
  contextPanelId,
  onSelectTitle,
  overviewTargetView,
  showScanLibraryAction = false,
  showConfigureRootsAction = false,
  configureRootsReason = "missing",
  configureRootsHref,
  onScanLibrary,
  scanLibraryLoading = false,
  scanLibraryDisabled = false,
  scanLibraryNotice,
  scrollContainer = false,
  activeDownloadTitleIds,
  selectedTitleIds,
  onToggleSelected,
  selectionMode = false,
  bulkActionBusy = false,
}: PosterGridProps) {
  const t = useTranslate();
  const endSentinelRef = React.useRef<HTMLDivElement | null>(null);
  const gridRef = React.useRef<HTMLDivElement | null>(null);
  // On Glass the grid fades its tiles out at an edge with more past it.
  useScrollOverflow(gridRef, {
    enabled: scrollContainer === true,
    attributesOnly: true,
  });
  useOverviewElementScrollRestoration({
    enabled: scrollContainer && catalogInitialLoadComplete && titles.length > 0,
    ready: catalogInitialLoadComplete,
    storageKeySuffix: "poster-grid",
    scrollRef: gridRef,
    anchorAttribute: "data-catalog-title-id",
  });

  React.useEffect(() => {
    if (
      !catalogHasMoreTitles ||
      catalogLoadingMoreTitles ||
      !onCatalogEndReached
    ) {
      return;
    }

    const sentinel = endSentinelRef.current;
    if (!sentinel) {
      return;
    }

    const scrollRoot = sentinel.closest<HTMLElement>(
      "[data-catalog-scroll-root='true']",
    );
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((entry) => entry.isIntersecting)) {
          void onCatalogEndReached();
        }
      },
      { root: scrollRoot, rootMargin: "1200px 0px" },
    );
    observer.observe(sentinel);
    return () => observer.disconnect();
  }, [
    catalogHasMoreTitles,
    catalogLoadingMoreTitles,
    onCatalogEndReached,
    titles.length,
  ]);

  if (!catalogInitialLoadComplete) {
    return <TitleCollectionLoadingState />;
  }

  if (titles.length === 0) {
    return (
      <TitleCollectionEmptyState
        t={t}
        showScanAction={showScanLibraryAction}
        showConfigureRootsAction={showConfigureRootsAction}
        configureRootsReason={configureRootsReason}
        configureRootsHref={configureRootsHref}
        scanLoading={scanLibraryLoading}
        scanDisabled={scanLibraryDisabled}
        scanNotice={scanLibraryNotice}
        onScan={onScanLibrary}
      />
    );
  }

  return (
    <div
      ref={gridRef}
      data-catalog-poster-grid="true"
      data-catalog-scroll-root={scrollContainer ? "true" : undefined}
      className={
        scrollContainer
          ? "poster-grid-container min-h-0 sm:h-full sm:overflow-y-auto"
          : "poster-grid-container"
      }
    >
      <div className="poster-grid-responsive grid justify-start gap-3.5">
        {titles.map((title) => (
          <PosterCard
            key={title.id}
            title={title}
            onOpenOverview={onOpenOverview}
            selected={selectedTitleId === title.id}
            contextPanelId={contextPanelId}
            onSelectTitle={onSelectTitle}
            overviewTargetView={overviewTargetView}
            downloadActive={activeDownloadTitleIds?.has(title.id) ?? false}
            checked={selectedTitleIds?.has(title.id) ?? false}
            onToggleSelected={onToggleSelected}
            selectionMode={selectionMode}
            selectionDisabled={bulkActionBusy}
          />
        ))}
      </div>
      {catalogHasMoreTitles ? (
        <div ref={endSentinelRef} aria-hidden="true" className="h-12" />
      ) : null}
    </div>
  );
});

type PosterCardProps = {
  title: TitleRecord;
  onOpenOverview: (
    targetView: ViewId,
    overviewTarget: OverviewTitleTarget,
  ) => void;
  selected: boolean;
  contextPanelId?: string;
  onSelectTitle?: (title: TitleRecord) => void;
  overviewTargetView: ViewId;
  downloadActive: boolean;
  checked: boolean;
  onToggleSelected?: (titleId: string) => void;
  selectionMode: boolean;
  selectionDisabled: boolean;
};

const PosterCard = React.memo(function PosterCard({
  title,
  onOpenOverview,
  selected,
  contextPanelId,
  onSelectTitle,
  overviewTargetView,
  downloadActive,
  checked,
  onToggleSelected,
  selectionMode,
  selectionDisabled,
}: PosterCardProps) {
  const location = useLocation();
  const t = useTranslate();
  const posterUrl = selectPosterVariantUrl(title.posterUrl, "w250");
  const contextPanelControlsId =
    selected && onSelectTitle ? contextPanelId : undefined;
  const handleActivate = React.useCallback(() => {
    if (selectionMode && onToggleSelected) {
      onToggleSelected(title.id);
      return;
    }
    if (onSelectTitle) {
      persistOverviewWindowScroll(location.pathname);
      onSelectTitle(title);
      return;
    }
    persistOverviewWindowScroll(location.pathname);
    onOpenOverview(overviewTargetView, title);
  }, [
    location.pathname,
    onOpenOverview,
    onSelectTitle,
    onToggleSelected,
    overviewTargetView,
    selectionMode,
    title,
  ]);

  return (
    <div className="cv-auto-poster" data-catalog-title-id={title.id}>
      <TitleCard
        title={title.name}
        year={title.year ?? null}
        posterUrl={posterUrl}
        metadataFetchedAt={title.metadataFetchedAt}
        createdAt={title.createdAt}
        monitored={title.monitored}
        selected={selected}
        className={
          // Drawn inside the card: the wrapper's content-visibility clips any
          // outset ring.
          checked
            ? "outline-2 -outline-offset-2 outline-[var(--scry-accent-ring)]"
            : undefined
        }
        selectionControlShown={selectionMode || checked || selected}
        selectionControl={
          onToggleSelected ? (
            <Checkbox
              id={titleOverviewSelectId(title.id)}
              checked={checked}
              onCheckedChange={() => onToggleSelected(title.id)}
              aria-label={t("title.selectTitle", { name: title.name })}
              disabled={selectionDisabled}
              className={cn(
                "shadow-[0_6px_14px_rgba(0,0,0,0.28)] transition-opacity duration-200 no-hover:opacity-100 focus-visible:opacity-100 group-hover:opacity-100 group-focus-within:opacity-100",
                selectionMode || checked || selected
                  ? "opacity-100"
                  : "opacity-0",
              )}
            />
          ) : null
        }
        cornerBadge={
          downloadActive ? titleDownloadActivityCornerBadge(t) : null
        }
        revealTextOnHover
        emptyLabel={t("label.noArt")}
        onOpen={handleActivate}
        interactiveProps={{
          id: titleOverviewOpenButtonId(title.id),
          "aria-current": selected ? "true" : undefined,
          "aria-controls": contextPanelControlsId,
        }}
      />
    </div>
  );
});
