import assert from "node:assert/strict";
import test from "node:test";
import { formatByteCount } from "./byte-size.ts";
import en from "../i18n/locales/en.ts";
import {
  opticalAnswersOf,
  opticalAnswersToSend,
  opticalRefusalIsAsked,
  opticalStartPlan,
  opticalStartRefusalMessage,
  opticalStartWarningMessage,
} from "./optical-start.ts";

const dictionary = en as Record<string, string>;
const t = (key: string, values?: Record<string, unknown>) => {
  let text = dictionary[key];
  assert.ok(text, key);
  for (const [name, value] of Object.entries(values ?? {})) {
    text = text.replace(`{{${name}}}`, String(value));
  }
  return text;
};

test("answers are sent as the import has them, and as none before it is read", () => {
  assert.deepEqual(opticalAnswersOf(null), {
    acceptUnvouched: false,
    existingFiles: null,
  });
  assert.deepEqual(
    opticalAnswersOf({
      answers: {
        acceptUnvouched: true,
        acceptUnvouchedDefault: null,
        acceptedBy: "operator",
        acceptedAt: "2026-01-01T00:00:00Z",
        existingFiles: "KEEP",
      },
    }),
    { acceptUnvouched: true, existingFiles: "KEEP" },
  );
});

test("an unvouched read nobody answered for is shown and sent as offered", () => {
  const unanswered = (acceptUnvouchedDefault: boolean | null) => ({
    answers: {
      acceptUnvouched: false,
      acceptUnvouchedDefault,
      acceptedBy: null,
      acceptedAt: null,
      existingFiles: null,
    },
  });
  for (const offered of [true, false]) {
    const shown = { acceptUnvouched: offered, existingFiles: null };
    assert.deepEqual(opticalAnswersOf(unanswered(offered)), shown);
    assert.deepEqual(
      opticalAnswersToSend(unanswered(offered), null, "WHOLE_DISC"),
      shown,
    );
    // A tick changed here wins over the one offered.
    const changed = { acceptUnvouched: !offered, existingFiles: null };
    assert.deepEqual(
      opticalAnswersToSend(unanswered(offered), changed, null),
      changed,
    );
  }
  // A cleared tick that was saved is shown cleared, and stands unsent.
  assert.equal(opticalAnswersOf(unanswered(null)).acceptUnvouched, false);
  assert.equal(
    opticalAnswersToSend(unanswered(null), null, "WHOLE_DISC"),
    null,
  );
  // Where it is not asked, what was offered is not sent as an answer.
  assert.equal(
    opticalAnswersToSend(unanswered(true), null, "SELECTED_TITLES"),
    null,
  );
  assert.deepEqual(
    opticalAnswersToSend(
      unanswered(true),
      { acceptUnvouched: true, existingFiles: "REPLACE" },
      "SELECTED_TITLES",
    ),
    { acceptUnvouched: false, existingFiles: "REPLACE" },
  );
});

test("a profile no worker can encode with is named with its format", () => {
  const refusalCode = "OPTICAL_PROFILE_NOT_ENCODABLE";
  const named = opticalStartRefusalMessage(
    {
      refusalCode,
      refusalFacts: { transcodeProfile: "Archive", videoFormat: "av1" },
    },
    t,
  );
  assert.ok(named?.includes("Archive"));
  assert.ok(named?.includes("AV1"));
  // Without its facts the reason still says what to change.
  assert.equal(
    opticalStartRefusalMessage({ refusalCode, refusalFacts: null }, t),
    dictionary["optical.refusal.profileNotEncodable"],
  );
});

test("a start that would go through has no refusal, and an unknown one is said", () => {
  assert.equal(
    opticalStartRefusalMessage({ refusalCode: null, refusalFacts: null }, t),
    null,
  );
  assert.equal(
    opticalStartRefusalMessage(
      { refusalCode: "SOMETHING_NEWER", refusalFacts: null },
      t,
    ),
    dictionary["optical.status.attentionUnknown"],
  );
});

test("only what the form asks about is left to its questions", () => {
  assert.equal(
    opticalRefusalIsAsked("OPTICAL_EXISTING_FILES_UNANSWERED"),
    true,
  );
  assert.equal(opticalRefusalIsAsked("OPTICAL_DOLBY_VISION_LOST"), true);
  assert.equal(opticalRefusalIsAsked("OPTICAL_SCRATCH_INSUFFICIENT"), false);
});

test("a warning says when encodes wait, and until when", () => {
  const at = () => "Monday 22:00";
  assert.equal(
    opticalStartWarningMessage(
      { kind: "TRANSCODING_PAUSED", opensAt: null },
      t,
      at,
    ),
    dictionary["optical.start.paused"],
  );
  assert.ok(
    opticalStartWarningMessage(
      { kind: "OUTSIDE_SCHEDULE", opensAt: "2026-01-01T00:00:00Z" },
      t,
      at,
    ).includes("Monday 22:00"),
  );
  assert.equal(
    opticalStartWarningMessage(
      { kind: "OUTSIDE_SCHEDULE", opensAt: null },
      t,
      at,
    ),
    dictionary["optical.start.scheduleNever"],
  );
});

test("the plan says what is read, how much of it, and what becomes of it", () => {
  assert.equal(
    opticalStartPlan(
      {
        copyMode: "SELECTED_TITLES",
        readBytes: "4294967296",
        chosenTitlesBytes: "4294967296",
        plannedWork: "REMUX",
        transcodeProfileName: null,
      },
      1,
      t,
    ),
    `Reads only the chosen titles (1) · about ${formatByteCount(4_294_967_296)} · kept as a remux`,
  );
  // The size of a remux is said where more than its titles is read.
  const whole = {
    copyMode: "WHOLE_DISC",
    readBytes: 42_949_672_960,
    chosenTitlesBytes: 4_294_967_296,
    transcodeProfileName: null,
  } as const;
  const size = formatByteCount(whole.chosenTitlesBytes);
  assert.ok(
    opticalStartPlan({ ...whole, plannedWork: "REMUX" }, 1, t)?.endsWith(
      `kept as a remux of about ${size}`,
    ),
  );
  // Never that of a transcode, which nobody knows.
  assert.ok(
    !opticalStartPlan({ ...whole, plannedWork: "TRANSCODE" }, 1, t)?.includes(
      size,
    ),
  );
  // The profile the titles go through is named where it is known.
  assert.ok(
    opticalStartPlan(
      {
        ...whole,
        plannedWork: "TRANSCODE",
        transcodeProfileName: "Sample profile",
      },
      1,
      t,
    )?.endsWith("transcoded with Sample profile"),
  );
  // A size or a profile nobody knows is left out.
  assert.equal(
    opticalStartPlan(
      {
        copyMode: "WHOLE_DISC",
        readBytes: null,
        chosenTitlesBytes: null,
        plannedWork: "TRANSCODE",
        transcodeProfileName: null,
      },
      6,
      t,
    ),
    "Reads the whole disc · transcoded",
  );
  assert.equal(
    opticalStartPlan(
      {
        copyMode: "WHOLE_DISC",
        readBytes: null,
        chosenTitlesBytes: null,
        plannedWork: null,
        transcodeProfileName: null,
      },
      6,
      t,
    ),
    "Reads the whole disc",
  );
  assert.equal(
    opticalStartPlan(
      {
        copyMode: null,
        readBytes: "1",
        chosenTitlesBytes: "1",
        plannedWork: "REMUX",
        transcodeProfileName: null,
      },
      1,
      t,
    ),
    null,
  );
});
