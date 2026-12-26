import assert from "node:assert/strict";
import test from "node:test";

import {
  lifecycleRulePath,
  OPEN_ITEM_PARAM,
  opticalImportPath,
  qualityProfilePath,
  resolveAppRoute,
} from "./routing.ts";

function splitPath(path: string): { pathname: string; open: string | null } {
  const url = new URL(path, "http://scryer.test");
  return {
    pathname: url.pathname,
    open: url.searchParams.get(OPEN_ITEM_PARAM),
  };
}

test("qualityProfilePath names the Quality Profiles page and the profile", () => {
  const { pathname, open } = splitPath(qualityProfilePath("profile-1"));
  const resolution = resolveAppRoute(pathname);
  assert.equal(resolution.kind, "canonical");
  if (resolution.kind !== "canonical") return;
  assert.equal(resolution.route.settingsSection, "qualityProfiles");
  assert.equal(open, "profile-1");
});

test("lifecycleRulePath names the lifecycle rule list and the rule", () => {
  const { pathname, open } = splitPath(lifecycleRulePath("rule-1"));
  assert.equal(pathname, "/automation/rules/lifecycle");
  const resolution = resolveAppRoute(pathname);
  assert.equal(resolution.kind, "canonical");
  if (resolution.kind !== "canonical") return;
  assert.equal(resolution.route.settingsSection, "lifecycleRules");
  assert.equal(open, "rule-1");
});

test("opticalImportPath names the Optical discs page and the import", () => {
  const { pathname, open } = splitPath(opticalImportPath("import-1"));
  assert.equal(pathname, "/activity/optical");
  const resolution = resolveAppRoute(pathname);
  assert.equal(resolution.kind, "canonical");
  if (resolution.kind !== "canonical") return;
  assert.equal(resolution.route.activitySection, "optical");
  assert.equal(open, "import-1");
});

test("item paths carry any id intact", () => {
  const id = "a b/c?d&e=f#g";
  assert.equal(splitPath(qualityProfilePath(id)).open, id);
  assert.equal(splitPath(lifecycleRulePath(id)).open, id);
  assert.equal(splitPath(opticalImportPath(id)).open, id);
});
