import assert from "node:assert/strict";
import test from "node:test";
import en from "../i18n/locales/en.ts";
import {
  opticalAnswersOf,
  opticalAnswersToSend,
  opticalRefusalIsAsked,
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
    assert.deepEqual(opticalAnswersToSend(unanswered(offered), null), shown);
    // A tick changed here wins over the one offered.
    const changed = { acceptUnvouched: !offered, existingFiles: null };
    assert.deepEqual(
      opticalAnswersToSend(unanswered(offered), changed),
      changed,
    );
  }
  // A cleared tick that was saved is shown cleared, and stands unsent.
  assert.equal(opticalAnswersOf(unanswered(null)).acceptUnvouched, false);
  assert.equal(opticalAnswersToSend(unanswered(null), null), null);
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
