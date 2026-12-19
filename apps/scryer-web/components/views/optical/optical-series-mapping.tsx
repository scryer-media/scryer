import { Fragment, useMemo, useState } from "react";
import { Eye } from "lucide-react";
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
import type { OpticalPreviews } from "@/components/containers/optical-disc-menu";
import {
  DiscMenuPanel,
  type DiscMenuTitle,
} from "@/components/views/optical/disc-menu-panel";
import { OpticalTitlePreviews } from "@/components/views/optical/optical-title-previews";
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

/** One disc title in the mapping table. */
export type OpticalMappingTitle = DiscMenuTitle & {
  durationSeconds: number | null;
};

export type OpticalMappingEpisode = { id: string; label: string };

/** The table of disc titles and the episodes each holds. */
export function OpticalMappingTable({
  id,
  titles,
  episodes,
  assignments,
  highlighted,
  previews,
  onAssignmentsChange,
}: {
  id: string;
  titles: readonly OpticalMappingTitle[];
  episodes: readonly OpticalMappingEpisode[];
  assignments: OpticalEpisodeAssignments;
  /** Titles the chosen menu button leads to. */
  highlighted: ReadonlySet<string>;
  /** Null until the disc's read is ready. */
  previews: OpticalPreviews | null;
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
          <TableHead>{t("optical.mapping.episodes")}</TableHead>
          <TableHead />
        </TableRow>
      </TableHeader>
      <TableBody>
        {titles.map((title, index) => {
          const rowId = selectorId(id, "title", index);
          const chosen = assignments.get(title.id) ?? [];
          const isPlaying = playing === title.id && previews !== null;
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
                  <TableCell colSpan={4}>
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
  previews,
  titles,
  episodes,
  assignments,
  onAssignmentsChange,
}: {
  id?: string;
  /** Null until it is first read. */
  menu: DiscMenu | null;
  /** Null until the disc's read is ready. */
  previews: OpticalPreviews | null;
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
        selected={highlighted}
        backgroundPath={(page) => previews?.backgroundPath(page) ?? null}
        onPageShown={previews?.requestBackground}
        idPrefix={selectorId(id, "menu")}
        onChooseTitle={(titleId) => setHighlighted(new Set([titleId]))}
      />
      <OpticalMappingTable
        id={selectorId(id, "titles")}
        titles={titles}
        episodes={episodes}
        assignments={assignments}
        highlighted={highlighted}
        previews={previews}
        onAssignmentsChange={onAssignmentsChange}
      />
    </div>
  );
}
