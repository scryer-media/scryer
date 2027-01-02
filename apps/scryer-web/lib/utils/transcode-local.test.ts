import assert from "node:assert/strict";
import test from "node:test";

import type {
  TranscodeLocal,
  TranscodeLocalTool,
  TranscodeWorker,
} from "../graphql/transcoding.ts";
import en from "../i18n/locales/en.ts";
import {
  TRANSCODE_LOCAL_CONFIRM_KEYS,
  transcodeLocalAction,
  transcodeLocalAutoUpdateConfirm,
  transcodeLocalFollowed,
  transcodeLocalRunning,
  transcodeLocalSwitchConfirm,
  transcodeLocalSwitchDisabled,
  transcodeLocalUnavailableKey,
  transcodeLocalUpdateKey,
  transcodeLocalWorkerShown,
} from "./transcode-local.ts";

const tool = (
  changes: Partial<TranscodeLocalTool> = {},
): TranscodeLocalTool => ({
  target: "x86_64-unknown-linux-gnu",
  installedVersion: "1.0.0",
  binaryMissing: false,
  defaultVersion: "1.0.0",
  heldReason: null,
  updateVersion: null,
  progress: null,
  lastCheckedAt: null,
  lastFailure: null,
  ...changes,
});
const local = (changes: Partial<TranscodeLocal> = {}): TranscodeLocal => ({
  enabled: true,
  autoUpdate: true,
  available: true,
  removing: false,
  worker: tool(),
  ffmpeg: tool(),
  ...changes,
});
const notInstalled = tool({ installedVersion: null });
const failed = tool({
  installedVersion: null,
  lastFailure: {
    code: "TRANSCODE_MANAGED_WORKER_RELEASE_UNREACHABLE",
    message: "server words",
    at: "2026-01-01T00:00:00Z",
    hostGlibc: null,
    requiredGlibc: null,
    version: "1.0.0",
    keptVersion: null,
    checkReason: null,
  },
});
const progress = {
  version: "1.0.0",
  phase: "DOWNLOADING",
  downloadedBytes: 1,
  totalBytes: 2,
} as const;

test("both ways of the main switch ask; only turning updates off does", () => {
  assert.equal(transcodeLocalSwitchConfirm(true), "TURN_ON");
  assert.equal(transcodeLocalSwitchConfirm(false), "TURN_OFF");
  assert.equal(transcodeLocalAutoUpdateConfirm(false), "STOP_UPDATES");
  assert.equal(transcodeLocalAutoUpdateConfirm(true), null);
});

test("the switch is locked while removing and where nothing can be installed", () => {
  assert.equal(transcodeLocalSwitchDisabled(local()), false);
  assert.equal(transcodeLocalSwitchDisabled(local({ enabled: false })), false);
  assert.equal(
    transcodeLocalSwitchDisabled(local({ enabled: false, removing: true })),
    true,
  );
  assert.equal(
    transcodeLocalSwitchDisabled(local({ enabled: false, available: false })),
    true,
  );
  // One left on there can still be turned off.
  assert.equal(
    transcodeLocalSwitchDisabled(local({ available: false })),
    false,
  );
});

test("an unsupported platform names the tool that has no build", () => {
  assert.equal(transcodeLocalUnavailableKey(local()), null);
  assert.equal(
    transcodeLocalUnavailableKey(
      local({ available: false, worker: tool({ target: null }) }),
    ),
    "transcoding.managedWorker.unavailable",
  );
  assert.equal(
    transcodeLocalUnavailableKey(
      local({ available: false, ffmpeg: tool({ target: null }) }),
    ),
    "transcoding.managedFfmpeg.unavailable",
  );
});

test("a missing tool is installed before the other is updated", () => {
  const update = tool({ updateVersion: "1.1.0" });
  assert.equal(transcodeLocalAction(local()), "CHECK");
  assert.equal(transcodeLocalAction(local({ worker: update })), "UPDATE");
  assert.equal(transcodeLocalAction(local({ ffmpeg: update })), "UPDATE");
  assert.equal(
    transcodeLocalAction(local({ worker: notInstalled, ffmpeg: update })),
    "INSTALL",
  );
  assert.equal(
    transcodeLocalAction(local({ ffmpeg: tool({ binaryMissing: true }) })),
    "INSTALL",
  );
  assert.equal(
    transcodeLocalAction(
      local({
        worker: tool({ heldReason: "TRANSCODE_MANAGED_WORKER_OUTDATED" }),
      }),
    ),
    "INSTALL",
  );
  assert.equal(
    transcodeLocalAction(
      local({
        ffmpeg: tool({ heldReason: "TRANSCODE_LOCAL_FFMPEG_OUTDATED" }),
      }),
    ),
    "INSTALL",
  );
});

test("nothing is offered while off, removing or without a build", () => {
  assert.equal(transcodeLocalAction(local({ enabled: false })), null);
  assert.equal(transcodeLocalAction(local({ removing: true })), null);
  assert.equal(
    transcodeLocalAction(local({ available: false, worker: notInstalled })),
    null,
  );
});

test("running work and a first install are followed, a failed one is not", () => {
  assert.equal(transcodeLocalFollowed(local()), false);
  assert.equal(
    transcodeLocalFollowed(local({ enabled: false, removing: true })),
    true,
  );
  const installing = local({ ffmpeg: tool({ progress }) });
  assert.equal(transcodeLocalRunning(installing), true);
  assert.equal(transcodeLocalFollowed(installing), true);
  assert.equal(transcodeLocalFollowed(local({ worker: notInstalled })), true);
  assert.equal(transcodeLocalFollowed(local({ worker: failed })), false);
  assert.equal(
    transcodeLocalFollowed(local({ enabled: false, worker: notInstalled })),
    false,
  );
});

test("every confirmation and platform message has English copy", () => {
  const dictionary = en as Record<string, string>;
  for (const keys of Object.values(TRANSCODE_LOCAL_CONFIRM_KEYS)) {
    for (const key of Object.values(keys)) assert.ok(dictionary[key], key);
  }
  for (const target of [null, "x86_64-unknown-linux-gnu"]) {
    const key = transcodeLocalUnavailableKey(
      local({ available: false, worker: tool({ target }) }),
    );
    assert.ok(key && dictionary[key], String(key));
  }
});

test("nothing of the last worker shows while none is installed", () => {
  const status = {
    worker: { id: "local", version: "1.0.0" } as unknown as TranscodeWorker,
    lastExitReason: "TRANSCODE_LOCAL_WORKER_EXIT_ENDED",
    restartingAt: "2026-01-01T00:00:00Z",
  };
  assert.deepEqual(transcodeLocalWorkerShown(status, false), {
    worker: null,
    lastExitReason: null,
    restartingAt: null,
  });
  assert.deepEqual(transcodeLocalWorkerShown(status, true), status);
});

test("a tool is up to date only once a lookup has succeeded", () => {
  assert.equal(
    transcodeLocalUpdateKey(tool()),
    "transcoding.managedFfmpeg.notChecked",
  );
  const lastCheckedAt = "2026-01-01T00:00:00Z";
  assert.equal(
    transcodeLocalUpdateKey(tool({ lastCheckedAt })),
    "transcoding.managedFfmpeg.upToDate",
  );
  assert.equal(
    transcodeLocalUpdateKey(tool({ lastCheckedAt, updateVersion: "1.1.0" })),
    "transcoding.managedFfmpeg.updateAvailable",
  );
});
