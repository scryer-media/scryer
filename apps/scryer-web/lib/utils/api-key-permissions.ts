import {
  APP_PERMISSIONS,
  normalizeLibraryPermissionsForStorage,
  type PermissionUser,
} from "./permissions.ts";

/** App permissions no API key may hold, whoever owns it. */
export const NEVER_ON_A_KEY: readonly string[] = [
  APP_PERMISSIONS.manageUsers,
  APP_PERMISSIONS.managePermissions,
];

/** What a key editor holds while the owner picks. */
export type ApiKeyPermissionDraft = {
  appPermissions: string[];
  allLibrariesPermissions: string[];
  libraryPermissions: Record<string, string[]>;
};

export type ApiKeyPermissionsInput = {
  appPermissions: string[];
  allLibrariesPermissions: string[];
  libraryPermissions: { libraryId: string; permissions: string[] }[];
};

export function emptyApiKeyPermissionDraft(): ApiKeyPermissionDraft {
  return {
    appPermissions: [],
    allLibrariesPermissions: [],
    libraryPermissions: {},
  };
}

/** The app permissions the owner may give a key. */
export function offeredAppPermissions(owner: PermissionUser): string[] {
  return owner.appPermissions.filter(
    (permission) => !NEVER_ON_A_KEY.includes(permission),
  );
}

/** The libraries the owner holds any permission on. */
export function ownerLibraryIds(owner: PermissionUser): Set<string> {
  return new Set(
    owner.libraryPermissions
      .filter((grant) => grant.permissions.length > 0)
      .map((grant) => grant.libraryId),
  );
}

/** Everything the owner may give a key, as the "select everything" choice. */
export function everythingOffered(
  owner: PermissionUser,
): ApiKeyPermissionDraft {
  return {
    appPermissions: offeredAppPermissions(owner),
    allLibrariesPermissions: [],
    libraryPermissions: Object.fromEntries(
      owner.libraryPermissions
        .filter((grant) => grant.permissions.length > 0)
        .map((grant) => [
          grant.libraryId,
          normalizeLibraryPermissionsForStorage([...grant.permissions]),
        ]),
    ),
  };
}

/** A key's permissions as the server reports them, ready to edit. */
export function draftFromApiKey(key: {
  appPermissions: string[];
  allLibrariesPermissions: string[];
  libraryPermissions: { libraryId: string; permissions: string[] }[];
}): ApiKeyPermissionDraft {
  return {
    appPermissions: [...key.appPermissions],
    allLibrariesPermissions: normalizeLibraryPermissionsForStorage(
      key.allLibrariesPermissions,
    ),
    libraryPermissions: Object.fromEntries(
      key.libraryPermissions.map((grant) => [
        grant.libraryId,
        normalizeLibraryPermissionsForStorage(grant.permissions),
      ]),
    ),
  };
}

/** The draft as the API takes it: libraries with nothing chosen are left out. */
export function apiKeyPermissionsInput(
  draft: ApiKeyPermissionDraft,
): ApiKeyPermissionsInput {
  return {
    appPermissions: [...draft.appPermissions],
    allLibrariesPermissions: normalizeLibraryPermissionsForStorage(
      draft.allLibrariesPermissions,
    ),
    libraryPermissions: Object.entries(draft.libraryPermissions)
      .filter(([, permissions]) => permissions.length > 0)
      .map(([libraryId, permissions]) => ({
        libraryId,
        permissions: normalizeLibraryPermissionsForStorage(permissions),
      })),
  };
}

/** Whether the draft gives the key anything at all. */
export function draftGivesAnything(draft: ApiKeyPermissionDraft): boolean {
  return (
    draft.appPermissions.length > 0 ||
    draft.allLibrariesPermissions.length > 0 ||
    Object.values(draft.libraryPermissions).some(
      (permissions) => permissions.length > 0,
    )
  );
}
