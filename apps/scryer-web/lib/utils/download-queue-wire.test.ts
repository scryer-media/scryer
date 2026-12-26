import assert from "node:assert/strict";
import { test } from "node:test";
import { DOWNLOAD_ATTENTION_REASON_CODES } from "../constants/download-attention-reasons.ts";
import {
  activeImportStreamsFromWire,
  attentionReasonCodeFromWire,
  downloadDisplayStateFromWire,
  downloadQueueItemFromWire,
  downloadQueueItemsFromWire,
  titleMatchTypeFromWire,
  type ActiveImportStreamWire,
  type DownloadQueueItemWire,
} from "./download-queue-wire.ts";

function wireItem(
  overrides: Partial<DownloadQueueItemWire> = {},
): DownloadQueueItemWire {
  return {
    id: "queue-1",
    facet: "ANIME",
    displayState: "IMPORT_BLOCKED",
    attentionReasonCode: "IMPORT_DISC_TITLE_UNCLEAR",
    trackedMatchType: "UNMATCHED",
    ...overrides,
  } as DownloadQueueItemWire;
}

test("a display state is read exactly, and any other value is unknown", () => {
  assert.equal(
    downloadDisplayStateFromWire("IMPORTED_SEEDING"),
    "IMPORTED_SEEDING",
  );
  for (const value of ["importing", "TELEPORTING", "toString", "", null]) {
    assert.equal(downloadDisplayStateFromWire(value), "UNKNOWN");
  }
});

test("a match type is read exactly, and any other value is none", () => {
  assert.equal(titleMatchTypeFromWire("UNMATCHED"), "UNMATCHED");
  for (const value of ["unmatched", "GUESSED", "toString", "", null]) {
    assert.equal(titleMatchTypeFromWire(value), null);
  }
});

test("every known attention code is kept as the server spells it", () => {
  for (const code of DOWNLOAD_ATTENTION_REASON_CODES) {
    assert.equal(attentionReasonCodeFromWire(code), code);
  }
  assert.equal(
    new Set(DOWNLOAD_ATTENTION_REASON_CODES).size,
    DOWNLOAD_ATTENTION_REASON_CODES.length,
  );
});

test("a code a download client made up is unknown, not absent", () => {
  assert.equal(attentionReasonCodeFromWire("WAITING_FOR_VOLUMES"), "UNKNOWN");
  assert.equal(attentionReasonCodeFromWire("toString"), "UNKNOWN");
  assert.equal(attentionReasonCodeFromWire(null), null);
  assert.equal(attentionReasonCodeFromWire(undefined), null);
  assert.equal(attentionReasonCodeFromWire(""), null);
});

test("a download whose codes are all known keeps its identity", () => {
  const wire = wireItem();
  assert.equal(downloadQueueItemFromWire(wire), wire);
  const quiet = wireItem({ attentionReasonCode: null, facet: null });
  assert.equal(downloadQueueItemFromWire(quiet), quiet);
});

test("unknown codes on a download are read without touching the rest", () => {
  const wire = wireItem({
    facet: "MUSIC",
    displayState: "TELEPORTING",
    attentionReasonCode: "HTTP_FUTURE",
    trackedMatchType: "GUESSED",
  });
  assert.deepEqual(downloadQueueItemFromWire(wire), {
    ...wire,
    facet: null,
    displayState: "UNKNOWN",
    attentionReasonCode: "UNKNOWN",
    trackedMatchType: null,
  });
  assert.deepEqual(downloadQueueItemsFromWire(undefined), []);
});

test("an active import keeps a known facet and drops an unknown one", () => {
  const stream = { importId: "import-1" } as unknown as ActiveImportStreamWire;
  assert.deepEqual(
    activeImportStreamsFromWire([
      { ...stream, facet: "MOVIE" },
      { ...stream, facet: "MUSIC" },
    ]).map(({ facet }) => facet),
    ["MOVIE", null],
  );
  assert.deepEqual(activeImportStreamsFromWire(null), []);
});
