import assert from "node:assert/strict";
import test from "node:test";

import { getDefaultIndexerRouting } from "../constants/indexers.ts";
import {
  buildIndexerRoutingState,
  serializeIndexerRoutingEntries,
} from "./indexer-routing.ts";

test("a scope's routing orders saved indexers by priority and gives the rest the scope defaults", () => {
  const state = buildIndexerRoutingState(
    ["general", "anime-only", "new"],
    [
      {
        indexerId: "anime-only",
        enabled: false,
        categories: ["5070"],
        priority: 1,
      },
      {
        indexerId: "general",
        enabled: true,
        categories: ["2000"],
        priority: 2,
      },
    ],
    "MOVIE",
  );

  assert.deepEqual(
    state.order.filter((id) => id !== "new"),
    ["anime-only", "general"],
  );
  assert.equal(state.order.length, 3);
  assert.deepEqual(state.routing["anime-only"], {
    enabled: false,
    categories: ["5070"],
    priority: 1,
  });
  assert.deepEqual(state.routing.new, getDefaultIndexerRouting("MOVIE"));
});

test("saved entries list every indexer once, numbered by their place in the order", () => {
  const routing = {
    general: { enabled: true, categories: ["2000"], priority: 9 },
    "anime-only": { enabled: false, categories: ["5070"], priority: 3 },
  };

  const entries = serializeIndexerRoutingEntries(
    ["general", "anime-only", "new"],
    routing,
    ["anime-only", "general", "anime-only"],
    "SERIES",
  );

  assert.deepEqual(entries, [
    {
      indexerId: "anime-only",
      enabled: false,
      categories: ["5070"],
      priority: 1,
    },
    { indexerId: "general", enabled: true, categories: ["2000"], priority: 2 },
    {
      indexerId: "new",
      enabled: true,
      categories: getDefaultIndexerRouting("SERIES").categories,
      priority: 3,
    },
  ]);
});

test("a library's saved list reads back as the same entries", () => {
  const saved = [
    { indexerId: "b", enabled: false, categories: ["5000"], priority: 1 },
    { indexerId: "a", enabled: true, categories: ["5070"], priority: 2 },
  ];
  const state = buildIndexerRoutingState(["a", "b"], saved, "ANIME");

  assert.deepEqual(
    serializeIndexerRoutingEntries(
      ["a", "b"],
      state.routing,
      state.order,
      "ANIME",
    ),
    saved,
  );
});
