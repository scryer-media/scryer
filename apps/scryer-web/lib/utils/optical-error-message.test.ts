import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

import en from "../i18n/locales/en.ts";
import {
  OPTICAL_REFUSAL_KEYS,
  opticalErrorMessage,
  opticalImportLoadFailure,
  opticalReasonMessage,
} from "./optical-error-message.ts";
import {
  opticalSettingsDirty,
  opticalSettingsInput,
} from "./optical-settings.ts";

const dictionary = en as Record<string, string>;
const t = (key: string) => dictionary[key] ?? key;

function refusal(message: string, extensions: Record<string, unknown>) {
  return { graphQLErrors: [{ message, extensions }] };
}

test("every optical reason has an English translation", () => {
  for (const [reason, key] of Object.entries(OPTICAL_REFUSAL_KEYS)) {
    assert.ok(dictionary[key], `${reason} maps to missing key ${key}`);
  }
});

test("a named optical refusal is shown in translation, whatever the sentence", () => {
  const error = refusal("validation: drive Lantern-1 is reading another disc", {
    code: "VALIDATION_ERROR",
    reason: "OPTICAL_DRIVE_BUSY",
    driveId: "worker:drive",
  });
  assert.equal(
    opticalErrorMessage(error, t, "Update failed"),
    dictionary["optical.refusal.driveBusy"],
  );
});

test("an unknown reason falls back to the server's sentence", () => {
  const error = refusal("the drive tray is jammed", {
    code: "VALIDATION_ERROR",
    reason: "OPTICAL_SOMETHING_NEW",
  });
  assert.equal(
    opticalErrorMessage(error, t, "Update failed"),
    "the drive tray is jammed",
  );
  assert.equal(opticalReasonMessage("OPTICAL_SOMETHING_NEW", t), null);
});

test("a reason under another coarse code is not taken as an optical refusal", () => {
  const error = refusal("permission denied", {
    code: "UNAUTHORIZED",
    reason: "OPTICAL_DRIVE_BUSY",
  });
  assert.notEqual(
    opticalErrorMessage(error, t, "Update failed"),
    dictionary["optical.refusal.driveBusy"],
  );
});

test("an optical import that is gone is named by its not-found reason", () => {
  const error = refusal("not found: optical import 7", {
    code: "NOT_FOUND",
    reason: "OPTICAL_IMPORT_NOT_FOUND",
  });
  assert.equal(
    opticalErrorMessage(error, t, "Import failed"),
    dictionary["optical.refusal.importNotFound"],
  );
});

const SAVED = {
  enabled: true,
  autoFallback: true,
  ejectAfterRead: false,
  copyMode: "WHOLE_DISC",
} as const;

test("each optical setting counts as an edit and saves as edited", () => {
  assert.equal(opticalSettingsDirty(SAVED, { ...SAVED }), false);
  for (const key of ["enabled", "autoFallback", "ejectAfterRead"] as const) {
    const edited = { ...SAVED, [key]: !SAVED[key] };
    assert.equal(opticalSettingsDirty(SAVED, edited), true, key);
    assert.deepEqual(opticalSettingsInput(edited), edited);
  }
  const copies = { ...SAVED, copyMode: "SELECTED_TITLES" } as const;
  assert.equal(opticalSettingsDirty(SAVED, copies), true);
  assert.deepEqual(opticalSettingsInput(copies), copies);
});

test("every reason the optical application names is translated", () => {
  const source = readFileSync(
    new URL(
      "../../../../crates/scryer-application/src/optical/refusal.rs",
      import.meta.url,
    ),
    "utf8",
  );
  const reasons = [
    ...source.matchAll(/pub const \w+: &str = "(OPTICAL_\w+)";/g),
    // Reasons that are enum variants name their code in one conversion.
    ...source.matchAll(/Self::\w+ => "(OPTICAL_\w+)"/g),
  ].map((match) => match[1]);
  assert.ok(reasons.includes("OPTICAL_DISABLED"));
  assert.ok(reasons.includes("OPTICAL_MAKEMKV_KEY_INVALID"));
  for (const reason of reasons) {
    assert.ok(
      Object.hasOwn(OPTICAL_REFUSAL_KEYS, reason),
      `${reason} has no translation key`,
    );
  }
});

test("a preview that failed on a seek says why in translation", () => {
  assert.equal(
    opticalReasonMessage("TRANSCODE_JOB_INPUT_SEEK_FAILED", t),
    dictionary["transcoding.job.reason.inputSeekFailed"],
  );
  assert.equal(
    opticalReasonMessage("TRANSCODE_JOB_INPUT_SEEK_LANDED_LATE", t),
    dictionary["transcoding.job.reason.inputSeekLandedLate"],
  );
  // A pass end this client has no text for leaves the general sentence.
  assert.equal(opticalReasonMessage("PASS_FFMPEG_FAILED", t), null);
});

test("an import that does not exist says so and offers no retry", () => {
  const missing = refusal("not found: optical import", {
    code: "NOT_FOUND",
    reason: "OPTICAL_IMPORT_NOT_FOUND",
  });
  assert.deepEqual(opticalImportLoadFailure(missing, t), {
    message: dictionary["optical.refusal.importNotFound"],
    canRetry: false,
  });
  const offline = { networkError: new Error("synthetic"), graphQLErrors: [] };
  assert.deepEqual(opticalImportLoadFailure(offline, t), {
    message: dictionary["error.disconnected"],
    canRetry: true,
  });
});
