import assert from "node:assert/strict";
import test from "node:test";

import type { SavedFilterRecord } from "../types/settings.ts";
import {
  savedFilterRestoreStep,
  savedFilterToRestore,
} from "./saved-filter-restore.ts";

function record(
  id: string,
  updates: Partial<SavedFilterRecord> = {},
): SavedFilterRecord {
  return {
    id,
    scope: "WANTED",
    name: id,
    conditions: { version: 1, state: {} },
    view: null,
    defaultFor: [],
    ...updates,
  };
}

const usable = (item: SavedFilterRecord) => item.name !== "blocked";

test("the default wins on the first open", () => {
  const items = [record("a"), record("b", { defaultFor: ["WANTED"] })];
  assert.equal(
    savedFilterToRestore({
      scope: "WANTED",
      items,
      activeId: "a",
      firstOpen: true,
      usable,
    })?.id,
    "b",
  );
  assert.equal(
    savedFilterToRestore({
      scope: "WANTED",
      items,
      activeId: "a",
      firstOpen: false,
      usable,
    })?.id,
    "a",
  );
});

test("a filter that cannot be used is never restored", () => {
  const items = [
    record("a", { name: "blocked", defaultFor: ["WANTED"] }),
    record("b", { name: "blocked" }),
  ];
  assert.equal(
    savedFilterToRestore({
      scope: "WANTED",
      items,
      activeId: "b",
      firstOpen: true,
      usable,
    }),
    null,
  );
  assert.equal(
    savedFilterToRestore({
      scope: "WANTED",
      items: [
        record("a", { name: "blocked", defaultFor: ["WANTED"] }),
        record("c"),
      ],
      activeId: "c",
      firstOpen: true,
      usable,
    })?.id,
    "c",
  );
});

test("a page opens with its own default, saved on any page", () => {
  const items = [
    record("movies", { scope: "MOVIES", defaultFor: ["MOVIES", "WANTED"] }),
    record("calendar", { scope: "CALENDAR", defaultFor: ["CALENDAR"] }),
  ];
  const open = (scope: SavedFilterRecord["scope"]) =>
    savedFilterToRestore({
      scope,
      items,
      activeId: null,
      firstOpen: true,
      usable,
    })?.id ?? null;
  assert.equal(open("WANTED"), "movies");
  assert.equal(open("CALENDAR"), "calendar");
  assert.equal(open("HISTORY"), null);
});

test("nothing is restored without a matching filter", () => {
  assert.equal(
    savedFilterToRestore({
      scope: "WANTED",
      items: [record("a")],
      activeId: "gone",
      firstOpen: false,
      usable,
    }),
    null,
  );
});

test("the opening restore waits until both inputs are decided", () => {
  for (const savedFilters of ["idle", "loading"] as const) {
    assert.equal(
      savedFilterRestoreStep({ savedFilters, ready: true, readyFailed: false }),
      "wait",
    );
  }
  assert.equal(
    savedFilterRestoreStep({
      savedFilters: "loaded",
      ready: false,
      readyFailed: false,
    }),
    "wait",
  );
  assert.equal(
    savedFilterRestoreStep({
      savedFilters: "loaded",
      ready: true,
      readyFailed: false,
    }),
    "restore",
  );
});

test("a failed input settles the page without a restore", () => {
  // The saved filters failed: nothing to restore, whatever else is loading.
  assert.equal(
    savedFilterRestoreStep({
      savedFilters: "error",
      ready: false,
      readyFailed: false,
    }),
    "skip",
  );
  // The data that judges a filter failed: never wait for it.
  for (const savedFilters of ["idle", "loading", "loaded"] as const) {
    assert.equal(
      savedFilterRestoreStep({ savedFilters, ready: false, readyFailed: true }),
      "skip",
    );
  }
  // Data that loaded after all wins over an earlier failure.
  assert.equal(
    savedFilterRestoreStep({
      savedFilters: "loaded",
      ready: true,
      readyFailed: true,
    }),
    "restore",
  );
});
