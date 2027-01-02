import { Checkbox } from "@/components/ui/checkbox";
import {
  ITEM_MENU_HOLD_CLASS,
  ItemMenuButton,
} from "@/components/ui/item-menu";
import { Skeleton } from "@/components/ui/skeleton";
import {
  FileEpisode,
  FileTitle,
  libraryFileName,
  QualityPill,
} from "@/components/views/library-files/library-file-cells";
import {
  libraryFileMenuButtonId,
  type LibraryFileListProps,
} from "@/components/views/library-files/library-files-table";
import { useTranslate } from "@/lib/context/translate-context";
import { cn } from "@/lib/utils";
import { selectorId } from "@/lib/utils/dom-ids";
import { formatMediaFileSize } from "@/lib/utils/media-info-format";

const CARD_CLASS =
  "flex items-start gap-1 border-b border-[var(--scry-line2)] p-2 last:border-b-0";

/** A label around a checkbox, so a finger has 44px to hit. */
const CHECKBOX_TARGET_CLASS =
  "flex min-h-11 min-w-11 shrink-0 cursor-pointer items-center justify-center";

const SKELETON_CARDS = 6;

/** The files on a phone, one card each. */
export function LibraryFilesCards({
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
}: LibraryFileListProps) {
  const t = useTranslate();
  if (loading) {
    return (
      <div aria-busy="true">
        {Array.from({ length: SKELETON_CARDS }, (_, card) => (
          <div key={card} className={cn(CARD_CLASS, "flex-col gap-2 p-4")}>
            <Skeleton className="h-4 w-2/3" />
            <Skeleton className="h-3 w-full" />
            <Skeleton className="h-4 w-1/2" />
          </div>
        ))}
      </div>
    );
  }
  return (
    <>
      {selectable ? (
        <label
          htmlFor="library-files-select-page"
          className="flex min-h-11 cursor-pointer items-center gap-3 border-b border-[var(--scry-line2)] px-5 text-[13px] text-[var(--scry-muted2)]"
        >
          <Checkbox
            id="library-files-select-page"
            checked={allSelected}
            disabled={!files.some(isSelectable)}
            onCheckedChange={onToggleAll}
          />
          {t("libraryFiles.selectPage")}
        </label>
      ) : null}
      <ul id="library-files-cards" {...menuGesture}>
        {files.map((file) => {
          const name = libraryFileName(file);
          const checkboxId = selectorId("library-files-select", file.id);
          return (
            <li
              key={file.id}
              id={selectorId("library-files-row", file.id)}
              data-library-file-id={file.id}
              className={cn(CARD_CLASS, ITEM_MENU_HOLD_CLASS)}
            >
              {selectable ? (
                <label htmlFor={checkboxId} className={CHECKBOX_TARGET_CLASS}>
                  <Checkbox
                    id={checkboxId}
                    checked={selectedIds.has(file.id)}
                    disabled={!isSelectable(file)}
                    onCheckedChange={() => onToggleFile(file)}
                    aria-label={t("subtitleMissing.selectFile", { name })}
                  />
                </label>
              ) : null}
              <div className="min-w-0 flex-1 space-y-1.5 px-1 py-2 text-sm">
                <FileTitle file={file} showPath={canViewPath(file)} />
                {hasEpisodes ? <FileEpisode file={file} /> : null}
                <div className="flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-[var(--scry-muted2)]">
                  <QualityPill label={file.qualityLabel} />
                  {file.releaseGroup ? <span>{file.releaseGroup}</span> : null}
                  <span className="tabular-nums">
                    {formatMediaFileSize(file.sizeBytes)}
                  </span>
                </div>
              </div>
              <ItemMenuButton
                id={libraryFileMenuButtonId(file.id)}
                menu={itemMenu}
                label={t("title.menuActionsFor", { name })}
                request={() => menuContents(file)}
                className="size-11 shrink-0"
                tooltipUseProvider={false}
              />
            </li>
          );
        })}
      </ul>
    </>
  );
}
