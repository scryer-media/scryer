import assert from "node:assert/strict";
import { describe, it } from "node:test";

import {
  type OpticalEpisodeSuggestionSource,
  applySuggestions,
  menuTextPending,
  openSuggestions,
  suggestedBy,
  suggestedEpisodes,
  suggestionOrigins,
  undoSuggestions,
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

describe("applySuggestions", () => {
  const suggested = new Map([
    ["t1", "e1"],
    ["t2", "e2"],
    ["t3", "e3"],
    ["t4", "e4"],
  ]);

  it("links only empty listed titles with unlinked episodes", () => {
    const assignments = new Map<string, readonly string[]>([
      ["t2", ["e9"]],
      ["t5", ["e3"]],
    ]);
    const { next, applied } = applySuggestions(
      assignments,
      suggested,
      new Set(["t1", "t2", "t3"]),
    );
    assert.deepEqual(applied, [{ titleId: "t1", episodeId: "e1" }]);
    assert.deepEqual(
      [...next],
      [
        ["t2", ["e9"]],
        ["t5", ["e3"]],
        ["t1", ["e1"]],
      ],
    );
    // Nothing changed for the operator's own links.
    assert.deepEqual(
      [...assignments],
      [
        ["t2", ["e9"]],
        ["t5", ["e3"]],
      ],
    );
  });

  it("returns the same assignments when nothing fits", () => {
    const assignments = new Map<string, readonly string[]>();
    const result = applySuggestions(assignments, suggested, new Set());
    assert.equal(result.next, assignments);
    assert.deepEqual(result.applied, []);
  });

  it("undo removes only what it linked and keeps later edits", () => {
    const { next, applied } = applySuggestions(
      new Map(),
      suggested,
      new Set(["t1", "t2"]),
    );
    const edited = new Map(next);
    edited.set("t2", ["e2", "e7"]);
    edited.set("t1", []);
    edited.delete("t1");
    edited.set("t6", ["e1"]);
    assert.deepEqual(
      [...undoSuggestions(edited, applied)],
      [
        ["t2", ["e7"]],
        ["t6", ["e1"]],
      ],
    );
  });
});

describe("openSuggestions", () => {
  it("leaves out suggestions already followed", () => {
    const open = openSuggestions(
      new Map([
        ["t1", ["e1"]],
        ["t2", ["e9"]],
      ]),
      new Map([
        ["t1", "e1"],
        ["t2", "e2"],
      ]),
    );
    assert.deepEqual([...open], [["t2", "e2"]]);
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
    ];
    const shown = suggestedEpisodes(
      suggestions,
      new Set(["e1", "e2", "e3", "e5"]),
    );
    const origins = suggestionOrigins(suggestions, shown);
    assert.deepEqual(
      [...origins],
      [
        ["t1", "THE_DISC_DB"],
        ["t2", "MENU_TEXT"],
        ["t3", "BOTH"],
      ],
    );
  });

  it("counts a suggestion both sources give for each of them", () => {
    const both = new Map([["t1", "BOTH"]] as const);
    assert.equal(suggestedBy(both, "THE_DISC_DB"), true);
    assert.equal(suggestedBy(both, "MENU_TEXT"), true);
    const menu = new Map([["t1", "MENU_TEXT"]] as const);
    assert.equal(suggestedBy(menu, "THE_DISC_DB"), false);
    assert.equal(suggestedBy(new Map(), "MENU_TEXT"), false);
  });
});

describe("menuTextPending", () => {
  it("waits while the text is read, and for a menu that is here or soon is", () => {
    assert.equal(menuTextPending("READING", false), true);
    assert.equal(menuTextPending("NOT_READY", true), true);
  });

  it("does not wait before there is a menu or for an answer that stays", () => {
    assert.equal(menuTextPending("NOT_READY", false), false);
    for (const settled of [
      null,
      "NOT_SERIES",
      "NO_MENU",
      "UNAVAILABLE",
      "READ",
      "FAILED",
    ] as const) {
      assert.equal(menuTextPending(settled, true), false);
    }
  });
});
