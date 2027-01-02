import assert from "node:assert/strict";
import test from "node:test";

import {
  canAccessApiExplorer,
  canAccessListExclusions,
  canAccessListsPage,
  shouldLeaveListsPage,
  canAccessSettingsSection,
  canAccessDashboard,
  canAccessRecycleBinPage,
  canAccessSystemSection,
  defaultAccessibleRoute,
} from "./routes.ts";

test("API navigation and direct access require both the opt-in and system permission", () => {
  for (const enabled of [false, undefined]) {
    assert.equal(canAccessApiExplorer(true, enabled), false);
  }
  assert.equal(canAccessApiExplorer(false, true), false);
  assert.equal(canAccessApiExplorer(true, true), true);
  assert.equal(
    canAccessSettingsSection("general", true, true, false, true),
    false,
  );
  assert.equal(
    canAccessSettingsSection("general", false, false, true, false),
    true,
  );
});

test("lifecycle rules open for system-settings managers, not catalog managers", () => {
  assert.equal(
    canAccessSettingsSection("lifecycleRules", false, false, true, false),
    true,
  );
  assert.equal(
    canAccessSettingsSection("lifecycleRules", false, false, false, true),
    false,
  );
  // The other rule pages keep catalog settings.
  assert.equal(
    canAccessSettingsSection("requestRules", false, false, false, true),
    true,
  );
});

/**
 * `defaultAccessibleRoute` is what `/` resolves to once the signed-in user is
 * known, so these cases are the two user classes landing on the root path.
 */
function landingFor({
  canViewCatalog = false,
  canRequestMedia = false,
  canResolveImports = false,
  canManageUserAccounts = false,
  canManageUserAccess = false,
  canManageSystemSettings = false,
  canManageCatalogSettings = false,
  canManageLibrarySettings = false,
  requestOnly = false,
} = {}) {
  return defaultAccessibleRoute(
    canViewCatalog,
    canRequestMedia,
    canResolveImports,
    canManageUserAccounts,
    canManageUserAccess,
    canManageSystemSettings,
    canManageCatalogSettings,
    canManageLibrarySettings,
    requestOnly,
  );
}

test("system-settings managers land on the dashboard", () => {
  assert.deepEqual(landingFor({ canManageSystemSettings: true }), {
    view: "dashboard",
  });
  // The dashboard outranks the catalog even when both are reachable.
  assert.deepEqual(
    landingFor({ canManageSystemSettings: true, canViewCatalog: true }),
    { view: "dashboard" },
  );
});

test("everyone else lands on the route they can actually open", () => {
  assert.deepEqual(landingFor({ canViewCatalog: true }), {
    view: "movies",
    contentSettingsSection: "overview",
  });
  // A catalog manager without system settings is not an admin here.
  assert.deepEqual(
    landingFor({ canViewCatalog: true, canManageCatalogSettings: true }),
    { view: "movies", contentSettingsSection: "overview" },
  );
  assert.deepEqual(landingFor({ canRequestMedia: true }), { view: "requests" });
  assert.deepEqual(landingFor({ canResolveImports: true }), {
    view: "movies",
    contentSettingsSection: "import",
  });
  assert.deepEqual(landingFor(), {
    view: "settings",
    settingsSection: "profile",
  });
});

test("a request-only user lands on Discovery; a requester with more keeps their landing", () => {
  assert.deepEqual(landingFor({ canRequestMedia: true, requestOnly: true }), {
    view: "discovery",
  });
  assert.deepEqual(
    landingFor({ canRequestMedia: true, canResolveImports: true }),
    { view: "requests" },
  );
  assert.deepEqual(
    landingFor({ canRequestMedia: true, canViewCatalog: true }),
    { view: "movies", contentSettingsSection: "overview" },
  );
});

test("recycle-bin access follows the broader page-access permission", () => {
  assert.equal(canAccessSystemSection("recycleBin", false, false), false);
  assert.equal(canAccessSystemSection("recycleBin", false, true), true);
  assert.equal(canAccessSystemSection("recycleBin", true, false), true);
  assert.equal(canAccessSystemSection("recycleBin", true, true), true);
  assert.equal(canAccessRecycleBinPage(false, false), false);
  assert.equal(canAccessRecycleBinPage(false, true), true);
  assert.equal(canAccessRecycleBinPage(true, false), true);
});

test("other system sections still require system settings permission", () => {
  assert.equal(canAccessSystemSection("overview", false, true), false);
  assert.equal(canAccessSystemSection("jobs", false, true), false);
  assert.equal(canAccessSystemSection("overview", true, false), true);
  assert.equal(canAccessSystemSection("jobs", true, false), true);
});

test("the dashboard needs system-settings management, not catalog access", () => {
  assert.equal(canAccessDashboard(true), true);
  assert.equal(canAccessDashboard(false), false);
});

test("a non-admin's landing route never resolves to the dashboard", () => {
  // The nav entry and the route guard read the same predicate, so a user who
  // cannot open /dashboard is never sent there either.
  const landing = landingFor({ canViewCatalog: true, canRequestMedia: true });
  assert.notEqual(landing.view, "dashboard");
  assert.equal(canAccessDashboard(false), false);
});

test("catalog viewers and list managers both reach the Lists page", () => {
  assert.equal(canAccessListsPage(true, false), true);
  assert.equal(canAccessListsPage(false, true), true);
  assert.equal(canAccessListsPage(true, true), true);
  assert.equal(canAccessListsPage(false, false), false);
});

test("a member whose lists are not allowed loses the Lists page unless they manage lists", () => {
  assert.equal(canAccessListsPage(true, false, true), false);
  assert.equal(canAccessListsPage(true, true, true), true);
  assert.equal(canAccessListsPage(false, true, true), true);
  assert.equal(canAccessListsPage(true, false, false), true);
});

test("Lists navigation depends on permissions rather than instance switches", () => {
  assert.equal(shouldLeaveListsPage(false), true);
  assert.equal(shouldLeaveListsPage(true), false);
});

test("list exclusions are a list-management surface only", () => {
  assert.equal(canAccessListExclusions(true), true);
  assert.equal(canAccessListExclusions(false), false);
});
