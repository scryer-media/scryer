import assert from "node:assert/strict";
import test from "node:test";

import { MOST_OPTICAL_PAGES, nextOpticalPage } from "./optical-pages.ts";

test("a walk goes on only to a new cursor", () => {
  const more = { endCursor: "b", hasNextPage: true };
  assert.equal(nextOpticalPage(more, null, 1), "b");
  assert.equal(nextOpticalPage(more, "a", 2), "b");
  assert.equal(nextOpticalPage({ ...more, hasNextPage: false }, null, 1), null);
  // A page that promises more without saying where would be read for ever.
  assert.equal(nextOpticalPage({ ...more, endCursor: null }, "a", 2), null);
  assert.equal(nextOpticalPage(more, "b", 2), null);
});

test("a walk reads a bounded number of pages", () => {
  let after: string | null = null;
  let read = 0;
  do {
    read += 1;
    after = nextOpticalPage(
      { endCursor: `cursor-${read}`, hasNextPage: true },
      after,
      read,
    );
  } while (after !== null);
  assert.equal(read, MOST_OPTICAL_PAGES);
});
