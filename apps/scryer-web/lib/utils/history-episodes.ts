// Relative import so this module stays loadable by plain `node --test`.
import { episodeTitleOrTba } from "./episode-title.ts";

export type HistoryEpisodeDisplay = {
  id: string;
  seasonNumber: string | number | null;
  episodeNumber: string | number | null;
  episodeLabel: string | null;
  title: string | null;
};

function episodeNumberValue(value: string | number | null): number {
  const match = String(value ?? "").match(/\d+/);
  return match ? Number.parseInt(match[0], 10) : Number.MAX_SAFE_INTEGER;
}

export function compareHistoryEpisodes(
  left: HistoryEpisodeDisplay | null,
  right: HistoryEpisodeDisplay | null,
): number {
  if (!left || !right) {
    return left ? -1 : right ? 1 : 0;
  }

  return (
    episodeNumberValue(left.seasonNumber) -
      episodeNumberValue(right.seasonNumber) ||
    episodeNumberValue(left.episodeNumber) -
      episodeNumberValue(right.episodeNumber) ||
    left.id.localeCompare(right.id)
  );
}

/** The episode's number and title; just "Episode" for one no longer known. */
export function formatHistoryEpisodeLabel(
  episode: HistoryEpisodeDisplay | null,
  t: (key: string) => string,
): string {
  if (!episode) {
    return t("pageFilters.itemEpisode");
  }

  const seasonNumber = episodeNumberValue(episode.seasonNumber);
  const episodeNumber = episodeNumberValue(episode.episodeNumber);
  const numberedLabel =
    seasonNumber !== Number.MAX_SAFE_INTEGER &&
    episodeNumber !== Number.MAX_SAFE_INTEGER
      ? `S${String(seasonNumber).padStart(2, "0")}E${String(episodeNumber).padStart(2, "0")}`
      : null;
  const label =
    numberedLabel ||
    episode.episodeLabel?.trim() ||
    t("pageFilters.itemEpisode");
  const title = episodeTitleOrTba(episode.title, t);

  return title !== label ? `${label} · ${title}` : label;
}

/**
 * What names a file a grab was compared with: the episodes it holds. The
 * episodes come from the event's own lookup; while one of them is missing
 * there, their number is told instead. A film's file has no episodes.
 */
export function historyComparisonLabel(
  episodeIds: readonly string[],
  episodesById: ReadonlyMap<string, HistoryEpisodeDisplay>,
  t: (key: string, values?: Record<string, string | number>) => string,
): string {
  if (episodeIds.length === 0) return t("mediaInfo.sectionFile");
  const episodes = episodeIds.flatMap((id) => episodesById.get(id) ?? []);
  if (episodes.length < episodeIds.length) {
    return episodeIds.length === 1
      ? t("history.episodeCountSingle")
      : t("history.episodeCountMultiple", { count: episodeIds.length });
  }
  return episodes
    .sort(compareHistoryEpisodes)
    .map((episode) => formatHistoryEpisodeLabel(episode, t))
    .join(", ");
}
