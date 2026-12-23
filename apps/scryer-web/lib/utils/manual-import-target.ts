import {
  EPISODE_TARGET_PREFIX,
  SERIES_MOVIE_TARGET_PREFIX,
  UNASSIGNED_TARGET,
  episodeTargetIds,
  episodeTargetValue,
  seriesMovieTargetValue,
} from "./episode-target.ts";

/** What a file in the Manual Import dialog is imported as. */
export type ManualImportTarget =
  | { kind: "unassigned" }
  | { kind: "movie" }
  /** The titles picked from a disc, held in the dialog's disc selections. */
  | { kind: "disc" }
  | { kind: "episodes"; episodeIds: string[] }
  | { kind: "seriesMovie"; seriesMovieLinkId: string };

export const UNASSIGNED_IMPORT_TARGET: ManualImportTarget = {
  kind: "unassigned",
};
export const MOVIE_IMPORT_TARGET: ManualImportTarget = { kind: "movie" };
export const DISC_IMPORT_TARGET: ManualImportTarget = { kind: "disc" };

const MOVIE_VALUE = "__movie__";
const DISC_VALUE = "__disc__";

export function episodesImportTarget(
  episodeIds: readonly string[],
): ManualImportTarget {
  return { kind: "episodes", episodeIds: [...episodeIds] };
}

/** The value a select control uses for a target. */
export function manualImportTargetValue(target: ManualImportTarget): string {
  switch (target.kind) {
    case "unassigned":
      return UNASSIGNED_TARGET;
    case "movie":
      return MOVIE_VALUE;
    case "disc":
      return DISC_VALUE;
    case "episodes":
      return episodeTargetValue(target.episodeIds);
    case "seriesMovie":
      return seriesMovieTargetValue(target.seriesMovieLinkId);
  }
}

/** The target a select control's value names; an unknown value is unassigned. */
export function manualImportTargetFromValue(value: string): ManualImportTarget {
  if (value === MOVIE_VALUE) return MOVIE_IMPORT_TARGET;
  if (value === DISC_VALUE) return DISC_IMPORT_TARGET;
  if (value.startsWith(EPISODE_TARGET_PREFIX)) {
    return episodesImportTarget(episodeTargetIds(value));
  }
  if (value.startsWith(SERIES_MOVIE_TARGET_PREFIX)) {
    return {
      kind: "seriesMovie",
      seriesMovieLinkId: value.slice(SERIES_MOVIE_TARGET_PREFIX.length),
    };
  }
  return UNASSIGNED_IMPORT_TARGET;
}

/** Whether two targets are the same choice, episodes in the same order. */
export function sameManualImportTarget(
  left: ManualImportTarget | undefined,
  right: ManualImportTarget | undefined,
): boolean {
  if (!left || !right) return left === right;
  return manualImportTargetValue(left) === manualImportTargetValue(right);
}
