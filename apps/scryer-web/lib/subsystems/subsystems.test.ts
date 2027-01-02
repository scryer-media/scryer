import assert from "node:assert/strict";
import test from "node:test";

import {
  NO_HIDDEN_SUBSYSTEMS,
  SUBSYSTEM_IDS,
  SUBSYSTEM_REGISTRY,
  hiddenSubsystemsFrom,
  isRouteCommandHidden,
  isRouteHidden,
  isSettingsSectionHidden,
  isViewHidden,
  isWantedSectionHidden,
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

test("every page of a hidden subsystem is no destination, and is one again once shown", () => {
  for (const definition of SUBSYSTEM_REGISTRY) {
    const hidden = hiddenSubsystemsFrom([definition.id]);
    const routes = [
      ...definition.settingsSections.map((settingsSection) => ({
        view: "settings" as const,
        settingsSection,
        wantedSection: "wanted" as const,
      })),
      ...definition.views.map((view) => ({
        view,
        settingsSection: "general" as const,
        wantedSection: "wanted" as const,
      })),
      ...definition.wantedSections.map((wantedSection) => ({
        view: "wanted" as const,
        settingsSection: "general" as const,
        wantedSection,
      })),
    ];
    assert.ok(routes.length > 0, definition.id);
    for (const route of routes) {
      const name = `${definition.id}: ${JSON.stringify(route)}`;
      assert.equal(isRouteHidden(route, hidden), true, name);
      assert.equal(isRouteHidden(route, NO_HIDDEN_SUBSYSTEMS), false, name);
    }
  }
});

test("a section counts only on the view it belongs to", () => {
  const hidden = hiddenSubsystemsFrom(["SUBTITLES"]);
  assert.equal(isWantedSectionHidden("subtitles", hidden), true);
  assert.equal(isWantedSectionHidden("cutoff", hidden), false);
  assert.equal(
    isRouteHidden(
      {
        view: "movies",
        settingsSection: "subtitles",
        wantedSection: "subtitles",
      },
      hidden,
    ),
    false,
  );
  assert.equal(
    isRouteHidden(
      {
        view: "wanted",
        settingsSection: "subtitles",
        wantedSection: "cutoff",
      },
      hidden,
    ),
    false,
  );
});
