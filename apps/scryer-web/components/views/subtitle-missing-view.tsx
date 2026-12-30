import { Hint } from "@/components/common/hint";
import * as React from "react";
import { useClient } from "urql";
import { Link, useNavigate } from "react-router";
import { Captions, RefreshCw } from "lucide-react";

import { LibraryMultiSelect } from "@/components/common/library-multi-select";
import { LoadingMark } from "@/components/common/loading-mark";
import { PageFilterBuilder } from "@/components/common/page-filter-builder";
import { useJobRunToasts } from "@/components/root/job-run-provider";
import type { ViewId } from "@/components/root/types";
import { useOpensAsSheet } from "@/components/ui/bottom-sheet";
import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import { Checkbox } from "@/components/ui/checkbox";
import {
  ITEM_MENU_HOLD_CLASS,
  useItemMenuGesture,
  type ItemMenuAsk,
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
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import {
  episodeMenuContents,
  openMenuEntries,
  selectMenuEntry,
} from "@/components/views/series-overview/series-item-menu";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import { FacetGate, useFacets } from "@/lib/facets/use-facets";
import { startSubtitleMissingSearchMutation } from "@/lib/graphql/mutations";
import { subtitleMissingFilesQuery } from "@/lib/graphql/queries";
import { PUBLIC_ERROR_REASON_KEYS } from "@/lib/graphql/public-error-reason-keys";
import type { Facet, LibraryRecord } from "@/lib/types";
import type {
  SubtitleMissingOcrFilter,
  SubtitleOcrState,
} from "@/lib/types/subtitles";
import { formatUiDateTime } from "@/lib/utils/date-format";
import { normalizeJobRun } from "@/lib/utils/job-runs";
import {
  STACKED_CONTROLS_HEADER_CLASS,
  TABLE_FRAME_CLASS,
} from "@/lib/utils/panel-styles";
import { buildOverviewDetailPath } from "@/lib/utils/routing";
import { subtitleMissingSearchErrorMessage } from "@/lib/utils/episode-subtitle-search";

const PAGE_SIZE = 50;
const SUBTITLE_FILE_SELECTOR = "[data-subtitle-missing-id]";
const SUBTITLE_FILE_MENU_ITEMS = { items: SUBTITLE_FILE_SELECTOR };

type MissingLanguage = {
  code: string;
  hearingImpairedMode: "EXCLUDE" | "ACCEPT" | "REQUIRE";
  forced: boolean;
};

type SubtitleMissingFile = {
  mediaFileId: string;
  titleId: string;
  titleName: string;
  libraryId: string;
  facet: Facet;
  fileName: string;
  missing: MissingLanguage[];
  state: "SEARCH_DUE" | "NOTHING_FOUND";
  nextSearchAt: string | null;
  /** How OCR of an image subtitle track serves the file, if it does. */
  ocrState: SubtitleOcrState | null;
  /** The subtitle reason code of the last OCR failure. */
  ocrFailureReason: string | null;
};

const OCR_STATE_KEYS: Readonly<Record<SubtitleOcrState, string>> = {
  IMMEDIATE: "subtitleMissing.ocrImmediate",
  BACKLOG: "subtitleMissing.ocrBacklog",
  FAILED: "subtitleMissing.ocrFailed",
};

const OCR_FILTERS: readonly {
  value: SubtitleMissingOcrFilter;
  labelKey: string;
}[] = [
  { value: "ANY", labelKey: "subtitleMissing.ocrAll" },
  { value: "IMMEDIATE", labelKey: OCR_STATE_KEYS.IMMEDIATE },
  { value: "BACKLOG", labelKey: OCR_STATE_KEYS.BACKLOG },
  { value: "FAILED", labelKey: OCR_STATE_KEYS.FAILED },
  { value: "NONE", labelKey: "subtitleMissing.ocrNone" },
];

type SubtitleMissingPage = {
  items: SubtitleMissingFile[];
  nextCursor: string | null;
  totalCount: number | null;
};

function overviewView(facet: Facet): ViewId | null {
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

function titleHref(
  item: SubtitleMissingFile,
  librarySlug: string | undefined,
): string | null {
  const view = overviewView(item.facet);
  if (!view) return null;
  return `${buildOverviewDetailPath(view, librarySlug ?? null, null)}?id=${encodeURIComponent(item.titleId)}`;
}

/**
 * The Wanted list of monitored files that miss a wanted subtitle language,
 * in the libraries the viewer manages subtitles in. Pages by cursor, and
 * searches the selected files or the first 1000 of the list as one
 * background batch.
 */
export function SubtitleMissingView({
  libraries,
  librariesLoading,
  onOpenItemMenu,
}: {
  libraries: LibraryRecord[];
  librariesLoading: boolean;
  onOpenItemMenu?: (request: ItemMenuRequest) => void;
}) {
  const client = useClient();
  const navigate = useNavigate();
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const setStatus = useGlobalStatus();
  const { registerInteractiveJobRun } = useJobRunToasts();
  const visible = useFacets();
  const filtersInSheet = useOpensAsSheet();
  const [facetFilter, setFacetFilter] = React.useState<Facet | undefined>();
  const [selectedLibraryIds, setSelectedLibraryIds] = React.useState<string[]>(
    [],
  );
  const [ocrFilter, setOcrFilter] =
    React.useState<SubtitleMissingOcrFilter>("ANY");
  const [items, setItems] = React.useState<SubtitleMissingFile[]>([]);
  const [nextCursor, setNextCursor] = React.useState<string | null>(null);
  const [total, setTotal] = React.useState<number | null>(null);
  const [loading, setLoading] = React.useState(false);
  const [selected, setSelected] = React.useState<ReadonlySet<string>>(
    new Set(),
  );
  const [submitting, setSubmitting] = React.useState(false);

  const visibleLibraries = React.useMemo(
    () => visible.filter(libraries, (library) => library.facet),
    [libraries, visible],
  );
  const librarySlugs = React.useMemo(
    () => new Map(libraries.map((library) => [library.id, library.slug])),
    [libraries],
  );
  // A hidden facet leaves the list: with no facet chosen, ask for the
  // visible ones.
  const facets = React.useMemo(
    () => (facetFilter ? [facetFilter] : visible.ids),
    [facetFilter, visible.ids],
  );
  const filterKey = `${facets.join(",")}|${selectedLibraryIds.join(",")}|${ocrFilter}`;
  // Each load takes a number; only the latest load's answer is shown, so a
  // page asked for under an earlier filter never joins the current list.
  const latestLoad = React.useRef(0);
  const shownFilter = React.useRef<string | null>(null);

  const loadPage = React.useCallback(
    async (after: string | null) => {
      const load = ++latestLoad.current;
      if (after === null && shownFilter.current !== filterKey) {
        // A new filter: the old one's rows cannot be chosen meanwhile.
        shownFilter.current = filterKey;
        setItems([]);
        setNextCursor(null);
      }
      setLoading(true);
      try {
        const result = await client
          .query(
            subtitleMissingFilesQuery,
            {
              facets,
              libraryIds: selectedLibraryIds.length ? selectedLibraryIds : null,
              ocrState: ocrFilter,
              after,
              limit: PAGE_SIZE,
              // The count is read once per filter, not per page.
              withTotal: after === null,
            },
            { requestPolicy: "network-only" },
          )
          .toPromise();
        if (load !== latestLoad.current) return;
        if (result.error) throw result.error;
        const page = result.data?.subtitleMissingFiles as
          SubtitleMissingPage | undefined;
        const pageItems = page?.items ?? [];
        setItems((current) => (after ? [...current, ...pageItems] : pageItems));
        setNextCursor(page?.nextCursor ?? null);
        if (after === null) setTotal(page?.totalCount ?? null);
      } catch {
        if (load === latestLoad.current) {
          setStatus(t("subtitleMissing.loadFailed"), { level: "ERROR" });
        }
      } finally {
        if (load === latestLoad.current) setLoading(false);
      }
    },
    // filterKey stands for facets, selectedLibraryIds and ocrFilter.
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [client, filterKey, setStatus, t],
  );

  const refresh = React.useCallback(() => {
    setSelected(new Set());
    void loadPage(null);
  }, [loadPage]);

  React.useEffect(() => {
    refresh();
  }, [refresh]);

  const toggle = (id: string, checked: boolean) => {
    setSelected((current) => {
      const next = new Set(current);
      if (checked) next.add(id);
      else next.delete(id);
      return next;
    });
  };
  const allSelected =
    items.length > 0 && items.every((item) => selected.has(item.mediaFileId));

  const search = async (mediaFileIds: string[]) => {
    if (submitting) return;
    setSubmitting(true);
    try {
      const result = await client
        .mutation(startSubtitleMissingSearchMutation, {
          input: {
            mediaFileIds,
            facets,
            libraryIds: selectedLibraryIds,
            ocrState: ocrFilter,
          },
        })
        .toPromise();
      if (result.error) throw result.error;
      const run = normalizeJobRun(result.data?.startSubtitleMissingSearch);
      if (!run) throw new Error(t("subtitle.batchFailed"));
      registerInteractiveJobRun(run);
      setSelected(new Set());
      setStatus(t("subtitle.batchQueued"), { level: "SUCCESS" });
    } catch (error) {
      setStatus(subtitleMissingSearchErrorMessage(error, t), {
        level: "ERROR",
      });
    } finally {
      setSubmitting(false);
    }
  };

  const missingLabel = (language: MissingLanguage) =>
    [
      language.code,
      language.hearingImpairedMode === "REQUIRE"
        ? t("subtitle.hearingImpaired")
        : null,
      language.forced ? t("subtitle.forced") : null,
    ]
      .filter(Boolean)
      .join(" ");

  const itemsById = React.useMemo(
    () => new Map(items.map((item) => [item.mediaFileId, item])),
    [items],
  );
  const menuGesture = useItemMenuGesture((ask: ItemMenuAsk) => {
    const row = ask.target.closest<HTMLElement>(SUBTITLE_FILE_SELECTOR);
    const item = itemsById.get(row?.dataset.subtitleMissingId ?? "");
    if (!row || !item) return;
    const name = item.fileName || item.titleName;
    const href = titleHref(item, librarySlugs.get(item.libraryId));
    const isSelected = selected.has(item.mediaFileId);
    onOpenItemMenu?.({
      anchor: ask.anchor,
      byKeyboard: ask.byKeyboard,
      label: t("title.menuActionsFor", { name }),
      ...episodeMenuContents({
        t,
        name,
        selected: isSelected,
        selection: {
          selecting: selected.size > 0,
          count: selected.size,
          entries: [
            {
              kind: "action",
              id: "search-selected",
              label: t("subtitleMissing.searchSelected", {
                count: selected.size,
              }),
              icon: Captions,
              disabled: submitting || selected.size === 0,
              onSelect: () => void search([...selected]),
            },
          ],
        },
        // Goes where the row's title links to.
        open: openMenuEntries(t, href === null, () => {
          if (href !== null) void navigate(href);
        }),
        actions: [],
        select: [
          selectMenuEntry(t, isSelected, false, () =>
            toggle(item.mediaFileId, !isSelected),
          ),
        ],
      }),
      opener: row.querySelector<HTMLElement>("a[href], button"),
    });
  }, SUBTITLE_FILE_MENU_ITEMS);

  const filterCount = [
    selectedLibraryIds.length > 0,
    facetFilter !== undefined,
    ocrFilter !== "ANY",
  ].filter(Boolean).length;
  const clearFilters = () => {
    setSelectedLibraryIds([]);
    setFacetFilter(undefined);
    setOcrFilter("ANY");
  };
  const filters = (
    <>
      <LibraryMultiSelect
        libraries={visibleLibraries}
        selectedLibraryIds={selectedLibraryIds}
        onSelectedLibraryIdsChange={setSelectedLibraryIds}
        disabled={librariesLoading}
        triggerClassName="h-10 w-full rounded-[10px] border-[var(--scry-border2)] bg-[var(--scry-inset)] text-[13px] text-[var(--scry-body)] shadow-none sm:w-[210px]"
      />
      <Select
        value={facetFilter ?? "__all__"}
        onValueChange={(value) =>
          setFacetFilter(value === "__all__" ? undefined : (value as Facet))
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
            <SelectItem value="ANIME">{t("dashboard.metricAnime")}</SelectItem>
          </FacetGate>
        </SelectContent>
      </Select>
      <Select
        value={ocrFilter}
        onValueChange={(value) =>
          setOcrFilter(value as SubtitleMissingOcrFilter)
        }
      >
        <SelectTrigger
          aria-label={t("subtitleMissing.ocrFilter")}
          className="h-10 w-full rounded-[10px] border-[var(--scry-border2)] bg-[var(--scry-inset)] text-[13px] text-[var(--scry-body)] shadow-none sm:w-[170px]"
        >
          <SelectValue placeholder={t("subtitleMissing.ocrFilter")} />
        </SelectTrigger>
        <SelectContent>
          {OCR_FILTERS.map((filter) => (
            <SelectItem key={filter.value} value={filter.value}>
              {t(filter.labelKey)}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
    </>
  );

  return (
    <Card className="overflow-hidden rounded-none border-0 bg-transparent p-0 shadow-none">
      <CardContent>
        <div className="mb-4 flex flex-col gap-3 rounded-[14px] border border-[var(--scry-border3)] bg-[var(--scry-surfC)] p-3 sm:flex-row sm:flex-wrap sm:items-center">
          {filtersInSheet ? (
            <PageFilterBuilder
              count={filterCount}
              className="h-11 self-start"
              onClear={clearFilters}
            >
              <div className="flex flex-col gap-3">{filters}</div>
            </PageFilterBuilder>
          ) : (
            filters
          )}
          <div className="flex flex-wrap items-center gap-2 sm:ml-auto">
            {total !== null ? (
              <span className="text-sm font-medium text-[var(--scry-muted3)]">
                {t("subtitleMissing.totalCount", { count: total })}
              </span>
            ) : null}
            <Button
              size="sm"
              variant="secondary"
              disabled={loading}
              onClick={refresh}
            >
              <RefreshCw className="mr-1 h-3 w-3" />
              {t("label.refresh")}
            </Button>
            <Button
              size="sm"
              variant="secondary"
              disabled={submitting || selected.size === 0}
              onClick={() => void search([...selected])}
            >
              <Captions className="mr-1 h-3 w-3" />
              {t("subtitleMissing.searchSelected", { count: selected.size })}
            </Button>
            <Button
              size="sm"
              disabled={submitting || items.length === 0}
              title={t("subtitleMissing.searchAllHint")}
              onClick={() => void search([])}
            >
              <Captions className="mr-1 h-3 w-3" />
              {t("subtitleMissing.searchAll")}
            </Button>
          </div>
          {/* No tooltip opens on touch, so the button's help is shown there. */}
          <p className="hidden w-full text-xs text-[var(--scry-muted)] no-hover:block">
            {t("subtitleMissing.searchAllHint")}
          </p>
        </div>

        {items.length === 0 && !loading ? (
          <p className="rounded-[14px] border border-[var(--scry-border2)] bg-[var(--scry-surfC)] px-4 py-8 text-center text-sm text-[var(--scry-muted3)]">
            {t("subtitleMissing.noItems")}
          </p>
        ) : (
          <div
            {...(onOpenItemMenu ? menuGesture : undefined)}
            className={TABLE_FRAME_CLASS}
          >
            <Table stacked>
              <TableHeader className={STACKED_CONTROLS_HEADER_CLASS}>
                <TableRow>
                  <TableHead className="w-10">
                    <Checkbox
                      size="table"
                      aria-label={t("subtitleMissing.selectPage")}
                      checked={allSelected}
                      onCheckedChange={(checked) =>
                        setSelected(
                          checked === true
                            ? new Set(items.map((item) => item.mediaFileId))
                            : new Set(),
                        )
                      }
                    />
                    <span
                      aria-hidden="true"
                      className="ms-2 align-middle text-xs sm:hidden"
                    >
                      {t("subtitleMissing.selectPage")}
                    </span>
                  </TableHead>
                  <TableHead>{t("label.title")}</TableHead>
                  <TableHead>{t("subtitleMissing.columnFile")}</TableHead>
                  <TableHead>{t("subtitleMissing.columnMissing")}</TableHead>
                  <TableHead>{t("label.status")}</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {items.map((item) => {
                  const href = titleHref(
                    item,
                    librarySlugs.get(item.libraryId),
                  );
                  return (
                    <TableRow
                      key={item.mediaFileId}
                      data-subtitle-missing-id={item.mediaFileId}
                      className={
                        onOpenItemMenu ? ITEM_MENU_HOLD_CLASS : undefined
                      }
                    >
                      <TableCell stack="lead">
                        <Checkbox
                          size="table"
                          aria-label={t("subtitleMissing.selectFile", {
                            name: item.fileName || item.titleName,
                          })}
                          checked={selected.has(item.mediaFileId)}
                          onCheckedChange={(checked) =>
                            toggle(item.mediaFileId, checked === true)
                          }
                        />
                      </TableCell>
                      <TableCell className="font-medium">
                        {href ? (
                          <Link to={href} className="hover:underline">
                            {item.titleName}
                          </Link>
                        ) : (
                          item.titleName
                        )}
                      </TableCell>
                      <TableCell
                        data-label={t("subtitleMissing.columnFile")}
                        className="max-w-[360px] truncate text-xs text-muted-foreground"
                      >
                        {item.fileName}
                      </TableCell>
                      <TableCell
                        data-label={t("subtitleMissing.columnMissing")}
                        className="max-sm:text-xs"
                      >
                        <div className="flex flex-wrap gap-1 max-sm:content-start">
                          {item.missing.map((language) => (
                            <span
                              key={`${language.code}:${language.hearingImpairedMode}:${language.forced}`}
                              className="rounded bg-[var(--scry-inset)] px-1.5 py-0.5 text-xs font-medium uppercase"
                            >
                              {missingLabel(language)}
                            </span>
                          ))}
                        </div>
                      </TableCell>
                      <TableCell
                        data-label={t("label.status")}
                        className="text-xs text-muted-foreground"
                      >
                        {item.ocrState ? (
                          <Hint
                            className="mb-1 inline-block rounded bg-[var(--scry-inset)] px-1.5 py-0.5 font-medium"
                            hint={
                              item.ocrState === "FAILED" &&
                              item.ocrFailureReason &&
                              Object.hasOwn(
                                PUBLIC_ERROR_REASON_KEYS,
                                item.ocrFailureReason,
                              )
                                ? t(
                                    PUBLIC_ERROR_REASON_KEYS[
                                      item.ocrFailureReason
                                    ],
                                  )
                                : undefined
                            }
                          >
                            {t(OCR_STATE_KEYS[item.ocrState])}
                          </Hint>
                        ) : null}
                        {/* A file waiting for OCR is not searched. */}
                        {item.ocrState === "IMMEDIATE" ||
                        item.ocrState === "BACKLOG" ? null : (
                          <div>
                            {item.state === "NOTHING_FOUND" && item.nextSearchAt
                              ? t("subtitleMissing.stateNothingFound", {
                                  time: formatUiDateTime(
                                    item.nextSearchAt,
                                    dateTimeFormat,
                                  ),
                                })
                              : t("subtitleMissing.stateSearchDue")}
                          </div>
                        )}
                      </TableCell>
                    </TableRow>
                  );
                })}
              </TableBody>
            </Table>
          </div>
        )}
        {loading ? (
          <div className="flex justify-center py-4">
            <LoadingMark />
          </div>
        ) : nextCursor ? (
          <div className="flex justify-center py-4">
            <Button
              size="sm"
              variant="secondary"
              onClick={() => void loadPage(nextCursor)}
            >
              {t("label.loadMore")}
            </Button>
          </div>
        ) : null}
      </CardContent>
    </Card>
  );
}
