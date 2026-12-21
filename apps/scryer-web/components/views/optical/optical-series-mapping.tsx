import { Fragment, useEffect, useMemo, useRef, useState } from "react";
import { Eye, Undo2, Unlink } from "lucide-react";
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
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import type { OpticalPreviews } from "@/components/containers/optical-disc-menu";
import {
  DiscMenuPanel,
  type DiscMenuTitle,
  MenuButtonThumbnail,
} from "@/components/views/optical/disc-menu-panel";
import { OpticalTitlePreviews } from "@/components/views/optical/optical-title-previews";
import { useTranslate } from "@/lib/context/translate-context";
import { cn } from "@/lib/utils";
import { formatDiscDuration } from "@/lib/utils/disc-review";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  type DiscMenu,
  type DiscMenuStop,
  type MenuButtonPlace,
  choicePages,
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
  type OpticalEpisodeAssignments,
  type OpticalMappingRefusal,
  assignOpticalEpisodes,
  opticalMappingFlags,
  opticalTitleSeason,
  opticalTitlesGrouped,
} from "@/lib/utils/optical-mapping";

/** One disc title in the mapping table. */
export type OpticalMappingTitle = DiscMenuTitle & {
  durationSeconds: number | null;
  /** The playlist and play item, from 0, the disc reader made it of. */
  partOf?: { titleId: string; item: number } | null;
  /** How many titles the disc reader made of its play items. */
  partCount?: number;
};

/** An episode of the series, with the season it belongs to. */
export type OpticalMappingEpisode = {
  id: string;
  label: string;
  /** The short tag shown on the menu button that plays it, `S01E03`. */
  tag: string;
  /** The season's label, as the season picker lists it. */
  season: string;
};

const ALL_SEASONS = "__all__";

/** The table of disc titles and the episodes each holds. */
export function OpticalMappingTable({
  id,
  titles,
  episodes,
  assignments,
  season = null,
  highlighted,
  previews,
  buttons = null,
  locked = false,
  refusal = null,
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
  /** Null until the disc's read is ready. */
  previews: OpticalPreviews | null;
  /** The menu button that leads to each title, when the menu is read. */
  buttons?: ReadonlyMap<string, MenuButtonPlace> | null;
  /** A confirmed mapping is shown, not edited. */
  locked?: boolean;
  /** The last confirmation's refusal, shown on the rows it concerns. */
  refusal?: OpticalMappingRefusal | null;
  onAssignmentsChange: (next: OpticalEpisodeAssignments) => void;
}) {
  const t = useTranslate();
  const [playing, setPlaying] = useState<string | null>(null);
  // Each title the disc reader made of a playlist's items is listed under
  // that playlist, in item order.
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

  return (
    <Table id={id} className="min-w-[32rem]">
      <TableHeader>
        <TableRow>
          <TableHead>{t("optical.mapping.discTitle")}</TableHead>
          <TableHead>{t("label.duration")}</TableHead>
          <TableHead>{t("optical.mapping.episodes")}</TableHead>
          <TableHead />
        </TableRow>
      </TableHeader>
      <TableBody>
        {rows.map((title, index) => {
          const rowId = selectorId(id, "title", index);
          const chosen = assignments.get(title.id) ?? [];
          // One title is one file in one season folder: once it holds an
          // episode, only that season's episodes are offered for it. A
          // title's own episodes stay offered whatever season is shown.
          const ownSeason = opticalTitleSeason(chosen, seasonOf);
          const offered = offeredFor(ownSeason, chosen);
          const refused = refusal?.titleIds.has(title.id) ?? false;
          const isPlaying = playing === title.id && previews !== null;
          const button = buttons?.get(title.id);
          return (
            <Fragment key={title.id}>
              <TableRow
                id={rowId}
                data-highlighted={highlighted.has(title.id) || undefined}
                className={cn(
                  highlighted.has(title.id) &&
                    "bg-[rgba(var(--scry-accent-rgb),0.1)]",
                )}
              >
                <TableCell className={cn("align-top", title.partOf && "pl-8")}>
                  <div className="font-medium whitespace-nowrap text-[var(--scry-ink2)]">
                    {title.label}
                  </div>
                  {title.partOf ? (
                    <div className="text-xs text-muted-foreground">
                      {t("optical.mapping.partOf", {
                        number: title.partOf.item + 1,
                        title:
                          labels.get(title.partOf.titleId) ??
                          t("mediaFile.discTitleIdentity", {
                            id: title.partOf.titleId,
                          }),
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
                  {button ? (
                    <MenuButtonThumbnail
                      id={selectorId(rowId, "button")}
                      place={button}
                      label={t("optical.mapping.menuButton", {
                        title: title.label,
                      })}
                    />
                  ) : null}
                </TableCell>
                <TableCell className="align-top whitespace-nowrap tabular-nums">
                  {formatDiscDuration(title.durationSeconds) ??
                    t("label.unknown")}
                </TableCell>
                <TableCell className="w-full min-w-[11rem] max-w-0 align-top">
                  {locked ? (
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
                </TableCell>
                <TableCell className="align-top">
                  <Button
                    id={selectorId(rowId, "clip")}
                    type="button"
                    variant="outline"
                    size="sm"
                    disabled={previews === null}
                    aria-expanded={isPlaying}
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
                    <span className="sr-only xl:not-sr-only">
                      {isPlaying
                        ? t("optical.preview.hide")
                        : t("optical.preview.show")}
                    </span>
                  </Button>
                </TableCell>
              </TableRow>
              {isPlaying && previews ? (
                <TableRow id={selectorId(rowId, "previews")}>
                  {/* The frames scroll inside the cell; they never widen
                      the table past its column. */}
                  <TableCell colSpan={4} className="max-w-0">
                    <OpticalTitlePreviews
                      id={selectorId(rowId, "preview")}
                      titleId={title.id}
                      durationSeconds={title.durationSeconds}
                      previews={previews}
                    />
                  </TableCell>
                </TableRow>
              ) : null}
            </Fragment>
          );
        })}
      </TableBody>
    </Table>
  );
}

/** What the last click in the linking row or the menu did, said under it. */
type LinkNotice =
  | { kind: "LINK"; episodeId: string; outcome: MenuLinkOutcome }
  | { kind: "UNLINKED"; episodeId: string }
  | { kind: "UNDONE"; episodeId: string }
  /** The clicked button's title is being listed before it is linked. */
  | { kind: "LISTING"; episodeId: string; titleId: string };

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
  menu,
  menuDrawing = false,
  menuStopped = null,
  previews,
  titles,
  episodes,
  assignments,
  locked = false,
  refusal = null,
  onChangeConfirmed,
  onTitleWanted,
  onAssignmentsChange,
}: {
  id?: string;
  /** Null until it is first read. */
  menu: DiscMenu | null;
  /** The server is drawing the menu. */
  menuDrawing?: boolean;
  /** The menu's last read was refused. */
  menuStopped?: DiscMenuStop | null;
  /** Null until the disc's read is ready. */
  previews: OpticalPreviews | null;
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
  onAssignmentsChange: (next: OpticalEpisodeAssignments) => void;
}) {
  const t = useTranslate();
  const buttons = useMemo(
    () => (menu?.status === "AVAILABLE" ? titleButtons(menu) : null),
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
  const [notice, setNotice] = useState<LinkNotice | null>(null);

  const titleName = (titleId: string) =>
    titleLabels.get(titleId) ??
    t("mediaFile.discTitleIdentity", { id: titleId });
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
      linkEpisodeByMenu(
        assignments,
        linking,
        { kind: "TITLE", titleId, chapter: null },
        seasonOf,
      ),
      { episodes, season },
    );
  };

  const unlink = () => {
    if (linking === null) return;
    onAssignmentsChange(unlinkEpisode(assignments, linking));
    setPicked(linking);
    setNotice({ kind: "UNLINKED", episodeId: linking });
  };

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
      className="grid gap-4 lg:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]"
    >
      <div className="min-w-0 space-y-2">
        {assigning ? (
          <div id={selectorId(id, "linking")} className="space-y-2">
            <div className="flex flex-wrap items-end gap-2">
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
              {linkingTitle !== null ? (
                <Button
                  id={selectorId(id, "linking", "unlink")}
                  type="button"
                  variant="outline"
                  size="sm"
                  onClick={unlink}
                >
                  <Unlink aria-hidden="true" />
                  {t("optical.assign.unlink")}
                </Button>
              ) : null}
            </div>
            <div
              id={selectorId(id, "linking", "status")}
              role="status"
              aria-live="polite"
              className="flex min-h-5 flex-wrap items-center gap-x-2 text-xs"
            >
              {notice ? (
                <>
                  <span
                    className={
                      warns
                        ? "text-[var(--scry-warning-text)]"
                        : "text-muted-foreground"
                    }
                  >
                    {noticeText(notice)}
                  </span>
                  {undoable ? (
                    <Button
                      id={selectorId(id, "linking", "undo")}
                      type="button"
                      variant="ghost"
                      size="xs"
                      onClick={() => undo(undoable.episodeId, undoable.outcome)}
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
        <DiscMenuPanel
          menu={menu}
          drawing={menuDrawing}
          stopped={menuStopped}
          titles={titles}
          selected={selected}
          backgroundPath={(page) => previews?.backgroundPath(page) ?? null}
          onPageShown={previews?.requestBackground}
          onBackgroundGone={previews?.backgroundGone}
          idPrefix={selectorId(id, "menu")}
          reachesUnlisted={onTitleWanted !== undefined}
          tags={tags}
          hint={assigning ? t("optical.assign.instructions") : undefined}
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
      <div className="min-w-0 space-y-3">
        {locked ? (
          <div className="flex flex-wrap items-center justify-between gap-2">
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
          <p className="text-xs text-muted-foreground">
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
        <div className="overflow-x-auto">
          <OpticalMappingTable
            id={selectorId(id, "titles")}
            titles={titles}
            episodes={episodes}
            assignments={assignments}
            season={season}
            highlighted={selected}
            previews={previews}
            buttons={buttons}
            locked={locked}
            refusal={refusal}
            onAssignmentsChange={onAssignmentsChange}
          />
        </div>
      </div>
    </div>
  );
}
