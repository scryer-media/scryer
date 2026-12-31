import assert from "node:assert/strict";
import test from "node:test";
import type { DownloadQueueItem } from "../types/download-queue.ts";
import * as downloadQueue from "./download-queue.ts";
import { attentionReasonCodeFromWire } from "./download-queue-wire.ts";

function queueItem(
  overrides: Partial<DownloadQueueItem> = {},
): DownloadQueueItem {
  return {
    id: "qbittorrent:abc",
    titleId: "title-1",
    episodeId: null,
    titleName: "Example.Release.2026.1080p",
    facet: "MOVIE",
    isScryerOrigin: true,
    sourceProvider: null,
    clientId: "client-1",
    clientName: "qBittorrent",
    clientType: "qbittorrent",
    state: "DOWNLOADING",
    displayState: "DOWNLOADING",
    progressPercent: 42,
    supportsPause: true,
    supportsResume: true,
    importTransferPhase: null,
    importTransferBytes: null,
    importTransferTotalBytes: null,
    importTransferStartedAt: null,
    importTransferUpdatedAt: null,
    sizeBytes: 1024,
    remainingSeconds: null,
    queuedAt: "2026-08-21T10:00:00Z",
    lastUpdatedAt: "2026-08-21T10:00:00Z",
    attentionRequired: false,
    attentionReason: null,
    downloadClientItemId: "abc",
    downloadId: "scryer-download:abc",
    importStatus: null,
    importErrorCode: null,
    importErrorMessage: null,
    importedAt: null,
    deleteStatus: null,
    deleteErrorMessage: null,
    trackedState: "DOWNLOADING",
    trackedStatus: "OK",
    trackedStatusMessages: [],
    trackedMatchType: "SUBMISSION",
    seedingState: null,
    seedRatio: null,
    seedRatioGoal: null,
    seedTimeSeconds: null,
    seedTimeGoalSeconds: null,
    isPrivate: null,
    importActions: {
      manualImportInteractive: false,
      manualImportDirect: false,
      assignTitle: false,
      ignore: false,
      markFailed: false,
    },
    queueScope: null,
    ...overrides,
  };
}

test("HTTP queue refusals translate the code and preserve legacy sentences", () => {
  const item = queueItem({
    attentionReasonCode: "HTTP_RELEASE_UNKNOWN_CONTAINER",
    attentionReason: "changed server wording",
    trackedStatusMessages: ["changed server wording"],
  });
  assert.equal(
    downloadQueue.buildQueueStatusDetail(item, (key) => key),
    "httpRelease.refusal.unknownContainer",
  );
  assert.equal(
    downloadQueue.buildQueueStatusDetail(
      queueItem({
        attentionReason: "legacy server wording",
      }),
      (key) => key,
    ),
    "legacy server wording",
  );
});

test("media queue refusals translate the code and suppress duplicated server prose", () => {
  const item = queueItem({
    attentionReasonCode: "MEDIA_REFERENCES_REQUIRE_REVIEW",
    attentionReason: "changed server wording",
    importErrorMessage: "changed server wording",
    trackedStatusMessages: ["changed server wording"],
  });
  assert.equal(
    downloadQueue.buildQueueStatusDetail(item, (key) => key),
    "error.reason.MEDIA_REFERENCES_REQUIRE_REVIEW",
  );
  assert.ok(
    downloadQueue
      .buildQueueStatusDetail(item)
      .includes("changed server wording"),
  );
});

test("a wait for another import of the client job is translated by its code", () => {
  const item = queueItem({
    attentionReasonCode: "IMPORT_DOWNLOAD_ALREADY_BEING_IMPORTED",
    attentionReason: "changed server wording",
    trackedStatusMessages: ["changed server wording"],
  });
  assert.equal(
    downloadQueue.buildQueueStatusDetail(item, (key) => key),
    "queue.attention.importWaitsForOther",
  );
  assert.equal(
    downloadQueue.buildQueueStatusDetail(item),
    "changed server wording",
  );
});

test("an unreadable source shows its label instead of the server's sentences", () => {
  const item = queueItem({
    attentionReasonCode: "UNKNOWN",
    attentionReason: "changed server wording",
    importErrorMessage: "changed server wording",
    trackedStatusMessages: ["changed server wording"],
    attentionSourceFault: "IMPORT_SOURCE_SIGN_IN_REFUSED",
  });
  assert.equal(
    downloadQueue.buildQueueStatusDetail(item, (key) => key),
    "importHistory.sourceFault.IMPORT_SOURCE_SIGN_IN_REFUSED",
  );
  const unknown = queueItem({
    ...item,
    attentionSourceFault: "IMPORT_SOURCE_FUTURE" as never,
  });
  assert.equal(
    downloadQueue.buildQueueStatusDetail(unknown, (key) => key),
    "changed server wording",
  );
  assert.equal(downloadQueue.sameDownloadQueueItem(item, unknown), false);
});

test("a truncated-container hold names its structure and sizes", () => {
  const item = queueItem({
    attentionReasonCode: "MEDIA_PROBE_CONTAINER_TRUNCATED",
    attentionReason: "changed server wording",
    trackedStatusMessages: ["changed server wording"],
    attentionDeclaredExtent: {
      structure: "MATROSKA_SEGMENT",
      declaredEnd: 5000,
      fileLength: 4992,
      missingBytes: 8,
    },
  });
  const t = (key: string, values?: Record<string, unknown>) =>
    values ? `${key}${JSON.stringify(values)}` : key;
  const detail = downloadQueue.buildQueueStatusDetail(item, t);
  assert.ok(
    detail.startsWith("error.reason.MEDIA_PROBE_CONTAINER_TRUNCATED_DETAIL"),
    detail,
  );
  assert.ok(detail.includes("media.extentStructure.matroskaSegment"), detail);
  assert.ok(!detail.includes("changed server wording"), detail);

  // Without the extent, the code's own sentence still replaces the prose.
  const bare = queueItem({
    attentionReasonCode: "MEDIA_PROBE_CONTAINER_TRUNCATED",
    attentionReason: "changed server wording",
  });
  assert.ok(
    downloadQueue
      .buildQueueStatusDetail(bare, t)
      .startsWith("error.reason.MEDIA_PROBE_CONTAINER_TRUNCATED"),
  );
});

test("TorBox queue reasons translate the code instead of the client's status lines", () => {
  const item = queueItem({
    clientType: "torbox",
    attentionReasonCode: "TORBOX_STALLED",
    attentionReason: "changed server wording",
    trackedStatusMessages: ["changed server wording"],
  });
  assert.equal(
    downloadQueue.buildQueueStatusDetail(item, (key) => key),
    "error.reason.TORBOX_STALLED",
  );
});

test("a stalled torrent translates its code instead of the tracked sentence", () => {
  for (const code of [
    "DOWNLOAD_FAILURE_STALLED",
    "DOWNLOAD_FAILURE_STALLED_ENTRY_KEPT",
  ] as const) {
    const item = queueItem({
      attentionReasonCode: code,
      attentionReason: "changed server wording",
      trackedStatusMessages: ["changed server wording"],
    });
    assert.equal(
      downloadQueue.buildQueueStatusDetail(item, (key) => key),
      `error.reason.${code}`,
    );
  }
});

test("import blocks translate the code and suppress duplicated server prose", () => {
  for (const code of [
    "IMPORT_DESTINATION_IS_SOURCE",
    "IMPORT_DESTINATION_ALIAS_UNKNOWN",
    "IMPORT_DESTINATION_OTHER_QUALITY_PROFILE",
    "IMPORT_INCUMBENT_OTHER_QUALITY_PROFILE",
    "IMPORT_QUALITY_PROFILE_NOT_ON_TITLE",
    "IMPORT_REPORTED_SOURCE_IS_LIBRARY_FILE",
    "IMPORT_REPORTED_SOURCE_IN_RECYCLE_FOLDER",
    "IMPORT_EPISODE_TITLE_NAMES_ANOTHER_EPISODE",
    "IMPORT_DESTINATION_PARENT_CHANGED",
    "IMPORT_ARCHIVE_SOURCE_ON_NETWORK_SHARE",
    "IMPORT_DISC_TITLE_UNCLEAR",
    "IMPORT_DISC_FORMAT_UNSUPPORTED",
  ] as const) {
    const item = queueItem({
      attentionReasonCode: code,
      attentionReason: "changed server wording",
      importErrorMessage: "changed server wording",
      trackedStatusMessages: ["changed server wording"],
    });
    assert.equal(
      downloadQueue.buildQueueStatusDetail(item, (key) => key),
      `error.reason.${code}`,
    );
  }
});

test("unknown queue codes preserve explanations and code changes invalidate equality", () => {
  const item = queueItem({
    attentionReasonCode: attentionReasonCodeFromWire("HTTP_FUTURE"),
    attentionReason: "future explanation",
    trackedStatusMessages: ["future explanation"],
  });
  assert.equal(
    downloadQueue.buildQueueStatusDetail(item, (key) => key),
    "future explanation",
  );
  assert.equal(
    downloadQueue.sameDownloadQueueItem(item, {
      ...item,
      attentionReasonCode: "HTTP_RELEASE_REMOVED",
    }),
    false,
  );
});

test("queue item equality ignores regenerated equivalent payload objects", () => {
  const current = queueItem({
    trackedStatusMessages: ["waiting for import"],
    queueScope: {
      __typename: "EpisodeSetScopePayload",
      episodeIds: ["episode-1", "episode-2"],
    },
  });
  const next = {
    ...current,
    trackedStatusMessages: [...current.trackedStatusMessages],
    queueScope: {
      __typename: "EpisodeSetScopePayload" as const,
      episodeIds: ["episode-1", "episode-2"],
    },
  };

  assert.equal(downloadQueue.sameDownloadQueueItem(current, next), true);
  assert.equal(
    downloadQueue.sameDownloadQueueItem(current, {
      ...next,
      progressPercent: next.progressPercent + 1,
    }),
    false,
  );
});

test("a returned import ID does not turn a failed password retry into success", () => {
  const result = {
    importId: "attempt-1",
    decision: "FAILED",
    skipReason: "PASSWORD_REQUIRED",
  };
  assert.equal(downloadQueue.importRetrySucceeded(result), false);
  assert.equal(
    downloadQueue.importRetrySucceeded({ ...result, decision: "SKIPPED" }),
    false,
  );
  assert.equal(
    downloadQueue.importRetrySucceeded({
      ...result,
      decision: "IMPORTED",
      skipReason: null,
    }),
    true,
  );
  assert.equal(
    downloadQueue.importRetrySucceeded({
      ...result,
      decision: "SKIPPED",
      skipReason: "ALREADY_IMPORTED",
    }),
    true,
  );
  assert.equal(downloadQueue.importRetrySucceeded(undefined), false);
});

test("queue reconciliation refreshes password failure and retry attempt changes", () => {
  const current = queueItem({ passwordRetryImportId: "attempt-old" });
  for (const patch of [
    { passwordRetryImportId: "attempt-new" },
    { passwordRetryImportId: null },
    { passwordFailureCode: "ARCHIVE_PASSWORD_REQUIRED" as const },
  ]) {
    const next = { ...current, ...patch };
    assert.equal(downloadQueue.sameDownloadQueueItem(current, next), false);
    const result = downloadQueue.reconcileDownloadQueueItems([current], [next]);
    assert.deepEqual(result[0], next);
    assert.notEqual(result[0], current);
  }
});

test("queue reconciliation retains unchanged rows and list identity", () => {
  const first = queueItem();
  const second = queueItem({
    id: "qbittorrent:def",
    downloadClientItemId: "def",
  });
  const current = [first, second];

  const unchanged = downloadQueue.reconcileDownloadQueueItems(current, [
    { ...first, trackedStatusMessages: [...first.trackedStatusMessages] },
    { ...second, queueScope: null },
  ]);
  assert.equal(unchanged, current);

  const updated = downloadQueue.reconcileDownloadQueueItems(current, [
    { ...first, progressPercent: 43 },
    { ...second, queueScope: null },
  ]);
  assert.notEqual(updated, current);
  assert.notEqual(updated[0], first);
  assert.equal(updated[1], second);
});

const warnedItem = () =>
  queueItem({
    state: "WARNING",
    displayState: "WARNING",
    attentionRequired: true,
    attentionReason: "files are missing from the save path",
    lastUpdatedAt: "2026-08-21T10:01:00Z",
  });

test("a warning supersedes the downloading row it replaces", () => {
  // The transient-merge keeps the previous row when it outranks the
  // authoritative one; an unranked WARNING would pin the row to a stale
  // DOWNLOADING badge for as long as the query is the only observer.
  const merged = downloadQueue.mergeAuthoritativeQueueItems(
    [warnedItem()],
    [queueItem()],
  );

  assert.equal(merged.length, 1);
  assert.equal(merged[0].displayState, "WARNING");
  assert.equal(
    merged[0].attentionReason,
    "files are missing from the save path",
  );
});

test("a warned row does not fall back to the previous state on the next poll", () => {
  const first = downloadQueue.mergeAuthoritativeQueueItems(
    [warnedItem()],
    [queueItem()],
  );
  const second = downloadQueue.mergeAuthoritativeQueueItems(
    [warnedItem()],
    first,
  );

  assert.equal(second[0].displayState, "WARNING");
});

test("a warned row is still replaced once the client recovers", () => {
  const recovered = downloadQueue.mergeAuthoritativeQueueItems(
    [queueItem({ lastUpdatedAt: "2026-08-21T10:02:00Z", progressPercent: 55 })],
    [warnedItem()],
  );

  assert.equal(recovered[0].displayState, "DOWNLOADING");
});

test("a warned row filters with the activity chips", () => {
  const item = { displayState: "WARNING" as const };

  assert.equal(downloadQueue.matchesActivityStatuses(item, ["WARNING"]), true);
  assert.equal(
    downloadQueue.matchesActivityStatuses(item, ["DOWNLOADING", "QUEUED"]),
    false,
  );
});

test("active imports are exclusive to the live Activity stream", () => {
  assert.deepEqual(downloadQueue.IMPORT_ATTENTION_STATUSES, [
    "PENDING",
    "BLOCKED",
    "FAILED",
  ]);
  assert.equal(
    downloadQueue.matchesImportStatuses(
      { displayState: "IMPORTING" },
      downloadQueue.IMPORT_ATTENTION_STATUSES,
    ),
    false,
  );
  assert.equal(
    downloadQueue.isManualImportRequiredQueueItem(
      queueItem({
        importStatus: "RUNNING",
        state: "COMPLETED",
        displayState: "IMPORTING",
      }),
    ),
    false,
  );
});

test("warned rows sort with the other attention states", () => {
  const sorted = downloadQueue.sortDownloadQueueItems([
    warnedItem(),
    queueItem({ id: "b", downloadClientItemId: "b" }),
  ]);

  assert.deepEqual(
    sorted.map((item) => item.displayState),
    ["DOWNLOADING", "WARNING"],
  );
});

test("an import hold's reason code maps to its translation key", () => {
  assert.equal(
    downloadQueue.importHoldReasonKey("IMPORT_DISC_TITLE_UNCLEAR"),
    "error.reason.IMPORT_DISC_TITLE_UNCLEAR",
  );
  assert.equal(downloadQueue.importHoldReasonKey("IMPORT_NOT_A_CODE"), null);
  assert.equal(downloadQueue.importHoldReasonKey("toString"), null);
});
