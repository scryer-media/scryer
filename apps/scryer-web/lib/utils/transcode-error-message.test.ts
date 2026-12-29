import assert from "node:assert/strict";
import test from "node:test";

import en from "../i18n/locales/en.ts";
import {
  TRANSCODE_EXPERT_REFUSAL_KEYS,
  TRANSCODE_FIELD_LABEL_KEYS,
  TRANSCODE_JOIN_REASON_KEYS,
  TRANSCODE_PARKED_REASON_KEYS,
  TRANSCODE_PLAN_NOTICE_KEYS,
  TRANSCODE_REFUSAL_KEYS,
  TRANSCODE_WORKER_HEALTH_KEYS,
  TRANSCODE_WORKER_PROBLEM_KEYS,
  transcodeErrorMessage,
  transcodeExpertRefusalMessage,
  transcodeFieldLabel,
  transcodeJobReasonMessage,
  transcodeManagedFfmpegFailureMessage,
  transcodeManagedFfmpegHeldMessage,
  transcodeManagedWorkerHeldMessage,
  transcodeParkedReasonMessage,
  transcodePlanNoticeMessage,
  transcodeRefusalField,
  transcodeRefusalMappingIndex,
  transcodeWorkerDispatchRefusalMessage,
  transcodeWorkerHealthMessage,
  transcodeWorkerProblemMessage,
} from "./transcode-error-message.ts";
import { transcodeJobErrorMessage } from "./activity-jobs.ts";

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
    transcodeFieldLabel("expert.videoArguments", t),
    en["transcoding.expert.videoArguments"],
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

test("a worker schedule's refusals have their own words", () => {
  const messages = [
    "TRANSCODE_WORKER_SCHEDULE_NO_WINDOWS",
    "TRANSCODE_WORKER_SCHEDULE_WINDOWS_NOT_TAKEN",
  ].map((reason) =>
    transcodeErrorMessage(
      refusal("validation: x", { code: "VALIDATION_ERROR", reason }),
      t,
      "Save failed",
    ),
  );
  assert.equal(new Set(messages).size, 2);
  assert.ok(!messages.includes("Save failed"), messages.join("\n"));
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
    transcodeWorkerHealthMessage("WORKER_SCRATCH_GROUP_WRITABLE", t),
    en["transcoding.health.scratchGroupWritable"],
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
  const workerPath = refusal("validation: x", {
    code: "VALIDATION_ERROR",
    reason: "TRANSCODE_SSH_HOST_WORKER_PATH_INVALID",
    maxPathChars: "512",
  });
  assert.equal(
    transcodeErrorMessage(workerPath, t, "Save failed"),
    en["transcoding.refusal.sshHostWorkerPathInvalid"].replace(
      "{{max}}",
      "512",
    ),
  );
});

test("a started or SSH worker's refusal follows its reason", () => {
  for (const [reason, key] of [
    [
      "TRANSCODE_WORKER_NAME_RESERVED",
      "transcoding.refusal.workerNameReserved",
    ],
    [
      "TRANSCODE_STARTED_WORKER_KEY_MISMATCH",
      "transcoding.refusal.startedWorkerKeyMismatch",
    ],
    [
      "TRANSCODE_SSH_WORKER_SCRATCH_LOCKED",
      "transcoding.refusal.sshWorkerScratchLocked",
    ],
    [
      "TRANSCODE_WORKER_STARTED_BY_SCRYER",
      "transcoding.refusal.workerStartedByScryer",
    ],
    [
      "TRANSCODE_SSH_WORKER_STREAM_NOT_CLEAN",
      "transcoding.refusal.sshWorkerStreamNotClean",
    ],
  ] as const) {
    const error = refusal("validation: x", {
      code: "VALIDATION_ERROR",
      reason,
    });
    assert.equal(transcodeErrorMessage(error, t, "Save failed"), en[key]);
  }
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

test("an undecided scan notice counts the pictures when the analysis read them", () => {
  assert.equal(
    transcodePlanNoticeMessage(
      "TRANSCODE_PLAN_SCAN_UNDECIDED",
      [
        { key: "stream", value: "0" },
        { key: "pictures", value: "240" },
        { key: "progressivePictures", value: "200" },
        { key: "interlacedPictures", value: "40" },
      ],
      t,
    ),
    "Of the 240 pictures the analysis read, 200 are progressive and 40 interlaced, so it could not tell whether the source video is interlaced; the encode is not deinterlaced.",
  );
  assert.equal(
    transcodePlanNoticeMessage(
      "TRANSCODE_PLAN_SCAN_UNDECIDED",
      [{ key: "stream", value: "0" }],
      t,
    ),
    en["transcoding.notice.scanUndecided"],
  );
});

test("a held or waiting transcode job is said from its code and facts", () => {
  const at = (value: string) => `<${value}>`;
  assert.equal(
    transcodeJobReasonMessage(
      "TRANSCODE_JOB_SOURCE_INTERLACED",
      [
        { key: "fieldOrder", value: "top_first" },
        { key: "pictures", value: "1200" },
        { key: "interlacedPictures", value: "1200" },
      ],
      t,
      at,
    ),
    "The source video is interlaced: 1,200 of the 1,200 pictures read are interlaced. An encode with an Expert profile, or of a source whose length is unknown, is not deinterlaced, so the job was not started.",
  );
  assert.equal(
    transcodeJobReasonMessage(
      "TRANSCODE_JOB_SOURCE_INTERLACED",
      [{ key: "fieldOrder", value: "bottom_first" }],
      t,
      at,
    ),
    "The source video is interlaced (bottom field first). An encode with an Expert profile, or of a source whose length is unknown, is not deinterlaced, so the job was not started.",
  );
  // `interlaced` names no order, so the sentence leaves it out.
  assert.equal(
    transcodeJobReasonMessage(
      "TRANSCODE_JOB_SOURCE_INTERLACED",
      [{ key: "fieldOrder", value: "interlaced" }],
      t,
      at,
    ),
    en["transcoding.job.reason.sourceInterlaced"],
  );
  assert.equal(
    transcodeJobReasonMessage(
      "TRANSCODE_JOB_SOURCE_SCAN_UNKNOWN",
      [{ key: "codec", value: "mpeg2video" }],
      t,
      at,
    ),
    "The analysis did not read the pictures of the source's mpeg2video video, so it cannot tell whether they are interlaced. Analyze the file again to settle it.",
  );
  assert.equal(
    transcodeJobReasonMessage(
      "TRANSCODE_JOB_WAITING_FOR_SCRATCH_SPACE",
      [
        { key: "availableBytes", value: "1073741824" },
        { key: "requiredBytes", value: "6442450944" },
      ],
      t,
      at,
    ),
    "Waiting for free space in Scryer's transcode scratch folder: 1.0 GiB free, 6.0 GiB needed.",
  );
  assert.equal(
    transcodeJobReasonMessage(
      "TRANSCODE_JOB_PLACEMENT_WAITING_FOR_SPACE",
      [
        { key: "availableBytes", value: "1073741824" },
        { key: "requiredBytes", value: "2147483648" },
        { key: "placementCause", value: "IMPORT_DISK_FULL" },
        { key: "retryAt", value: "2026-12-15T20:00:00Z" },
        { key: "placementAttempts", value: "3" },
      ],
      t,
      at,
    ),
    [
      "The transcode is verified and kept, but the library's volume has 1.0 GiB free and it needs 2.0 GiB.",
      en["error.reason.IMPORT_DISK_FULL" as keyof typeof en],
      "Scryer tries again by <2026-12-15T20:00:00Z>.",
      "Attempts so far: 3.",
    ].join(" "),
  );
  // A cause this client does not know adds nothing.
  assert.equal(
    transcodeJobReasonMessage(
      "TRANSCODE_JOB_PLACEMENT_WAITING",
      [
        { key: "placementCause", value: "SOMETHING_NEW" },
        { key: "retryAt", value: "2026-12-15T20:00:00Z" },
        { key: "placementAttempts", value: "1" },
      ],
      t,
      at,
    ),
    `${en["transcoding.job.reason.placementWaiting"]} Scryer tries again by <2026-12-15T20:00:00Z>. Attempts so far: 1.`,
  );
  assert.equal(
    transcodeJobReasonMessage(
      "TRANSCODE_JOB_WAITING_FOR_SOURCE",
      [
        { key: "sourceCause", value: "DISK_PATH_MISSING" },
        { key: "sourceFolder", value: "AWAY" },
        { key: "retryAt", value: "2026-12-15T20:00:00Z" },
        { key: "sourceAttempts", value: "2" },
      ],
      t,
      at,
    ),
    "Waiting to read the source file. The job starts once the file can be read. The file is not at its path. Its library folder cannot be listed. Its share may not be mounted. Scryer tries again by <2026-12-15T20:00:00Z>. Attempts so far: 2.",
  );
  // With its folder there, the file itself is missing, and the wait ends.
  assert.equal(
    transcodeJobReasonMessage(
      "TRANSCODE_JOB_WAITING_FOR_SOURCE",
      [
        { key: "sourceCause", value: "DISK_PATH_MISSING" },
        { key: "sourceFolder", value: "PRESENT" },
        { key: "sourceGiveUpAt", value: "2026-12-16T20:00:00Z" },
        { key: "retryAt", value: "2026-12-15T20:00:00Z" },
        { key: "sourceAttempts", value: "2" },
      ],
      t,
      at,
    ),
    "Waiting to read the source file. The job starts once the file can be read. The file is not at its path. Scryer tries again by <2026-12-15T20:00:00Z>. If the file still cannot be read by <2026-12-16T20:00:00Z>, the job ends. Attempts so far: 2.",
  );
  // The jobs behind the one that found the share away carry no facts.
  assert.equal(
    transcodeJobReasonMessage("TRANSCODE_JOB_WAITING_FOR_SOURCE", [], t, at),
    en["transcoding.job.reason.waitingForSource"],
  );
  assert.equal(
    transcodeJobReasonMessage(
      "TRANSCODE_JOB_SOURCE_UNREADABLE",
      [{ key: "sourceCause", value: "DISK_TIMED_OUT" }],
      t,
      at,
    ),
    "The source file could not be read. Reading the file took too long.",
  );
  assert.equal(
    transcodeJobReasonMessage(
      "TRANSCODE_JOB_SOURCE_UNREADABLE",
      [
        { key: "sourceCause", value: "MEDIA_READERS_BUSY" },
        { key: "sourceFolder", value: "AWAY" },
      ],
      t,
      at,
    ),
    "The source file could not be read. Other files are still being read, so this one was not tried. Its library folder cannot be listed. Its share may not be mounted.",
  );
  assert.equal(
    transcodeJobReasonMessage("TRANSCODE_JOB_SOURCE_UNREADABLE", [], t, at),
    null,
  );
  assert.equal(
    transcodeJobReasonMessage("TRANSCODE_JOB_SOMETHING_NEW", [], t, at),
    null,
  );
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
  // Below the level disc and menu work needs reads the same.
  assert.equal(
    transcodeManagedFfmpegFailureMessage(
      { ...check, checkReason: "TRANSCODE_LOCAL_FFMPEG_OUTDATED" },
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
  assert.equal(
    transcodeManagedFfmpegFailureMessage(
      failure("TRANSCODE_LOCAL_FFMPEG_REMOVE_FAILED"),
      t,
    ),
    en["transcoding.refusal.managedFfmpegRemoveFailed"],
  );
  assert.equal(
    transcodeManagedFfmpegFailureMessage(
      failure("TRANSCODE_MANAGED_WORKER_REMOVE_FAILED"),
      t,
    ),
    en["transcoding.refusal.managedWorkerRemoveFailed"],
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

test("a chroma or object audio notice names what the facts say", () => {
  assert.equal(
    transcodePlanNoticeMessage(
      "TRANSCODE_PLAN_CHROMA_SUBSAMPLED_TO_420",
      [{ key: "chromaSubsampling", value: "4:2:2" }],
      t,
    ),
    "The source's chroma is 4:2:2; the encode is 4:2:0.",
  );
  assert.equal(
    transcodePlanNoticeMessage(
      "TRANSCODE_PLAN_OBJECT_AUDIO_COPIED",
      [
        { key: "stream", value: "2" },
        { key: "objectAudio", value: "dts_x" },
      ],
      t,
    ),
    "An object audio track (DTS:X) is copied as it is instead of being converted to Opus.",
  );
});

test("a queue refusal is filled from its facts, and plain without them", () => {
  const full = refusal("validation: the queue is full", {
    code: "VALIDATION_ERROR",
    reason: "TRANSCODE_JOB_QUEUE_FULL",
    maxOpenJobs: 500,
  });
  assert.equal(
    transcodeJobErrorMessage(full, t, "Could not queue"),
    "The transcode queue is full: it holds at most 500 jobs that have not finished.",
  );
  const taken = refusal("validation: taken", {
    code: "VALIDATION_ERROR",
    reason: "TRANSCODE_JOB_DESTINATION_TAKEN",
    destination: "/library/Film (2020)/Film (2020).enc.mkv",
  });
  assert.match(
    transcodeJobErrorMessage(taken, t, "Could not queue"),
    /^Another file is already at \/library\/Film \(2020\)\/Film \(2020\)\.enc\.mkv,/,
  );
  const queued = refusal("validation: already", {
    code: "VALIDATION_ERROR",
    reason: "TRANSCODE_JOB_ALREADY_QUEUED",
  });
  assert.equal(
    transcodeJobErrorMessage(queued, t, "Could not queue"),
    en["transcoding.job.reason.alreadyQueued"],
  );
  const missing = refusal("not found", {
    code: "NOT_FOUND",
    reason: "TRANSCODE_JOB_PROFILE_NOT_FOUND",
  });
  assert.equal(
    transcodeJobErrorMessage(missing, t, "Could not queue"),
    en["transcoding.job.reason.profileNotFound"],
  );
  const profile = refusal("validation: name", {
    code: "VALIDATION_ERROR",
    reason: "TRANSCODE_PROFILE_NAME_TAKEN",
  });
  assert.equal(
    transcodeJobErrorMessage(profile, t, "Could not queue"),
    en["transcoding.refusal.profileNameTaken"],
  );
});

test("an output check failure names the check from its facts", () => {
  const facts = (entries: Record<string, string>) =>
    Object.entries(entries).map(([key, value]) => ({ key, value }));
  const said = (entries: Record<string, string>) =>
    transcodeJobReasonMessage(
      "TRANSCODE_JOB_OUTPUT_TRACK_MISMATCH",
      facts(entries),
      t,
      (value) => value,
    );
  const general = en["transcoding.job.reason.outputTrackMismatch"];
  assert.equal(
    said({ check: "tracks", sourceValue: "3", outputValue: "2" }),
    `${general} The finished file has 2 tracks, but the source has 3.`,
  );
  assert.equal(
    said({
      stream: "1",
      check: "start",
      sourceValue: "0",
      outputValue: "1500",
    }),
    `${general} Source stream 1 starts at 1,500 ms in the finished file, but at 0 ms in the source.`,
  );
  assert.equal(
    said({
      stream: "2",
      check: "end",
      sourceValue: "60000",
      outputValue: "59000",
    }),
    `${general} Source stream 2 ends at 59,000 ms in the finished file, but at 60,000 ms in the source.`,
  );
  assert.equal(
    said({ stream: "0", check: "packets", sourceValue: "1", outputValue: "0" }),
    `${general} The video of source stream 0 has no frames in the finished file.`,
  );
  assert.equal(
    said({ check: "segments", sourceValue: "4", outputValue: "9" }),
    `${general} Encoded video segment 4 is missing from the finished file, which joined 9 segments.`,
  );
  assert.equal(
    said({
      stream: "1",
      check: "content",
      sourceValue: "2000",
      outputValue: "2040",
    }),
    `${general} Source stream 1 was copied, but its packets from 2,000 ms in the source differ from those at 2,040 ms in the finished file.`,
  );
  assert.equal(
    said({
      stream: "1",
      check: "content",
      sourceValue: "2000",
      outputValue: "",
    }),
    `${general} Source stream 1 was copied, but its packets from 2,000 ms in the source are missing from the finished file.`,
  );
  assert.equal(
    said({ stream: "0", check: "turn", sourceValue: "90", outputValue: "270" }),
    `${general} The source's picture is rotated 90°, but the finished file's video is rotated 270°.`,
  );
  assert.equal(
    said({
      stream: "0",
      check: "turn",
      sourceValue: "90",
      outputValue: "none",
    }),
    `${general} The source's picture is rotated 90°, but the finished file's video lost that rotation.`,
  );
  // A check this client does not know, or one without its facts, says only
  // that the check failed.
  assert.equal(
    said({ check: "colour", sourceValue: "1", outputValue: "2" }),
    general,
  );
  assert.equal(said({ check: "start", sourceValue: "0" }), general);
  assert.equal(said({}), general);
});

test("a failed join adds the join's own reason when this client knows it", () => {
  assert.equal(
    transcodeJobReasonMessage(
      "TRANSCODE_JOB_ASSEMBLY_FAILED",
      [{ key: "joinReason", value: "TRANSCODE_JOIN_SEGMENT_TURN_MISMATCH" }],
      t,
      (value) => value,
    ),
    `${en["transcoding.job.reason.assemblyFailed"]} An encoded video segment states another picture rotation than the source's.`,
  );
  assert.equal(
    transcodeJobReasonMessage(
      "TRANSCODE_JOB_DISC_SEAM_CHECK_FAILED",
      [
        { key: "discItem", value: "1" },
        { key: "joinReason", value: "TRANSCODE_JOIN_APPEND_SEAM_CHECK_FAILED" },
      ],
      t,
      (value) => value,
    ),
    `${en["transcoding.job.reason.discSeamCheckFailed"]} ${en["transcoding.join.reason.appendSeamCheckFailed"]}`,
  );
  // Without a known join code the caller says the reason from its code.
  assert.equal(
    transcodeJobReasonMessage(
      "TRANSCODE_JOB_ASSEMBLY_FAILED",
      [{ key: "joinReason", value: "TRANSCODE_JOIN_SOMETHING_NEW" }],
      t,
      (value) => value,
    ),
    null,
  );
  assert.equal(
    transcodeJobReasonMessage("TRANSCODE_JOB_ASSEMBLY_FAILED", [], t, (v) => v),
    null,
  );
});

test("every join reason has an English sentence", () => {
  for (const key of Object.values(TRANSCODE_JOIN_REASON_KEYS)) {
    assert.ok(Object.hasOwn(en, key), key);
  }
});

test("every Expert refusal has English copy with and without its argument", () => {
  for (const key of Object.values(TRANSCODE_EXPERT_REFUSAL_KEYS)) {
    assert.ok(dictionary[key], `missing English copy for ${key}`);
    assert.ok(
      dictionary[`${key}Named`],
      `missing English copy for ${key}Named`,
    );
  }
  for (const suffix of ["As", "NamedAs"]) {
    const key = `transcoding.refusal.expertSpelling${suffix}`;
    assert.ok(dictionary[key], `missing English copy for ${key}`);
  }
});

test("an Expert refusal names the argument at fault when the server sends it", () => {
  const cases: [string, string | null, string, string][] = [
    [
      "GUARD_EXPERT_ARGUMENTS",
      "libx264",
      "The arguments name libx264, which is not this profile's encoder. Name the profile's encoder with -c:v.",
      "These ffmpeg arguments do not fit this profile. Check that they name the profile's encoder.",
    ],
    [
      "GUARD_EXPERT_TEXT",
      "'",
      "The ffmpeg arguments cannot be read at '. Close every quote, and do not end with a backslash.",
      "The ffmpeg arguments cannot be read. Close every quote, and do not end with a backslash.",
    ],
    [
      "GUARD_EXPERT_TOO_LONG",
      "xxxx",
      "The argument starting xxxx is too long. Shorten it.",
      "The ffmpeg arguments are too long. Shorten them.",
    ],
    [
      "GUARD_EXPERT_WORD",
      "out.mkv",
      "Remove out.mkv. Every word must be an option or its value, because Scryer writes the output itself.",
      "Remove the stray word. Every word must be an option or its value, because Scryer writes the output itself.",
    ],
    [
      "GUARD_EXPERT_OPTION",
      "--",
      "Remove --. Scryer sets it itself, or it reaches outside the encode.",
      "Remove the option that Scryer sets itself or that reaches outside the encode.",
    ],
    [
      "GUARD_EXPERT_NO_VALUE",
      "-crf",
      "Give -crf a value, or remove it.",
      "An option has no value. Give it one or remove it.",
    ],
    [
      "GUARD_EXPERT_SPELLING",
      "-vcodec",
      "Write -vcodec in the accepted form: -c:v and -vf for video, -c:a and -af for audio.",
      "Name the encoder with -c:v or -c:a, and the filters with -vf or -af.",
    ],
    [
      "GUARD_EXPERT_FILTERS",
      "-vf",
      "Remove the second -vf. Use one filter chain, with its filters separated by commas.",
      "Use one filter chain, with its filters separated by commas.",
    ],
    [
      "GUARD_EXPERT_STREAMS",
      "-metadata",
      "-metadata must name audio streams, as in -metadata:s:a.",
      "Metadata options in the audio arguments must name audio streams, as in -metadata:s:a.",
    ],
    [
      "GUARD_EXPERT_ENCODER",
      "copy",
      "Replace copy with an encoder. To keep the stream as it is, leave the arguments empty.",
      "Name the video encoder with -c:v.",
    ],
  ];
  for (const [reason, argument, named, unnamed] of cases) {
    assert.equal(
      transcodeErrorMessage(
        refusal("validation: x", {
          code: "VALIDATION_ERROR",
          reason,
          argument,
        }),
        t,
        "Save failed",
      ),
      named,
      reason,
    );
    assert.equal(
      transcodeErrorMessage(
        refusal("validation: x", { code: "VALIDATION_ERROR", reason }),
        t,
        "Save failed",
      ),
      unnamed,
      reason,
    );
    assert.equal(
      transcodeExpertRefusalMessage(reason, { argument: "" }, t),
      unnamed,
      reason,
    );
  }
});

test("a spelling refusal names the accepted spelling when the server sends it", () => {
  assert.equal(
    transcodeExpertRefusalMessage(
      "GUARD_EXPERT_SPELLING",
      { argument: "-c", accepted: "-c:v" },
      t,
    ),
    "Write -c as -c:v.",
  );
  assert.equal(
    transcodeExpertRefusalMessage(
      "GUARD_EXPERT_SPELLING",
      { accepted: "-af" },
      t,
    ),
    "Write it as -af.",
  );
  // Only the spelling refusal shows an accepted spelling.
  assert.equal(
    transcodeExpertRefusalMessage(
      "GUARD_EXPERT_NO_VALUE",
      { argument: "-crf", accepted: "-c:v" },
      t,
    ),
    "Give -crf a value, or remove it.",
  );
  assert.equal(transcodeExpertRefusalMessage("GUARD_FORMAT", {}, t), null);
});

test("an Expert refusal kept as a job reason reads from its facts", () => {
  assert.equal(
    transcodeJobReasonMessage(
      "GUARD_EXPERT_SPELLING",
      [
        { key: "argument", value: "-filter" },
        { key: "accepted", value: "-vf" },
      ],
      t,
      (value) => value,
    ),
    "Write -filter as -vf.",
  );
  assert.equal(
    transcodeJobReasonMessage("GUARD_EXPERT_OPTION", [], t, (value) => value),
    "Remove the option that Scryer sets itself or that reaches outside the encode.",
  );
});

test("profile kind refusals name the setting and say what to do", () => {
  const notForKind = (field: string) =>
    transcodeErrorMessage(
      refusal("validation: A Remux profile does not take level.", {
        code: "VALIDATION_ERROR",
        reason: "TRANSCODE_PROFILE_SETTING_NOT_FOR_KIND",
        field,
      }),
      t,
      "Could not save",
    );
  assert.equal(notForKind("level"), "Level does not apply to a Remux profile.");
  assert.equal(notForKind("video"), "Video does not apply to a Remux profile.");
  assert.equal(
    transcodeErrorMessage(
      refusal("validation: converts nothing", {
        code: "VALIDATION_ERROR",
        reason: "TRANSCODE_PROFILE_NOTHING_TO_ENCODE",
        field: "video",
      }),
      t,
      "Could not save",
    ),
    "This profile converts nothing. Switch on the video, the audio or both.",
  );
  assert.equal(
    transcodeErrorMessage(
      refusal("validation: level", {
        code: "VALIDATION_ERROR",
        reason: "TRANSCODE_PROFILE_SETTING_REQUIRED",
        field: "level",
      }),
      t,
      "Could not save",
    ),
    "Level is required.",
  );
});

test("the Expert permission refusal is read from the UNAUTHORIZED code", () => {
  assert.equal(
    transcodeErrorMessage(
      refusal("unauthorized: Writing Expert ffmpeg arguments takes ...", {
        code: "UNAUTHORIZED",
        reason: "TRANSCODE_PROFILE_EXPERT_NOT_PERMITTED",
      }),
      t,
      "Could not save",
    ),
    "Expert needs the Manage System Settings permission.",
  );
});

test("Expert job refusals are said from their codes and facts", () => {
  const job = (reason: string, facts: Record<string, unknown> = {}) =>
    transcodeJobErrorMessage(
      refusal("validation: server words", {
        code: "VALIDATION_ERROR",
        reason,
        ...facts,
      }),
      t,
      "Could not queue",
    );
  assert.equal(
    job("TRANSCODE_JOB_EXPERT_ENCODER_UNKNOWN", {
      field: "expert.videoArguments",
      encoder: "libx264",
    }),
    "The Expert video arguments name libx264, which a transcode does not run. Name an AV1 or HEVC encoder with -c:v.",
  );
  assert.equal(
    job("TRANSCODE_JOB_EXPERT_ENCODER_UNKNOWN", {
      field: "expert.videoArguments",
    }),
    "The Expert video arguments name no encoder a transcode runs. Name an AV1 or HEVC encoder with -c:v.",
  );
  assert.equal(
    job("TRANSCODE_JOB_EXPERT_DURATION_UNKNOWN", { field: "expert" }),
    "An Expert video encode needs the file's length, and the analysis did not give it. Analyze the file again.",
  );
  assert.equal(
    job("TRANSCODE_JOB_EXPERT_OUTPUT_FORMAT", {
      codec: "h264",
      container: "mp4",
    }),
    "The Expert encode made h264 in mp4, not AV1 or HEVC video in Matroska, so it was not added to the library. The original was kept.",
  );
  assert.equal(
    job("TRANSCODE_JOB_EXPERT_OUTPUT_FORMAT"),
    "The Expert encode did not make AV1 or HEVC video in Matroska, so it was not added to the library. The original was kept.",
  );
  // A job refused by the pass builder carries the guard's own code.
  assert.equal(
    job("GUARD_EXPERT_SPELLING", { argument: "-vcodec", accepted: "-c:v" }),
    "Write -vcodec as -c:v.",
  );
  assert.equal(
    job("TRANSCODE_JOB_NOTHING_TO_CHANGE"),
    "This is a Remux profile, which copies Blu-ray and DVD discs only. It leaves a media file as it is.",
  );
});

test("a managed worker failure follows its stored code", () => {
  const check = {
    code: "TRANSCODE_MANAGED_WORKER_NEW_BINARY_CHECK_FAILED",
    message: "server words",
    hostGlibc: null,
    requiredGlibc: null,
    version: "0.2.5",
    keptVersion: "0.2.4",
    checkReason: "TRANSCODE_MANAGED_WORKER_NEW_BINARY_WRONG_VERSION",
  };
  assert.equal(
    transcodeManagedFfmpegFailureMessage(check, t),
    en["transcoding.refusal.managedWorkerNewBinaryWrongVersionKept"]
      .replace("{{version}}", "0.2.5")
      .replace("{{kept}}", "0.2.4"),
  );
  assert.equal(
    transcodeManagedFfmpegFailureMessage(
      { ...check, keptVersion: null, checkReason: null },
      t,
    ),
    en["transcoding.refusal.managedWorkerNewBinaryDidNotRun"].replace(
      "{{version}}",
      "0.2.5",
    ),
  );
  assert.equal(
    transcodeManagedFfmpegFailureMessage(
      { ...check, code: "TRANSCODE_MANAGED_WORKER_RELEASE_UNREACHABLE" },
      t,
    ),
    en["transcoding.refusal.managedWorkerReleaseUnreachable"],
  );
});

test("a managed ffmpeg too old for discs names the release to update to", () => {
  const held = {
    heldReason: "TRANSCODE_LOCAL_FFMPEG_OUTDATED",
    installedVersion: "9.1-scryer.6",
    defaultVersion: "9.1-scryer.7",
    updateVersion: "9.1-scryer.8" as string | null,
  };
  const expected = (required: string) =>
    en["transcoding.managedFfmpeg.outdated"]
      .replace("{{installed}}", "9.1-scryer.6")
      .replaceAll("{{required}}", required);
  assert.equal(
    transcodeManagedFfmpegHeldMessage(held, t),
    expected("9.1-scryer.8"),
  );
  assert.equal(
    transcodeManagedFfmpegHeldMessage({ ...held, updateVersion: null }, t),
    expected("9.1-scryer.7"),
  );
});

test("a managed worker Scryer does not start names both releases", () => {
  const held = {
    heldReason: "TRANSCODE_MANAGED_WORKER_OUTDATED",
    installedVersion: "0.2.3",
    defaultVersion: "0.2.5",
  };
  const expected = en["transcoding.managedWorker.outdated"]
    .replace("{{installed}}", "0.2.3")
    .replaceAll("{{required}}", "0.2.5");
  assert.equal(transcodeManagedWorkerHeldMessage(held, t), expected);
  // A code this client does not know still says the worker is held.
  assert.equal(
    transcodeManagedWorkerHeldMessage(
      { ...held, heldReason: "TRANSCODE_MANAGED_WORKER_SOMETHING_NEW" },
      t,
    ),
    expected,
  );
});
