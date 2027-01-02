import test from "node:test";
import assert from "node:assert/strict";

import type { PermissionGroupRecord } from "../types/users.ts";
import { permissionSources } from "./permission-sources.ts";

function group(
  id: string,
  fields: Partial<PermissionGroupRecord> = {},
): PermissionGroupRecord {
  return {
    id,
    name: id.toUpperCase(),
    description: "",
    appPermissions: [],
    allLibrariesPermissions: [],
    libraryPermissions: [],
    ...fields,
  };
}

function sourcesOf(
  grants: ReturnType<typeof permissionSources>,
  permission: string,
  libraryId: string | null = null,
) {
  const grant = grants.find(
    (entry) =>
      (entry.appPermission ?? entry.libraryPermission) === permission &&
      entry.libraryId === libraryId,
  );
  return grant?.sources.map((source) => source.groupName ?? "own") ?? [];
}

test("own and group app permissions list every source", () => {
  const grants = permissionSources(
    { appPermissions: ["MANAGE_LISTS"], libraryPermissions: [] },
    [group("lists", { appPermissions: ["MANAGE_LISTS", "MANAGE_USERS"] })],
  );
  assert.deepEqual(sourcesOf(grants, "MANAGE_LISTS"), ["own", "LISTS"]);
  assert.deepEqual(sourcesOf(grants, "MANAGE_USERS"), ["LISTS"]);
  assert.deepEqual(sourcesOf(grants, "MANAGE_PERMISSIONS"), []);
});

test("a group with Manage Permissions grants every library permission", () => {
  const grants = permissionSources(
    { appPermissions: [], libraryPermissions: [] },
    [group("admins", { appPermissions: ["MANAGE_PERMISSIONS"] })],
  );
  for (const permission of ["VIEW", "MANAGE_LIBRARY", "MANAGE_SUBTITLES"]) {
    assert.deepEqual(sourcesOf(grants, permission), ["ADMINS"]);
  }
});

test("an own library row replaces the own default and keeps group grants", () => {
  const grants = permissionSources(
    {
      appPermissions: ["MANAGE_PERMISSIONS"],
      libraryPermissions: [{ libraryId: "movies", permissions: ["VIEW"] }],
    },
    [
      group("requesters", {
        allLibrariesPermissions: ["REQUEST"],
        libraryPermissions: [
          { libraryId: "movies", permissions: ["MANAGE_TITLES"] },
        ],
      }),
    ],
  );
  assert.deepEqual(sourcesOf(grants, "MANAGE_LIBRARY"), ["own"]);
  assert.deepEqual(sourcesOf(grants, "VIEW", "movies"), ["own", "REQUESTERS"]);
  assert.deepEqual(sourcesOf(grants, "MANAGE_LIBRARY", "movies"), []);
  assert.deepEqual(sourcesOf(grants, "MANAGE_SUBTITLES", "movies"), [
    "REQUESTERS",
  ]);
  assert.deepEqual(sourcesOf(grants, "REQUEST", "movies"), ["REQUESTERS"]);
});
