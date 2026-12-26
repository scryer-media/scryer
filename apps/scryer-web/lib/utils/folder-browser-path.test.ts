import assert from "node:assert/strict";
import test from "node:test";
import {
  folderPathSegments,
  isDriveList,
  isNoSuchFolderError,
  parentFolderPath,
} from "./folder-browser-path.ts";

test("a Unix path is walked up to the start", () => {
  assert.deepEqual(folderPathSegments("/srv/films/"), [
    { label: "srv", path: "/srv" },
    { label: "films", path: "/srv/films" },
  ]);
  assert.equal(parentFolderPath("/srv/films"), "/srv");
  assert.equal(parentFolderPath("/srv"), "/");
  assert.equal(parentFolderPath("/"), null);
  assert.deepEqual(folderPathSegments("/"), []);
});

test("a Windows path is walked up to its drive, then to the drive list", () => {
  assert.deepEqual(folderPathSegments("D:\\Media\\Films"), [
    { label: "D:\\", path: "D:\\" },
    { label: "Media", path: "D:\\Media" },
    { label: "Films", path: "D:\\Media\\Films" },
  ]);
  assert.equal(parentFolderPath("D:\\Media"), "D:\\");
  assert.equal(parentFolderPath("D:\\"), "/");
});

test("the drive list is not a folder to choose", () => {
  assert.equal(isDriveList("/", [{ path: "C:\\" }]), true);
  assert.equal(isDriveList("/", [{ path: "/srv" }]), false);
  assert.equal(isDriveList("C:\\", [{ path: "C:\\Media" }]), false);
});

test("a network share is never split", () => {
  assert.deepEqual(folderPathSegments("\\\\nas\\media\\Films"), [
    { label: "\\\\nas\\media", path: "\\\\nas\\media" },
    { label: "Films", path: "\\\\nas\\media\\Films" },
  ]);
  assert.equal(parentFolderPath("\\\\nas\\media"), "/");
});

test("only a folder the server does not have counts as missing", () => {
  const refusal = (reason: string) => ({
    graphQLErrors: [{ extensions: { code: "VALIDATION_ERROR", reason } }],
  });
  assert.equal(
    isNoSuchFolderError(refusal("INTERFACE_BROWSE_DIRECTORY_MISSING")),
    true,
  );
  assert.equal(
    isNoSuchFolderError(refusal("INTERFACE_BROWSE_DIRECTORY_UNREADABLE")),
    false,
  );
  assert.equal(isNoSuchFolderError(new Error("offline")), false);
});
