import assert from "node:assert/strict";
import test from "node:test";

import type { SubtitleProfileItem } from "../types/settings.ts";
import {
  moveSubtitleProfileItem,
  subtitleProfileItemKeys,
} from "./subtitle-profile-items.ts";

const item = (code: string, forced = false): SubtitleProfileItem => ({
  language: { code, hearingImpairedMode: "EXCLUDE", forced },
  audioCondition: "ANY",
});

const codes = (items: SubtitleProfileItem[]) =>
  items.map(({ language }) => language.code);

const items = [item("eng"), item("spa"), item("jpn")];

test("a moved language takes its new place and the others keep their order", () => {
  const profile = { items, cutoff: "ANY" as const, cutoffPosition: null };
  assert.deepEqual(codes(moveSubtitleProfileItem(profile, 2, 1).items), [
    "eng",
    "jpn",
    "spa",
  ]);
  assert.deepEqual(codes(moveSubtitleProfileItem(profile, 0, 1).items), [
    "spa",
    "eng",
    "jpn",
  ]);
  assert.equal(moveSubtitleProfileItem(profile, 0, 1).cutoffPosition, null);
});

test("the cutoff stays on the language it was set on", () => {
  for (
    let cutoffPosition = 0;
    cutoffPosition < items.length;
    cutoffPosition++
  ) {
    for (const [from, to] of [
      [0, 1],
      [1, 0],
      [1, 2],
      [2, 1],
    ] as const) {
      const moved = moveSubtitleProfileItem(
        { items, cutoff: "ITEM", cutoffPosition },
        from,
        to,
      );
      assert.equal(moved.cutoff, "ITEM");
      assert.equal(moved.items[moved.cutoffPosition!], items[cutoffPosition]);
    }
  }
});

test("a move past either end changes nothing", () => {
  const profile = { items, cutoff: "ITEM" as const, cutoffPosition: 1 };
  assert.deepEqual(moveSubtitleProfileItem(profile, 0, -1), profile);
  assert.deepEqual(moveSubtitleProfileItem(profile, 2, 3), profile);
});

test("row keys are distinct and stay with their language", () => {
  const rows = [item("eng"), item("spa"), item("eng", true)];
  const keys = subtitleProfileItemKeys(rows);
  assert.equal(new Set(keys).size, rows.length);
  assert.deepEqual(subtitleProfileItemKeys([rows[1]!, rows[0]!, rows[2]!]), [
    keys[1],
    keys[0],
    keys[2],
  ]);
});
