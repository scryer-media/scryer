import assert from "node:assert/strict";
import test from "node:test";

import en from "../i18n/locales/en.ts";
import {
  activityJobHistoryCursor,
  activityJobHistoryFilter,
  applyActivityJobEvent,
  applyWaitingTranscodePage,
  EMPTY_ACTIVITY_JOB_FILTERS,
  formatMediaTime,
  IMAGE_JOB_REASON_KEYS,
  JOB_RUN_OUTCOME_KEYS,
  JOB_RUN_PHASE_KEYS,
  JOB_RUN_REFUSAL_KEYS,
  JOB_RUN_SOURCE_FALLBACK_KEYS,
  JOB_RUN_STATUS_KEYS,
  JOB_STARTER_KEYS,
  JOB_STATE_FILTER_KEYS,
  JOB_TRIGGER_SOURCE_KEYS,
  jobRunCancelOffered,
  jobRunResumeOffered,
  jobRunErrorMessage,
  jobRunOutcomeKey,
  jobRunPhaseKey,
  jobRunRefusalKey,
  jobRunSourceText,
  jobRunWaitingText,
  matchesActivityJobFilters,
  mergeActivityJobRuns,
  normalizeActivityJobRun,
  normalizeWaitingTranscodeJob,
  normalizeWaitingTranscodeJobs,
  readThenCatchUp,
  SSH_HOST_RUN_WAIT_KEYS,
  TRANSCODE_JOB_REASON_KEYS,
  waitingTranscodeJobRowId,
  type ActivityJobRun,
} from "./activity-jobs.ts";

const dictionary = en as Record<string, string>;
const t = (key: string) => dictionary[key] ?? key;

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
    servicePass: false,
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

test("history asks only for ended runs in the chosen states and starters", () => {
  assert.deepEqual(activityJobHistoryFilter(EMPTY_ACTIVITY_JOB_FILTERS), {
    statuses: ["COMPLETED", "WARNING", "FAILED", "CANCELLED"],
    excludeServicePasses: true,
  });
  assert.deepEqual(
    activityJobHistoryFilter({
      kind: "RSS_SYNC",
      states: ["RUNNING", "FAILED"],
      starters: ["SCHEDULE", "USER"],
      servicePasses: false,
    }),
    {
      jobKey: "RSS_SYNC",
      statuses: ["FAILED"],
      triggerSources: [
        "SCHEDULED_STARTUP",
        "SCHEDULED_INTERVAL",
        "SCHEDULED_DAILY",
        "MANUAL",
      ],
    },
  );
  // Only states a run is in before it ends: there is no history to ask for.
  assert.equal(
    activityJobHistoryFilter({
      ...EMPTY_ACTIVITY_JOB_FILTERS,
      states: ["RUNNING", "PAUSED", "CANCELLING"],
    }),
    null,
  );
});

test("the running filter groups every not-yet-ended step under running", () => {
  const filters = {
    ...EMPTY_ACTIVITY_JOB_FILTERS,
    states: ["RUNNING" as const],
  };
  assert.equal(
    matchesActivityJobFilters(run({ status: "QUEUED" }), filters),
    true,
  );
  assert.equal(
    matchesActivityJobFilters(run({ status: "DISCOVERING" }), filters),
    true,
  );
  assert.equal(
    matchesActivityJobFilters(run({ status: "PAUSED" }), filters),
    false,
  );
  assert.equal(
    matchesActivityJobFilters(run(), {
      ...EMPTY_ACTIVITY_JOB_FILTERS,
      starters: ["RULE"],
    }),
    false,
  );
});

test("an ended run leaves the running list and heads history when it matches", () => {
  const active = run();
  const state = {
    active: [active],
    history: [
      run({
        id: "older",
        status: "COMPLETED",
        completedAt: "2026-12-01T09:00:00Z",
      }),
    ],
  };
  const ended = run({
    status: "CANCELLED",
    completedAt: "2026-12-01T10:05:00Z",
    outcomeReason: "JOB_RUN_CANCELLED",
  });

  const next = applyActivityJobEvent(
    state,
    ended,
    EMPTY_ACTIVITY_JOB_FILTERS,
    true,
  );
  assert.deepEqual(next.active, []);
  assert.deepEqual(
    next.history.map((candidate) => candidate.id),
    ["run-1", "older"],
  );

  const filtered = applyActivityJobEvent(
    state,
    ended,
    { ...EMPTY_ACTIVITY_JOB_FILTERS, states: ["FAILED"] },
    true,
  );
  assert.deepEqual(filtered.active, []);
  assert.deepEqual(
    filtered.history.map((candidate) => candidate.id),
    ["older"],
  );

  const hidden = applyActivityJobEvent(
    state,
    ended,
    EMPTY_ACTIVITY_JOB_FILTERS,
    false,
  );
  assert.equal(hidden.history, state.history);
});

test("history leaves service passes out unless shown or their kind is chosen", () => {
  assert.deepEqual(
    activityJobHistoryFilter({
      ...EMPTY_ACTIVITY_JOB_FILTERS,
      servicePasses: true,
    }),
    { statuses: ["COMPLETED", "WARNING", "FAILED", "CANCELLED"] },
  );
  assert.deepEqual(
    activityJobHistoryFilter({
      ...EMPTY_ACTIVITY_JOB_FILTERS,
      kind: "WANTED_WALK",
    }),
    {
      jobKey: "WANTED_WALK",
      statuses: ["COMPLETED", "WARNING", "FAILED", "CANCELLED"],
    },
  );

  const walk = run({
    id: "walk-1",
    jobKey: "WANTED_WALK",
    status: "COMPLETED",
    completedAt: "2026-12-01T10:05:00Z",
    servicePass: true,
  });
  const state = {
    active: [run({ id: "walk-1", jobKey: "WANTED_WALK" })],
    history: [],
  };
  const hidden = applyActivityJobEvent(
    state,
    walk,
    EMPTY_ACTIVITY_JOB_FILTERS,
    true,
  );
  assert.deepEqual(hidden.active, []);
  assert.deepEqual(hidden.history, []);
  const shown = applyActivityJobEvent(
    state,
    walk,
    { ...EMPTY_ACTIVITY_JOB_FILTERS, servicePasses: true },
    true,
  );
  assert.deepEqual(
    shown.history.map((candidate) => candidate.id),
    ["walk-1"],
  );
  assert.equal(
    normalizeActivityJobRun({
      id: "x",
      jobKey: "WANTED_WALK",
      servicePass: true,
    })?.servicePass,
    true,
  );
});

test("a late progress event does not bring an ended run back", () => {
  const ended = run({
    status: "COMPLETED",
    completedAt: "2026-12-01T10:05:00Z",
  });
  const state = { active: [], history: [ended] };
  assert.equal(
    applyActivityJobEvent(state, run(), EMPTY_ACTIVITY_JOB_FILTERS, true),
    state,
  );
});

test("active runs are kept in start order whatever the filters", () => {
  const later = run({ id: "later", startedAt: "2026-12-01T11:00:00Z" });
  const earlier = run({
    id: "earlier",
    startedAt: "2026-12-01T09:00:00Z",
    status: "CANCELLING",
  });
  const filters = {
    ...EMPTY_ACTIVITY_JOB_FILTERS,
    kind: "HOUSEKEEPING" as const,
  };
  let state = {
    active: [] as ActivityJobRun[],
    history: [] as ActivityJobRun[],
  };
  state = applyActivityJobEvent(state, later, filters, true);
  state = applyActivityJobEvent(state, earlier, filters, true);
  assert.deepEqual(
    state.active.map((candidate) => candidate.id),
    ["earlier", "later"],
  );
});

test("the history cursor is the last run shown", () => {
  assert.equal(activityJobHistoryCursor([]), null);
  assert.deepEqual(
    activityJobHistoryCursor([
      run({ id: "a", startedAt: "2026-12-01T11:00:00Z" }),
      run({ id: "b", startedAt: "2026-12-01T10:00:00Z" }),
    ]),
    { startedAt: "2026-12-01T10:00:00Z", id: "b" },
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

test("a transcode that kept failing says how its last pass ended", () => {
  for (const code of [
    "PASS_FFMPEG_FAILED",
    "PASS_STALLED",
    "PASS_UPLOAD_FAILED",
    "PASS_WORKER_ERROR",
    "PASS_SOURCE_FAILED",
    "PASS_SCRATCH_LOW",
    "PASS_WORKER_PANICKED",
    "TRANSCODE_SSH_HOST_RUN_STALLED",
    "TRANSCODE_SSH_HOST_RUN_SCRATCH_FULL",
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
    queue: { position: 2, waitingFor: "TRANSCODE_JOB_WAITING_FOR_FREE_WORKER" },
  });
  assert.deepEqual(normalized?.queue, {
    position: 2,
    waitingFor: "TRANSCODE_JOB_WAITING_FOR_FREE_WORKER",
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
        queue: { position: null, waitingFor: "TRANSCODE_JOB_SOMETHING_NEW" },
      }),
      fill,
    ),
    "Synthetic server sentence",
  );
  // A job whose last run an SSH host lost says so while it waits.
  assert.equal(
    jobRunWaitingText(
      run({
        summaryText: "Synthetic server sentence",
        queue: {
          position: 1,
          waitingFor: "TRANSCODE_SSH_HOST_CONNECTION_LOST",
        },
      }),
      fill,
    ),
    "#1 in line · Waiting to run again. The connection to the host was lost.",
  );
  // A code whose sentence needs values the slot lacks says it generally.
  assert.equal(
    jobRunWaitingText(
      run({
        queue: {
          position: 1,
          waitingFor: "TRANSCODE_SSH_HOST_PROBE_TIMED_OUT",
        },
      }),
      fill,
    ),
    "#1 in line · Waiting to run again: its last run on an SSH host could not start or lost the host.",
  );
  // A job only hosts without a forward could run says what it waits for.
  assert.equal(
    jobRunWaitingText(
      run({
        queue: {
          position: 2,
          waitingFor: "TRANSCODE_SSH_HOST_FORWARD_UNAVAILABLE",
        },
      }),
      fill,
    ),
    "#2 in line · Waiting for a host that can read its source. SSH hosts that cannot open a forward run only jobs whose source is mapped on them.",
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
    SSH_HOST_RUN_WAIT_KEYS,
    JOB_RUN_PHASE_KEYS,
    JOB_RUN_REFUSAL_KEYS,
    JOB_RUN_SOURCE_FALLBACK_KEYS,
    JOB_RUN_OUTCOME_KEYS,
    IMAGE_JOB_REASON_KEYS,
    JOB_RUN_STATUS_KEYS,
    JOB_TRIGGER_SOURCE_KEYS,
    JOB_STARTER_KEYS,
    JOB_STATE_FILTER_KEYS,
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
  });
  assert.deepEqual(queued?.controls, { cancellable: true, pausable: true });

  // A held job says why it is held, and one nothing named started is the
  // system's.
  const held = normalizeWaitingTranscodeJob({
    id: "job-2",
    state: "PAUSED",
    reason: "TRANSCODE_JOB_PAUSED_BY_PAUSE_SWITCH",
    waitingFor: null,
    queuedAt: "2026-12-01T09:05:00Z",
    startedBy: null,
  });
  assert.equal(held?.status, "PAUSED");
  assert.equal(held?.triggerSource, "SYSTEM_INTERNAL");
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

test("a refresh asked for during a read runs once the read lands", async () => {
  const calls: string[] = [];
  let pending = false;
  await readThenCatchUp(
    async () => {
      calls.push("read");
      // A change is heard while the page is on its way.
      pending = true;
    },
    () => pending,
    async () => {
      calls.push("refresh");
      pending = false;
    },
  );
  assert.deepEqual(calls, ["read", "refresh"]);

  // With nothing heard, the read is all.
  calls.length = 0;
  await readThenCatchUp(
    async () => {
      calls.push("read");
    },
    () => pending,
    async () => {
      calls.push("refresh");
    },
  );
  assert.deepEqual(calls, ["read"]);
});

test("a waiting page replaces the list at the start and appends after it", () => {
  const page = (...ids: string[]) =>
    normalizeWaitingTranscodeJobs(ids.map((id) => ({ id, state: "QUEUED" })));
  const ids = (rows: readonly ActivityJobRun[]) =>
    rows.map((row) => row.transcodeJobId);

  const shown = applyWaitingTranscodePage([], page("a", "b"), 0);
  assert.deepEqual(ids(shown), ["a", "b"]);
  // The next page appends, leaving out a job already shown.
  const more = applyWaitingTranscodePage(shown, page("b", "c"), 2);
  assert.deepEqual(ids(more), ["a", "b", "c"]);
  // A later page drops what followed its offset before it.
  assert.deepEqual(ids(applyWaitingTranscodePage(more, page("d"), 1)), [
    "a",
    "d",
  ]);
  // A fresh first page replaces everything.
  assert.deepEqual(ids(applyWaitingTranscodePage(more, page("e"), 0)), ["e"]);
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
