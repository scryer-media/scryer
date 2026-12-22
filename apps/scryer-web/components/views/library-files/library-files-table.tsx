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
import type { OptionalLibraryFileColumn } from "@/lib/utils/library-files";
import { formatMediaFileSize } from "@/lib/utils/media-info-format";

/** Marks a file's row or card, for the list's menu gesture. */
export const LIBRARY_FILE_ROW_SELECTOR = "[data-library-file-id]";

const SKELETON_ROWS = 10;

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
}: {
  label: string;
  column: LibraryFileSort;
  sort: LibraryFileSort;
  direction: LibraryFileSortDirection;
  onSort: (column: LibraryFileSort) => void;
  className?: string;
}) {
  const active = sort === column;
  const ascending = direction === "ASC";
  const Icon = !active ? ChevronsUpDown : ascending ? ArrowUp : ArrowDown;
  return (
    <TableHead
      scope="col"
      aria-sort={active ? (ascending ? "ascending" : "descending") : undefined}
      className={cn(TITLE_TABLE_HEADER_CELL_CLASS, "text-xs", className)}
    >
      <button
        id={selectorId("library-files-sort", column)}
        type="button"
        onClick={() => onSort(column)}
        className="inline-flex min-h-8 items-center gap-1 whitespace-nowrap text-xs font-bold uppercase tracking-[0.05em] transition-colors hover:text-[var(--scry-muted2)]"
      >
        {label}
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
  hiddenColumns,
  sort,
  direction,
  onSort,
}: LibraryFileListProps & {
  hiddenColumns: ReadonlySet<OptionalLibraryFileColumn>;
  sort: LibraryFileSort;
  direction: LibraryFileSortDirection;
  onSort: (column: LibraryFileSort) => void;
}) {
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const showVideo = !hiddenColumns.has("video");
  const showAudio = !hiddenColumns.has("audio");
  const showAdded = !hiddenColumns.has("added");
  const plainHead = cn(
    TITLE_TABLE_HEADER_CELL_CLASS,
    "whitespace-nowrap text-xs",
  );
  const sortHead = { sort, direction, onSort };
  // Title, version, quality, group, languages, size and the menu always show.
  const columnCount =
    7 +
    [selectable, hasEpisodes, showVideo, showAudio, showAdded].filter(Boolean)
      .length;

  return (
    <Table
      id="library-files-table"
      density="dense"
      aria-label={t("title.files")}
      aria-busy={loading}
    >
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
            <TableHead scope="col" className={plainHead}>
              {t("libraryFiles.columnEpisode")}
            </TableHead>
          ) : null}
          <TableHead scope="col" className={plainHead}>
            {t("label.version")}
          </TableHead>
          <SortableHead
            label={t("episode.quality")}
            column="QUALITY"
            {...sortHead}
          />
          <SortableHead
            label={t("mediaInfo.releaseGroup")}
            column="RELEASE_GROUP"
            {...sortHead}
          />
          {showVideo ? (
            <TableHead scope="col" className={plainHead}>
              {t("transcoding.profile.video")}
            </TableHead>
          ) : null}
          {showAudio ? (
            <TableHead scope="col" className={plainHead}>
              {t("transcoding.profile.audio")}
            </TableHead>
          ) : null}
          <TableHead scope="col" className={plainHead}>
            {t("transcoding.field.languages")}
          </TableHead>
          <SortableHead
            label={t("mediaInfo.size")}
            column="SIZE"
            className="text-right"
            {...sortHead}
          />
          {showAdded ? (
            <SortableHead
              label={t("mediaInfo.added")}
              column="ADDED"
              {...sortHead}
            />
          ) : null}
          <TableActionsHead scope="col" className="w-14">
            <span className="sr-only">{t("label.actions")}</span>
          </TableActionsHead>
        </TableRow>
      </TableHeader>
      <TableBody {...menuGesture}>
        {loading
          ? Array.from({ length: SKELETON_ROWS }, (_, row) => (
              <TableRow key={row} className={TITLE_TABLE_ROW_CLASS}>
                {Array.from({ length: columnCount }, (_, column) => (
                  <TableCell key={column} className="h-[53px]">
                    <Skeleton className="h-4 w-full min-w-5" />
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
                  <TableCell className="min-w-[220px] max-w-[420px]">
                    <FileTitle file={file} showPath={canViewPath(file)} />
                  </TableCell>
                  {hasEpisodes ? (
                    <TableCell className="max-w-[220px]">
                      <FileEpisode file={file} />
                    </TableCell>
                  ) : null}
                  <TableCell>
                    <RolePill role={file.role} />
                  </TableCell>
                  <TableCell>
                    <QualityPill label={file.qualityLabel} />
                  </TableCell>
                  <TableCell>{file.releaseGroup ?? EMPTY_VALUE}</TableCell>
                  {showVideo ? (
                    <TableCell className="whitespace-nowrap">
                      {fileVideoLabel(file)}
                    </TableCell>
                  ) : null}
                  {showAudio ? (
                    <TableCell className="whitespace-nowrap">
                      {fileAudioLabel(file)}
                    </TableCell>
                  ) : null}
                  <TableCell className="max-w-[180px]">
                    {fileLanguagesLabel(file)}
                  </TableCell>
                  <TableCell className="whitespace-nowrap text-right tabular-nums">
                    {formatMediaFileSize(file.sizeBytes)}
                  </TableCell>
                  {showAdded ? (
                    <TableCell className="whitespace-nowrap">
                      {formatUiDate(file.createdAt, dateTimeFormat, {
                        fallback: EMPTY_VALUE,
                      })}
                    </TableCell>
                  ) : null}
                  <TableActionsCell className="w-14 px-2">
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
