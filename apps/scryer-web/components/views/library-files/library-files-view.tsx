import * as React from "react";
import { ArrowUpRight, HardDrive, Trash2, X } from "lucide-react";

import { PageFilterBuilder } from "@/components/common/page-filter-builder";
import { PageHeader } from "@/components/common/page-header";
import { useOpensAsSheet } from "@/components/ui/bottom-sheet";
import { Button } from "@/components/ui/button";
import { IconButton } from "@/components/ui/icon-button";
import {
  useItemMenu,
  useItemMenuGesture,
  type ItemMenuEntry,
} from "@/components/ui/item-menu";
import { TooltipProvider } from "@/components/ui/tooltip";
import { libraryFileName } from "@/components/views/library-files/library-file-cells";
import { LibraryFilesCards } from "@/components/views/library-files/library-files-cards";
import {
  LibraryFilesColumnsButton,
  LibraryFilesFilterRow,
  LibraryFilesSearch,
} from "@/components/views/library-files/library-files-filters";
import {
  LIBRARY_FILE_ROW_SELECTOR,
  libraryFileMenuButtonId,
  LibraryFilesTable,
} from "@/components/views/library-files/library-files-table";
import {
  CatalogSavedFiltersBar,
  type CatalogSavedFiltersBinding,
} from "@/components/views/media-content/catalog-saved-filters-bar";
import { RuleTablePager } from "@/components/views/settings/rule-table-pager";
import { useTranslate } from "@/lib/context/translate-context";
import type { FacetDefinition } from "@/lib/facets/registry";
import { useLibraryFileColumns } from "@/lib/hooks/use-library-file-columns";
import { useMeasuredElementWidth } from "@/lib/hooks/use-measured-element-width";
import { useIsMobile } from "@/lib/hooks/use-mobile";
import type { LibraryRecord } from "@/lib/types";
import type {
  LibraryMediaFile,
  LibraryMediaFileFilterOptions,
  LibraryMediaFilesPage,
} from "@/lib/types/library-files";
import { cn } from "@/lib/utils";
import {
  toggleEveryFile,
  toggleOneFile,
  totalFileSize,
} from "@/lib/utils/library-files";
import {
  defaultHiddenLibraryFileColumns,
  libraryFilesTableFits,
  hiddenLibraryFileColumns,
} from "@/lib/utils/library-files-columns";
import {
  changeLibraryFilesState,
  hasLibraryFilesFilters,
  libraryFilesConditionCount,
  LIBRARY_FILES_PAGE_SIZE,
  sortLibraryFilesBy,
  type LibraryFilesUrlState,
} from "@/lib/utils/library-files-url";
import { formatByteCount } from "@/lib/utils/byte-size";
import { PAGE_GUTTER_CLASS, TABLE_FRAME_CLASS } from "@/lib/utils/panel-styles";

type LibraryFilesViewProps = {
  facet: FacetDefinition;
  state: LibraryFilesUrlState;
  /** `replace` keeps the change out of the browser's history. */
  onStateChange: (
    state: LibraryFilesUrlState,
    options?: { replace?: boolean },
  ) => void;
  onClearFilters: () => void;
  savedFilters: CatalogSavedFiltersBinding;
  /** Null until this page of files is loaded. */
  page: LibraryMediaFilesPage | null;
  error: string | null;
  onRetry: () => void;
  options: LibraryMediaFileFilterOptions;
  libraries: LibraryRecord[];
  titleName: string | null;
  seasons: readonly number[];
  /** Whether the viewer may delete files in any library shown here. */
  canDeleteFiles: boolean;
  canDeleteFile: (file: LibraryMediaFile) => boolean;
  canViewPath: (file: LibraryMediaFile) => boolean;
  /** Whether the viewer may see release groups in any library shown here. */
  canViewReleaseGroup: boolean;
  selectedIds: ReadonlySet<string>;
  /** Takes the selection as it stands, which a render may not show yet. */
  onSelectedIdsChange: (
    update: (current: ReadonlySet<string>) => ReadonlySet<string>,
  ) => void;
  /** Deletes one file, from its own menu. */
  onDeleteFile: (file: LibraryMediaFile) => void;
  /** Deletes the selected files. */
  onDeleteFiles: (files: readonly LibraryMediaFile[]) => void;
  onOpenTitle: (file: LibraryMediaFile) => void;
};

const NO_FILES: readonly LibraryMediaFile[] = [];

export function LibraryFilesView({
  facet,
  state,
  onStateChange,
  onClearFilters,
  savedFilters,
  page,
  error,
  onRetry,
  options,
  libraries,
  titleName,
  seasons,
  canDeleteFiles,
  canDeleteFile,
  canViewPath,
  canViewReleaseGroup,
  selectedIds,
  onSelectedIdsChange,
  onDeleteFile,
  onDeleteFiles,
  onOpenTitle,
}: LibraryFilesViewProps) {
  const t = useTranslate();
  const isMobile = useIsMobile();
  const filtersInSheet = useOpensAsSheet();
  const { columnChoices, setColumnVisible } = useLibraryFileColumns(
    facet.viewId,
  );
  // Measured on the page's width, which the filters share with the table, so
  // the column picker is right before there is a table to measure.
  const [widthRef, measuredWidth] = useMeasuredElementWidth<HTMLDivElement>();
  // Less the borders of the table's frame, and the pixel rounding may add.
  const tableWidth = Math.max(0, (measuredWidth ?? 0) - 3);
  const columnContext = {
    hasEpisodes: facet.hasEpisodes,
    selectable: canDeleteFiles,
    showReleaseGroup: canViewReleaseGroup,
  };
  const hiddenColumns = hiddenLibraryFileColumns(
    columnChoices,
    defaultHiddenLibraryFileColumns(tableWidth, columnContext),
  );
  // Cards also where the table's fixed columns would not fit, such as beside
  // the sidebar on a narrow window. Until the width is known, the table.
  const showCards =
    isMobile ||
    (measuredWidth !== null &&
      !libraryFilesTableFits(tableWidth, columnContext));
  const itemMenu = useItemMenu();
  const files = page?.items ?? NO_FILES;
  const loading = page === null && error === null;
  const selectable = files.filter(canDeleteFile);
  const selected = selectable.filter((file) => selectedIds.has(file.id));
  const filtered = hasLibraryFilesFilters(state);

  const change = (next: Partial<LibraryFilesUrlState>) =>
    onStateChange(changeLibraryFilesState(state, next));
  const changeSearch = React.useCallback(
    (search: string) =>
      onStateChange(changeLibraryFilesState(state, { search }), {
        replace: true,
      }),
    [onStateChange, state],
  );

  const menuContents = (file: LibraryMediaFile) => {
    // A ticked file's menu acts on every ticked file, as the bar does.
    if (selected.some((candidate) => candidate.id === file.id)) {
      const entries: ItemMenuEntry[] = [
        {
          kind: "action",
          id: "delete-selected",
          label: t("label.delete"),
          icon: Trash2,
          tone: "danger",
          onSelect: () => onDeleteFiles(selected),
        },
        { kind: "separator" },
        {
          kind: "action",
          id: "clear-selection",
          label: t("settings.recycleBinClearSelection"),
          icon: X,
          onSelect: () => onSelectedIdsChange(() => new Set()),
        },
      ];
      return {
        heading: t("pendingImports.conflict.selected", {
          count: selected.length,
        }),
        entries,
      };
    }
    const entries: ItemMenuEntry[] = [
      {
        kind: "action",
        id: "open-title",
        label: t("libraryFiles.openTitle"),
        icon: ArrowUpRight,
        onSelect: () => onOpenTitle(file),
      },
    ];
    if (canDeleteFile(file)) {
      entries.push(
        { kind: "separator" },
        {
          kind: "action",
          id: "delete",
          label: t("label.delete"),
          icon: Trash2,
          tone: "danger",
          onSelect: () => onDeleteFile(file),
        },
      );
    }
    return { heading: libraryFileName(file), entries };
  };
  const menuGesture = useItemMenuGesture(
    (ask) => {
      const row = ask.target.closest<HTMLElement>(LIBRARY_FILE_ROW_SELECTOR);
      const file = files.find(
        (candidate) => candidate.id === row?.dataset.libraryFileId,
      );
      if (!file) return;
      const contents = menuContents(file);
      itemMenu.open({
        ...contents,
        anchor: ask.anchor,
        byKeyboard: ask.byKeyboard,
        label: t("title.menuActionsFor", { name: contents.heading }),
        opener: document.getElementById(libraryFileMenuButtonId(file.id)),
      });
    },
    { items: LIBRARY_FILE_ROW_SELECTOR },
  );

  const toggleFile = (file: LibraryMediaFile) =>
    onSelectedIdsChange((current) =>
      toggleOneFile(selectable, current, file.id),
    );
  const list = {
    files,
    loading,
    hasEpisodes: facet.hasEpisodes,
    selectable: canDeleteFiles,
    isSelectable: canDeleteFile,
    selectedIds: new Set(selected.map((file) => file.id)),
    onToggleFile: toggleFile,
    allSelected:
      selected.length === 0
        ? false
        : selected.length === selectable.length
          ? true
          : ("indeterminate" as const),
    onToggleAll: () =>
      onSelectedIdsChange((current) => toggleEveryFile(selectable, current)),
    canViewPath,
    itemMenu,
    menuContents,
    menuGesture,
  };

  const filterRow = (
    <LibraryFilesFilterRow
      state={state}
      onChange={change}
      options={options}
      libraries={libraries}
      hasEpisodes={facet.hasEpisodes}
      showReleaseGroup={canViewReleaseGroup}
      titleName={titleName}
      seasons={seasons}
    />
  );
  const pageStart = state.page * LIBRARY_FILES_PAGE_SIZE;
  return (
    <TooltipProvider>
      <div className="min-w-0 flex-1 bg-transparent min-[1024px]:overflow-y-auto">
        <div
          className={`mx-auto flex min-h-0 w-full max-w-none flex-1 flex-col gap-3 md:pb-[60px] ${PAGE_GUTTER_CLASS}`}
        >
          <PageHeader
            className="mb-0"
            trail={[t(facet.navLabelKey)]}
            icon={HardDrive}
            title={t("title.files")}
            description={
              page ? (
                <span id="library-files-totals" className="tabular-nums">
                  {page.totalCount === 0
                    ? t("settings.recycleBinFileCountOther", { count: 0 })
                    : t("pendingImports.conflict.filesBytes", {
                        count: page.totalCount,
                        bytes: formatByteCount(page.totalSizeBytes, {
                          fractionDigits: 2,
                        }),
                      })}
                </span>
              ) : (
                "\u00a0"
              )
            }
          />
          <div
            ref={widthRef}
            className="flex flex-col gap-3 rounded-[14px] border border-[var(--scry-border3)] bg-[var(--scry-surfC)] p-3"
          >
            {filtersInSheet ? null : (
              <CatalogSavedFiltersBar binding={savedFilters} className="mb-0" />
            )}
            <div className="flex items-center justify-between gap-2">
              <LibraryFilesSearch
                search={state.search}
                onSearchChange={changeSearch}
              />
              {showCards ? null : (
                <LibraryFilesColumnsButton
                  hiddenColumns={hiddenColumns}
                  onColumnVisibleChange={setColumnVisible}
                />
              )}
              {filtersInSheet ? (
                <PageFilterBuilder
                  count={libraryFilesConditionCount(state)}
                  className="h-11"
                  onClear={onClearFilters}
                  binding={savedFilters}
                >
                  {filterRow}
                </PageFilterBuilder>
              ) : null}
            </div>
            {filtersInSheet ? null : filterRow}
          </div>
          {selected.length > 0 ? (
            <div
              id="library-files-selection"
              role="region"
              aria-label={t("pendingImports.conflict.selected", {
                count: selected.length,
              })}
              // Below the list at every width: appearing above it would move
              // the rows under the pointer between two ticks.
              className="sticky bottom-2 z-20 order-last flex items-center gap-2 rounded-[14px] border border-[var(--scry-border2)] bg-[var(--scry-bg)] px-3 py-2 shadow-[0_8px_28px_rgba(0,0,0,0.45)]"
            >
              <p
                aria-live="polite"
                className="min-w-0 flex-1 text-[13px] tabular-nums text-[var(--scry-ink2)]"
              >
                {t("pendingImports.conflict.selected", {
                  count: selected.length,
                })}
                {" · "}
                {formatByteCount(totalFileSize(selected), {
                  fractionDigits: 2,
                })}
              </p>
              <Button
                id="library-files-delete-selected"
                type="button"
                variant="destructive"
                size="sm"
                className="max-md:h-11"
                onClick={() => onDeleteFiles(selected)}
              >
                <Trash2 className="size-4" />
                {t("label.delete")}
              </Button>
              <IconButton
                id="library-files-clear-selection"
                appearance="ghost"
                label={t("settings.recycleBinClearSelection")}
                className="max-md:size-11"
                onClick={() => onSelectedIdsChange(() => new Set())}
                tooltipUseProvider={false}
              >
                <X className="size-4" />
              </IconButton>
            </div>
          ) : null}
          {error !== null ? (
            <div
              id="library-files-error"
              role="alert"
              className="flex flex-col items-center gap-3 py-12 text-sm text-[var(--scry-danger-text)]"
            >
              <p>{error}</p>
              <Button
                type="button"
                variant="secondary"
                className="max-md:h-11"
                onClick={onRetry}
              >
                {t("label.retry")}
              </Button>
            </div>
          ) : page !== null && page.totalCount === 0 ? (
            <div
              id="library-files-empty"
              className="flex flex-col items-center gap-3 py-12 text-sm text-[var(--scry-muted3)]"
            >
              <p>
                {t(
                  filtered ? "libraryFiles.noMatches" : "title.noFilesTracked",
                )}
              </p>
              {filtered ? (
                <Button
                  id="library-files-clear-filters"
                  type="button"
                  variant="secondary"
                  className="max-md:h-11"
                  onClick={onClearFilters}
                >
                  {t("libraryFiles.clearFilters")}
                </Button>
              ) : null}
            </div>
          ) : (
            <div className={cn(TABLE_FRAME_CLASS, "overflow-hidden")}>
              {showCards ? (
                <LibraryFilesCards {...list} />
              ) : (
                <LibraryFilesTable
                  {...list}
                  showReleaseGroup={canViewReleaseGroup}
                  hiddenColumns={hiddenColumns}
                  width={tableWidth}
                  sort={state.sort}
                  direction={state.direction}
                  onSort={(column) =>
                    onStateChange(sortLibraryFilesBy(state, column))
                  }
                />
              )}
              {page ? (
                <div className="max-md:[&_button]:min-h-11">
                  <RuleTablePager
                    idPrefix="library-files"
                    page={{
                      rows: page.items,
                      page: state.page,
                      pageCount: Math.ceil(
                        page.totalCount / LIBRARY_FILES_PAGE_SIZE,
                      ),
                      start: page.items.length > 0 ? pageStart + 1 : 0,
                      end: pageStart + page.items.length,
                      total: page.totalCount,
                    }}
                    onPageChange={(next) => change({ page: next })}
                  />
                </div>
              ) : null}
            </div>
          )}
        </div>
      </div>
      {itemMenu.element}
    </TooltipProvider>
  );
}
