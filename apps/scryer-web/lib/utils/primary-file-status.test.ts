import assert from "node:assert/strict";
import test from "node:test";

import { primaryFileUpdatedKey } from "./primary-file-status.ts";

test("making a file primary names what the file belongs to", () => {
  assert.equal(
    primaryFileUpdatedKey("episode-1"),
    "status.primaryEpisodeFileUpdated",
  );
  assert.equal(
    primaryFileUpdatedKey(undefined),
    "status.primaryMovieFileUpdated",
  );
});
