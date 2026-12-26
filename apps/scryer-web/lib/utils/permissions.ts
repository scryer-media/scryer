export const APP_PERMISSIONS = {
  manageUsers: "MANAGE_USERS",
  managePermissions: "MANAGE_PERMISSIONS",
  manageSystemSettings: "MANAGE_SYSTEM_SETTINGS",
  manageCatalogSettings: "MANAGE_CATALOG_SETTINGS",
  manageLists: "MANAGE_LISTS",
} as const;

export const LIBRARY_PERMISSIONS = {
  view: "VIEW",
  manageTitles: "MANAGE_TITLES",
  resolveImports: "RESOLVE_IMPORTS",
  manageLibrary: "MANAGE_LIBRARY",
  request: "REQUEST",
  autoApproveRequests: "AUTO_APPROVE_REQUESTS",
  manageSubtitles: "MANAGE_SUBTITLES",
} as const;

/**
 * Stable DOM-id tokens for permission values. Test hooks keep the historical
 * camelCase tokens (the map keys) even though wire values are SCREAMING_SNAKE.
 */
export const PERMISSION_ID_TOKENS: Record<string, string> = Object.fromEntries(
  [
    ...Object.entries(APP_PERMISSIONS),
    ...Object.entries(LIBRARY_PERMISSIONS),
  ].map(([key, value]) => [value, key]),
);

export function permissionIdToken(value: string): string {
  return PERMISSION_ID_TOKENS[value] ?? value.toLowerCase();
}

export type AppPermission =
  (typeof APP_PERMISSIONS)[keyof typeof APP_PERMISSIONS];
export type LibraryPermission =
  (typeof LIBRARY_PERMISSIONS)[keyof typeof LIBRARY_PERMISSIONS];

export type LibraryPermissionGrant = {
  libraryId: string;
  permissions: LibraryPermission[];
};

export type PermissionUser = {
  appPermissions: AppPermission[];
  libraryPermissions: LibraryPermissionGrant[];
};

/** The library permissions a request-only user may hold. */
const REQUESTER_LIBRARY_PERMISSIONS: ReadonlySet<LibraryPermission> = new Set([
  LIBRARY_PERMISSIONS.request,
  LIBRARY_PERMISSIONS.autoApproveRequests,
]);

/**
 * Whether this user can request media and do nothing else: no app permission,
 * a request grant (with or without auto-approval) on at least one library, and
 * no other permission on any library.
 *
 * These users get the discovery-first interface. This chooses a presentation
 * only. It grants and removes no access; every other permission check still
 * applies on its own.
 */
export function isRequestOnlyUser(
  user: PermissionUser | null | undefined,
): boolean {
  if (!user || user.appPermissions.length > 0) {
    return false;
  }
  const permissions = user.libraryPermissions.flatMap(
    (grant) => grant.permissions,
  );
  return (
    permissions.length > 0 &&
    permissions.every((permission) =>
      REQUESTER_LIBRARY_PERMISSIONS.has(permission),
    )
  );
}

type RawLibraryPermissionGrant = {
  libraryId?: unknown;
  permissions?: readonly unknown[] | null;
};

const APP_PERMISSION_VALUES = new Set<string>(Object.values(APP_PERMISSIONS));
const LIBRARY_PERMISSION_VALUES = new Set<string>(
  Object.values(LIBRARY_PERMISSIONS),
);

function normalizePermissionClaim(value: unknown): string | null {
  if (typeof value !== "string") {
    return null;
  }

  const normalized = value
    .trim()
    .replace(/([a-z0-9])([A-Z])/g, "$1_$2")
    .toUpperCase();
  return normalized || null;
}

function normalizePermissionList<T extends string>(
  values: readonly unknown[] | null | undefined,
  knownValues: ReadonlySet<string>,
): T[] {
  const permissions = new Set<T>();
  for (const value of values ?? []) {
    const normalized = normalizePermissionClaim(value);
    if (normalized && knownValues.has(normalized)) {
      permissions.add(normalized as T);
    }
  }
  return Array.from(permissions);
}

export function normalizeJwtPermissionClaims(
  appPermissions: readonly unknown[] | null | undefined,
  libraryPermissions:
    ReadonlyArray<RawLibraryPermissionGrant | null> | null | undefined,
): PermissionUser {
  const grantsByLibrary = new Map<string, Set<LibraryPermission>>();

  for (const grant of libraryPermissions ?? []) {
    if (!grant || typeof grant.libraryId !== "string") {
      continue;
    }

    const libraryId = grant.libraryId.trim();
    if (!libraryId) {
      continue;
    }

    const permissions = normalizePermissionList<LibraryPermission>(
      grant.permissions,
      LIBRARY_PERMISSION_VALUES,
    );
    const combined =
      grantsByLibrary.get(libraryId) ?? new Set<LibraryPermission>();
    for (const permission of permissions) {
      combined.add(permission);
    }
    grantsByLibrary.set(libraryId, combined);
  }

  return {
    appPermissions: normalizePermissionList<AppPermission>(
      appPermissions,
      APP_PERMISSION_VALUES,
    ),
    libraryPermissions: Array.from(
      grantsByLibrary,
      ([libraryId, permissions]) => ({
        libraryId,
        permissions: Array.from(permissions),
      }),
    ),
  };
}

export function authorizationCacheSignature(
  user: PermissionUser | null | undefined,
): string {
  const appPermissions = Array.from(new Set(user?.appPermissions ?? []))
    .sort()
    .join(",");
  const libraryPermissions = (user?.libraryPermissions ?? [])
    .map((grant) => {
      const libraryId = grant.libraryId.trim();
      const permissions = Array.from(new Set(grant.permissions))
        .sort()
        .join(",");
      return `${libraryId}:${permissions}`;
    })
    .sort()
    .join("|");
  return `app=${appPermissions};libraries=${libraryPermissions}`;
}

export function hasAppPermission(
  user: PermissionUser | null | undefined,
  permission: AppPermission,
): boolean {
  return user?.appPermissions.includes(permission) === true;
}

export function hasAnyAppPermission(
  user: PermissionUser | null | undefined,
  permissions: AppPermission[],
): boolean {
  return permissions.some((permission) => hasAppPermission(user, permission));
}

const ADMIN_LIBRARY_PERMISSIONS = Object.values(LIBRARY_PERMISSIONS);

/**
 * Administrators (holders of MANAGE_PERMISSIONS) receive full permissions as
 * the fallback for libraries without an explicit grant. Explicit grants win,
 * matching the backend's `UserAuthorization::library_permissions` lookup.
 */
function isLibraryAdministrator(
  user: PermissionUser | null | undefined,
): boolean {
  return hasAppPermission(user, APP_PERMISSIONS.managePermissions);
}

export function hasLibraryPermission(
  user: PermissionUser | null | undefined,
  libraryId: string | null | undefined,
  permission: LibraryPermission,
): boolean {
  if (!user || !libraryId) {
    return false;
  }
  const explicitGrant = user.libraryPermissions.find(
    (grant) => grant.libraryId === libraryId,
  );
  if (explicitGrant) {
    return libraryPermissionMatches(explicitGrant.permissions, permission);
  }
  return (
    isLibraryAdministrator(user) &&
    libraryPermissionMatches(ADMIN_LIBRARY_PERMISSIONS, permission)
  );
}

/**
 * Mirror the server's rule for bad-file reports: reporting takes the access
 * requesting does, and Manage Titles holds it although the strict Request
 * check leaves a title manager out.
 */
export function canReportMediaIssue(
  user: PermissionUser | null | undefined,
  libraryId: string | null | undefined,
): boolean {
  return (
    hasLibraryPermission(user, libraryId, LIBRARY_PERMISSIONS.request) ||
    hasLibraryPermission(user, libraryId, LIBRARY_PERMISSIONS.manageTitles)
  );
}

/**
 * Mirror the server's `effective_library_permission` for Manage Subtitles: the
 * catalog-settings app permission overrides the library grant, so a catalog
 * administrator manages subtitles in every library even with no grant, or with
 * a View-only one. `hasLibraryPermission` deliberately stays narrow (it only
 * knows the MANAGE_PERMISSIONS administrator fallback); this helper adds the
 * one documented app-library override, exactly as
 * `permission_allows_app_library_override` does on the server.
 */
export function canManageLibrarySubtitles(
  user: PermissionUser | null | undefined,
  libraryId: string | null | undefined,
): boolean {
  return (
    hasLibraryPermission(
      user,
      libraryId,
      LIBRARY_PERMISSIONS.manageSubtitles,
    ) || hasAppPermission(user, APP_PERMISSIONS.manageCatalogSettings)
  );
}

/**
 * Mirror the server's privileged-library predicate
 * (`privileged_library_access`): where a library's media lives on disk, how it
 * was acquired, and its acquisition and download history are visible only to
 * an actor who manages its titles or the library itself, or who holds the
 * system-settings or catalog-settings app permission. A View-only grant sees
 * the catalog but none of that.
 */
export function hasPrivilegedLibraryAccess(
  user: PermissionUser | null | undefined,
  libraryId: string | null | undefined,
): boolean {
  return (
    hasAnyAppPermission(user, [
      APP_PERMISSIONS.manageSystemSettings,
      APP_PERMISSIONS.manageCatalogSettings,
    ]) ||
    hasLibraryPermission(user, libraryId, LIBRARY_PERMISSIONS.manageTitles) ||
    hasLibraryPermission(user, libraryId, LIBRARY_PERMISSIONS.manageLibrary)
  );
}

/** Whether the actor holds privileged access to at least one library. */
export function hasAnyPrivilegedLibraryAccess(
  user: PermissionUser | null | undefined,
): boolean {
  return (
    hasAnyAppPermission(user, [
      APP_PERMISSIONS.manageSystemSettings,
      APP_PERMISSIONS.manageCatalogSettings,
    ]) ||
    hasAnyLibraryPermission(user, LIBRARY_PERMISSIONS.manageTitles) ||
    hasAnyLibraryPermission(user, LIBRARY_PERMISSIONS.manageLibrary)
  );
}

/**
 * Privileged access for data scoped to one title. Before the title's library
 * is known, any privileged grant is enough to ask; the server still decides
 * per library.
 */
export function hasPrivilegedTitleAccess(
  user: PermissionUser | null | undefined,
  libraryId: string | null | undefined,
): boolean {
  return libraryId
    ? hasPrivilegedLibraryAccess(user, libraryId)
    : hasAnyPrivilegedLibraryAccess(user);
}

export function hasAnyLibraryPermission(
  user: PermissionUser | null | undefined,
  permission: LibraryPermission,
): boolean {
  return (
    (isLibraryAdministrator(user) &&
      libraryPermissionMatches(ADMIN_LIBRARY_PERMISSIONS, permission)) ||
    user?.libraryPermissions.some((grant) =>
      libraryPermissionMatches(grant.permissions, permission),
    ) === true
  );
}

/**
 * Mirror the server's rule for reading the quality profiles: whoever sets them
 * up, picks one for a title, library or list, or asks for one with a request.
 */
export function canViewQualityProfiles(
  user: PermissionUser | null | undefined,
): boolean {
  return (
    hasAnyAppPermission(user, [
      APP_PERMISSIONS.manageCatalogSettings,
      APP_PERMISSIONS.manageLists,
    ]) ||
    hasAnyLibraryPermission(user, LIBRARY_PERMISSIONS.manageTitles) ||
    hasAnyLibraryPermission(user, LIBRARY_PERMISSIONS.manageLibrary) ||
    hasAnyLibraryPermission(user, LIBRARY_PERMISSIONS.request)
  );
}

/**
 * A facet's catalog settings pages (general, quality, renaming, routing): the
 * server saves them only for Manage Catalog Settings, so System Settings
 * alone does not open them.
 */
export function canManageCatalogSettingsPages(
  user: PermissionUser | null | undefined,
): boolean {
  return hasAppPermission(user, APP_PERMISSIONS.manageCatalogSettings);
}

/**
 * A facet's library settings page: everything that opens the catalog
 * settings pages, or Manage Library on some library, which is what the
 * server's library edit checks.
 */
export function canManageLibrarySettingsPage(
  user: PermissionUser | null | undefined,
): boolean {
  return (
    canManageCatalogSettingsPages(user) ||
    hasAnyLibraryPermission(user, LIBRARY_PERMISSIONS.manageLibrary)
  );
}

/**
 * Expand a grant the way the server's `with_request_shadowing` does: Manage
 * Titles implies View, Auto-Approve Requests, Request, and Manage Subtitles,
 * and Auto-Approve Requests implies Request.
 */
export function libraryPermissionsWithRequestShadowing(
  values: string[],
): string[] {
  const next = new Set(values);
  if (next.has(LIBRARY_PERMISSIONS.manageTitles)) {
    next.add(LIBRARY_PERMISSIONS.view);
    next.add(LIBRARY_PERMISSIONS.autoApproveRequests);
    next.add(LIBRARY_PERMISSIONS.request);
    next.add(LIBRARY_PERMISSIONS.manageSubtitles);
  } else if (next.has(LIBRARY_PERMISSIONS.autoApproveRequests)) {
    next.add(LIBRARY_PERMISSIONS.request);
  }
  return Array.from(next);
}

/**
 * Strip shadowed bits before writing, mirroring `normalized_for_storage`. The
 * API sends shadowed grants, so a grant loaded and saved unchanged must come
 * back as the mask it was read from.
 */
export function normalizeLibraryPermissionsForStorage(
  values: string[],
): string[] {
  const next = new Set(values);
  if (next.has(LIBRARY_PERMISSIONS.manageTitles)) {
    next.delete(LIBRARY_PERMISSIONS.view);
    next.delete(LIBRARY_PERMISSIONS.autoApproveRequests);
    next.delete(LIBRARY_PERMISSIONS.request);
    next.delete(LIBRARY_PERMISSIONS.manageSubtitles);
  } else if (next.has(LIBRARY_PERMISSIONS.autoApproveRequests)) {
    next.delete(LIBRARY_PERMISSIONS.request);
  }
  return Array.from(next);
}

/** The explicit grant that already includes `permission`, or null. */
export function libraryPermissionShadowSource(
  explicitValues: string[],
  permission: string,
): LibraryPermission | null {
  const explicit = new Set(explicitValues);
  if (
    (permission === LIBRARY_PERMISSIONS.view ||
      permission === LIBRARY_PERMISSIONS.request ||
      permission === LIBRARY_PERMISSIONS.autoApproveRequests ||
      permission === LIBRARY_PERMISSIONS.manageSubtitles) &&
    explicit.has(LIBRARY_PERMISSIONS.manageTitles)
  ) {
    return LIBRARY_PERMISSIONS.manageTitles;
  }
  if (
    permission === LIBRARY_PERMISSIONS.request &&
    explicit.has(LIBRARY_PERMISSIONS.autoApproveRequests)
  ) {
    return LIBRARY_PERMISSIONS.autoApproveRequests;
  }
  return null;
}

function libraryPermissionMatches(
  values: LibraryPermission[],
  permission: LibraryPermission,
): boolean {
  const explicit = new Set<string>(values);
  switch (permission) {
    case LIBRARY_PERMISSIONS.request:
      return (
        !explicit.has(LIBRARY_PERMISSIONS.manageTitles) &&
        libraryPermissionsWithRequestShadowing(values).includes(permission)
      );
    case LIBRARY_PERMISSIONS.autoApproveRequests:
      return (
        !explicit.has(LIBRARY_PERMISSIONS.manageTitles) &&
        libraryPermissionsWithRequestShadowing(values).includes(permission)
      );
    // Unlike the request pair, View and Manage Subtitles are genuinely held by
    // a Manage Titles holder: the server answers `has_library_permission` for
    // them through the same shadow, so the UI must agree or a title manager
    // sees no entry for something the server would let them do.
    case LIBRARY_PERMISSIONS.view:
    case LIBRARY_PERMISSIONS.manageSubtitles:
      return libraryPermissionsWithRequestShadowing(values).includes(
        permission,
      );
    default:
      return explicit.has(permission);
  }
}
