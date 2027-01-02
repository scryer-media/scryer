import assert from "node:assert/strict";
import test from "node:test";

import type { OpticalTitleStage } from "../graphql/optical.ts";
import { formatByteCount } from "./byte-size.ts";
import {
  opticalCanConfirm,
  opticalTitleBadAt,
  opticalTitleBar,
  opticalTitleStagesLine,
  opticalTitleReadDoubt,
  opticalTitleReasonKey,
  opticalTitleRetryable,
  opticalTitleUnreadableFiles,
  opticalTitlesPlaced,
} from "./optical-import-titles.ts";

test("an import's titles are counted by stage, on one line", () => {
  const t = (key: string) => key.split(".").at(-1) ?? key;
  assert.equal(opticalTitleStagesLine([], t), null);
  assert.equal(
    opticalTitleStagesLine(
      [
        { stage: "WAITING_FOR_DISC", count: 4 },
        { stage: "ENCODING", count: 1 },
        { stage: "PLACED", count: 3 },
      ],
      t,
    ),
    "heldForDisc: 4 · encoding: 1 · placed: 3",
  );
});

test("a title's bar shows only while something is done with it", () => {
  const bar = (
    stage: OpticalTitleStage,
    done: number | string | null = null,
    total: number | string | null = null,
  ) => opticalTitleBar({ stage, copy: { done, total } });
  for (const stage of [
    "WAITING_FOR_DISC",
    "QUEUED",
    "PAUSED",
    "PLACED",
    "HELD",
    "FAILED",
    "CANCELLED",
  ] as const) {
    assert.equal(bar(stage, 1, 2), null, stage);
  }
  assert.deepEqual(bar("ENCODING", "1800", "3600"), { percent: 50 });
  assert.deepEqual(bar("COPYING", 9000, 3600), { percent: 100 });
  assert.deepEqual(bar("ENCODING", 10, null), { percent: null });
  assert.deepEqual(bar("JOINING", 5, 0), { percent: null });
  assert.deepEqual(bar("JOINING", "3", "4"), { percent: 75 });
  assert.deepEqual(opticalTitleBar({ stage: "PLACING", copy: null }), {
    percent: null,
  });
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
    opticalTitleReasonKey("OPTICAL_PROFILE_NOT_FOUND", holds),
    "optical.refusal.profileNotFound",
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
      title("HELD", "OPTICAL_PROFILE_NOT_FOUND", { files }),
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

test("a title found scrambled or cut short names its files, and its read can be accepted", () => {
  const files = ["VIDEO_TS/VTS_01_2.VOB"];
  for (const [reasonCode, doubt] of [
    ["OPTICAL_READ_NOT_DESCRAMBLED", "NOT_DESCRAMBLED"],
    ["OPTICAL_READ_INCOMPLETE_TITLE", "INCOMPLETE"],
  ] as const) {
    const title = {
      state: "HELD",
      reasonCode,
      reasonFacts: { files },
    } as const;
    assert.equal(opticalTitleReadDoubt(title), doubt);
    assert.deepEqual(opticalTitleUnreadableFiles(title), files);
  }
});

test("how much of a title is bad is said with where the first of it is", () => {
  const evidence = {
    verdict: "DAMAGED",
    badSectors: "3",
    firstFault: { firstFile: "VIDEO_TS/VTS_01_2.VOB", firstSector: "77" },
  } as const;
  assert.deepEqual(opticalTitleBadAt({ evidence }), {
    size: formatByteCount(6144),
    file: "VIDEO_TS/VTS_01_2.VOB",
    sector: "77",
  });
  assert.equal(opticalTitleBadAt({ evidence: null }), null);
  assert.equal(
    opticalTitleBadAt({ evidence: { ...evidence, badSectors: 0 } }),
    null,
  );
  assert.equal(
    opticalTitleBadAt({ evidence: { ...evidence, firstFault: null } }),
    null,
  );
});
