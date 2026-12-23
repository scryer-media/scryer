import assert from "node:assert/strict";
import test from "node:test";

import {
  filmsThatFit,
  isAndroidApp,
  isTvShell,
  nextFocusIndex,
  resumesTvSetup,
  parseTvSetupMemo,
  rootsWithLibraryFolder,
  storageForPath,
  watchAddress,
  tvSetupResumePath,
  parentPath,
  pathTrail,
  plannedLibraryFolders,
  recommendedStorage,
  storageLocations,
  tvSetupProgressIndex,
  tvFullWindow,
  tvSetupStepFromParam,
  tvStagePlacement,
  weaverAddressFromOrigin,
  weaverAddressProblemFromParam,
  type FocusBox,
  type StorageLocation,
} from "./tv-setup.ts";

const GB = 1024 ** 3;

test("only the app's television web view is a TV shell", () => {
  const chrome = "Mozilla/5.0 (Linux; Android 11) Chrome/120 Safari/537.36";
  assert.equal(isTvShell(`${chrome} ScryerAndroid/0.24.1 TV`), true);
  assert.equal(isTvShell(`${chrome} ScryerAndroid/0.24.1`), false);
  assert.equal(isTvShell(`${chrome} ScryerAndroid/0.24.1 TVs`), false);
  assert.equal(isTvShell(`${chrome} TV`), false);
  assert.equal(isTvShell(chrome), false);
});

test("an unknown step is the welcome screen", () => {
  assert.equal(tvSetupStepFromParam("storage"), "storage");
  assert.equal(tvSetupStepFromParam("nonsense"), "welcome");
  assert.equal(tvSetupStepFromParam(null), "welcome");
  assert.equal(tvSetupProgressIndex("folders"), 1);
  assert.equal(tvSetupProgressIndex("ready"), null);
});

test("storage is the entries with a kind this page knows", () => {
  const locations = storageLocations([
    { path: "/storage/emulated/0", storageKind: "INTERNAL", availableBytes: 9 },
    { path: "/storage/A/Movies" },
    { path: "/storage/B", storageKind: "SOMETHING_NEW" },
    { path: "/storage/C", storageKind: "ATTACHED", totalBytes: 5 },
  ]);
  assert.deepEqual(locations, [
    {
      path: "/storage/emulated/0",
      kind: "INTERNAL",
      availableBytes: 9,
      totalBytes: null,
    },
    {
      path: "/storage/C",
      kind: "ATTACHED",
      availableBytes: null,
      totalBytes: 5,
    },
  ]);
});

test("the roomiest attached volume is recommended, then the roomiest of all", () => {
  const place = (
    path: string,
    kind: StorageLocation["kind"],
    free: number | null,
  ): StorageLocation => ({
    path,
    kind,
    availableBytes: free,
    totalBytes: free,
  });
  const internal = place("/storage/emulated/0", "INTERNAL", 900 * GB);
  const usb = place("/storage/USB", "ATTACHED", 500 * GB);
  const card = place("/storage/CARD", "ATTACHED", 8 * GB);
  assert.equal(recommendedStorage([internal, card, usb]), usb);
  // A small attached volume does not beat roomy built-in storage.
  assert.equal(recommendedStorage([internal, card]), internal);
  assert.equal(recommendedStorage([]), null);
  const unknown = place("/storage/X", "ATTACHED", null);
  assert.equal(recommendedStorage([unknown]), unknown);
});

test("a new library goes under one Scryer folder, except in Scryer's own", () => {
  assert.deepEqual(
    plannedLibraryFolders({ path: "/storage/USB/", kind: "ATTACHED" }, [
      "movies",
      "anime",
    ]),
    [
      {
        field: "movies",
        create: [
          { parent: "/storage/USB", name: "Scryer" },
          { parent: "/storage/USB/Scryer", name: "Movies" },
        ],
        path: "/storage/USB/Scryer/Movies",
      },
      {
        field: "anime",
        create: [
          { parent: "/storage/USB", name: "Scryer" },
          { parent: "/storage/USB/Scryer", name: "Anime" },
        ],
        path: "/storage/USB/Scryer/Anime",
      },
    ],
  );
  assert.deepEqual(
    plannedLibraryFolders({ path: "/own", kind: "OWN_FOLDER" }, ["series"]),
    [
      {
        field: "series",
        create: [{ parent: "/own", name: "Series" }],
        path: "/own/Series",
      },
    ],
  );
});

test("paths are written as trails and walked upward", () => {
  assert.equal(pathTrail("/storage/NAS/Media/"), "storage / NAS / Media");
  assert.equal(parentPath("/storage/NAS/Media"), "/storage/NAS");
  assert.equal(parentPath("/storage/"), null);
  assert.equal(parentPath("/"), null);
});

test("how many films fit is rounded down and never invented", () => {
  assert.equal(filmsThatFit(1800 * GB, "1080p"), 220);
  assert.equal(filmsThatFit(1800 * GB, "4k"), 40);
  assert.equal(filmsThatFit(100 * GB, "1080p"), 12);
  assert.equal(filmsThatFit(10_000 * GB, "1080p"), 1200);
  assert.equal(filmsThatFit(0, "4k"), 0);
  assert.equal(filmsThatFit(null, "1080p"), null);
});

test("Weaver's address is a plain http origin or nothing", () => {
  assert.deepEqual(weaverAddressFromOrigin("http://127.87.86.1:9090"), {
    host: "127.87.86.1",
    port: "9090",
    useSsl: false,
  });
  assert.deepEqual(weaverAddressFromOrigin("https://weaver.test"), {
    host: "weaver.test",
    port: "443",
    useSsl: true,
  });
  for (const bad of [
    null,
    "",
    "javascript:alert(1)",
    "http://user:pw@host:1",
    "http://host/path",
    "http://host?x=1",
    "ftp://host",
    "not an address",
  ]) {
    assert.equal(weaverAddressFromOrigin(bad), null, String(bad));
  }
});

test("a problem the page does not know reads as no address", () => {
  assert.equal(weaverAddressProblemFromParam("NOT_STARTED"), "NOT_STARTED");
  assert.equal(weaverAddressProblemFromParam("SOMETHING_NEW"), "NO_ADDRESS");
  assert.equal(weaverAddressProblemFromParam(null), null);
});

test("the remote follows a row or column before it takes a diagonal", () => {
  const box = (left: number, top: number, w = 100, h = 50): FocusBox => ({
    left,
    top,
    right: left + w,
    bottom: top + h,
  });
  // Two rows of a list on the left, a button column on the right.
  const boxes = [box(0, 0, 400), box(0, 70, 400), box(500, 20), box(500, 300)];
  assert.equal(nextFocusIndex(boxes, 0, "down"), 1);
  assert.equal(nextFocusIndex(boxes, 1, "up"), 0);
  assert.equal(nextFocusIndex(boxes, 0, "right"), 2);
  assert.equal(nextFocusIndex(boxes, 2, "left"), 0);
  assert.equal(nextFocusIndex(boxes, 2, "down"), 3);
  assert.equal(nextFocusIndex(boxes, 0, "up"), null);
  assert.equal(nextFocusIndex(boxes, 0, "left"), null);
  // Nothing focused yet: the first box.
  assert.equal(nextFocusIndex(boxes, -1, "down"), 0);
  assert.equal(nextFocusIndex([], -1, "down"), null);
});

test("a wide row under a small button is in line, not a diagonal", () => {
  const box = (left: number, top: number, w: number, h = 60): FocusBox => ({
    left,
    top,
    right: left + w,
    bottom: top + h,
  });
  // A menu item at the far left, two buttons, then a row as wide as the screen.
  const boxes = [
    box(0, 200, 80),
    box(200, 100, 220),
    box(440, 100, 300),
    box(200, 300, 1600, 130),
  ];
  assert.equal(nextFocusIndex(boxes, 1, "down"), 3);
  assert.equal(nextFocusIndex(boxes, 2, "down"), 3);
  // Back up from the row: the first of the buttons over it.
  assert.equal(nextFocusIndex(boxes, 3, "up"), 1);
  assert.equal(nextFocusIndex(boxes, 2, "left"), 1);
  assert.equal(nextFocusIndex(boxes, 3, "left"), 0);
});

test("up and down take each row in turn, at the nearest item", () => {
  const item = (
    strip: number,
    left: number,
    top: number,
    rest: Partial<FocusBox> = {},
  ): FocusBox => ({
    left,
    top,
    right: left + 213,
    bottom: top + 320,
    strip,
    ...rest,
  });
  const pill = (strip: number, left: number, top: number) =>
    item(strip, left, top + 126, {
      right: left + 140,
      bottom: top + 194,
      aside: true,
    });
  const boxes = [
    // A long row, a row of one with its "See all", and another long row.
    item(1, 176, 0),
    item(1, 416, 0),
    item(1, 656, 0),
    item(1, 896, 0),
    item(2, 176, 440),
    pill(2, 446, 440),
    item(3, 176, 880),
    item(3, 416, 880),
    item(3, 656, 880),
  ];
  // The row's own item is taken, not its "See all", even right above it.
  assert.equal(nextFocusIndex(boxes, 2, "down"), 4);
  assert.equal(nextFocusIndex(boxes, 1, "down"), 4);
  // The short row is not skipped for a longer one further on.
  assert.equal(nextFocusIndex(boxes, 3, "down"), 4);
  assert.equal(nextFocusIndex(boxes, 8, "up"), 4);
  // "See all" is reached along its own row, and left by position.
  assert.equal(nextFocusIndex(boxes, 4, "right"), 5);
  assert.equal(nextFocusIndex(boxes, 5, "down"), 7);
  assert.equal(nextFocusIndex(boxes, 5, "up"), 1);
  // The end of a row is an end, not a step into another row.
  assert.equal(nextFocusIndex(boxes, 5, "right"), null);
  assert.equal(nextFocusIndex(boxes, 8, "down"), null);
});

test("a strip's first item leads left to the side menu at any height", () => {
  const boxes: FocusBox[] = [
    { left: 22, top: 100, right: 90, bottom: 168, edge: true },
    { left: 176, top: 700, right: 389, bottom: 1020, strip: 1 },
    { left: 416, top: 700, right: 629, bottom: 1020, strip: 1 },
  ];
  assert.equal(nextFocusIndex(boxes, 1, "left"), 0);
  assert.equal(nextFocusIndex(boxes, 2, "left"), 1);
});

test("setup moves a fresh root, keeps an operator's roots, and never drops one", () => {
  const fresh = [{ id: "a", path: "/data/movies", isDefault: true }];
  assert.deepEqual(rootsWithLibraryFolder(fresh, true, "/usb/Scryer/Movies"), [
    { id: "a", path: "/usb/Scryer/Movies", isDefault: true },
  ]);
  const own = [
    { id: "a", path: "/nas/movies", isDefault: true },
    { id: "b", path: "/nas/more", isDefault: false },
  ];
  assert.deepEqual(rootsWithLibraryFolder(own, false, "/usb/Scryer/Movies"), [
    { id: "a", path: "/nas/movies", isDefault: false },
    { id: "b", path: "/nas/more", isDefault: false },
    { path: "/usb/Scryer/Movies", isDefault: true },
  ]);
  // A root already there only becomes the default, fresh install or not.
  for (const untouched of [true, false]) {
    assert.deepEqual(rootsWithLibraryFolder(own, untouched, "/nas/more"), [
      { id: "a", path: "/nas/movies", isDefault: false },
      { id: "b", path: "/nas/more", isDefault: true },
    ]);
  }
  assert.deepEqual(rootsWithLibraryFolder([], false, "/x"), [
    { path: "/x", isDefault: true },
  ]);
});

test("a path lies on the deepest storage location that holds it", () => {
  const at = (path: string): StorageLocation => ({
    path,
    kind: "ATTACHED",
    availableBytes: null,
    totalBytes: null,
  });
  const outer = at("/storage/emulated/0");
  const inner = at("/storage/emulated/0/Android/data/app/files");
  const other = at("/storage/emulated/01");
  const all = [outer, inner, other];
  assert.equal(storageForPath(all, "/storage/emulated/0/Scryer/Movies"), outer);
  assert.equal(
    storageForPath(all, "/storage/emulated/0/Android/data/app/files/Movies"),
    inner,
  );
  assert.equal(storageForPath(all, "/storage/emulated/01"), other);
  assert.equal(storageForPath(all, "/data/movies"), null);
  assert.equal(storageForPath(all, null), null);
});

test("the memo keeps only what it understands", () => {
  assert.deepEqual(
    parseTvSetupMemo(
      JSON.stringify({
        quality: "4k",
        weaverOrigin: "http://127.87.86.1:9090",
        weaverProblem: "NOT_STARTED",
        asked: true,
        extra: 1,
      }),
    ),
    {
      quality: "4k",
      weaverOrigin: "http://127.87.86.1:9090",
      weaverProblem: "NOT_STARTED",
      asked: true,
    },
  );
  assert.deepEqual(
    parseTvSetupMemo(
      JSON.stringify({
        quality: "8k",
        weaverOrigin: "javascript:alert(1)",
        weaverProblem: "X",
        asked: "yes",
      }),
    ),
    {},
  );
  for (const bad of [null, "", "{", "[]", "3", "null"]) {
    assert.deepEqual(parseTvSetupMemo(bad), {});
  }
});

test("Weaver's answer returns to a setup that waits for it, and to nothing else", () => {
  assert.equal(
    tvSetupResumePath(true, "?weaver_link=connected&weaver_link_client=c1&x=1"),
    "/setup?tv=downloader&weaver_link=connected&weaver_link_client=c1",
  );
  assert.equal(
    tvSetupResumePath(true, "?weaver_link_error=WEAVER_LINK_ENDED"),
    "/setup?tv=downloader&weaver_link_error=WEAVER_LINK_ENDED",
  );
  assert.equal(tvSetupResumePath(true, "?x=1"), null);
  assert.equal(tvSetupResumePath(true, ""), null);
  assert.equal(tvSetupResumePath(false, "?weaver_link=connected"), null);
});

test("a page opened part-way through the TV flow skips the opening", () => {
  assert.equal(resumesTvSetup(""), false);
  assert.equal(resumesTvSetup("?tv=welcome"), false);
  assert.equal(resumesTvSetup("?tv=downloader&weaver_origin=x"), true);
  assert.equal(resumesTvSetup("?tv=ready"), true);
});

test("a long path can show only where it ends", () => {
  assert.equal(pathTrail("/a/b/c/d", 2), "… / c / d");
  assert.equal(pathTrail("/a/b", 2), "a / b");
  assert.equal(pathTrail("/a/b/c/d"), "a / b / c / d");
});

test("a keyboard covers the stage and never shrinks it", () => {
  const full = { width: 960, height: 540 };
  const typing = { width: 960, height: 300 };
  // The window at rest: the stage fills it.
  assert.deepEqual(tvStagePlacement(full, full, null), {
    scale: 0.5,
    x: 0,
    y: 0,
  });
  // A field near the top is already clear of the keyboard.
  assert.deepEqual(tvStagePlacement(typing, full, 150), {
    scale: 0.5,
    x: 0,
    y: 0,
  });
  // A field lower down rides up until it clears the keyboard, and no more.
  assert.deepEqual(tvStagePlacement(typing, full, 800), {
    scale: 0.5,
    x: 0,
    y: -124,
  });
  // With no field in hand the stage stays where it is.
  assert.equal(tvStagePlacement(typing, full, null).y, 0);
});

test("the full window is the tallest seen at this width", () => {
  const full = { width: 960, height: 540 };
  assert.deepEqual(tvFullWindow(null, full), full);
  assert.deepEqual(tvFullWindow(full, { width: 960, height: 300 }), full);
  // Another width is another window; what was seen before says nothing.
  assert.deepEqual(tvFullWindow(full, { width: 1280, height: 400 }), {
    width: 1280,
    height: 400,
  });
  // A wider-than-tall window letterboxes the stage.
  assert.deepEqual(
    tvStagePlacement(
      { width: 1280, height: 400 },
      { width: 1280, height: 400 },
      null,
    ),
    { scale: 400 / 1080, x: (1280 - 1920 * (400 / 1080)) / 2, y: 0 },
  );
});

test("a watch button opens the media server's app only inside the Android app", () => {
  const chrome = "Mozilla/5.0 (Linux; Android 14) Chrome/130.0";
  const app = `${chrome} ScryerAndroid/0.24.1 TV`;
  const link = {
    href: "https://silo.example.test/item/series-tvdb-1",
    appHref: "silo://item/series-tvdb-1",
  };
  assert.equal(isAndroidApp(app), true);
  assert.equal(isAndroidApp(`${chrome} ScryerAndroid/0.24.1`), true);
  assert.equal(isAndroidApp(chrome), false);
  assert.equal(watchAddress(link, app), link.appHref);
  assert.equal(watchAddress(link, chrome), link.href);
  assert.equal(
    watchAddress({ href: link.href, appHref: null }, app),
    link.href,
  );
  assert.equal(watchAddress({ href: link.href }, app), link.href);
});
