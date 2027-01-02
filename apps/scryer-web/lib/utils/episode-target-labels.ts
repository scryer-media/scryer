import type { Translate } from "@/components/root/types";
import type { EpisodeTargetPickerLabels } from "@/components/common/episode-target-picker";

/** The words of the episode picker where a file or a disc title is imported. */
export function manualImportTargetLabels(
  t: Translate,
): EpisodeTargetPickerLabels {
  return {
    unassigned: t("mediaInfo.discSkip"),
    seriesMovies: t("monitorSelection.seriesMovies"),
    seasonGroup: (season) => t("episodeAssign.seasonGroup", { season }),
    filterPlaceholder: t("episodeAssign.filterPlaceholder"),
    filterLabel: t("queue.manualImportTargetFilterLabel"),
    listLabel: t("queue.manualImportTargetListLabel"),
    noMatches: t("queue.manualImportTargetNoMatches"),
    selectPlaceholder: t("queue.manualImportTargetSelectPlaceholder"),
  };
}
