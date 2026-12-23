import assert from "node:assert/strict";
import test from "node:test";

import {
  cronstrueLocaleFor,
  describeCronExpression,
  describeSchedule,
  loadCronDescriptionLocale,
} from "./cron-description.ts";

test("cron expressions are described in English by default", () => {
  assert.equal(
    describeCronExpression("*/15 * * * *", "eng"),
    "Every 15 minutes",
  );
  assert.equal(
    describeCronExpression("30 4 * * 1", null, { use24HourTimeFormat: true }),
    "At 04:30, only on Monday",
  );
});

test("an interface language is described in its own locale once loaded", async () => {
  assert.equal(
    describeCronExpression("*/15 * * * *", "deu"),
    "Every 15 minutes",
  );
  await loadCronDescriptionLocale("deu");
  assert.equal(
    describeCronExpression("*/15 * * * *", "deu"),
    "Alle 15 Minuten",
  );
});

test("languages cronstrue does not translate fall back to English", () => {
  assert.equal(cronstrueLocaleFor("zh-HK"), "zh_TW");
  assert.equal(cronstrueLocaleFor("xyz"), "en");
  assert.equal(cronstrueLocaleFor(undefined), "en");
});

test("an unreadable or empty expression has no description", () => {
  assert.equal(describeCronExpression("not a cron", "eng"), null);
  assert.equal(describeCronExpression("   ", "eng"), null);
  assert.equal(describeCronExpression("0 0 3 * * *", "eng"), null);
  assert.equal(describeCronExpression("0 3 * *", "eng"), null);
});

test("a schedule is worded from its own fields", () => {
  const translate = (
    key: string,
    values?: Record<string, string | number | undefined>,
  ) =>
    [key, values?.count, values?.time, values?.days]
      .filter((part) => part !== undefined)
      .join("|");
  const schedule = {
    everySeconds: null,
    timeLocal: null,
    days: null,
    expression: null,
  };
  assert.equal(
    describeSchedule(
      { ...schedule, kind: "INTERVAL", everySeconds: 900 },
      translate,
      "eng",
    ),
    "script.schedule.describe.everyMinutes|15",
  );
  assert.equal(
    describeSchedule(
      { ...schedule, kind: "DAILY", timeLocal: "03:30" },
      translate,
      "eng",
    ),
    "script.schedule.describe.daily|03:30",
  );
  assert.equal(
    describeSchedule(
      { ...schedule, kind: "CRON", expression: "*/15 * * * *" },
      translate,
      "eng",
    ),
    "Every 15 minutes",
  );
  assert.equal(
    describeSchedule(
      { ...schedule, kind: "CRON", expression: "0 0 3 * * *" },
      translate,
      "eng",
    ),
    "0 0 3 * * *",
  );
});
