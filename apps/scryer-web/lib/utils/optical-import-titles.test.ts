import assert from "node:assert/strict";
import test from "node:test";

import {
  opticalCanConfirm,
  opticalTitleCountsLine,
  opticalTitleReadDoubt,
  opticalTitleReasonKey,
  opticalTitleRetryable,
  opticalTitlePercents,
  opticalTitleUnreadableFiles,
  opticalTitlesCopying,
  opticalTitlesPlaced,
} from "./optical-import-titles.ts";

test("an import's titles are counted by state, in one order", () => {
  const t = (key: string) => key.replace("optical.title.", "");
  assert.equal(opticalTitleCountsLine([], t), null);
  assert.equal(
    opticalTitleCountsLine(
      [
        { state: "FAILED", count: 1 },
        { state: "HELD", count: 0 },
        { state: "PLACED", count: 3 },
        { state: "RUNNING", count: 2 },
      ],
      t,
    ),
    "running: 2 · placed: 3 · failed: 1",
  );
});

test("progress is read only while a title copies", () => {
  assert.equal(opticalTitlesCopying([]), false);
  assert.equal(
    opticalTitlesCopying([{ state: "PLACED" }, { state: "PENDING" }]),
    false,
  );
  assert.equal(
    opticalTitlesCopying([{ state: "PLACED" }, { state: "RUNNING" }]),
    true,
  );
});

test("a copy's progress is a percentage once it reports a total", () => {
  const progress = (
    discTitleId: string,
    done: number | string | null,
    total: number | string | null,
  ) => ({
    discTitleId,
    progress: { done, total, unit: "SECONDS", estimatedFinishAt: null },
  });
  assert.deepEqual(
    [
      ...opticalTitlePercents([
        progress("00800", "1800", "3600"),
        progress("00801", 10, null),
        progress("00802", 5, 0),
        progress("00803", 9000, 3600),
      ]),
    ],
    [
      ["00800", 50],
      ["00803", 100],
    ],
  );
});

test("a held, failed or cancelled title can be tried again, no other", () => {
  assert.deepEqual(
    (
      ["PENDING", "RUNNING", "PLACED", "HELD", "FAILED", "CANCELLED"] as const
    ).filter(opticalTitleRetryable),
    ["HELD", "FAILED", "CANCELLED"],
  );
});

test("placed titles are counted against every chosen one", () => {
  assert.deepEqual(
    opticalTitlesPlaced([
      { state: "PLACED" },
      { state: "RUNNING" },
      { state: "PLACED" },
    ]),
    { placed: 2, total: 3 },
  );
});

test("a selection is confirmed until a chosen title runs or was placed", () => {
  const row = { state: "OPEN", titleId: "title-1" } as const;
  assert.equal(opticalCanConfirm(row, 1, []), true);
  assert.equal(opticalCanConfirm(row, 0, []), false);
  assert.equal(opticalCanConfirm({ ...row, titleId: null }, 1, []), false);
  assert.equal(opticalCanConfirm({ ...row, state: "CANCELLED" }, 1, []), false);
  assert.equal(opticalCanConfirm(row, 1, [{ state: "FAILED" }]), true);
  assert.equal(opticalCanConfirm(row, 1, [{ state: "RUNNING" }]), false);
  assert.equal(opticalCanConfirm(row, 1, [{ state: "PLACED" }]), false);
});

test("a title's reason is an optical one first, then an import hold's", () => {
  const holds = (code: string) =>
    code === "IMPORT_DISC_MULTI_ANGLE" ? "hold.multiAngle" : null;
  assert.equal(
    opticalTitleReasonKey("OPTICAL_NO_TRANSCODE_POLICY", holds),
    "optical.refusal.noTranscodePolicy",
  );
  assert.equal(
    opticalTitleReasonKey("IMPORT_DISC_MULTI_ANGLE", holds),
    "hold.multiAngle",
  );
  assert.equal(opticalTitleReasonKey("SOMETHING_ELSE", holds), null);
});

test("only a title held for files its read could not read whole can have its read accepted", () => {
  const files = ["BDMV/STREAM/00001.m2ts"];
  const title = (
    state: "HELD" | "FAILED",
    reasonCode: string | null,
    reasonFacts: Record<string, unknown> | null,
  ) => ({ state, reasonCode, reasonFacts });
  assert.deepEqual(
    opticalTitleUnreadableFiles(
      title("HELD", "OPTICAL_DISC_UNREADABLE", { files }),
    ),
    files,
  );
  assert.deepEqual(
    opticalTitleUnreadableFiles(
      title("HELD", "OPTICAL_READ_UNVOUCHED", { files }),
    ),
    files,
  );
  // Reported damage and what a reader cannot vouch for are told apart.
  assert.equal(
    opticalTitleReadDoubt(title("HELD", "OPTICAL_READ_UNVOUCHED", null)),
    "UNVOUCHED",
  );
  assert.equal(
    opticalTitleReadDoubt(title("HELD", "OPTICAL_DISC_UNREADABLE", null)),
    "DAMAGED",
  );
  const differing = title("HELD", "OPTICAL_READS_DISAGREE", { files });
  assert.equal(opticalTitleReadDoubt(differing), "DISAGREEING");
  assert.deepEqual(opticalTitleUnreadableFiles(differing), files);
  assert.equal(
    opticalTitleReadDoubt(title("FAILED", "OPTICAL_READ_UNVOUCHED", null)),
    null,
  );
  // The same code without its files is a disc whose navigation could not
  // be read: no read to accept.
  assert.equal(
    opticalTitleUnreadableFiles(title("HELD", "OPTICAL_DISC_UNREADABLE", null)),
    null,
  );
  assert.equal(
    opticalTitleUnreadableFiles(
      title("FAILED", "OPTICAL_DISC_UNREADABLE", { files }),
    ),
    null,
  );
  assert.equal(
    opticalTitleUnreadableFiles(
      title("HELD", "OPTICAL_NO_TRANSCODE_POLICY", { files }),
    ),
    null,
  );
  assert.equal(
    opticalTitleUnreadableFiles(
      title("HELD", "OPTICAL_DISC_UNREADABLE", { files: [] }),
    ),
    null,
  );
});
