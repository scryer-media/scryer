import assert from "node:assert/strict";
import { test } from "node:test";

import { parseTvRoute } from "./tv-app.ts";
import {
  TV_SETTINGS_PATH,
  tvSettingsPanel,
  tvSettingsPanelState,
  tvShareAddress,
  tvShareServer,
  tvStoragePlace,
  tvStorageRows,
  tvStorageShown,
} from "./tv-settings.ts";

const GIB = 1024 ** 3;

test("a folder shows how full its disk is", () => {
  const [row] = tvStorageRows([
    {
      path: "/storage/drive/Movies",
      libraryName: "Movies",
      usedBytes: 50 * GIB,
      totalBytes: 200 * GIB,
    },
  ]);
  assert.equal(row.percent, 25);
  assert.equal(row.freeBytes, 150 * GIB);
  assert.equal(row.totalBytes, 200 * GIB);
  assert.equal(row.tone, "idle");
});

test("a nearly full disk is marked, and a full one more so", () => {
  const rows = tvStorageRows([
    { path: "/a", libraryName: null, usedBytes: 90, totalBytes: 100 },
    { path: "/b", libraryName: null, usedBytes: 99, totalBytes: 100 },
    { path: "/c", libraryName: null, usedBytes: 150, totalBytes: 100 },
  ]);
  assert.deepEqual(
    rows.map((row) => [row.tone, row.percent, row.freeBytes]),
    [
      ["warn", 90, 10],
      ["bad", 99, 1],
      ["bad", 100, 0],
    ],
  );
});

test("a disk that cannot be read keeps its row without figures", () => {
  const rows = tvStorageRows([
    { path: "/gone", libraryName: "Series", usedBytes: null, totalBytes: null },
    { path: "/zero", libraryName: null, usedBytes: 0, totalBytes: 0 },
  ]);
  for (const row of rows) {
    assert.equal(row.percent, null);
    assert.equal(row.freeBytes, null);
    assert.equal(row.totalBytes, null);
    assert.equal(row.tone, "bad");
  }
});

test("a folder two libraries share is listed once", () => {
  const rows = tvStorageRows([
    { path: "/media", libraryName: "Movies", usedBytes: 1, totalBytes: 10 },
    { path: "/media", libraryName: "Series", usedBytes: 1, totalBytes: 10 },
    { path: "/media", libraryName: "Movies", usedBytes: 1, totalBytes: 10 },
  ]);
  assert.equal(rows.length, 1);
  assert.deepEqual(rows[0].libraries, ["Movies", "Series"]);
});

test("settings has its own route", () => {
  assert.equal(TV_SETTINGS_PATH, "/tv/settings");
  assert.deepEqual(
    parseTvRoute(TV_SETTINGS_PATH, [], () => false),
    { kind: "settings" },
  );
});

test("a library folder is placed in the deepest storage location that holds it", () => {
  const internal = { path: "/storage/emulated/0" };
  const own = { path: "/storage/emulated/0/Android/media/app.example" };
  const place = tvStoragePlace(
    "/storage/emulated/0/Android/media/app.example/Movies",
    [internal, own],
  );
  assert.equal(place?.location, own);
  assert.deepEqual(place?.below, ["Movies"]);
});

test("a folder name that only starts like a location is not inside it", () => {
  assert.equal(
    tvStoragePlace("/storage/drive2/Movies", [{ path: "/storage/drive" }]),
    null,
  );
});

test("a folder outside every storage location has no place", () => {
  assert.equal(tvStoragePlace("/media/films", []), null);
  assert.equal(tvStoragePlace("/media/films", [{ path: "/" }]), null);
});

test("a share names its server's port only when it is not the usual one", () => {
  const usual = { host: "nas.example", port: 445, share: "Media" };
  assert.equal(tvShareServer(usual), "nas.example");
  assert.equal(tvShareAddress(usual), "//nas.example/Media");
  assert.equal(
    tvShareAddress({ ...usual, port: 4445 }),
    "//nas.example:4445/Media",
  );
  assert.equal(
    tvShareAddress({ host: "2001:db8::1", port: 445, share: "Media" }),
    "//[2001:db8::1]/Media",
  );
});

test("a history entry opens a panel only when it names one", () => {
  assert.equal(tvSettingsPanel(tvSettingsPanelState("phone")), "phone");
  assert.equal(tvSettingsPanel({ tvPanel: "elsewhere" }), null);
  assert.equal(tvSettingsPanel({}), null);
  assert.equal(tvSettingsPanel(null), null);
});

test("when not every folder fits, the ones that need a look are kept", () => {
  const rows = tvStorageRows([
    { path: "/a", libraryName: null, usedBytes: 10, totalBytes: 100 },
    { path: "/b", libraryName: null, usedBytes: 90, totalBytes: 100 },
    { path: "/c", libraryName: null, usedBytes: null, totalBytes: null },
  ]);
  const paths = (room: number) =>
    tvStorageShown(rows, room).shown.map((row) => row.path);
  assert.deepEqual(paths(3), ["/a", "/b", "/c"]);
  assert.deepEqual(paths(2), ["/c", "/b"]);
  assert.equal(tvStorageShown(rows, 2).hidden, 1);
  assert.equal(tvStorageShown(rows, 3).hidden, 0);
});
