import assert from "node:assert/strict";
import test from "node:test";

import { GraphAdjacency } from "./library-graph-adjacency.ts";

test("adjacency links known nodes once and answer adjacency both ways", () => {
  const first = { from: "a", to: "b", weight: 1 };
  const relations = new GraphAdjacency(
    ["a", "b", "c"],
    [
      first,
      { from: "b", to: "a", weight: 2 },
      { from: "a", to: "a", weight: 3 },
      { from: "a", to: "missing", weight: 4 },
      { from: "c", to: "a", weight: 5 },
    ],
  );

  assert.deepEqual(relations.neighbors("a").sort(), ["b", "c"]);
  assert.deepEqual(relations.neighbors("b"), ["a"]);
  assert.deepEqual(relations.neighbors("c"), ["a"]);
  assert.deepEqual([...relations.linksOf("missing")], []);
  assert.deepEqual(relations.neighbors("missing"), []);

  // The repeat, the self-link and the link to an unknown node are left out.
  assert.equal(relations.linksOf("a").length, 2);
  const [link, ...others] = relations.linksOf("b");
  assert.deepEqual(others, []);
  assert.equal(relations.link(link), first);
  assert.ok(relations.linksOf("a").includes(link));
  assert.throws(() => relations.link(99));
});
