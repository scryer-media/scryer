import * as React from "react";
import { useTranslate } from "@/lib/context/translate-context";
import type { OverviewTitleTarget, ViewId } from "@/components/root/types";
import {
  persistOverviewElementRow,
  useOverviewElementScrollRestoration,
} from "@/lib/hooks/use-overview-window-scroll-restoration";
import type { TitleRecord } from "@/lib/types";
import { selectPosterVariantUrl } from "@/lib/utils/poster-images";
import { TitleCard } from "@/components/title-card";
import { titleDownloadActivityCornerBadge } from "@/components/common/title-download-activity";
import {
  selectorId,
  titleOverviewOpenButtonId,
  titleOverviewSelectId,
} from "@/lib/utils/dom-ids";
import { Checkbox } from "@/components/ui/checkbox";
import {
  ITEM_MENU_HOLD_CLASS,
  ItemMenuButton,
  useItemMenuGesture,
  type ItemMenuRequest,
} from "@/components/ui/item-menu";
import { cn } from "@/lib/utils";
import { useScrollOverflow } from "@/components/views/media-content/catalog-filters-panel";
import {
  TitleCollectionEmptyState,
  TitleCollectionLoadingState,
} from "./title-table-shared";
import { titleMenuContents, type TitleMenuSelection } from "./title-item-menu";

/** The menu is a card's; the gaps between cards keep the browser's. */
const GRID_MENU_ITEMS = { items: "[data-catalog-title-id]" };

const TITLE_ID_ATTRIBUTE = "data-catalog-title-id";
/** The grid's own position, and the one it has beside an open title. */
const GRID_POSITION = "poster-grid";
const BESIDE_TITLE_POSITION = "poster-grid-beside-title";

const NO_MENU_SELECTION: TitleMenuSelection = {
  selecting: false,
  count: 0,
  entries: [],
};

type TitleMenuContents = ReturnType<typeof titleMenuContents>;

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
  saveCatalogPageScroll: () => void;
  onDelete: (title: TitleRecord) => void;
  onAutoQueue: (title: TitleRecord) => void;
  onOpenInteractiveSearch: (title: TitleRecord) => void;
  isDeletingById: Record<string, boolean>;
  onToggleMonitored?: (title: TitleRecord, monitored: boolean) => void;
  isTogglingMonitoredById?: Record<string, boolean>;
  overviewTargetView: ViewId;
  showScanLibraryAction?: boolean;
  showConfigureRootsAction?: boolean;
  configureRootsReason?: "missing" | "invalid";
  configureRootsHref?: string;
  onScanLibrary?: () => Promise<void> | void;
  scanLibraryLoading?: boolean;
  scanLibraryDisabled?: boolean;
  scanLibraryNotice?: string | null;
  /** The grid shares the page with an open title, in a narrower column. */
  besideTitle?: boolean;
  /** Titles with live, pending download work — shown as a pulsing card badge. */
  activeDownloadTitleIds?: ReadonlySet<string>;
  /** Bulk selection shared with the table views; omitted = no selection. */
  selectedTitleIds?: ReadonlySet<string>;
  onToggleSelected?: (titleId: string) => void;
  /** While on, activating a card toggles its selection instead of opening it. */
  selectionMode?: boolean;
  bulkActionBusy?: boolean;
  /** Opens the screen's one item menu; omitted = cards have no menu. */
  onOpenItemMenu?: (request: ItemMenuRequest) => void;
  menuSelection?: TitleMenuSelection;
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
  saveCatalogPageScroll,
  onDelete,
  onAutoQueue,
  onOpenInteractiveSearch,
  isDeletingById,
  onToggleMonitored,
  isTogglingMonitoredById,
  overviewTargetView,
  showScanLibraryAction = false,
  showConfigureRootsAction = false,
  configureRootsReason = "missing",
  configureRootsHref,
  onScanLibrary,
  scanLibraryLoading = false,
  scanLibraryDisabled = false,
  scanLibraryNotice,
  besideTitle = false,
  activeDownloadTitleIds,
  selectedTitleIds,
  onToggleSelected,
  selectionMode = false,
  bulkActionBusy = false,
  onOpenItemMenu,
  menuSelection = NO_MENU_SELECTION,
}: PosterGridProps) {
  const t = useTranslate();
  const endSentinelRef = React.useRef<HTMLDivElement | null>(null);
  const gridRef = React.useRef<HTMLDivElement | null>(null);
  // On Glass the grid fades its tiles out at an edge with more past it.
  useScrollOverflow(gridRef, { attributesOnly: true });
  const gridShown = catalogInitialLoadComplete && titles.length > 0;
  useOverviewElementScrollRestoration({
    enabled: !besideTitle && gridShown,
    ready: catalogInitialLoadComplete,
    storageKeySuffix: GRID_POSITION,
    scrollRef: gridRef,
    anchorAttribute: TITLE_ID_ATTRIBUTE,
  });
  // The column beside a title holds fewer cards to a row, so every card moves
  // when a title opens. The grid then scrolls to the card that opened it. The
  // path names the open title, so this position is filed under the view.
  useOverviewElementScrollRestoration({
    enabled: besideTitle && gridShown,
    ready: catalogInitialLoadComplete,
    storageKeySuffix: BESIDE_TITLE_POSITION,
    positionKey: overviewTargetView,
    scrollRef: gridRef,
    anchorAttribute: TITLE_ID_ATTRIBUTE,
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

  const openTitle = React.useCallback(
    (title: TitleRecord) => {
      saveCatalogPageScroll();
      persistOverviewElementRow(
        overviewTargetView,
        BESIDE_TITLE_POSITION,
        gridRef.current,
        TITLE_ID_ATTRIBUTE,
        title.id,
      );
      if (onSelectTitle) {
        onSelectTitle(title);
        return;
      }
      onOpenOverview(overviewTargetView, title);
    },
    [onOpenOverview, onSelectTitle, overviewTargetView, saveCatalogPageScroll],
  );

  const menuContentsFor = (title: TitleRecord): TitleMenuContents =>
    titleMenuContents({
      t,
      title,
      selected: selectedTitleIds?.has(title.id) ?? false,
      selection: menuSelection,
      actions: {
        onOpen: () => openTitle(title),
        onAutoSearch: () => onAutoQueue(title),
        onInteractiveSearch: () => onOpenInteractiveSearch(title),
        onToggleMonitored: onToggleMonitored
          ? () => onToggleMonitored(title, !title.monitored)
          : undefined,
        monitorBusy: isTogglingMonitoredById?.[title.id] === true,
        onToggleSelected: onToggleSelected
          ? () => onToggleSelected(title.id)
          : undefined,
        onDelete: () => onDelete(title),
        deleteBusy: isDeletingById[title.id] === true,
        busy: bulkActionBusy,
      },
    });
  // Cards read their menu when it is asked for, through a callback that never
  // changes, so a new selection does not re-render every card.
  const latestMenuContentsFor = React.useRef(menuContentsFor);
  React.useEffect(() => {
    latestMenuContentsFor.current = menuContentsFor;
  });
  const readMenuContents = React.useCallback(
    (title: TitleRecord) => latestMenuContentsFor.current(title),
    [],
  );

  const titlesById = React.useMemo(
    () => new Map(titles.map((title) => [title.id, title])),
    [titles],
  );
  const menuGesture = useItemMenuGesture((ask) => {
    if (!onOpenItemMenu) return;
    const titleId = ask.target
      .closest("[data-catalog-title-id]")
      ?.getAttribute("data-catalog-title-id");
    const title = titleId ? titlesById.get(titleId) : undefined;
    if (!title) return;
    onOpenItemMenu({
      ...menuContentsFor(title),
      label: t("title.menuActionsFor", { name: title.name }),
      anchor: ask.anchor,
      byKeyboard: ask.byKeyboard,
      opener: document.getElementById(titleOverviewOpenButtonId(title.id)),
    });
  }, GRID_MENU_ITEMS);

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
      {...menuGesture}
      ref={gridRef}
      data-catalog-poster-grid="true"
      data-catalog-scroll-root="true"
      className={cn(
        "poster-grid-container min-h-0",
        besideTitle
          ? "h-full overflow-y-auto pr-1"
          : "sm:h-full sm:overflow-y-auto",
      )}
    >
      <div className="poster-grid-responsive grid justify-start gap-3.5">
        {titles.map((title) => (
          <PosterCard
            key={title.id}
            title={title}
            onOpenTitle={openTitle}
            selected={selectedTitleId === title.id}
            contextPanelId={onSelectTitle ? contextPanelId : undefined}
            downloadActive={activeDownloadTitleIds?.has(title.id) ?? false}
            checked={selectedTitleIds?.has(title.id) ?? false}
            onToggleSelected={onToggleSelected}
            selectionMode={selectionMode}
            selectionDisabled={bulkActionBusy}
            onOpenItemMenu={onOpenItemMenu}
            readMenuContents={readMenuContents}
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
  onOpenTitle: (title: TitleRecord) => void;
  selected: boolean;
  contextPanelId?: string;
  downloadActive: boolean;
  checked: boolean;
  onToggleSelected?: (titleId: string) => void;
  selectionMode: boolean;
  selectionDisabled: boolean;
  onOpenItemMenu?: (request: ItemMenuRequest) => void;
  readMenuContents: (title: TitleRecord) => TitleMenuContents;
};

const PosterCard = React.memo(function PosterCard({
  title,
  onOpenTitle,
  selected,
  contextPanelId,
  downloadActive,
  checked,
  onToggleSelected,
  selectionMode,
  selectionDisabled,
  onOpenItemMenu,
  readMenuContents,
}: PosterCardProps) {
  const t = useTranslate();
  const posterUrl = selectPosterVariantUrl(title.posterUrl, "w250");
  const contextPanelControlsId = selected ? contextPanelId : undefined;
  const handleActivate = React.useCallback(() => {
    if (selectionMode && onToggleSelected) {
      onToggleSelected(title.id);
      return;
    }
    onOpenTitle(title);
  }, [onOpenTitle, onToggleSelected, selectionMode, title]);

  return (
    <div
      className={cn("cv-auto-poster", ITEM_MENU_HOLD_CLASS)}
      data-catalog-title-id={title.id}
    >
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
        menuControl={
          onOpenItemMenu ? (
            <ItemMenuButton
              id={selectorId("title-overview-menu", title.id)}
              menu={{ open: onOpenItemMenu }}
              label={t("title.menuActionsFor", { name: title.name })}
              request={() => readMenuContents(title)}
              className="h-7 w-7 bg-[var(--scry-bg)] no-hover:h-9 no-hover:w-9"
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
