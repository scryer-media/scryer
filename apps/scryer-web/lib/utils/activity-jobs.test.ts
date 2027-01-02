import assert from "node:assert/strict";
import test from "node:test";

import en from "../i18n/locales/en.ts";
import {
  applyRunningJobEvent,
  EMPTY_RUNNING_JOBS,
  formatMediaTime,
  IMAGE_JOB_REASON_KEYS,
  SUBTITLE_OCR_JOB_REASON_KEYS,
  isUnknownRunningJob,
  JOB_RUN_OUTCOME_KEYS,
  JOB_RUN_PHASE_KEYS,
  JOB_RUN_REFUSAL_KEYS,
  JOB_RUN_SOURCE_FALLBACK_KEYS,
  JOB_RUN_STATUS_KEYS,
  JOB_TRIGGER_SOURCE_KEYS,
  jobRunCancelOffered,
  jobRunResumeOffered,
  jobRunErrorMessage,
  jobRunOutcomeKey,
  jobRunPhaseKey,
  jobRunOutcomeText,
  jobRunWorkerSaid,
  jobRunRefusalKey,
  jobRunRetryOffered,
  jobRunSourceText,
  jobRunWaitingText,
  jobSubjectText,
  loadedRunningJobs,
  mergeActivityJobRuns,
  normalizeActivityJobRun,
  normalizeWaitingTranscodeJob,
  normalizeWaitingTranscodeJobs,
  waitingTranscodeJobRowId,
  type ActivityJobRun,
} from "./activity-jobs.ts";
import { TRANSCODE_JOB_REASON_KEYS } from "./transcode-job-reasons.ts";

const dictionary = en as Record<string, string>;
const t = (key: string) => dictionary[key] ?? key;

const SUBJECT = {
  titleName: "Synthetic Show",
  seasonNumber: "1",
  episodeNumber: "7",
};

function run(overrides: Partial<ActivityJobRun> = {}): ActivityJobRun {
  return {
    id: "run-1",
    jobKey: "RSS_SYNC",
    customJobId: null,
    displayName: "RSS Sync",
    status: "RUNNING",
    triggerSource: "SCHEDULED_INTERVAL",
    startedAt: "2026-12-01T10:00:00Z",
    completedAt: null,
    summaryText: null,
    errorText: null,
    outcomeReason: null,
    outcomeFacts: [],
    worker: null,
    progress: {
      done: null,
      total: null,
      unit: null,
      estimatedFinishAt: null,
      phase: null,
    },
    queue: null,
    sourceRead: null,
    controls: { cancellable: false, pausable: false },
    longRunning: true,
    subject: null,
    transcodeJobId: null,
    runOfTranscodeJob: null,
    ...overrides,
  };
}

test("a run payload keeps its controls, worker and typed progress", () => {
  const normalized = normalizeActivityJobRun({
    id: "run-9",
    jobKey: "TITLE_RENAME",
    displayName: "Title rename",
    status: "PAUSED",
    triggerSource: "RULE",
    startedAt: "2026-12-01T10:00:00Z",
    completedAt: null,
    outcomeReason: null,
    runsOn: { worker: "synthetic-worker" },
    progress: { done: "12", total: 40, unit: "FILES", estimatedFinishAt: null },
    controls: { cancellable: true, pausable: true },
  });

  assert.equal(normalized?.status, "PAUSED");
  assert.equal(normalized?.triggerSource, "RULE");
  assert.equal(normalized?.worker, "synthetic-worker");
  assert.deepEqual(normalized?.progress, {
    done: 12,
    total: 40,
    unit: "FILES",
    estimatedFinishAt: null,
    phase: null,
  });
  assert.equal(normalized?.queue, null);
  assert.deepEqual(normalized?.controls, { cancellable: true, pausable: true });
  assert.equal(normalizeActivityJobRun({ id: "missing-key" }), null);
});

const ids = (rows: readonly ActivityJobRun[]) => rows.map((row) => row.id);

test("a run that fails moves to the failures and one that completes leaves", () => {
  const scan = run({ id: "scan", subject: null });
  const transcode = run({
    id: "transcode",
    startedAt: "2026-12-01T09:00:00Z",
    subject: SUBJECT,
  });
  let state = [scan, transcode].reduce(
    applyRunningJobEvent,
    EMPTY_RUNNING_JOBS,
  );
  assert.deepEqual(ids(state.active), ["transcode", "scan"], "oldest first");

  state = applyRunningJobEvent(state, run({ id: "scan", status: "COMPLETED" }));
  assert.deepEqual(ids(state.active), ["transcode"]);
  assert.deepEqual(state.failed, []);

  // Events carry no title, so the failure keeps the one it was loaded with.
  const failure = run({ id: "transcode", status: "FAILED", subject: null });
  state = applyRunningJobEvent(state, failure);
  assert.deepEqual(state.active, []);
  assert.deepEqual(ids(state.failed), ["transcode"]);
  assert.deepEqual(state.failed[0].subject, SUBJECT);

  // Neither a late progress event nor the same failure again changes it once
  // it was dismissed.
  const dismissed = { ...state, failed: [] };
  assert.equal(applyRunningJobEvent(dismissed, run({ id: "scan" })), dismissed);
  assert.deepEqual(applyRunningJobEvent(dismissed, failure).failed, []);
});

test("a failure reported again with its reason shows the reason", () => {
  const bare = run({ id: "scan", status: "FAILED" });
  const explained = { ...bare, errorText: "The folder is missing." };
  let state = applyRunningJobEvent(EMPTY_RUNNING_JOBS, bare);
  state = applyRunningJobEvent(state, run({ id: "newer", status: "FAILED" }));
  state = applyRunningJobEvent(state, explained);
  assert.deepEqual(ids(state.failed), ["newer", "scan"], "it keeps its place");
  assert.equal(state.failed[1].errorText, "The folder is missing.");

  // A report without the reason does not take it away again.
  state = applyRunningJobEvent(state, bare);
  assert.equal(state.failed[1].errorText, "The folder is missing.");
});

test("routine jobs never reach the block", () => {
  const sync = run({ id: "rss", longRunning: false });
  assert.equal(
    applyRunningJobEvent(EMPTY_RUNNING_JOBS, sync),
    EMPTY_RUNNING_JOBS,
  );
  assert.deepEqual(
    loadedRunningJobs(EMPTY_RUNNING_JOBS, [sync], [], []).active,
    [],
  );
});

test("what happened while the block loaded is newer than the load", () => {
  const started = run({ id: "started", startedAt: "2026-12-01T11:00:00Z" });
  const failed = run({ id: "failed", status: "FAILED" });
  const events = [started, failed];
  const current = events.reduce(applyRunningJobEvent, EMPTY_RUNNING_JOBS);
  // The load still says the failed run is active.
  const loaded = loadedRunningJobs(
    current,
    [run({ id: "failed", subject: SUBJECT }), run({ id: "steady" })],
    [run({ id: "older", status: "FAILED" })],
    events,
  );
  assert.deepEqual(ids(loaded.active), ["steady", "started"]);
  assert.deepEqual(ids(loaded.failed), ["failed", "older"]);
  assert.deepEqual(loaded.failed[0].subject, SUBJECT);
});

test("only a long-running run the block has not loaded asks for its name", () => {
  const state = applyRunningJobEvent(EMPTY_RUNNING_JOBS, run({ id: "known" }));
  assert.equal(isUnknownRunningJob(state, run({ id: "known" })), false);
  assert.equal(isUnknownRunningJob(state, run({ id: "new" })), true);
  assert.equal(
    isUnknownRunningJob(state, run({ id: "new", longRunning: false })),
    false,
  );
  assert.equal(
    isUnknownRunningJob(state, run({ id: "new", status: "COMPLETED" })),
    false,
  );
});

test("a run names its title, and its episode when it has one", () => {
  assert.equal(jobSubjectText(null), null);
  assert.equal(jobSubjectText(SUBJECT), "Synthetic Show S01E07");
  assert.equal(
    jobSubjectText({ ...SUBJECT, seasonNumber: null, episodeNumber: null }),
    "Synthetic Show",
  );
});

function refusal(code: string, reason: string) {
  return {
    graphQLErrors: [
      { message: `${code}: server sentence`, extensions: { code, reason } },
    ],
  };
}

test("run control refusals are said in translation, whatever their error code", () => {
  assert.equal(
    jobRunRefusalKey(refusal("NOT_FOUND", "JOB_RUN_NOT_ACTIVE")),
    "activity.jobs.refusal.notActive",
  );
  assert.equal(
    jobRunRefusalKey(refusal("UNAUTHORIZED", "JOB_RUN_CONTROL_DENIED")),
    "activity.jobs.refusal.controlDenied",
  );
  assert.equal(
    jobRunRefusalKey(refusal("UNAUTHORIZED", "JOB_RUN_SHARED_CANCEL_DENIED")),
    "activity.jobs.refusal.sharedCancelDenied",
  );
  assert.equal(
    jobRunErrorMessage(
      refusal("VALIDATION_ERROR", "JOB_RUN_NOT_PAUSABLE"),
      t,
      "fallback",
    ),
    "This job cannot be paused.",
  );
  // A reason this client does not know falls back to the server's sentence.
  assert.equal(
    jobRunRefusalKey(refusal("VALIDATION_ERROR", "JOB_RUN_SOMETHING_NEW")),
    null,
  );
});

test("outcome reasons translate and unknown ones are left to the caller", () => {
  assert.equal(
    jobRunOutcomeKey("JOB_RUN_ABANDONED"),
    "activity.jobs.outcome.abandoned",
  );
  assert.equal(jobRunOutcomeKey("JOB_RUN_SOMETHING_NEW"), null);
  assert.equal(jobRunOutcomeKey(null), null);
});

test("a failed disc read says why; the worker's own words only for an unknown reason", () => {
  const run = {
    outcomeReason: "OPTICAL_READER_FAILED",
    outcomeFacts: [{ key: "workerSaid", values: ["synthetic reader words"] }],
  };
  assert.equal(
    jobRunOutcomeText(run, (key) => key),
    "optical.refusal.readerFailed",
  );
  assert.equal(jobRunWorkerSaid(run), null);
  const unknown = { ...run, outcomeReason: "OPTICAL_SOMETHING_NEW" };
  assert.equal(jobRunWorkerSaid(unknown), "synthetic reader words");
  assert.equal(jobRunWorkerSaid({ ...unknown, outcomeFacts: [] }), null);
});

test("a transcode that kept failing says how its last pass ended", () => {
  for (const code of [
    "PASS_FFMPEG_FAILED",
    "PASS_STALLED",
    "PASS_UPLOAD_FAILED",
    "PASS_WORKER_ERROR",
    "PASS_SOURCE_FAILED",
    "PASS_SCRATCH_LOW",
    "PASS_WORKER_PANICKED",
    "PASS_STOP_TIMED_OUT",
    "PASS_FIELD_SCAN_TIMED_OUT",
  ]) {
    const key = jobRunOutcomeKey(code);
    assert.ok(key, code);
    assert.ok(Object.hasOwn(en, key), key);
  }
});

test("a waiting transcode run says what it waits for and where it stands", () => {
  const normalized = normalizeActivityJobRun({
    id: "run-transcode",
    jobKey: "TRANSCODE",
    progress: { phase: "TRANSCODE_ENCODING" },
    queue: {
      position: 2,
      waitingFor: "TRANSCODE_JOB_WAITING_FOR_FREE_WORKER",
      reasonFacts: [],
    },
  });
  assert.deepEqual(normalized?.queue, {
    position: 2,
    waitingFor: "TRANSCODE_JOB_WAITING_FOR_FREE_WORKER",
    reasonFacts: [],
  });
  assert.equal(normalized?.progress.phase, "TRANSCODE_ENCODING");
  assert.equal(
    jobRunPhaseKey("TRANSCODE_ASSEMBLING"),
    "transcoding.job.phase.assembling",
  );
  assert.equal(jobRunPhaseKey("SOMETHING_NEW"), null);

  const fill = (key: string, values?: Record<string, unknown>) =>
    (dictionary[key] ?? key).replace(/\{\{(\w+)\}\}/g, (_, name: string) =>
      String(values?.[name] ?? ""),
    );
  assert.equal(
    jobRunWaitingText(normalized!, fill),
    "#2 in line · Waiting for a worker to be free.",
  );
  // A held run has no place in line.
  assert.equal(
    jobRunWaitingText(
      run({
        queue: {
          position: null,
          waitingFor: "TRANSCODE_JOB_PAUSED_BY_PAUSE_SWITCH",
          reasonFacts: [],
        },
      }),
      fill,
    ),
    "Paused because transcoding is paused.",
  );
  // A code this client does not know shows the server's sentence.
  assert.equal(
    jobRunWaitingText(
      run({
        summaryText: "Synthetic server sentence",
        queue: {
          position: null,
          waitingFor: "TRANSCODE_JOB_SOMETHING_NEW",
          reasonFacts: [],
        },
      }),
      fill,
    ),
    "Synthetic server sentence",
  );
  assert.equal(jobRunWaitingText(run(), fill), null);
  assert.equal(
    jobRunOutcomeKey("TRANSCODE_JOB_SOURCE_CHANGED"),
    "transcoding.job.reason.sourceChanged",
  );
  // A pass the worker refused under a named guard ends on the guard's code.
  assert.equal(
    jobRunOutcomeKey("GUARD_BIT_DEPTH"),
    "transcoding.job.reason.guardBitDepth",
  );
  assert.equal(
    jobRunOutcomeKey("GUARD_FILTER"),
    "transcoding.job.reason.guardFilter",
  );
  assert.equal(
    jobRunOutcomeKey("GUARD_SUBTITLE"),
    "transcoding.job.reason.guardSubtitle",
  );
  assert.equal(
    jobRunOutcomeKey("TRANSCODE_JOB_SOURCE_MOVED"),
    "transcoding.job.reason.sourceMoved",
  );
  assert.equal(
    jobRunOutcomeKey("TRANSCODE_JOB_WAITING_FOR_SCRATCH_SPACE"),
    "transcoding.job.reason.waitingForScratchSpace",
  );
});

test("a transcode run says how it reads its source and why it fell back", () => {
  const fill = (key: string, values?: Record<string, unknown>) =>
    (dictionary[key] ?? key).replace(/\{\{(\w+)\}\}/g, (_, name: string) =>
      String(values?.[name] ?? ""),
    );
  const mapped = normalizeActivityJobRun({
    id: "run-transcode",
    jobKey: "TRANSCODE",
    sourceRead: { mode: "MAPPED", fallback: null },
  });
  assert.deepEqual(mapped?.sourceRead, { mode: "MAPPED", fallback: null });
  assert.equal(
    jobRunSourceText(mapped!, fill),
    "Reads the source from storage mapped on the worker's host.",
  );
  assert.equal(
    jobRunSourceText(
      run({ sourceRead: { mode: "MAPPED", fallback: "MAPPED_READ_FAILED" } }),
      fill,
    ),
    "Reads the source over the link: the mapped file stopped reading during a pass",
  );
  // A code this client does not know says only that it reads over the link.
  assert.equal(
    jobRunSourceText(
      run({ sourceRead: { mode: "LINK", fallback: "MAPPED_SOMETHING_NEW" } }),
      fill,
    ),
    "Reads the source over the link.",
  );
  assert.equal(jobRunSourceText(run(), fill), null);
  // A mode this client does not know is left out.
  assert.equal(
    normalizeActivityJobRun({
      id: "run-x",
      jobKey: "TRANSCODE",
      sourceRead: { mode: "SOMETHING_NEW", fallback: null },
    })?.sourceRead,
    null,
  );
});

test("every key the section uses has English text", () => {
  for (const table of [
    TRANSCODE_JOB_REASON_KEYS,
    JOB_RUN_PHASE_KEYS,
    JOB_RUN_REFUSAL_KEYS,
    JOB_RUN_SOURCE_FALLBACK_KEYS,
    JOB_RUN_OUTCOME_KEYS,
    IMAGE_JOB_REASON_KEYS,
    SUBTITLE_OCR_JOB_REASON_KEYS,
    JOB_RUN_STATUS_KEYS,
    JOB_TRIGGER_SOURCE_KEYS,
  ]) {
    for (const key of Object.values(table)) {
      assert.ok(Object.hasOwn(dictionary, key), `missing ${key}`);
    }
  }
});

test("the shared list sync run offers cancel only to a system settings manager", () => {
  const cancellable = { cancellable: true, pausable: false };
  const listSync = { jobKey: "LIST_SYNC", controls: cancellable } as const;
  assert.equal(jobRunCancelOffered(listSync, false), false);
  assert.equal(jobRunCancelOffered(listSync, true), true);
  // Every other run keeps its owner's cancel.
  const scan = {
    jobKey: "LIBRARY_SCAN_MOVIES",
    controls: cancellable,
  } as const;
  assert.equal(jobRunCancelOffered(scan, false), true);
  // A run that declares no cancel offers none to anyone.
  const fixed = {
    jobKey: "LIST_SYNC",
    controls: { cancellable: false, pausable: false },
  } as const;
  assert.equal(jobRunCancelOffered(fixed, true), false);
  // A transcode serves the whole queue, so it is a manager's to cancel too.
  const transcode = { jobKey: "TRANSCODE", controls: cancellable } as const;
  assert.equal(jobRunCancelOffered(transcode, false), false);
  assert.equal(jobRunCancelOffered(transcode, true), true);
});

test("a transcode job no run shows yet is a running-list row with its own controls", () => {
  const queued = normalizeWaitingTranscodeJob({
    id: "job-1",
    state: "QUEUED",
    reason: null,
    waitingFor: "TRANSCODE_JOB_WAITING_FOR_FREE_WORKER",
    queuedAt: "2026-12-01T09:00:00Z",
    startedBy: "MANUAL",
  });
  assert.equal(queued?.id, waitingTranscodeJobRowId("job-1"));
  assert.equal(queued?.transcodeJobId, "job-1");
  assert.equal(queued?.jobKey, "TRANSCODE");
  assert.equal(queued?.status, "QUEUED");
  assert.equal(queued?.triggerSource, "MANUAL");
  assert.equal(queued?.startedAt, "2026-12-01T09:00:00Z");
  assert.deepEqual(queued?.queue, {
    position: null,
    waitingFor: "TRANSCODE_JOB_WAITING_FOR_FREE_WORKER",
    reasonFacts: [],
  });
  assert.deepEqual(queued?.controls, { cancellable: true, pausable: true });

  // A held job says why it is held and what queued it.
  const held = normalizeWaitingTranscodeJob({
    id: "job-2",
    state: "PAUSED",
    reason: "TRANSCODE_JOB_PAUSED_BY_PAUSE_SWITCH",
    waitingFor: null,
    queuedAt: "2026-12-01T09:05:00Z",
    startedBy: "RULE",
  });
  assert.equal(held?.status, "PAUSED");
  assert.equal(held?.triggerSource, "RULE");
  assert.equal(held?.queue?.waitingFor, "TRANSCODE_JOB_PAUSED_BY_PAUSE_SWITCH");

  assert.equal(normalizeWaitingTranscodeJob({ state: "QUEUED" }), null);
  assert.deepEqual(
    normalizeWaitingTranscodeJobs([{ id: "job-3", state: "QUEUED" }, 4]).map(
      (job) => job.transcodeJobId,
    ),
    ["job-3"],
  );
});

test("the running list shows runs first, then waiting transcodes once each", () => {
  const first = run({ id: "run-1", startedAt: "2026-12-01T10:00:00Z" });
  const second = run({ id: "run-2", startedAt: "2026-12-01T10:01:00Z" });
  const waiting = normalizeWaitingTranscodeJobs([
    { id: "job-1", state: "QUEUED", queuedAt: "2026-12-01T09:00:00Z" },
    { id: "job-2", state: "PAUSED", queuedAt: "2026-12-01T09:01:00Z" },
  ]);
  assert.deepEqual(
    mergeActivityJobRuns([first, second], waiting).map((row) => row.id),
    [
      "run-1",
      "run-2",
      waitingTranscodeJobRowId("job-1"),
      waitingTranscodeJobRowId("job-2"),
    ],
  );
  // A row id already among the runs is not shown twice.
  const echoed = run({ id: waitingTranscodeJobRowId("job-1") });
  assert.deepEqual(
    mergeActivityJobRuns([echoed], waiting).map((row) => row.id),
    [waitingTranscodeJobRowId("job-1"), waitingTranscodeJobRowId("job-2")],
  );
});

test("a waiting job whose run is listed shows only as that run", () => {
  const waiting = normalizeWaitingTranscodeJobs([
    { id: "job-1", state: "QUEUED", queuedAt: "2026-12-01T09:00:00Z" },
    { id: "job-2", state: "QUEUED", queuedAt: "2026-12-01T09:01:00Z" },
  ]);
  // The run of job-1 started: its row id is its own, its job is job-1.
  const started = normalizeActivityJobRun({
    id: "run-7",
    jobKey: "TRANSCODE",
    status: "RUNNING",
    startedAt: "2026-12-01T10:00:00Z",
    transcodeJobId: "job-1",
  });
  assert.ok(started);
  assert.equal(started.runOfTranscodeJob, "job-1");
  assert.equal(started.transcodeJobId, null, "a run keeps the run's controls");
  assert.deepEqual(
    mergeActivityJobRuns([started], waiting).map((row) => row.id),
    ["run-7", waitingTranscodeJobRowId("job-2")],
  );
});

test("media time reads as a clock", () => {
  assert.equal(formatMediaTime(0), "0:00");
  assert.equal(formatMediaTime(59.9), "0:59");
  assert.equal(formatMediaTime(754), "12:34");
  assert.equal(formatMediaTime(5401), "1:30:01");
});

test("a run's progress in seconds keeps its unit", () => {
  const run = normalizeActivityJobRun({
    id: "run-1",
    jobKey: "TRANSCODE",
    status: "RUNNING",
    triggerSource: "USER",
    startedAt: "2026-12-01T00:00:00Z",
    progress: { done: "754", total: "5401", unit: "SECONDS" },
  });
  assert.equal(run?.progress.unit, "SECONDS");
  assert.equal(run?.progress.done, 754);
  assert.equal(run?.progress.total, 5401);
});

test("a paused transcode run offers resume only while transcoding is available", () => {
  const pausable = { cancellable: true, pausable: true };
  const transcode = { jobKey: "TRANSCODE", controls: pausable } as const;
  assert.equal(jobRunResumeOffered(transcode, true), true);
  assert.equal(jobRunResumeOffered(transcode, false), false);
  // Cancel stays offered either way.
  assert.equal(jobRunCancelOffered(transcode, true), true);
  const scan = { jobKey: "LIBRARY_SCAN_MOVIES", controls: pausable } as const;
  assert.equal(jobRunResumeOffered(scan, false), true);
  assert.equal(
    jobRunResumeOffered(
      { jobKey: "TRANSCODE", controls: { cancellable: true, pausable: false } },
      true,
    ),
    false,
  );
});

const tp = (key: string, params?: Record<string, unknown>) => {
  let value = dictionary[key] ?? key;
  for (const [name, replacement] of Object.entries(params ?? {})) {
    value = value.replaceAll(`{{${name}}}`, String(replacement));
  }
  return value;
};

test("a wait after a lost run says how many and when the next run may start", () => {
  const normalized = normalizeActivityJobRun({
    id: "run-lost",
    jobKey: "TRANSCODE",
    status: "QUEUED",
    queue: {
      position: null,
      waitingFor: "TRANSCODE_JOB_WAITING_AFTER_LOST_RUN",
      reasonFacts: [
        { key: "lostRuns", value: "2", values: [] },
        { key: "retryAt", value: "2026-12-15T18:00:00Z", values: [] },
      ],
    },
  });
  assert.ok(normalized);
  assert.equal(
    jobRunWaitingText(normalized, tp, (value) => `at ${value}`),
    "Its last run was lost to its host or connection (2 in a row), so the next run waits a while. Scryer tries again by at 2026-12-15T18:00:00Z.",
  );
  // Without facts the plain sentence is shown.
  assert.equal(
    jobRunWaitingText(
      run({
        queue: {
          position: null,
          waitingFor: "TRANSCODE_JOB_WAITING_AFTER_LOST_RUN",
          reasonFacts: [],
        },
      }),
      tp,
    ),
    en["transcoding.job.reason.waitingAfterLostRun"],
  );
});

test("a waiting job's facts go with its reason, not with what it waits for", () => {
  const job = normalizeWaitingTranscodeJob({
    id: "job-1",
    state: "QUEUED",
    reason: "TRANSCODE_JOB_PLACEMENT_WAITING",
    waitingFor: "TRANSCODE_JOB_WAITING_FOR_WORKER",
    reasonFacts: [{ key: "retryAt", value: "2026-12-15T18:00:00Z" }],
  });
  assert.deepEqual(job?.queue?.reasonFacts, []);
  const placement = normalizeWaitingTranscodeJob({
    id: "job-2",
    state: "QUEUED",
    reason: "TRANSCODE_JOB_PLACEMENT_WAITING",
    waitingFor: null,
    reasonFacts: [{ key: "retryAt", value: "2026-12-15T18:00:00Z" }],
  });
  assert.deepEqual(placement?.queue?.reasonFacts, [
    { key: "retryAt", value: "2026-12-15T18:00:00Z" },
  ]);
});

test("a failure is filled from the facts kept with its reason", () => {
  assert.equal(
    jobRunOutcomeText(
      {
        outcomeReason: "TRANSCODE_JOB_RUNS_KEPT_BEING_LOST",
        outcomeFacts: [
          { key: "lostRuns", value: "5" },
          { key: "passEnd", value: "PASS_STALLED" },
        ],
      },
      tp,
    ),
    `Its runs were lost to their host or connection 5 times in a row without finishing any new segments, so the transcode stopped. ${en["transcoding.job.reason.passEnd.stalled"]}`,
  );
  assert.equal(
    jobRunOutcomeText(
      {
        outcomeReason: "TRANSCODE_JOB_DIED_WITH_SCRYER",
        outcomeFacts: [
          { key: "phase", value: "JOIN" },
          { key: "scryerDeaths", value: "3" },
        ],
      },
      tp,
    ),
    "Scryer stopped 3 times during this step it runs itself (Joining pieces), so the transcode was not started again.",
  );
  assert.equal(
    jobRunOutcomeText(
      { outcomeReason: "TRANSCODE_JOB_DIED_WITH_SCRYER", outcomeFacts: [] },
      tp,
    ),
    en["transcoding.job.reason.diedWithScryer"],
  );
  assert.equal(
    jobRunOutcomeText({ outcomeReason: "SOMETHING_NEW", outcomeFacts: [] }, tp),
    null,
  );
});

test("a library run that a refusal ended says so in the viewer's language", () => {
  assert.equal(
    jobRunOutcomeText(
      {
        outcomeReason: "FS_SAFETY_NETWORK_SHARE_NOT_CONNECTED",
        outcomeFacts: [],
      },
      tp,
    ),
    en["error.reason.FS_SAFETY_NETWORK_SHARE_NOT_CONNECTED"],
  );
});

test("retry is offered on an ended transcode run that still names its job", () => {
  const failed = run({
    jobKey: "TRANSCODE",
    status: "FAILED",
    runOfTranscodeJob: "job-1",
  });
  assert.equal(jobRunRetryOffered(failed, true, true), true);
  assert.equal(
    jobRunRetryOffered({ ...failed, status: "CANCELLED" }, true, true),
    true,
  );
  assert.equal(jobRunRetryOffered(failed, false, true), false);
  assert.equal(jobRunRetryOffered(failed, true, false), false);
  assert.equal(
    jobRunRetryOffered({ ...failed, runOfTranscodeJob: null }, true, true),
    false,
  );
  assert.equal(
    jobRunRetryOffered({ ...failed, jobKey: "RSS_SYNC" }, true, true),
    false,
  );
  // A failed run keeps its job id once it has ended.
  const ended = normalizeActivityJobRun({
    id: "run-ended",
    jobKey: "TRANSCODE",
    status: "FAILED",
    transcodeJobId: "job-9",
    outcomeFacts: [{ key: "lostRuns", value: "5", values: ["a", 1] }],
  });
  assert.equal(ended?.runOfTranscodeJob, "job-9");
  assert.deepEqual(ended?.outcomeFacts, [
    { key: "lostRuns", value: "5", values: ["a"] },
  ]);
});

test("a run that failed the output check says which check from its facts", () => {
  const general = en["transcoding.job.reason.outputTrackMismatch"];
  assert.equal(
    jobRunOutcomeText(
      {
        outcomeReason: "TRANSCODE_JOB_OUTPUT_TRACK_MISMATCH",
        outcomeFacts: [
          { key: "stream", value: "0" },
          { key: "check", value: "turn" },
          { key: "sourceValue", value: "90" },
          { key: "outputValue", value: "none" },
        ],
      },
      tp,
    ),
    `${general} The source's picture is rotated 90°, but the finished file's video lost that rotation.`,
  );
  assert.equal(
    jobRunOutcomeText(
      {
        outcomeReason: "TRANSCODE_JOB_OUTPUT_TRACK_MISMATCH",
        outcomeFacts: [{ key: "check", value: "something_new" }],
      },
      tp,
    ),
    general,
  );
});

test("a transcode ended over its source file says where to queue it again", () => {
  assert.equal(
    jobRunOutcomeText(
      {
        outcomeReason: "TRANSCODE_JOB_SOURCE_UNREADABLE",
        outcomeFacts: [
          { key: "sourceCause", value: "DISK_PATH_MISSING" },
          { key: "sourceFolder", value: "PRESENT" },
        ],
      },
      tp,
    ),
    "The source file could not be read. The file is not at its path. Queue the file again from its title.",
  );
  assert.equal(
    jobRunOutcomeText(
      {
        outcomeReason: "TRANSCODE_JOB_SOURCE_ANALYSIS_FAILED",
        outcomeFacts: [],
      },
      tp,
    ),
    `${en["transcoding.job.reason.sourceAnalysisFailed"]} ${en["transcoding.job.reason.queueFromTitle"]}`,
  );
});
