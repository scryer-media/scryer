import assert from "node:assert/strict";
import test from "node:test";

import type { OpticalImport, OpticalReadPhase } from "../graphql/optical.ts";
import en from "../i18n/locales/en.ts";
import { opticalReadAttemptLines } from "./optical-read-attempts.ts";

const dictionary = en as Record<string, string>;
const t = (
  key: string,
  values?: Record<string, string | number | boolean | null | undefined>,
) => {
  let text = dictionary[key] ?? key;
  for (const [name, value] of Object.entries(values ?? {})) {
    text = text.replace(`{{${name}}}`, String(value));
  }
  return text;
};
const time = (at: string) => `<${at}>`;

type Row = Parameters<typeof opticalReadAttemptLines>[0];
type Attempts = NonNullable<OpticalImport["readAttempts"]>;

function row(
  readPhase: OpticalReadPhase,
  attempts: Partial<Attempts> | null,
  attentionCode: string | null = null,
): Row {
  return {
    state: "OPEN",
    readPhase,
    attentionCode,
    readAttempts: attempts && {
      attempt: 1,
      mostAttempts: 3,
      finishedFiles: 0,
      totalFiles: 0,
      lastFailure: null,
      retryAt: null,
      ...attempts,
    },
  };
}

test("a read on its first attempt says nothing of attempts", () => {
  assert.deepEqual(opticalReadAttemptLines(row("READING", {}), t, time), []);
  assert.deepEqual(opticalReadAttemptLines(row("NONE", null), t, time), []);
});

test("a read tried again says which attempt it is and what was kept", () => {
  const again = row("READING", {
    attempt: 2,
    finishedFiles: 7,
    totalFiles: 9,
    lastFailure: "OPTICAL_READER_STALLED",
  });
  assert.deepEqual(opticalReadAttemptLines(again, t, time), [
    "Attempt 2 of 3",
    "Files finished and kept: 7 of 9",
    `Last failure: ${dictionary["optical.refusal.readerStalled"]}`,
  ]);
});

test("a read waiting for its next attempt says when it starts", () => {
  const waiting = row(
    "QUEUED",
    { lastFailure: "OPTICAL_DRIVE_READ_ERROR", retryAt: "soon" },
    "OPTICAL_DRIVE_READ_ERROR",
  );
  // The import's attention text already names the failure.
  assert.deepEqual(opticalReadAttemptLines(waiting, t, time), [
    "Attempt 1 of 3",
    "Next attempt: <soon>",
  ]);
});

test("a paused read says what the operator can do", () => {
  const paused = row(
    "PAUSED",
    { attempt: 3, lastFailure: "OPTICAL_READER_FAILED" },
    "OPTICAL_READER_FAILED",
  );
  assert.deepEqual(opticalReadAttemptLines(paused, t, time), [
    "Attempt 3 of 3",
    dictionary["optical.attempt.paused"],
  ]);
});

test("a read that is done or closed says nothing of attempts", () => {
  const attempts = {
    attempt: 3,
    lastFailure: "OPTICAL_READER_FAILED",
  } as const;
  assert.deepEqual(
    opticalReadAttemptLines(row("READY", attempts), t, time),
    [],
  );
  assert.deepEqual(
    opticalReadAttemptLines(
      { ...row("PAUSED", attempts), state: "CANCELLED" },
      t,
      time,
    ),
    [],
  );
});
