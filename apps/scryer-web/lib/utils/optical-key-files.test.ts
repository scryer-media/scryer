import assert from "node:assert/strict";
import test from "node:test";
import {
  OPTICAL_KEY_FILE_MAX_BYTES,
  OPTICAL_KEY_FILE_MAX_COUNT,
  opticalKeyFileNameValid,
  opticalKeyFileRefusal,
} from "./optical-key-files.ts";

test("a key file name is a plain file name", () => {
  assert.equal(opticalKeyFileNameValid("KEYDB.cfg"), true);
  assert.equal(opticalKeyFileNameValid("x".repeat(255)), true);
  for (const name of [
    "",
    ".",
    "..",
    " KEYDB.cfg",
    "KEYDB.cfg ",
    "keys/KEYDB.cfg",
    "keys\\KEYDB.cfg",
    "C:KEYDB.cfg",
    "KEY\nDB.cfg",
    "x".repeat(256),
    "é".repeat(128),
  ]) {
    assert.equal(opticalKeyFileNameValid(name), false, JSON.stringify(name));
  }
});

test("a key file is refused before upload as the server would refuse it", () => {
  const ok = { name: "KEYDB.cfg", size: 10 };
  assert.equal(opticalKeyFileRefusal(ok, 0), null);
  assert.equal(
    opticalKeyFileRefusal({ ...ok, name: "a/b" }, 0),
    "OPTICAL_KEY_FILE_NAME_INVALID",
  );
  assert.equal(
    opticalKeyFileRefusal({ ...ok, size: 0 }, 0),
    "OPTICAL_KEY_FILE_EMPTY",
  );
  assert.equal(
    opticalKeyFileRefusal({ ...ok, size: OPTICAL_KEY_FILE_MAX_BYTES }, 0),
    null,
  );
  assert.equal(
    opticalKeyFileRefusal({ ...ok, size: OPTICAL_KEY_FILE_MAX_BYTES + 1 }, 0),
    "OPTICAL_KEY_FILE_TOO_LARGE",
  );
  assert.equal(
    opticalKeyFileRefusal(ok, OPTICAL_KEY_FILE_MAX_COUNT - 1),
    null,
  );
  assert.equal(
    opticalKeyFileRefusal(ok, OPTICAL_KEY_FILE_MAX_COUNT),
    "OPTICAL_KEY_FILE_LIMIT",
  );
});
