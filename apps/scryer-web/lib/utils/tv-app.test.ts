import assert from "node:assert/strict";
import test from "node:test";

import {
  fileNameOf,
  isLongArtName,
  needsNextPage,
  newestTitle,
  opensTvHome,
  parseTvRoute,
  TV_ACTIVITY_PATH,
  TV_DOWNLOAD_STATES,
  TV_DOWNLOAD_STATE_KEYS,
  TV_SHARE_PATH,
  TV_TOAST_BOTTOM,
  tvDownloadState,
  tvDownloadTone,
  tvBadges,
  tvLibraryPath,
  tvLibrarySortInput,
  tvSeasonNumber,
  tvSeasons,
  tvTitlePath,
  tvToastBottom,
} from "./tv-app.ts";

const VIEWS = ["movies", "series", "anime"];
const KNOWN = (view: string) => VIEWS.includes(view);

test("a TV path names its screen", () => {
  assert.deepEqual(parseTvRoute("/tv", VIEWS, KNOWN), { kind: "home" });
  assert.deepEqual(parseTvRoute("/tv/", VIEWS, KNOWN), { kind: "home" });
  assert.deepEqual(parseTvRoute("/tv/Movies", VIEWS, KNOWN), {
    kind: "library",
    view: "movies",
  });
  assert.deepEqual(parseTvRoute("/tv/series/abc%20d", VIEWS, KNOWN), {
    kind: "title",
    view: "series",
    id: "abc d",
  });
  assert.deepEqual(parseTvRoute("/tv/books", VIEWS, KNOWN), {
    kind: "unknown",
  });
  assert.deepEqual(parseTvRoute("/movies", VIEWS, KNOWN), { kind: "unknown" });
});

test("a hidden library is not opened, but a title in it still is", () => {
  const visible = ["movies", "series"];
  assert.deepEqual(parseTvRoute("/tv/anime", visible, KNOWN), {
    kind: "unknown",
  });
  assert.deepEqual(parseTvRoute("/tv/anime/t1", visible, KNOWN), {
    kind: "title",
    view: "anime",
    id: "t1",
  });
});

test("paths round-trip through the parser", () => {
  assert.equal(tvLibraryPath("movies"), "/tv/movies");
  assert.deepEqual(parseTvRoute(tvTitlePath("movies", "a/b"), VIEWS, KNOWN), {
    kind: "title",
    view: "movies",
    id: "a/b",
  });
});

test("the app's start and its dashboard open the TV home", () => {
  assert.equal(opensTvHome("/"), true);
  assert.equal(opensTvHome(""), true);
  assert.equal(opensTvHome("/dashboard/"), true);
  assert.equal(opensTvHome("/settings"), false);
  assert.equal(opensTvHome("/movies"), false);
});

test("the next page is read two rows before the end", () => {
  assert.equal(needsNextPage(0, 63), false);
  assert.equal(needsNextPage(48, 63), false);
  assert.equal(needsNextPage(49, 63), true);
  assert.equal(needsNextPage(62, 63), true);
  assert.equal(needsNextPage(-1, 63), false);
});

test("the library is by title and a home row by newest", () => {
  assert.deepEqual(tvLibrarySortInput("title"), {
    key: "TITLE",
    direction: "ASC",
  });
  assert.deepEqual(tvLibrarySortInput("added"), {
    key: "ADDED",
    direction: "DESC",
  });
});

test("the newest title across the rows is found", () => {
  const rows = [
    [{ id: "a", createdAt: "2026-01-02T00:00:00Z" }],
    [],
    [
      { id: "b", createdAt: "2026-03-01T00:00:00Z" },
      { id: "c", createdAt: "2025-12-01T00:00:00Z" },
    ],
  ];
  assert.equal(newestTitle(rows)?.id, "b");
  assert.equal(newestTitle([[], []]), null);
});

test("badges drop blanks and repeats", () => {
  assert.deepEqual(tvBadges("2160p", null, " ", "HDR10", "2160p"), [
    "2160p",
    "HDR10",
  ]);
});

test("seasons come in order with the specials last", () => {
  const season = (
    collectionType: "SEASON" | "MOVIE" | "ARC" | "SPECIALS",
    collectionIndex: string,
  ) => ({
    id: `${collectionType}-${collectionIndex}`,
    collectionType,
    collectionIndex,
    label: null,
    monitored: true,
    episodesOnDisk: 0,
    episodesExpected: 0,
  });
  const ordered = tvSeasons([
    season("SEASON", "2"),
    season("SPECIALS", "0"),
    season("ARC", "1"),
    season("SEASON", "10"),
    season("SEASON", "1"),
  ]);
  assert.deepEqual(
    ordered.map((item) => item.id),
    ["SEASON-1", "SEASON-2", "SEASON-10", "SPECIALS-0"],
  );
  assert.equal(tvSeasonNumber(ordered[2]), 10);
  assert.equal(tvSeasonNumber(ordered[3]), null);
});

test("a file is named without its folders", () => {
  assert.equal(fileNameOf("/media/Films/A (2020)/A.mkv"), "A.mkv");
  assert.equal(fileNameOf("C:\\Films\\A\\A.mkv"), "A.mkv");
  assert.equal(fileNameOf("A.mkv"), "A.mkv");
});

test("the activity address is its own screen, whatever libraries are shown", () => {
  assert.deepEqual(
    parseTvRoute(TV_ACTIVITY_PATH, ["movies"], (view) => view === "movies"),
    { kind: "activity" },
  );
  assert.deepEqual(
    parseTvRoute(TV_ACTIVITY_PATH, [], () => false),
    { kind: "activity" },
  );
});

test("every download state has a label and a tone; an unknown one has neither", () => {
  for (const state of TV_DOWNLOAD_STATES) {
    assert.equal(tvDownloadState(state), state);
    assert.ok(TV_DOWNLOAD_STATE_KEYS[state].startsWith("queue.state."));
    assert.ok(tvDownloadTone(state));
  }
  assert.equal(tvDownloadState("SOMETHING_NEW"), null);
  assert.equal(tvDownloadTone("WARNING"), "warn");
  assert.equal(tvDownloadTone("FAILED"), "bad");
  assert.equal(tvDownloadTone("IMPORTING"), "active");
});

test("the address where a share is added is its own screen", () => {
  assert.deepEqual(
    parseTvRoute(TV_SHARE_PATH, ["movies"], (view) => view === "movies"),
    { kind: "share" },
  );
});

test("a message never stands on what the remote is on", () => {
  const stage = { width: 1920, height: 1080 };
  const toast = { width: 900, height: 100 };
  const at = (left: number, top: number, w: number, h: number) => ({
    left,
    top,
    right: left + w,
    bottom: top + h,
  });
  assert.equal(tvToastBottom(stage, toast, null), TV_TOAST_BOTTOM);
  // Far above it, or beside it: the message rests at the bottom.
  for (const focus of [at(168, 200, 1600, 130), at(168, 700, 213, 320)]) {
    assert.equal(tvToastBottom(stage, toast, focus), TV_TOAST_BOTTOM);
  }
  // Under it: the message stands clear above.
  const row = at(168, 900, 1600, 130);
  const bottom = tvToastBottom(stage, toast, row);
  assert.ok(stage.height - bottom < row.top);
  assert.ok(stage.height - bottom - toast.height >= 0);
  // No room above something as tall as the screen.
  assert.equal(
    tvToastBottom(stage, toast, at(168, 20, 1600, 1040)),
    TV_TOAST_BOTTOM,
  );
});

test("a long name or word is set smaller on a poster without artwork", () => {
  assert.equal(isLongArtName("Low Orbit"), false);
  assert.equal(isLongArtName("The Long Road Out Of Glass Harbor"), true);
  assert.equal(isLongArtName("Counterintelligence"), true);
});
