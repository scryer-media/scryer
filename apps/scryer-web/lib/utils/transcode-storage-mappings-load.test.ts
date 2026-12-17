import assert from "node:assert/strict";
import test from "node:test";

import { storageMappingsLoad } from "./transcode-storage-mappings-load.ts";

const mapping = { scryerPrefix: "/media", hostPrefix: "/mnt/media" };

test("a stored list loads, an empty one included", () => {
  assert.deepEqual(
    storageMappingsLoad({ data: { transcodeStorageMappings: [mapping] } }),
    { ok: true, mappings: [mapping] },
  );
  assert.deepEqual(
    storageMappingsLoad({ data: { transcodeStorageMappings: [] } }),
    { ok: true, mappings: [] },
  );
});

test("an error or a response without the list is a failed load", () => {
  const error = new Error("unreachable");
  assert.deepEqual(storageMappingsLoad({ error }), { ok: false, error });
  for (const data of [
    undefined,
    null,
    {},
    { transcodeStorageMappings: null },
  ]) {
    assert.deepEqual(storageMappingsLoad({ data }), {
      ok: false,
      error: null,
    });
  }
});
