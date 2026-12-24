import { Fragment, useEffect, useMemo, useRef, useState } from "react";
import { Check, Eye, Scissors, Sparkles, Undo2, Unlink } from "lucide-react";
import { LoadingMark } from "@/components/common/loading-mark";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { MultiSelectDropdown } from "@/components/ui/multi-select-dropdown";
import {
  Select,
  SelectContent,
  SelectGroup,
  SelectItem,
  SelectLabel,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import {
  Table,
  TableBody,
  TableCell,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import {
  SECTION_FRAME_CLASS,
  SECTION_TABLE_HEAD_ROW_CLASS,
  SECTION_TABLE_ROW_CLASS,
  SectionTableHead,
} from "@/components/views/settings/transcoding/transcode-section-card";
import type { OpticalPreviews } from "@/components/containers/optical-disc-menu";
import {
  DiscMenuPanel,
  type DiscMenuTitle,
  hasMenuButtonThumbnail,
  JavaMenuItemAid,
  MenuButtonThumbnail,
} from "@/components/views/optical/disc-menu-panel";
import {
  OpticalPreviewsUnavailable,
  OpticalTitlePreviews,
} from "@/components/views/optical/optical-title-previews";
import {
  OpticalTitleSplit,
  type OpticalSplitting,
} from "@/components/views/optical/optical-title-split";
import { useTranslate } from "@/lib/context/translate-context";
import { cn } from "@/lib/utils";
import { formatDiscDuration } from "@/lib/utils/disc-review";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  type DiscMenu,
  type DiscMenuStop,
  type JavaMenuItem,
  type MenuButtonChoice,
  type MenuButtonPlace,
  choicePages,
  javaMenuItems,
  titleButtons,
} from "@/lib/utils/optical-menu";
import {
  type MenuLinkOutcome,
  type TitleListing,
  linkEpisodeByMenu,
  linkListedTitle,
  menuLinkChanged,
  menuTitleTags,
  nextUnlinkedEpisode,
  titleOfEpisode,
  undoMenuLink,
  unlinkEpisode,
} from "@/lib/utils/optical-menu-assign";
import {
  type AppliedSuggestion,
  type OpticalEpisodeSuggestionStatus,
  type OpticalMenuTextStatus,
  type SuggestionOrigin,
  applySuggestions,
  openSuggestions,
  suggestedBy,
  undoSuggestions,
} from "@/lib/utils/optical-episode-suggestions";
import type { OpticalPreviewAvailability } from "@/lib/graphql/optical";
import type { OpticalChapterRange } from "@/lib/utils/optical-piece-types";
import {
  type SplitTitle,
  chapterRanges,
  discTitleName,
  listedPieces,
  menuOnPieces,
  onlyWholeTitle,
  shownSplit,
  splitAway,
  splitStatusKey,
  titleCanBeSplit,
} from "@/lib/utils/optical-pieces";
import {
  titlePreviewsUnavailable,
  type PreviewsUnavailable,
} from "@/lib/utils/optical-previews";
import { PANEL_INSET_CLASS } from "@/lib/utils/panel-styles";
import {
  type OpticalEpisodeAssignments,
  type OpticalMappingRefusal,
  assignOpticalEpisodes,
  opticalMappingFlags,
  opticalTitleSeason,
  opticalTitlesGrouped,
} from "@/lib/utils/optical-mapping";

/** One disc title in the mapping table. */
export type OpticalMappingTitle = DiscMenuTitle &
  SplitTitle & {
    durationSeconds: number | null;
    /** The chapters no listed run plays, for a split title. */
    unusedChapters?: readonly OpticalChapterRange[];
    /** How many titles the disc reader made of its play items. */
    partCount?: number;
    /** A play-all: it plays listed titles one after another, not offered. */
    playAll?: boolean;
    /** It plays two listed titles: a play-all of two episodes, or one long
      episode the disc also lists in halves. */
    possiblePlayAll?: boolean;
  };

/** An episode of the series, with the season it belongs to. */
export type OpticalMappingEpisode = {
  id: string;
  label: string;
  /** The short tag shown on the menu button that plays it, `S01E03`. */
  tag: string;
  /** The season's label, as the season picker lists it. */
  season: string;
  /** The season's number; 0 for specials. */
  seasonNumber: number;
};

/**
 * The suggestions for the disc: where TheDiscDB's lookup stands, `LOADING`
 * while asked for, where the text of the disc's menu stands, null until
 * answered, and the episode suggested for each title and what suggests it,
 * by title id.
 */
export type OpticalSuggestionsView = {
  status: OpticalEpisodeSuggestionStatus | "LOADING";
  menuText: OpticalMenuTextStatus | null;
  byTitle: ReadonlyMap<string, string>;
  origins: ReadonlyMap<string, SuggestionOrigin>;
};

/** What a suggestion comes from, as its row says it. */
const ORIGIN_KEYS: Record<SuggestionOrigin, string> = {
  THE_DISC_DB: "optical.suggestions.sourceTheDiscDb",
  MENU_TEXT: "optical.suggestions.sourceMenuText",
  BOTH: "optical.suggestions.sourceBoth",
};

const ALL_SEASONS = "__all__";

/**
 * The menu's column and the titles' beside it: the table takes the width it
 * needs, the menu gets the rest.
 */
export const OPTICAL_MAPPING_COLUMNS_CLASS =
  "lg:grid-cols-[minmax(0,1fr)_minmax(0,32rem)] xl:grid-cols-[minmax(0,1fr)_minmax(0,38rem)]";

/** The table of disc titles and the episodes each holds. */
export function OpticalMappingTable({
  id,
  titles,
  episodes,
  assignments,
  season = null,
  highlighted,
  previews,
  previewsUnavailable,
  previewAvailability = null,
  buttons = null,
  javaItems = null,
  locked = false,
  refusal = null,
  suggested = null,
  origins,
  followed = null,
  splitting = null,
  onAcceptSuggestion,
  onAssignmentsChange,
}: {
  id: string;
  titles: readonly OpticalMappingTitle[];
  episodes: readonly OpticalMappingEpisode[];
  assignments: OpticalEpisodeAssignments;
  /** The season whose episodes are offered; every season when null. */
  season?: string | null;
  /** Titles the chosen menu button leads to. */
  highlighted: ReadonlySet<string>;
  previews: OpticalPreviews;
  /** Why no title can be previewed; null when titles can be. */
  previewsUnavailable: PreviewsUnavailable | null;
  /**
   * Which titles can be previewed while the disc is copied; null once every
   * title is here.
   */
  previewAvailability?: ReadonlyMap<string, OpticalPreviewAvailability> | null;
  /** The menu button that leads to each title, when the menu is read. */
  buttons?: ReadonlyMap<string, MenuButtonPlace> | null;
  /** The item of a Java menu that plays each title, when it was run. */
  javaItems?: ReadonlyMap<string, JavaMenuItem> | null;
  /**
   * A confirmed mapping is shown, not edited, and offers no previews: they
   * help to choose.
   */
  locked?: boolean;
  /** The last confirmation's refusal, shown on the rows it concerns. */
  refusal?: OpticalMappingRefusal | null;
  /** The episode suggested for each title not holding it yet, by title id. */
  suggested?: ReadonlyMap<string, string> | null;
  /** What each title's suggestion comes from, by title id. */
  origins?: ReadonlyMap<string, SuggestionOrigin>;
  /**
   * Every suggestion made, by title id: a title that followed its own keeps
   * the line's room, so linking never shortens the page under the menu.
   */
  followed?: ReadonlyMap<string, string> | null;
  /** Splitting titles by their chapters; null where it is not offered. */
  splitting?: OpticalSplitting | null;
  /** Link a title's suggested episode, as the operator accepted it. */
  onAcceptSuggestion?: (titleId: string, episodeId: string) => void;
  onAssignmentsChange: (next: OpticalEpisodeAssignments) => void;
}) {
  const t = useTranslate();
  const [playing, setPlaying] = useState<string | null>(null);
  const unavailableId = selectorId(id, "previews-unavailable");
  // A choice opened again starts with every preview closed.
  useEffect(() => {
    if (locked) setPlaying(null);
  }, [locked]);
  // Buttons whose words the disc painted into their page are shown by its
  // background.
  const { requestBackground } = previews;
  useEffect(() => {
    if (locked || !buttons) return;
    for (const { page, button } of buttons.values()) {
      if (button.backgroundArea) requestBackground(page);
    }
  }, [locked, buttons, requestBackground]);
  const columns = locked ? 3 : 4;
  // The title whose chapters are open.
  const [splitOpen, setSplitOpen] = useState<string | null>(null);
  const pieces = useMemo(() => listedPieces(titles), [titles]);
  const wholeTitle = useMemo(() => onlyWholeTitle(titles), [titles]);
  // A title's parts, a playlist's items or runs of chapters, are listed
  // under it, in playing order.
  const rows = useMemo(() => opticalTitlesGrouped(titles), [titles]);
  const labels = useMemo(
    () => new Map(titles.map((title) => [title.id, title.label])),
    [titles],
  );
  const flags = useMemo(
    () =>
      opticalMappingFlags(
        titles.map((title) => title.id),
        assignments,
      ),
    [titles, assignments],
  );
  const episodeLabels = useMemo(
    () => new Map(episodes.map((episode) => [episode.id, episode.label])),
    [episodes],
  );
  const seasonOf = useMemo(
    () => new Map(episodes.map((episode) => [episode.id, episode.season])),
    [episodes],
  );

  const options = useMemo(
    () =>
      episodes.map((episode, index) => ({
        value: episode.id,
        label: episode.label,
        season: episode.season,
        id: selectorId(id, "episode", index),
      })),
    [episodes, id],
  );
  // Each season's options, built once, so a row reads its season's list
  // instead of filtering every episode.
  const optionsBySeason = useMemo(() => {
    const map = new Map<string, typeof options>();
    for (const option of options) {
      const list = map.get(option.season);
      if (list) list.push(option);
      else map.set(option.season, [option]);
    }
    return map;
  }, [options]);
  const offeredFor = (ownSeason: string | null, chosen: readonly string[]) => {
    const shown = ownSeason ?? season;
    const base =
      ownSeason !== null && season !== null && ownSeason !== season
        ? []
        : shown === null
          ? options
          : (optionsBySeason.get(shown) ?? []);
    // A title's own episodes stay offered whatever season is shown.
    const missing = chosen.some(
      (episodeId) => !base.some((option) => option.value === episodeId),
    );
    return missing
      ? options.filter(
          (option) => chosen.includes(option.value) || base.includes(option),
        )
      : base;
  };

  const table = (
    // On a phone each row stacks: the title and its length, then the episode
    // picker beside the preview button.
    <Table id={id} className="max-sm:block sm:min-w-[30rem]">
      <TableHeader className="max-sm:sr-only">
        <TableRow className={SECTION_TABLE_HEAD_ROW_CLASS}>
          <SectionTableHead>{t("optical.mapping.discTitle")}</SectionTableHead>
          <SectionTableHead>{t("label.duration")}</SectionTableHead>
          <SectionTableHead>{t("optical.mapping.episodes")}</SectionTableHead>
          {locked ? null : (
            <SectionTableHead>
              <span className="sr-only">{t("label.actions")}</span>
            </SectionTableHead>
          )}
        </TableRow>
      </TableHeader>
      <TableBody className="max-sm:block">
        {rows.map((title, index) => {
          const rowId = selectorId(id, "title", index);
          const chosen = assignments.get(title.id) ?? [];
          // One title is one file in one season folder: once it holds an
          // episode, only that season's episodes are offered for it. A
          // title's own episodes stay offered whatever season is shown.
          const ownSeason = opticalTitleSeason(chosen, seasonOf);
          const offered = offeredFor(ownSeason, chosen);
          const refused = refusal?.titleIds.has(title.id) ?? false;
          const isPlaying = !locked && playing === title.id;
          const noPreview = titlePreviewsUnavailable(
            previewsUnavailable,
            previewAvailability,
            title.id,
          );
          // Said once over the table when it holds for every title, else in
          // the title's own row.
          const ownReason =
            !locked && previewsUnavailable === null ? noPreview : null;
          const ownReasonId = selectorId(
            rowId,
            "preview",
            isPlaying ? "unavailable" : "not-yet",
          );
          const button = buttons?.get(title.id);
          const thumbnail =
            button && hasMenuButtonThumbnail(button, previews.backgroundPath)
              ? button
              : undefined;
          const javaItem = javaItems?.get(title.id);
          const open = locked ? undefined : suggested?.get(title.id);
          const suggestion =
            open ?? (locked ? undefined : followed?.get(title.id));
          const origin = origins?.get(title.id);
          const isSplit = pieces.has(title.id);
          const splittable =
            splitting !== null && !locked && titleCanBeSplit(title);
          const isSplitOpen = splittable && splitOpen === title.id;
          // Said in the list when no title is split and this is the only
          // one; the chapters say it for any title.
          const statusKey =
            splitting !== null &&
            !locked &&
            !isSplitOpen &&
            title.id === wholeTitle &&
            title.splitStatus
              ? splitStatusKey(title.splitStatus)
              : null;
          return (
            <Fragment key={title.id}>
              <TableRow
                id={rowId}
                data-highlighted={highlighted.has(title.id) || undefined}
                className={cn(
                  SECTION_TABLE_ROW_CLASS,
                  "max-sm:grid max-sm:grid-cols-[minmax(0,1fr)_auto] max-sm:items-start max-sm:gap-2 max-sm:p-3",
                  (thumbnail || javaItem) && "border-b-0",
                  highlighted.has(title.id) &&
                    "bg-[rgba(var(--scry-accent-rgb),0.1)]",
                )}
              >
                <TableCell
                  className={cn(
                    "align-top max-sm:p-0 sm:min-w-[11rem]",
                    title.partOf && "sm:pl-8",
                  )}
                >
                  <div className="font-medium whitespace-nowrap text-[var(--scry-ink2)]">
                    {title.label}
                  </div>
                  {title.partOf && title.partOf.item !== null ? (
                    <div className="text-xs text-muted-foreground">
                      {t("optical.mapping.partOf", {
                        number: title.partOf.item + 1,
                        title:
                          labels.get(title.partOf.titleId) ??
                          discTitleName(title.partOf.titleId, t),
                      })}
                    </div>
                  ) : null}
                  {(title.partCount ?? 0) > 1 ? (
                    <div className="text-xs text-muted-foreground">
                      {t("optical.mapping.playsParts", {
                        count: title.partCount ?? 0,
                      })}
                    </div>
                  ) : null}
                  {title.possiblePlayAll ? (
                    <div
                      id={selectorId(rowId, "possible-play-all")}
                      className="text-xs text-muted-foreground"
                    >
                      {t("optical.mapping.possiblePlayAll")}
                    </div>
                  ) : null}
                  {isSplit && (title.unusedChapters ?? []).length > 0 ? (
                    <div
                      id={selectorId(rowId, "unused-chapters")}
                      className="text-xs text-muted-foreground"
                    >
                      {t("optical.split.unused", {
                        chapters: chapterRanges(title.unusedChapters ?? []),
                      })}
                    </div>
                  ) : null}
                  {statusKey ? (
                    <div
                      id={selectorId(rowId, "split-status")}
                      className="text-xs text-muted-foreground"
                    >
                      {t(statusKey)}
                    </div>
                  ) : null}
                  {splittable ? (
                    <Button
                      id={selectorId(rowId, "split")}
                      type="button"
                      variant="ghost"
                      size="xs"
                      className="mt-1 -ml-2"
                      aria-expanded={isSplitOpen}
                      aria-label={t("optical.split.heading", {
                        title: title.label,
                      })}
                      onClick={() =>
                        setSplitOpen((current) =>
                          current === title.id ? null : title.id,
                        )
                      }
                    >
                      <Scissors aria-hidden="true" />
                      {t("optical.split.open")}
                    </Button>
                  ) : null}
                </TableCell>
                <TableCell className="align-top whitespace-nowrap tabular-nums max-sm:p-0 max-sm:text-right">
                  {formatDiscDuration(title.durationSeconds) ??
                    t("label.unknown")}
                </TableCell>
                <TableCell className="align-top max-sm:min-w-0 max-sm:p-0 sm:w-full sm:max-w-0 sm:min-w-[11rem]">
                  {isSplit ? (
                    <div
                      id={selectorId(rowId, "split-into")}
                      className="text-xs text-muted-foreground"
                    >
                      {t("optical.split.parentNotOffered")}
                    </div>
                  ) : title.playAll ? (
                    <div
                      id={selectorId(rowId, "play-all")}
                      className="text-xs text-muted-foreground"
                    >
                      {t("optical.mapping.playAllNotOffered")}
                    </div>
                  ) : locked ? (
                    <div
                      id={selectorId(rowId, "episodes")}
                      className={
                        chosen.length > 0
                          ? "text-[var(--scry-ink2)]"
                          : "text-muted-foreground"
                      }
                    >
                      {chosen.length > 0
                        ? chosen
                            .map((episodeId) => episodeLabels.get(episodeId))
                            .filter(Boolean)
                            .join(", ")
                        : t("optical.mapping.notImported")}
                    </div>
                  ) : (
                    <MultiSelectDropdown
                      id={selectorId(rowId, "episodes")}
                      optionIdPrefix={selectorId(rowId, "episodes")}
                      size="compact"
                      options={offered}
                      selectedValues={[...chosen]}
                      onSelectedValuesChange={(values) =>
                        onAssignmentsChange(
                          assignOpticalEpisodes(assignments, title.id, values),
                        )
                      }
                      ariaLabel={t("optical.mapping.chooseEpisodes", {
                        title: title.label,
                      })}
                      triggerLabel={
                        chosen.length > 0
                          ? chosen
                              .map((episodeId) => episodeLabels.get(episodeId))
                              .filter(Boolean)
                              .join(", ")
                          : t("optical.mapping.chooseEpisodesPlaceholder")
                      }
                    />
                  )}
                  {suggestion !== undefined ? (
                    <div
                      id={selectorId(rowId, "suggestion")}
                      className={cn(
                        "mt-1 flex flex-wrap items-center gap-x-2 text-xs text-muted-foreground",
                        open === undefined && "hidden",
                      )}
                    >
                      <span className="flex min-w-0 items-center gap-1">
                        <Sparkles
                          className="h-3 w-3 shrink-0"
                          aria-hidden="true"
                        />
                        <span className="min-w-0">
                          {t("optical.suggestions.suggested", {
                            episode:
                              episodeLabels.get(suggestion) ??
                              t("label.unknown"),
                          })}
                          {origin ? <> · {t(ORIGIN_KEYS[origin])}</> : null}
                        </span>
                      </span>
                      {onAcceptSuggestion ? (
                        <Button
                          id={selectorId(rowId, "suggestion", "accept")}
                          type="button"
                          variant="ghost"
                          size="xs"
                          aria-label={t("optical.suggestions.acceptLabel", {
                            episode:
                              episodeLabels.get(suggestion) ??
                              t("label.unknown"),
                            title: title.label,
                          })}
                          onClick={() =>
                            onAcceptSuggestion(title.id, suggestion)
                          }
                        >
                          <Check aria-hidden="true" />
                          {t("optical.suggestions.accept")}
                        </Button>
                      ) : null}
                    </div>
                  ) : null}
                  {flags.overlapping.has(title.id) ? (
                    <div className="mt-1">
                      <Badge tone="negative" className="whitespace-normal">
                        {t("optical.mapping.overlap")}
                      </Badge>
                    </div>
                  ) : null}
                  {refused && refusal ? (
                    <p
                      id={selectorId(rowId, "refused")}
                      role="alert"
                      className="mt-1 text-xs text-[var(--scry-danger-text)]"
                    >
                      {refusal.message}
                    </p>
                  ) : null}
                  {ownReason && !isPlaying ? (
                    <div className="mt-1">
                      <OpticalPreviewsUnavailable
                        id={ownReasonId}
                        reason={ownReason}
                      />
                    </div>
                  ) : null}
                </TableCell>
                {locked ? null : (
                  <TableCell className="text-right align-top whitespace-nowrap max-sm:p-0">
                    <Button
                      id={selectorId(rowId, "clip")}
                      type="button"
                      variant="outline"
                      size="sm"
                      aria-expanded={isPlaying}
                      aria-describedby={
                        previewsUnavailable
                          ? unavailableId
                          : ownReason
                            ? ownReasonId
                            : undefined
                      }
                      title={
                        isPlaying
                          ? t("optical.preview.hide")
                          : t("optical.preview.show")
                      }
                      onClick={() =>
                        setPlaying((current) =>
                          current === title.id ? null : title.id,
                        )
                      }
                    >
                      <Eye aria-hidden="true" />
                      {/* Beside the menu the column is narrow: the icon alone
                          until the dialog is wide enough for the word. */}
                      <span className="lg:max-xl:sr-only">
                        {isPlaying
                          ? t("optical.preview.hide")
                          : t("optical.preview.show")}
                      </span>
                    </Button>
                  </TableCell>
                )}
              </TableRow>
              {thumbnail || javaItem ? (
                // A line of its own: a wide button must not set the width of
                // the title column and push the others out of the table.
                <TableRow
                  className={cn(
                    "max-sm:block",
                    highlighted.has(title.id) &&
                      "bg-[rgba(var(--scry-accent-rgb),0.1)]",
                  )}
                >
                  <TableCell
                    colSpan={columns}
                    className={cn(
                      "pt-0 max-sm:block sm:max-w-0",
                      title.partOf && "sm:pl-8",
                    )}
                  >
                    {thumbnail ? (
                      <MenuButtonThumbnail
                        id={selectorId(rowId, "button")}
                        place={thumbnail}
                        backgroundPath={previews.backgroundPath}
                        onBackgroundGone={
                          locked ? undefined : previews.backgroundGone
                        }
                        label={t("optical.mapping.menuButton", {
                          title: title.label,
                        })}
                      />
                    ) : javaItem ? (
                      <JavaMenuItemAid
                        id={selectorId(rowId, "button")}
                        item={javaItem}
                        label={t("optical.mapping.menuButton", {
                          title: title.label,
                        })}
                      />
                    ) : null}
                  </TableCell>
                </TableRow>
              ) : null}
              {isSplitOpen && splitting ? (
                <TableRow className="max-sm:block">
                  <TableCell
                    colSpan={columns}
                    className="max-sm:block sm:max-w-0"
                  >
                    <OpticalTitleSplit
                      id={selectorId(rowId, "split", "chapters")}
                      title={title}
                      split={
                        splitting.splits.get(title.id) ??
                        shownSplit(title, pieces)
                      }
                      listing={splitting.listing}
                      refusal={
                        splitting.refusal &&
                        splitting.refusal.titleId === title.id
                          ? splitting.refusal.message
                          : null
                      }
                      onSplit={(split) => splitting.onSplit(title.id, split)}
                      onFollowMenu={
                        splitting.menuAvailable &&
                        splitting.splits.has(title.id)
                          ? () => splitting.onFollowMenu(title.id)
                          : undefined
                      }
                    />
                  </TableCell>
                </TableRow>
              ) : null}
              {isPlaying ? (
                <TableRow
                  id={selectorId(rowId, "previews")}
                  className="max-sm:block"
                >
                  {/* The frames scroll inside the cell; they never widen
                      the table past its column. */}
                  <TableCell
                    colSpan={columns}
                    className="max-sm:block sm:max-w-0"
                  >
                    {/* Without previews the row still opens and says why,
                        as the line over a long table may be out of view. */}
                    {noPreview ? (
                      <OpticalPreviewsUnavailable
                        id={selectorId(rowId, "preview", "unavailable")}
                        reason={noPreview}
                      />
                    ) : (
                      <OpticalTitlePreviews
                        id={selectorId(rowId, "preview")}
                        titleId={title.id}
                        durationSeconds={title.durationSeconds}
                        previews={previews}
                      />
                    )}
                  </TableCell>
                </TableRow>
              ) : null}
            </Fragment>
          );
        })}
      </TableBody>
    </Table>
  );
  return (
    <div className="space-y-3">
      {previewsUnavailable && !locked ? (
        <OpticalPreviewsUnavailable
          id={unavailableId}
          reason={previewsUnavailable}
        />
      ) : null}
      <div className={SECTION_FRAME_CLASS}>{table}</div>
    </div>
  );
}

/** What the last click in the linking row or the menu did, said under it. */
type LinkNotice =
  | { kind: "LINK"; episodeId: string; outcome: MenuLinkOutcome }
  | { kind: "UNLINKED"; episodeId: string }
  | { kind: "UNDONE"; episodeId: string }
  /** The clicked button's title is being listed before it is linked. */
  | { kind: "LISTING"; episodeId: string; titleId: string };

/** What the last suggestion action did, said in the suggestions line. */
type SuggestionNotice =
  | { kind: "ACCEPTED"; episodeId: string; outcome: MenuLinkOutcome }
  | { kind: "USED"; applied: readonly AppliedSuggestion[] }
  | { kind: "UNDONE" };

/**
 * The series mapping layout: the disc's menu beside its titles. With a menu
 * to click, the operator picks an episode, then clicks through the menu to
 * the button that plays it: that links the episode to the button's title
 * and moves on to the next unlinked episode. The table edits the same
 * assignments, and is the whole way to map a disc without a menu. Side by
 * side on a wide screen, stacked on a narrow one.
 */
export function OpticalSeriesMapping({
  id = "optical-series-mapping",
  showMenu = true,
  menu: discMenu,
  menuDrawing = false,
  menuStopped = null,
  previews,
  previewsUnavailable,
  previewAvailability = null,
  titles,
  episodes,
  assignments,
  locked = false,
  refusal = null,
  onChangeConfirmed,
  onTitleWanted,
  suggestions = null,
  splitting = null,
  onAssignmentsChange,
}: {
  id?: string;
  /** Without it the table stands alone, as when no copy of the whole disc
      is made to read a menu from. */
  showMenu?: boolean;
  /** Null until it is first read. */
  menu: DiscMenu | null;
  /** The server is drawing the menu. */
  menuDrawing?: boolean;
  /** The menu's last read was refused. */
  menuStopped?: DiscMenuStop | null;
  previews: OpticalPreviews;
  /** Why no title can be previewed; null when titles can be. */
  previewsUnavailable: PreviewsUnavailable | null;
  /**
   * Which titles can be previewed while the disc is copied; null once every
   * title is here.
   */
  previewAvailability?: ReadonlyMap<string, OpticalPreviewAvailability> | null;
  titles: readonly OpticalMappingTitle[];
  episodes: readonly OpticalMappingEpisode[];
  assignments: OpticalEpisodeAssignments;
  /** The confirmed mapping is shown read-only. */
  locked?: boolean;
  /** The last confirmation's refusal, shown on the rows it concerns. */
  refusal?: OpticalMappingRefusal | null;
  /** Offered while the application takes a new confirmation. */
  onChangeConfirmed?: () => void;
  /**
   * A menu button leads to a title the table does not list yet: list it,
   * whatever its length, and say how asking ended.
   */
  onTitleWanted?: (titleId: string) => Promise<TitleListing>;
  /** TheDiscDB's suggestions; null when none are asked for. */
  suggestions?: OpticalSuggestionsView | null;
  /** Splitting titles by their chapters; null where it is not offered. */
  splitting?: OpticalSplitting | null;
  onAssignmentsChange: (next: OpticalEpisodeAssignments) => void;
}) {
  const t = useTranslate();
  // Each button leads to the listed run that holds its chapter.
  const menu = useMemo(
    () => (discMenu ? menuOnPieces(discMenu, titles) : null),
    [discMenu, titles],
  );
  const buttons = useMemo(
    () => (menu?.status === "AVAILABLE" ? titleButtons(menu) : null),
    [menu],
  );
  const javaItems = useMemo(
    () => (menu?.status === "JAVA" ? javaMenuItems(menu) : null),
    [menu],
  );
  const clickable =
    menu?.status === "AVAILABLE" && choicePages(menu).length > 0;
  const [highlighted, setHighlighted] = useState<ReadonlySet<string>>(
    () => new Set(),
  );
  const [season, setSeason] = useState<string | null>(null);
  const seasons = useMemo(
    () => [...new Set(episodes.map((episode) => episode.season))],
    [episodes],
  );
  const seasonOf = useMemo(
    () => new Map(episodes.map((episode) => [episode.id, episode.season])),
    [episodes],
  );
  const episodeLabels = useMemo(
    () => new Map(episodes.map((episode) => [episode.id, episode.label])),
    [episodes],
  );
  const tagOf = useMemo(
    () => new Map(episodes.map((episode) => [episode.id, episode.tag])),
    [episodes],
  );
  const titleLabels = useMemo(
    () => new Map(titles.map((title) => [title.id, title.label])),
    [titles],
  );
  const holders = useMemo(() => titleOfEpisode(assignments), [assignments]);
  const tags = useMemo(
    () => menuTitleTags(assignments, tagOf),
    [assignments, tagOf],
  );
  // Suggestions are offered only while the mapping can be edited, and only
  // until followed.
  const open = useMemo(
    () =>
      suggestions && !locked
        ? openSuggestions(assignments, suggestions.byTitle)
        : new Map<string, string>(),
    [suggestions, locked, assignments],
  );
  const suggestedTags = useMemo(
    () =>
      new Map(
        [...open].flatMap(([titleId, episodeId]) => {
          const tag = tagOf.get(episodeId);
          return tag ? [[titleId, tag] as const] : [];
        }),
      ),
    [open, tagOf],
  );
  const listedIds = useMemo(
    () => new Set(titles.map((title) => title.id)),
    [titles],
  );
  const usable = useMemo(
    () => applySuggestions(assignments, open, listedIds),
    [assignments, open, listedIds],
  );
  const [lastSuggestionNotice, setSuggestionNotice] =
    useState<SuggestionNotice | null>(null);
  // A link to a title split differently since is neither told nor undone.
  const linkGone = (outcome: MenuLinkOutcome) =>
    ("titleId" in outcome && splitAway(outcome.titleId, titles)) ||
    (outcome.kind === "MOVED" && splitAway(outcome.fromTitleId, titles));
  const suggestionNotice =
    lastSuggestionNotice?.kind === "ACCEPTED" &&
    linkGone(lastSuggestionNotice.outcome)
      ? null
      : lastSuggestionNotice;

  // The episode the next menu click links: the one picked here while it is
  // offered, else the first unlinked one.
  const [picked, setPicked] = useState<string | null>(null);
  const offered = useMemo(
    () =>
      episodes.filter(
        (episode) => season === null || episode.season === season,
      ),
    [episodes, season],
  );
  const linking =
    picked !== null && offered.some((episode) => episode.id === picked)
      ? picked
      : nextUnlinkedEpisode(episodes, assignments, null, season);
  const linkingTitle = linking !== null ? (holders.get(linking) ?? null) : null;
  const [lastNotice, setNotice] = useState<LinkNotice | null>(null);
  const notice =
    lastNotice?.kind === "LINK" && linkGone(lastNotice.outcome)
      ? null
      : lastNotice;

  const titleName = (titleId: string) =>
    titleLabels.get(titleId) ?? discTitleName(titleId, t);
  const episodeName = (episodeId: string) =>
    episodeLabels.get(episodeId) ?? t("label.unknown");

  const assigning = clickable && !locked && episodes.length > 0;
  const selected = useMemo(() => {
    const set = new Set(highlighted);
    if (assigning && linkingTitle !== null) set.add(linkingTitle);
    return set;
  }, [highlighted, assigning, linkingTitle]);

  // A title the list left out is linked when its listing arrives, against
  // the assignments current then; nothing is applied once unmounted.
  const latest = useRef({ assignments, episodes, season, mounted: true });
  useEffect(() => {
    latest.current = { assignments, episodes, season, mounted: true };
  }, [assignments, episodes, season]);
  useEffect(
    () => () => {
      latest.current.mounted = false;
    },
    [],
  );

  const applyLink = (
    episodeId: string,
    result: { next: OpticalEpisodeAssignments; outcome: MenuLinkOutcome },
    now: {
      episodes: readonly OpticalMappingEpisode[];
      season: string | null;
    },
  ) => {
    setNotice({ kind: "LINK", episodeId, outcome: result.outcome });
    if (!menuLinkChanged(result.outcome)) return;
    onAssignmentsChange(result.next);
    setPicked(
      nextUnlinkedEpisode(now.episodes, result.next, episodeId, now.season),
    );
  };

  // A listed play-all takes no episode, as a menu's play-all button does
  // not.
  const titleChoice = (titleId: string): MenuButtonChoice =>
    titles.some((title) => title.id === titleId && title.playAll) ||
    titles.some(
      (title) => title.partOf?.chapters && title.partOf.titleId === titleId,
    )
      ? { kind: "PLAY_ALL", titleIds: [titleId] }
      : { kind: "TITLE", titleId, chapter: null };

  const chooseTitle = (titleId: string) => {
    setHighlighted(new Set([titleId]));
    const listed = titles.some((title) => title.id === titleId);
    if (!listed) {
      if (!onTitleWanted) return;
      const listing = onTitleWanted(titleId);
      if (!assigning || linking === null) return;
      const episodeId = linking;
      setNotice({ kind: "LISTING", episodeId, titleId });
      void listing.then((answer) => {
        const now = latest.current;
        if (!now.mounted) return;
        const result = linkListedTitle(
          now.assignments,
          episodeId,
          titleId,
          answer,
          seasonOf,
        );
        if (result === null) {
          setNotice(null);
          return;
        }
        applyLink(episodeId, result, now);
      });
      return;
    }
    if (!assigning || linking === null) return;
    applyLink(
      linking,
      linkEpisodeByMenu(assignments, linking, titleChoice(titleId), seasonOf),
      { episodes, season },
    );
  };

  const unlink = () => {
    if (linking === null) return;
    onAssignmentsChange(unlinkEpisode(assignments, linking));
    setPicked(linking);
    setNotice({ kind: "UNLINKED", episodeId: linking });
  };

  const acceptSuggestion = (titleId: string, episodeId: string) => {
    const result = linkEpisodeByMenu(
      assignments,
      episodeId,
      titleChoice(titleId),
      seasonOf,
    );
    setSuggestionNotice({
      kind: "ACCEPTED",
      episodeId,
      outcome: result.outcome,
    });
    if (menuLinkChanged(result.outcome)) onAssignmentsChange(result.next);
  };

  const useSuggestions = () => {
    if (usable.applied.length === 0) return;
    onAssignmentsChange(usable.next);
    setSuggestionNotice({ kind: "USED", applied: usable.applied });
  };

  const undoSuggestion = (shown: SuggestionNotice) => {
    switch (shown.kind) {
      case "ACCEPTED":
        onAssignmentsChange(
          undoMenuLink(assignments, shown.episodeId, shown.outcome),
        );
        break;
      case "USED":
        onAssignmentsChange(undoSuggestions(assignments, shown.applied));
        break;
      case "UNDONE":
        return;
    }
    setSuggestionNotice({ kind: "UNDONE" });
  };

  const suggestionStatusText = (): string | null => {
    if (!suggestions) return null;
    switch (suggestions.status) {
      case "LOADING":
        return t("optical.suggestions.loading");
      case "OFF":
      case "NOT_SERIES":
        return null;
      case "NO_RECORD":
        return t("optical.suggestions.noRecord");
      case "NO_COMPARABLE_ID":
        return t("optical.suggestions.noComparableId");
      case "OTHER_TITLE":
        return t("optical.suggestions.otherTitle");
      case "UNAVAILABLE":
        return t("optical.suggestions.unavailable");
      case "AVAILABLE":
        return suggestedBy(suggestions.origins, "THE_DISC_DB")
          ? t("optical.suggestions.available")
          : t("optical.suggestions.noMatch");
    }
  };

  const menuTextStatusText = (): string | null => {
    if (!suggestions) return null;
    switch (suggestions.menuText) {
      case null:
      case "NOT_SERIES":
      case "NO_MENU":
      case "NOT_READY":
        return null;
      case "UNAVAILABLE":
        return t("optical.suggestions.menuUnavailable");
      case "READING":
        return t("optical.suggestions.menuReading");
      case "FAILED":
        return t("optical.suggestions.menuFailed");
      case "READ":
        return suggestedBy(suggestions.origins, "MENU_TEXT")
          ? t("optical.suggestions.menuAvailable")
          : t("optical.suggestions.menuNoMatch");
    }
  };

  const suggestionNoticeText = (shown: SuggestionNotice): string => {
    switch (shown.kind) {
      case "USED":
        return t("optical.suggestions.used");
      case "UNDONE":
        return t("optical.suggestions.undone");
      case "ACCEPTED":
        break;
    }
    const outcome = shown.outcome;
    const episode = episodeName(shown.episodeId);
    switch (outcome.kind) {
      case "LINKED":
        return t("optical.assign.linked", {
          episode,
          title: titleName(outcome.titleId),
        });
      case "ADDED":
        return t("optical.assign.added", {
          episode,
          others: outcome.others.map(episodeName).join(", "),
          title: titleName(outcome.titleId),
        });
      case "MOVED":
        return t("optical.assign.moved", {
          episode,
          from: titleName(outcome.fromTitleId),
          title: titleName(outcome.titleId),
        });
      case "ALREADY":
        return t("optical.assign.already", {
          episode,
          title: titleName(outcome.titleId),
        });
      case "OTHER_SEASON":
        return t("optical.assign.otherSeason", {
          title: titleName(outcome.titleId),
        });
      case "PLAY_ALL":
        return t("optical.assign.playAll");
      case "NOTHING":
        return t("optical.menu.selectsNothing");
      case "NOT_IMPORTABLE":
        return t("optical.assign.notImportable", {
          title: titleName(outcome.titleId),
        });
    }
  };
  const suggestionStatus = locked ? null : suggestionStatusText();
  const menuTextStatus = locked ? null : menuTextStatusText();
  const suggestionUndoable =
    suggestionNotice !== null &&
    (suggestionNotice.kind === "USED" ||
      (suggestionNotice.kind === "ACCEPTED" &&
        menuLinkChanged(suggestionNotice.outcome)))
      ? suggestionNotice
      : null;

  const undo = (episodeId: string, outcome: MenuLinkOutcome) => {
    onAssignmentsChange(undoMenuLink(assignments, episodeId, outcome));
    setPicked(episodeId);
    setNotice({ kind: "UNDONE", episodeId });
  };

  const noticeText = (shown: LinkNotice): string => {
    const episode = episodeName(shown.episodeId);
    switch (shown.kind) {
      case "UNLINKED":
        return t("optical.assign.unlinked", { episode });
      case "UNDONE":
        return t("optical.assign.undone", { episode });
      case "LISTING":
        return t("optical.assign.listing", {
          title: titleName(shown.titleId),
        });
      case "LINK":
        break;
    }
    const outcome = shown.outcome;
    switch (outcome.kind) {
      case "LINKED":
        return t("optical.assign.linked", {
          episode,
          title: titleName(outcome.titleId),
        });
      case "ADDED":
        return t("optical.assign.added", {
          episode,
          others: outcome.others.map(episodeName).join(", "),
          title: titleName(outcome.titleId),
        });
      case "MOVED":
        return t("optical.assign.moved", {
          episode,
          from: titleName(outcome.fromTitleId),
          title: titleName(outcome.titleId),
        });
      case "ALREADY":
        return t("optical.assign.already", {
          episode,
          title: titleName(outcome.titleId),
        });
      case "OTHER_SEASON":
        return t("optical.assign.otherSeason", {
          title: titleName(outcome.titleId),
        });
      case "PLAY_ALL":
        return t("optical.assign.playAll");
      case "NOTHING":
        return t("optical.menu.selectsNothing");
      case "NOT_IMPORTABLE":
        return t("optical.assign.notImportable", {
          title: titleName(outcome.titleId),
        });
    }
  };
  const undoable =
    notice?.kind === "LINK" && menuLinkChanged(notice.outcome) ? notice : null;
  const warns =
    notice?.kind === "LINK" &&
    (notice.outcome.kind === "PLAY_ALL" ||
      notice.outcome.kind === "OTHER_SEASON" ||
      notice.outcome.kind === "ADDED" ||
      notice.outcome.kind === "NOT_IMPORTABLE");

  return (
    <div
      id={id}
      className={cn("grid gap-4", showMenu && OPTICAL_MAPPING_COLUMNS_CLASS)}
    >
      {showMenu ? (
        // The menu stays in view while a long title list scrolls past it.
        <div className="min-w-0 space-y-2 lg:sticky lg:top-0 lg:self-start">
          {assigning ? (
            <div id={selectorId(id, "linking")}>
              <div className="flex items-end gap-2">
                <div className="flex min-w-0 flex-1 flex-col gap-1">
                  <label
                    htmlFor={selectorId(id, "linking", "episode")}
                    className="text-xs font-medium text-muted-foreground"
                  >
                    {t("optical.assign.episode")}
                  </label>
                  <Select
                    value={linking ?? ""}
                    onValueChange={(value) => {
                      setPicked(value);
                      setNotice(null);
                    }}
                  >
                    <SelectTrigger
                      id={selectorId(id, "linking", "episode")}
                      size="compact"
                      className="w-full"
                    >
                      <SelectValue
                        placeholder={t(
                          linking === null
                            ? "optical.assign.allLinked"
                            : "optical.assign.choose",
                        )}
                      />
                    </SelectTrigger>
                    <SelectContent>
                      {(season === null ? seasons : [season]).map((label) => (
                        <SelectGroup key={label}>
                          {seasons.length > 1 ? (
                            <SelectLabel>{label}</SelectLabel>
                          ) : null}
                          {offered
                            .filter((episode) => episode.season === label)
                            .map((episode) => {
                              const on = holders.get(episode.id);
                              return (
                                <SelectItem key={episode.id} value={episode.id}>
                                  {episode.label}
                                  {on !== undefined ? (
                                    <span className="ml-1 text-muted-foreground">
                                      {t("optical.assign.onTitle", {
                                        title: titleName(on),
                                      })}
                                    </span>
                                  ) : null}
                                </SelectItem>
                              );
                            })}
                        </SelectGroup>
                      ))}
                    </SelectContent>
                  </Select>
                </div>
                {/* Always there, so the menu below never moves. */}
                <Button
                  id={selectorId(id, "linking", "unlink")}
                  type="button"
                  variant="outline"
                  size="sm"
                  disabled={linkingTitle === null}
                  onClick={unlink}
                >
                  <Unlink aria-hidden="true" />
                  {t("optical.assign.unlink")}
                </Button>
              </div>
            </div>
          ) : null}
          <DiscMenuPanel
            menu={menu}
            drawing={menuDrawing}
            stopped={menuStopped}
            titles={titles}
            selected={selected}
            backgroundPath={(page) => previews.backgroundPath(page)}
            onPageShown={locked ? undefined : previews.requestBackground}
            onBackgroundGone={locked ? undefined : previews.backgroundGone}
            idPrefix={selectorId(id, "menu")}
            reachesUnlisted={onTitleWanted !== undefined}
            tags={tags}
            suggestedTags={suggestedTags.size > 0 ? suggestedTags : undefined}
            hint={assigning ? t("optical.assign.instructions") : undefined}
            status={
              assigning ? (
                <div
                  id={selectorId(id, "linking", "status")}
                  role="status"
                  aria-live="polite"
                  // One height whatever it says, so nothing under it moves.
                  className="flex h-12 items-start gap-2 overflow-y-auto text-xs sm:h-14"
                >
                  {notice ? (
                    <>
                      <span
                        className={cn(
                          "min-w-0 flex-1",
                          warns
                            ? "text-[var(--scry-warning-text)]"
                            : "text-muted-foreground",
                        )}
                      >
                        {noticeText(notice)}
                      </span>
                      {undoable ? (
                        <Button
                          id={selectorId(id, "linking", "undo")}
                          type="button"
                          variant="ghost"
                          size="xs"
                          onClick={() =>
                            undo(undoable.episodeId, undoable.outcome)
                          }
                        >
                          <Undo2 aria-hidden="true" />
                          {t("optical.assign.undo")}
                        </Button>
                      ) : null}
                    </>
                  ) : null}
                </div>
              ) : null
            }
            onChoosePlayAll={
              assigning
                ? () => {
                    if (linking === null) return;
                    setNotice({
                      kind: "LINK",
                      episodeId: linking,
                      outcome: { kind: "PLAY_ALL" },
                    });
                  }
                : undefined
            }
            onChooseTitle={chooseTitle}
          />
        </div>
      ) : null}
      <div className="min-w-0 space-y-3">
        <div className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2">
          {locked ? (
            <div className="flex flex-1 flex-wrap items-center justify-between gap-2">
              <p className="text-xs text-muted-foreground">
                {t("optical.mapping.confirmed")}
              </p>
              {onChangeConfirmed ? (
                <Button
                  id={selectorId(id, "change")}
                  type="button"
                  variant="outline"
                  size="sm"
                  onClick={onChangeConfirmed}
                >
                  {t("optical.mapping.change")}
                </Button>
              ) : null}
            </div>
          ) : (
            <p className="min-w-[14rem] flex-1 text-xs text-muted-foreground">
              {t("optical.mapping.intro")}
            </p>
          )}
          {seasons.length > 1 && !locked ? (
            <div className="flex items-center gap-2">
              <label
                htmlFor={selectorId(id, "season")}
                className="text-xs font-medium text-muted-foreground"
              >
                {t("optical.mapping.season")}
              </label>
              <Select
                value={season ?? ALL_SEASONS}
                onValueChange={(value) =>
                  setSeason(value === ALL_SEASONS ? null : value)
                }
              >
                <SelectTrigger
                  id={selectorId(id, "season")}
                  size="compact"
                  className="w-44"
                >
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value={ALL_SEASONS}>
                    {t("optical.mapping.allSeasons")}
                  </SelectItem>
                  {seasons.map((label) => (
                    <SelectItem key={label} value={label}>
                      {label}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>
          ) : null}
        </div>
        {suggestionStatus !== null || menuTextStatus !== null ? (
          <div
            id={selectorId(id, "suggestions")}
            className={cn(PANEL_INSET_CLASS, "space-y-1 px-3 py-2 text-xs")}
          >
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div className="min-w-0 space-y-1 text-muted-foreground">
                {suggestionStatus !== null ? (
                  <p
                    id={selectorId(id, "suggestions", "status")}
                    className="flex min-w-0 items-center gap-1.5"
                  >
                    {suggestions?.status === "LOADING" ? (
                      <LoadingMark className="h-3 w-3 shrink-0" />
                    ) : (
                      <Sparkles
                        className="h-3 w-3 shrink-0"
                        aria-hidden="true"
                      />
                    )}
                    {suggestionStatus}
                  </p>
                ) : null}
                {menuTextStatus !== null ? (
                  <p
                    id={selectorId(id, "suggestions", "menu-text")}
                    className="flex min-w-0 items-center gap-1.5"
                  >
                    {suggestions?.menuText === "READING" ? (
                      <LoadingMark className="h-3 w-3 shrink-0" />
                    ) : (
                      <Sparkles
                        className="h-3 w-3 shrink-0"
                        aria-hidden="true"
                      />
                    )}
                    {menuTextStatus}
                  </p>
                ) : null}
              </div>
              {suggestions && suggestions.byTitle.size > 0 ? (
                <Button
                  id={selectorId(id, "suggestions", "use")}
                  type="button"
                  variant="outline"
                  size="xs"
                  disabled={usable.applied.length === 0}
                  onClick={useSuggestions}
                >
                  <Check aria-hidden="true" />
                  {t("optical.suggestions.useAll")}
                </Button>
              ) : null}
            </div>
            <div
              id={selectorId(id, "suggestions", "notice")}
              role="status"
              aria-live="polite"
              className="flex flex-wrap items-center gap-x-2"
            >
              {suggestionNotice ? (
                <>
                  <span className="text-muted-foreground">
                    {suggestionNoticeText(suggestionNotice)}
                  </span>
                  {suggestionUndoable ? (
                    <Button
                      id={selectorId(id, "suggestions", "undo")}
                      type="button"
                      variant="ghost"
                      size="xs"
                      onClick={() => undoSuggestion(suggestionUndoable)}
                    >
                      <Undo2 aria-hidden="true" />
                      {t("optical.assign.undo")}
                    </Button>
                  ) : null}
                </>
              ) : null}
            </div>
          </div>
        ) : null}
        {/* Always there, so what it says is announced. */}
        <p
          id={selectorId(id, "split", "cleared")}
          role="status"
          aria-live="polite"
          className={
            splitting && splitting.cleared.length > 0
              ? "text-xs text-[var(--scry-warning-text)]"
              : "sr-only"
          }
        >
          {splitting && splitting.cleared.length > 0
            ? t("optical.split.cleared", {
                episodes: splitting.cleared.map(episodeName).join(", "),
              })
            : null}
        </p>
        <OpticalMappingTable
          id={selectorId(id, "titles")}
          titles={titles}
          episodes={episodes}
          assignments={assignments}
          season={season}
          highlighted={selected}
          previews={previews}
          previewsUnavailable={previewsUnavailable}
          previewAvailability={previewAvailability}
          buttons={buttons}
          javaItems={javaItems}
          locked={locked}
          refusal={refusal}
          suggested={open}
          origins={suggestions?.origins}
          followed={suggestions?.byTitle}
          splitting={splitting}
          onAcceptSuggestion={acceptSuggestion}
          onAssignmentsChange={onAssignmentsChange}
        />
      </div>
    </div>
  );
}
