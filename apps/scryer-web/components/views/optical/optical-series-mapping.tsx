import { Fragment, useEffect, useMemo, useRef, useState } from "react";
import {
  ChevronDown,
  Eye,
  Plus,
  Scissors,
  Sparkles,
  TriangleAlert,
  X,
} from "lucide-react";
import {
  EpisodeTargetPopover,
  EpisodeTargetSelect,
} from "@/components/common/episode-target-picker";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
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
  MenuButtonThumbnail,
} from "@/components/views/optical/disc-menu-panel";
import {
  OpticalEarlyStills,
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
  type EpisodeTargetEpisode,
  episodeSelectionTargetValue,
  episodeTargetIds,
  episodeTargetValue,
  groupEpisodesBySeason,
} from "@/lib/utils/episode-target";
import { manualImportTargetLabels } from "@/lib/utils/episode-target-labels";
import {
  type DiscMenu,
  type DiscMenuStop,
  type MenuButtonPlace,
  type MenuNavState,
  titleButtons,
} from "@/lib/utils/optical-menu";
import {
  type TitleListing,
  menuTitleTags,
} from "@/lib/utils/optical-menu-assign";
import type { SuggestionOrigin } from "@/lib/utils/optical-episode-suggestions";
import type {
  OpticalEarlyPreviews,
  OpticalPreviewAvailability,
  OpticalTitleNotOffered,
} from "@/lib/graphql/optical";
import type { OpticalChapterRange } from "@/lib/utils/optical-piece-types";
import {
  type SplitTitle,
  chapterRanges,
  discTitleName,
  listedPieces,
  menuOnPieces,
  onlyWholeTitle,
  shownSplit,
  splitStatusKey,
  titleCanBeSplit,
} from "@/lib/utils/optical-pieces";
import {
  earlyStills,
  earlyStillsAwaited,
  previewsNoticeKey,
  titlePreviewsNoticeKey,
  titlePreviewsUnavailable,
  type PreviewsUnavailable,
} from "@/lib/utils/optical-previews";
import {
  type OpticalEpisodeAssignments,
  type OpticalMappingRefusal,
  opticalEpisodesOfOneSeason,
  opticalMappingFlags,
  opticalTitlesGrouped,
} from "@/lib/utils/optical-mapping";
import { withheldTitleReason } from "@/lib/utils/optical-withheld-reason";
import {
  inDiscOrder,
  withWithheldTitles,
} from "@/lib/utils/optical-withheld-rows";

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

/** An episode of the series, as it is picked and shown. */
export type OpticalMappingEpisode = EpisodeTargetEpisode & {
  label: string;
  /** The short tag shown on the menu button that plays it, `S01E03`. */
  tag: string;
  /** The season's number: a title takes episodes of one season. */
  season: number;
};

/** The episode suggested for each title and what suggests it, by title id. */
export type OpticalSuggestionsView = {
  byTitle: ReadonlyMap<string, string>;
  origins: ReadonlyMap<string, SuggestionOrigin>;
};

/** What a suggestion comes from, as its row says it. */
const ORIGIN_KEYS: Record<SuggestionOrigin, string> = {
  THE_DISC_DB: "optical.suggestions.sourceTheDiscDb",
  MENU_TEXT: "optical.suggestions.sourceMenuText",
  MENU_PAGE_LINK: "optical.suggestions.sourceMenuPageLink",
  BOTH: "optical.suggestions.sourceBoth",
};

const NO_TITLES: ReadonlySet<string> = new Set();
const NO_MOVIES: readonly never[] = [];
const NONE_WITHHELD: readonly OpticalTitleNotOffered[] = [];

/** What the episode picker offers, built once for every title's picker. */
function useEpisodePicker(episodes: readonly OpticalMappingEpisode[]) {
  const t = useTranslate();
  return useMemo(
    () => ({
      groupedEpisodes: groupEpisodesBySeason(episodes),
      targetLabels: new Map(
        episodes.map((episode) => [
          episodeTargetValue([episode.id]),
          episode.label,
        ]),
      ),
      seasonOf: new Map(
        episodes.map((episode) => [episode.id, episode.season]),
      ),
      labels: {
        ...manualImportTargetLabels(t),
        selectPlaceholder: t("optical.mapping.chooseEpisodesPlaceholder"),
      },
    }),
    [episodes, t],
  );
}
type EpisodePicker = ReturnType<typeof useEpisodePicker>;

/** A title Scryer does not offer: its line in the table says why. */
function WithheldTitleRow({
  id,
  title,
  columns,
}: {
  id: string;
  title: OpticalTitleNotOffered;
  /** How many columns the table has. */
  columns: number;
}) {
  const t = useTranslate();
  return (
    <TableRow
      id={id}
      className={cn(
        SECTION_TABLE_ROW_CLASS,
        "text-muted-foreground max-sm:grid max-sm:grid-cols-[minmax(0,1fr)_auto] max-sm:items-center max-sm:gap-2 max-sm:p-3",
      )}
    >
      <TableCell className="font-medium whitespace-nowrap max-sm:p-0">
        {discTitleName(title.discTitleId, t)}
      </TableCell>
      <TableCell className="whitespace-nowrap tabular-nums max-sm:p-0 max-sm:text-right">
        {formatDiscDuration(title.durationSeconds) ?? t("label.unknown")}
      </TableCell>
      {/* Nothing to choose or preview: the reason takes the rest. */}
      <TableCell
        colSpan={columns - 2}
        className="text-xs max-sm:col-span-2 max-sm:min-w-0 max-sm:p-0 sm:max-w-0"
      >
        {withheldTitleReason(title, t)}
      </TableCell>
    </TableRow>
  );
}

/** The table of disc titles and the episodes each holds, a line each. */
function OpticalMappingTable({
  id,
  titles,
  withheld,
  picker,
  assignments,
  filled,
  origins,
  highlighted,
  previews,
  previewsUnavailable,
  previewAvailability = null,
  earlyPreviews = null,
  buttons = null,
  locked = false,
  refusal = null,
  splitting = null,
  onChoose,
  onRemove,
}: {
  id: string;
  titles: readonly OpticalMappingTitle[];
  /** The titles Scryer does not offer, drawn at their place with why. */
  withheld: readonly OpticalTitleNotOffered[];
  picker: EpisodePicker;
  assignments: OpticalEpisodeAssignments;
  /** The titles whose episode Scryer filled in. */
  filled: ReadonlySet<string>;
  /** What each title's suggestion comes from, by title id. */
  origins?: ReadonlyMap<string, SuggestionOrigin>;
  /** The title the clicked menu button leads to. */
  highlighted: string | null;
  previews: OpticalPreviews;
  /** Why no title can be previewed; null when titles can be. */
  previewsUnavailable: PreviewsUnavailable | null;
  /**
   * Which titles can be previewed while the disc is copied; null once every
   * title is here.
   */
  previewAvailability?: ReadonlyMap<string, OpticalPreviewAvailability> | null;
  /** The stills taken ahead of the read; null before they were read. */
  earlyPreviews?: OpticalEarlyPreviews | null;
  /** The menu button that leads to each title, when the menu is read. */
  buttons?: ReadonlyMap<string, MenuButtonPlace> | null;
  /**
   * A confirmed mapping is shown, not edited, and offers no previews: they
   * help to choose.
   */
  locked?: boolean;
  /** The last confirmation's refusal, shown on the rows it concerns. */
  refusal?: OpticalMappingRefusal | null;
  /** Splitting titles by their chapters; null where it is not offered. */
  splitting?: OpticalSplitting | null;
  onChoose: (titleId: string, value: string) => void;
  onRemove?: (titleId: string) => void;
}) {
  const t = useTranslate();
  const [playing, setPlaying] = useState<string | null>(null);
  const unavailableId = selectorId(id, "previews-unavailable");
  const noticeKey = previewsNoticeKey(previewsUnavailable, earlyPreviews);
  // A choice opened again starts with every preview closed.
  useEffect(() => {
    if (locked) setPlaying(null);
  }, [locked]);
  const columns = locked ? 3 : 4;
  // The titles whose details were opened or closed here.
  const [details, setDetails] = useState<ReadonlyMap<string, boolean>>(
    () => new Map(),
  );
  // The title whose chapters are open.
  const [splitOpen, setSplitOpen] = useState<string | null>(null);
  const pieces = useMemo(() => listedPieces(titles), [titles]);
  const wholeTitle = useMemo(() => onlyWholeTitle(titles), [titles]);
  // A title's parts, a playlist's items or runs of chapters, are listed
  // under it, in playing order.
  const rows = useMemo(
    () =>
      withWithheldTitles(opticalTitlesGrouped(titles), withheld, inDiscOrder),
    [titles, withheld],
  );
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

  return (
    <div className="space-y-3">
      {noticeKey && !locked ? (
        <OpticalPreviewsUnavailable id={unavailableId} messageKey={noticeKey} />
      ) : null}
      <div className={SECTION_FRAME_CLASS}>
        {/* On a phone each row stacks: the title and its length, then the
            episode picker, then its buttons. */}
        <Table id={id} className="max-sm:block">
          <TableHeader className="max-sm:sr-only">
            <TableRow className={SECTION_TABLE_HEAD_ROW_CLASS}>
              <SectionTableHead>
                {t("optical.mapping.discTitle")}
              </SectionTableHead>
              <SectionTableHead>{t("label.duration")}</SectionTableHead>
              <SectionTableHead className="w-full">
                {t("optical.mapping.episodes")}
              </SectionTableHead>
              {locked ? null : (
                <SectionTableHead>
                  <span className="sr-only">{t("label.actions")}</span>
                </SectionTableHead>
              )}
            </TableRow>
          </TableHeader>
          <TableBody className="max-sm:block">
            {rows.map((entry) => {
              if (entry.kind === "WITHHELD") {
                const { discTitleId } = entry.title;
                return (
                  <WithheldTitleRow
                    key={`withheld:${discTitleId}`}
                    id={selectorId(id, "withheld", discTitleId)}
                    title={entry.title}
                    columns={columns}
                  />
                );
              }
              const { title, index } = entry;
              const rowId = selectorId(id, "title", index);
              const chosen = assignments.get(title.id) ?? [];
              const refused = refusal?.titleIds.has(title.id) ?? false;
              const isPlaying = !locked && playing === title.id;
              const noPreview = titlePreviewsUnavailable(
                previewsUnavailable,
                previewAvailability,
                title.id,
              );
              const stills = earlyStills(earlyPreviews, title);
              const stillsAwaited =
                !locked && earlyStillsAwaited(earlyPreviews, title);
              const noPreviewKey = titlePreviewsNoticeKey(
                noPreview,
                earlyPreviews,
                title,
              );
              // Said once over the table when it holds for every title, else
              // with the title's own button.
              const ownReason =
                locked || noticeKey !== null ? null : noPreviewKey;
              const ownReasonId = selectorId(
                rowId,
                "preview",
                isPlaying ? "unavailable" : "not-yet",
              );
              const button = buttons?.get(title.id);
              const thumbnail =
                button && hasMenuButtonThumbnail(button) ? button : null;
              const origin = filled.has(title.id)
                ? origins?.get(title.id)
                : undefined;
              const isSplit = pieces.has(title.id);
              const splittable =
                splitting !== null && !locked && titleCanBeSplit(title);
              const isSplitOpen = splittable && splitOpen === title.id;
              // Said when no title is split and this is the only one; the
              // chapters say it for any title.
              const statusKey =
                splitting !== null &&
                !locked &&
                !isSplitOpen &&
                title.id === wholeTitle &&
                title.splitStatus
                  ? splitStatusKey(title.splitStatus)
                  : null;
              const unused = isSplit ? (title.unusedChapters ?? []) : [];
              const facts = [
                title.partOf && title.partOf.item !== null
                  ? t("optical.mapping.partOf", {
                      number: title.partOf.item + 1,
                      title:
                        labels.get(title.partOf.titleId) ??
                        discTitleName(title.partOf.titleId, t),
                    })
                  : null,
                (title.partCount ?? 0) > 1
                  ? t("optical.mapping.playsParts", {
                      count: title.partCount ?? 0,
                    })
                  : null,
                statusKey ? t(statusKey) : null,
              ].filter((fact) => fact !== null);
              const hasDetails =
                facts.length > 0 || thumbnail !== null || splittable;
              const isOpen =
                hasDetails &&
                (details.get(title.id) ?? (statusKey !== null || isSplitOpen));
              const isHighlighted = highlighted === title.id;
              const detailsId = selectorId(rowId, "details");
              return (
                <Fragment key={title.id}>
                  <TableRow
                    id={rowId}
                    data-highlighted={isHighlighted || undefined}
                    className={cn(
                      SECTION_TABLE_ROW_CLASS,
                      "max-sm:grid max-sm:grid-cols-[minmax(0,1fr)_auto] max-sm:items-center max-sm:gap-2 max-sm:p-3",
                      isHighlighted && "bg-[rgba(var(--scry-accent-rgb),0.1)]",
                    )}
                  >
                    <TableCell
                      className={cn(
                        "whitespace-nowrap max-sm:p-0",
                        title.partOf && "sm:pl-8",
                      )}
                    >
                      <span className="flex items-center gap-1.5 font-medium text-[var(--scry-ink2)]">
                        {hasDetails ? (
                          <Button
                            id={selectorId(rowId, "details", "toggle")}
                            type="button"
                            variant="outline"
                            size="icon-xs"
                            aria-expanded={isOpen}
                            aria-controls={isOpen ? detailsId : undefined}
                            aria-label={t("optical.mapping.details", {
                              title: title.label,
                            })}
                            onClick={() =>
                              setDetails((current) =>
                                new Map(current).set(title.id, !isOpen),
                              )
                            }
                          >
                            <ChevronDown
                              aria-hidden="true"
                              className={cn(
                                "transition-transform",
                                !isOpen && "-rotate-90",
                              )}
                            />
                          </Button>
                        ) : null}
                        {title.label}
                      </span>
                    </TableCell>
                    <TableCell className="whitespace-nowrap tabular-nums max-sm:p-0 max-sm:text-right">
                      {formatDiscDuration(title.durationSeconds) ??
                        t("label.unknown")}
                    </TableCell>
                    <TableCell className="max-sm:col-span-2 max-sm:min-w-0 max-sm:p-0 sm:w-full sm:max-w-0 sm:min-w-[14rem]">
                      {isSplit ? (
                        <span
                          id={selectorId(rowId, "split-into")}
                          className="text-xs text-muted-foreground"
                        >
                          {t("optical.split.parentNotOffered")}
                          {unused.length > 0 ? (
                            <span id={selectorId(rowId, "unused-chapters")}>
                              {" "}
                              {t("optical.split.unused", {
                                chapters: chapterRanges(unused),
                              })}
                            </span>
                          ) : null}
                        </span>
                      ) : title.playAll ? (
                        <span
                          id={selectorId(rowId, "play-all")}
                          className="text-xs text-muted-foreground"
                        >
                          {t("optical.mapping.playAllNotOffered")}
                        </span>
                      ) : locked ? (
                        <span
                          id={selectorId(rowId, "episodes")}
                          className={
                            chosen.length > 0
                              ? "text-[var(--scry-ink2)]"
                              : "text-muted-foreground"
                          }
                        >
                          {chosen.length > 0
                            ? chosen
                                .flatMap(
                                  (episodeId) =>
                                    picker.targetLabels.get(
                                      episodeTargetValue([episodeId]),
                                    ) ?? [],
                                )
                                .join(", ")
                            : t("optical.mapping.notImported")}
                        </span>
                      ) : (
                        <div className="flex items-center gap-2">
                          <EpisodeTargetSelect
                            triggerId={selectorId(rowId, "episodes")}
                            idPrefix={selectorId(rowId, "episodes")}
                            value={episodeSelectionTargetValue(chosen)}
                            groupedEpisodes={picker.groupedEpisodes}
                            seriesMovies={NO_MOVIES}
                            targetLabels={picker.targetLabels}
                            labels={picker.labels}
                            ariaLabel={t("optical.mapping.chooseEpisodes", {
                              title: title.label,
                            })}
                            onChange={(value) => onChoose(title.id, value)}
                          />
                          {filled.has(title.id) ? (
                            <span
                              id={selectorId(rowId, "filled")}
                              role="img"
                              className="shrink-0 text-[var(--scry-accent)]"
                              title={filledText(origin, t)}
                              aria-label={filledText(origin, t)}
                            >
                              <Sparkles
                                className="h-3.5 w-3.5"
                                aria-hidden="true"
                              />
                            </span>
                          ) : null}
                        </div>
                      )}
                      {title.possiblePlayAll && !locked ? (
                        <p
                          id={selectorId(rowId, "possible-play-all")}
                          className="mt-1 flex items-start gap-1 text-xs text-[var(--scry-warning-text)]"
                        >
                          <TriangleAlert
                            className="mt-0.5 h-3 w-3 shrink-0"
                            aria-hidden="true"
                          />
                          {t("optical.mapping.possiblePlayAll")}
                        </p>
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
                        <div className="sr-only">
                          <OpticalPreviewsUnavailable
                            id={ownReasonId}
                            messageKey={ownReason}
                          />
                        </div>
                      ) : null}
                    </TableCell>
                    {locked ? null : (
                      <TableCell className="text-right whitespace-nowrap max-sm:col-span-2 max-sm:p-0">
                        <span className="inline-flex items-center gap-2">
                          <Button
                            id={selectorId(rowId, "clip")}
                            type="button"
                            variant="outline"
                            size="sm"
                            aria-expanded={isPlaying}
                            aria-describedby={
                              noticeKey !== null
                                ? unavailableId
                                : ownReason
                                  ? ownReasonId
                                  : undefined
                            }
                            onClick={() =>
                              setPlaying((current) =>
                                current === title.id ? null : title.id,
                              )
                            }
                          >
                            <Eye aria-hidden="true" />
                            {isPlaying
                              ? t("optical.preview.hide")
                              : t("optical.preview.show")}
                            {/* Its stills are still coming. */}
                            {stillsAwaited ? (
                              <span
                                aria-hidden="true"
                                className="size-1.5 rounded-full bg-current opacity-60 motion-safe:animate-pulse"
                              />
                            ) : null}
                          </Button>
                          {onRemove ? (
                            <Button
                              id={selectorId(rowId, "remove")}
                              type="button"
                              variant="outline"
                              size="icon-sm"
                              title={t("optical.mapping.remove", {
                                title: title.label,
                              })}
                              aria-label={t("optical.mapping.remove", {
                                title: title.label,
                              })}
                              onClick={() => onRemove(title.id)}
                            >
                              <X aria-hidden="true" />
                            </Button>
                          ) : null}
                        </span>
                      </TableCell>
                    )}
                  </TableRow>
                  {isOpen ? (
                    <TableRow id={detailsId} className="max-sm:block">
                      <TableCell
                        colSpan={columns}
                        className="max-sm:block sm:max-w-0"
                      >
                        <div className="flex flex-wrap items-center gap-x-4 gap-y-2 text-xs text-muted-foreground">
                          {thumbnail ? (
                            <MenuButtonThumbnail
                              id={selectorId(rowId, "button")}
                              place={thumbnail}
                              label={t("optical.mapping.menuButton", {
                                title: title.label,
                              })}
                            />
                          ) : null}
                          {facts.map((fact) => (
                            <span key={fact}>{fact}</span>
                          ))}
                          {splittable ? (
                            <Button
                              id={selectorId(rowId, "split")}
                              type="button"
                              variant="outline"
                              size="xs"
                              aria-expanded={isSplitOpen}
                              aria-label={t("optical.split.heading", {
                                title: title.label,
                              })}
                              onClick={() => {
                                setSplitOpen((current) =>
                                  current === title.id ? null : title.id,
                                );
                                setDetails((current) =>
                                  new Map(current).set(title.id, true),
                                );
                              }}
                            >
                              <Scissors aria-hidden="true" />
                              {t("optical.split.open")}
                            </Button>
                          ) : null}
                        </div>
                        {isSplitOpen && splitting ? (
                          <div className="mt-2">
                            <OpticalTitleSplit
                              id={selectorId(rowId, "split", "chapters")}
                              title={title}
                              split={
                                splitting.splits.get(title.id) ??
                                shownSplit(title, pieces)
                              }
                              refusal={
                                splitting.refusal &&
                                splitting.refusal.titleId === title.id
                                  ? splitting.refusal.message
                                  : null
                              }
                              onSplit={(split) =>
                                splitting.onSplit(title.id, split)
                              }
                              onFollowMenu={
                                splitting.menuAvailable &&
                                splitting.splits.has(title.id)
                                  ? () => splitting.onFollowMenu(title.id)
                                  : undefined
                              }
                            />
                          </div>
                        ) : null}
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
                        <div className="space-y-2">
                          {stills.length > 0 ? (
                            <OpticalEarlyStills
                              id={selectorId(rowId, "stills")}
                              stills={stills}
                            />
                          ) : null}
                          {noPreview === null ? (
                            <OpticalTitlePreviews
                              id={selectorId(rowId, "preview")}
                              titleId={title.id}
                              durationSeconds={title.durationSeconds}
                              previews={previews}
                            />
                          ) : noPreviewKey !== null ? (
                            <OpticalPreviewsUnavailable
                              id={selectorId(rowId, "preview", "unavailable")}
                              messageKey={noPreviewKey}
                            />
                          ) : null}
                        </div>
                      </TableCell>
                    </TableRow>
                  ) : null}
                </Fragment>
              );
            })}
          </TableBody>
        </Table>
      </div>
    </div>
  );
}

/** That Scryer filled a title's episode in, and from what. */
function filledText(
  origin: SuggestionOrigin | undefined,
  t: ReturnType<typeof useTranslate>,
): string {
  const text = t("optical.suggestions.filled");
  return origin ? `${text} · ${t(ORIGIN_KEYS[origin])}` : text;
}

/** What the last click in the menu came to, when it opened no picker. */
type MenuNotice =
  | { kind: "PLAY_ALL" }
  /** The clicked button's title is being listed before its picker opens. */
  | { kind: "LISTING"; titleId: string }
  | { kind: "NOT_IMPORTABLE"; titleId: string };

/**
 * The series mapping layout: the disc's menu over its titles. A menu button
 * that plays a title opens that title's episode picker beside it, the same
 * one its row in the table has; the table is the whole way to map a disc
 * without a menu. Titles Scryer has a suggestion for are filled in already.
 */
export function OpticalSeriesMapping({
  id = "optical-series-mapping",
  showMenu = true,
  menu: discMenu,
  menuStopped = null,
  menuNav = null,
  onMenuNavChange,
  menuEnlarged = false,
  onMenuEnlargedChange,
  previews,
  previewsUnavailable,
  previewAvailability = null,
  earlyPreviews = null,
  titles,
  withheld = NONE_WITHHELD,
  removed = [],
  episodes,
  assignments,
  filled = NO_TITLES,
  suggestions = null,
  locked = false,
  refusal = null,
  splitting = null,
  onChangeConfirmed,
  onTitleWanted,
  onChoose,
  onRemove,
  onRestore,
}: {
  id?: string;
  /** Without it the table stands alone, as when no copy of the whole disc
      is made to read a menu from. */
  showMenu?: boolean;
  /** Null until it is first read. */
  menu: DiscMenu | null;
  /** The menu's last read was refused. */
  menuStopped?: DiscMenuStop | null;
  /** The menu page shown first, as `onMenuNavChange` last told it. */
  menuNav?: MenuNavState | null;
  onMenuNavChange?: (nav: MenuNavState) => void;
  menuEnlarged?: boolean;
  onMenuEnlargedChange?: (enlarged: boolean) => void;
  previews: OpticalPreviews;
  /** Why no title can be previewed; null when titles can be. */
  previewsUnavailable: PreviewsUnavailable | null;
  /**
   * Which titles can be previewed while the disc is copied; null once every
   * title is here.
   */
  previewAvailability?: ReadonlyMap<string, OpticalPreviewAvailability> | null;
  /** The stills taken ahead of the read; null before they were read. */
  earlyPreviews?: OpticalEarlyPreviews | null;
  titles: readonly OpticalMappingTitle[];
  /** The titles Scryer does not offer: the table says why, no more. */
  withheld?: readonly OpticalTitleNotOffered[];
  /** The titles removed from the list, which can be put back. */
  removed?: readonly DiscMenuTitle[];
  episodes: readonly OpticalMappingEpisode[];
  /** What each title holds, those Scryer filled in included. */
  assignments: OpticalEpisodeAssignments;
  /** The titles whose episode Scryer filled in. */
  filled?: ReadonlySet<string>;
  suggestions?: OpticalSuggestionsView | null;
  /** The confirmed mapping is shown read-only. */
  locked?: boolean;
  /** The last confirmation's refusal, shown on the rows it concerns. */
  refusal?: OpticalMappingRefusal | null;
  /** Splitting titles by their chapters; null where it is not offered. */
  splitting?: OpticalSplitting | null;
  /** Offered while the application takes a new confirmation. */
  onChangeConfirmed?: () => void;
  /**
   * A menu button leads to a title the table does not list: list it,
   * whatever its length, and say how asking ended.
   */
  onTitleWanted?: (titleId: string) => Promise<TitleListing>;
  /** The operator's choice for a title; no episode leaves it out. */
  onChoose: (titleId: string, episodeIds: readonly string[]) => void;
  onRemove?: (titleId: string) => void;
  onRestore?: (titleId: string) => void;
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
  const picker = useEpisodePicker(episodes);
  const tagOf = useMemo(
    () => new Map(episodes.map((episode) => [episode.id, episode.tag])),
    [episodes],
  );
  const tags = useMemo(
    () => menuTitleTags(assignments, tagOf),
    [assignments, tagOf],
  );
  const pieces = useMemo(() => listedPieces(titles), [titles]);
  const [highlighted, setHighlighted] = useState<string | null>(null);
  const [notice, setNotice] = useState<MenuNotice | null>(null);
  // The title whose picker is open beside the menu button that was clicked.
  const [picking, setPicking] = useState<{
    titleId: string;
    anchor: HTMLElement;
  } | null>(null);
  const selected = useMemo(
    () => new Set(highlighted === null ? [] : [highlighted]),
    [highlighted],
  );

  const titleName = (titleId: string) =>
    titles.find((title) => title.id === titleId)?.label ??
    discTitleName(titleId, t);

  const choose = (titleId: string, value: string) =>
    onChoose(
      titleId,
      opticalEpisodesOfOneSeason(
        assignments.get(titleId) ?? [],
        episodeTargetIds(value),
        picker.seasonOf,
      ),
    );

  // Only the last click's answer opens a picker, and none once closed.
  const lastClick = useRef(0);
  useEffect(
    () => () => {
      lastClick.current = -1;
    },
    [],
  );
  const chooseTitle = (titleId: string, anchor: HTMLElement) => {
    const click = ++lastClick.current;
    setHighlighted(titleId);
    setNotice(null);
    if (locked || episodes.length === 0) return;
    const title = titles.find((each) => each.id === titleId);
    if (title) {
      // A play-all, and a title split into parts, take no episode.
      if (title.playAll || pieces.has(titleId)) {
        setNotice({ kind: "PLAY_ALL" });
      } else setPicking({ titleId, anchor });
      return;
    }
    if (!onTitleWanted) return;
    setNotice({ kind: "LISTING", titleId });
    void onTitleWanted(titleId).then((answer) => {
      if (lastClick.current !== click) return;
      setNotice(
        answer === "NOT_ON_DISC" ? { kind: "NOT_IMPORTABLE", titleId } : null,
      );
      if (answer === "LISTED") setPicking({ titleId, anchor });
    });
  };
  const pickingTitle = picking
    ? titles.find((title) => title.id === picking.titleId)
    : undefined;
  const suggestedEpisode = pickingTitle
    ? suggestions?.byTitle.get(pickingTitle.id)
    : undefined;

  const noticeText = (shown: MenuNotice): string => {
    switch (shown.kind) {
      case "PLAY_ALL":
        return t("optical.assign.playAll");
      case "LISTING":
        return t("optical.assign.listing", { title: titleName(shown.titleId) });
      case "NOT_IMPORTABLE":
        return t("optical.assign.notImportable", {
          title: titleName(shown.titleId),
        });
    }
  };
  const episodeNames = (ids: readonly string[]) =>
    ids
      .map(
        (episodeId) =>
          picker.targetLabels.get(episodeTargetValue([episodeId])) ??
          t("label.unknown"),
      )
      .join(", ");

  return (
    <div id={id} className="space-y-4">
      {showMenu ? (
        <DiscMenuPanel
          menu={menu}
          stopped={menuStopped}
          titles={titles}
          selected={selected}
          idPrefix={selectorId(id, "menu")}
          reachesUnlisted={onTitleWanted !== undefined}
          tags={tags}
          filled={filled}
          opensPicker={!locked && episodes.length > 0}
          enlarged={menuEnlarged}
          onEnlargedChange={onMenuEnlargedChange}
          initialNav={menuNav}
          onNavChange={onMenuNavChange}
          status={
            // Always there, so what it says is announced.
            <p
              id={selectorId(id, "menu", "notice")}
              role="status"
              aria-live="polite"
              className={
                notice ? "text-xs text-[var(--scry-warning-text)]" : "sr-only"
              }
            >
              {notice ? noticeText(notice) : null}
            </p>
          }
          onChoosePlayAll={
            locked
              ? undefined
              : () => {
                  lastClick.current += 1;
                  setNotice({ kind: "PLAY_ALL" });
                }
          }
          onChooseTitle={chooseTitle}
        />
      ) : null}
      {picking && pickingTitle && !locked ? (
        <EpisodeTargetPopover
          key={picking.titleId}
          anchor={picking.anchor}
          idPrefix={selectorId(id, "menu", "episodes")}
          value={episodeSelectionTargetValue(
            assignments.get(picking.titleId) ?? [],
          )}
          suggestedValue={
            suggestedEpisode ? episodeTargetValue([suggestedEpisode]) : null
          }
          groupedEpisodes={picker.groupedEpisodes}
          seriesMovies={NO_MOVIES}
          labels={{
            ...picker.labels,
            listLabel: t("optical.mapping.chooseEpisodes", {
              title: pickingTitle.label,
            }),
          }}
          onChange={(value) => choose(picking.titleId, value)}
          onClose={() => setPicking(null)}
        />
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
              episodes: episodeNames(splitting.cleared),
            })
          : null}
      </p>
      {locked && onChangeConfirmed ? (
        <div className="flex justify-end">
          <Button
            id={selectorId(id, "change")}
            type="button"
            variant="outline"
            size="sm"
            onClick={onChangeConfirmed}
          >
            {t("optical.mapping.change")}
          </Button>
        </div>
      ) : null}
      <OpticalMappingTable
        id={selectorId(id, "titles")}
        titles={titles}
        withheld={withheld}
        picker={picker}
        assignments={assignments}
        filled={filled}
        origins={suggestions?.origins}
        highlighted={highlighted}
        previews={previews}
        previewsUnavailable={previewsUnavailable}
        previewAvailability={previewAvailability}
        earlyPreviews={earlyPreviews}
        buttons={buttons}
        locked={locked}
        refusal={refusal}
        splitting={splitting}
        onChoose={choose}
        onRemove={locked ? undefined : onRemove}
      />
      {onRestore && !locked && removed.length > 0 ? (
        <div
          id={selectorId(id, "removed")}
          className="flex flex-wrap items-center gap-2 text-xs text-muted-foreground"
        >
          <span>{t("optical.mapping.removed")}</span>
          {removed.map((title, index) => (
            <Button
              key={title.id}
              id={selectorId(id, "removed", index)}
              type="button"
              variant="outline"
              size="xs"
              aria-label={t("optical.mapping.restore", { title: title.label })}
              onClick={() => onRestore(title.id)}
            >
              <Plus aria-hidden="true" />
              {title.label}
            </Button>
          ))}
        </div>
      ) : null}
    </div>
  );
}
