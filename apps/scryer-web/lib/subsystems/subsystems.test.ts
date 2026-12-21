import assert from "node:assert/strict";
import test from "node:test";

import {
  NO_HIDDEN_SUBSYSTEMS,
  SUBSYSTEM_IDS,
  SUBSYSTEM_REGISTRY,
  hiddenSubsystemsFrom,
  isRouteCommandHidden,
  isSettingsSectionHidden,
  isViewHidden,
} from "./subsystems.ts";

test("every subsystem has exactly one registry entry", () => {
  assert.deepEqual(
    SUBSYSTEM_REGISTRY.map((definition) => definition.id),
    [...SUBSYSTEM_IDS],
  );
});

test("unknown values are dropped and nothing hidden is the shared empty set", () => {
  assert.equal(hiddenSubsystemsFrom([]), NO_HIDDEN_SUBSYSTEMS);
  assert.equal(hiddenSubsystemsFrom(["BOGUS"]), NO_HIDDEN_SUBSYSTEMS);
  assert.deepEqual(
    [...hiddenSubsystemsFrom(["PROXIES", "BOGUS"])],
    ["PROXIES"],
  );
});

test("a hidden subsystem hides its pages, views and commands and no others", () => {
  const hidden = hiddenSubsystemsFrom(["POSTER_OVERLAYS", "LISTS"]);
  assert.equal(isSettingsSectionHidden("posterOverlaySync", hidden), true);
  assert.equal(isSettingsSectionHidden("subtitles", hidden), false);
  assert.equal(isSettingsSectionHidden("general", hidden), false);
  assert.equal(isViewHidden("lists", hidden), true);
  assert.equal(isViewHidden("calendar", hidden), false);
  assert.equal(isRouteCommandHidden("lists-exclusions", hidden), true);
  assert.equal(isRouteCommandHidden("settings-proxies", hidden), false);
});

test("nothing is hidden while the list is empty", () => {
  assert.equal(isSettingsSectionHidden("proxies", NO_HIDDEN_SUBSYSTEMS), false);
  assert.equal(isViewHidden("lists", NO_HIDDEN_SUBSYSTEMS), false);
  assert.equal(isRouteCommandHidden("lists", NO_HIDDEN_SUBSYSTEMS), false);
});
