import assert from "node:assert/strict";
import test from "node:test";
import type { TranscodeWorkerCheckIn } from "@/lib/graphql/transcoding";
import {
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

test("a worker still testing is starting up, with no problem of its own", () => {
  const worker = { checkIn: checkIn(["WORKER_PROBING"]) };
  assert.equal(workerIsProbing(worker), true);
  assert.deepEqual(workerReportedProblems(worker), []);
});

test("a problem reported while testing is still a problem", () => {
  const worker = {
    checkIn: checkIn(["WORKER_SCRATCH_BELOW_FLOOR", "WORKER_PROBING"]),
  };
  assert.equal(workerIsProbing(worker), true);
  assert.deepEqual(workerReportedProblems(worker), [
    "WORKER_SCRATCH_BELOW_FLOOR",
  ]);
});

test("a worker whose tests ended is judged by what it reports", () => {
  const worker = { checkIn: checkIn(["WORKER_FFMPEG_MISSING"]) };
  assert.equal(workerIsProbing(worker), false);
  assert.deepEqual(workerReportedProblems(worker), ["WORKER_FFMPEG_MISSING"]);
  assert.equal(workerIsProbing({ checkIn: null }), false);
});
