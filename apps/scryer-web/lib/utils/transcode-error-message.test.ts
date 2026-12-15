import assert from "node:assert/strict";
import test from "node:test";

import en from "../i18n/locales/en.ts";
import {
  TRANSCODE_FIELD_LABEL_KEYS,
  TRANSCODE_PARKED_REASON_KEYS,
  TRANSCODE_PLAN_NOTICE_KEYS,
  TRANSCODE_REFUSAL_KEYS,
  TRANSCODE_WORKER_HEALTH_KEYS,
  TRANSCODE_WORKER_PROBLEM_KEYS,
  transcodeErrorMessage,
  transcodeFieldLabel,
  transcodeManagedFfmpegFailureMessage,
  transcodeParkedReasonMessage,
  transcodePlanNoticeMessage,
  transcodeRefusalField,
  transcodeRefusalMappingIndex,
  transcodeSshForwardProblem,
  transcodeSshProbeProblem,
  transcodeSshReadinessProblem,
  transcodeWorkerDispatchRefusalMessage,
  transcodeWorkerHealthMessage,
  transcodeWorkerProblemMessage,
} from "./transcode-error-message.ts";

const dictionary = en as Record<string, string>;
const t = (key: string, params?: Record<string, unknown>) => {
  let value = dictionary[key] ?? key;
  for (const [name, replacement] of Object.entries(params ?? {})) {
    value = value.replaceAll(`{{${name}}}`, String(replacement));
  }
  return value;
};

function refusal(message: string, extensions: Record<string, unknown>) {
  return { graphQLErrors: [{ message, extensions }] };
}

test("every refusal, field label and health code has English copy", () => {
  for (const key of [
    ...Object.values(TRANSCODE_REFUSAL_KEYS),
    ...Object.values(TRANSCODE_FIELD_LABEL_KEYS),
    ...Object.values(TRANSCODE_WORKER_HEALTH_KEYS),
  ]) {
    assert.ok(dictionary[key], `missing English copy for ${key}`);
  }
});

test("a refusal follows its reason, not the server's sentence", () => {
  const error = refusal("validation: some other words", {
    code: "VALIDATION_ERROR",
    reason: "TRANSCODE_PROFILE_NAME_TAKEN",
  });
  assert.equal(
    transcodeErrorMessage(error, t, "Save failed"),
    en["transcoding.refusal.profileNameTaken"],
  );
});

test("a refusal about one setting names that setting from the field fact", () => {
  const error = refusal("validation: x", {
    code: "VALIDATION_ERROR",
    reason: "TRANSCODE_PROFILE_SETTING_REQUIRED",
    field: "video.qualityScale",
  });
  assert.equal(transcodeRefusalField(error), "video.qualityScale");
  const message = transcodeErrorMessage(error, t, "Save failed");
  assert.ok(message.includes(en["transcoding.field.qualityScale"]), message);
});

test("an unknown field path is shown as sent", () => {
  assert.equal(
    transcodeFieldLabel("video.somethingNew", t),
    "video.somethingNew",
  );
  assert.equal(
    transcodeFieldLabel("video.ffmpeg.crf", t),
    en["transcoding.expert.crf"],
  );
});

test("a schedule refusal names the window by its position", () => {
  const error = refusal("validation: x", {
    code: "VALIDATION_ERROR",
    reason: "TRANSCODE_SCHEDULE_WINDOW_WITHOUT_DAYS",
    windowIndex: "2",
  });
  const message = transcodeErrorMessage(error, t, "Save failed");
  assert.ok(message.includes("3"), message);
  assert.ok(!message.includes("{{"), message);
});

test("a not-found refusal is read from the NOT_FOUND code", () => {
  const error = refusal("not found: transcode worker w1", {
    code: "NOT_FOUND",
    reason: "TRANSCODE_WORKER_NOT_FOUND",
  });
  assert.equal(
    transcodeErrorMessage(error, t, "Failed"),
    en["transcoding.refusal.workerNotFound"],
  );
});

test("a reason this client does not know shows the server's sentence", () => {
  const error = refusal("validation: a brand new condition", {
    code: "VALIDATION_ERROR",
    reason: "TRANSCODE_PROFILE_SOMETHING_NEW",
  });
  assert.equal(
    transcodeErrorMessage(error, t, "Save failed"),
    "a brand new condition",
  );
});

test("a health code is translated, and an unknown one shown as sent", () => {
  assert.equal(
    transcodeWorkerHealthMessage("WORKER_FFMPEG_MISSING", t),
    en["transcoding.health.ffmpegMissing"],
  );
  assert.equal(
    transcodeWorkerHealthMessage("WORKER_NEW_THING", t),
    "WORKER_NEW_THING",
  );
});

test("a dispatch refusal is translated by its code, and an unknown one shown as sent", () => {
  assert.equal(
    transcodeWorkerDispatchRefusalMessage(
      "TRANSCODE_WORKER_TOO_MANY_PARKED_JOBS",
      t,
    ),
    en["transcoding.refusal.tooManyParkedJobs"],
  );
  assert.equal(
    transcodeWorkerDispatchRefusalMessage(
      "TRANSCODE_WORKER_PARKED_AFTER_FAILED_PASSES",
      t,
    ),
    en["transcoding.refusal.parkedAfterFailedPasses"],
  );
  assert.equal(
    transcodeWorkerDispatchRefusalMessage("TRANSCODE_WORKER_NEW_THING", t),
    "TRANSCODE_WORKER_NEW_THING",
  );
});

test("releasing a job the worker no longer holds names that, not the sentence", () => {
  const error = refusal(
    "not found: transcode worker w1 holds no parked job j1",
    {
      code: "NOT_FOUND",
      reason: "TRANSCODE_WORKER_PARKED_JOB_NOT_FOUND",
    },
  );
  assert.equal(
    transcodeErrorMessage(error, t, "Failed"),
    en["transcoding.refusal.parkedJobNotFound"],
  );
});

test("a parked reason is translated, and an unknown one shown as sent", () => {
  for (const key of Object.values(TRANSCODE_PARKED_REASON_KEYS)) {
    assert.ok(dictionary[key], `missing English copy for ${key}`);
  }
  assert.equal(
    transcodeParkedReasonMessage("WORKER_CRASH_LOOP", t),
    en["transcoding.workers.parkedReason.crashLoop"],
  );
  assert.equal(
    transcodeParkedReasonMessage("WORKER_NEW_LOOP", t),
    "WORKER_NEW_LOOP",
  );
});

test("an ffmpeg below the floor names the release and the floor", () => {
  const below = transcodeWorkerProblemMessage(
    {
      code: "WORKER_FFMPEG_TOO_OLD",
      ffmpegRelease: "8.0",
      minimumFfmpegRelease: "8.1",
    },
    t,
  );
  assert.ok(below.includes("8.0") && below.includes("8.1"), below);
  const unknown = transcodeWorkerProblemMessage(
    {
      code: "WORKER_FFMPEG_TOO_OLD",
      ffmpegRelease: null,
      minimumFfmpegRelease: "8.1",
    },
    t,
  );
  assert.equal(
    unknown,
    en["transcoding.health.ffmpegReleaseUnknown"].replace("{{minimum}}", "8.1"),
  );
  assert.equal(
    transcodeWorkerProblemMessage(
      {
        code: "WORKER_NEW_THING",
        ffmpegRelease: null,
        minimumFfmpegRelease: "8.1",
      },
      t,
    ),
    "WORKER_NEW_THING",
  );
  for (const keys of Object.values(TRANSCODE_WORKER_PROBLEM_KEYS)) {
    assert.ok(keys.withRelease in en && keys.withoutRelease in en);
  }
});

test("a storage mapping path refusal names its row and side from the facts", () => {
  const error = refusal("validation: x", {
    code: "VALIDATION_ERROR",
    reason: "TRANSCODE_STORAGE_MAPPING_PATH_NOT_ABSOLUTE",
    mappingIndex: "2",
    side: "host",
  });
  assert.equal(transcodeRefusalMappingIndex(error), 2);
  assert.equal(
    transcodeErrorMessage(error, t, "Save failed"),
    "Mapping 3, Path on this machine: enter a full path, starting from the root of a drive or share.",
  );
  const tooLong = refusal("validation: x", {
    code: "VALIDATION_ERROR",
    reason: "TRANSCODE_STORAGE_MAPPING_PATH_TOO_LONG",
    mappingIndex: "0",
    side: "scryer",
    maxPathChars: "4096",
  });
  assert.equal(
    transcodeErrorMessage(tooLong, t, "Save failed"),
    "Mapping 1, Path in Scryer: the path is longer than 4096 characters.",
  );
});

test("a storage mapping refusal with missing facts still reads", () => {
  const error = refusal("validation: x", {
    code: "VALIDATION_ERROR",
    reason: "TRANSCODE_STORAGE_MAPPING_PATH_INVALID",
    mappingIndex: "not a number",
  });
  assert.equal(transcodeRefusalMappingIndex(error), null);
  assert.equal(
    transcodeErrorMessage(error, t, "Save failed"),
    "Mapping ?, Path: this is not a path that can be mapped.",
  );
  const duplicate = refusal("validation: x", {
    code: "VALIDATION_ERROR",
    reason: "TRANSCODE_STORAGE_MAPPING_DUPLICATE_SCRYER_PREFIX",
    mappingIndex: "1",
  });
  assert.equal(
    transcodeErrorMessage(duplicate, t, "Save failed"),
    en["transcoding.refusal.mappingDuplicate"].replace("{{row}}", "2"),
  );
});

test("SSH host refusals follow their reason and limits", () => {
  const taken = refusal("validation: x", {
    code: "VALIDATION_ERROR",
    reason: "TRANSCODE_SSH_HOST_NAME_TAKEN",
  });
  assert.equal(
    transcodeErrorMessage(taken, t, "Save failed"),
    en["transcoding.refusal.sshHostNameTaken"],
  );
  const missing = refusal("not found: x", {
    code: "NOT_FOUND",
    reason: "TRANSCODE_SSH_HOST_NOT_FOUND",
  });
  assert.equal(
    transcodeErrorMessage(missing, t, "Save failed"),
    en["transcoding.refusal.sshHostNotFound"],
  );
  const limit = refusal("validation: x", {
    code: "VALIDATION_ERROR",
    reason: "TRANSCODE_SSH_HOST_LIMIT_REACHED",
    maxSshHosts: "256",
  });
  assert.equal(
    transcodeErrorMessage(limit, t, "Save failed"),
    en["transcoding.refusal.sshHostLimitReached"].replace("{{max}}", "256"),
  );
  const scratch = refusal("validation: x", {
    code: "VALIDATION_ERROR",
    reason: "TRANSCODE_SSH_HOST_SCRATCH_DIR_INVALID",
  });
  assert.equal(
    transcodeErrorMessage(scratch, t, "Save failed"),
    en["transcoding.refusal.sshHostScratchDirInvalid"].replace(
      "{{max}}",
      "4096",
    ),
  );
});

const passedProbe = {
  reason: null,
  message: null,
  exitStatus: null,
  signal: null,
  maxOutputBytes: null,
  timeoutSeconds: null,
};

const readyProbe = {
  ...passedProbe,
  readyReason: null,
  readyMessage: null,
  scratchFreeBytes: 20,
  scratchFloorBytes: 10,
};
const bytes = (count: number) => `${count} B`;

test("a ready SSH host has no readiness problem", () => {
  assert.equal(transcodeSshReadinessProblem(readyProbe, t, bytes), null);
});

test("an SSH host's readiness problem is said from its code and fields", () => {
  assert.equal(
    transcodeSshReadinessProblem(
      {
        ...readyProbe,
        readyReason: "TRANSCODE_SSH_HOST_SCRATCH_LOW",
        readyMessage: "server words",
        scratchFreeBytes: 5,
      },
      t,
      bytes,
    ),
    "5 B free, below the floor of 10 B",
  );
  assert.equal(
    transcodeSshReadinessProblem(
      {
        ...readyProbe,
        readyReason: "TRANSCODE_SSH_HOST_FORWARD_UNAVAILABLE",
        readyMessage: "server words",
      },
      t,
      bytes,
    ),
    en["transcoding.refusal.sshHostForwardUnavailable"],
  );
  assert.equal(
    transcodeSshReadinessProblem(
      {
        ...readyProbe,
        readyReason: "TRANSCODE_SSH_HOST_READINESS_NOT_CHECKED",
      },
      t,
      bytes,
    ),
    en["transcoding.refusal.sshHostReadinessNotChecked"],
  );
  // The probe's own failure comes first.
  assert.equal(
    transcodeSshReadinessProblem(
      {
        ...readyProbe,
        reason: "TRANSCODE_SSH_HOST_FFMPEG_NOT_FOUND",
        readyReason: "TRANSCODE_SSH_HOST_FFMPEG_NOT_FOUND",
      },
      t,
      bytes,
    ),
    en["transcoding.refusal.sshHostFfmpegNotFound"],
  );
  // A code this client does not know shows the server's sentence.
  assert.equal(
    transcodeSshReadinessProblem(
      {
        ...readyProbe,
        readyReason: "TRANSCODE_SSH_HOST_SOMETHING_NEW",
        readyMessage: "Something new happened.",
      },
      t,
      bytes,
    ),
    "Something new happened.",
  );
});

test("a passed SSH host test has no problem", () => {
  assert.equal(transcodeSshProbeProblem(passedProbe, t), null);
});

test("a failed SSH host test is said from its code and facts", () => {
  assert.equal(
    transcodeSshProbeProblem(
      {
        ...passedProbe,
        reason: "TRANSCODE_SSH_HOST_FFMPEG_EXITED_NON_ZERO",
        message: "ffmpeg exited with status 3.",
        exitStatus: 3,
      },
      t,
    ),
    "ffmpeg ended with exit status 3.",
  );
  assert.equal(
    transcodeSshProbeProblem(
      {
        ...passedProbe,
        reason: "TRANSCODE_SSH_HOST_FFMPEG_SIGNALLED",
        signal: "KILL",
      },
      t,
    ),
    "ffmpeg was stopped by signal KILL.",
  );
  assert.equal(
    transcodeSshProbeProblem(
      {
        ...passedProbe,
        reason: "TRANSCODE_SSH_HOST_PROBE_TIMED_OUT",
        timeoutSeconds: 45,
      },
      t,
    ),
    "The test did not finish within 45 seconds.",
  );
  assert.equal(
    transcodeSshProbeProblem(
      {
        ...passedProbe,
        reason: "TRANSCODE_SSH_HOST_PROBE_OUTPUT_TOO_LARGE",
        maxOutputBytes: 1024,
      },
      t,
    ),
    "A test command printed more than 1024 bytes.",
  );
  assert.equal(
    transcodeSshProbeProblem(
      { ...passedProbe, reason: "TRANSCODE_SSH_HOST_HOST_KEY_MISMATCH" },
      t,
    ),
    dictionary["transcoding.refusal.sshHostKeyMismatch"],
  );
});

test("an SSH host test failure this client does not know shows the server's sentence", () => {
  assert.equal(
    transcodeSshProbeProblem(
      {
        ...passedProbe,
        reason: "TRANSCODE_SSH_HOST_SOMETHING_NEW",
        message: "Something new went wrong.",
      },
      t,
    ),
    "Something new went wrong.",
  );
});

test("a plan notice is said from its code and facts, and an unknown one shown as sent", () => {
  for (const key of Object.values(TRANSCODE_PLAN_NOTICE_KEYS)) {
    assert.ok(en[key as keyof typeof en], key);
  }
  assert.equal(
    transcodePlanNoticeMessage(
      "TRANSCODE_PLAN_LOSES_EMBEDDED_CAPTIONS",
      [{ key: "captionStandards", values: ["CEA-608", "CEA-708"] }],
      t,
    ),
    en["transcoding.notice.losesEmbeddedCaptions"].replace(
      "{{standards}}",
      "CEA-608, CEA-708",
    ),
  );
  assert.equal(
    transcodePlanNoticeMessage(
      "TRANSCODE_PLAN_HDR_MASTERING_NOT_WRITTEN",
      [{ key: "encoder", value: "av1_nvenc" }],
      t,
    ),
    en["transcoding.notice.hdrMasteringNotWritten"].replace(
      "{{encoder}}",
      "av1_nvenc",
    ),
  );
  assert.equal(
    transcodePlanNoticeMessage("TRANSCODE_PLAN_SOMETHING_NEW", [], t),
    "TRANSCODE_PLAN_SOMETHING_NEW",
  );
});

test("an SSH host that cannot open a forward says why from its facts", () => {
  const condition = (cause: string | null) => ({
    reason: "TRANSCODE_SSH_HOST_FORWARD_UNAVAILABLE",
    facts: [
      { key: "forwardAddress", value: "127.0.0.1" },
      ...(cause === null ? [] : [{ key: "forwardCause", value: cause }]),
    ],
  });
  const lead =
    "Cannot open a forward on its loopback address (127.0.0.1), so it runs only jobs whose source is mapped on it.";
  assert.equal(
    transcodeSshForwardProblem(
      condition("TRANSCODE_SSH_HOST_FORWARD_REFUSED"),
      t,
    ),
    `${lead} Its SSH server refused the forward: check that AllowTcpForwarding permits remote forwarding for this user.`,
  );
  assert.equal(
    transcodeSshForwardProblem(
      condition("TRANSCODE_SSH_HOST_CONNECTION_LOST"),
      t,
    ),
    `${lead} The connection to the host was lost.`,
  );
  // A forward that did not open in time is told apart from a refused one.
  assert.equal(
    transcodeSshForwardProblem(
      condition("TRANSCODE_SSH_HOST_FORWARD_TIMED_OUT"),
      t,
    ),
    `${lead} The port forward did not open in time.`,
  );
  // A cause this client does not know adds nothing.
  assert.equal(
    transcodeSshForwardProblem(
      condition("TRANSCODE_SSH_HOST_SOMETHING_NEW"),
      t,
    ),
    lead,
  );
  assert.equal(transcodeSshForwardProblem(condition(null), t), lead);
});

test("a managed ffmpeg failure follows its stored code", () => {
  const failure = (code: string) => ({
    code,
    message: "server words",
    hostGlibc: null,
    requiredGlibc: null,
    version: null,
    keptVersion: null,
    checkReason: null,
  });
  // A new binary that failed its check names its release, and the one kept.
  const check = {
    ...failure("TRANSCODE_LOCAL_FFMPEG_NEW_BINARY_CHECK_FAILED"),
    version: "9.1-scryer.4",
    keptVersion: "9.1-scryer.3",
    checkReason: "TRANSCODE_LOCAL_FFMPEG_PROBE_FAILED",
  };
  assert.equal(
    transcodeManagedFfmpegFailureMessage(check, t),
    en["transcoding.refusal.managedFfmpegNewBinaryDidNotRunKept"]
      .replace("{{version}}", "9.1-scryer.4")
      .replace("{{kept}}", "9.1-scryer.3"),
  );
  assert.equal(
    transcodeManagedFfmpegFailureMessage(
      { ...check, checkReason: "TRANSCODE_LOCAL_FFMPEG_FFMPEG_TOO_OLD" },
      t,
    ),
    en["transcoding.refusal.managedFfmpegNewBinaryTooOldKept"]
      .replace("{{version}}", "9.1-scryer.4")
      .replace("{{kept}}", "9.1-scryer.3"),
  );
  assert.equal(
    transcodeManagedFfmpegFailureMessage(
      {
        ...check,
        keptVersion: null,
        checkReason: "TRANSCODE_LOCAL_FFMPEG_FFMPEG_TOO_OLD",
      },
      t,
    ),
    en["transcoding.refusal.managedFfmpegNewBinaryTooOld"].replace(
      "{{version}}",
      "9.1-scryer.4",
    ),
  );
  assert.equal(
    transcodeManagedFfmpegFailureMessage(
      { ...check, keptVersion: null, checkReason: null },
      t,
    ),
    en["transcoding.refusal.managedFfmpegNewBinaryDidNotRun"].replace(
      "{{version}}",
      "9.1-scryer.4",
    ),
  );
  assert.equal(
    transcodeManagedFfmpegFailureMessage(
      failure("TRANSCODE_LOCAL_FFMPEG_ARCHIVE_UNSAFE"),
      t,
    ),
    en["transcoding.refusal.managedFfmpegArchiveUnsafe"],
  );
  assert.equal(
    transcodeManagedFfmpegFailureMessage(
      failure("TRANSCODE_LOCAL_FFMPEG_INSTALL_FAILED"),
      t,
    ),
    en["transcoding.refusal.managedFfmpegInstallFailed"],
  );
  // A glibc refusal names both versions from their fields.
  const glibc = transcodeManagedFfmpegFailureMessage(
    {
      ...failure("TRANSCODE_LOCAL_FFMPEG_GLIBC_TOO_OLD"),
      hostGlibc: "2.17",
      requiredGlibc: "2.28",
    },
    t,
  );
  assert.equal(
    glibc,
    en["transcoding.refusal.managedFfmpegGlibcTooOld"]
      .replace("{{host}}", "2.17")
      .replace("{{required}}", "2.28"),
  );
  assert.ok(glibc.includes("2.17") && glibc.includes("2.28"));
  // A code this client does not know shows the server's sentence.
  assert.equal(
    transcodeManagedFfmpegFailureMessage(
      failure("TRANSCODE_LOCAL_FFMPEG_SOMETHING_NEW"),
      t,
    ),
    "server words",
  );
});
