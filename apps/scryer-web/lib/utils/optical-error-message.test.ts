import assert from "node:assert/strict";
import test from "node:test";

import en from "../i18n/locales/en.ts";
import {
  OPTICAL_REFUSAL_KEYS,
  opticalErrorMessage,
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
  localWorkerEnabled: true,
  localWorkerDrives: ["/dev/sr0"],
  freemkvKeydbPath: null,
  makemkvPath: "/opt/makemkv/bin/makemkvcon",
  makemkvRegistered: false,
};

test("blank drive lines and blank reader paths do not count as edits", () => {
  const edited = {
    ...SAVED,
    localWorkerDrives: ["  /dev/sr0 ", "", "   "],
    freemkvKeydbPath: "  ",
  };
  assert.equal(opticalSettingsDirty(SAVED, edited), false);
  assert.deepEqual(opticalSettingsInput(edited), SAVED);
});

test("a changed drive list or path is an edit", () => {
  assert.equal(
    opticalSettingsDirty(SAVED, {
      ...SAVED,
      localWorkerDrives: ["/dev/sr0", "/dev/sr1"],
    }),
    true,
  );
  assert.equal(
    opticalSettingsDirty(SAVED, { ...SAVED, makemkvPath: "" }),
    true,
  );
});
