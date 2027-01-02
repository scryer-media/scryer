import assert from "node:assert/strict";
import test from "node:test";

import type { Facet } from "../types/titles.ts";
import { FACET_IDS } from "./registry.ts";
import { facetBadgeClass, facetPillStyle, facetStyle } from "./style.ts";

const UNKNOWN = "BOOK" as Facet;

test("each known facet wears its own colours", () => {
  for (const facet of FACET_IDS) {
    const token = `--scry-facet-${facet.toLowerCase()}`;
    assert.deepEqual(facetStyle(facet), {
      dot: `var(${token})`,
      bg: `var(${token}-bg)`,
      border: `var(${token}-border)`,
      text: `var(${token}-text)`,
    });
    assert.deepEqual(facetPillStyle(facet), {
      background: `var(${token}-bg)`,
      border: `1px solid var(${token}-border)`,
      color: `var(${token}-text)`,
    });
    assert.equal(
      facetBadgeClass(facet),
      `bg-[linear-gradient(135deg,rgba(var(${token}-rgb),0.96),rgba(var(${token}-rgb),0.72))] text-white`,
    );
  }
});

test("an unknown facet is neutral, as no facet is", () => {
  assert.deepEqual(facetStyle(UNKNOWN), facetStyle(null));
  assert.deepEqual(facetPillStyle(UNKNOWN), facetPillStyle(null));
  assert.equal(facetBadgeClass(UNKNOWN), facetBadgeClass(null));
  assert.ok(!Object.values(facetStyle(UNKNOWN)).join().includes("facet"));
  assert.ok(!facetBadgeClass(UNKNOWN).includes("facet"));
});
