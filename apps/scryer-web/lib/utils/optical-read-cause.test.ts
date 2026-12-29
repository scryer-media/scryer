import assert from "node:assert/strict";
import test from "node:test";

import en from "../i18n/locales/en.ts";
import type { OpticalReadCause } from "../graphql/optical.ts";
import {
  OPTICAL_READ_CAUSE_KEYS,
  OPTICAL_UPLOAD_FAULT_KEYS,
  opticalReadCauseText,
  OPTICAL_UPLOAD_REFUSAL_KEYS,
} from "./optical-read-cause.ts";

const t = (key: string, values?: Record<string, unknown>) =>
  values ? `${key} ${Object.values(values).join("/")}` : key;

const cause: OpticalReadCause = {
  kind: "READ_FILE_LENGTH",
  file: null,
  count: null,
  of: null,
  expectedBytes: null,
  actualBytes: null,
  message: null,
  error: null,
  exitStatus: null,
  ioFault: null,
  uploadFault: null,
  uploadStatus: null,
  uploadRefusal: null,
};

test("every cause and upload fault but the unknown one has its text", () => {
  for (const table of [
    OPTICAL_READ_CAUSE_KEYS,
    OPTICAL_UPLOAD_FAULT_KEYS,
    OPTICAL_UPLOAD_REFUSAL_KEYS,
  ]) {
    for (const [code, key] of Object.entries(table)) {
      if (code === "UNKNOWN") assert.equal(key, null);
      else assert.ok(key && Object.hasOwn(en, key), code);
    }
  }
});

test("a menu's files say the room they need or how reading them failed", () => {
  const menu = { ...cause, kind: "READ_MENU_CLIPS_FAILED" as const };
  const facts = (more: Partial<OpticalReadCause>) =>
    opticalReadCauseText({ ...menu, ...more }, t)?.facts;
  assert.deepEqual(
    facts({ expectedBytes: 2048, actualBytes: 1024 })?.map(
      (fact) => fact.split(" ")[0],
    ),
    ["optical.fact.needed", "optical.fact.free"],
  );
  assert.deepEqual(
    facts({ file: "VIDEO_TS/VIDEO_TS.VOB", ioFault: "IO_DEVICE_ERROR" }),
    [
      "optical.fact.file VIDEO_TS/VIDEO_TS.VOB",
      "optical.fact.code IO_DEVICE_ERROR",
    ],
  );
  assert.deepEqual(facts({ ioFault: "UNKNOWN" }), []);
});

test("a cause says what happened and the facts it has", () => {
  assert.deepEqual(
    opticalReadCauseText(
      {
        ...cause,
        file: "BDMV/STREAM/00001.m2ts",
        count: 2,
        of: 3,
        expectedBytes: 1024,
        actualBytes: "0",
      },
      t,
    )?.facts.map((fact) => fact.split(" ")[0]),
    [
      "optical.fact.file",
      "optical.fact.affected",
      "optical.fact.expected",
      "optical.fact.found",
    ],
  );
  assert.deepEqual(
    opticalReadCauseText(
      {
        ...cause,
        kind: "READ_UPLOAD_FAILED",
        uploadFault: "UPLOAD_TIMED_OUT",
        uploadStatus: 504,
      },
      t,
    ),
    {
      sentences: ["optical.cause.upload", "optical.upload.timedOut"],
      facts: ["optical.fact.code HTTP 504"],
    },
  );
});

test("the reason Scryer gave stands in for the refusal it explains", () => {
  const refused: OpticalReadCause = {
    ...cause,
    kind: "READ_UPLOAD_FAILED",
    uploadFault: "UPLOAD_REFUSED",
    uploadRefusal: "UPLOAD_STORE_FULL",
  };
  assert.deepEqual(opticalReadCauseText(refused, t)?.sentences, [
    "optical.cause.upload",
    "optical.upload.storeFull",
  ]);
  assert.deepEqual(
    opticalReadCauseText({ ...refused, uploadRefusal: "UNKNOWN" }, t)
      ?.sentences,
    ["optical.cause.upload", "optical.upload.refused"],
  );
});

test("a cause this client does not know leaves the worker's own words alone", () => {
  assert.equal(opticalReadCauseText(null, t), null);
  assert.equal(opticalReadCauseText({ ...cause, kind: "UNKNOWN" }, t), null);
  const later = { ...cause, kind: "READ_LATER" } as unknown as OpticalReadCause;
  assert.equal(opticalReadCauseText(later, t), null);
});

test("each way libdvdcss gives way has a sentence of its own", () => {
  const codes = [
    "READ_DVD_NOT_OPENED",
    "READ_DVD_KEY_NOT_FOUND",
    "READ_DVD_STILL_SCRAMBLED",
    "READ_DVD_KEY_WRONG",
    "READ_DVD_NOT_PLACED",
    "READ_DVD_SECTOR_NOT_READ",
    "READ_DVD_CHECKS_FAILED",
  ] as const;
  const keys = codes.map((code) => OPTICAL_READ_CAUSE_KEYS[code]);
  assert.equal(new Set(keys).size, codes.length);
  for (const key of keys) {
    assert.match(
      (en as Record<string, string>)[key ?? ""] ?? "",
      /The next reader was tried\.$/,
    );
  }
});
