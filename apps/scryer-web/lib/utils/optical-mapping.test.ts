import assert from "node:assert/strict";
import test from "node:test";

import {
  opticalAssignmentsFrom,
  opticalEpisodesOfOneSeason,
  opticalMappingConfirmable,
  opticalMappingNamesUnlisted,
  opticalMappingRefusal,
  opticalMappingSelection,
  opticalMixedSeasonTitles,
  opticalTitleSeason,
  opticalTitlesGrouped,
} from "./optical-mapping.ts";

const titles = ["t1", "t2", "t3"];

test("only titles given an episode are confirmed, in disc order", () => {
  const assignments = new Map([
    ["t3", ["e3"]],
    ["t1", ["e1", "e2", "e1"]],
  ]);
  assert.deepEqual(opticalMappingSelection(titles, assignments), [
    { discTitleId: "t1", episodeIds: ["e1", "e2"] },
    { discTitleId: "t3", episodeIds: ["e3"] },
  ]);
});

test("a mapping with an episode on two titles, or none at all, is not confirmed", () => {
  assert.equal(opticalMappingConfirmable(titles, new Map()), false);
  assert.equal(
    opticalMappingConfirmable(titles, new Map([["t2", ["e1"]]])),
    true,
  );
  assert.equal(
    opticalMappingConfirmable(
      titles,
      new Map([
        ["t1", ["e1"]],
        ["t2", ["e1"]],
      ]),
    ),
    false,
  );
});

test("a confirmed selection shows again as its assignments", () => {
  assert.deepEqual(
    [
      ...opticalAssignmentsFrom([
        { discTitleId: "t1", episodeIds: ["e1"] },
        { discTitleId: "t2", episodeIds: [] },
      ]),
    ],
    [["t1", ["e1"]]],
  );
});

const seasonOf = new Map([
  ["e1", 1],
  ["e2", 1],
  ["e9", 2],
]);

test("a title takes the season of its first episode, and holds no other", () => {
  assert.equal(opticalTitleSeason([], seasonOf), null);
  assert.equal(opticalTitleSeason(["unknown", "e9"], seasonOf), 2);
  const mixed = new Map([
    ["t1", ["e1", "e9"]],
    ["t2", ["e2"]],
  ]);
  assert.deepEqual([...opticalMixedSeasonTitles(mixed, seasonOf)], ["t1"]);
  assert.equal(opticalMappingConfirmable(titles, mixed, seasonOf), false);
  assert.equal(
    opticalMappingConfirmable(
      titles,
      new Map([["t1", ["e1", "e2"]]]),
      seasonOf,
    ),
    true,
  );
});

test("a refusal marks the titles it names and those holding its episodes", () => {
  const assignments = new Map([
    ["t1", ["e1"]],
    ["t2", ["e2", "e9"]],
    ["t3", ["e3"]],
  ]);
  assert.deepEqual(
    [
      ...(opticalMappingRefusal(
        "An episode is on two titles.",
        { titleIds: [], episodeIds: ["e9"] },
        assignments,
      )?.titleIds ?? []),
    ],
    ["t2"],
  );
  assert.deepEqual(
    [
      ...(opticalMappingRefusal(
        "A title plays the others.",
        { titleIds: ["t3"], episodeIds: [] },
        assignments,
      )?.titleIds ?? []),
    ],
    ["t3"],
  );
  assert.equal(
    opticalMappingRefusal(
      "Not these titles.",
      { titleIds: [], episodeIds: [] },
      assignments,
    ),
    null,
  );
});

test("a mapping that gives episodes to a title no longer listed is not confirmed", () => {
  const assignments = new Map([
    ["t1", ["e1"]],
    ["t9", ["e2"]],
  ]);
  assert.equal(opticalMappingNamesUnlisted(titles, assignments), true);
  assert.equal(opticalMappingConfirmable(titles, assignments), false);
  // Once the title is listed again the mapping can be confirmed.
  assert.equal(opticalMappingConfirmable([...titles, "t9"], assignments), true);
  // A title left with no episodes does not hold the confirmation.
  assert.equal(
    opticalMappingConfirmable(
      titles,
      new Map([
        ["t1", ["e1"]],
        ["t9", []],
      ]),
    ),
    true,
  );
});

test("each play item's title follows its playlist in item order", () => {
  const part = (id: string, titleId: string, item: number) => ({
    id,
    partOf: { titleId, item },
  });
  const grouped = opticalTitlesGrouped([
    { id: "00001" },
    { id: "00004" },
    part("00001.2", "00001", 1),
    part("00009.1", "00009", 0),
    part("00001.1", "00001", 0),
  ]);
  assert.deepEqual(
    grouped.map((title) => title.id),
    ["00001", "00001.1", "00001.2", "00004", "00009.1"],
  );
});

test("an episode of another season replaces those of the season a title had", () => {
  const seasonOf = new Map([
    ["e1", 1],
    ["e2", 1],
    ["f1", 2],
  ]);
  assert.deepEqual(opticalEpisodesOfOneSeason(["e1"], ["e1", "e2"], seasonOf), [
    "e1",
    "e2",
  ]);
  assert.deepEqual(
    opticalEpisodesOfOneSeason(["e1", "e2"], ["e1", "e2", "f1"], seasonOf),
    ["f1"],
  );
  assert.deepEqual(opticalEpisodesOfOneSeason(["e1"], [], seasonOf), []);
  // An episode whose season is not known is kept.
  assert.deepEqual(opticalEpisodesOfOneSeason([], ["x", "e1"], seasonOf), [
    "x",
    "e1",
  ]);
});
