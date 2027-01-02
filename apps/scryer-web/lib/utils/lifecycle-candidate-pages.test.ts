import assert from "node:assert/strict";
import test from "node:test";

import {
  LIFECYCLE_CANDIDATE_PAGE_SIZE,
  NO_LIFECYCLE_CANDIDATES,
  withLifecycleCandidatePage,
  type LifecycleCandidatePages,
} from "./lifecycle-candidate-pages.ts";

type Row = { id: string };

const matching = (count: number): Row[] =>
  Array.from({ length: count }, (_, index) => ({ id: `candidate-${index}` }));

function readAll(all: Row[]) {
  const offsets: number[] = [];
  let pages: LifecycleCandidatePages<Row> = NO_LIFECYCLE_CANDIDATES;
  for (let offset: number | null = 0; offset !== null;) {
    offsets.push(offset);
    pages = withLifecycleCandidatePage(pages, {
      rows: all.slice(offset, offset + LIFECYCLE_CANDIDATE_PAGE_SIZE),
      total: all.length,
      offset,
    });
    offset = pages.nextOffset;
  }
  return { offsets, pages };
}

test("every matching candidate is reached, one page at a time", () => {
  for (const [count, offsets] of [
    [0, [0]],
    [99, [0]],
    [100, [0]],
    [101, [0, 100]],
    [202, [0, 100, 200]],
  ] as const) {
    const all = matching(count);
    const read = readAll(all);
    assert.deepEqual(read.offsets, offsets);
    assert.deepEqual(read.pages.rows, all);
    assert.equal(read.pages.total, count);
  }
});

test("a candidate that moved between pages is kept once", () => {
  const first = withLifecycleCandidatePage<Row>(NO_LIFECYCLE_CANDIDATES, {
    rows: matching(100),
    total: 102,
    offset: 0,
  });
  const second = withLifecycleCandidatePage(first, {
    rows: [{ id: "candidate-99" }, { id: "candidate-100" }],
    total: 102,
    offset: 100,
  });
  assert.equal(second.rows.length, 101);
  assert.equal(second.rows.at(-1)?.id, "candidate-100");
  assert.equal(second.nextOffset, null);
});

test("reading the first page again starts the list over", () => {
  const { pages } = readAll(matching(150));
  const again = withLifecycleCandidatePage(pages, {
    rows: matching(3),
    total: 3,
    offset: 0,
  });
  assert.deepEqual(again.rows, matching(3));
  assert.equal(again.total, 3);
});
