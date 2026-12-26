import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

import { buildSchema, isEnumType } from "graphql";

import {
  createTranscodeRunFollower,
  dashboardTranscodeCounts,
  TRANSCODE_WAITING_FOR_KEYS,
  transcodePercent,
  withTranscodeProgress,
  type DashboardTranscodeJobs,
  type TranscodeRunEvent,
} from "./dashboard-transcoding.ts";
import en from "../i18n/locales/en.ts";

const summary = (
  jobs: Partial<DashboardTranscodeJobs["jobs"]> = {},
  failedCount: number | string = 0,
): DashboardTranscodeJobs => ({
  jobs: { running: 0, queued: 0, paused: 0, waiting: [], ...jobs },
  runningJobs: [
    {
      id: "job-1",
      jobRunId: "run-1",
      stage: "ENCODING",
      progress: null,
      subject: null,
    },
  ].slice(
    0,
    Number(jobs.running ?? 0),
  ) as DashboardTranscodeJobs["runningJobs"],
  failedCount,
});

const event = (over: Partial<TranscodeRunEvent> = {}): TranscodeRunEvent => ({
  id: "run-1",
  jobKey: "TRANSCODE",
  status: "RUNNING",
  completedAt: null,
  progress: { done: 1, total: 4, phase: "TRANSCODE_ENCODING" },
  ...over,
});

test("counts are read from Longs, sent as numbers or strings", () => {
  assert.deepEqual(
    dashboardTranscodeCounts(
      summary({ running: "4", queued: "12", paused: 1 }, "2"),
    ),
    { running: 4, queued: 12, paused: 1, failed: 2, idle: false },
  );
});

test("the queue is idle only when nothing runs, waits, is on hold or failed", () => {
  assert.equal(dashboardTranscodeCounts(summary()).idle, true);
  assert.equal(dashboardTranscodeCounts(summary({}, 1)).idle, false);
  assert.equal(dashboardTranscodeCounts(summary({ paused: 1 })).idle, false);
});

test("a percentage needs a known size and stays within 0 and 100", () => {
  assert.equal(transcodePercent(null), null);
  assert.equal(transcodePercent({ done: 5, total: null, phase: null }), null);
  assert.equal(transcodePercent({ done: 5, total: 0, phase: null }), null);
  assert.equal(transcodePercent({ done: "1", total: "3", phase: null }), 33);
  assert.equal(transcodePercent({ done: 9, total: 3, phase: null }), 100);
});

test("progress moves only the job the event is about", () => {
  const before = summary({ running: 1 });
  const moved = withTranscodeProgress(before, event());
  assert.equal(transcodePercent(moved.runningJobs[0].progress), 25);
  assert.equal(withTranscodeProgress(before, event({ id: "other" })), before);
  assert.equal(
    withTranscodeProgress(before, event({ completedAt: "2027-01-01" })),
    before,
  );
});

test("a run asks for a read when it is new, changes step or ends, not on each report", () => {
  const follower = createTranscodeRunFollower();
  assert.equal(follower.needsRead(event()), true);
  assert.equal(
    follower.needsRead(
      event({ progress: { done: 2, total: 4, phase: "TRANSCODE_ENCODING" } }),
    ),
    false,
  );
  assert.equal(
    follower.needsRead(
      event({ progress: { done: 0, total: 4, phase: "TRANSCODE_PLACING" } }),
    ),
    true,
  );
  assert.equal(
    follower.needsRead(event({ status: "COMPLETED", completedAt: "x" })),
    true,
  );
});

test("a run of another job asks for nothing", () => {
  const follower = createTranscodeRunFollower();
  assert.equal(follower.needsRead(event({ jobKey: "DISCOVERY_SYNC" })), false);
});

test("every wait the API names has a text, and only the unknown one has none", () => {
  const type = buildSchema(
    readFileSync(
      new URL("../../../../api/graphql/schema.graphql", import.meta.url),
      "utf8",
    ),
  ).getType("TranscodeWaitingFor");
  assert.ok(isEnumType(type));
  assert.deepEqual(
    Object.keys(TRANSCODE_WAITING_FOR_KEYS).sort(),
    type
      .getValues()
      .map((value) => value.name)
      .sort(),
  );
  for (const [name, key] of Object.entries(TRANSCODE_WAITING_FOR_KEYS)) {
    assert.equal(key === null, name === "UNKNOWN", name);
    if (key !== null) assert.ok(Object.hasOwn(en, key), key);
  }
});
