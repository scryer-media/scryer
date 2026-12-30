/**
 * The message after a file is made primary. On a series page the file belongs
 * to an episode, or to a film linked to the series when no episode is given.
 */
export function primaryFileUpdatedKey(episodeId: string | undefined): string {
  return episodeId
    ? "status.primaryEpisodeFileUpdated"
    : "status.primaryMovieFileUpdated";
}
