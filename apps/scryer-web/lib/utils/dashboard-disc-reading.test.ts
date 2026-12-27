import assert from "node:assert/strict";
import test from "node:test";

import {
  discAsk,
  discImportsByNeed,
  drivesWaitingForInspection,
  type DashboardDiscImport,
} from "./dashboard-disc-reading.ts";
import type { OpticalDrive } from "../graphql/optical.ts";

const row = (over: Partial<DashboardDiscImport> = {}): DashboardDiscImport => ({
  id: "import-1",
  driveId: "drive-1",
  discLabel: "SAMPLE_DISC",
  state: "OPEN",
  readPhase: "READING",
  selectionPhase: "CONFIRMED",
  attentionCode: null,
  totalBytes: 0,
  receivedBytes: 0,
  readerReadBytes: null,
  readerTotalBytes: null,
  readerPhase: null,
  discPlace: "SCRYER",
  titleId: "title-1",
  titleName: "Sample",
  progress: { state: "RUNNING", stageCounts: [] },
  readAttempts: null,
  startWaiting: false,
  ...over,
});
const needsYou = { state: "NEEDS_YOU", stageCounts: [] } as const;
const asks = (over: Partial<DashboardDiscImport>) =>
  discAsk(row({ progress: { ...needsYou, stageCounts: [] }, ...over }));

const drive = (over: Partial<OpticalDrive> = {}): OpticalDrive => ({
  id: "drive-1",
  workerId: "worker-1",
  workerName: "worker",
  formats: ["DVD"],
  state: "READY",
  label: "SAMPLE_DISC",
  discKind: "DVD_VIDEO",
  finishedImportId: null,
  ...over,
});

test("an import that goes on by itself asks for nothing", () => {
  assert.equal(discAsk(row()), null);
  assert.equal(discAsk(row({ readPhase: "HELD_FOR_DISC" })), null);
});

test("each wait asks for what ends it", () => {
  assert.equal(asks({ readPhase: "NONE", titleId: null }), "START");
  assert.equal(asks({ readPhase: "HELD_FOR_DISC" }), "INSERT_DISC");
  assert.equal(asks({ readPhase: "NAVIGATION_FAILED" }), "RETRY");
  assert.equal(asks({ readPhase: "FAILED" }), "RETRY");
  assert.equal(asks({ readPhase: "PAUSED" }), "RETRY");
  assert.equal(asks({ readPhase: "READY" }), "REVIEW");
  assert.equal(
    asks({ readPhase: "READING", selectionPhase: "AWAITING" }),
    "REVIEW",
  );
});

test("imports that need the operator come first, in the order listed", () => {
  const rows = [
    row({ id: "a" }),
    row({ id: "b", progress: { ...needsYou, stageCounts: [] } }),
    row({ id: "c" }),
    row({ id: "d", progress: { ...needsYou, stageCounts: [] } }),
  ];
  assert.deepEqual(
    discImportsByNeed(rows).map(({ id }) => id),
    ["b", "d", "a", "c"],
  );
});

test("only a ready disc no import has waits to be inspected", () => {
  const waits = (drives: OpticalDrive[], imports: DashboardDiscImport[]) =>
    drivesWaitingForInspection(drives, imports).map(({ id }) => id);
  assert.deepEqual(waits([drive()], []), ["drive-1"]);
  assert.deepEqual(waits([drive({ state: "EMPTY" })], []), []);
  assert.deepEqual(waits([drive()], [row({ driveId: "drive-2" })]), [
    "drive-1",
  ]);
  // Inspected, or read and still in the drive.
  assert.deepEqual(waits([drive()], [row({ readPhase: "NONE" })]), []);
  assert.deepEqual(waits([drive()], [row({ readPhase: "READY" })]), []);
  // Imported already, or nothing to import.
  assert.deepEqual(waits([drive({ finishedImportId: "import-1" })], []), []);
  assert.deepEqual(waits([drive({ discKind: "AUDIO_CD" })], []), []);
  // Another disc went in after that one was read.
  assert.deepEqual(
    waits(
      [drive({ label: "OTHER_DISC" })],
      [row({ readPhase: "READY" }), row({ id: "b", readPhase: "READY" })],
    ),
    ["drive-1"],
  );
  // The drive is held, whatever its disc is called.
  assert.deepEqual(waits([drive({ label: "OTHER_DISC" })], [row()]), []);
});
