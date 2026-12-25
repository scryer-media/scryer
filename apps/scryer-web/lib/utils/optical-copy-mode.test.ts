import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

import type { ManualDiscFolder } from "./manual-import-video-facts";
import {
  isOpticalTitleReason,
  opticalCopyModeShown,
  opticalDiscPlaceKey,
  opticalTitlesModeOffered,
  opticalTitlesOffered,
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
        "OPTICAL_UPLOAD_ALREADY_STARTED",
      ] as const
    ).map((discUploadReason) =>
      opticalDiscPlaceKey({ ...row, discUploadReason }),
    ),
  ];
  assert.equal(new Set(keys).size, 7);
  for (const key of keys) assert.ok(key !== null && key in en, String(key));
  assert.equal(
    opticalDiscPlaceKey({ ...row, state: "COMPLETED", discPlace: "WORKER" }),
    null,
  );
});

const both = {
  default: "SELECTED_TITLES",
  available: ["WHOLE_DISC", "SELECTED_TITLES"],
} as const;
const wholeOnly = {
  default: "WHOLE_DISC",
  available: ["WHOLE_DISC"],
} as const;
const choices = (from: typeof both | typeof wholeOnly) => ({
  default: from.default,
  available: [...from.available],
});

test("a read not started copies what is chosen, else what the settings say, where the disc allows it", () => {
  const row = { titleId: null, copyMode: "WHOLE_DISC" } as const;
  assert.equal(opticalCopyModeShown(row, null, null), "WHOLE_DISC");
  assert.equal(
    opticalCopyModeShown(row, null, choices(both)),
    "SELECTED_TITLES",
  );
  assert.equal(
    opticalCopyModeShown(row, "WHOLE_DISC", choices(both)),
    "WHOLE_DISC",
  );
  assert.equal(
    opticalCopyModeShown(row, "SELECTED_TITLES", choices(wholeOnly)),
    "WHOLE_DISC",
  );
  assert.equal(opticalTitlesModeOffered(null), false);
  assert.equal(opticalTitlesModeOffered(choices(wholeOnly)), false);
  assert.equal(opticalTitlesModeOffered(choices(both)), true);
});

test("a started read keeps the mode it was started with", () => {
  const row = { titleId: "title-1", copyMode: "SELECTED_TITLES" } as const;
  assert.equal(
    opticalCopyModeShown(row, "WHOLE_DISC", choices(wholeOnly)),
    "SELECTED_TITLES",
  );
});

test("a title MakeMKV cannot deliver alone is listed with why, not offered", () => {
  const title = (id: string) =>
    ({ id }) as unknown as ManualDiscFolder["titles"][number];
  const folder = {
    titles: [title("00001"), title("00001.1"), title("00002")],
    titleCount: 7,
    automaticTitleId: "00001.1",
  } as unknown as ManualDiscFolder;
  const { folder: offered, refused } = opticalTitlesOffered(folder, [
    {
      discTitleId: "00001.1",
      reason: "OPTICAL_TITLE_CLIP_NOT_OFFERED",
      navigation: [],
      durationSeconds: null,
    },
    // Not listed on this page: it takes nothing off the count.
    {
      discTitleId: "00009",
      reason: "OPTICAL_TITLE_NOT_LISTED",
      navigation: [],
      durationSeconds: null,
    },
  ]);
  assert.deepEqual(
    offered.titles.map((each) => each.id),
    ["00001", "00002"],
  );
  assert.equal(offered.titleCount, 6);
  assert.equal(offered.automaticTitleId, null);
  assert.deepEqual(
    refused.map((each) => [each.title.id, each.reason]),
    [["00001.1", "OPTICAL_TITLE_CLIP_NOT_OFFERED"]],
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
    durationSeconds: 3376,
  }));
  const reader = {
    discTitleId: "9",
    reason: "OPTICAL_TITLE_PART_OF_CLIP",
    navigation: [],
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
