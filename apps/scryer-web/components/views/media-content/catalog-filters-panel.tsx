import * as React from "react";
import { PANEL_ICON_TILE_CLASS } from "@/lib/utils/panel-styles";
import {
  AlertTriangle,
  LibraryBig,
  CalendarDays,
  ChevronDown,
  ChevronUp,
  Film,
  Folder,
  PackageCheck,
  PackageOpen,
  PackageX,
  PanelRightClose,
  Search,
  SlidersHorizontal,
  Sparkles,
  Tag,
  TriangleAlert,
  RotateCcw,
} from "lucide-react";

import { IncludeExcludeField } from "@/components/common/filter-builder";
import { LibraryMultiSelect } from "@/components/common/library-multi-select";
import {
  UnderlineFilterButton,
  type UnderlineFilterButtonTone,
} from "@/components/common/underline-filter-button";
import type { Translate } from "@/components/root/types";
import { useTitleTagDefinitions } from "@/lib/hooks/use-title-tag-definitions";
import { availableTitleTagLabels } from "@/lib/utils/title-tags";
import { Input } from "@/components/ui/input";
import {
  MultiSelectDropdown,
  type MultiSelectGroup,
} from "@/components/ui/multi-select-dropdown";
import { useTranslate } from "@/lib/context/translate-context";
import type {
  LibraryRecord,
  TitleCatalogFilterOptionsRecord,
} from "@/lib/types";
import type { Facet } from "@/lib/types";
import {
  titleCatalogAdvancedFiltersActive,
  type TitleCatalogAdvancedFilters,
  type TitleCatalogPresence,
} from "@/lib/utils/title-catalog-query";
import { cn } from "@/lib/utils";
import { catalogFilterToggleId } from "@/lib/utils/dom-ids";

import { CatalogConditionSections } from "./catalog-condition-sections";
import {
  CatalogSavedFiltersBar,
  type CatalogSavedFiltersBinding,
} from "./catalog-saved-filters-bar";

import {
  hasActiveTitleQuickFilters,
  SPLIT_FILTER_GROUP_CLASS_NAME,
  splitFilterSegmentClassName,
  TitleQuickFilterBar,
  type TitleQuickFilterCounts,
  type TitleQuickFilters,
} from "./title-quick-filters";

const DEFAULT_MINIMUM_YEAR = 1900;
const FILTER_RANGE_CLASS_NAME =
  "h-1.5 w-full appearance-none rounded-full bg-transparent accent-[var(--scry-accent)] [&::-moz-range-progress]:h-1.5 [&::-moz-range-progress]:rounded-full [&::-moz-range-progress]:bg-transparent [&::-moz-range-thumb]:h-[15px] [&::-moz-range-thumb]:w-[15px] [&::-moz-range-thumb]:rounded-full [&::-moz-range-thumb]:border-0 [&::-moz-range-thumb]:bg-white [&::-moz-range-thumb]:shadow-[0_1px_5px_rgba(0,0,0,0.5)] [&::-moz-range-track]:h-1.5 [&::-moz-range-track]:rounded-full [&::-moz-range-track]:bg-transparent [&::-webkit-slider-runnable-track]:h-1.5 [&::-webkit-slider-runnable-track]:rounded-full [&::-webkit-slider-runnable-track]:bg-transparent [&::-webkit-slider-thumb]:mt-[-4.5px] [&::-webkit-slider-thumb]:h-[15px] [&::-webkit-slider-thumb]:w-[15px] [&::-webkit-slider-thumb]:appearance-none [&::-webkit-slider-thumb]:rounded-full [&::-webkit-slider-thumb]:bg-white [&::-webkit-slider-thumb]:shadow-[0_1px_5px_rgba(0,0,0,0.5)]";
const FILTER_RANGE_THUMB_POINTER_CLASS_NAME =
  "pointer-events-none [&::-moz-range-thumb]:pointer-events-auto [&::-webkit-slider-thumb]:pointer-events-auto";

type CatalogFiltersPanelProps = {
  libraries: LibraryRecord[];
  librariesLoading: boolean;
  selectedLibraryIds: string[];
  onSelectedLibraryIdsChange: (libraryIds: string[]) => void;
  filters: TitleCatalogAdvancedFilters;
  options: TitleCatalogFilterOptionsRecord;
  optionsError: boolean;
  onRetryOptions: () => void;
  onFiltersChange: (updates: Partial<TitleCatalogAdvancedFilters>) => void;
  searchValue: string;
  onSearchValueChange: (value: string) => void;
  onClear: () => void;
  quickFilters: TitleQuickFilters;
  quickFilterCounts?: TitleQuickFilterCounts;
  quickFilterView: "movies" | "series" | "anime";
  onToggleQuickMonitoring: (filter: "monitored" | "unmonitored") => void;
  onToggleQuickStatus: (filter: "continuing" | "ended") => void;
  onClearQuickFilters: () => void;
  onCollapse?: () => void;
  /** Saved filters for this catalog; absent where none can be saved. */
  savedFilters?: CatalogSavedFiltersBinding;
  className?: string;
};

function defaultMaximumYear() {
  return new Date().getFullYear() + 3;
}

type FileFilterSegment = {
  key: string;
  label: string;
  title: string;
  icon: React.ReactNode;
  count?: number;
  tone?: UnderlineFilterButtonTone;
  selected: boolean;
  toggle: () => void;
};

/**
 * The file filters as two rows of pairs.
 *
 * The first row is what is not all there, the second is what is. They are two
 * groups rather than one because a split control holds a pair, and these are not one
 * scale: the three presence states partition the catalogue while attention cuts
 * across them, so an operator can ask for "missing or partial, and broken" without
 * the control implying those are four points on one line.
 */
function fileFilterGroups({
  t,
  filters,
  counts,
  onFiltersChange,
}: {
  t: Translate;
  filters: TitleCatalogAdvancedFilters;
  counts?: TitleQuickFilterCounts;
  onFiltersChange: (updates: Partial<TitleCatalogAdvancedFilters>) => void;
}): { incomplete: FileFilterSegment[]; onDisk: FileFilterSegment[] } {
  const presenceSegment = (
    presence: TitleCatalogPresence,
    label: string,
    hint: string,
    icon: React.ReactNode,
    count: number | undefined,
  ): FileFilterSegment => {
    const selected = filters.presences.includes(presence);
    return {
      key: presence,
      label,
      title: hint,
      icon,
      count,
      selected,
      toggle: () =>
        onFiltersChange({
          presences: selected
            ? filters.presences.filter((candidate) => candidate !== presence)
            : [...filters.presences, presence],
        }),
    };
  };

  return {
    incomplete: [
      presenceSegment(
        "MISSING",
        t("title.catalogFilters.presenceMissing"),
        t("title.catalogFilters.presenceMissingHint"),
        <PackageX className="h-3.5 w-3.5" />,
        counts?.missing,
      ),
      presenceSegment(
        "PARTIAL",
        t("title.catalogFilters.presencePartial"),
        t("title.catalogFilters.presencePartialHint"),
        <PackageOpen className="h-3.5 w-3.5" />,
        counts?.partial,
      ),
    ],
    onDisk: [
      presenceSegment(
        "COMPLETE",
        t("title.catalogFilters.presenceComplete"),
        t("title.catalogFilters.presenceCompleteHint"),
        <PackageCheck className="h-3.5 w-3.5" />,
        counts?.complete,
      ),
      {
        key: "NEEDS_ATTENTION",
        label: t("title.catalogFilters.needsAttention"),
        title: t("title.catalogFilters.needsAttentionHint"),
        icon: <TriangleAlert className="h-3.5 w-3.5" />,
        count: counts?.needsAttention,
        tone: "danger" as const,
        selected: filters.needsAttention,
        toggle: () =>
          onFiltersChange({ needsAttention: !filters.needsAttention }),
      },
    ],
  };
}

function FilterLabel({
  children,
  icon,
}: {
  children: React.ReactNode;
  icon?: React.ReactNode;
}) {
  return (
    <div className="mb-2.5 flex items-center gap-1.5 text-xs font-bold uppercase tracking-[0.05em] text-[var(--scry-muted2)]">
      {icon}
      {children}
    </div>
  );
}

export function CatalogFiltersPanel({
  libraries,
  librariesLoading,
  selectedLibraryIds,
  onSelectedLibraryIdsChange,
  filters,
  options,
  optionsError,
  onRetryOptions,
  onFiltersChange,
  searchValue,
  onSearchValueChange,
  onClear,
  quickFilters,
  quickFilterCounts,
  quickFilterView,
  onToggleQuickMonitoring,
  onToggleQuickStatus,
  onClearQuickFilters,
  onCollapse,
  savedFilters,
  className,
}: CatalogFiltersPanelProps) {
  const t = useTranslate();
  const eligibleLibraryIds = React.useMemo(() => {
    const explicitLibraryIds = selectedLibraryIds.filter(Boolean);
    return new Set(
      explicitLibraryIds.length > 0
        ? explicitLibraryIds
        : libraries.map((library) => library.id),
    );
  }, [libraries, selectedLibraryIds]);
  const rootGroups = React.useMemo<MultiSelectGroup[]>(
    () =>
      libraries
        .filter((library) => eligibleLibraryIds.has(library.id))
        .map((library) => ({
          label: library.name,
          options: library.roots.map((root) => ({
            value: root.id,
            label: root.path,
            title: root.path,
          })),
        }))
        .filter((group) => group.options.length > 0),
    [eligibleLibraryIds, libraries],
  );
  const rootLabel =
    filters.rootFolderIds.length === 0
      ? t("title.catalogFilters.allRootFolders")
      : filters.rootFolderIds.length === 1
        ? (rootGroups
            .flatMap((group) => group.options)
            .find((option) => option.value === filters.rootFolderIds[0])
            ?.label ?? t("title.rootFolder"))
        : t("title.catalogFilters.selectedCount", {
            count: filters.rootFolderIds.length,
          });
  const facet: Facet =
    quickFilterView === "movies"
      ? "MOVIE"
      : quickFilterView === "anime"
        ? "ANIME"
        : "SERIES";
  const genreOptions = React.useMemo(
    () =>
      options.genres.map((option) => ({
        code: option.key,
        name: option.name,
        nativeName: option.name,
      })),
    [options.genres],
  );
  const themeOptions = React.useMemo(
    () =>
      options.themes.map((option) => ({
        code: option.key,
        name: option.name,
        nativeName: option.name,
      })),
    [options.themes],
  );
  const handleRootFolderChange = React.useCallback(
    (rootFolderIds: string[]) => onFiltersChange({ rootFolderIds }),
    [onFiltersChange],
  );
  const handleGenreChange = React.useCallback(
    (genreTagKeys: string[], excludeGenreTagKeys: string[]) =>
      onFiltersChange({ genreTagKeys, excludeGenreTagKeys }),
    [onFiltersChange],
  );
  const handleThemeChange = React.useCallback(
    (themeTagKeys: string[], excludeThemeTagKeys: string[]) =>
      onFiltersChange({ themeTagKeys, excludeThemeTagKeys }),
    [onFiltersChange],
  );
  // The user-tag vocabulary comes from the registry rather than from the
  // catalog's own facet counts: a defined tag nothing carries yet should still
  // be offerable, and there is no free text to fall back on.
  const { definitions: tagDefinitions, loading: tagDefinitionsLoading } =
    useTitleTagDefinitions();
  // Labels already chosen stay offered, so a tag removed from the registry
  // can still be cleared.
  const userTagOptions = React.useMemo(
    () =>
      [
        ...new Set([
          ...availableTitleTagLabels(tagDefinitions, []),
          ...filters.userTagLabels,
          ...filters.excludeUserTagLabels,
        ]),
      ].map((label) => ({ code: label, name: label, nativeName: label })),
    [filters.excludeUserTagLabels, filters.userTagLabels, tagDefinitions],
  );
  const handleUserTagChange = React.useCallback(
    (userTagLabels: string[], excludeUserTagLabels: string[]) =>
      onFiltersChange({ userTagLabels, excludeUserTagLabels }),
    [onFiltersChange],
  );
  const minimumYearBound = options.minimumYear ?? DEFAULT_MINIMUM_YEAR;
  const maximumYearBound = Math.max(
    options.maximumYear ?? defaultMaximumYear(),
    minimumYearBound,
  );
  const minimumYear = Math.min(
    Math.max(filters.minimumYear ?? minimumYearBound, minimumYearBound),
    maximumYearBound,
  );
  const maximumYear = Math.max(
    Math.min(filters.maximumYear ?? maximumYearBound, maximumYearBound),
    minimumYear,
  );
  const yearSpan = Math.max(1, maximumYearBound - minimumYearBound);
  const minimumYearPercent =
    ((minimumYear - minimumYearBound) / yearSpan) * 100;
  const maximumYearPercent =
    ((maximumYear - minimumYearBound) / yearSpan) * 100;
  // Rows still being typed count too: Clear all removes them.
  const hasActiveFilters =
    hasActiveTitleQuickFilters(quickFilters, quickFilterView) ||
    searchValue.trim().length > 0 ||
    selectedLibraryIds.length > 0 ||
    titleCatalogAdvancedFiltersActive(filters) ||
    filters.ratings.length > 0 ||
    filters.dates.length > 0 ||
    filters.texts.length > 0 ||
    filters.numbers.length > 0;
  const scrollRef = React.useRef<HTMLDivElement>(null);
  const fileGroups = fileFilterGroups({
    t,
    filters,
    counts: quickFilterCounts,
    onFiltersChange,
  });

  return (
    <aside
      data-testid="catalog-filters-panel"
      className={cn(
        "relative flex min-h-0 flex-col overflow-hidden bg-[var(--scry-surf)]",
        className,
      )}
    >
      <div
        ref={scrollRef}
        data-slot="catalog-filters-scroll"
        className="flex min-h-0 flex-1 flex-col overflow-y-auto px-[18px] py-4 [scrollbar-color:var(--scry-muted3)_transparent] [scrollbar-width:thin]"
      >
        <div className="mb-4 flex items-center justify-between gap-3">
          <div className="flex min-w-0 items-center gap-3">
            <div
              className={`flex size-9 rounded-[10px] ${PANEL_ICON_TILE_CLASS}`}
            >
              <SlidersHorizontal className="h-[18px] w-[18px]" />
            </div>
            <span className="text-[16px] font-semibold text-[var(--scry-ink2)]">
              {t("discovery.filters")}
            </span>
            <button
              type="button"
              data-ui="catalog-filters-clear"
              disabled={!hasActiveFilters}
              onClick={() => {
                onClear();
                onSearchValueChange("");
                onClearQuickFilters();
              }}
              className="text-xs font-medium text-[var(--scry-accent-ring)] transition disabled:cursor-default disabled:opacity-40"
            >
              {t("discovery.clearAll")}
            </button>
          </div>
          {onCollapse ? (
            <button
              type="button"
              onClick={onCollapse}
              className="flex size-7 shrink-0 items-center justify-center rounded-[7px] border border-[var(--scry-baccent)] bg-[var(--scry-inset)] text-[var(--scry-accent-text)] transition hover:bg-[var(--scry-hover)]"
              aria-label={t("label.close")}
              title={t("label.close")}
            >
              <PanelRightClose className="h-3.5 w-3.5" />
            </button>
          ) : null}
        </div>

        <div className="relative mb-4">
          <Search className="pointer-events-none absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-[var(--scry-muted2)]" />
          <Input
            data-ui="catalog-title-filter"
            placeholder={t("title.filterPlaceholder")}
            value={searchValue}
            onChange={(event) => onSearchValueChange(event.target.value)}
            className="h-10 w-full rounded-[10px] border-[rgba(var(--scry-accent-rgb),0.38)] bg-[var(--scry-inset)] pl-9 text-[13px] text-[var(--scry-body)] shadow-none placeholder:text-[var(--scry-faint2)] focus-visible:ring-[var(--scry-focus)]"
          />
        </div>

        {savedFilters ? (
          <CatalogSavedFiltersBar binding={savedFilters} />
        ) : null}

        <div className="mb-4 border-b border-[var(--scry-border2)] pb-4">
          <TitleQuickFilterBar
            view={quickFilterView}
            filters={quickFilters}
            counts={quickFilterCounts}
            onToggleMonitoring={onToggleQuickMonitoring}
            onToggleStatus={onToggleQuickStatus}
            onClear={onClearQuickFilters}
            appearance="panel"
          />
          <div
            role="group"
            aria-label={t("title.catalogFilters.incompleteFiles")}
            className={cn(SPLIT_FILTER_GROUP_CLASS_NAME, "mt-2")}
          >
            {fileGroups.incomplete.map((option, index) => (
              <UnderlineFilterButton
                key={option.key}
                id={catalogFilterToggleId(option.key)}
                selected={option.selected}
                onClick={option.toggle}
                icon={option.icon}
                label={option.label}
                title={option.title}
                count={option.count}
                tone={option.tone}
                className={splitFilterSegmentClassName(
                  option.selected,
                  index > 0,
                )}
              />
            ))}
          </div>
          <div
            role="group"
            aria-label={t("title.catalogFilters.onDiskFiles")}
            className={cn(SPLIT_FILTER_GROUP_CLASS_NAME, "mt-1.5")}
          >
            {fileGroups.onDisk.map((option, index) => (
              <UnderlineFilterButton
                key={option.key}
                id={catalogFilterToggleId(option.key)}
                selected={option.selected}
                onClick={option.toggle}
                icon={option.icon}
                label={option.label}
                title={option.title}
                count={option.count}
                tone={option.tone}
                className={splitFilterSegmentClassName(
                  option.selected,
                  index > 0,
                )}
              />
            ))}
          </div>
        </div>

        {optionsError ? (
          <div
            role="alert"
            className="mb-4 flex items-center gap-2 rounded-[8px] border border-[rgba(255,112,112,0.3)] bg-[rgba(255,80,80,0.08)] px-2.5 py-2 text-[11.5px] text-[var(--scry-danger-text)]"
          >
            <AlertTriangle
              className="h-3.5 w-3.5 shrink-0"
              aria-hidden="true"
            />
            <span className="min-w-0 flex-1">
              {t("title.catalogFilters.loadError")}
            </span>
            <button
              type="button"
              onClick={onRetryOptions}
              aria-label={t("title.catalogFilters.retry")}
              title={t("title.catalogFilters.retry")}
              className="flex h-7 w-7 shrink-0 items-center justify-center rounded-[6px] text-[var(--scry-danger-text)] transition hover:bg-[rgba(255,255,255,0.08)]"
            >
              <RotateCcw className="h-3.5 w-3.5" aria-hidden="true" />
            </button>
          </div>
        ) : null}

        <div className="grid gap-x-4 md:grid-cols-2">
          <div className="mb-4 min-w-0">
            <FilterLabel
              icon={
                <LibraryBig
                  className="h-3.5 w-3.5 shrink-0"
                  aria-hidden="true"
                />
              }
            >
              {t("settings.librariesLabel")}
            </FilterLabel>
            <LibraryMultiSelect
              libraries={libraries}
              selectedLibraryIds={selectedLibraryIds}
              onSelectedLibraryIdsChange={onSelectedLibraryIdsChange}
              disabled={librariesLoading || libraries.length === 0}
              triggerClassName="h-9 w-full rounded-[9px] border-[var(--scry-border2)] bg-well text-[12.5px]"
              contentClassName="max-w-[min(30rem,90vw)]"
            />
          </div>
          <div className="mb-4 min-w-0">
            <FilterLabel
              icon={
                <Folder className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
              }
            >
              {t("title.rootFolder")}
            </FilterLabel>
            <MultiSelectDropdown
              groups={rootGroups}
              selectedValues={filters.rootFolderIds}
              onSelectedValuesChange={handleRootFolderChange}
              triggerLabel={rootLabel}
              ariaLabel={t("title.rootFolder")}
              disabled={librariesLoading || rootGroups.length === 0}
              size="compact"
              chrome="toolbar"
            />
          </div>
        </div>

        <IncludeExcludeField
          icon={<Film className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />}
          label={t("discovery.genres")}
          options={genreOptions}
          include={filters.genreTagKeys}
          exclude={filters.excludeGenreTagKeys}
          onChange={handleGenreChange}
          placeholder={t("discovery.selectGenres")}
        />
        <IncludeExcludeField
          icon={
            <Sparkles className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
          }
          label={t("title.catalogFilters.themes")}
          options={themeOptions}
          include={filters.themeTagKeys}
          exclude={filters.excludeThemeTagKeys}
          onChange={handleThemeChange}
          placeholder={t("title.catalogFilters.selectThemes")}
        />

        {/* User tags come from the administrator-defined registry. An empty
          registry has nothing to offer and no free text to fall back on, so
          the control says where tags come from instead. */}
        {userTagOptions.length === 0 && !tagDefinitionsLoading ? (
          <div className="mb-4 min-w-0">
            <FilterLabel
              icon={<Tag className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />}
            >
              {t("title.catalogFilters.userTags")}
            </FilterLabel>
            <p className="text-[11.5px] text-[var(--scry-faint)]">
              {t("title.tagsEmptyRegistry")}
            </p>
          </div>
        ) : (
          <IncludeExcludeField
            icon={<Tag className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />}
            label={t("title.catalogFilters.userTags")}
            options={userTagOptions}
            include={filters.userTagLabels}
            exclude={filters.excludeUserTagLabels}
            onChange={handleUserTagChange}
            disabled={tagDefinitionsLoading}
            placeholder={t("title.catalogFilters.selectUserTags")}
          />
        )}
        <div className="mb-4" />

        <div className="mb-2.5 flex items-center justify-between">
          <FilterLabel
            icon={
              <CalendarDays
                className="h-3.5 w-3.5 shrink-0"
                aria-hidden="true"
              />
            }
          >
            {t("discovery.releaseYear")}
          </FilterLabel>
          <span className="mb-2.5 text-[11.5px] text-[var(--scry-faint)]">
            {minimumYear} - {maximumYear}
          </span>
        </div>
        <div className="relative mb-5 h-5">
          <div className="absolute left-0 right-0 top-1/2 h-1.5 -translate-y-1/2 rounded-full bg-[var(--scry-border2)]" />
          <div
            className="absolute top-1/2 h-1.5 -translate-y-1/2 rounded-full bg-gradient-to-r from-[var(--scry-accent)] to-[var(--scry-accent-ring)]"
            style={{
              left: `${minimumYearPercent}%`,
              right: `${100 - maximumYearPercent}%`,
            }}
          />
          <input
            type="range"
            min={minimumYearBound}
            max={maximumYearBound}
            value={minimumYear}
            aria-label={t("title.catalogFilters.minimumYear")}
            onChange={(event) => {
              const value = Math.min(Number(event.target.value), maximumYear);
              onFiltersChange({
                minimumYear: value === minimumYearBound ? null : value,
              });
            }}
            className={cn(
              "absolute left-0 right-0 top-1/2 -translate-y-1/2 bg-transparent",
              FILTER_RANGE_CLASS_NAME,
              FILTER_RANGE_THUMB_POINTER_CLASS_NAME,
            )}
          />
          <input
            type="range"
            min={minimumYearBound}
            max={maximumYearBound}
            value={maximumYear}
            aria-label={t("title.catalogFilters.maximumYear")}
            onChange={(event) => {
              const value = Math.max(Number(event.target.value), minimumYear);
              onFiltersChange({
                maximumYear: value === maximumYearBound ? null : value,
              });
            }}
            className={cn(
              "absolute left-0 right-0 top-1/2 -translate-y-1/2 bg-transparent",
              FILTER_RANGE_CLASS_NAME,
              FILTER_RANGE_THUMB_POINTER_CLASS_NAME,
            )}
          />
        </div>

        <CatalogConditionSections
          facet={facet}
          libraryIds={selectedLibraryIds}
          filters={filters}
          onFiltersChange={onFiltersChange}
        />
      </div>
      <ScrollEdgeFades scrollRef={scrollRef} />
    </aside>
  );
}

/** Which edges of a scroll container have content hidden past them.
 *
 * Reads happen at most once per frame, and only the container and its direct
 * children are observed, so a large list inside it adds no work. The result is
 * also set on the container as `data-overflow-above` and `data-overflow-below`
 * for styles to use. */
export function useScrollOverflow(
  ref: React.RefObject<HTMLElement | null>,
  {
    enabled = true,
    attributesOnly = false,
  }: {
    enabled?: boolean;
    /** Only set the attributes, so the caller never re-renders on scroll. */
    attributesOnly?: boolean;
  } = {},
) {
  const [overflow, setOverflow] = React.useState({
    above: false,
    below: false,
  });
  React.useEffect(() => {
    const element = ref.current;
    if (!enabled || !element) return;
    let frame = 0;
    const measure = () => {
      frame = 0;
      const above = element.scrollTop > 1;
      const below =
        element.scrollTop + element.clientHeight < element.scrollHeight - 1;
      element.toggleAttribute("data-overflow-above", above);
      element.toggleAttribute("data-overflow-below", below);
      if (attributesOnly) return;
      setOverflow((current) =>
        current.above === above && current.below === below
          ? current
          : { above, below },
      );
    };
    const schedule = () => {
      if (!frame) frame = requestAnimationFrame(measure);
    };
    const resize = new ResizeObserver(schedule);
    const observeChildren = () => {
      resize.disconnect();
      resize.observe(element);
      for (const child of element.children) resize.observe(child);
      schedule();
    };
    observeChildren();
    element.addEventListener("scroll", schedule, { passive: true });
    const children = new MutationObserver(observeChildren);
    children.observe(element, { childList: true });
    return () => {
      if (frame) cancelAnimationFrame(frame);
      element.removeEventListener("scroll", schedule);
      resize.disconnect();
      children.disconnect();
      element.removeAttribute("data-overflow-above");
      element.removeAttribute("data-overflow-below");
    };
  }, [ref, enabled, attributesOnly]);
  return overflow;
}

/** The top and bottom fades of a scroll container. They own the overflow
 * state, so scrolling re-renders only them, never the panel around them. */
export function ScrollEdgeFades({
  scrollRef,
  hidden = false,
  ground,
  className,
}: {
  scrollRef: React.RefObject<HTMLElement | null>;
  hidden?: boolean;
  ground?: string;
  className?: string;
}) {
  const overflow = useScrollOverflow(scrollRef);
  return (
    <>
      <ScrollEdgeFade
        edge="top"
        visible={!hidden && overflow.above}
        ground={ground}
        className={className}
      />
      <ScrollEdgeFade
        edge="bottom"
        visible={!hidden && overflow.below}
        ground={ground}
        className={className}
      />
    </>
  );
}

/** Fades the panel's edge while more content lies past it. */
function ScrollEdgeFade({
  edge,
  visible,
  ground = "var(--scry-surfD)",
  className,
}: {
  edge: "top" | "bottom";
  visible: boolean;
  /** The colour the fade blends into: the panel's own background. */
  ground?: string;
  className?: string;
}) {
  return (
    <div
      aria-hidden="true"
      data-slot="scroll-edge-fade"
      style={{ "--scroll-fade-ground": ground } as React.CSSProperties}
      className={cn(
        "pointer-events-none absolute inset-x-0 z-10 flex justify-center transition-opacity duration-200",
        edge === "top"
          ? "top-0 h-16 items-start bg-gradient-to-b from-[var(--scroll-fade-ground)] via-[var(--scroll-fade-ground)]/85 to-transparent pt-2"
          : "bottom-0 h-16 items-end bg-gradient-to-t from-[var(--scroll-fade-ground)] via-[var(--scroll-fade-ground)]/85 to-transparent pb-2",
        visible ? "opacity-100" : "opacity-0",
        className,
      )}
    >
      <span
        data-slot="scroll-more-hint"
        className="flex size-7 items-center justify-center rounded-full border border-[var(--scry-border2)] bg-[var(--scry-card)] text-[var(--scry-ink2)] shadow-[0_1px_2px_rgba(0,0,0,0.14),0_4px_12px_rgba(0,0,0,0.14)] dark:shadow-[0_2px_8px_rgba(0,0,0,0.35)]"
      >
        {edge === "top" ? (
          <ChevronUp className="h-4 w-4" strokeWidth={2.25} />
        ) : (
          <ChevronDown className="h-4 w-4" strokeWidth={2.25} />
        )}
      </span>
    </div>
  );
}
