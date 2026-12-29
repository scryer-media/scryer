import assert from "node:assert/strict";
import test from "node:test";

import type { OpticalReadCause } from "../graphql/optical.ts";
import en from "../i18n/locales/en.ts";
import { opticalReadCauseText } from "./optical-read-cause.ts";
import {
  opticalReadEndedBadly,
  opticalReadOutcome,
} from "./optical-read-outcome.ts";

const t = (key: string, values: Record<string, unknown> = {}) =>
  Object.entries(values).reduce(
    (text, [name, value]) => text.replace(`{{${name}}}`, String(value)),
    (en as Record<string, string>)[key] ?? key,
  );

const damaged: OpticalReadCause = {
  kind: "READ_DAMAGED",
  file: null,
  count: 31,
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

type Row = Parameters<typeof opticalReadOutcome>[0];

const row: Row = {
  attentionCode: "OPTICAL_DISC_UNREADABLE",
  readersTried: [
    {
      reader: "FREE_MKV",
      endCode: "OPTICAL_READER_KEYS_MISSING",
      cause: null,
      readBytes: null,
      totalBytes: null,
    },
    {
      reader: "MAKE_MKV",
      endCode: "OPTICAL_DISC_UNREADABLE",
      cause: damaged,
      readBytes: null,
      totalBytes: null,
    },
  ],
  readCause: null,
  readDetail: "synthetic reader ended PASS_READER_KEYS_MISSING",
  readerReadBytes: "8275819768",
  readerTotalBytes: "8275587072",
  earlierReadKept: false,
};

test("each reader's end is said in words, with sizes and no code", () => {
  const outcome = opticalReadOutcome(row, t);
  assert.deepEqual(
    outcome.readers.map(({ reader, text }) => [reader, text]),
    [
      ["FREE_MKV", en["optical.refusal.readerKeysMissing"]],
      ["MAKE_MKV", en["optical.read.triedSame"]],
    ],
  );
  assert.deepEqual(opticalReadCauseText(outcome.readers[1].cause, t), {
    sentences: [en["optical.cause.damaged"]],
    facts: ["Files affected: 31"],
  });
  assert.equal(outcome.read, "Read from the disc: 7.7 GiB of 7.7 GiB");
  assert.equal(outcome.said, null);
  const shown = [outcome.read, ...outcome.readers.map(({ text }) => text)];
  assert.ok(!shown.some((text) => /PASS_|OPTICAL_/.test(text ?? "")));
});

test("one reader's cause stands for the read, which has no list", () => {
  const outcome = opticalReadOutcome(
    { ...row, readersTried: [row.readersTried[1]] },
    t,
  );
  assert.deepEqual(outcome.readers, []);
  assert.equal(outcome.cause, damaged);
});

test("the worker's own words show only for an end this client cannot name", () => {
  const said = (change: Partial<Row>) =>
    opticalReadOutcome({ ...row, ...change }, t).said;
  const [first, second] = row.readersTried;
  assert.equal(said({ attentionCode: "OPTICAL_NEW" }), row.readDetail);
  assert.equal(
    said({ readersTried: [{ ...first, endCode: "OPTICAL_NEW" }, second] }),
    row.readDetail,
  );
  assert.equal(
    said({ readCause: { ...damaged, kind: "UNKNOWN" } }),
    row.readDetail,
  );
  assert.equal(said({ attentionCode: null, readersTried: [] }), row.readDetail);
  assert.equal(said({ attentionCode: null }), null);
  assert.equal(said({ attentionCode: "OPTICAL_NEW", readDetail: null }), null);
});

test("how much was read is left out when unknown or of an earlier read", () => {
  const read = (change: Partial<Row>) =>
    opticalReadOutcome({ ...row, ...change }, t).read;
  assert.equal(read({ readerReadBytes: null }), null);
  assert.equal(read({ readerTotalBytes: "0" }), null);
  assert.equal(read({ earlierReadKept: true }), null);
  assert.equal(
    read({ readerReadBytes: "0" }),
    "Read from the disc: 0 B of 7.7 GiB",
  );
});

test("only a read that did not end well has an end to tell", () => {
  assert.ok(opticalReadEndedBadly({ readPhase: "FAILED", readDetail: null }));
  assert.ok(opticalReadEndedBadly({ readPhase: "READY", readDetail: "x" }));
  assert.ok(!opticalReadEndedBadly({ readPhase: "READY", readDetail: null }));
});

test("libdvdcss giving way says why and that the next reader was tried", () => {
  const gaveWay: OpticalReadCause = {
    ...damaged,
    kind: "READ_DVD_KEY_NOT_FOUND",
    count: null,
  };
  const outcome = opticalReadOutcome(
    {
      ...row,
      readersTried: [
        {
          ...row.readersTried[0],
          reader: "DVD_CSS",
          endCode: "OPTICAL_READER_CANNOT_OPEN",
          cause: gaveWay,
        },
        row.readersTried[1],
      ],
    },
    t,
  );
  assert.equal(outcome.readers[0].reader, "DVD_CSS");
  assert.deepEqual(opticalReadCauseText(outcome.readers[0].cause, t), {
    sentences: [
      "libdvdcss could not find the key for this disc's video. The next reader was tried.",
    ],
    facts: [],
  });
});
