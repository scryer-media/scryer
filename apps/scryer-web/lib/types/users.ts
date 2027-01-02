import type { ExternalAccountProvider } from "./settings";

export type UserAccountKind = "LOCAL" | "EXTERNAL_AUTO_PROVISIONED";

export type UserRecord = {
  id: string;
  username: string;
  loginEnabled: boolean;
  isDefaultAdmin: boolean;
  hasPassword: boolean;
  passwordChangeRequired: boolean;
  hasMfa: boolean;
  hasPasskey: boolean;
  accountKind: UserAccountKind;
  /** Media servers with an active, verified link; only Known users loads it. */
  linkedMediaServers?: ExternalAccountProvider[];
  appPermissions: string[];
  libraryPermissions: {
    libraryId: string;
    permissions: string[];
  }[];
  /** The user's groups, one entry per group and source; only the user
   *  editor loads it. */
  groups?: UserGroupMembership[];
};

export type GroupMembershipSourceKind = "MANUAL" | "OIDC";

export type UserGroupMembership = {
  groupId: string;
  groupName: string;
  source: { kind: GroupMembershipSourceKind };
  /** The group with its permissions, when the query asks for it; null if
   *  it was deleted meanwhile. */
  group?: PermissionGroupGrants | null;
};

export type LibraryPermissionGrant = {
  libraryId: string;
  permissions: string[];
};

export type PermissionGroupRecord = {
  id: string;
  name: string;
  description: string;
  appPermissions: string[];
  allLibrariesPermissions: string[];
  libraryPermissions: LibraryPermissionGrant[];
};

/** A group's name and what it grants. */
export type PermissionGroupGrants = Omit<PermissionGroupRecord, "description">;

export type PermissionGroupListEntry = {
  memberCount: number;
  group: PermissionGroupRecord;
};

export type PermissionGroupMember = {
  userId: string;
  username: string;
  sources: { kind: GroupMembershipSourceKind }[];
};

export type PermissionSourceGrant = {
  appPermission: string | null;
  libraryPermission: string | null;
  libraryId: string | null;
  /** A source with no group is the user's own account. */
  sources: { groupId: string | null; groupName: string | null }[];
};
