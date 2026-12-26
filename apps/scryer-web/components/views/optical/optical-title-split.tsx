import { LoadingMark } from "@/components/common/loading-mark";
import { Button } from "@/components/ui/button";
import { CheckboxField } from "@/components/ui/checkbox";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { useTranslate } from "@/lib/context/translate-context";
import { cn } from "@/lib/utils";
import { selectorId } from "@/lib/utils/dom-ids";
import type { OpticalChapterCut } from "@/lib/utils/optical-piece-types";
import {
  type SplitTitle,
  type TitleSplit,
  WHOLE_TITLE,
  chapterStartTime,
  cutPossible,
  endSplitAt,
  splitEnds,
  splitStarts,
  splitStatusKey,
  toggleSplitStart,
} from "@/lib/utils/optical-pieces";
import { PANEL_INSET_CLASS } from "@/lib/utils/panel-styles";

/** What is said beside each chapter of how the title can be cut there. */
const CUT_KEYS: Record<OpticalChapterCut, string> = {
  CLEAN: "optical.split.cutClean",
  INSIDE_VIDEO_OBJECT: "optical.split.cutInside",
  NOT_POSSIBLE: "optical.split.cutNotPossible",
};

/**
 * The titles split here, and what happens to them. A split is listed by the
 * server: until it answers, the titles shown are those of the last listing.
 */
export type OpticalSplitting = {
  /** The splits chosen here, by title id; any other title's is as listed. */
  splits: ReadonlyMap<string, TitleSplit>;
  /** The titles are being listed with a changed split. */
  listing: boolean;
  /** Why the last split was refused, and of which title; null when none was. */
  refusal: { titleId: string | null; message: string } | null;
  /** The disc's menu is here, so its own split can be asked for again. */
  menuAvailable: boolean;
  /** Episodes the last change took off a title no longer listed. */
  cleared: readonly string[];
  onSplit: (titleId: string, split: TitleSplit) => void;
  /** Split the title as the disc's menu does. */
  onFollowMenu: (titleId: string) => void;
};

/**
 * One title's chapters, each with a tick for "an episode starts here". What
 * is ticked is what the disc's menu gave or the operator chose; Scryer adds
 * no start of its own.
 */
export function OpticalTitleSplit({
  id,
  title,
  split,
  listing,
  refusal,
  onSplit,
  onFollowMenu,
}: {
  id: string;
  title: SplitTitle & { label: string };
  split: TitleSplit;
  listing: boolean;
  refusal: string | null;
  onSplit: (split: TitleSplit) => void;
  /** Absent when the menu gives no split to go back to. */
  onFollowMenu?: () => void;
}) {
  const t = useTranslate();
  const chapters = title.chapters ?? [];
  const starts = splitStarts(split);
  const whole = split.firstChapters.length === 0;
  const last = split.lastChapter ?? chapters.length;
  const ends = splitEnds(split, chapters);
  const statusKey = title.splitStatus
    ? splitStatusKey(title.splitStatus)
    : null;
  return (
    <section
      id={id}
      aria-labelledby={selectorId(id, "heading")}
      className={cn(PANEL_INSET_CLASS, "space-y-3 p-3 text-xs")}
    >
      <div className="space-y-1">
        <h4
          id={selectorId(id, "heading")}
          className="text-sm font-medium text-[var(--scry-ink2)]"
        >
          {t("optical.split.heading", { title: title.label })}
        </h4>
        <p className="text-muted-foreground">{t("optical.split.intro")}</p>
        {statusKey ? (
          <p id={selectorId(id, "status")} className="text-muted-foreground">
            {t(statusKey)}
          </p>
        ) : null}
      </div>
      <fieldset
        aria-labelledby={selectorId(id, "heading")}
        className="grid max-h-80 gap-x-4 gap-y-2 overflow-y-auto sm:grid-cols-2"
      >
        {chapters.map((chapter) => {
          const possible = cutPossible(chapter.cut);
          const checked = starts.includes(chapter.number);
          return (
            <CheckboxField
              key={chapter.number}
              id={selectorId(id, "chapter", chapter.number)}
              size="compact"
              checked={checked}
              // A refused start stays removable; the last one is the whole
              // title, which has its own control.
              disabled={checked ? starts.length === 1 : !possible}
              onCheckedChange={() =>
                onSplit(toggleSplitStart(split, chapter.number))
              }
              label={t("optical.split.chapterAt", {
                chapter: chapter.number,
                time: chapterStartTime(chapter.start),
              })}
              labelClassName="text-xs tabular-nums"
              description={t(CUT_KEYS[chapter.cut])}
              descriptionClassName="text-xs"
            />
          );
        })}
      </fieldset>
      <div className="flex flex-wrap items-end gap-2">
        <div className="flex flex-col gap-1">
          <label
            htmlFor={selectorId(id, "last")}
            className="font-medium text-muted-foreground"
          >
            {t("optical.split.lastChapter")}
          </label>
          <Select
            value={String(last)}
            onValueChange={(value) =>
              onSplit(endSplitAt(split, Number(value), chapters.length))
            }
          >
            <SelectTrigger
              id={selectorId(id, "last")}
              size="compact"
              className="w-24"
            >
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {ends.map((chapter) => (
                <SelectItem key={chapter} value={String(chapter)}>
                  {chapter}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </div>
        <Button
          id={selectorId(id, "whole")}
          type="button"
          variant="outline"
          size="sm"
          disabled={whole}
          onClick={() => onSplit(WHOLE_TITLE)}
        >
          {t("optical.split.useWhole")}
        </Button>
        {onFollowMenu ? (
          <Button
            id={selectorId(id, "menu")}
            type="button"
            variant="outline"
            size="sm"
            onClick={onFollowMenu}
          >
            {t("optical.split.followMenu")}
          </Button>
        ) : null}
        <span role="status" aria-live="polite" className="flex items-center">
          {listing ? (
            <span className="flex items-center gap-1.5 text-muted-foreground">
              <LoadingMark className="h-3 w-3 shrink-0" />
              {t("optical.split.listing")}
            </span>
          ) : null}
        </span>
      </div>
      {refusal ? (
        <p
          id={selectorId(id, "refused")}
          role="alert"
          className="text-[var(--scry-danger-text)]"
        >
          {refusal}
        </p>
      ) : null}
    </section>
  );
}
