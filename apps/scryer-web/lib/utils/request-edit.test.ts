import test from "node:test";
import assert from "node:assert/strict";

import {
  catalogAudioLanguageDraftFrom,
  INHERIT_CATALOG_AUDIO_LANGUAGES,
} from "./catalog-audio-languages.ts";
import { requestEditChanges } from "./request-edit.ts";
import {
  FOREVER_REQUEST_LEASE,
  requestLeaseDraftFromDays,
} from "./request-rule-sets.ts";

test("an edit that changes nothing sends neither the lease nor the languages", () => {
  for (const request of [
    {
      requestedLeaseDays: null,
      requestedRequiredAudioLanguages: null,
      requestedPreferredAudioLanguages: null,
    },
    {
      requestedLeaseDays: 30,
      requestedRequiredAudioLanguages: [],
      requestedPreferredAudioLanguages: ["eng"],
    },
    {
      requestedLeaseDays: 45,
      requestedRequiredAudioLanguages: ["jpn"],
      requestedPreferredAudioLanguages: [],
    },
  ]) {
    assert.deepEqual(
      requestEditChanges(
        request,
        requestLeaseDraftFromDays(request.requestedLeaseDays),
        catalogAudioLanguageDraftFrom(
          request.requestedRequiredAudioLanguages,
          request.requestedPreferredAudioLanguages,
        ),
      ),
      {},
    );
  }
});

test("an edit sends null to keep forever and to inherit languages", () => {
  assert.deepEqual(
    requestEditChanges(
      {
        requestedLeaseDays: 30,
        requestedRequiredAudioLanguages: ["jpn"],
        requestedPreferredAudioLanguages: ["eng"],
      },
      FOREVER_REQUEST_LEASE,
      INHERIT_CATALOG_AUDIO_LANGUAGES,
    ),
    {
      requestedLeaseDays: null,
      requestedRequiredAudioLanguages: null,
      requestedPreferredAudioLanguages: null,
    },
  );
});

test("an edit sends the chosen days and languages", () => {
  assert.deepEqual(
    requestEditChanges(
      {},
      { choice: "custom", customDays: 0 },
      catalogAudioLanguageDraftFrom([], ["jpn"]),
    ),
    {
      requestedLeaseDays: 1,
      requestedRequiredAudioLanguages: [],
      requestedPreferredAudioLanguages: ["jpn"],
    },
  );
});
