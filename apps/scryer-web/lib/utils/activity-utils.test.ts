import assert from "node:assert/strict";
import test, { after, before } from "node:test";
import { fileURLToPath } from "node:url";
import type { DownloadQueueItem } from "../types/download-queue.ts";
import { createServer, type ViteDevServer } from "vite";

const WEB_ROOT = fileURLToPath(new URL("../..", import.meta.url));

type QueueRowResult = {
  failureReason: string;
  hasStatusDetails: boolean;
  hasExpandableDetails: boolean;
  displayStateKey: string;
  statusBadgeKey: string;
  statusLabel: string;
  canDismissImport: boolean;
  canDirectManualImport: boolean;
  canResumeImportTracking: boolean;
  canRetryImportNow: boolean;
  canPause: boolean;
  canResume: boolean;
};

type DeriveQueueRowPresentation = (
  item: DownloadQueueItem,
  translate: (key: string) => string,
) => QueueRowResult;

let server: ViteDevServer;
let deriveQueueRowPresentation: DeriveQueueRowPresentation;
let activityUtils: typeof import("./activity-utils.ts");

before(async () => {
  server = await createServer({
    root: WEB_ROOT,
    server: { middlewareMode: true },
    appType: "custom",
    logLevel: "silent",
  });
  const module = await server.ssrLoadModule("/lib/utils/activity-utils.ts");
  activityUtils = module as typeof import("./activity-utils.ts");
  deriveQueueRowPresentation =
    module.deriveQueueRowPresentation as DeriveQueueRowPresentation;
});

after(async () => {
  await server.close();
});

const translations: Record<string, string> = {
  "queue.state.completed": "Completed",
  "queue.state.warning": "Warning",
  "queue.state.importedSeeding": "Imported · Seeding",
  "queue.blockReasonFallbackUnassigned":
    "Automatic import could not identify a library title. Assign a title to continue.",
  "queue.blockReasonFallbackEpisodic":
    "Automatic import could not determine a unique season and episode mapping. Open Manual Import and assign the correct season and episode.",
  "queue.blockReasonFallbackReview":
    "Automatic import needs operator review. Open Manual Import and confirm the file mapping to continue.",
};

const translate = (key: string) => translations[key] ?? key;

function blockedItem(
  overrides: Partial<DownloadQueueItem> = {},
): DownloadQueueItem {
  return {
    id: "queue-1",
    titleId: null,
    episodeId: null,
    titleName:
      "[Erai-raws].Yuki-sama.Kagami.no.Toki.Desu-09.[1080p][Multiple.Subtitle][AA7AC7E5]",
    facet: "ANIME",
    isScryerOrigin: true,
    sourceProvider: null,
    clientId: "client-1",
    clientName: "Weaver",
    clientType: "weaver",
    state: "COMPLETED",
    displayState: "IMPORT_BLOCKED",
    progressPercent: 100,
    supportsPause: true,
    supportsResume: true,
    importTransferPhase: null,
    importTransferBytes: null,
    importTransferTotalBytes: null,
    importTransferStartedAt: null,
    importTransferUpdatedAt: null,
    sizeBytes: null,
    remainingSeconds: null,
    queuedAt: null,
    lastUpdatedAt: null,
    attentionRequired: true,
    attentionReason: null,
    downloadClientItemId: "download-1",
    downloadId: "scryer-download:queue-1",
    importStatus: null,
    importErrorCode: null,
    importErrorMessage: null,
    importedAt: null,
    deleteStatus: null,
    deleteErrorMessage: null,
    trackedState: "IMPORT_BLOCKED",
    trackedStatus: "WARNING",
    trackedStatusMessages: [],
    trackedMatchType: "UNMATCHED",
    seedingState: null,
    seedRatio: null,
    seedRatioGoal: null,
    seedTimeSeconds: null,
    seedTimeGoalSeconds: null,
    isPrivate: null,
    importActions: {
      manualImportInteractive: false,
      manualImportDirect: false,
      assignTitle: true,
      ignore: true,
      markFailed: true,
      dismissImportWarning: true,
    },
    queueScope: null,
    ...overrides,
  };
}

test("pause and resume are offered only where the client can do them", () => {
  const downloading = {
    state: "DOWNLOADING",
    displayState: "DOWNLOADING",
  } as const;
  const paused = { state: "PAUSED", displayState: "PAUSED" } as const;
  const offered = (overrides: Partial<DownloadQueueItem>) => {
    const row = deriveQueueRowPresentation(blockedItem(overrides), translate);
    return { pause: row.canPause, resume: row.canResume };
  };

  assert.deepEqual(offered({ ...downloading }), {
    pause: true,
    resume: false,
  });
  assert.deepEqual(offered({ ...downloading, supportsPause: false }), {
    pause: false,
    resume: false,
  });
  assert.deepEqual(offered({ ...paused }), { pause: false, resume: true });
  assert.deepEqual(offered({ ...paused, supportsResume: false }), {
    pause: false,
    resume: false,
  });
});

test("password retry recovery rows show localized actionable detail", () => {
  const recoveryMessage =
    "Remove this download if the client no longer has the job.";
  const row = deriveQueueRowPresentation(
    blockedItem({
      state: "FAILED",
      titleId: "synthetic-title",
      trackedMatchType: "SUBMISSION",
      attentionReasonCode: "download_password_retry",
      attentionReason: "A download password retry is awaiting reconciliation.",
      trackedStatusMessages: ["Additional client detail"],
    }),
    (key) =>
      key === "queue.attention.downloadPasswordRetry"
        ? recoveryMessage
        : translate(key),
  );

  assert.equal(
    row.failureReason,
    `Additional client detail\n${recoveryMessage}`,
  );
  assert.equal(row.hasStatusDetails, true);
  assert.equal(row.hasExpandableDetails, true);
});

test("blocked queue rows explain that an unassigned title needs assignment", () => {
  const row = deriveQueueRowPresentation(blockedItem(), translate);

  assert.equal(
    row.failureReason,
    translations["queue.blockReasonFallbackUnassigned"],
  );
  assert.equal(row.hasStatusDetails, true);
  assert.notEqual(row.failureReason, "—");
});

test("blocked episodic rows direct the operator to season and episode mapping", () => {
  const row = deriveQueueRowPresentation(
    blockedItem({ titleId: "title-1", trackedMatchType: "SUBMISSION" }),
    translate,
  );

  assert.equal(
    row.failureReason,
    translations["queue.blockReasonFallbackEpisodic"],
  );
});

test("blocked movie rows direct the operator to review the file mapping", () => {
  const row = deriveQueueRowPresentation(
    blockedItem({ titleId: "title-1", facet: "MOVIE" }),
    translate,
  );

  assert.equal(
    row.failureReason,
    translations["queue.blockReasonFallbackReview"],
  );
});

test("an imported torrent that is still seeding gets its own badge", () => {
  const row = deriveQueueRowPresentation(
    blockedItem({
      displayState: "IMPORTED_SEEDING",
      trackedState: "IMPORTED_SEEDING",
      trackedStatus: "OK",
      trackedMatchType: "SUBMISSION",
      titleId: "title-1",
      attentionRequired: false,
      seedingState: "SEEDING",
      seedRatio: 0.8,
      seedRatioGoal: 1.5,
    }),
    translate,
  );

  assert.equal(row.displayStateKey, "IMPORTED_SEEDING");
  assert.equal(row.statusBadgeKey, "IMPORTED_SEEDING");
  assert.equal(row.statusLabel, translations["queue.state.importedSeeding"]);
});

test("a finished download without a seeding hold keeps the completed badge", () => {
  const row = deriveQueueRowPresentation(
    blockedItem({
      displayState: "COMPLETED",
      trackedState: "IMPORTED",
      trackedStatus: "OK",
      trackedMatchType: "SUBMISSION",
      titleId: "title-1",
      attentionRequired: false,
    }),
    translate,
  );

  assert.equal(row.statusBadgeKey, "COMPLETED");
  assert.equal(row.statusLabel, translations["queue.state.completed"]);
});

test("a disc title a disc job is copying reads as importing, not failed", () => {
  const queued = (displayState: "IMPORT_FAILED" | "IMPORT_BLOCKED") =>
    deriveQueueRowPresentation(
      blockedItem({
        displayState,
        trackedState: "IMPORT_PENDING",
        trackedMatchType: "SUBMISSION",
        titleId: "title-1",
        facet: "MOVIE",
        importStatus: "SKIPPED",
        attentionReasonCode: "IMPORT_DISC_REMUX_QUEUED",
      }),
      (key) =>
        key === "error.reason.IMPORT_DISC_REMUX_QUEUED"
          ? "The disc is being copied."
          : key === "queue.state.importing"
            ? "Importing"
            : translate(key),
    );

  for (const displayState of ["IMPORT_FAILED", "IMPORT_BLOCKED"] as const) {
    const row = queued(displayState);
    assert.equal(row.displayStateKey, displayState);
    assert.equal(row.statusBadgeKey, "IMPORTING");
    assert.equal(row.statusLabel, "Importing");
    assert.equal(row.failureReason, "The disc is being copied.");
  }

  // Any other code keeps the failure badge.
  const failed = deriveQueueRowPresentation(
    blockedItem({
      displayState: "IMPORT_FAILED",
      titleId: "title-1",
      importStatus: "FAILED",
      attentionReasonCode: "IMPORT_DISC_TITLE_UNCLEAR",
    }),
    translate,
  );
  assert.equal(failed.statusBadgeKey, "IMPORT_FAILED");
});

test("a disc copy that ended without its file reads as the held import it is", () => {
  const row = deriveQueueRowPresentation(
    blockedItem({
      displayState: "IMPORT_FAILED",
      trackedState: "IMPORT_BLOCKED",
      trackedMatchType: "SUBMISSION",
      titleId: "title-1",
      facet: "MOVIE",
      importStatus: "SKIPPED",
      attentionReasonCode: "IMPORT_DISC_REMUX_ENDED",
      importActions: {
        dismissImportWarning: true,
        manualImportInteractive: false,
        manualImportDirect: true,
        assignTitle: true,
        ignore: true,
        markFailed: true,
      },
    }),
    (key) =>
      key === "error.reason.IMPORT_DISC_REMUX_ENDED"
        ? "The copy ended."
        : translate(key),
  );

  assert.equal(row.statusBadgeKey, "IMPORT_FAILED");
  assert.equal(row.failureReason, "The copy ended.");
  // The actions stay the server's: the operator can review it again.
  assert.equal(row.canDirectManualImport, true);
  assert.equal(row.canDismissImport, true);
});

test("a warned download reads as a warning and shows the client's message", () => {
  // qBittorrent's `error` / `missingFiles` reach the queue as WARNING with the
  // client's own message, and must not be dressed up as a failed grab.
  const row = deriveQueueRowPresentation(
    blockedItem({
      state: "WARNING",
      displayState: "WARNING",
      trackedState: "DOWNLOADING",
      trackedStatus: "WARNING",
      trackedMatchType: "SUBMISSION",
      titleId: "title-1",
      progressPercent: 42,
      attentionRequired: true,
      attentionReason: "files are missing from the save path",
    }),
    translate,
  );

  assert.equal(row.statusBadgeKey, "WARNING");
  assert.equal(row.statusLabel, translations["queue.state.warning"]);
  assert.equal(row.failureReason, "files are missing from the save path");
  assert.equal(row.hasStatusDetails, true);
  assert.equal(row.hasExpandableDetails, true);
});

test("a warning on a still-seeding import wins over the seeding badge", () => {
  // The IMPORTED_SEEDING badge only exists because those rows display as
  // COMPLETED. When the client is reporting a live problem the display state is
  // already the specific one, and hiding it behind "Imported · Seeding" is how
  // a stuck torrent looks healthy.
  const row = deriveQueueRowPresentation(
    blockedItem({
      state: "WARNING",
      displayState: "WARNING",
      trackedState: "IMPORTED_SEEDING",
      trackedStatus: "OK",
      trackedMatchType: "SUBMISSION",
      titleId: "title-1",
      attentionRequired: true,
      attentionReason: "files are missing from the save path",
      seedingState: "SEEDING",
    }),
    translate,
  );

  assert.equal(row.statusBadgeKey, "WARNING");
  assert.equal(row.statusLabel, translations["queue.state.warning"]);
  assert.equal(row.failureReason, "files are missing from the save path");
  assert.equal(row.hasExpandableDetails, true);
});

test("backend import-block detail takes precedence over frontend fallback copy", () => {
  const backendReason =
    "Automatic import could not choose a season for episode 9 because the downloaded filename is obfuscated.";
  const row = deriveQueueRowPresentation(
    blockedItem({
      titleId: "title-1",
      trackedStatusMessages: [backendReason],
    }),
    translate,
  );

  assert.equal(row.failureReason, backendReason);
});

test("blocked warnings offer dismissal only when the canonical grab is known", () => {
  const row = deriveQueueRowPresentation(
    blockedItem({ downloadId: "grab-1", trackedState: "IMPORT_BLOCKED" }),
    translate,
  );
  assert.equal(row.canDismissImport, true);
  const unknownGrab = deriveQueueRowPresentation(
    blockedItem({ downloadId: null }),
    translate,
  );
  assert.equal(unknownGrab.canDismissImport, false);
});

test("retry now is offered only when the server offers it", () => {
  const blocked = deriveQueueRowPresentation(blockedItem(), translate);
  assert.equal(blocked.canRetryImportNow, false);
  const waiting = deriveQueueRowPresentation(
    blockedItem({
      displayState: "IMPORT_PENDING",
      trackedState: "IMPORT_PENDING",
      importActions: {
        manualImportInteractive: true,
        manualImportDirect: false,
        assignTitle: false,
        ignore: false,
        markFailed: true,
        retryImportNow: true,
      },
    }),
    translate,
  );
  assert.equal(waiting.canRetryImportNow, true);
});

test("a state this client does not know gets the neutral look and asks for nothing", () => {
  const row = deriveQueueRowPresentation(
    blockedItem({ displayState: "UNKNOWN", state: "DOWNLOADING" }),
    translate,
  );
  assert.equal(row.statusLabel, "queue.state.unknown");
  assert.equal(row.statusBadgeKey, "UNKNOWN");
  assert.equal(
    activityUtils.queueStateClasses.UNKNOWN,
    "border-border bg-muted text-card-foreground",
  );
  assert.equal(
    activityUtils.getProgressBarColor("UNKNOWN"),
    "bg-muted-foreground",
  );
});

test("each tab ranks its own states and sorts the rest last", () => {
  const { activityStatusRank } = activityUtils;
  assert.deepEqual(
    (
      [
        "IMPORTING",
        "IMPORT_PENDING",
        "IMPORT_BLOCKED",
        "IMPORT_FAILED",
      ] as const
    ).map((state) => activityStatusRank("import", state)),
    [0, 1, 2, 3],
  );
  assert.deepEqual(
    (
      ["DOWNLOADING", "QUEUED", "PAUSED", "POST_PROCESSING", "WARNING"] as const
    ).map((state) => activityStatusRank("activity", state)),
    [0, 1, 2, 3, 4],
  );
  assert.equal(activityStatusRank("import", "DOWNLOADING"), 99);
  assert.equal(activityStatusRank("activity", "UNKNOWN"), 99);
});

test("a row being imported or removed cannot be deleted", () => {
  const { canDeleteImportItem } = activityUtils;
  assert.equal(
    canDeleteImportItem(blockedItem({ displayState: "IMPORTING" })),
    false,
  );
  assert.equal(
    canDeleteImportItem(blockedItem({ displayState: "REMOVING" })),
    false,
  );
  assert.equal(
    canDeleteImportItem(blockedItem({ displayState: "IMPORT_BLOCKED" })),
    true,
  );
  assert.equal(
    canDeleteImportItem(blockedItem({ displayState: "UNKNOWN" })),
    true,
  );
});
