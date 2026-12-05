import assert from "node:assert/strict";
import test from "node:test";

import type { DownloadDisplayState } from "@/lib/types/download-queue";
import type { ReleaseQueueScope } from "@/lib/types/releases";
import {
  collectActiveDownloadEpisodeIds,
  coveredEpisodeIdsForQueueItem,
  episodeQueueProgressIsIndeterminate,
  type EpisodeDownloadActivityInput,
} from "./episode-download-activity.ts";

function queueItem(
  displayState: DownloadDisplayState,
  episodeId: string | null = null,
  queueScope: ReleaseQueueScope | null = null,
): EpisodeDownloadActivityInput {
  return { displayState, episodeId, queueScope };
}

test("collects active episode ids from direct, set, and collection queue scopes", () => {
  const activeEpisodeIds = collectActiveDownloadEpisodeIds(
    [
      queueItem("DOWNLOADING", "episode-direct"),
      queueItem("QUEUED", null, {
        __typename: "EpisodeScopePayload",
        episodeId: "episode-scope",
      }),
      queueItem("IMPORT_PENDING", null, {
        __typename: "EpisodeSetScopePayload",
        episodeIds: ["episode-set-1", "episode-set-2"],
      }),
      queueItem("POST_PROCESSING", null, {
        __typename: "CollectionScopePayload",
        collectionId: "collection-1",
      }),
    ],
    {
      "collection-1": [
        { id: "episode-collection-1" },
        { id: "episode-collection-2" },
      ],
    },
  );

  assert.deepEqual([...activeEpisodeIds].sort(), [
    "episode-collection-1",
    "episode-collection-2",
    "episode-direct",
    "episode-scope",
    "episode-set-1",
    "episode-set-2",
  ]);
});

test("inert items do not mask active work for the same episode", () => {
  const activeEpisodeIds = collectActiveDownloadEpisodeIds(
    [
      queueItem("PAUSED", "episode-1"),
      queueItem("FAILED", "episode-2"),
      queueItem("IMPORTING", "episode-1"),
    ],
    {},
  );

  assert.deepEqual([...activeEpisodeIds], ["episode-1"]);
});

const seasonPack: ReleaseQueueScope = {
  __typename: "CollectionScopePayload",
  collectionId: "season-1",
};
const seasonEpisodes = {
  "season-1": [{ id: "episode-1" }, { id: "episode-2" }, { id: "episode-3" }],
};

test("a season pack stops covering episodes it has already imported", () => {
  const pack = {
    ...queueItem("IMPORTING", null, seasonPack),
    queuedAt: "2026-12-05T10:00:00Z",
  };
  const files = {
    "episode-1": [{ createdAt: "2026-12-05T10:20:00Z" }],
    "episode-2": [{ createdAt: "2026-12-05T10:21:00Z" }],
  };

  assert.deepEqual(
    [...collectActiveDownloadEpisodeIds([pack], seasonEpisodes, files)],
    ["episode-3"],
  );
  assert.deepEqual(coveredEpisodeIdsForQueueItem(pack, seasonEpisodes, files), [
    "episode-3",
  ]);
});

test("an upgrade pack still covers episodes whose files predate it", () => {
  const pack = {
    ...queueItem("DOWNLOADING", null, seasonPack),
    queuedAt: "2026-12-05T10:00:00Z",
  };
  const files = {
    "episode-1": [{ createdAt: "2026-11-01T08:00:00Z" }],
    "episode-2": [{ createdAt: "2026-11-01T08:00:00Z" }],
  };

  assert.deepEqual(
    [...collectActiveDownloadEpisodeIds([pack], seasonEpisodes, files)].sort(),
    ["episode-1", "episode-2", "episode-3"],
  );
});

test("a single-episode download keeps its episode even after a file appears", () => {
  const single = {
    ...queueItem("IMPORTING", "episode-1"),
    queuedAt: "2026-12-05T10:00:00Z",
  };
  const files = { "episode-1": [{ createdAt: "2026-12-05T10:20:00Z" }] };

  assert.deepEqual(
    [...collectActiveDownloadEpisodeIds([single], seasonEpisodes, files)],
    ["episode-1"],
  );
});

test("a pack's per-episode bar is indeterminate while it imports file by file", () => {
  assert.equal(
    episodeQueueProgressIsIndeterminate({
      displayState: "IMPORTING",
      queueScope: seasonPack,
    }),
    true,
  );
  assert.equal(
    episodeQueueProgressIsIndeterminate({
      displayState: "IMPORTING",
      queueScope: { __typename: "EpisodeScopePayload", episodeId: "episode-1" },
    }),
    false,
  );
  assert.equal(
    episodeQueueProgressIsIndeterminate({
      displayState: "DOWNLOADING",
      queueScope: seasonPack,
    }),
    false,
  );
  assert.equal(
    episodeQueueProgressIsIndeterminate({
      displayState: "QUEUED",
      queueScope: null,
    }),
    true,
  );
});
