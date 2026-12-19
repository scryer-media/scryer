import { Fragment, useMemo, useState } from "react";
import { ImageOff, Play } from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { MultiSelectDropdown } from "@/components/ui/multi-select-dropdown";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import {
  DiscMenuPanel,
  type DiscMenuTitle,
} from "@/components/views/optical/disc-menu-panel";
import { useTranslate } from "@/lib/context/translate-context";
import { cn } from "@/lib/utils";
import { formatDiscDuration } from "@/lib/utils/disc-review";
import { selectorId } from "@/lib/utils/dom-ids";
import type { DiscMenu } from "@/lib/utils/optical-menu";
import {
  type OpticalEpisodeAssignments,
  assignOpticalEpisodes,
  opticalMappingFlags,
} from "@/lib/utils/optical-mapping";

/** The number of frame slots a mapping row shows. */
const FRAME_SLOTS = 3;

/** One disc title in the mapping table. */
export type OpticalMappingTitle = DiscMenuTitle & {
  durationSeconds: number | null;
  /** The menu button that leads to this title, when the menu has one. */
  buttonImageUrl: string | null;
  /** Up to three frames; a missing one is an empty slot. */
  frameUrls: readonly (string | null)[];
  clipUrl: string | null;
};

export type OpticalMappingEpisode = { id: string; label: string };

/** A frame of a title, or an empty slot until one exists. */
function FrameSlot({ url, label }: { url: string | null; label: string }) {
  return url ? (
    <img
      src={url}
      alt={label}
      className="aspect-video w-20 shrink-0 rounded-sm object-cover"
    />
  ) : (
    <div
      role="img"
      aria-label={label}
      className="flex aspect-video w-20 shrink-0 items-center justify-center rounded-sm bg-muted text-muted-foreground"
    >
      <ImageOff className="h-3.5 w-3.5" aria-hidden="true" />
    </div>
  );
}

/** The table of disc titles and the episodes each holds. */
export function OpticalMappingTable({
  id,
  titles,
  episodes,
  assignments,
  highlighted,
  onAssignmentsChange,
}: {
  id: string;
  titles: readonly OpticalMappingTitle[];
  episodes: readonly OpticalMappingEpisode[];
  assignments: OpticalEpisodeAssignments;
  /** Titles the chosen menu button leads to. */
  highlighted: ReadonlySet<string>;
  onAssignmentsChange: (next: OpticalEpisodeAssignments) => void;
}) {
  const t = useTranslate();
  const [playing, setPlaying] = useState<string | null>(null);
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
  const options = useMemo(
    () =>
      episodes.map((episode, index) => ({
        value: episode.id,
        label: episode.label,
        id: selectorId(id, "episode", index),
      })),
    [episodes, id],
  );

  return (
    <Table id={id} className="min-w-[48rem]">
      <TableHeader>
        <TableRow>
          <TableHead>{t("optical.mapping.discTitle")}</TableHead>
          <TableHead>{t("label.duration")}</TableHead>
          <TableHead>{t("optical.mapping.frames")}</TableHead>
          <TableHead>{t("optical.mapping.episodes")}</TableHead>
          <TableHead />
        </TableRow>
      </TableHeader>
      <TableBody>
        {titles.map((title, index) => {
          const rowId = selectorId(id, "title", index);
          const chosen = assignments.get(title.id) ?? [];
          const isPlaying = playing === title.id && title.clipUrl !== null;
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
                <TableCell className="align-top">
                  <div className="space-y-1">
                    {title.buttonImageUrl ? (
                      <img
                        src={title.buttonImageUrl}
                        alt={t("optical.mapping.menuButton")}
                        className="max-h-8 max-w-40 object-contain"
                      />
                    ) : null}
                    <div className="font-medium text-[var(--scry-ink2)]">
                      {title.label}
                    </div>
                    <div className="flex flex-wrap gap-1">
                      {flags.needsEpisode.has(title.id) ? (
                        <Badge tone="warning">
                          {t("optical.mapping.needsEpisode")}
                        </Badge>
                      ) : null}
                      {flags.overlapping.has(title.id) ? (
                        <Badge tone="negative">
                          {t("optical.mapping.overlap")}
                        </Badge>
                      ) : null}
                    </div>
                  </div>
                </TableCell>
                <TableCell className="align-top tabular-nums">
                  {formatDiscDuration(title.durationSeconds) ??
                    t("label.unknown")}
                </TableCell>
                <TableCell className="align-top">
                  <div className="flex gap-1">
                    {Array.from({ length: FRAME_SLOTS }, (_, slot) => (
                      <FrameSlot
                        key={slot}
                        url={title.frameUrls[slot] ?? null}
                        label={t("optical.mapping.frame", {
                          number: slot + 1,
                        })}
                      />
                    ))}
                  </div>
                </TableCell>
                <TableCell className="w-56 align-top">
                  <MultiSelectDropdown
                    id={selectorId(rowId, "episodes")}
                    optionIdPrefix={selectorId(rowId, "episodes")}
                    size="compact"
                    options={options}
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
                </TableCell>
                <TableCell className="align-top">
                  <Button
                    id={selectorId(rowId, "clip")}
                    type="button"
                    variant="outline"
                    size="sm"
                    disabled={title.clipUrl === null}
                    aria-expanded={isPlaying}
                    onClick={() =>
                      setPlaying((current) =>
                        current === title.id ? null : title.id,
                      )
                    }
                  >
                    <Play aria-hidden="true" />
                    {isPlaying
                      ? t("optical.mapping.hideClip")
                      : t("optical.mapping.playClip")}
                  </Button>
                </TableCell>
              </TableRow>
              {isPlaying && title.clipUrl ? (
                <TableRow id={selectorId(rowId, "player")}>
                  <TableCell colSpan={5}>
                    <video
                      src={title.clipUrl}
                      controls
                      autoPlay
                      className="aspect-video w-full max-w-xl rounded-md bg-black"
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
 * The series mapping layout: the disc's menu beside its titles. Choosing a
 * menu button highlights the titles it starts. Side by side on a wide
 * screen, stacked on a narrow one.
 */
export function OpticalSeriesMapping({
  id = "optical-series-mapping",
  menu,
  titles,
  episodes,
  assignments,
  onAssignmentsChange,
}: {
  id?: string;
  /** Null while the disc is still being read. */
  menu: DiscMenu | null;
  titles: readonly OpticalMappingTitle[];
  episodes: readonly OpticalMappingEpisode[];
  assignments: OpticalEpisodeAssignments;
  onAssignmentsChange: (next: OpticalEpisodeAssignments) => void;
}) {
  const [highlighted, setHighlighted] = useState<ReadonlySet<string>>(
    () => new Set(),
  );
  return (
    <div
      id={id}
      className="grid gap-4 lg:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]"
    >
      <DiscMenuPanel
        menu={menu}
        titles={titles}
        idPrefix={selectorId(id, "menu")}
        onChoose={(resolution) => setHighlighted(new Set(resolution.titleIds))}
      />
      <OpticalMappingTable
        id={selectorId(id, "titles")}
        titles={titles}
        episodes={episodes}
        assignments={assignments}
        highlighted={highlighted}
        onAssignmentsChange={onAssignmentsChange}
      />
    </div>
  );
}
