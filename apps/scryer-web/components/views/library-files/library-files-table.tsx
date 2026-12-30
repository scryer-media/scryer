import type * as React from "react";
import { ArrowDown, ArrowUp, ChevronsUpDown } from "lucide-react";

import { Checkbox } from "@/components/ui/checkbox";
import {
  ITEM_MENU_HOLD_CLASS,
  ItemMenuButton,
  type ItemMenu,
  type ItemMenuRequest,
} from "@/components/ui/item-menu";
import { Skeleton } from "@/components/ui/skeleton";
import {
  Table,
  TableActionsCell,
  TableActionsHead,
  TableBody,
  TableCell,
  TableCheckboxCell,
  TableCheckboxHead,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import {
  TITLE_TABLE_ACTION_BUTTON_CLASS,
  TITLE_TABLE_HEADER_CELL_CLASS,
  TITLE_TABLE_HEADER_ROW_CLASS,
  TITLE_TABLE_ROW_CLASS,
} from "@/components/views/media-content/title-table-shared";
import {
  EMPTY_VALUE,
  FileEpisode,
  fileAudioLabel,
  fileLanguagesLabel,
  FileTitle,
  fileVideoLabel,
  libraryFileName,
  QualityPill,
  RolePill,
} from "@/components/views/library-files/library-file-cells";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import type {
  LibraryFileSort,
  LibraryFileSortDirection,
  LibraryMediaFile,
} from "@/lib/types/library-files";
import { cn } from "@/lib/utils";
import { formatUiDate } from "@/lib/utils/date-format";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  libraryFileColumnWidths,
  shownLibraryFileColumns,
  type LibraryFileColumn,
  type OptionalLibraryFileColumn,
} from "@/lib/utils/library-files-columns";
import { formatMediaFileSize } from "@/lib/utils/media-info-format";

/** Marks a file's row or card, for the list's menu gesture. */
export const LIBRARY_FILE_ROW_SELECTOR = "[data-library-file-id]";

const SKELETON_ROWS = 10;

/** Tighter than the shared cells, so the columns fit a narrow window. */
const HEAD_CLASS = cn(
  TITLE_TABLE_HEADER_CELL_CLASS,
  "truncate px-2 text-xs leading-4",
);
const CELL_CLASS = "overflow-hidden px-2";

/** Marks a cell as one that stays at the right edge, and says how far in. */
type PinnedCellProps = {
  "data-pinned-column": "first" | "last";
  style: { right: number };
};

/** What the table and the phone's cards both need to show and act on files. */
export type LibraryFileListProps = {
  files: readonly LibraryMediaFile[];
  loading: boolean;
  hasEpisodes: boolean;
  /** Whether any file can be deleted here, which the checkboxes are for. */
  selectable: boolean;
  isSelectable: (file: LibraryMediaFile) => boolean;
  selectedIds: ReadonlySet<string>;
  onToggleFile: (file: LibraryMediaFile) => void;
  allSelected: boolean | "indeterminate";
  onToggleAll: () => void;
  canViewPath: (file: LibraryMediaFile) => boolean;
  itemMenu: Pick<ItemMenu, "open">;
  menuContents: (
    file: LibraryMediaFile,
  ) => Pick<ItemMenuRequest, "heading" | "entries">;
  menuGesture: React.HTMLAttributes<HTMLElement>;
};

export function libraryFileMenuButtonId(fileId: string): string {
  return selectorId("library-files-menu", fileId);
}

function SortableHead({
  label,
  column,
  sort,
  direction,
  onSort,
  className,
  pinned,
}: {
  label: string;
  column: LibraryFileSort;
  sort: LibraryFileSort;
  direction: LibraryFileSortDirection;
  onSort: (column: LibraryFileSort) => void;
  className?: string;
  pinned?: PinnedCellProps;
}) {
  const active = sort === column;
  const ascending = direction === "ASC";
  const Icon = !active ? ChevronsUpDown : ascending ? ArrowUp : ArrowDown;
  return (
    <TableHead
      scope="col"
      aria-sort={active ? (ascending ? "ascending" : "descending") : undefined}
      className={cn(HEAD_CLASS, className)}
      {...pinned}
    >
      <button
        id={selectorId("library-files-sort", column)}
        type="button"
        onClick={() => onSort(column)}
        className="touch-target inline-flex min-h-8 max-w-full items-center gap-1 text-left text-xs leading-4 font-bold uppercase tracking-[0.05em] transition-colors hover:text-[var(--scry-muted2)]"
      >
        <span className="min-w-0 truncate" title={label}>
          {label}
        </span>
        <Icon aria-hidden="true" className="h-3.5 w-3.5 shrink-0" />
      </button>
    </TableHead>
  );
}

export function LibraryFilesTable({
  files,
  loading,
  hasEpisodes,
  selectable,
  isSelectable,
  selectedIds,
  onToggleFile,
  allSelected,
  onToggleAll,
  canViewPath,
  itemMenu,
  menuContents,
  menuGesture,
  showReleaseGroup,
  hiddenColumns,
  width,
  sort,
  direction,
  onSort,
}: LibraryFileListProps & {
  showReleaseGroup: boolean;
  hiddenColumns: ReadonlySet<OptionalLibraryFileColumn>;
  /** The width the table has, in pixels. */
  width: number;
  sort: LibraryFileSort;
  direction: LibraryFileSortDirection;
  onSort: (column: LibraryFileSort) => void;
}) {
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const showVideo = !hiddenColumns.has("video");
  const showAudio = !hiddenColumns.has("audio");
  const showAdded = !hiddenColumns.has("added");
  const sortHead = { sort, direction, onSort };
  const columns = libraryFileColumnWidths(
    shownLibraryFileColumns(
      { hasEpisodes, selectable, showReleaseGroup },
      hiddenColumns,
    ),
    width,
  );
  const tableWidth = columns.reduce((sum, column) => sum + column.width, 0);
  // Only while the table scrolls: with room for every column nothing is under.
  const scrolls = tableWidth > width;
  const pinnedMenu: PinnedCellProps | undefined = scrolls
    ? { "data-pinned-column": "last", style: { right: 0 } }
    : undefined;
  const pinnedSize: PinnedCellProps | undefined = scrolls
    ? {
        "data-pinned-column": "first",
        style: { right: columns.at(-1)?.width ?? 0 },
      }
    : undefined;
  const pinnedCell = (column: LibraryFileColumn) =>
    column === "size" ? pinnedSize : column === "menu" ? pinnedMenu : undefined;

  return (
    <Table
      id="library-files-table"
      density="dense"
      layout="fixed"
      style={{ minWidth: tableWidth }}
      aria-label={t("title.files")}
      aria-busy={loading}
    >
      <colgroup>
        {columns.map((column) => (
          <col key={column.column} style={{ width: column.width }} />
        ))}
      </colgroup>
      <TableHeader>
        <TableRow className={TITLE_TABLE_HEADER_ROW_CLASS}>
          {selectable ? (
            <TableCheckboxHead
              scope="col"
              className={TITLE_TABLE_HEADER_CELL_CLASS}
            >
              <Checkbox
                id="library-files-select-page"
                size="table"
                className="align-middle"
                checked={allSelected}
                disabled={loading || !files.some(isSelectable)}
                onCheckedChange={onToggleAll}
                aria-label={t("libraryFiles.selectPage")}
              />
            </TableCheckboxHead>
          ) : null}
          <SortableHead label={t("label.title")} column="TITLE" {...sortHead} />
          {hasEpisodes ? (
            <TableHead
              scope="col"
              className={HEAD_CLASS}
              title={t("episode.numberLabel")}
            >
              {t("episode.numberLabel")}
            </TableHead>
          ) : null}
          <TableHead
            scope="col"
            className={HEAD_CLASS}
            title={t("label.version")}
          >
            {t("label.version")}
          </TableHead>
          <SortableHead
            label={t("episode.quality")}
            column="QUALITY"
            {...sortHead}
          />
          {showReleaseGroup ? (
            <SortableHead
              label={t("mediaInfo.releaseGroup")}
              column="RELEASE_GROUP"
              {...sortHead}
            />
          ) : null}
          {showVideo ? (
            <TableHead
              scope="col"
              className={HEAD_CLASS}
              title={t("transcoding.profile.video")}
            >
              {t("transcoding.profile.video")}
            </TableHead>
          ) : null}
          {showAudio ? (
            <TableHead
              scope="col"
              className={HEAD_CLASS}
              title={t("transcoding.profile.audio")}
            >
              {t("transcoding.profile.audio")}
            </TableHead>
          ) : null}
          <TableHead
            scope="col"
            className={HEAD_CLASS}
            title={t("transcoding.field.languages")}
          >
            {t("transcoding.field.languages")}
          </TableHead>
          {showAdded ? (
            <SortableHead
              label={t("mediaInfo.added")}
              column="ADDED"
              {...sortHead}
            />
          ) : null}
          <SortableHead
            label={t("mediaInfo.size")}
            column="SIZE"
            className="text-right"
            pinned={pinnedSize}
            {...sortHead}
          />
          <TableActionsHead scope="col" className="w-auto px-1" {...pinnedMenu}>
            <span className="sr-only">{t("label.actions")}</span>
          </TableActionsHead>
        </TableRow>
      </TableHeader>
      <TableBody {...menuGesture}>
        {loading
          ? Array.from({ length: SKELETON_ROWS }, (_, row) => (
              <TableRow key={row} className={TITLE_TABLE_ROW_CLASS}>
                {columns.map(({ column }) => (
                  <TableCell
                    key={column}
                    className={cn(CELL_CLASS, "h-[53px]")}
                    {...pinnedCell(column)}
                  >
                    <Skeleton className="h-4 w-full" />
                  </TableCell>
                ))}
              </TableRow>
            ))
          : files.map((file) => {
              const name = libraryFileName(file);
              return (
                <TableRow
                  key={file.id}
                  id={selectorId("library-files-row", file.id)}
                  data-library-file-id={file.id}
                  data-state={selectedIds.has(file.id) ? "selected" : undefined}
                  className={cn(
                    TITLE_TABLE_ROW_CLASS,
                    ITEM_MENU_HOLD_CLASS,
                    "data-[state=selected]:bg-[var(--scry-rowHover)]",
                  )}
                >
                  {selectable ? (
                    <TableCheckboxCell>
                      <Checkbox
                        id={selectorId("library-files-select", file.id)}
                        size="table"
                        className="align-middle"
                        checked={selectedIds.has(file.id)}
                        disabled={!isSelectable(file)}
                        onCheckedChange={() => onToggleFile(file)}
                        aria-label={t("subtitleMissing.selectFile", { name })}
                      />
                    </TableCheckboxCell>
                  ) : null}
                  <TableCell className={CELL_CLASS}>
                    <FileTitle file={file} showPath={canViewPath(file)} />
                  </TableCell>
                  {hasEpisodes ? (
                    <TableCell className={CELL_CLASS}>
                      <FileEpisode file={file} />
                    </TableCell>
                  ) : null}
                  <TableCell className={CELL_CLASS}>
                    <RolePill role={file.role} />
                  </TableCell>
                  <TableCell className={CELL_CLASS}>
                    <QualityPill label={file.qualityLabel} />
                  </TableCell>
                  {showReleaseGroup ? (
                    <TableCell className={cn(CELL_CLASS, "break-words")}>
                      {file.releaseGroup ?? EMPTY_VALUE}
                    </TableCell>
                  ) : null}
                  {showVideo ? (
                    <TableCell className={CELL_CLASS}>
                      {fileVideoLabel(file)}
                    </TableCell>
                  ) : null}
                  {showAudio ? (
                    <TableCell className={CELL_CLASS}>
                      {fileAudioLabel(file)}
                    </TableCell>
                  ) : null}
                  <TableCell className={cn(CELL_CLASS, "break-words")}>
                    {fileLanguagesLabel(file)}
                  </TableCell>
                  {showAdded ? (
                    <TableCell className={cn(CELL_CLASS, "whitespace-nowrap")}>
                      {formatUiDate(file.createdAt, dateTimeFormat, {
                        fallback: EMPTY_VALUE,
                      })}
                    </TableCell>
                  ) : null}
                  <TableCell
                    className={cn(
                      CELL_CLASS,
                      "whitespace-nowrap text-right tabular-nums",
                    )}
                    {...pinnedSize}
                  >
                    {formatMediaFileSize(file.sizeBytes)}
                  </TableCell>
                  <TableActionsCell className="w-auto px-1" {...pinnedMenu}>
                    <ItemMenuButton
                      id={libraryFileMenuButtonId(file.id)}
                      menu={itemMenu}
                      label={t("title.menuActionsFor", { name })}
                      request={() => menuContents(file)}
                      className={TITLE_TABLE_ACTION_BUTTON_CLASS}
                      tooltipUseProvider={false}
                    />
                  </TableActionsCell>
                </TableRow>
              );
            })}
      </TableBody>
    </Table>
  );
}
