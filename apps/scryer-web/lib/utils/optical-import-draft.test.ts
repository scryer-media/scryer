import assert from "node:assert/strict";
import test from "node:test";

import type {
  OpticalDraftTitle,
  OpticalImportDraft,
} from "../graphql/optical.ts";
import {
  askForEdit,
  draftAskedFor,
  draftAssignments,
  draftDecisions,
  draftFilled,
  draftFilm,
  draftRemoved,
  draftSplits,
  draftTargetHidden,
  EMPTY_OPTICAL_DRAFT,
  episodesEdit,
  filmEdits,
  removeEdits,
  restoreEdits,
  suggestionEdits,
  undecideEdits,
  withPieces,
  withTarget,
  withTitleEdits,
} from "./optical-import-draft.ts";

const title = (
  discTitleId: string,
  over: Partial<OpticalDraftTitle> = {},
): OpticalDraftTitle => ({
  discTitleId,
  state: "CHOSEN",
  origin: "OPERATOR",
  askedFor: false,
  episodeIds: [],
  ...over,
});
const draftOf = (...titles: OpticalDraftTitle[]): OpticalImportDraft => ({
  ...EMPTY_OPTICAL_DRAFT,
  titleId: "series-1",
  titles,
});
const suggested = (id: string, ...episodeIds: string[]) =>
  title(id, { origin: "SUGGESTED", episodeIds });

test("a kept draft is read back as it was left", () => {
  const draft = draftOf(
    title("1", { episodeIds: ["e1"] }),
    suggested("2", "e2"),
    title("3", { state: "CLEARED" }),
    title("4", { state: "REMOVED", askedFor: true }),
    title("5", { state: "UNDECIDED", askedFor: true }),
  );
  assert.deepEqual(
    [...draftAssignments(draft)],
    [
      ["1", ["e1"]],
      ["2", ["e2"]],
    ],
  );
  // What the operator decided, which no suggestion may fill.
  assert.deepEqual(
    [...draftDecisions(draft)],
    [
      ["1", ["e1"]],
      ["3", []],
      ["4", []],
    ],
  );
  assert.deepEqual([...draftFilled(draft)], ["2"]);
  assert.deepEqual([...draftRemoved(draft)], ["4"]);
  assert.deepEqual(draftAskedFor(draft), ["5"]);
});

test("a draft with choices but no library title is of one the viewer may not see", () => {
  const draft = draftOf(title("1", { episodeIds: ["e1"] }));
  assert.equal(draftTargetHidden(draft), false);
  assert.equal(draftTargetHidden({ ...draft, titleId: null }), true);
  // Nothing was picked at all.
  assert.equal(draftTargetHidden(EMPTY_OPTICAL_DRAFT), false);
});

test("an edit that changes nothing gives the same draft, so none is sent", () => {
  const draft = draftOf(title("1", { episodeIds: ["e1"] }));
  assert.equal(
    withTitleEdits(draft, "OPERATOR", [episodesEdit("1", ["e1"])]),
    draft,
  );
  assert.equal(
    withTitleEdits(draft, "OPERATOR", [
      { discTitleId: "2", state: "UNDECIDED" },
    ]),
    draft,
  );
  assert.notEqual(
    withTitleEdits(draft, "OPERATOR", [episodesEdit("1", ["e2"])]),
    draft,
  );
  assert.equal(withTarget(draft, "series-1", null), draft);
});

test("a suggestion never replaces what the operator decided", () => {
  const draft = draftOf(
    title("1", { episodeIds: ["e1"] }),
    title("2", { state: "CLEARED" }),
    title("3", { state: "REMOVED" }),
  );
  const chosen = (id: string, episode: string) => ({
    discTitleId: id,
    state: "CHOSEN" as const,
    episodeIds: [episode],
  });
  for (const id of ["1", "2", "3"]) {
    assert.equal(withTitleEdits(draft, "SUGGESTED", [chosen(id, "e9")]), draft);
  }
  // Nor takes an episode a title of the operator's holds; the rest counts.
  const filled = withTitleEdits(draft, "SUGGESTED", [
    chosen("4", "e1"),
    chosen("5", "e5"),
  ]);
  assert.deepEqual(
    [...draftAssignments(filled)],
    [
      ["1", ["e1"]],
      ["5", ["e5"]],
    ],
  );
  assert.deepEqual([...draftFilled(filled)], ["5"]);
});

test("an episode the operator gives a title leaves the one it was suggested for", () => {
  const next = withTitleEdits(draftOf(suggested("1", "e1")), "OPERATOR", [
    episodesEdit("2", ["e1"]),
  ]);
  assert.deepEqual([...draftAssignments(next)], [["2", ["e1"]]]);
});

test("suggestions are saved once, and let go of those they replace", () => {
  const draft = draftOf(suggested("1", "e1"), suggested("2", "e2"));
  assert.deepEqual(suggestionEdits(draft, new Map([["1", ["e1"]]])), []);
  const edits = suggestionEdits(draft, new Map([["3", ["e2"]]]));
  assert.deepEqual(edits, [
    { discTitleId: "2", state: "UNDECIDED" },
    { discTitleId: "3", state: "CHOSEN", episodeIds: ["e2"] },
  ]);
  assert.deepEqual(
    [...draftAssignments(withTitleEdits(draft, "SUGGESTED", edits))],
    [
      ["1", ["e1"]],
      ["3", ["e2"]],
    ],
  );
});

test("a film is one title, and none on purpose stays none", () => {
  const draft = draftOf(title("1"));
  const other = withTitleEdits(draft, "OPERATOR", filmEdits(draft, "2"));
  assert.deepEqual(draftFilm(other), { titleId: "2", origin: "OPERATOR" });
  assert.deepEqual(
    other.titles.filter(({ state }) => state === "CHOSEN").length,
    1,
  );
  const none = withTitleEdits(other, "OPERATOR", filmEdits(other, null));
  assert.deepEqual(draftFilm(none), { titleId: null, origin: "OPERATOR" });
  assert.equal(draftFilm(EMPTY_OPTICAL_DRAFT), null);
});

test("a removed title takes what its parts hold along, and comes back undecided", () => {
  const draft = draftOf(title("1.1-3", { episodeIds: ["e1"] }));
  const removed = withTitleEdits(
    draft,
    "OPERATOR",
    removeEdits(draft, "1", ["1.1-3", "1.4-6"]),
  );
  assert.deepEqual([...draftRemoved(removed)], ["1"]);
  assert.equal(draftAssignments(removed).size, 0);
  const back = withTitleEdits(
    removed,
    "OPERATOR",
    restoreEdits(removed, "1.1-3", "1"),
  );
  assert.equal(draftRemoved(back).size, 0);
});

test("asking for a title keeps its episodes, and brings a removed one back", () => {
  const draft = draftOf(
    title("1", { episodeIds: ["e1"] }),
    title("2", { state: "REMOVED" }),
  );
  const next = withTitleEdits(draft, "OPERATOR", [
    askForEdit(draft, "1"),
    askForEdit(draft, "2"),
  ]);
  assert.deepEqual(draftAskedFor(next), ["1", "2"]);
  assert.deepEqual([...draftAssignments(next)], [["1", ["e1"]]]);
});

test("titles are let go of as whoever chose them", () => {
  const draft = draftOf(
    title("1", { episodeIds: ["e1"] }),
    suggested("2", "e2"),
    suggested("3", "e3"),
  );
  const undecided = (discTitleId: string) => [
    { discTitleId, state: "UNDECIDED" },
  ];
  assert.deepEqual(
    [...undecideEdits(draft, new Set(["1", "2"]))],
    [
      ["OPERATOR", undecided("1")],
      ["SUGGESTED", undecided("2")],
    ],
  );
});

test("another library title lets go of the choices, not of what was removed", () => {
  const draft = draftOf(
    title("1", { episodeIds: ["e1"] }),
    title("2", { state: "REMOVED" }),
  );
  const next = withTarget(draft, "series-2", "profile-1");
  assert.equal(draftAssignments(next).size, 0);
  assert.deepEqual([...draftRemoved(next)], ["2"]);
  assert.equal(next.qualityProfileId, "profile-1");
  // So does one picked over a library title the viewer may not see.
  const over = withTarget({ ...draft, titleId: null }, "series-1", null);
  assert.equal(draftAssignments(over).size, 0);
  assert.deepEqual([...draftRemoved(over)], ["2"]);
});

test("splits are kept by title, and the same ones change nothing", () => {
  const pieces = [
    { titleId: "2", firstChapters: [1, 5], lastChapter: 8 },
    { titleId: "1", firstChapters: [], lastChapter: null },
  ];
  const draft = withPieces(EMPTY_OPTICAL_DRAFT, pieces);
  assert.deepEqual(draftSplits(draft).get("2"), {
    firstChapters: [1, 5],
    lastChapter: 8,
  });
  assert.equal(withPieces(draft, [...pieces].reverse()), draft);
  assert.equal(withPieces(draft, []).pieces.length, 0);
});
