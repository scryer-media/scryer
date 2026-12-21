import assert from "node:assert/strict";
import test from "node:test";

import type { TitleArtworkOptionRecord } from "../types/title-artwork.ts";
import {
  TITLE_ARTWORK_ALL_LANGUAGES,
  TITLE_ARTWORK_NO_TEXT,
  canApplyTitleArtworkSelection,
  effectiveTitleArtworkLanguageFilter,
  filterTitleArtworkOptions,
  initialTitleArtworkSelection,
  titleArtworkLanguageChips,
  titleArtworkLanguageKey,
  titleArtworkOptionState,
  titleArtworkResolution,
} from "./title-artwork.ts";

function option(
  id: string,
  overrides: Partial<TitleArtworkOptionRecord> = {},
): TitleArtworkOptionRecord {
  return {
    id,
    thumbnailUrl: `/images/media/${id}/w250`,
    source: "tvdb",
    language: "eng",
    width: 680,
    height: 1000,
    automatic: false,
    chosen: false,
    unavailable: false,
    listed: true,
    ...overrides,
  };
}

test("languages are grouped by code, counted, and keep their best option's order", () => {
  const options = [
    option("a", { language: "deu" }),
    option("b", { language: null }),
    option("c", { language: "ENG" }),
    option("d", { language: "deu" }),
    option("e", { language: "und" }),
    option("f", { language: "eng" }),
  ];

  assert.deepEqual(titleArtworkLanguageChips(options), [
    { key: "deu", count: 2 },
    { key: "eng", count: 2 },
    { key: TITLE_ARTWORK_NO_TEXT, count: 2 },
  ]);
});

test("artwork with no language code or an undetermined one counts as no text", () => {
  for (const language of [null, "", " ", "und", "zxx", "xx"]) {
    assert.equal(titleArtworkLanguageKey(language), TITLE_ARTWORK_NO_TEXT);
  }
  assert.equal(titleArtworkLanguageKey(" JPN "), "jpn");
  assert.deepEqual(titleArtworkLanguageChips([]), []);
});

test("a language filter keeps only that language, in rank order", () => {
  const options = [
    option("a", { language: "deu" }),
    option("b", { language: null }),
    option("c", { language: "eng" }),
    option("d", { language: "deu" }),
  ];

  assert.deepEqual(
    filterTitleArtworkOptions(options, "deu").map((entry) => entry.id),
    ["a", "d"],
  );
  assert.deepEqual(
    filterTitleArtworkOptions(options, TITLE_ARTWORK_NO_TEXT).map(
      (entry) => entry.id,
    ),
    ["b"],
  );
  assert.deepEqual(
    filterTitleArtworkOptions(options, TITLE_ARTWORK_ALL_LANGUAGES).map(
      (entry) => entry.id,
    ),
    ["a", "b", "c", "d"],
  );
});

test("a filter whose language is gone falls back to every option", () => {
  const chips = titleArtworkLanguageChips([option("a", { language: "eng" })]);

  assert.equal(effectiveTitleArtworkLanguageFilter(chips, "eng"), "eng");
  assert.equal(
    effectiveTitleArtworkLanguageFilter(chips, "fra"),
    TITLE_ARTWORK_ALL_LANGUAGES,
  );
  assert.equal(
    effectiveTitleArtworkLanguageFilter(chips, TITLE_ARTWORK_NO_TEXT),
    TITLE_ARTWORK_ALL_LANGUAGES,
  );
});

test("the picker starts on the saved pick, or on nothing while Automatic", () => {
  assert.equal(
    initialTitleArtworkSelection({
      options: [
        option("a", { automatic: true }),
        option("b", { chosen: true }),
      ],
    }),
    "b",
  );
  assert.equal(
    initialTitleArtworkSelection({
      options: [option("a", { automatic: true }), option("b")],
    }),
    null,
  );
});

test("an unavailable option is dimmed and cannot be picked", () => {
  const state = titleArtworkOptionState(
    option("a", { unavailable: true }),
    null,
  );

  assert.equal(state.selectable, false);
  assert.equal(state.unavailable, true);
  assert.equal(state.selected, false);
});

test("the pending option is selected and the automatic one keeps its badge", () => {
  const automatic = option("a", { automatic: true });
  const pending = option("b");

  assert.deepEqual(titleArtworkOptionState(automatic, "b"), {
    selectable: true,
    selected: false,
    automatic: true,
    unavailable: false,
    noLongerListed: false,
  });
  assert.equal(titleArtworkOptionState(pending, "b").selected, true);
});

test("only a saved pick the metadata dropped says it is no longer listed", () => {
  assert.equal(
    titleArtworkOptionState(option("a", { chosen: true, listed: false }), "a")
      .noLongerListed,
    true,
  );
  assert.equal(
    titleArtworkOptionState(option("b", { listed: false }), null)
      .noLongerListed,
    false,
  );
});

test("applying needs a pickable option other than the saved pick", () => {
  const payload = {
    options: [
      option("a", { chosen: true }),
      option("b"),
      option("c", { unavailable: true }),
    ],
  };

  assert.equal(canApplyTitleArtworkSelection(payload, null), false);
  assert.equal(canApplyTitleArtworkSelection(payload, "a"), false);
  assert.equal(canApplyTitleArtworkSelection(payload, "b"), true);
  assert.equal(canApplyTitleArtworkSelection(payload, "c"), false);
  assert.equal(canApplyTitleArtworkSelection(payload, "missing"), false);
});

test("a resolution is shown only when both sides are known", () => {
  assert.deepEqual(titleArtworkResolution(option("a")), {
    width: 680,
    height: 1000,
  });
  assert.equal(titleArtworkResolution(option("b", { width: null })), null);
  assert.equal(titleArtworkResolution(option("c", { height: 0 })), null);
});
