import assert from "node:assert/strict";
import test from "node:test";

import {
  linkEpisodeByMenu,
  linkListedTitle,
  menuLinkChanged,
  menuTitleTags,
  nextUnlinkedEpisode,
  titleOfEpisode,
  undoMenuLink,
  unlinkEpisode,
} from "./optical-menu-assign.ts";
import type { OpticalEpisodeAssignments } from "./optical-mapping.ts";

const seasonOf = new Map([
  ["e1", "Season 1"],
  ["e2", "Season 1"],
  ["e3", "Season 1"],
  ["f1", "Season 2"],
]);

const map = (entries: [string, string[]][]): OpticalEpisodeAssignments =>
  new Map(entries);

const plain = (assignments: OpticalEpisodeAssignments) =>
  Object.fromEntries([...assignments].map(([id, list]) => [id, [...list]]));

test("a title button links the chosen episode to an empty title", () => {
  const { next, outcome } = linkEpisodeByMenu(
    map([]),
    "e1",
    { kind: "TITLE", titleId: "00001.1", chapter: null },
    seasonOf,
  );
  assert.deepEqual(outcome, { kind: "LINKED", titleId: "00001.1" });
  assert.deepEqual(plain(next), { "00001.1": ["e1"] });
});

test("a title already holding an episode of the season takes the chosen one too", () => {
  const { next, outcome } = linkEpisodeByMenu(
    map([["00001.1", ["e1"]]]),
    "e2",
    { kind: "TITLE", titleId: "00001.1", chapter: null },
    seasonOf,
  );
  assert.deepEqual(outcome, {
    kind: "ADDED",
    titleId: "00001.1",
    others: ["e1"],
  });
  assert.deepEqual(plain(next), { "00001.1": ["e1", "e2"] });
});

test("an episode linked elsewhere moves, and its old title is emptied", () => {
  const { next, outcome } = linkEpisodeByMenu(
    map([["00001.1", ["e1"]]]),
    "e1",
    { kind: "TITLE", titleId: "00001.2", chapter: 4 },
    seasonOf,
  );
  assert.deepEqual(outcome, {
    kind: "MOVED",
    titleId: "00001.2",
    fromTitleId: "00001.1",
    fromIndex: 0,
  });
  assert.deepEqual(plain(next), { "00001.2": ["e1"] });
});

test("clicking the button that already carries the episode changes nothing", () => {
  const before = map([["00001.1", ["e1"]]]);
  const { next, outcome } = linkEpisodeByMenu(
    before,
    "e1",
    { kind: "TITLE", titleId: "00001.1", chapter: null },
    seasonOf,
  );
  assert.equal(outcome.kind, "ALREADY");
  assert.equal(next, before);
  assert.equal(menuLinkChanged(outcome), false);
});

test("a title of another season is refused and nothing changes", () => {
  const before = map([["00002", ["f1"]]]);
  const { next, outcome } = linkEpisodeByMenu(
    before,
    "e1",
    { kind: "TITLE", titleId: "00002", chapter: null },
    seasonOf,
  );
  assert.deepEqual(outcome, { kind: "OTHER_SEASON", titleId: "00002" });
  assert.equal(next, before);
});

test("a play-all button and buttons leading nowhere never link", () => {
  const before = map([]);
  const playAll = linkEpisodeByMenu(
    before,
    "e1",
    { kind: "PLAY_ALL", titleIds: ["00001.1", "00001.2"] },
    seasonOf,
  );
  assert.deepEqual(playAll.outcome, { kind: "PLAY_ALL" });
  assert.equal(playAll.next, before);
  for (const choice of [
    { kind: "NONE" as const },
    { kind: "PAGE" as const, page: 2 },
  ]) {
    const result = linkEpisodeByMenu(before, "e1", choice, seasonOf);
    assert.deepEqual(result.outcome, { kind: "NOTHING" });
    assert.equal(result.next, before);
  }
});

test("undo of a link leaves the title without the episode", () => {
  const { next, outcome } = linkEpisodeByMenu(
    map([]),
    "e1",
    { kind: "TITLE", titleId: "00001.1", chapter: null },
    seasonOf,
  );
  assert.deepEqual(plain(undoMenuLink(next, "e1", outcome)), {});
});

test("undo of an added episode keeps the title's other episode", () => {
  const { next, outcome } = linkEpisodeByMenu(
    map([["00001.1", ["e1"]]]),
    "e2",
    { kind: "TITLE", titleId: "00001.1", chapter: null },
    seasonOf,
  );
  assert.deepEqual(plain(undoMenuLink(next, "e2", outcome)), {
    "00001.1": ["e1"],
  });
});

test("undo of a move puts the episode back on its old title", () => {
  const { next, outcome } = linkEpisodeByMenu(
    map([
      ["00001.1", ["e1"]],
      ["00001.3", ["e3"]],
    ]),
    "e1",
    { kind: "TITLE", titleId: "00001.2", chapter: null },
    seasonOf,
  );
  assert.deepEqual(plain(undoMenuLink(next, "e1", outcome)), {
    "00001.1": ["e1"],
    "00001.3": ["e3"],
  });
});

test("undo of a move restores the episode's old place on its title", () => {
  const { next, outcome } = linkEpisodeByMenu(
    map([["00001.1", ["e1", "e2", "e3"]]]),
    "e2",
    { kind: "TITLE", titleId: "00001.2", chapter: null },
    seasonOf,
  );
  assert.deepEqual(plain(undoMenuLink(next, "e2", outcome)), {
    "00001.1": ["e1", "e2", "e3"],
  });
});

test("undo keeps edits made after the click", () => {
  const { next, outcome } = linkEpisodeByMenu(
    map([]),
    "e1",
    { kind: "TITLE", titleId: "00001.1", chapter: null },
    seasonOf,
  );
  const edited = new Map(next).set("00001.2", ["e2"]);
  assert.deepEqual(plain(undoMenuLink(edited, "e1", outcome)), {
    "00001.2": ["e2"],
  });
});

test("undo leaves an episode alone once it is no longer on that title", () => {
  const { outcome } = linkEpisodeByMenu(
    map([]),
    "e1",
    { kind: "TITLE", titleId: "00001.1", chapter: null },
    seasonOf,
  );
  const moved = map([["00001.4", ["e1"]]]);
  assert.equal(undoMenuLink(moved, "e1", outcome), moved);
});

test("the next episode to link is the first unlinked one after the current", () => {
  const episodes = [
    { id: "e1", season: "Season 1", seasonNumber: 1 },
    { id: "e2", season: "Season 1", seasonNumber: 1 },
    { id: "e3", season: "Season 1", seasonNumber: 1 },
    { id: "f1", season: "Season 2", seasonNumber: 2 },
  ];
  const assignments = map([["00001.1", ["e1", "e3"]]]);
  assert.equal(nextUnlinkedEpisode(episodes, assignments, "e1"), "e2");
  assert.equal(nextUnlinkedEpisode(episodes, assignments, "e2"), "f1");
  // It wraps to the start once the end is passed.
  assert.equal(
    nextUnlinkedEpisode(episodes, map([["00001.1", ["e3", "f1"]]]), "f1"),
    "e1",
  );
  // Only the shown season is offered.
  assert.equal(
    nextUnlinkedEpisode(episodes, assignments, "e2", "Season 1"),
    "e2",
  );
  assert.equal(
    nextUnlinkedEpisode(
      episodes,
      map([["00001.1", ["e1", "e2", "e3"]]]),
      "e3",
      "Season 1",
    ),
    null,
  );
  assert.equal(nextUnlinkedEpisode(episodes, map([]), null), "e1");
});

test("a special is the next episode only when no regular one is left", () => {
  const episodes = [
    { id: "s1", season: "Season 0", seasonNumber: 0 },
    { id: "s2", season: "Season 0", seasonNumber: 0 },
    { id: "e1", season: "Season 1", seasonNumber: 1 },
    { id: "e2", season: "Season 1", seasonNumber: 1 },
    { id: "f1", season: "Season 2", seasonNumber: 2 },
  ];
  // The default is the first regular episode not linked yet.
  assert.equal(nextUnlinkedEpisode(episodes, map([]), null), "e1");
  assert.equal(
    nextUnlinkedEpisode(episodes, map([["00001.1", ["e1"]]]), null),
    "e2",
  );
  // Past the last regular episode, an earlier regular one comes first.
  assert.equal(
    nextUnlinkedEpisode(episodes, map([["00001.1", ["f1"]]]), "f1"),
    "e1",
  );
  // Every regular episode is linked: the specials are left.
  assert.equal(
    nextUnlinkedEpisode(
      episodes,
      map([
        ["00001.1", ["e1", "e2"]],
        ["00001.2", ["f1"]],
      ]),
      null,
    ),
    "s1",
  );
  // Only specials are shown.
  assert.equal(nextUnlinkedEpisode(episodes, map([]), null, "Season 0"), "s1");
  assert.equal(
    nextUnlinkedEpisode(episodes, map([["00001.1", ["s1"]]]), "s1", "Season 0"),
    "s2",
  );
});

test("unlinking drops a title left with no episode", () => {
  assert.deepEqual(
    plain(
      unlinkEpisode(
        map([
          ["00001.1", ["e1"]],
          ["00001.2", ["e2", "e3"]],
        ]),
        "e1",
      ),
    ),
    { "00001.2": ["e2", "e3"] },
  );
});

test("each title's tags list its episodes in order", () => {
  const assignments = map([
    ["00001.1", ["e1", "e2"]],
    ["00001.2", ["unknown"]],
  ]);
  assert.deepEqual(
    Object.fromEntries(
      menuTitleTags(
        assignments,
        new Map([
          ["e1", "S01E01"],
          ["e2", "S01E02"],
        ]),
      ),
    ),
    { "00001.1": ["S01E01", "S01E02"] },
  );
  assert.deepEqual(Object.fromEntries(titleOfEpisode(assignments)), {
    e1: "00001.1",
    e2: "00001.1",
    unknown: "00001.2",
  });
});

test("a title the list left out is linked only once it is listed", () => {
  const before = map([["00001.1", ["e1"]]]);
  const listed = linkListedTitle(before, "e2", "00009", "LISTED", seasonOf);
  assert.deepEqual(listed?.outcome, { kind: "LINKED", titleId: "00009" });
  assert.deepEqual(plain(listed!.next), {
    "00001.1": ["e1"],
    "00009": ["e2"],
  });
  for (const listing of ["NOT_ON_DISC", "FAILED"] as const) {
    const refused = linkListedTitle(before, "e2", "00009", listing, seasonOf);
    assert.deepEqual(refused?.outcome, {
      kind: "NOT_IMPORTABLE",
      titleId: "00009",
    });
    assert.equal(refused?.next, before);
    assert.equal(menuLinkChanged(refused!.outcome), false);
    assert.equal(undoMenuLink(before, "e2", refused!.outcome), before);
  }
  assert.equal(linkListedTitle(before, "e2", "00009", "STALE", seasonOf), null);
});
