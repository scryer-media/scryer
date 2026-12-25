import test from "node:test";
import assert from "node:assert/strict";

import {
  APP_PERMISSIONS,
  LIBRARY_PERMISSIONS,
  canManageCatalogSettingsPages,
  canManageLibrarySettingsPage,
  canManageLibrarySubtitles,
  canReportMediaIssue,
  canViewQualityProfiles,
  hasAnyLibraryPermission,
  hasAnyPrivilegedLibraryAccess,
  hasAppPermission,
  hasLibraryPermission,
  hasPrivilegedLibraryAccess,
  hasPrivilegedTitleAccess,
  isRequestOnlyUser,
  libraryPermissionShadowSource,
  libraryPermissionsWithRequestShadowing,
  normalizeJwtPermissionClaims,
  normalizeLibraryPermissionsForStorage,
} from "./permissions.ts";

const requestGrant = {
  libraryId: "library-a",
  permissions: [LIBRARY_PERMISSIONS.request],
};

test("a user who can only request, on any number of libraries, is request-only", () => {
  const { request, autoApproveRequests } = LIBRARY_PERMISSIONS;
  for (const libraryPermissions of [
    [requestGrant],
    [{ libraryId: "library-a", permissions: [autoApproveRequests] }],
    [{ libraryId: "library-a", permissions: [request, autoApproveRequests] }],
    [
      requestGrant,
      { libraryId: "library-b", permissions: [autoApproveRequests] },
      { libraryId: "library-c", permissions: [] },
    ],
  ]) {
    assert.equal(
      isRequestOnlyUser({ appPermissions: [], libraryPermissions }),
      true,
    );
  }
});

test("a user without a request grant is not request-only", () => {
  assert.equal(isRequestOnlyUser(null), false);
  assert.equal(isRequestOnlyUser(undefined), false);
  assert.equal(
    isRequestOnlyUser({ appPermissions: [], libraryPermissions: [] }),
    false,
  );
  assert.equal(
    isRequestOnlyUser({
      appPermissions: [],
      libraryPermissions: [{ libraryId: "library-a", permissions: [] }],
    }),
    false,
  );
});

test("any app permission keeps the full experience", () => {
  for (const permission of Object.values(APP_PERMISSIONS)) {
    assert.equal(
      isRequestOnlyUser({
        appPermissions: [permission],
        libraryPermissions: [requestGrant],
      }),
      false,
      permission,
    );
  }
});

test("any other library permission, on any library, keeps the full experience", () => {
  const { request, autoApproveRequests } = LIBRARY_PERMISSIONS;
  for (const permission of Object.values(LIBRARY_PERMISSIONS)) {
    if (permission === request || permission === autoApproveRequests) continue;
    assert.equal(
      isRequestOnlyUser({
        appPermissions: [],
        libraryPermissions: [
          { libraryId: "library-a", permissions: [request, permission] },
        ],
      }),
      false,
      permission,
    );
    assert.equal(
      isRequestOnlyUser({
        appPermissions: [],
        libraryPermissions: [
          requestGrant,
          { libraryId: "library-b", permissions: [permission] },
        ],
      }),
      false,
      permission,
    );
  }
});

test("normalizeJwtPermissionClaims restores camelCase JWT permissions", () => {
  const user = normalizeJwtPermissionClaims(
    [
      "manageUsers",
      "MANAGE_PERMISSIONS",
      "manageSystemSettings",
      "manageCatalogSettings",
      "manageUsers",
      "futurePermission",
    ],
    [
      {
        libraryId: " library-primary ",
        permissions: ["view", "MANAGE_TITLES", "futureLibraryPermission"],
      },
      {
        libraryId: "library-primary",
        permissions: ["resolveImports", "manageLibrary"],
      },
      {
        libraryId: "library-secondary",
        permissions: ["request", "autoApproveRequests"],
      },
    ],
  );

  assert.deepEqual(user, {
    appPermissions: [
      APP_PERMISSIONS.manageUsers,
      APP_PERMISSIONS.managePermissions,
      APP_PERMISSIONS.manageSystemSettings,
      APP_PERMISSIONS.manageCatalogSettings,
    ],
    libraryPermissions: [
      {
        libraryId: "library-primary",
        permissions: [
          LIBRARY_PERMISSIONS.view,
          LIBRARY_PERMISSIONS.manageTitles,
          LIBRARY_PERMISSIONS.resolveImports,
          LIBRARY_PERMISSIONS.manageLibrary,
        ],
      },
      {
        libraryId: "library-secondary",
        permissions: [
          LIBRARY_PERMISSIONS.request,
          LIBRARY_PERMISSIONS.autoApproveRequests,
        ],
      },
    ],
  });
  assert.equal(hasAppPermission(user, APP_PERMISSIONS.manageUsers), true);
  assert.equal(
    hasLibraryPermission(
      user,
      "library-primary",
      LIBRARY_PERMISSIONS.manageTitles,
    ),
    true,
  );
});

test("normalizeJwtPermissionClaims discards malformed and unknown claims", () => {
  const user = normalizeJwtPermissionClaims(
    [null, "", "not-a-permission"],
    [
      null,
      { libraryId: "", permissions: ["view"] },
      { libraryId: 42, permissions: ["manageTitles"] },
      { libraryId: "library-primary", permissions: [null, "unknown"] },
    ],
  );

  assert.deepEqual(user, {
    appPermissions: [],
    libraryPermissions: [{ libraryId: "library-primary", permissions: [] }],
  });
});

test("administrator fallback yields to explicit library grants", () => {
  const admin = normalizeJwtPermissionClaims(
    ["managePermissions"],
    [{ libraryId: "library-primary", permissions: ["view"] }],
  );

  assert.equal(
    hasLibraryPermission(
      admin,
      "library-created-later",
      LIBRARY_PERMISSIONS.manageTitles,
    ),
    true,
  );
  assert.equal(
    hasLibraryPermission(
      admin,
      "library-primary",
      LIBRARY_PERMISSIONS.manageLibrary,
    ),
    false,
  );
  assert.equal(
    hasAnyLibraryPermission(admin, LIBRARY_PERMISSIONS.resolveImports),
    true,
  );
  assert.equal(
    hasAnyLibraryPermission(admin, LIBRARY_PERMISSIONS.request),
    false,
  );
  assert.equal(
    hasLibraryPermission(admin, null, LIBRARY_PERMISSIONS.view),
    false,
  );
  assert.equal(
    hasLibraryPermission(null, "library-primary", LIBRARY_PERMISSIONS.view),
    false,
  );
});

test("administrator request grants remain strictly requestable", () => {
  const admin = normalizeJwtPermissionClaims(
    ["managePermissions"],
    [{ libraryId: "library-requestable", permissions: ["request"] }],
  );

  assert.equal(
    hasLibraryPermission(
      admin,
      "library-created-later",
      LIBRARY_PERMISSIONS.request,
    ),
    false,
  );
  assert.equal(
    hasLibraryPermission(
      admin,
      "library-requestable",
      LIBRARY_PERMISSIONS.request,
    ),
    true,
  );
  assert.equal(
    hasAnyLibraryPermission(admin, LIBRARY_PERMISSIONS.request),
    true,
  );
});

test("non-administrators only hold explicitly granted library permissions", () => {
  const user = normalizeJwtPermissionClaims(
    ["manageCatalogSettings"],
    [{ libraryId: "library-primary", permissions: ["view"] }],
  );

  assert.equal(
    hasLibraryPermission(
      user,
      "library-created-later",
      LIBRARY_PERMISSIONS.view,
    ),
    false,
  );
  assert.equal(
    hasLibraryPermission(
      user,
      "library-primary",
      LIBRARY_PERMISSIONS.manageTitles,
    ),
    false,
  );
  assert.equal(
    hasAnyLibraryPermission(user, LIBRARY_PERMISSIONS.manageTitles),
    false,
  );
});

// Discovery and search offer the add-to-catalog flow on Manage Titles and the
// request dialog on Request. An Auto-Approve holder must land on the request
// dialog so their approval is a recorded request, not a bare title add.
test("an Auto-Approve Requests grant routes to requesting, not adding", () => {
  const user = normalizeJwtPermissionClaims(
    [],
    [
      {
        libraryId: "library-primary",
        // The stored form: Auto-Approve strips the Request bit it implies.
        permissions: normalizeLibraryPermissionsForStorage([
          LIBRARY_PERMISSIONS.view,
          LIBRARY_PERMISSIONS.request,
          LIBRARY_PERMISSIONS.autoApproveRequests,
        ]),
      },
    ],
  );

  assert.equal(
    hasAnyLibraryPermission(user, LIBRARY_PERMISSIONS.request),
    true,
  );
  assert.equal(
    hasLibraryPermission(
      user,
      "library-primary",
      LIBRARY_PERMISSIONS.autoApproveRequests,
    ),
    true,
  );
  assert.equal(
    hasAnyLibraryPermission(user, LIBRARY_PERMISSIONS.manageTitles),
    false,
  );
});

test("Manage Titles shadows the request pair and Manage Subtitles", () => {
  const expanded = libraryPermissionsWithRequestShadowing([
    LIBRARY_PERMISSIONS.view,
    LIBRARY_PERMISSIONS.manageTitles,
  ]);

  assert.equal(expanded.includes(LIBRARY_PERMISSIONS.request), true);
  assert.equal(
    expanded.includes(LIBRARY_PERMISSIONS.autoApproveRequests),
    true,
  );
  assert.equal(expanded.includes(LIBRARY_PERMISSIONS.manageSubtitles), true);

  // Auto-Approve Requests shadows only Request; it says nothing about subtitles.
  const autoApprove = libraryPermissionsWithRequestShadowing([
    LIBRARY_PERMISSIONS.autoApproveRequests,
  ]);
  assert.equal(autoApprove.includes(LIBRARY_PERMISSIONS.request), true);
  assert.equal(
    autoApprove.includes(LIBRARY_PERMISSIONS.manageSubtitles),
    false,
  );

  // An explicit Manage Subtitles grant stands on its own and widens nothing.
  const explicitOnly = libraryPermissionsWithRequestShadowing([
    LIBRARY_PERMISSIONS.view,
    LIBRARY_PERMISSIONS.manageSubtitles,
  ]);
  assert.deepEqual(
    explicitOnly.sort(),
    [LIBRARY_PERMISSIONS.manageSubtitles, LIBRARY_PERMISSIONS.view].sort(),
  );
});

test("storage normalization strips every shadowed permission", () => {
  assert.deepEqual(
    normalizeLibraryPermissionsForStorage([
      LIBRARY_PERMISSIONS.view,
      LIBRARY_PERMISSIONS.manageTitles,
      LIBRARY_PERMISSIONS.request,
      LIBRARY_PERMISSIONS.autoApproveRequests,
      LIBRARY_PERMISSIONS.manageSubtitles,
    ]),
    [LIBRARY_PERMISSIONS.manageTitles],
  );

  // Without Manage Titles the subtitle grant is stored as itself.
  assert.deepEqual(
    normalizeLibraryPermissionsForStorage([
      LIBRARY_PERMISSIONS.view,
      LIBRARY_PERMISSIONS.manageSubtitles,
    ]).sort(),
    [LIBRARY_PERMISSIONS.manageSubtitles, LIBRARY_PERMISSIONS.view].sort(),
  );

  assert.deepEqual(
    normalizeLibraryPermissionsForStorage([
      LIBRARY_PERMISSIONS.autoApproveRequests,
      LIBRARY_PERMISSIONS.request,
    ]),
    [LIBRARY_PERMISSIONS.autoApproveRequests],
  );
});

test("the shadow tooltip names Manage Titles for Manage Subtitles", () => {
  assert.equal(
    libraryPermissionShadowSource(
      [LIBRARY_PERMISSIONS.manageTitles],
      LIBRARY_PERMISSIONS.manageSubtitles,
    ),
    LIBRARY_PERMISSIONS.manageTitles,
  );
  assert.equal(
    libraryPermissionShadowSource(
      [LIBRARY_PERMISSIONS.manageTitles],
      LIBRARY_PERMISSIONS.request,
    ),
    LIBRARY_PERMISSIONS.manageTitles,
  );
  assert.equal(
    libraryPermissionShadowSource(
      [LIBRARY_PERMISSIONS.autoApproveRequests],
      LIBRARY_PERMISSIONS.request,
    ),
    LIBRARY_PERMISSIONS.autoApproveRequests,
  );
  // An explicitly ticked box is not shadowed by anything.
  assert.equal(
    libraryPermissionShadowSource(
      [LIBRARY_PERMISSIONS.manageSubtitles],
      LIBRARY_PERMISSIONS.manageSubtitles,
    ),
    null,
  );
  assert.equal(
    libraryPermissionShadowSource(
      [LIBRARY_PERMISSIONS.autoApproveRequests],
      LIBRARY_PERMISSIONS.manageSubtitles,
    ),
    null,
  );
});

test("Manage Titles implies View, and a shadowed grant saves unchanged", () => {
  const titleManager = normalizeJwtPermissionClaims(
    [],
    [{ libraryId: "library-primary", permissions: ["manageTitles"] }],
  );
  assert.equal(
    hasLibraryPermission(
      titleManager,
      "library-primary",
      LIBRARY_PERMISSIONS.view,
    ),
    true,
  );
  assert.equal(
    hasAnyLibraryPermission(titleManager, LIBRARY_PERMISSIONS.view),
    true,
  );
  assert.equal(
    hasLibraryPermission(
      titleManager,
      "library-other",
      LIBRARY_PERMISSIONS.view,
    ),
    false,
  );
  assert.equal(
    libraryPermissionShadowSource(
      [LIBRARY_PERMISSIONS.manageTitles],
      LIBRARY_PERMISSIONS.view,
    ),
    LIBRARY_PERMISSIONS.manageTitles,
  );
  // What the API sends for a stored [Manage Titles] saves back unchanged.
  assert.deepEqual(
    normalizeLibraryPermissionsForStorage(
      libraryPermissionsWithRequestShadowing([
        LIBRARY_PERMISSIONS.manageTitles,
      ]),
    ),
    [LIBRARY_PERMISSIONS.manageTitles],
  );
  assert.deepEqual(
    normalizeLibraryPermissionsForStorage([LIBRARY_PERMISSIONS.view]),
    [LIBRARY_PERMISSIONS.view],
  );

  // Resolve Imports alone still does not grant View.
  const resolver = normalizeJwtPermissionClaims(
    [],
    [{ libraryId: "library-primary", permissions: ["resolveImports"] }],
  );
  assert.equal(
    hasAnyLibraryPermission(resolver, LIBRARY_PERMISSIONS.view),
    false,
  );
});

test("a Manage Titles holder passes the Manage Subtitles gate", () => {
  const titleManager = normalizeJwtPermissionClaims(
    [],
    [{ libraryId: "library-primary", permissions: ["view", "manageTitles"] }],
  );
  const subtitleManager = normalizeJwtPermissionClaims(
    [],
    [
      {
        libraryId: "library-primary",
        permissions: ["view", "manageSubtitles"],
      },
    ],
  );
  const viewer = normalizeJwtPermissionClaims(
    [],
    [{ libraryId: "library-primary", permissions: ["view"] }],
  );

  for (const user of [titleManager, subtitleManager]) {
    assert.equal(
      hasLibraryPermission(
        user,
        "library-primary",
        LIBRARY_PERMISSIONS.manageSubtitles,
      ),
      true,
    );
    assert.equal(
      hasAnyLibraryPermission(user, LIBRARY_PERMISSIONS.manageSubtitles),
      true,
    );
    // The grant does not cross libraries.
    assert.equal(
      hasLibraryPermission(
        user,
        "library-secondary",
        LIBRARY_PERMISSIONS.manageSubtitles,
      ),
      false,
    );
  }

  assert.equal(
    hasLibraryPermission(
      viewer,
      "library-primary",
      LIBRARY_PERMISSIONS.manageSubtitles,
    ),
    false,
  );
  assert.equal(
    hasAnyLibraryPermission(viewer, LIBRARY_PERMISSIONS.manageSubtitles),
    false,
  );
  // Manage Subtitles is narrow: it never widens into title management.
  assert.equal(
    hasLibraryPermission(
      subtitleManager,
      "library-primary",
      LIBRARY_PERMISSIONS.manageTitles,
    ),
    false,
  );

  // The administrator fallback covers libraries without an explicit grant.
  const admin = normalizeJwtPermissionClaims(["managePermissions"], []);
  assert.equal(
    hasLibraryPermission(
      admin,
      "library-created-later",
      LIBRARY_PERMISSIONS.manageSubtitles,
    ),
    true,
  );
});

test("the catalog-settings override reaches subtitles in every library", () => {
  const catalogAdmin = normalizeJwtPermissionClaims(
    ["manageCatalogSettings"],
    [],
  );
  const catalogAdminWithViewGrant = normalizeJwtPermissionClaims(
    ["manageCatalogSettings"],
    [{ libraryId: "library-primary", permissions: ["view"] }],
  );
  const permissionsAdmin = normalizeJwtPermissionClaims(
    ["managePermissions"],
    [],
  );
  const viewer = normalizeJwtPermissionClaims(
    [],
    [{ libraryId: "library-primary", permissions: ["view"] }],
  );

  // Mirrors `effective_library_permission`: the catalog-settings app
  // permission overrides the library grant, whether it is absent or View-only.
  assert.equal(
    canManageLibrarySubtitles(catalogAdmin, "library-primary"),
    true,
  );
  assert.equal(
    canManageLibrarySubtitles(catalogAdminWithViewGrant, "library-primary"),
    true,
  );
  assert.equal(
    canManageLibrarySubtitles(permissionsAdmin, "library-primary"),
    true,
  );
  assert.equal(canManageLibrarySubtitles(viewer, "library-primary"), false);
  // No library, no grant to check, and no override to fall back on.
  assert.equal(canManageLibrarySubtitles(viewer, null), false);

  // `hasLibraryPermission` itself stays narrow: it knows nothing of the
  // catalog-settings override.
  assert.equal(
    hasLibraryPermission(
      catalogAdminWithViewGrant,
      "library-primary",
      LIBRARY_PERMISSIONS.manageSubtitles,
    ),
    false,
  );
});

test("privileged library access mirrors the server predicate", () => {
  const grant = (...permissions: string[]) =>
    normalizeJwtPermissionClaims(
      [],
      [{ libraryId: "library-movies", permissions }],
    );
  const viewer = grant(LIBRARY_PERMISSIONS.view);
  const subtitleManager = grant(
    LIBRARY_PERMISSIONS.view,
    LIBRARY_PERMISSIONS.manageSubtitles,
  );
  const resolver = grant(
    LIBRARY_PERMISSIONS.view,
    LIBRARY_PERMISSIONS.resolveImports,
  );
  const titleManager = grant(
    LIBRARY_PERMISSIONS.view,
    LIBRARY_PERMISSIONS.manageTitles,
  );
  const libraryManager = grant(
    LIBRARY_PERMISSIONS.view,
    LIBRARY_PERMISSIONS.manageLibrary,
  );
  const catalogAdmin = normalizeJwtPermissionClaims(
    [APP_PERMISSIONS.manageCatalogSettings],
    [{ libraryId: "library-movies", permissions: [LIBRARY_PERMISSIONS.view] }],
  );
  const systemAdmin = normalizeJwtPermissionClaims(
    [APP_PERMISSIONS.manageSystemSettings],
    [],
  );

  for (const user of [viewer, subtitleManager, resolver]) {
    assert.equal(hasPrivilegedLibraryAccess(user, "library-movies"), false);
    assert.equal(hasAnyPrivilegedLibraryAccess(user), false);
    assert.equal(hasPrivilegedTitleAccess(user, null), false);
  }
  for (const user of [titleManager, libraryManager]) {
    assert.equal(hasPrivilegedLibraryAccess(user, "library-movies"), true);
    assert.equal(hasPrivilegedLibraryAccess(user, "library-series"), false);
    assert.equal(hasAnyPrivilegedLibraryAccess(user), true);
    assert.equal(hasPrivilegedTitleAccess(user, null), true);
    assert.equal(hasPrivilegedTitleAccess(user, "library-series"), false);
  }
  for (const user of [catalogAdmin, systemAdmin]) {
    assert.equal(hasPrivilegedLibraryAccess(user, "library-movies"), true);
    assert.equal(hasPrivilegedLibraryAccess(user, "library-series"), true);
    assert.equal(hasAnyPrivilegedLibraryAccess(user), true);
  }
  assert.equal(hasPrivilegedLibraryAccess(null, "library-movies"), false);
});

test("quality profiles are read by those who manage or request, not by viewers", () => {
  const library = (permission: string) =>
    normalizeJwtPermissionClaims(
      [],
      [{ libraryId: "library-movies", permissions: ["view", permission] }],
    );
  for (const permission of [
    "manageTitles",
    "manageLibrary",
    "request",
    "autoApproveRequests",
  ]) {
    assert.equal(canViewQualityProfiles(library(permission)), true, permission);
  }
  for (const permission of ["view", "resolveImports", "manageSubtitles"]) {
    assert.equal(
      canViewQualityProfiles(library(permission)),
      false,
      permission,
    );
  }
  for (const permission of ["manageCatalogSettings", "manageLists"]) {
    assert.equal(
      canViewQualityProfiles(normalizeJwtPermissionClaims([permission], [])),
      true,
      permission,
    );
  }
  for (const permission of ["manageSystemSettings", "manageUsers"]) {
    assert.equal(
      canViewQualityProfiles(normalizeJwtPermissionClaims([permission], [])),
      false,
      permission,
    );
  }
  assert.equal(canViewQualityProfiles(null), false);
});

test("a facet's settings pages follow Manage Catalog Settings, not System Settings", () => {
  const systemOnly = normalizeJwtPermissionClaims(["manageSystemSettings"], []);
  assert.equal(canManageCatalogSettingsPages(systemOnly), false);
  assert.equal(canManageLibrarySettingsPage(systemOnly), false);

  const catalog = normalizeJwtPermissionClaims(["manageCatalogSettings"], []);
  assert.equal(canManageCatalogSettingsPages(catalog), true);
  assert.equal(canManageLibrarySettingsPage(catalog), true);

  // A library manager opens only the library page, and so does a System
  // Settings holder who also manages a library.
  const libraryManager = normalizeJwtPermissionClaims(
    ["manageSystemSettings"],
    [{ libraryId: "library-primary", permissions: ["manageLibrary"] }],
  );
  assert.equal(canManageCatalogSettingsPages(libraryManager), false);
  assert.equal(canManageLibrarySettingsPage(libraryManager), true);
});

test("a title manager can report a file wherever a requester can", () => {
  const member = (permissions: string[]) =>
    normalizeJwtPermissionClaims(
      [],
      [{ libraryId: "library-primary", permissions }],
    );

  assert.equal(
    canReportMediaIssue(member(["view", "request"]), "library-primary"),
    true,
  );
  assert.equal(
    canReportMediaIssue(member(["view", "manageTitles"]), "library-primary"),
    true,
  );
  assert.equal(canReportMediaIssue(member(["view"]), "library-primary"), false);
  assert.equal(
    canReportMediaIssue(member(["view", "manageTitles"]), "library-other"),
    false,
  );
});
