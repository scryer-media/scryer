import { Fragment, useMemo } from "react";
import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import {
  ITEM_MENU_HOLD_CLASS,
  useItemMenuGesture,
  type ItemMenuAsk,
  type ItemMenuRequest,
} from "@/components/ui/item-menu";
import { ActivityProgressBar } from "@/components/views/activity-progress-bar";
import { ConvergenceBadge } from "@/components/views/convergence-badge";
import {
  joinMenuGroups,
  openMenuEntries,
} from "@/components/views/series-overview/series-item-menu";
import { LibraryMultiSelect } from "@/components/common/library-multi-select";
import { SearchResultBuckets } from "@/components/common/release-search-results";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import {
  Table,
  TableActionsCell,
  TableActionsHead,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { Search, Zap } from "lucide-react";
import { Link, useNavigate } from "react-router";
import { useTranslate } from "@/lib/context/translate-context";
import { useIsMobile } from "@/lib/hooks/use-mobile";
import { buildOverviewDetailPath } from "@/lib/utils/routing";
import type {
  AcquisitionSearchJob,
  ConvergenceState,
  Facet,
  LibraryRecord,
  Release,
} from "@/lib/types";
import type { ViewId } from "@/components/root/types";
import { LoadingMark } from "@/components/common/loading-mark";
import { FacetGate } from "@/lib/facets/use-facets";
import {
  qualityProfileRowLabel,
  type QualityProfileAssignment,
} from "@/lib/types/title-quality-profiles";
import { TABLE_FRAME_CLASS } from "@/lib/utils/panel-styles";
import { cn } from "@/lib/utils";

const CUTOFF_ITEM_SELECTOR = "[data-cutoff-item-key]";
const CUTOFF_MENU_ITEMS = { items: CUTOFF_ITEM_SELECTOR };

export type CutoffUnmetItem = {
  titleId: string;
  titleName: string;
  titleSlug?: string | null;
  titleFacet: Facet;
  libraryId: string;
  libraryName?: string | null;
  librarySlug?: string | null;
  episodeId?: string | null;
  seasonNumber?: string | null;
  episodeNumber?: string | null;
  currentTier: string;
  targetTier: string;
  convergenceState: ConvergenceState;
  indexersCovered: number;
  indexersRouted: number;
  /** The quality profile the row upgrades. */
  qualityProfile?: QualityProfileAssignment | null;
};

type CutoffUnmetViewState = {
  items: CutoffUnmetItem[];
  total: number;
  offset: number;
  setOffset: (v: number) => void;
  limit: number;
  loading: boolean;
  facetFilter: string | undefined;
  setFacetFilter: (v: string | undefined) => void;
  libraries: LibraryRecord[];
  librariesLoading: boolean;
  selectedLibraryIds: string[];
  setSelectedLibraryIds: (value: string[]) => void;
  autoSearchingId: string | null;
  interactiveSearchingId: string | null;
  activeInteractiveItemId: string | null;
  searchResultsByItemId: Record<string, Release[]>;
  searchJob: AcquisitionSearchJob | null;
  searchJobStarting: boolean;
  triggerAutoSearch: (item: CutoffUnmetItem) => Promise<void>;
  triggerInteractiveSearch: (item: CutoffUnmetItem) => Promise<void>;
  queueRelease: (item: CutoffUnmetItem, release: Release) => Promise<void>;
  triggerBulkSearch: () => void;
  cancelBulkSearch: () => Promise<void>;
};

function cutoffItemKey(item: CutoffUnmetItem) {
  // A title with more than one quality profile has a row for each.
  const profileKey = item.qualityProfile?.key;
  const scopeKey = item.episodeId?.trim() || item.titleId;
  return profileKey ? `${scopeKey}:${profileKey}` : scopeKey;
}

function cutoffEpisodeCode(item: CutoffUnmetItem): string | null {
  const seasonDigits = item.seasonNumber?.match(/\d+/)?.[0] ?? null;
  const episodeDigits = item.episodeNumber?.match(/\d+/)?.[0] ?? null;
  if (!seasonDigits || !episodeDigits) {
    return null;
  }
  return `S${seasonDigits.padStart(2, "0")}E${episodeDigits.padStart(2, "0")}`;
}

function cutoffOverviewView(facet: Facet): ViewId | null {
  switch (facet) {
    case "MOVIE":
      return "movies";
    case "SERIES":
      return "series";
    case "ANIME":
      return "anime";
    default:
      return null;
  }
}

function cutoffOverviewHref(
  item: CutoffUnmetItem,
  includeEpisode: boolean,
): string | null {
  const targetView = cutoffOverviewView(item.titleFacet);
  if (!targetView) {
    return null;
  }

  const normalizedSlug = item.titleSlug?.trim() || null;
  const targetPath = buildOverviewDetailPath(
    targetView,
    item.librarySlug ?? null,
    normalizedSlug,
  );
  const params = new URLSearchParams();
  if (!normalizedSlug || !item.librarySlug?.trim()) {
    params.set("id", item.titleId);
  }
  if (includeEpisode && item.episodeId) {
    params.set("episodeId", item.episodeId);
  }

  const query = params.toString();
  return `${targetPath}${query ? `?${query}` : ""}`;
}

function qualityBadge(tier: string, variant: "current" | "target") {
  const cls =
    variant === "current"
      ? "bg-[var(--scry-warning-bg-strong)] text-[var(--scry-warning-text)]"
      : "bg-[var(--scry-success-bg-strong)] text-[var(--scry-success-text)]";
  return (
    <span
      className={`inline-block rounded px-2 py-0.5 text-xs font-medium ${cls}`}
    >
      {tier}
    </span>
  );
}

function TitleCell({ item }: { item: CutoffUnmetItem }) {
  const t = useTranslate();
  const profileLabel = qualityProfileRowLabel(item.qualityProfile, t);
  const titleHref = cutoffOverviewHref(item, false);
  const episodeHref = cutoffOverviewHref(item, true);
  const episodeCode = cutoffEpisodeCode(item);

  return (
    <div className="space-y-1">
      {titleHref ? (
        <Link
          to={titleHref}
          className="font-medium text-foreground underline-offset-4 hover:underline"
        >
          {item.titleName}
        </Link>
      ) : (
        <span className="font-medium text-foreground">{item.titleName}</span>
      )}
      {episodeCode ? (
        episodeHref ? (
          <Link
            to={episodeHref}
            className="block text-sm text-muted-foreground underline-offset-4 hover:text-foreground hover:underline"
          >
            {episodeCode}
          </Link>
        ) : (
          <span className="block text-sm text-muted-foreground">
            {episodeCode}
          </span>
        )
      ) : null}
      {profileLabel ? (
        <span className="block text-xs text-muted-foreground">
          {profileLabel}
        </span>
      ) : null}
    </div>
  );
}

function ActionButtons({
  item,
  autoSearchingId,
  interactiveSearchingId,
  bulkSearching,
  triggerAutoSearch,
  triggerInteractiveSearch,
}: {
  item: CutoffUnmetItem;
  autoSearchingId: string | null;
  interactiveSearchingId: string | null;
  bulkSearching: boolean;
  triggerAutoSearch: (item: CutoffUnmetItem) => Promise<void>;
  triggerInteractiveSearch: (item: CutoffUnmetItem) => Promise<void>;
}) {
  const t = useTranslate();
  const itemKey = cutoffItemKey(item);
  const autoSearching = autoSearchingId === itemKey;
  const interactiveSearching = interactiveSearchingId === itemKey;

  return (
    <div className="flex flex-wrap gap-2">
      <Button
        size="sm"
        className="max-sm:h-10 max-sm:flex-1"
        disabled={autoSearching || interactiveSearching || bulkSearching}
        onClick={() => void triggerAutoSearch(item)}
      >
        {autoSearching ? (
          <LoadingMark className="mr-1 h-4 w-4" />
        ) : (
          <Zap className="mr-1 h-4 w-4" />
        )}
        {t("label.autoSearch")}
      </Button>
      <Button
        size="sm"
        variant="outline"
        className="max-sm:h-10 max-sm:flex-1"
        disabled={autoSearching || interactiveSearching || bulkSearching}
        onClick={() => void triggerInteractiveSearch(item)}
      >
        {interactiveSearching ? (
          <LoadingMark className="mr-1 h-4 w-4" />
        ) : (
          <Search className="mr-1 h-4 w-4" />
        )}
        {t("label.interactiveSearch")}
      </Button>
    </div>
  );
}

/** The bulk search control, shown in the page header's actions. */
export function CutoffUnmetHeaderActions({
  state,
}: {
  state: CutoffUnmetViewState;
}) {
  const t = useTranslate();
  const {
    items,
    loading,
    searchJob,
    searchJobStarting,
    triggerBulkSearch,
    cancelBulkSearch,
  } = state;
  const jobRunning = searchJob?.state === "RUNNING";

  return (
    <div className="flex flex-col gap-2 sm:flex-row sm:items-center">
      {jobRunning && searchJob ? (
        <>
          <div className="w-full min-w-[220px] sm:w-64">
            <ActivityProgressBar
              percent={
                searchJob.total > 0
                  ? Math.round((searchJob.processed / searchJob.total) * 100)
                  : 0
              }
              remainingLabel={
                searchJob.currentTitle ??
                t("cutoff.searchProgress", {
                  current: searchJob.processed,
                  total: searchJob.total,
                })
              }
              colorClass="bg-[var(--scry-accent)]"
              indeterminate={searchJob.total === 0}
            />
          </div>
          <Button
            size="sm"
            variant="destructive"
            className="w-full max-sm:h-10 sm:w-auto"
            onClick={() => void cancelBulkSearch()}
          >
            {t("label.cancel")}
          </Button>
        </>
      ) : (
        <Button
          size="sm"
          className="w-full max-sm:h-10 sm:w-auto"
          onClick={triggerBulkSearch}
          disabled={items.length === 0 || loading || searchJobStarting}
        >
          <Zap className="mr-1 h-3 w-3" />
          {t("cutoff.searchAll")}
        </Button>
      )}
    </div>
  );
}

export function CutoffUnmetView({
  state,
  onOpenItemMenu,
}: {
  state: CutoffUnmetViewState;
  onOpenItemMenu?: (request: ItemMenuRequest) => void;
}) {
  const t = useTranslate();
  const navigate = useNavigate();
  const isMobile = useIsMobile();
  const {
    items,
    total,
    offset,
    setOffset,
    limit,
    loading,
    facetFilter,
    setFacetFilter,
    libraries,
    librariesLoading,
    selectedLibraryIds,
    setSelectedLibraryIds,
    autoSearchingId,
    interactiveSearchingId,
    activeInteractiveItemId,
    searchResultsByItemId,
    searchJob,
    searchJobStarting,
    triggerAutoSearch,
    triggerInteractiveSearch,
    queueRelease,
  } = state;

  const jobRunning = searchJob?.state === "RUNNING";
  const bulkSearching = jobRunning || searchJobStarting;
  const hasPrev = offset > 0;
  const hasNext = offset + limit < total;

  const itemsByKey = useMemo(
    () => new Map(items.map((item) => [cutoffItemKey(item), item])),
    [items],
  );
  const menuGesture = useItemMenuGesture((ask: ItemMenuAsk) => {
    const row = ask.target.closest<HTMLElement>(CUTOFF_ITEM_SELECTOR);
    const itemKey = row?.dataset.cutoffItemKey ?? "";
    const item = itemsByKey.get(itemKey);
    if (!row || !item) return;
    const titleHref = cutoffOverviewHref(item, false);
    const disabled =
      autoSearchingId === itemKey ||
      interactiveSearchingId === itemKey ||
      bulkSearching;
    onOpenItemMenu?.({
      anchor: ask.anchor,
      byKeyboard: ask.byKeyboard,
      heading: item.titleName,
      label: t("title.menuActionsFor", { name: item.titleName }),
      entries: joinMenuGroups([
        // Goes where the row's title links to.
        openMenuEntries(t, titleHref === null, () => {
          if (titleHref !== null) void navigate(titleHref);
        }),
        [
          {
            kind: "action",
            id: "auto-search",
            label: t("label.autoSearch"),
            icon: Zap,
            disabled,
            onSelect: () => void triggerAutoSearch(item),
          },
          {
            kind: "action",
            id: "interactive-search",
            label: t("label.interactiveSearch"),
            icon: Search,
            disabled,
            onSelect: () => void triggerInteractiveSearch(item),
          },
        ],
      ]),
      opener: row.querySelector<HTMLElement>("a[href], button"),
    });
  }, CUTOFF_MENU_ITEMS);
  const menuHandlers = onOpenItemMenu ? menuGesture : undefined;

  return (
    <Card className="overflow-hidden rounded-none border-0 bg-transparent p-0 shadow-none">
      <CardContent>
        <div className="mb-4 flex flex-col gap-3 rounded-[14px] border border-[var(--scry-border3)] bg-[var(--scry-surfC)] p-3 sm:flex-row sm:flex-wrap sm:items-center">
          <LibraryMultiSelect
            libraries={libraries}
            selectedLibraryIds={selectedLibraryIds}
            onSelectedLibraryIdsChange={setSelectedLibraryIds}
            disabled={librariesLoading}
            triggerClassName="h-10 w-full rounded-[10px] border-[var(--scry-border2)] bg-[var(--scry-inset)] text-[13px] text-[var(--scry-body)] shadow-none sm:w-[210px]"
          />

          <Select
            value={facetFilter ?? "__all__"}
            onValueChange={(value) =>
              setFacetFilter(value === "__all__" ? undefined : value)
            }
          >
            <SelectTrigger className="h-10 w-full rounded-[10px] border-[var(--scry-border2)] bg-[var(--scry-inset)] text-[13px] text-[var(--scry-body)] shadow-none sm:w-[150px]">
              <SelectValue placeholder={t("cutoff.filterFacet")} />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="__all__">{t("cutoff.allFacets")}</SelectItem>
              <FacetGate facet="MOVIE">
                <SelectItem value="MOVIE">{t("uiText.movie")}</SelectItem>
              </FacetGate>
              <FacetGate facet="SERIES">
                <SelectItem value="SERIES">
                  {t("dashboard.metricSeries")}
                </SelectItem>
              </FacetGate>
              <FacetGate facet="ANIME">
                <SelectItem value="ANIME">
                  {t("dashboard.metricAnime")}
                </SelectItem>
              </FacetGate>
            </SelectContent>
          </Select>

          <span className="self-center text-sm font-medium text-[var(--scry-muted3)] sm:ml-auto">
            {t("cutoff.totalCount", { count: total })}
          </span>
        </div>

        {isMobile ? (
          items.length === 0 && !loading ? (
            <p className="rounded-[14px] border border-[var(--scry-border2)] bg-[var(--scry-surfC)] px-4 py-8 text-center text-sm text-[var(--scry-muted3)]">
              {t("cutoff.noItems")}
            </p>
          ) : (
            <div {...menuHandlers} className="space-y-3">
              {items.map((item) => {
                const itemKey = cutoffItemKey(item);
                const searchResults = searchResultsByItemId[itemKey] ?? [];
                const showResults = activeInteractiveItemId === itemKey;

                return (
                  <div
                    key={itemKey}
                    data-cutoff-item-key={itemKey}
                    className={cn(
                      "space-y-3 rounded-[14px] border border-[var(--scry-border2)] bg-[var(--scry-surfC)] p-3 shadow-[0_12px_28px_rgba(2,6,23,0.10)]",
                      onOpenItemMenu && ITEM_MENU_HOLD_CLASS,
                    )}
                  >
                    <div className="space-y-3">
                      <TitleCell item={item} />
                      <span className="text-xs text-muted-foreground">
                        {item.libraryName ?? item.libraryId}
                      </span>
                      <div className="flex flex-wrap gap-2">
                        {qualityBadge(item.currentTier, "current")}
                        {qualityBadge(item.targetTier, "target")}
                        <ConvergenceBadge
                          state={item.convergenceState}
                          indexersCovered={item.indexersCovered}
                          indexersRouted={item.indexersRouted}
                        />
                      </div>
                      <ActionButtons
                        item={item}
                        autoSearchingId={autoSearchingId}
                        interactiveSearchingId={interactiveSearchingId}
                        bulkSearching={bulkSearching}
                        triggerAutoSearch={triggerAutoSearch}
                        triggerInteractiveSearch={triggerInteractiveSearch}
                      />
                    </div>
                    {showResults ? (
                      <SearchResultBuckets
                        titleId={item.titleId}
                        ownedScope={{ episodeId: item.episodeId }}
                        results={searchResults}
                        onQueue={(release) => queueRelease(item, release)}
                        requireCandidateToken
                      />
                    ) : null}
                  </div>
                );
              })}
            </div>
          )
        ) : items.length === 0 && !loading ? (
          <p className="rounded-[14px] border border-[var(--scry-border2)] bg-[var(--scry-surfC)] px-4 py-8 text-center text-sm text-[var(--scry-muted3)]">
            {t("cutoff.noItems")}
          </p>
        ) : (
          <div
            {...menuHandlers}
            className={`overflow-hidden ${TABLE_FRAME_CLASS}`}
          >
            <Table
              overflow="auto"
              layout="fixed"
              density="dense"
              // The fixed columns leave the title room.
              className="min-w-[1120px]"
            >
              <TableHeader>
                <TableRow>
                  <TableHead>{t("cutoff.colTitleEpisode")}</TableHead>
                  <TableHead className="w-36 text-center">
                    {t("nav.library")}
                  </TableHead>
                  <TableHead className="w-36 text-center">
                    {t("cutoff.colCurrentQuality")}
                  </TableHead>
                  <TableHead className="w-36 text-center">
                    {t("cutoff.colTargetQuality")}
                  </TableHead>
                  <TableHead className="w-40 text-center">
                    {t("wanted.colConvergence")}
                  </TableHead>
                  <TableActionsHead className="w-64">
                    {t("label.actions")}
                  </TableActionsHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {items.map((item) => {
                  const itemKey = cutoffItemKey(item);
                  const searchResults = searchResultsByItemId[itemKey] ?? [];
                  const showResults = activeInteractiveItemId === itemKey;

                  return (
                    <Fragment key={itemKey}>
                      <TableRow
                        data-cutoff-item-key={itemKey}
                        className={
                          onOpenItemMenu ? ITEM_MENU_HOLD_CLASS : undefined
                        }
                      >
                        <TableCell className="align-top">
                          <TitleCell item={item} />
                        </TableCell>
                        <TableCell className="align-top text-center text-sm text-muted-foreground">
                          {item.libraryName ?? item.libraryId}
                        </TableCell>
                        <TableCell className="align-top text-center">
                          {qualityBadge(item.currentTier, "current")}
                        </TableCell>
                        <TableCell className="align-top text-center">
                          {qualityBadge(item.targetTier, "target")}
                        </TableCell>
                        <TableCell className="align-top text-center">
                          <ConvergenceBadge
                            state={item.convergenceState}
                            indexersCovered={item.indexersCovered}
                            indexersRouted={item.indexersRouted}
                          />
                        </TableCell>
                        <TableActionsCell className="w-64 align-top">
                          <ActionButtons
                            item={item}
                            autoSearchingId={autoSearchingId}
                            interactiveSearchingId={interactiveSearchingId}
                            bulkSearching={bulkSearching}
                            triggerAutoSearch={triggerAutoSearch}
                            triggerInteractiveSearch={triggerInteractiveSearch}
                          />
                        </TableActionsCell>
                      </TableRow>
                      {showResults ? (
                        <TableRow>
                          <TableCell colSpan={6} className="bg-background/20">
                            <SearchResultBuckets
                              titleId={item.titleId}
                              ownedScope={{ episodeId: item.episodeId }}
                              results={searchResults}
                              onQueue={(release) => queueRelease(item, release)}
                              requireCandidateToken
                            />
                          </TableCell>
                        </TableRow>
                      ) : null}
                    </Fragment>
                  );
                })}
              </TableBody>
            </Table>
          </div>
        )}

        {total > limit && (
          <div className="mt-4 flex flex-col gap-2 sm:flex-row sm:items-center sm:justify-between">
            <Button
              className="w-full max-sm:h-10 sm:w-auto"
              size="sm"
              variant="outline"
              disabled={!hasPrev}
              onClick={() => setOffset(Math.max(0, offset - limit))}
            >
              {t("wanted.prev")}
            </Button>
            <span className="text-sm max-sm:text-center text-muted-foreground">
              {offset + 1}–{Math.min(offset + limit, total)} / {total}
            </span>
            <Button
              className="w-full max-sm:h-10 sm:w-auto"
              size="sm"
              variant="outline"
              disabled={!hasNext}
              onClick={() => setOffset(offset + limit)}
            >
              {t("wanted.next")}
            </Button>
          </div>
        )}
      </CardContent>
    </Card>
  );
}
