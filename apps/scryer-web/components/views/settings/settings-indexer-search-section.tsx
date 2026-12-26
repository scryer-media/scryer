import type { ReactNode } from "react";
// Indexers › Search — the aggregate, title-less search surface (spec 0002).
// Every row, health dot and facet count is re-derived from the snapshot the
// interactive-search job hands back on each poll, so the table refines live
// while indexers are still answering; nothing here waits for the job to finish.
import {
  Activity,
  ArrowDownWideNarrow,
  Bookmark,
  ChevronDown,
  Database,
  Download,
  ExternalLink,
  FileDown,
  Funnel,
  Search,
  SlidersHorizontal,
  X,
  Eraser,
  RotateCcw,
} from "lucide-react";

import { Button } from "@/components/ui/button";
import { IndexerCategoryPicker } from "@/components/views/media-content/indexer-category-picker";
import { Checkbox, CheckboxField } from "@/components/ui/checkbox";
import { IconButton } from "@/components/ui/icon-button";
import { useItemMenu, type ItemMenuEntry } from "@/components/ui/item-menu";
import { Input } from "@/components/ui/input";
import { MultiSelectDropdown } from "@/components/ui/multi-select-dropdown";
import { RangeSlider } from "@/components/ui/range-slider";
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from "@/components/ui/popover";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import {
  joinMenuGroups,
  openMenuEntries,
  selectMenuEntry,
} from "@/components/views/series-overview/series-item-menu";
import {
  RECORD_MENU_CLASS,
  recordMenuItem,
  useRecordMenuGesture,
} from "@/components/views/settings/record-menu";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import type { InteractiveSearchIndexerProgress } from "@/lib/graphql/release-search";
import type { Release } from "@/lib/types";
import { cn } from "@/lib/utils";
import {
  STACKED_CELL_CLASS,
  STACKED_HEADER_CLASS,
} from "@/lib/utils/panel-styles";
import { formatUiDateTime } from "@/lib/utils/date-format";
import { indexerCapsDiagnostic } from "@/lib/utils/indexer-caps-diagnostic";
import { indexerSkipReasonText } from "@/lib/utils/indexer-skip-reason";
import {
  indexerSearchResultDownloadId,
  indexerSearchResultExpandId,
  indexerSearchResultGrabId,
  indexerSearchResultRowId,
  indexerSearchResultSelectId,
  selectorId,
} from "@/lib/utils/dom-ids";
import {
  downloadableReleases,
  formatReleaseAge,
  formatReleaseSize,
  indexerHealthTone,
  indexerSearchRowKey,
  isDownloadableRelease,
  RAW_SEARCH_DEFAULT_PAGE_SIZE,
  RAW_SEARCH_MAX_PAGE_SIZE,
  releaseAgeMs,
  releaseProtocol,
  type ReleaseProtocol,
  summarizeIndexerHealth,
  totalReleaseBytes,
  type IndexerHealthTone,
  type IndexerSearchFacetGroup,
  type IndexerSearchSortKey,
} from "@/lib/utils/indexer-search";

export type IndexerSearchIndexerOption = {
  id: string;
  name: string;
};

export type IndexerSearchAdvancedLimits = {
  minSizeGiB: string;
  maxSizeGiB: string;
  minSeeders: string;
  maxAgeDays: string;
  limit: string;
};

export type SettingsIndexerSearchSectionProps = {
  query: string;
  onQueryChange: (query: string) => void;
  indexerOptions: IndexerSearchIndexerOption[];
  selectedIndexerIds: string[];
  onSelectedIndexerIdsChange: (indexerIds: string[]) => void;
  categories: string;
  onCategoriesChange: (categories: string) => void;
  advancedOpen: boolean;
  onAdvancedOpenChange: (open: boolean) => void;
  advanced: IndexerSearchAdvancedLimits;
  onAdvancedChange: (advanced: IndexerSearchAdvancedLimits) => void;
  savedSearchLabels: string[];
  onSaveSearch: () => void;
  onApplySavedSearch: (index: number) => void;
  onRemoveSavedSearch: (index: number) => void;
  onSearch: () => void;
  onCancelSearch: () => void;
  onNextPage?: () => void;
  hasNextPage?: boolean;
  deadlineReached?: boolean;
  searching: boolean;
  hasSearched: boolean;
  indexers: InteractiveSearchIndexerProgress[];
  onRetryFailed: () => void;
  facetGroups: IndexerSearchFacetGroup[];
  selectedFacets: string[];
  onToggleFacet: (facetKey: string) => void;
  onResetRefine: () => void;
  sizeBoundsGiB: [number, number] | null;
  sizeRangeGiB: [number, number] | null;
  onSizeRangeChange: (range: [number, number] | null) => void;
  sort: IndexerSearchSortKey;
  onSortChange: (sort: IndexerSearchSortKey) => void;
  matchedCount: number;
  rows: Release[];
  nowMs: number;
  selectedRowKeys: string[];
  onToggleRow: (release: Release) => void;
  expandedRowKey: string | null;
  onToggleExpanded: (release: Release) => void;
  /** The container owns the grab dialog; this pane only names the releases to grab. */
  onGrab: (releases: Release[]) => void;
  /** Hand the raw file(s) to the browser instead of queueing anything (D17). */
  onDownload: (releases: Release[]) => void;
  /** A download is in flight; a second one would race the same save dialog. */
  downloading: boolean;
};

const SORT_COLUMNS = ["release", "indexer", "size", "age", "peers"] as const;
const SORT_KEYS: IndexerSearchSortKey[] = SORT_COLUMNS.flatMap(
  (column) => [`${column}-asc`, `${column}-desc`] as IndexerSearchSortKey[],
);

const HEALTH_DOT_CLASS: Record<IndexerHealthTone, string> = {
  ok: "bg-[var(--scry-success-solid)]",
  slow: "bg-[var(--scry-warning-solid)]",
  partial: "bg-[var(--scry-warning-solid)]",
  failed: "bg-[var(--scry-danger-solid)]",
  skipped: "bg-[var(--scry-faint3)]",
  pending: "bg-[var(--scry-faint4)]",
  // Neutral on purpose: a cooldown is the indexer's own instruction, not a fault.
  cooling: "bg-[var(--scry-faint3)]",
};

const HEALTH_COUNT_CLASS: Record<IndexerHealthTone, string> = {
  ok: "text-[var(--scry-ink2)]",
  slow: "text-[var(--scry-ink2)]",
  partial: "text-[var(--scry-warning-text)]",
  failed: "text-[var(--scry-danger-text-soft)]",
  skipped: "text-[var(--scry-muted3)]",
  pending: "text-[var(--scry-muted3)]",
  cooling: "text-[var(--scry-muted3)]",
};

type BadgeTone = "neutral" | "accent" | "success" | "warning";

const BADGE_TONE_CLASS: Record<BadgeTone, string> = {
  neutral:
    "bg-[var(--scry-chip)] border-[var(--scry-border2)] text-[var(--scry-text4)]",
  accent:
    "bg-[rgba(var(--scry-accent-rgb),0.13)] border-[rgba(var(--scry-accent-rgb),0.3)] text-[var(--scry-accent-text)]",
  success:
    "bg-[var(--scry-success-bg)] border-[var(--scry-success-border)] text-[var(--scry-success-text-soft)]",
  warning:
    "bg-[var(--scry-warning-bg)] border-[var(--scry-warning-border)] text-[var(--scry-warning-text)]",
};

/** Refine-rail group heading; the filter-panel label treatment. */
const RAIL_HEADING_CLASS =
  "mb-1.5 px-2 text-xs font-bold uppercase tracking-[0.05em] text-[var(--scry-muted2)]";

const RESULT_GRID_CLASS =
  "grid grid-cols-[34px_minmax(0,1fr)] items-center gap-2.5 px-4 sm:grid-cols-[34px_minmax(0,1fr)_140px_92px_80px_112px_112px]";
/** Below `sm` a result's values stack under its title, each beside its name. */
const RESULT_VALUE_CELL_CLASS = cn(
  STACKED_CELL_CLASS,
  "max-sm:col-start-2 max-sm:py-0",
);

/** At most three badges per row; the rest live in the expanded detail. */
const MAX_ROW_BADGES = 3;

function ReleaseBadge({ text, tone }: { text: string; tone: BadgeTone }) {
  return (
    <span
      className={cn(
        "rounded-[5px] border px-[7px] py-px text-[10.5px] max-sm:text-[11px] font-semibold",
        BADGE_TONE_CLASS[tone],
      )}
    >
      {text}
    </span>
  );
}

const PROTOCOL_LABEL_KEYS: Record<ReleaseProtocol, string> = {
  usenet: "indexerSearch.protocol.nzb",
  torrent: "indexerSearch.protocol.torrent",
  http: "indexerSearch.protocol.http",
};

function ProtocolBadge({ release }: { release: Release }) {
  const t = useTranslate();
  const protocol = releaseProtocol(release);
  if (!protocol) {
    return null;
  }
  return (
    <span
      className={cn(
        "shrink-0 rounded-[5px] border px-1.5 py-px text-[9.5px] max-sm:text-[11px] font-extrabold tracking-[0.04em]",
        protocol === "usenet"
          ? "border-[rgba(var(--scry-accent-rgb),0.32)] bg-[rgba(var(--scry-accent-rgb),0.14)] text-[var(--scry-accent-text)]"
          : "border-[var(--scry-info-border)] bg-[var(--scry-info-bg)] text-[var(--scry-info-text-soft)]",
      )}
    >
      {t(PROTOCOL_LABEL_KEYS[protocol])}
    </span>
  );
}

function useReleaseBadges(
  release: Release,
): { text: string; tone: BadgeTone }[] {
  const t = useTranslate();
  const badges: { text: string; tone: BadgeTone }[] = [];
  const parsed = release.parsedRelease;
  if (parsed?.quality) {
    badges.push({ text: parsed.quality, tone: "accent" });
  }
  if (parsed?.isRemux) {
    badges.push({ text: "REMUX", tone: "neutral" });
  } else if (parsed?.source) {
    badges.push({ text: parsed.source, tone: "neutral" });
  }
  if (parsed?.isDolbyVision) {
    badges.push({ text: t("indexerSearch.facet.dolbyVision"), tone: "accent" });
  } else if (parsed?.detectedHdr) {
    badges.push({ text: t("indexerSearch.facet.hdr"), tone: "accent" });
  }
  if (parsed?.isAtmos) {
    badges.push({ text: t("indexerSearch.facet.atmos"), tone: "neutral" });
  }
  if (release.freeleech === true) {
    badges.push({ text: t("indexerSearch.facet.freeleech"), tone: "success" });
  }
  if (release.uploadVolumeFactor != null && release.uploadVolumeFactor > 1) {
    badges.push({
      text: t("indexerSearch.facet.uploadFactor", {
        factor: release.uploadVolumeFactor,
      }),
      tone: "success",
    });
  }
  if (parsed?.isProperUpload) {
    badges.push({ text: t("indexerSearch.facet.proper"), tone: "warning" });
  }
  return badges.slice(0, MAX_ROW_BADGES);
}

function AdvancedField({
  id,
  labelKey,
  unitKey,
  value,
  onChange,
  ...bounds
}: {
  id: string;
  labelKey: string;
  unitKey?: string;
  value: string;
  onChange: (value: string) => void;
  min?: number;
  max?: number;
  placeholder?: string;
}) {
  const t = useTranslate();
  return (
    <div className="min-w-0">
      <label
        htmlFor={id}
        className="mb-1.5 block text-[11px] font-bold uppercase tracking-[0.05em] text-[var(--scry-faint2)]"
      >
        {t(labelKey)}
      </label>
      <div
        data-slot="input-group"
        className="flex h-[38px] pointer-coarse:h-[42px] items-center gap-2 rounded-[9px] border border-[var(--scry-border2)] bg-well px-3"
      >
        <Input
          id={id}
          type="number"
          inputMode="numeric"
          min={0}
          {...bounds}
          value={value}
          onChange={(event) => onChange(event.target.value)}
          className="h-auto pointer-coarse:h-full w-full border-0 bg-transparent p-0 text-[13px] tabular-nums shadow-none focus-visible:ring-0"
        />
        {unitKey ? (
          <span className="shrink-0 text-[11px] text-[var(--scry-faint3)]">
            {t(unitKey)}
          </span>
        ) : null}
      </div>
    </div>
  );
}

function QueryCard({
  query,
  onQueryChange,
  indexerOptions,
  selectedIndexerIds,
  onSelectedIndexerIdsChange,
  categories,
  onCategoriesChange,
  advancedOpen,
  onAdvancedOpenChange,
  advanced,
  onAdvancedChange,
  savedSearchLabels,
  onSaveSearch,
  onApplySavedSearch,
  onRemoveSavedSearch,
  onSearch,
  onCancelSearch,
  searching,
  footer,
}: { footer?: ReactNode } & Pick<
  SettingsIndexerSearchSectionProps,
  | "query"
  | "onQueryChange"
  | "indexerOptions"
  | "selectedIndexerIds"
  | "onSelectedIndexerIdsChange"
  | "categories"
  | "onCategoriesChange"
  | "advancedOpen"
  | "onAdvancedOpenChange"
  | "advanced"
  | "onAdvancedChange"
  | "savedSearchLabels"
  | "onSaveSearch"
  | "onApplySavedSearch"
  | "onRemoveSavedSearch"
  | "onSearch"
  | "onCancelSearch"
  | "searching"
>) {
  const t = useTranslate();
  const chipClassName =
    "flex h-8 items-center gap-2 whitespace-nowrap rounded-[8px] border border-[var(--scry-border2)] bg-[var(--scry-chip2)] px-3 text-[12.5px] text-[var(--scry-text3)] transition hover:bg-[var(--scry-hover)]";
  const indexerChipLabel =
    selectedIndexerIds.length === 0
      ? t("indexerSearch.scope.indexersAll", { count: indexerOptions.length })
      : t("indexerSearch.scope.indexersSome", {
          count: selectedIndexerIds.length,
        });

  return (
    <div className="mb-3.5 rounded-[14px] border border-[var(--scry-border2)] bg-[var(--scry-surf)] p-4 max-sm:p-3">
      <div className="flex flex-wrap items-center gap-2.5">
        <div
          data-slot="input-group"
          className="flex h-[46px] min-w-[280px] flex-1 items-center gap-2.5 rounded-[11px] border border-[var(--scry-baccent)] bg-well px-3.5 shadow-[0_0_0_3px_rgba(var(--scry-accent-rgb),0.10)]"
        >
          <Search className="h-[17px] w-[17px] shrink-0 text-[var(--scry-accent-text)]" />
          <Input
            id="indexer-search-query"
            value={query}
            placeholder={t("indexerSearch.queryPlaceholder")}
            onChange={(event) => onQueryChange(event.target.value)}
            onKeyDown={(event) => {
              if (event.key === "Enter") {
                event.preventDefault();
                onSearch();
              }
            }}
            className="h-auto pointer-coarse:h-full w-full border-0 bg-transparent p-0 text-[14.5px] text-[var(--scry-ink2)] shadow-none focus-visible:ring-0"
          />
          {query ? (
            <IconButton
              id="indexer-search-query-clear"
              label={t("label.clear")}
              tone="neutral"
              className="h-[22px] w-[22px] rounded-[6px]"
              onClick={() => onQueryChange("")}
            >
              <Eraser className="h-3 w-3" />
            </IconButton>
          ) : null}
        </div>
        {searching ? (
          <Button
            id="indexer-search-cancel"
            type="button"
            variant="outline"
            onClick={onCancelSearch}
            className="h-[46px] rounded-[11px] px-5 text-[13.5px]"
          >
            {t("label.cancel")}
          </Button>
        ) : (
          <Button
            id="indexer-search-run"
            type="button"
            disabled={query.trim().length === 0}
            onClick={onSearch}
            className="h-[46px] rounded-[11px] border-0 bg-[linear-gradient(135deg,var(--scry-accent),var(--scry-accent2))] px-[22px] text-[13.5px] font-semibold text-primary-foreground hover:opacity-90"
          >
            <Search className="h-4 w-4" />
            {t("label.search")}
          </Button>
        )}
      </div>

      <div className="mt-3 flex flex-wrap items-center gap-2 pointer-coarse:gap-y-3">
        <MultiSelectDropdown
          id="indexer-search-scope-indexers"
          size="compact"
          chrome="toolbar"
          ariaLabel={t("indexerSearch.scope.indexers")}
          className="h-8 w-auto min-w-[210px] rounded-[8px] bg-[var(--scry-chip2)]"
          options={indexerOptions.map((option) => ({
            value: option.id,
            label: option.name,
            id: selectorId("indexer-search-scope-indexer", option.name),
          }))}
          selectedValues={selectedIndexerIds}
          onSelectedValuesChange={onSelectedIndexerIdsChange}
          allOption={{
            id: "indexer-search-scope-indexers-all",
            label: t("indexerSearch.scope.indexersAllOption"),
            selected: selectedIndexerIds.length === 0,
            onSelect: () => onSelectedIndexerIdsChange([]),
          }}
          triggerLabel={
            <span className="flex items-center gap-2">
              <Database className="h-3.5 w-3.5 text-[var(--scry-faint)]" />
              <span className="text-[var(--scry-faint2)]">
                {t("indexerSearch.scope.indexers")}
              </span>
              {indexerChipLabel}
            </span>
          }
        />
        <div className="flex h-8 w-[240px] max-w-full [&>div>button]:h-8 [&>div>button]:py-0">
          <IndexerCategoryPicker
            triggerId="indexer-search-scope-categories"
            panelId="indexer-search-category-options"
            categoryIdPrefix="indexer-search-category"
            categoriesLabel={t("indexerSearch.scope.categories")}
            scope="RAW"
            value={categories.split(/[\s,]+/).filter(Boolean)}
            disabled={false}
            onChange={(values) => onCategoriesChange(values.join(","))}
          />
        </div>
        <div className="min-w-2 flex-1" />
        <button
          id="indexer-search-advanced-toggle"
          type="button"
          data-slot="button"
          data-variant="outline"
          aria-expanded={advancedOpen}
          onClick={() => onAdvancedOpenChange(!advancedOpen)}
          className={cn(
            chipClassName,
            "font-semibold",
            advancedOpen &&
              "border-[rgba(var(--scry-accent-rgb),0.34)] bg-[rgba(var(--scry-accent-rgb),0.16)] text-[var(--scry-accent-text)]",
          )}
        >
          <SlidersHorizontal className="h-3.5 w-3.5" />
          {t("indexerSearch.advanced")}
        </button>
        <Popover>
          <PopoverTrigger asChild>
            <button
              id="indexer-search-saved"
              type="button"
              data-slot="button"
              data-variant="outline"
              className={chipClassName}
            >
              <Bookmark className="h-3.5 w-3.5 text-[var(--scry-faint)]" />
              {t("indexerSearch.saveSearch")}
            </button>
          </PopoverTrigger>
          <PopoverContent align="end" className="w-[300px] space-y-2 p-3">
            <Button
              id="indexer-search-saved-add"
              type="button"
              variant="outline"
              size="sm"
              className="w-full"
              disabled={query.trim().length === 0}
              onClick={onSaveSearch}
            >
              <Bookmark className="h-3.5 w-3.5" />
              {t("indexerSearch.saveCurrentSearch")}
            </Button>
            {savedSearchLabels.length === 0 ? (
              <p className="text-[12px] text-[var(--scry-muted3)]">
                {t("indexerSearch.savedSearchesEmpty")}
              </p>
            ) : (
              <SavedSearchList
                labels={savedSearchLabels}
                onApply={onApplySavedSearch}
                onRemove={onRemoveSavedSearch}
              />
            )}
          </PopoverContent>
        </Popover>
      </div>

      {advancedOpen ? (
        <div className="mt-3.5 grid grid-cols-1 gap-3 border-t border-[var(--scry-line)] pt-3.5 sm:grid-cols-2 xl:grid-cols-5">
          <AdvancedField
            id="indexer-search-min-size"
            labelKey="indexerSearch.advanced.minSize"
            unitKey="indexerSearch.unit.gib"
            value={advanced.minSizeGiB}
            onChange={(value) =>
              onAdvancedChange({ ...advanced, minSizeGiB: value })
            }
          />
          <AdvancedField
            id="indexer-search-max-size"
            labelKey="indexerSearch.advanced.maxSize"
            unitKey="indexerSearch.unit.gib"
            value={advanced.maxSizeGiB}
            onChange={(value) =>
              onAdvancedChange({ ...advanced, maxSizeGiB: value })
            }
          />
          <AdvancedField
            id="indexer-search-min-seeders"
            labelKey="indexerSearch.advanced.minSeeders"
            value={advanced.minSeeders}
            onChange={(value) =>
              onAdvancedChange({ ...advanced, minSeeders: value })
            }
          />
          <AdvancedField
            id="indexer-search-max-age"
            labelKey="indexerSearch.advanced.maxAge"
            unitKey="indexerSearch.unit.days"
            value={advanced.maxAgeDays}
            onChange={(value) =>
              onAdvancedChange({ ...advanced, maxAgeDays: value })
            }
          />
          <AdvancedField
            id="indexer-search-limit"
            labelKey="indexerSearch.advanced.limit"
            unitKey="indexerSearch.unit.perIndexer"
            min={1}
            max={RAW_SEARCH_MAX_PAGE_SIZE}
            placeholder={String(RAW_SEARCH_DEFAULT_PAGE_SIZE)}
            value={advanced.limit}
            onChange={(value) =>
              onAdvancedChange({ ...advanced, limit: value })
            }
          />
        </div>
      ) : null}
      {footer}
    </div>
  );
}

/** Hover text for an indexer chip: why it was not asked, in the viewer's language. */
function indexerChipTitle(
  entry: InteractiveSearchIndexerProgress,
  t: ReturnType<typeof useTranslate>,
  dateTimeFormat: ReturnType<typeof useUiDateTimeFormat>,
): string | undefined {
  return indexerSkipReasonText(entry, t, (instant) =>
    formatUiDateTime(instant, dateTimeFormat),
  );
}

function HealthLine({
  indexers,
  matchedCount,
  onToggleFacet,
  selectedFacets,
  onRetryFailed,
  searching,
}: Pick<
  SettingsIndexerSearchSectionProps,
  | "indexers"
  | "matchedCount"
  | "onToggleFacet"
  | "selectedFacets"
  | "onRetryFailed"
  | "searching"
>) {
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const summary = summarizeIndexerHealth(indexers);
  const hasFailures = summary.failedIndexerIds.length > 0;

  return (
    <div className="mt-3.5 flex flex-wrap items-center gap-3 border-t border-[var(--scry-line)] px-0.5 pt-3">
      <span className="flex items-center gap-1.5 whitespace-nowrap text-[12.5px] text-[var(--scry-muted2)]">
        <Activity className="h-3.5 w-3.5 text-[var(--scry-success-text-soft)]" />
        <strong className="font-semibold text-[var(--scry-ink2)]">
          {t("indexerSearch.health.releases", { count: matchedCount })}
        </strong>
        <span>·</span>
        <span id="indexer-search-health-indexers">
          {t("indexerSearch.health.indexers", {
            answered: summary.answered,
            total: summary.total,
          })}
        </span>
        {summary.elapsedMs > 0 ? (
          <>
            <span>·</span>
            <span className="tabular-nums">
              {t("indexerSearch.health.elapsed", {
                seconds: (summary.elapsedMs / 1000).toFixed(1),
              })}
            </span>
          </>
        ) : null}
        {summary.pending > 0 ? (
          <>
            <span>·</span>
            <span
              id="indexer-search-health-pending"
              className="text-[var(--scry-warning-text)]"
            >
              {t("indexerSearch.health.stillSearching", {
                count: summary.pending,
                total: summary.total,
              })}
            </span>
          </>
        ) : null}
      </span>
      <span className="h-3 w-px bg-[var(--scry-border2)]" />
      <div className="flex min-w-0 flex-1 flex-wrap items-center gap-3">
        {indexers.map((entry) => {
          const tone = indexerHealthTone(entry);
          const facetKey = `indexer:${entry.name}`;
          const active = selectedFacets.includes(facetKey);
          return (
            <button
              key={entry.indexerId}
              id={selectorId("indexer-search-health", entry.name)}
              data-health-state={tone}
              data-indexer-status={entry.status}
              data-result-count={entry.resultCount}
              type="button"
              title={
                [
                  indexerChipTitle(entry, t, dateTimeFormat),
                  indexerCapsDiagnostic(entry, t),
                ]
                  .filter(Boolean)
                  .join(" · ") || undefined
              }
              aria-pressed={active}
              onClick={() => onToggleFacet(facetKey)}
              className={cn(
                "flex items-center gap-1.5 whitespace-nowrap rounded-[6px] px-1 py-0.5 text-[11.5px] text-[var(--scry-faint)] transition hover:bg-[var(--scry-hover)]",
                active && "bg-[rgba(var(--scry-accent-rgb),0.12)]",
              )}
            >
              <span
                className={cn(
                  "h-1.5 w-1.5 shrink-0 rounded-full",
                  HEALTH_DOT_CLASS[tone],
                )}
              />
              {entry.name}
              <span className={cn("tabular-nums", HEALTH_COUNT_CLASS[tone])}>
                {tone === "partial"
                  ? t("indexerSearch.health.partial", {
                      count: entry.resultCount,
                    })
                  : tone === "cooling"
                    ? t("indexerSearch.health.coolingDown")
                    : tone === "failed"
                      ? t("indexerSearch.health.failed")
                      : tone === "skipped"
                        ? t("indexerSearch.health.skipped")
                        : tone === "pending"
                          ? "…"
                          : entry.resultCount}
              </span>
            </button>
          );
        })}
      </div>
      {hasFailures && !searching ? (
        <button
          id="indexer-search-retry-failed"
          type="button"
          onClick={onRetryFailed}
          className="touch-target flex items-center gap-1.5 whitespace-nowrap text-[11.5px] font-semibold text-[var(--scry-accent-text)] hover:underline"
        >
          <RotateCcw className="h-3 w-3" />
          {t("indexerSearch.health.retryFailed")}
        </button>
      ) : null}
    </div>
  );
}

function RefineRail({
  facetGroups,
  selectedFacets,
  onToggleFacet,
  onResetRefine,
  sizeBoundsGiB,
  sizeRangeGiB,
  onSizeRangeChange,
}: Pick<
  SettingsIndexerSearchSectionProps,
  | "facetGroups"
  | "selectedFacets"
  | "onToggleFacet"
  | "onResetRefine"
  | "sizeBoundsGiB"
  | "sizeRangeGiB"
  | "onSizeRangeChange"
>) {
  const t = useTranslate();
  const [low, high] = sizeRangeGiB ?? sizeBoundsGiB ?? [0, 0];

  return (
    <aside className="w-full shrink-0 self-start rounded-[14px] border border-[var(--scry-border)] bg-[var(--scry-surf)] lg:sticky lg:top-0 lg:w-[232px]">
      <div className="flex items-center justify-between gap-3 border-b border-[var(--scry-border)] px-4 py-3">
        <span className="flex min-w-0 items-center gap-2 text-sm font-semibold text-[var(--scry-ink2)]">
          <Funnel
            className="h-3.5 w-3.5 shrink-0 text-[var(--scry-accent-text)]"
            aria-hidden="true"
          />
          {t("indexerSearch.refine.title")}
        </span>
        <Button
          id="indexer-search-refine-reset"
          type="button"
          variant="link"
          size="xs"
          className="h-auto px-0"
          onClick={onResetRefine}
        >
          {t("indexerSearch.refine.reset")}
        </Button>
      </div>
      <div className="divide-y divide-[var(--scry-line)]">
        {facetGroups.map((group) => {
          const headingId = selectorId("indexer-search-facet-group", group.key);
          return (
            <div
              key={group.key}
              role="group"
              aria-labelledby={headingId}
              className="px-2 py-3"
            >
              <div id={headingId} className={RAIL_HEADING_CLASS}>
                {t(group.labelKey)}
              </div>
              <div className="flex flex-col gap-0.5">
                {group.items.map((item) => {
                  const checked = selectedFacets.includes(item.key);
                  const empty = item.count === 0 && !checked;
                  return (
                    <CheckboxField
                      key={item.key}
                      id={selectorId(
                        "indexer-search-facet",
                        group.key,
                        item.value,
                      )}
                      size="compact"
                      checked={checked}
                      onCheckedChange={() => onToggleFacet(item.key)}
                      className="w-full items-center gap-2 rounded-[8px] px-2 py-1.5 transition-colors hover:bg-[var(--scry-hover)]"
                      checkboxClassName="mt-0"
                      labelClassName={cn(
                        "block min-w-0 flex-1 truncate font-normal",
                        empty
                          ? "text-[var(--scry-muted3)]"
                          : "text-[var(--scry-ink2)]",
                      )}
                      label={item.labelKey ? t(item.labelKey) : item.label}
                      labelAccessory={
                        <span
                          className={cn(
                            "shrink-0 text-xs tabular-nums",
                            empty
                              ? "text-[var(--scry-faint4)]"
                              : "text-[var(--scry-faint)]",
                          )}
                        >
                          {item.count}
                        </span>
                      }
                    />
                  );
                })}
              </div>
            </div>
          );
        })}
        {sizeBoundsGiB ? (
          <div className="px-4 pb-4 pt-3">
            <div className="mb-2 flex items-center justify-between gap-2">
              <span className={cn(RAIL_HEADING_CLASS, "mb-0 px-0")}>
                {t("indexerSearch.facet.size")}
              </span>
              <span className="text-xs tabular-nums text-[var(--scry-faint)]">
                {t("indexerSearch.sizeRange", {
                  min: low.toFixed(1),
                  max: high.toFixed(1),
                })}
              </span>
            </div>
            <RangeSlider
              min={sizeBoundsGiB[0]}
              max={sizeBoundsGiB[1]}
              step={0.1}
              value={[low, high]}
              onValueChange={onSizeRangeChange}
              lowThumb={{
                id: "indexer-search-size-min",
                ariaLabel: t("indexerSearch.advanced.minSize"),
              }}
              highThumb={{
                id: "indexer-search-size-max",
                ariaLabel: t("indexerSearch.advanced.maxSize"),
              }}
            />
          </div>
        ) : null}
      </div>
    </aside>
  );
}

/** Tracker facts shown only when the indexer reported them. */
function torrentDetailFields(
  release: Release,
  t: ReturnType<typeof useTranslate>,
): { key: string; label: string; value: string }[] {
  const fields: { key: string; label: string; value: string }[] = [];
  if (release.leechers != null) {
    fields.push({
      key: "leechers",
      label: t("indexerSearch.detail.leechers"),
      value: String(release.leechers),
    });
  }
  if (
    release.downloadVolumeFactor != null ||
    release.uploadVolumeFactor != null
  ) {
    fields.push({
      key: "volumeFactors",
      label: t("indexerSearch.detail.volumeFactors"),
      value: `${release.downloadVolumeFactor ?? 1}× / ${release.uploadVolumeFactor ?? 1}×`,
    });
  }
  if (release.minimumSeedRatio != null) {
    fields.push({
      key: "minimumSeedRatio",
      label: t("indexerSearch.detail.minimumSeedRatio"),
      value: String(release.minimumSeedRatio),
    });
  }
  const minutes = release.minimumSeedTimeMinutes;
  if (minutes != null) {
    fields.push({
      key: "minimumSeedTime",
      label: t("indexerSearch.detail.minimumSeedTime"),
      value:
        minutes > 0 && minutes % 1440 === 0
          ? t("indexerSearch.age.days", { count: minutes / 1440 })
          : t("indexerSearch.age.hours", {
              count: Math.round(minutes / 6) / 10,
            }),
    });
  }
  return fields;
}

function ReleaseDetail({ release }: { release: Release }) {
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const fields = [
    {
      key: "publishedAt",
      label: t("indexerSearch.detail.publishDate"),
      value: formatUiDateTime(release.publishedAt, dateTimeFormat, {
        fallback: t("indexerSearch.detail.notAvailable"),
      }),
    },
    {
      key: "releaseGroup",
      label: t("indexerSearch.detail.releaseGroup"),
      value:
        release.parsedRelease?.releaseGroup ??
        t("indexerSearch.detail.notAvailable"),
    },
    ...torrentDetailFields(release, t),
  ];

  return (
    <div className="border-b border-[var(--scry-border)] bg-[var(--scry-inset)] py-[18px] pl-4 pr-4 md:pl-[52px]">
      <div className="mb-3 text-[10.5px] max-sm:text-[11px] font-bold uppercase tracking-[0.06em] text-[var(--scry-faint2)]">
        {t("indexerSearch.detail.title")}
      </div>
      <div className="grid grid-cols-[repeat(auto-fit,minmax(180px,1fr))] gap-x-7 gap-y-2">
        {fields.map((field) => (
          <div
            key={field.key}
            className="flex min-w-0 flex-col gap-1 border-b border-[var(--scry-line2)] py-1.5"
          >
            <span className="text-[11px] text-[var(--scry-faint)]">
              {field.label}
            </span>
            <span className="truncate text-[12.5px] tabular-nums text-[var(--scry-text2)]">
              {field.value}
            </span>
          </div>
        ))}
      </div>
      {release.link ? (
        <a
          id={selectorId(
            "indexer-search-open",
            release.source ?? "indexer",
            release.title,
          )}
          href={release.link}
          target="_blank"
          rel="noreferrer noopener"
          className="mt-2.5 inline-flex items-center gap-1.5 text-[11.5px] font-semibold text-[var(--scry-accent-text)] hover:underline"
        >
          <ExternalLink className="h-3 w-3" />
          {t("indexerSearch.detail.openOnIndexer")}
        </a>
      ) : null}
    </div>
  );
}

const savedSearchId = (_label: string, index: number) => String(index);

/** The saved searches, in a popover that holds their menu so it stays open. */
function SavedSearchList({
  labels,
  onApply,
  onRemove,
}: {
  labels: readonly string[];
  onApply: (index: number) => void;
  onRemove: (index: number) => void;
}) {
  const t = useTranslate();
  const itemMenu = useItemMenu();
  const menuGesture = useRecordMenuGesture({
    menu: itemMenu,
    records: labels,
    recordId: savedSearchId,
    contents: (label, index) => ({
      name: label,
      entries: joinMenuGroups([
        openMenuEntries(t, false, () => onApply(index)),
        [
          {
            kind: "action",
            id: "remove",
            label: t("label.remove"),
            icon: X,
            tone: "danger",
            onSelect: () => onRemove(index),
          },
        ],
      ]),
    }),
  });
  return (
    <>
      <ul className="space-y-1" {...menuGesture}>
        {labels.map((label, index) => (
          <li
            key={`${index}:${label}`}
            {...recordMenuItem(savedSearchId(label, index))}
            className={cn("flex items-center gap-1", RECORD_MENU_CLASS)}
          >
            <button
              id={selectorId("indexer-search-saved-apply", label)}
              type="button"
              onClick={() => onApply(index)}
              className="min-w-0 flex-1 truncate rounded-[7px] px-2 py-1 text-left text-[12.5px] text-[var(--scry-text3)] hover:bg-[var(--scry-hover)]"
            >
              {label}
            </button>
            <IconButton
              id={selectorId("indexer-search-saved-remove", label)}
              label={t("label.remove")}
              tone="neutral"
              className="h-7 w-7"
              onClick={() => onRemove(index)}
            >
              <X className="h-3.5 w-3.5" />
            </IconButton>
          </li>
        ))}
      </ul>
      {itemMenu.element}
    </>
  );
}

function ReleaseRow({
  release,
  selected,
  expanded,
  nowMs,
  onToggleRow,
  onToggleExpanded,
  onGrab,
  onDownload,
  downloading,
}: {
  release: Release;
  selected: boolean;
  expanded: boolean;
  nowMs: number;
  onToggleRow: (release: Release) => void;
  onToggleExpanded: (release: Release) => void;
  onGrab: (releases: Release[]) => void;
  onDownload: (releases: Release[]) => void;
  downloading: boolean;
}) {
  const t = useTranslate();
  const badges = useReleaseBadges(release);
  const downloadable = isDownloadableRelease(release);
  const age = formatReleaseAge(releaseAgeMs(release, nowMs));
  const peers =
    release.seeders != null
      ? `${release.seeders} / ${release.peers ?? 0}`
      : release.grabs != null
        ? t("indexerSearch.row.grabs", { count: release.grabs })
        : "—";

  return (
    <div role="rowgroup">
      <div
        role="row"
        id={indexerSearchResultRowId(release)}
        data-ui="indexer-search-row"
        {...recordMenuItem(indexerSearchRowKey(release))}
        className={cn(
          RESULT_GRID_CLASS,
          "border-b border-l-2 border-b-[var(--scry-line2)] border-l-transparent py-3 hover:bg-[var(--scry-rowHover)]",
          RECORD_MENU_CLASS,
          selected &&
            "border-l-[var(--scry-accent)] bg-[rgba(var(--scry-accent-rgb),0.07)]",
        )}
      >
        <div role="cell">
          <Checkbox
            id={indexerSearchResultSelectId(release)}
            size="table"
            aria-label={t("indexerSearch.row.select")}
            checked={selected}
            onCheckedChange={() => onToggleRow(release)}
          />
        </div>
        <div role="cell" className="min-w-0">
          <div className="flex min-w-0 items-center gap-2">
            <ProtocolBadge release={release} />
            <button
              type="button"
              onClick={() => onToggleExpanded(release)}
              className="touch-target min-w-0 whitespace-normal [overflow-wrap:anywhere] text-left text-[13.5px] font-semibold text-[var(--scry-ink3)] hover:underline"
            >
              {release.title}
            </button>
          </div>
          {badges.length > 0 ? (
            <div className="mt-1.5 flex flex-wrap items-center gap-1.5">
              {badges.map((badge) => (
                <ReleaseBadge
                  key={badge.text}
                  text={badge.text}
                  tone={badge.tone}
                />
              ))}
            </div>
          ) : null}
        </div>
        <div
          role="cell"
          data-label={t("indexerSearch.column.indexer")}
          className={cn(
            RESULT_VALUE_CELL_CLASS,
            "min-w-0 text-[12.5px] text-[var(--scry-text2)] sm:truncate",
          )}
        >
          {release.source ?? "—"}
        </div>
        <span
          role="cell"
          data-label={t("indexerSearch.column.size")}
          className={cn(
            RESULT_VALUE_CELL_CLASS,
            "text-right text-[13px] font-semibold tabular-nums text-[var(--scry-ink3)]",
          )}
        >
          {formatReleaseSize(release.sizeBytes)}
        </span>
        <span
          role="cell"
          data-label={t("indexerSearch.column.age")}
          className={cn(
            RESULT_VALUE_CELL_CLASS,
            "text-right text-[12.5px] tabular-nums text-[var(--scry-muted2)]",
          )}
        >
          {age ? t(age.unitKey, { count: age.value }) : "—"}
        </span>
        <span
          role="cell"
          data-label={t("indexerSearch.column.peers")}
          className={cn(
            RESULT_VALUE_CELL_CLASS,
            "text-right text-[12.5px] tabular-nums text-[var(--scry-muted2)]",
          )}
          title={
            release.seeders != null && release.leechers != null
              ? t("indexerSearch.row.swarm", {
                  seeders: release.seeders,
                  leechers: release.leechers,
                  peers: release.peers ?? release.seeders + release.leechers,
                })
              : undefined
          }
        >
          {peers}
        </span>
        <div
          role="cell"
          className="flex gap-1.5 max-sm:col-start-2 sm:justify-end"
        >
          <IconButton
            id={indexerSearchResultGrabId(release)}
            label={t("indexerSearch.row.grab")}
            tone="enabled"
            className="h-10 w-10 sm:h-[29px] sm:w-[29px]"
            onClick={() => onGrab([release])}
          >
            <Download className="h-3.5 w-3.5" />
          </IconButton>
          <IconButton
            id={indexerSearchResultDownloadId(release)}
            label={t("indexerSearch.row.download")}
            title={
              downloadable
                ? t("indexerSearch.row.download")
                : t("indexerSearch.download.unavailable")
            }
            tone="neutral"
            className="h-10 w-10 sm:h-[29px] sm:w-[29px]"
            disabled={!downloadable || downloading}
            onClick={() => onDownload([release])}
          >
            <FileDown className="h-3.5 w-3.5" />
          </IconButton>
          <IconButton
            id={indexerSearchResultExpandId(release)}
            label={
              expanded
                ? t("indexerSearch.row.collapse")
                : t("indexerSearch.row.expand")
            }
            tone="neutral"
            aria-expanded={expanded}
            className="h-10 w-10 sm:h-[29px] sm:w-[29px]"
            onClick={() => onToggleExpanded(release)}
          >
            <ChevronDown
              className={cn("h-3.5 w-3.5 transition", expanded && "rotate-180")}
            />
          </IconButton>
        </div>
      </div>
      {expanded ? (
        <div role="row">
          <div role="cell" aria-colspan={7}>
            <ReleaseDetail release={release} />
          </div>
        </div>
      ) : null}
    </div>
  );
}

export function SettingsIndexerSearchSection(
  props: SettingsIndexerSearchSectionProps,
) {
  const t = useTranslate();
  const {
    hasSearched,
    searching,
    indexers,
    rows,
    sort,
    onSortChange,
    nowMs,
    selectedRowKeys,
    onToggleRow,
    expandedRowKey,
    onToggleExpanded,
    onGrab,
    onDownload,
    downloading,
  } = props;

  const selectedKeys = new Set(selectedRowKeys);
  const selectedReleases = rows.filter((release) =>
    selectedKeys.has(indexerSearchRowKey(release)),
  );
  const hasSelection = selectedReleases.length > 0;
  // Magnet-only rows have no file, so the count the button shows is the number
  // of files the operator would actually get, not the number selected.
  const downloadableSelection = downloadableReleases(selectedReleases);

  const itemMenu = useItemMenu();
  const menuGesture = useRecordMenuGesture({
    menu: itemMenu,
    records: rows,
    recordId: indexerSearchRowKey,
    contents: (release) => {
      const key = indexerSearchRowKey(release);
      const selected = selectedKeys.has(key);
      const expanded = expandedRowKey === key;
      const select = [
        selectMenuEntry(t, selected, false, () => onToggleRow(release)),
      ];
      if (selected) {
        const selectionActions: ItemMenuEntry[] = [
          {
            kind: "action",
            id: "download-selected",
            label: t("indexerSearch.footer.downloadSelected", {
              count: downloadableSelection.length,
            }),
            icon: FileDown,
            disabled: downloadableSelection.length === 0 || downloading,
            onSelect: () => onDownload(downloadableSelection),
          },
          {
            kind: "action",
            id: "grab-selected",
            label: t("indexerSearch.footer.grabSelected"),
            icon: Download,
            onSelect: () => onGrab(selectedReleases),
          },
        ];
        return {
          name: release.title,
          heading: t("indexerSearch.footer.selected", {
            count: selectedReleases.length,
          }),
          entries: joinMenuGroups([selectionActions, select]),
        };
      }
      const detail: ItemMenuEntry = {
        kind: "action",
        id: expanded ? "collapse" : "expand",
        label: t(
          expanded ? "indexerSearch.row.collapse" : "indexerSearch.row.expand",
        ),
        icon: ChevronDown,
        onSelect: () => onToggleExpanded(release),
      };
      if (hasSelection) {
        return { name: release.title, entries: [detail, ...select] };
      }
      const actions: ItemMenuEntry[] = [
        {
          kind: "action",
          id: "grab",
          label: t("indexerSearch.row.grab"),
          icon: Download,
          onSelect: () => onGrab([release]),
        },
        {
          kind: "action",
          id: "download",
          label: t("indexerSearch.row.download"),
          icon: FileDown,
          disabled: !isDownloadableRelease(release) || downloading,
          onSelect: () => onDownload([release]),
        },
        detail,
      ];
      return {
        name: release.title,
        entries: joinMenuGroups([actions, select]),
      };
    },
  });

  return (
    <div className="w-full min-w-0 max-w-full">
      <QueryCard
        {...props}
        footer={hasSearched ? <HealthLine {...props} /> : null}
      />
      <div className="flex w-full min-w-0 max-w-full flex-col items-start gap-4 lg:flex-row">
        {hasSearched && props.facetGroups.length > 0 ? (
          <RefineRail {...props} />
        ) : null}
        <div className="w-full min-w-0 max-w-full flex-1 overflow-hidden rounded-[14px] border border-[var(--scry-border)] bg-[var(--scry-surf)]">
          <div className="flex flex-wrap items-center gap-3 border-b border-[var(--scry-border)] px-4 py-3">
            <span
              id="indexer-search-totals"
              className="text-[13px] text-[var(--scry-text3)]"
            >
              {t("indexerSearch.results.matched", { count: rows.length })}
            </span>
            {props.deadlineReached ? (
              <span
                id="indexer-search-page-pending"
                role="status"
                className="text-[13px] text-[var(--scry-warning-text)]"
              >
                {t("indexerSearch.page.pending")}
              </span>
            ) : null}
            <div className="min-w-2 flex-1" />
            {props.onNextPage ? (
              <Button
                id="indexer-search-next-page"
                variant="outline"
                size="sm"
                className="h-[34px]"
                disabled={searching || !props.hasNextPage}
                onClick={props.onNextPage}
              >
                {t("indexerSearch.page.next")}
              </Button>
            ) : null}
            <Select
              value={sort}
              onValueChange={(value) =>
                onSortChange(value as IndexerSearchSortKey)
              }
            >
              <SelectTrigger
                id="indexer-search-sort"
                size="compact"
                chrome="toolbar"
                aria-label={t("indexerSearch.sort.label")}
                className="h-[34px]"
              >
                <ArrowDownWideNarrow className="h-3.5 w-3.5 text-[var(--scry-faint)]" />
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {SORT_KEYS.map((option) => (
                  <SelectItem key={option} value={option}>
                    {t(`indexerSearch.column.${option.split("-")[0]}`)}{" "}
                    {option.endsWith("-desc") ? "↓" : "↑"}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
            {hasSearched ? (
              <p
                id="indexer-search-page-scope"
                className="basis-full text-[12px] text-[var(--scry-text3)]"
              >
                {t("indexerSearch.page.localSort")}
              </p>
            ) : null}
          </div>

          <div className="w-full min-w-0 max-w-full overflow-x-auto">
            <div role="table" className="sm:min-w-[1020px]" {...menuGesture}>
              <div
                role="row"
                className={cn(
                  RESULT_GRID_CLASS,
                  STACKED_HEADER_CLASS,
                  "border-b border-[var(--scry-border)] py-2.5 text-[10.5px] max-sm:text-[11px] font-bold uppercase tracking-[0.06em] text-[var(--scry-faint2)]",
                )}
              >
                <span role="columnheader" />
                {SORT_COLUMNS.map((column) => {
                  const active = sort.startsWith(`${column}-`);
                  const descending = sort.endsWith("-desc");
                  return (
                    <div
                      key={column}
                      role="columnheader"
                      aria-sort={
                        active
                          ? descending
                            ? "descending"
                            : "ascending"
                          : "none"
                      }
                      className={
                        column === "release" || column === "indexer"
                          ? ""
                          : "text-right"
                      }
                    >
                      <button
                        type="button"
                        className="uppercase hover:text-foreground"
                        onClick={() =>
                          onSortChange(
                            `${column}-${active && !descending ? "desc" : "asc"}`,
                          )
                        }
                      >
                        {t(`indexerSearch.column.${column}`)}{" "}
                        {active ? (descending ? "↓" : "↑") : "↕"}
                      </button>
                    </div>
                  );
                })}
                <span role="columnheader" className="text-right">
                  {t("label.actions")}
                </span>
              </div>
              {rows.map((release) => {
                const key = indexerSearchRowKey(release);
                return (
                  <ReleaseRow
                    key={key}
                    release={release}
                    selected={selectedKeys.has(key)}
                    expanded={expandedRowKey === key}
                    nowMs={nowMs}
                    onToggleRow={onToggleRow}
                    onToggleExpanded={onToggleExpanded}
                    onGrab={onGrab}
                    onDownload={onDownload}
                    downloading={downloading}
                  />
                );
              })}
              {rows.length === 0 ? (
                <p
                  id="indexer-search-empty"
                  className="px-4 py-10 text-center text-[13px] text-[var(--scry-muted3)]"
                >
                  {!hasSearched
                    ? t("indexerSearch.empty.prompt")
                    : searching || indexers.length === 0
                      ? t("indexerSearch.empty.searching")
                      : t("indexerSearch.empty.noResults")}
                </p>
              ) : null}
            </div>
          </div>

          <div
            className={cn(
              "flex flex-wrap items-center gap-3 border-t border-[var(--scry-border)] px-4 py-3",
              hasSelection
                ? "bg-[rgba(var(--scry-accent-rgb),0.09)]"
                : "bg-[var(--scry-surfD)]",
            )}
          >
            <span
              id="indexer-search-selection"
              className={cn(
                "text-[13px]",
                hasSelection
                  ? "text-[var(--scry-ink2)]"
                  : "text-[var(--scry-muted3)]",
              )}
            >
              <strong className="font-bold">
                {t("indexerSearch.footer.selected", {
                  count: selectedReleases.length,
                })}
              </strong>
              {hasSelection &&
                ` · ${formatReleaseSize(totalReleaseBytes(selectedReleases))}`}
            </span>
            <div className="min-w-2 flex-1" />
            <Button
              id="indexer-search-download-selected"
              type="button"
              variant="outline"
              size="sm"
              disabled={downloadableSelection.length === 0 || downloading}
              onClick={() => onDownload(downloadableSelection)}
            >
              <FileDown className="h-3.5 w-3.5" />
              {t("indexerSearch.footer.downloadSelected", {
                count: downloadableSelection.length,
              })}
            </Button>
            <Button
              id="indexer-search-grab-selected"
              type="button"
              variant="success"
              size="sm"
              disabled={!hasSelection}
              onClick={() => onGrab(selectedReleases)}
            >
              <Download className="h-3.5 w-3.5" />
              {t("indexerSearch.footer.grabSelected")}
            </Button>
          </div>
        </div>
      </div>
      {itemMenu.element}
    </div>
  );
}
