import assert from "node:assert/strict";
import test from "node:test";

import {
  subtitleProfileCanSave,
  subtitleProfileDeleteErrorMessage,
} from "./subtitle-profile.ts";

const refused = (extensions: Record<string, unknown>) => ({
  graphQLErrors: [
    {
      message: "validation: in use",
      extensions: {
        code: "VALIDATION_ERROR",
        reason: "SUBTITLES_PROFILE_IN_USE",
        ...extensions,
      },
    },
  ],
});
const t = (key: string, values?: Record<string, unknown>) =>
  values ? `${key} ${JSON.stringify(values)}` : key;
const messageOf = (extensions: Record<string, unknown>) =>
  subtitleProfileDeleteErrorMessage(refused(extensions), "failed", t);

test("a refused profile deletion names the library or title that uses it", () => {
  assert.equal(
    messageOf({ libraryName: "Synthetic Library" }),
    'settings.sub.profileInUseByLibrary {"library":"Synthetic Library"}',
  );
  assert.equal(
    messageOf({ titleName: "Synthetic Title" }),
    'settings.sub.profileInUseByTitle {"title":"Synthetic Title"}',
  );
  assert.equal(messageOf({}), "error.reason.SUBTITLES_PROFILE_IN_USE");
});

test("a profile is saved only with a name and a language", () => {
  assert.equal(subtitleProfileCanSave({ name: "Films", items: [{}] }), true);
  assert.equal(subtitleProfileCanSave({ name: "Films", items: [] }), false);
  assert.equal(subtitleProfileCanSave({ name: " ", items: [{}] }), false);
});
