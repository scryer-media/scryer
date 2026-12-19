import assert from "node:assert/strict";
import test from "node:test";

import { LIFECYCLE_CONTRACT_SCHEMA as SCHEMA } from "./rule-builder-contract-fixture.ts";
import {
  addRuleBuilderAction,
  generateRuleSource,
  isRuleBuilderSource,
  parseRuleBuilderModel,
  removeRuleBuilderAction,
  RULE_BUILDER_CHOICE_ACTION_PREFIX,
  ruleBuilderActionEntries,
  ruleBuilderActionRows,
  ruleBuilderRowActionValue,
  ruleBuilderRowChoices,
  ruleBuilderSubjectFields,
  setRuleBuilderActionChoice,
  setRuleBuilderActionOutput,
  setRuleBuilderActionSubject,
  type RuleBuilderModel,
} from "./rule-builder.ts";
import { lifecycleRuleBuilder } from "./lifecycle-rule-sets.ts";

const TITLE_MONITORED = {
  field: "input.facts.monitored",
  operator: "IS_TRUE",
  value: "",
} as const;
const SEASON_UNMONITORED = {
  field: "input.season.facts.monitored",
  operator: "IS_FALSE",
  value: "",
} as const;

function mixed(): RuleBuilderModel {
  return {
    version: 2,
    family: "lifecycle",
    join: "ALL",
    conditions: [{ ...TITLE_MONITORED }],
    outputs: { ADD_TAGS: ["Reviewed"], DELETE_SEASON_FILES: true },
    actions: [
      { subject: "TITLE", output: "ADD_TAGS", join: "ALL", conditions: [] },
      {
        subject: "SEASON",
        output: "DELETE_SEASON_FILES",
        join: "ALL",
        conditions: [{ ...SEASON_UNMONITORED }],
      },
    ],
  };
}

function problems(model: RuleBuilderModel) {
  const result = generateRuleSource(SCHEMA, model, null);
  return result.ok ? [] : result.problems;
}

test("a mixed-level rule writes each head against its own helper and round-trips", () => {
  const model = mixed();
  const result = generateRuleSource(SCHEMA, model, null);
  assert.ok(result.ok, JSON.stringify(result));
  assert.equal(
    result.source,
    [
      "package rules",
      "import rego.v1",
      "",
      "rule_applies if {",
      "\tinput.facts.monitored == true",
      "}",
      "",
      "rule_applies_2 if {",
      "\trule_applies",
      "\tinput.season.facts.monitored == false",
      "}",
      "",
      'add_tags := ["Reviewed"] if rule_applies',
      "",
      "delete_season_files if rule_applies_2",
      "",
    ].join("\n"),
  );
  const stored = JSON.parse(JSON.stringify(model));
  assert.deepEqual(parseRuleBuilderModel(SCHEMA, stored), model);
  assert.equal(isRuleBuilderSource(SCHEMA, model, null, result.source), true);
});

test("the shared conditions and a title row read only title facts", () => {
  const title = ruleBuilderSubjectFields(SCHEMA, null, SCHEMA.subjects![0]!);
  assert.equal(
    title.some((field) => field.path.startsWith("input.season.")),
    false,
  );
  const season = SCHEMA.subjects!.find((subject) => subject.id === "SEASON")!;
  const seasonFields = ruleBuilderSubjectFields(SCHEMA, null, season);
  assert.ok(
    seasonFields.some((field) => field.path === "input.facts.monitored"),
  );
  assert.ok(
    seasonFields.some((field) => field.path === "input.season.facts.monitored"),
  );
  assert.equal(
    seasonFields.some((field) => field.path.startsWith("input.episode.")),
    false,
  );

  const sharedSeason = { ...mixed(), conditions: [{ ...SEASON_UNMONITORED }] };
  assert.deepEqual(
    problems(sharedSeason).map((problem) => problem.code),
    ["BUILDER_FACT_UNKNOWN"],
  );
});

test("each action is offered only under its own subject", () => {
  const model = mixed();
  model.actions![0] = {
    subject: "TITLE",
    output: "DELETE_SEASON_FILES",
    join: "ALL",
    conditions: [],
  };
  model.actions![1] = { ...model.actions![1]!, output: "ADD_TAGS" };
  const codes = problems(model).map((problem) => [
    problem.code,
    problem.actionIndex,
  ]);
  assert.deepEqual(codes.slice(0, 2), [
    ["BUILDER_OUTPUT_NOT_IN_SCOPE", 0],
    ["BUILDER_OUTPUT_NOT_IN_SCOPE", 1],
  ]);
});

test("moving a row keeps an action the new subject has and clears one it lacks", () => {
  let model: RuleBuilderModel = {
    version: 2,
    family: "lifecycle",
    join: "ALL",
    conditions: [{ ...TITLE_MONITORED }],
    outputs: {},
    actions: [],
  };
  model = addRuleBuilderAction(model);
  model = setRuleBuilderActionOutput(SCHEMA, model, 0, "UNMONITOR");
  model = addRuleBuilderAction(model);
  model = setRuleBuilderActionOutput(SCHEMA, model, 1, "ADD_TAGS");

  const moved = setRuleBuilderActionSubject(SCHEMA, model, 0, "SEASON");
  assert.deepEqual(ruleBuilderActionRows(moved)[0], {
    subject: "SEASON",
    output: "UNMONITOR_SEASON",
    join: "ALL",
    conditions: [],
  });
  assert.equal(Object.hasOwn(moved.outputs, "UNMONITOR"), false);
  assert.equal(moved.outputs.UNMONITOR_SEASON, true);
  // The other row is untouched.
  assert.deepEqual(
    ruleBuilderActionRows(moved)[1],
    ruleBuilderActionRows(model)[1],
  );

  const cleared = setRuleBuilderActionSubject(SCHEMA, moved, 1, "EPISODE");
  assert.deepEqual(ruleBuilderActionRows(cleared)[1], {
    subject: "EPISODE",
    output: "",
    join: "ALL",
    conditions: [],
  });
  assert.equal(Object.hasOwn(cleared.outputs, "ADD_TAGS"), false);
  assert.deepEqual(
    problems(cleared).map((problem) => [problem.code, problem.actionIndex]),
    [["BUILDER_ACTION_REQUIRED", 1]],
  );
});

test("a condition the new subject cannot read is reported against its row, not dropped", () => {
  const moved = setRuleBuilderActionSubject(SCHEMA, mixed(), 1, "EPISODE");
  const row = ruleBuilderActionRows(moved)[1]!;
  assert.equal(row.output, "DELETE_EPISODE_FILES");
  assert.deepEqual(row.conditions, [SEASON_UNMONITORED]);
  assert.deepEqual(
    problems(moved).map((problem) => [
      problem.code,
      problem.actionIndex,
      problem.conditionIndex,
    ]),
    [["BUILDER_FACT_UNKNOWN", 1, 0]],
  );
});

function twoRows(
  first: { subject: string; output: string },
  second: { subject: string; output: string },
): RuleBuilderModel {
  const conditions = (subject: string) =>
    subject === "SEASON"
      ? [{ ...SEASON_UNMONITORED }]
      : subject === "EPISODE"
        ? [
            {
              field: "input.episode.facts.monitored",
              operator: "IS_FALSE",
              value: "",
            },
          ]
        : [];
  return {
    version: 2,
    family: "lifecycle",
    join: "ALL",
    conditions: [{ ...TITLE_MONITORED }],
    outputs: { [first.output]: true, [second.output]: true },
    actions: [first, second].map((row) => ({
      ...row,
      join: "ALL" as const,
      conditions: conditions(row.subject),
    })),
  };
}

test("rows of different subjects conflict the way rows of one subject do", () => {
  const sameLevel = twoRows(
    { subject: "TITLE", output: "MONITOR" },
    { subject: "TITLE", output: "UNMONITOR" },
  );
  assert.deepEqual(problems(sameLevel), [
    {
      code: "BUILDER_OUTPUTS_CONFLICT",
      output: "MONITOR",
      outputs: ["UNMONITOR"],
      actionIndex: 0,
    },
    {
      code: "BUILDER_OUTPUTS_CONFLICT",
      output: "UNMONITOR",
      outputs: ["MONITOR"],
      actionIndex: 1,
    },
  ]);

  const crossLevel = twoRows(
    { subject: "TITLE", output: "MONITOR" },
    { subject: "SEASON", output: "DELETE_SEASON_FILES" },
  );
  assert.deepEqual(problems(crossLevel), [
    {
      code: "BUILDER_OUTPUTS_CONFLICT",
      output: "MONITOR",
      outputs: ["DELETE_SEASON_FILES"],
      actionIndex: 0,
    },
    {
      code: "BUILDER_OUTPUTS_CONFLICT",
      output: "DELETE_SEASON_FILES",
      outputs: ["MONITOR"],
      actionIndex: 1,
    },
  ]);

  // Whichever row is written first.
  const reversed = twoRows(
    { subject: "EPISODE", output: "UNMONITOR_EPISODE" },
    { subject: "SEASON", output: "MONITOR_SEASON" },
  );
  assert.deepEqual(
    problems(reversed).map((problem) => [problem.code, problem.actionIndex]),
    [
      ["BUILDER_OUTPUTS_CONFLICT", 1],
      ["BUILDER_OUTPUTS_CONFLICT", 0],
    ],
  );
});

test("deletes and unmonitors at different levels still combine", () => {
  for (const [first, second] of [
    [
      { subject: "TITLE", output: "DELETE_FILES" },
      { subject: "SEASON", output: "DELETE_SEASON_FILES" },
    ],
    [
      { subject: "EPISODE", output: "DELETE_EPISODE_FILES" },
      { subject: "TITLE", output: "DELETE_TITLE" },
    ],
    [
      { subject: "TITLE", output: "UNMONITOR" },
      { subject: "EPISODE", output: "DELETE_EPISODE_FILES" },
    ],
  ] as const) {
    const result = generateRuleSource(SCHEMA, twoRows(first, second), null);
    assert.ok(result.ok, JSON.stringify(result));
  }
});

const TRANSCODE = `${RULE_BUILDER_CHOICE_ACTION_PREFIX}ruleOutput.lifecycle.transcode`;

function oneTranscodeRow(): RuleBuilderModel {
  const base: RuleBuilderModel = {
    version: 2,
    family: "lifecycle",
    join: "ALL",
    conditions: [{ ...TITLE_MONITORED }],
    outputs: {},
    actions: [],
  };
  return setRuleBuilderActionOutput(
    SCHEMA,
    addRuleBuilderAction(base),
    0,
    TRANSCODE,
  );
}

test("the transcode outputs are offered as one action on every level", () => {
  for (const subject of ["TITLE", "SEASON", "EPISODE"]) {
    const model = setRuleBuilderActionSubject(
      SCHEMA,
      addRuleBuilderAction({
        version: 2,
        family: "lifecycle",
        join: "ALL",
        conditions: [{ ...TITLE_MONITORED }],
        outputs: {},
        actions: [],
      }),
      0,
      subject,
    );
    const entries = ruleBuilderActionEntries(SCHEMA, model, 0);
    const transcode = entries.filter((entry) => entry.value === TRANSCODE);
    assert.equal(transcode.length, 1, subject);
    assert.equal(
      entries.some((entry) => entry.output.head.startsWith("transcode")),
      true,
    );
    assert.equal(
      entries.filter((entry) => entry.output.head.startsWith("transcode"))
        .length,
      1,
      subject,
    );
  }
});

test("the transcode action needs its keep or replace choice before it writes", () => {
  const picked = oneTranscodeRow();
  const row = ruleBuilderActionRows(picked)[0];
  assert.equal(row.output, "");
  assert.equal(row.action, "ruleOutput.lifecycle.transcode");
  assert.deepEqual(picked.outputs, {});
  assert.equal(ruleBuilderRowActionValue(SCHEMA, row), TRANSCODE);
  assert.deepEqual(
    ruleBuilderRowChoices(SCHEMA, picked, 0).map((output) => output.id),
    ["TRANSCODE_KEEP", "TRANSCODE_REPLACE"],
  );
  assert.deepEqual(
    problems(picked).filter((problem) => problem.actionIndex === 0),
    [{ code: "BUILDER_ACTION_CHOICE_REQUIRED", actionIndex: 0 }],
  );
  // A half-made action survives a save of the draft and a reload.
  assert.deepEqual(
    parseRuleBuilderModel(SCHEMA, JSON.parse(JSON.stringify(picked))),
    picked,
  );
});

test("a transcode action round-trips and keeps its profile across the choice", () => {
  const kept = setRuleBuilderActionChoice(
    SCHEMA,
    oneTranscodeRow(),
    0,
    "TRANSCODE_KEEP",
  );
  assert.deepEqual(kept.outputs, { TRANSCODE_KEEP: "" });
  assert.deepEqual(
    problems(kept).map((problem) => problem.code),
    ["BUILDER_VALUE_REQUIRED"],
  );
  const named: RuleBuilderModel = {
    ...kept,
    outputs: { TRANSCODE_KEEP: "Smaller files" },
  };
  const replaced = setRuleBuilderActionChoice(
    SCHEMA,
    named,
    0,
    "TRANSCODE_REPLACE",
  );
  assert.deepEqual(replaced.outputs, { TRANSCODE_REPLACE: "Smaller files" });
  assert.equal(ruleBuilderActionRows(replaced)[0].action, undefined);

  const onSeasons = setRuleBuilderActionSubject(SCHEMA, replaced, 0, "SEASON");
  assert.deepEqual(onSeasons.outputs, {
    TRANSCODE_SEASON_REPLACE: "Smaller files",
  });
  const result = generateRuleSource(SCHEMA, onSeasons, null);
  assert.ok(result.ok, JSON.stringify(result));
  assert.match(
    result.source,
    /transcode_season_replace := "Smaller files" if rule_applies/,
  );
  const stored = JSON.parse(JSON.stringify(onSeasons));
  assert.deepEqual(parseRuleBuilderModel(SCHEMA, stored), onSeasons);
  assert.equal(
    isRuleBuilderSource(SCHEMA, onSeasons, null, result.source),
    true,
  );
});

test("a stored half-made action must name a choice action and no output", () => {
  const stored = JSON.parse(JSON.stringify(oneTranscodeRow()));
  stored.actions[0].output = "TRANSCODE_KEEP";
  stored.outputs = { TRANSCODE_KEEP: "" };
  assert.equal(parseRuleBuilderModel(SCHEMA, stored), null);
  const unknown = JSON.parse(JSON.stringify(oneTranscodeRow()));
  unknown.actions[0].action = "ruleOutput.lifecycle.delete_files";
  assert.equal(parseRuleBuilderModel(SCHEMA, unknown), null);
});

test("while transcoding is not offered, a rule keeps its transcode action but offers none anew", () => {
  const withheld = lifecycleRuleBuilder(SCHEMA, false).schema;
  assert.ok(withheld);
  const offersTranscode = (schema: typeof SCHEMA, model: RuleBuilderModel) =>
    ruleBuilderActionEntries(schema, model, 0).some(
      (entry) => entry.value === TRANSCODE,
    );
  const fresh = addRuleBuilderAction({
    version: 2,
    family: "lifecycle",
    join: "ALL",
    conditions: [{ ...TITLE_MONITORED }],
    outputs: {},
    actions: [],
  });
  assert.equal(offersTranscode(SCHEMA, fresh), true);
  assert.equal(offersTranscode(withheld, fresh), false);
  assert.equal(
    offersTranscode(lifecycleRuleBuilder(SCHEMA, true).schema!, fresh),
    true,
  );

  // A saved transcode action is still shown, writes the same source and can
  // be removed.
  const saved: RuleBuilderModel = {
    ...setRuleBuilderActionChoice(
      SCHEMA,
      oneTranscodeRow(),
      0,
      "TRANSCODE_KEEP",
    ),
    outputs: { TRANSCODE_KEEP: "Smaller files" },
  };
  assert.equal(offersTranscode(withheld, saved), true);
  assert.equal(
    ruleBuilderRowActionValue(withheld, ruleBuilderActionRows(saved)[0]),
    TRANSCODE,
  );
  assert.deepEqual(
    ruleBuilderRowChoices(withheld, saved, 0).map((output) => output.id),
    ["TRANSCODE_KEEP"],
  );
  const before = generateRuleSource(SCHEMA, saved, null);
  const after = generateRuleSource(withheld, saved, null);
  assert.ok(before.ok && after.ok, JSON.stringify([before, after]));
  assert.equal(after.source, before.source);
  const removed = removeRuleBuilderAction(saved, 0);
  assert.deepEqual(ruleBuilderActionRows(removed), []);
  assert.equal(offersTranscode(withheld, addRuleBuilderAction(removed)), false);
});
