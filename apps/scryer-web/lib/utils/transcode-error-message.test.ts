import assert from "node:assert/strict";
import test from "node:test";

import en from "../i18n/locales/en.ts";
import {
  TRANSCODE_FIELD_LABEL_KEYS,
  TRANSCODE_PARKED_REASON_KEYS,
  TRANSCODE_REFUSAL_KEYS,
  TRANSCODE_WORKER_HEALTH_KEYS,
  TRANSCODE_WORKER_PROBLEM_KEYS,
  transcodeErrorMessage,
  transcodeFieldLabel,
  transcodeParkedReasonMessage,
  transcodeRefusalField,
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
    transcodeWorkerDispatchRefusalMessage("TRANSCODE_WORKER_NEW_THING", t),
    "TRANSCODE_WORKER_NEW_THING",
  );
});

test("releasing a job the worker no longer holds names that, not the sentence", () => {
  const error = refusal("not found: transcode worker w1 holds no parked job j1", {
    code: "NOT_FOUND",
    reason: "TRANSCODE_WORKER_PARKED_JOB_NOT_FOUND",
  });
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
