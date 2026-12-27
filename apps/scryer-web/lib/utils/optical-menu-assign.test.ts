import assert from "node:assert/strict";
import test from "node:test";

import { menuTitleTags, titleOfEpisode } from "./optical-menu-assign.ts";
import type { OpticalEpisodeAssignments } from "./optical-mapping.ts";

const map = (entries: [string, string[]][]): OpticalEpisodeAssignments =>
  new Map(entries);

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
