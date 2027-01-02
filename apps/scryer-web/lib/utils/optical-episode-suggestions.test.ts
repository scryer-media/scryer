import assert from "node:assert/strict";
import { describe, it } from "node:test";

import {
  type OpticalEpisodeSuggestionSource,
  fillSuggestions,
  menuTextPending,
  suggestedEpisodes,
  suggestionOrigins,
} from "./optical-episode-suggestions.ts";

const suggestion = (
  titleId: string,
  episodeId: string,
  sources: OpticalEpisodeSuggestionSource[] = ["THE_DISC_DB"],
) => ({ titleId, episodeId, sources });

describe("suggestedEpisodes", () => {
  it("keeps each suggestion for an episode the mapping offers", () => {
    const found = suggestedEpisodes(
      [suggestion("00101.1", "e1"), suggestion("00102", "e2")],
      new Set(["e1", "e2", "e3"]),
    );
    assert.deepEqual(
      [...found],
      [
        ["00101.1", "e1"],
        ["00102", "e2"],
      ],
    );
  });

  it("suggests nothing for an episode the mapping does not offer", () => {
    const found = suggestedEpisodes(
      [suggestion("t1", "gone"), suggestion("t2", "e2")],
      new Set(["e2"]),
    );
    assert.deepEqual([...found], [["t2", "e2"]]);
  });

  it("drops an episode two titles would get, and a title's second one", () => {
    const found = suggestedEpisodes(
      [
        suggestion("t1", "e1"),
        suggestion("t2", "e1"),
        suggestion("t3", "e2"),
        suggestion("t3", "e3"),
      ],
      new Set(["e1", "e2", "e3"]),
    );
    assert.deepEqual([...found], [["t3", "e2"]]);
  });
});

describe("fillSuggestions", () => {
  const suggested = new Map([
    ["t1", "e1"],
    ["t2", "e2"],
    ["t3", "e3"],
  ]);
  const all = new Set(["t1", "t2", "t3"]);

  it("fills every title the operator has not chosen for", () => {
    const { assignments, filled } = fillSuggestions(new Map(), suggested, all);
    assert.deepEqual(
      [...assignments],
      [
        ["t1", ["e1"]],
        ["t2", ["e2"]],
        ["t3", ["e3"]],
      ],
    );
    assert.deepEqual([...filled], ["t1", "t2", "t3"]);
  });

  it("never replaces a choice, nor fills a title that was cleared", () => {
    const own = new Map<string, readonly string[]>([
      ["t1", ["e9"]],
      ["t2", []],
    ]);
    const { assignments, filled } = fillSuggestions(own, suggested, all);
    assert.deepEqual(
      [...assignments],
      [
        ["t1", ["e9"]],
        ["t3", ["e3"]],
      ],
    );
    assert.deepEqual([...filled], ["t3"]);
    // A later, different suggestion changes neither.
    const later = fillSuggestions(
      own,
      new Map([
        ["t1", "e4"],
        ["t2", "e5"],
      ]),
      all,
    );
    assert.deepEqual([...later.assignments], [["t1", ["e9"]]]);
  });

  it("takes a late suggestion for a title still untouched", () => {
    const own = new Map<string, readonly string[]>([["t1", ["e1"]]]);
    assert.deepEqual([...fillSuggestions(own, new Map(), all).filled], []);
    assert.deepEqual(
      [...fillSuggestions(own, suggested, all).filled],
      ["t2", "t3"],
    );
  });

  it("leaves an episode the operator placed out of every other title", () => {
    const own = new Map<string, readonly string[]>([["t3", ["e1"]]]);
    const { assignments } = fillSuggestions(own, suggested, all);
    assert.equal(assignments.has("t1"), false);
    assert.deepEqual(assignments.get("t2"), ["e2"]);
  });

  it("fills neither of two titles suggested the same episode", () => {
    const { filled } = fillSuggestions(
      new Map(),
      new Map([
        ["t1", "e1"],
        ["t2", "e1"],
        ["t3", "e3"],
      ]),
      all,
    );
    assert.deepEqual([...filled], ["t3"]);
  });

  it("fills only titles that accept a suggestion", () => {
    const { filled } = fillSuggestions(new Map(), suggested, new Set(["t2"]));
    assert.deepEqual([...filled], ["t2"]);
  });
});

describe("suggestionOrigins", () => {
  it("says what each shown suggestion comes from", () => {
    const suggestions = [
      suggestion("t1", "e1"),
      suggestion("t2", "e2", ["MENU_TEXT"]),
      suggestion("t3", "e3", ["THE_DISC_DB", "MENU_TEXT"]),
      suggestion("t4", "gone", ["MENU_TEXT"]),
      suggestion("t5", "e5", []),
      suggestion("t6", "e6", ["MENU_PAGE_LINK"]),
      suggestion("t7", "e7", ["MENU_TEXT", "MENU_PAGE_LINK"]),
      suggestion("t8", "e8", ["THE_DISC_DB", "MENU_PAGE_LINK"]),
    ];
    const shown = suggestedEpisodes(
      suggestions,
      new Set(["e1", "e2", "e3", "e5", "e6", "e7", "e8"]),
    );
    const origins = suggestionOrigins(suggestions, shown);
    assert.deepEqual(
      [...origins],
      [
        ["t1", "THE_DISC_DB"],
        ["t2", "MENU_TEXT"],
        ["t3", "BOTH"],
        ["t6", "MENU_PAGE_LINK"],
        ["t7", "MENU_TEXT"],
        ["t8", "BOTH"],
      ],
    );
  });
});

describe("menuTextPending", () => {
  it("waits while the text is read, and for a menu that is here or soon is", () => {
    assert.equal(menuTextPending("NOT_READY", true), true);
  });

  it("does not wait before there is a menu or for an answer that stays", () => {
    assert.equal(menuTextPending("NOT_READY", false), false);
    for (const settled of [
      null,
      "NOT_SERIES",
      "NO_MENU",
      "NO_TITLES",
      "UNAVAILABLE",
      "READ",
      "FAILED",
    ] as const) {
      assert.equal(menuTextPending(settled, true), false);
    }
  });
});
