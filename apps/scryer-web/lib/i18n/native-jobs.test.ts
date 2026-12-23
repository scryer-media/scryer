import assert from "node:assert/strict";
import test from "node:test";
import {
  jobDescription,
  jobDisplayName,
  jobScheduleDescription,
  jobRunDisplayName,
} from "./native-jobs.ts";
import ru from "./locales/ru.ts";
import { loadLocaleDictionary, t as translate } from "./index.ts";
import type { JobScheduleInfo, JobWaitReason } from "../types/jobs.ts";

type Values = Record<string, string | number | boolean | null | undefined>;

await loadLocaleDictionary("rus");
const t = (key: string, values?: Values) => translate(key, "rus", values);
const en = (key: string, values?: Values) => translate(key, "en", values);

function job(
  key: string,
  displayName: string,
  description = "",
  schedule: Partial<JobScheduleInfo> = {},
  waitReason: JobWaitReason | null = null,
) {
  return {
    key,
    displayName,
    description,
    waitReason,
    schedule: {
      description: "as the server wrote it",
      basis: null,
      intervalSeconds: null,
      window: null,
      hostClock: null,
      ...schedule,
    },
  };
}

test("job-run notification names use the selected locale and preserve user names", () => {
  for (const [jobKey, displayName, expected] of [
    ["ACQUISITION_SEARCH", "Acquisition Search", "Поиск для загрузки"],
    ["RSS_SYNC", "RSS Sync", ru["jobs.builtin.RssSync.name"]],
    ["CUSTOM_JOB", "Acquisition Search", "Acquisition Search"],
    ["NEW_UPSTREAM_JOB", "My new job", "My new job"],
  ]) {
    assert.equal(jobRunDisplayName({ jobKey, displayName }, t), expected);
  }
});

test("built-in job names follow the job key, not the backend's wording", () => {
  assert.equal(
    jobDisplayName(job("ARTWORK_ENCODING", "Artwork Encoding"), t),
    "Кодирование изображений",
  );
  assert.equal(
    jobDisplayName(
      job("LIBRARY_SCAN_MOVIES", "Movie library scan (renamed)"),
      t,
    ),
    ru["jobs.builtin.LibraryScanMovies.name"],
  );
  assert.equal(
    jobDescription(job("RSS_SYNC", "RSS Sync", "Reworded upstream."), t),
    ru["jobs.builtin.RssSync.description"],
  );
});

test("every built-in schedule reads as the server words it in English", () => {
  const night = { startTimeLocal: "02:00", endTimeLocal: "06:00" };
  const cases: [Partial<JobScheduleInfo>, string][] = [
    [{ basis: "MANUAL" }, "Manual only"],
    [{ basis: "FIXED_INTERVAL", intervalSeconds: 300 }, "Every 5 minutes"],
    [{ basis: "FIXED_INTERVAL", intervalSeconds: 3600 }, "Every hour"],
    [{ basis: "FIXED_INTERVAL", intervalSeconds: 86400 }, "Every 24 hours"],
    [
      { basis: "FIXED_INTERVAL", intervalSeconds: 1800, window: night },
      "Every 30 minutes, 02:00–06:00 host local time",
    ],
    [
      { basis: "INDEXER_PACED", intervalSeconds: 900 },
      "Scheduler-paced per indexer (15-minute target)",
    ],
    [{ basis: "SUBTITLE_SETTINGS" }, "Based on subtitle settings interval"],
    [
      { basis: "OCR_SETTINGS" },
      "Daily at the OCR start time, for the OCR run length",
    ],
    [{ basis: "BACKUP_SETTINGS" }, "Daily at configured local time"],
    [{ basis: "RSS_SYNC" }, "Re-evaluated during RSS sync"],
    [
      { basis: "DISCOVERY_EVALUATOR" },
      "Dynamic discovery evaluator with daily backstop",
    ],
    [
      { basis: "OVERLAY_SETTINGS", window: night },
      "Based on overlay sync settings, 02:00–06:00 host local time",
    ],
  ];
  for (const [schedule, expected] of cases) {
    assert.equal(
      jobScheduleDescription(job("HOUSEKEEPING", "", "", schedule), en),
      expected,
    );
  }
});

test("intervals take the locale's plural form", () => {
  for (const [intervalSeconds, expected] of [
    [2 * 3600, "Каждые 2 часа"],
    [6 * 3600, "Каждые 6 часов"],
  ] as const) {
    assert.equal(
      jobScheduleDescription(
        job("HOUSEKEEPING", "", "", {
          basis: "FIXED_INTERVAL",
          intervalSeconds,
        }),
        t,
      ),
      expected,
    );
  }
});

test("the artwork window shows the host's clock and offset, not the viewer's", () => {
  const artwork = (utcOffsetMinutes: number) =>
    jobScheduleDescription(
      job("ARTWORK_ENCODING", "", "", {
        basis: "DAILY_WINDOW",
        window: { startTimeLocal: "03:00", endTimeLocal: "09:00" },
        hostClock: { now: "2026-10-31T01:31:00+00:00", utcOffsetMinutes },
      }),
      t,
    );
  assert.equal(
    artwork(0),
    "Ежедневно с 03:00 до 09:00 по местному времени сервера; сейчас на сервере 2026-10-31 01:31 (UTC+00:00)",
  );
  assert.ok(artwork(-210).endsWith("2026-10-30 22:01 (UTC-03:30)"));
  assert.ok(artwork(345).endsWith("2026-10-31 07:16 (UTC+05:45)"));
});

test("a schedule missing a part, or of an unknown basis, is shown as sent", () => {
  for (const schedule of [
    {},
    { basis: "FIXED_INTERVAL" },
    { basis: "FIXED_INTERVAL", intervalSeconds: 90 },
    { basis: "INDEXER_PACED" },
    { basis: "DAILY_WINDOW" },
    { basis: "OVERLAY_SETTINGS" },
  ] satisfies Partial<JobScheduleInfo>[]) {
    assert.equal(
      jobScheduleDescription(job("HOUSEKEEPING", "", "", schedule), t),
      "as the server wrote it",
    );
  }
});

test("each reason artwork waits has its own description", () => {
  const seen = new Set<string>();
  for (const [reason, expected] of [
    ["NIGHTLY_WINDOW", "Ожидание ночного окна."],
    ["LIBRARY_SCANS", "Ожидание завершения сканирования библиотек."],
    ["PENDING_WORK", ""],
    ["RETRY_AFTER_ERROR", "Повтор через минуту после ошибки задания."],
    ["REPEATED_ERRORS", "после повторных ошибок задания."],
  ] as const) {
    const output = jobDescription(
      job("ARTWORK_ENCODING", "", "as sent", {}, reason),
      t,
    );
    assert.notEqual(output, "as sent");
    assert.ok(output.endsWith(expected), output);
    seen.add(output);
  }
  assert.equal(seen.size, 5);
  assert.equal(
    jobDescription(job("ARTWORK_ENCODING", "", "Encoding 3 of 9"), t),
    "Encoding 3 of 9",
  );
});

test("user-defined jobs and unknown jobs keep the text they were sent", () => {
  const script = job("CUSTOM_JOB", "Artwork Encoding", "Housekeeping", {
    basis: "MANUAL",
    description: "Every 3 days",
  });
  assert.equal(jobDisplayName(script, t), "Artwork Encoding");
  assert.equal(jobDescription(script, t), "Housekeeping");
  assert.equal(jobScheduleDescription(script, t), "Every 3 days");

  const unknown = job(
    "NEW_UPSTREAM_JOB",
    "New upstream job",
    "unrecognized producer message",
  );
  assert.equal(jobDisplayName(unknown, t), "New upstream job");
  assert.equal(jobDescription(unknown, t), "unrecognized producer message");
  assert.equal(jobScheduleDescription(unknown, t), "as the server wrote it");
});
