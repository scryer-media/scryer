import type {
  LibraryPermissionGrant,
  PermissionGroupGrants,
  PermissionSourceGrant,
} from "../types/users.ts";
import {
  APP_PERMISSIONS,
  LIBRARY_PERMISSIONS,
  libraryPermissionsWithRequestShadowing,
} from "./permissions.ts";

type PermissionHolder = {
  appPermissions: string[];
  libraryPermissions: LibraryPermissionGrant[];
};

const EVERY_LIBRARY_PERMISSION = Object.values(LIBRARY_PERMISSIONS);

/** What a holder grants on every library it has no row for: everything when
 *  it grants Manage Permissions, as the server counts it. */
function everywhere(holder: PermissionHolder, allLibraries: string[]) {
  return new Set(
    holder.appPermissions.includes(APP_PERMISSIONS.managePermissions)
      ? EVERY_LIBRARY_PERMISSION
      : libraryPermissionsWithRequestShadowing(allLibraries),
  );
}

function libraryRow(holder: PermissionHolder, libraryId: string) {
  const row = holder.libraryPermissions.find(
    (grant) => grant.libraryId === libraryId,
  );
  return row ? libraryPermissionsWithRequestShadowing(row.permissions) : null;
}

/**
 * Each permission a user holds and where it comes from: their own account,
 * which of `groups` grant it, or both. `own` is what the account stores;
 * `groups` are the user's groups. A user's own row for a library replaces
 * what they hold on every library; a group adds to it.
 */
export function permissionSources(
  own: PermissionHolder,
  groups: PermissionGroupGrants[],
): PermissionSourceGrant[] {
  const ownSource = { groupId: null, groupName: null };
  const groupSource = (group: PermissionGroupGrants) => ({
    groupId: group.id,
    groupName: group.name,
  });
  const grants: PermissionSourceGrant[] = [];

  for (const permission of Object.values(APP_PERMISSIONS)) {
    const sources = [
      ...(own.appPermissions.includes(permission) ? [ownSource] : []),
      ...groups
        .filter((group) => group.appPermissions.includes(permission))
        .map(groupSource),
    ];
    if (sources.length > 0) {
      grants.push({
        appPermission: permission,
        libraryPermission: null,
        libraryId: null,
        sources,
      });
    }
  }

  const ownEverywhere = everywhere(own, []);
  const groupEverywhere = new Map(
    groups.map((group) => [
      group.id,
      everywhere(group, group.allLibrariesPermissions),
    ]),
  );
  const pushLibrary = (
    libraryId: string | null,
    ownHas: Set<string>,
    groupHas: (group: PermissionGroupGrants) => Set<string>,
  ) => {
    for (const permission of EVERY_LIBRARY_PERMISSION) {
      const sources = [
        ...(ownHas.has(permission) ? [ownSource] : []),
        ...groups
          .filter((group) => groupHas(group).has(permission))
          .map(groupSource),
      ];
      if (sources.length > 0) {
        grants.push({
          appPermission: null,
          libraryPermission: permission,
          libraryId,
          sources,
        });
      }
    }
  };

  pushLibrary(null, ownEverywhere, (group) => groupEverywhere.get(group.id)!);
  const libraryIds = [
    ...new Set(
      [own, ...groups].flatMap((holder) =>
        holder.libraryPermissions.map((grant) => grant.libraryId),
      ),
    ),
  ].sort();
  for (const libraryId of libraryIds) {
    pushLibrary(
      libraryId,
      new Set(libraryRow(own, libraryId) ?? ownEverywhere),
      (group) =>
        new Set([
          ...groupEverywhere.get(group.id)!,
          ...(libraryRow(group, libraryId) ?? []),
        ]),
    );
  }
  return grants;
}
