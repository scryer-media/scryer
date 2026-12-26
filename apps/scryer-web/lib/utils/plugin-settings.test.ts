import assert from "node:assert/strict";
import test from "node:test";

import {
  pluginConditionOp,
  pluginFieldType,
  readPluginSettings,
  type WirePluginSetting,
} from "./plugin-settings.ts";

test("every field type and operator a descriptor can name converts", () => {
  for (const [wire, expected] of [
    ["string", "STRING"],
    ["password", "PASSWORD"],
    ["multiline", "MULTILINE"],
    ["bool", "BOOL"],
    ["select", "SELECT"],
    ["filtered_select", "FILTERED_SELECT"],
    ["number", "NUMBER"],
    ["path", "PATH"],
    ["tag", "TAG"],
    ["info", "INFO"],
  ]) {
    assert.equal(pluginFieldType(wire), expected);
  }
  for (const [wire, expected] of [
    ["eq", "EQ"],
    ["ne", "NE"],
    ["in", "IN"],
    ["not_in", "NOT_IN"],
    ["non_empty", "NON_EMPTY"],
  ]) {
    assert.equal(pluginConditionOp(wire), expected);
  }
});

test("unknown field types and operators convert to null", () => {
  for (const value of ["colour", "BOOL", "toString", ""]) {
    assert.equal(pluginFieldType(value), null);
  }
  for (const value of ["matches", "EQ", "toString", ""]) {
    assert.equal(pluginConditionOp(value), null);
  }
});

test("a settings response is read once, with absent parts filled in", () => {
  const state = {
    sensitive: false,
    isSet: true,
    hasDefault: false,
    visible: true,
    required: false,
    visibleWhenReset: true,
    requiredWhenReset: false,
    value: "3",
  };
  const wire: WirePluginSetting[] = [
    {
      ...state,
      definition: {
        key: "retries",
        label: "Retries",
        field_type: "number",
        required: false,
        default_value: "2",
        visible_when: { key: "mode", op: "eq", values: ["custom"] },
        required_when: { key: "mode", op: "matches" },
        help_text: "How often to try.",
      },
    },
    {
      ...state,
      definition: {
        key: "newer",
        label: "Newer",
        field_type: "colour",
        required: true,
      },
    },
  ];
  assert.deepEqual(readPluginSettings(wire), [
    {
      ...state,
      definition: {
        key: "retries",
        label: "Retries",
        fieldType: "NUMBER",
        required: false,
        defaultValue: "2",
        visibleWhen: { key: "mode", op: "EQ", values: ["custom"] },
        requiredWhen: { key: "mode", op: null, values: [] },
        helpText: "How often to try.",
        options: [],
      },
    },
    {
      ...state,
      definition: {
        key: "newer",
        label: "Newer",
        fieldType: null,
        required: true,
        defaultValue: null,
        visibleWhen: null,
        requiredWhen: null,
        helpText: null,
        options: [],
      },
    },
  ]);
});
