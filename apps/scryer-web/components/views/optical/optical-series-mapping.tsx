import { Fragment, useMemo, useState } from "react";
import { Eye } from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { MultiSelectDropdown } from "@/components/ui/multi-select-dropdown";
import {
  Select,
  SelectContent,
  SelectItem,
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
  titleButtons,
} from "@/lib/utils/optical-menu";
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
    <Table id={id} className="min-w-[36rem]">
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
                <TableCell className="w-full min-w-[14rem] max-w-0 align-top">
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

/**
 * The series mapping layout: the disc's menu beside its titles. Choosing an
 * episode's menu button highlights the disc title it plays, so it can be
 * mapped to the right episode. Side by side on a wide screen, stacked on a
 * narrow one.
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
   * whatever its length.
   */
  onTitleWanted?: (titleId: string) => void;
  onAssignmentsChange: (next: OpticalEpisodeAssignments) => void;
}) {
  const t = useTranslate();
  const buttons = useMemo(
    () => (menu?.status === "AVAILABLE" ? titleButtons(menu) : null),
    [menu],
  );
  const [highlighted, setHighlighted] = useState<ReadonlySet<string>>(
    () => new Set(),
  );
  const [season, setSeason] = useState<string | null>(null);
  const seasons = useMemo(
    () => [...new Set(episodes.map((episode) => episode.season))],
    [episodes],
  );
  return (
    <div
      id={id}
      className="grid gap-4 lg:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]"
    >
      <DiscMenuPanel
        menu={menu}
        drawing={menuDrawing}
        stopped={menuStopped}
        titles={titles}
        selected={highlighted}
        backgroundPath={(page) => previews?.backgroundPath(page) ?? null}
        onPageShown={previews?.requestBackground}
        onBackgroundGone={previews?.backgroundGone}
        idPrefix={selectorId(id, "menu")}
        reachesUnlisted={onTitleWanted !== undefined}
        onChooseTitle={(titleId) => {
          setHighlighted(new Set([titleId]));
          if (!titles.some((title) => title.id === titleId)) {
            onTitleWanted?.(titleId);
          }
        }}
      />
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
            highlighted={highlighted}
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
