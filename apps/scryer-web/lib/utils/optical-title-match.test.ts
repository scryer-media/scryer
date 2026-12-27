import assert from "node:assert/strict";
import test from "node:test";

import {
  discLabelName,
  discLabelSearches,
  rankDiscLabelMatches,
} from "./optical-title-match.ts";

const title = (id: string, name: string, year: number | null = null) => ({
  id,
  name,
  year,
});

test("a volume label is reduced to the name it carries", () => {
  for (const [label, name] of [
    ["SYNTHETIC_SHOW_S01_D2", "synthetic show"],
    ["SYNTHETIC_SHOW_S1D2_NTSC", "synthetic show"],
    ["SYNTHETIC_SHOW_SEASON_3_DISC_1", "synthetic show"],
    ["Synthetic.Show.First.Season.Disc.One", "synthetic show"],
    ["SYNTHETIC_SHOW_VOL_2_PAL_R2", "synthetic show"],
    ["THE_FIXTURE_COMPLETE_SERIES_DVD_4", "the fixture"],
    ["FIXTURE_FILM_2049", "fixture film 2049"],
    ["FIXTURE_FILM_BLU_RAY", "fixture film"],
    ["DVD_VIDEO", ""],
    ["DISC1", ""],
  ] as const) {
    assert.equal(discLabelName(label), name, label);
  }
  assert.equal(discLabelName(null), "");
});

test("the library is searched for the whole name, then for less of it", () => {
  assert.deepEqual(discLabelSearches("ONE_TWO_THREE_FOUR_D1"), [
    "one two three four",
    "one two three",
    "one two",
  ]);
  assert.deepEqual(discLabelSearches("FIXTURE"), ["fixture"]);
  assert.deepEqual(discLabelSearches("DVD_VIDEO"), []);
  assert.deepEqual(discLabelSearches(null), []);
});

test("the title a label names comes first and is the match", () => {
  const found = [
    title("a", "Synthetic Show: Aftermath"),
    title("b", "The Synthetic Show"),
  ];
  const { titles, best } = rankDiscLabelMatches("SYNTHETIC_SHOW_S01_D1", found);
  assert.equal(best?.id, "b");
  assert.deepEqual(
    titles.map(({ id }) => id),
    ["b", "a"],
  );
});

test("a label that runs its words together still names its title", () => {
  assert.equal(
    rankDiscLabelMatches("SYNTHETICSHOW_D1", [title("a", "Synthetic Show")])
      .best?.id,
    "a",
  );
});

test("the year in a label tells two titles of one name apart", () => {
  const found = [
    title("old", "Fixture Film", 1984),
    title("new", "Fixture Film", 2021),
  ];
  assert.equal(
    rankDiscLabelMatches("FIXTURE_FILM_2021", found).best?.id,
    "new",
  );
  assert.equal(rankDiscLabelMatches("FIXTURE_FILM", found).best, null);
});

test("nothing is matched by a label that names none of the titles", () => {
  const found = [title("a", "It"), title("b", "Another Fixture")];
  assert.equal(rankDiscLabelMatches("IT_FOLLOWS_HERE", found).best, null);
  assert.equal(rankDiscLabelMatches("DISC1", found).best, null);
  assert.equal(rankDiscLabelMatches(null, found).best, null);
  assert.equal(rankDiscLabelMatches("SYNTHETIC", []).best, null);
});
