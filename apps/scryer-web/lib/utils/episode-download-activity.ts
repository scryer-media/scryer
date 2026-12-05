import type { DownloadQueueItem } from "@/lib/types/download-queue";
import { isPendingDownloadQueueItem } from "./catalog-download-activity.ts";

export type EpisodeDownloadActivityInput = Pick<
  DownloadQueueItem,
  "displayState" | "episodeId" | "queueScope"
> &
  Partial<Pick<DownloadQueueItem, "queuedAt">>;

type EpisodeIdRecord = {
  id: string;
};

type EpisodeFileRecord = {
  createdAt: string;
};

export type EpisodeFilesByEpisodeId = Readonly<
  Record<string, readonly EpisodeFileRecord[] | undefined>
>;

export function coversMultipleEpisodes(
  item: Pick<DownloadQueueItem, "queueScope">,
): boolean {
  const typename = item.queueScope?.__typename;
  return (
    typename === "EpisodeSetScopePayload" ||
    typename === "CollectionScopePayload"
  );
}

// A season pack or episode set imports its files one at a time, so an episode
// that gained a file after the download was queued is already done. Files from
// before the download (an upgrade) do not count.
function episodeImportedFromQueueItem(
  item: EpisodeDownloadActivityInput,
  files: readonly EpisodeFileRecord[] | undefined,
): boolean {
  if (!files?.length || !item.queuedAt || !coversMultipleEpisodes(item)) {
    return false;
  }
  const queuedAt = Date.parse(item.queuedAt);
  if (Number.isNaN(queuedAt)) {
    return false;
  }
  return files.some((file) => Date.parse(file.createdAt) >= queuedAt);
}

export function coveredEpisodeIdsForQueueItem(
  item: EpisodeDownloadActivityInput,
  episodesByCollection: Readonly<Record<string, readonly EpisodeIdRecord[]>>,
  filesByEpisodeId?: EpisodeFilesByEpisodeId,
): string[] {
  const episodeIds = new Set<string>();
  if (item.episodeId) {
    episodeIds.add(item.episodeId);
  }

  const scope = item.queueScope;
  if (scope?.__typename === "EpisodeScopePayload") {
    episodeIds.add(scope.episodeId);
  } else if (scope?.__typename === "EpisodeSetScopePayload") {
    for (const episodeId of scope.episodeIds) {
      episodeIds.add(episodeId);
    }
  } else if (scope?.__typename === "CollectionScopePayload") {
    for (const episode of episodesByCollection[scope.collectionId] ?? []) {
      episodeIds.add(episode.id);
    }
  }

  if (!filesByEpisodeId) {
    return [...episodeIds];
  }
  return [...episodeIds].filter(
    (episodeId) =>
      !episodeImportedFromQueueItem(item, filesByEpisodeId[episodeId]),
  );
}

export function collectActiveDownloadEpisodeIds(
  items: readonly EpisodeDownloadActivityInput[],
  episodesByCollection: Readonly<Record<string, readonly EpisodeIdRecord[]>>,
  filesByEpisodeId?: EpisodeFilesByEpisodeId,
): Set<string> {
  const episodeIds = new Set<string>();
  for (const item of items) {
    if (!isPendingDownloadQueueItem(item)) {
      continue;
    }

    for (const episodeId of coveredEpisodeIdsForQueueItem(
      item,
      episodesByCollection,
      filesByEpisodeId,
    )) {
      episodeIds.add(episodeId);
    }
  }
  return episodeIds;
}

// During a multi-episode import the transfer counters describe only the file
// being copied right now, so a per-episode bar built from them restarts with
// every file.
export function episodeQueueProgressIsIndeterminate(
  item: Pick<DownloadQueueItem, "displayState" | "queueScope">,
): boolean {
  return (
    item.displayState === "QUEUED" ||
    (item.displayState === "IMPORTING" && coversMultipleEpisodes(item))
  );
}
