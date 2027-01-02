import assert from "node:assert/strict";
import test from "node:test";
import type { TranscodeWorkerCheckIn } from "@/lib/graphql/transcoding";
import {
  workerCapabilitiesStanding,
  workerIsPaused,
  workerIsProbing,
  workerReportedProblems,
} from "./transcode-worker-state.ts";

const checkIn = (healthProblems: string[]): TranscodeWorkerCheckIn => ({
  runtime: "NATIVE",
  osName: null,
  osVersion: null,
  architecture: null,
  cpuModel: null,
  cpuThreads: null,
  memoryTotalBytes: null,
  scratchTotalBytes: null,
  scratchFreeBytes: null,
  ffmpegFound: false,
  encodersOffered: [],
  hardwareEncodersPassed: [],
  healthProblems,
});

test("a worker paused on its machine is paused, with no problem of its own", () => {
  const worker = {
    checkIn: checkIn(["WORKER_PAUSED", "WORKER_CLOCK_SKEW"]),
    problems: [],
  };
  assert.equal(workerIsPaused(worker), true);
  assert.equal(workerIsProbing(worker), false);
  assert.deepEqual(workerReportedProblems(worker), ["WORKER_CLOCK_SKEW"]);
  assert.equal(workerIsPaused({ checkIn: checkIn([]) }), false);
  assert.equal(workerIsPaused({ checkIn: null }), false);
});

test("a worker still testing is starting up, with no problem of its own", () => {
  const worker = { checkIn: checkIn(["WORKER_PROBING"]), problems: [] };
  assert.equal(workerIsProbing(worker), true);
  assert.deepEqual(workerReportedProblems(worker), []);
});

test("a worker still testing has not reported its capabilities", () => {
  const probing = checkIn(["WORKER_PROBING"]);
  assert.equal(
    workerCapabilitiesStanding({ connected: true, checkIn: probing }),
    "CHECKING",
  );
  assert.equal(
    workerCapabilitiesStanding({ connected: false, checkIn: probing }),
    "NOT_REPORTED",
  );
  for (const connected of [true, false]) {
    assert.equal(
      workerCapabilitiesStanding({ connected, checkIn: checkIn([]) }),
      "REPORTED",
    );
  }
});

test("a problem reported while testing is still a problem", () => {
  const worker = {
    checkIn: checkIn(["WORKER_SCRATCH_BELOW_FLOOR", "WORKER_PROBING"]),
    problems: [],
  };
  assert.equal(workerIsProbing(worker), true);
  assert.deepEqual(workerReportedProblems(worker), [
    "WORKER_SCRATCH_BELOW_FLOOR",
  ]);
});

test("a worker whose tests ended is judged by what it reports", () => {
  const worker = { checkIn: checkIn(["WORKER_FFMPEG_MISSING"]), problems: [] };
  assert.equal(workerIsProbing(worker), false);
  assert.deepEqual(workerReportedProblems(worker), ["WORKER_FFMPEG_MISSING"]);
  assert.equal(workerIsProbing({ checkIn: null }), false);
});

test("a problem Scryer judged itself is not listed a second time", () => {
  const worker = {
    checkIn: checkIn(["WORKER_FFMPEG_TOO_OLD", "WORKER_CLOCK_SKEW"]),
    problems: [
      {
        code: "WORKER_FFMPEG_TOO_OLD",
        ffmpegRelease: "6.0",
        minimumFfmpegRelease: "7.0",
      },
    ],
  };
  assert.deepEqual(workerReportedProblems(worker), ["WORKER_CLOCK_SKEW"]);
});
