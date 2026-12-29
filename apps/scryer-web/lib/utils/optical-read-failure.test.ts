import assert from "node:assert/strict";
import test from "node:test";

import {
  opticalCanReadAgain,
  opticalReadFailed,
  opticalReaderChoosable,
  opticalReaderOptions,
  opticalTitleNotDelivered,
} from "./optical-read-failure.ts";

const failed = {
  state: "OPEN",
  readPhase: "FAILED",
  titleId: "title-1",
  copyMode: "WHOLE_DISC",
  discType: "BLU_RAY",
  readerChoice: null,
  discRelease: "NEEDED",
  readersTried: [{ reader: "FREE_MKV", endCode: "OPTICAL_DRIVE_READ_ERROR" }],
} as const;

test("a failed read is read again for its title, only while the import is open", () => {
  assert.equal(opticalCanReadAgain(failed), true);
  assert.equal(opticalCanReadAgain({ ...failed, titleId: null }), false);
  assert.equal(opticalCanReadAgain({ ...failed, state: "CANCELLED" }), false);
  assert.equal(opticalCanReadAgain({ ...failed, readPhase: "READING" }), false);
});

test("the reader is chosen only while no read is queued or running", () => {
  assert.equal(opticalReaderChoosable(failed), true);
  assert.equal(opticalReaderChoosable({ ...failed, readPhase: "NONE" }), true);
  assert.equal(
    opticalReaderChoosable({ ...failed, readPhase: "QUEUED" }),
    false,
  );
  assert.equal(
    opticalReaderChoosable({ ...failed, readPhase: "READY" }),
    false,
  );
});

test("a finished read is read again only while a title waits for its unreadable files", () => {
  const ready = { ...failed, readPhase: "READY" } as const;
  const held = {
    state: "HELD",
    reasonCode: "OPTICAL_DISC_UNREADABLE",
    reasonFacts: { files: ["BDMV/STREAM/00001.m2ts"] },
  } as const;
  const other = { reasonCode: null, reasonFacts: null } as const;
  const both = (
    row: Parameters<typeof opticalReaderChoosable>[0],
    titles: Parameters<typeof opticalCanReadAgain>[1],
  ) => [opticalCanReadAgain(row, titles), opticalReaderChoosable(row, titles)];
  assert.deepEqual(both(ready, [held]), [true, true]);
  assert.deepEqual(both(ready, [held, { ...other, state: "PLACED" }]), [
    true,
    true,
  ]);
  // A title is being copied from the read.
  assert.deepEqual(both(ready, [held, { ...other, state: "RUNNING" }]), [
    false,
    false,
  ]);
  // Held for another reason, or nothing held.
  assert.deepEqual(both(ready, [{ ...held, reasonFacts: null }]), [
    false,
    false,
  ]);
  assert.deepEqual(both(ready, []), [false, false]);
  assert.deepEqual(both({ ...ready, discRelease: "REMOVABLE" }, [held]), [
    false,
    false,
  ]);
});

test("a read again that failed is told of while the earlier read can be used", () => {
  const held = {
    state: "HELD",
    reasonCode: "OPTICAL_DISC_UNREADABLE",
    reasonFacts: { files: ["BDMV/STREAM/00001.m2ts"] },
  } as const;
  const kept = {
    ...failed,
    readPhase: "READY",
    earlierReadKept: true,
  } as const;
  assert.equal(opticalReadFailed({ ...failed, earlierReadKept: false }), true);
  assert.equal(opticalReadFailed(kept, [held]), true);
  assert.equal(
    opticalReadFailed({ ...kept, earlierReadKept: false }, [held]),
    false,
  );
  // The earlier read was accepted, or the import has ended.
  assert.equal(opticalReadFailed(kept, [{ ...held, state: "PLACED" }]), false);
  assert.equal(
    opticalReadFailed({ ...kept, state: "COMPLETED" }, [held]),
    false,
  );
});

test("a title its own read did not deliver waits for another read by MakeMKV", () => {
  const ready = {
    ...failed,
    copyMode: "SELECTED_TITLES",
    readPhase: "READY",
  } as const;
  const missing = {
    state: "HELD",
    reasonCode: "OPTICAL_TITLE_READ_ERROR",
    reasonFacts: null,
  } as const;
  assert.equal(opticalTitleNotDelivered(missing), true);
  assert.equal(
    opticalTitleNotDelivered({ ...missing, state: "FAILED" }),
    false,
  );
  assert.equal(opticalCanReadAgain(ready, [missing]), true);
  // Only MakeMKV reads chosen titles, so there is no reader to choose.
  assert.equal(opticalReaderChoosable(ready, [missing]), false);
});

test("a title whose worker lost its copy waits for another read of the disc", () => {
  const ready = { ...failed, readPhase: "READY" } as const;
  for (const reasonCode of [
    "OPTICAL_WORKER_COPY_GONE",
    "OPTICAL_WORKER_COPY_DAMAGED",
  ]) {
    const lost = { state: "HELD", reasonCode, reasonFacts: null } as const;
    // Trying the title alone again would only miss the same copy.
    assert.equal(opticalTitleNotDelivered(lost), true, reasonCode);
    assert.equal(opticalCanReadAgain(ready, [lost]), true, reasonCode);
  }
});

test("libdvdcss is offered for a DVD only, the other readers for every disc", () => {
  const offered = (discType: "BLU_RAY" | "UHD" | "DVD" | null) => {
    const options = opticalReaderOptions({ ...failed, discType });
    assert.ok(options.every((option) => option.unavailable === null));
    return options.map((option) => option.reader);
  };
  assert.deepEqual(offered("DVD"), [null, "DVD_CSS", "FREE_MKV", "MAKE_MKV"]);
  for (const other of ["BLU_RAY", "UHD", null] as const) {
    assert.deepEqual(offered(other), [null, "FREE_MKV", "MAKE_MKV"]);
  }
});

test("a chosen libdvdcss stays in the list", () => {
  const options = opticalReaderOptions({
    ...failed,
    discType: null,
    readerChoice: "DVD_CSS",
  });
  assert.ok(options.some((option) => option.reader === "DVD_CSS"));
});

test("MakeMKV found unregistered stays unavailable", () => {
  const row = {
    ...failed,
    readersTried: [
      { reader: "MAKE_MKV", endCode: "OPTICAL_READER_REGISTRATION_REQUIRED" },
    ],
  } as const;
  assert.equal(
    opticalReaderOptions(row).find((option) => option.reader === "MAKE_MKV")
      ?.unavailable,
    "OPTICAL_READER_REGISTRATION_REQUIRED",
  );
});
