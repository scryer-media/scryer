import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

import {
  isOpticalTitleReason,
  opticalDiscPlaceKey,
  opticalTitlesWithheld,
} from "./optical-copy-mode.ts";
import en from "../i18n/locales/en.ts";
import { OPTICAL_REFUSAL_KEYS } from "./optical-error-message.ts";

test("an open import says where its disc goes, and why it is sent", () => {
  const row = {
    state: "OPEN",
    discPlace: "SCRYER",
    discUploadReason: null,
  } as const;
  assert.equal(opticalDiscPlaceKey(row), null);
  const keys = [
    opticalDiscPlaceKey({ ...row, discPlace: "WORKER" }),
    ...(
      [
        "OPTICAL_UPLOAD_PROFILE_ENCODES",
        "OPTICAL_UPLOAD_DISC_FORMAT",
        "OPTICAL_UPLOAD_TITLES_NOT_CHOSEN",
        "OPTICAL_UPLOAD_WORKER_TOO_OLD",
        "OPTICAL_UPLOAD_WORKER_CANNOT_COPY",
        "OPTICAL_UPLOAD_WORKER_GETS_NO_JOBS",
        "OPTICAL_UPLOAD_WORKER_LACKS_ROOM",
        "OPTICAL_UPLOAD_ALREADY_STARTED",
      ] as const
    ).map((discUploadReason) =>
      opticalDiscPlaceKey({ ...row, discUploadReason }),
    ),
  ];
  assert.equal(new Set(keys).size, 9);
  for (const key of keys) assert.ok(key !== null && key in en, String(key));
  assert.equal(
    opticalDiscPlaceKey({ ...row, state: "COMPLETED", discPlace: "WORKER" }),
    null,
  );
});

test("the titles Scryer leaves out are told apart, each reason translated", () => {
  const withheld = (
    [
      "OPTICAL_TITLE_NAVIGATION_UNSUPPORTED",
      "OPTICAL_TITLE_UNSUPPORTED",
      "OPTICAL_TITLE_STILL",
      "OPTICAL_TITLE_REPEATS_CLIP",
    ] as const
  ).map((reason, index) => ({
    discTitleId: String(index + 1),
    reason,
    navigation: [],
    unsupportedCauses: [],
    durationSeconds: 3376,
  }));
  const reader = {
    discTitleId: "9",
    reason: "OPTICAL_TITLE_PART_OF_CLIP",
    navigation: [],
    unsupportedCauses: [],
    durationSeconds: null,
  } as const;
  assert.deepEqual(opticalTitlesWithheld([...withheld, reader]), withheld);
  for (const { reason } of withheld) {
    assert.ok(Object.hasOwn(OPTICAL_REFUSAL_KEYS, reason), reason);
    assert.equal(isOpticalTitleReason(reason), false);
  }
});

test("every reason a title's own read names is known and translated", () => {
  const source = readFileSync(
    new URL("../../../../crates/scryer-domain/src/optical.rs", import.meta.url),
    "utf8",
  );
  const block = /optical_codes!\(OpticalTitleReason \{([\s\S]*?)\}\);/.exec(
    source,
  );
  const reasons = [...(block?.[1] ?? "").matchAll(/"(OPTICAL_\w+)"/g)].map(
    (match) => match[1],
  );
  assert.ok(reasons.length > 0);
  for (const reason of reasons) {
    assert.ok(isOpticalTitleReason(reason), reason);
    assert.ok(Object.hasOwn(OPTICAL_REFUSAL_KEYS, reason), reason);
  }
  assert.equal(isOpticalTitleReason("OPTICAL_DISC_UNREADABLE"), false);
});
