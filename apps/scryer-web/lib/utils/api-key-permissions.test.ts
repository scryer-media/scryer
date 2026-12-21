import assert from "node:assert/strict";
import test from "node:test";

import {
  apiKeyPermissionsInput,
  draftFromApiKey,
  draftGivesAnything,
  emptyApiKeyPermissionDraft,
  everythingOffered,
  offeredAppPermissions,
} from "./api-key-permissions.ts";
import type { PermissionUser } from "./permissions.ts";

const owner: PermissionUser = {
  appPermissions: ["MANAGE_USERS", "MANAGE_PERMISSIONS", "MANAGE_LISTS"],
  libraryPermissions: [
    {
      libraryId: "movies",
      permissions: [
        "MANAGE_TITLES",
        "VIEW",
        "REQUEST",
        "AUTO_APPROVE_REQUESTS",
        "MANAGE_SUBTITLES",
      ],
    },
    { libraryId: "empty", permissions: [] },
  ],
};

test("a key is never offered user or permission management", () => {
  assert.deepEqual(offeredAppPermissions(owner), ["MANAGE_LISTS"]);
});

test("select everything takes what the owner holds, as stored", () => {
  assert.deepEqual(everythingOffered(owner), {
    appPermissions: ["MANAGE_LISTS"],
    allLibrariesPermissions: [],
    libraryPermissions: { movies: ["MANAGE_TITLES"] },
  });
});

test("the input leaves out libraries with nothing chosen", () => {
  const input = apiKeyPermissionsInput({
    appPermissions: ["MANAGE_LISTS"],
    allLibrariesPermissions: ["AUTO_APPROVE_REQUESTS", "REQUEST"],
    libraryPermissions: { movies: ["VIEW"], other: [] },
  });
  assert.deepEqual(input, {
    appPermissions: ["MANAGE_LISTS"],
    allLibrariesPermissions: ["AUTO_APPROVE_REQUESTS"],
    libraryPermissions: [{ libraryId: "movies", permissions: ["VIEW"] }],
  });
});

test("a key read back edits as the mask it was stored as", () => {
  const draft = draftFromApiKey({
    appPermissions: [],
    allLibrariesPermissions: ["VIEW"],
    libraryPermissions: [
      {
        libraryId: "movies",
        permissions: ["MANAGE_TITLES", "VIEW", "REQUEST"],
      },
    ],
  });
  assert.deepEqual(draft.libraryPermissions, { movies: ["MANAGE_TITLES"] });
  assert.equal(draftGivesAnything(draft), true);
  assert.equal(draftGivesAnything(emptyApiKeyPermissionDraft()), false);
});
