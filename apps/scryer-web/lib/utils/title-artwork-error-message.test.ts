import assert from "node:assert/strict";
import test from "node:test";

import en from "../i18n/locales/en.ts";
import {
  TITLE_ARTWORK_REFUSAL_KEYS,
  titleArtworkErrorMessage,
  titleArtworkRefusalReason,
} from "./title-artwork-error-message.ts";

const dictionary = en as Record<string, string>;
const t = (key: string) => dictionary[key] ?? key;

function refusal(message: string, extensions: Record<string, unknown>) {
  return { graphQLErrors: [{ message, extensions }] };
}

test("every artwork refusal has English copy", () => {
  for (const [reason, key] of Object.entries(TITLE_ARTWORK_REFUSAL_KEYS)) {
    assert.ok(dictionary[key], `${reason} has no English copy`);
  }
});

test("a named artwork refusal is shown in translation, whatever the sentence says", () => {
  for (const [reason, code] of [
    ["TITLE_ARTWORK_UNAVAILABLE", "VALIDATION_ERROR"],
    ["TITLE_ARTWORK_FETCH_FAILED", "VALIDATION_ERROR"],
    ["TITLE_ARTWORK_NOT_FOUND", "NOT_FOUND"],
  ] as const) {
    const error = refusal("validation: Lantern Harbor poster went away", {
      code,
      reason,
    });

    assert.equal(titleArtworkRefusalReason(error), reason);
    assert.equal(
      titleArtworkErrorMessage(error, t, "Could not change"),
      dictionary[TITLE_ARTWORK_REFUSAL_KEYS[reason]],
    );
  }
});

test("an unknown reason shows the server's sentence", () => {
  const error = refusal("validation: something new went wrong", {
    code: "VALIDATION_ERROR",
    reason: "TITLE_ARTWORK_SOMETHING_NEW",
  });

  assert.equal(titleArtworkRefusalReason(error), null);
  assert.equal(
    titleArtworkErrorMessage(error, t, "Could not change"),
    "something new went wrong",
  );
});

test("a reason is never read from the sentence", () => {
  const error = refusal("TITLE_ARTWORK_UNAVAILABLE", {
    code: "VALIDATION_ERROR",
  });

  assert.equal(titleArtworkRefusalReason(error), null);
  assert.equal(
    titleArtworkRefusalReason(new Error("TITLE_ARTWORK_UNAVAILABLE")),
    null,
  );
});
