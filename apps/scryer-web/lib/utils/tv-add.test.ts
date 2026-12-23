import assert from "node:assert/strict";
import { test } from "node:test";

import {
  catalogAudioLanguagesForSubmit,
  INHERIT_CATALOG_AUDIO_LANGUAGES,
} from "./catalog-audio-languages.ts";
import {
  tvAddStep,
  tvDefaultQualityProfileId,
  tvLikelyFirst,
  tvPreferredAudioTicked,
  tvRatingOfTen,
  tvRequiredAudioTicked,
  tvToggled,
} from "./tv-add.ts";

test("a history entry names a step only when it is one", () => {
  assert.equal(tvAddStep("monitor"), "monitor");
  assert.equal(tvAddStep("elsewhere"), null);
  assert.equal(tvAddStep(undefined), null);
});

test("the default quality profile is the scope's, then the instance's, then the first", () => {
  const profiles = [{ id: "alder" }, { id: "birch" }, { id: "cedar" }];
  assert.equal(
    tvDefaultQualityProfileId("SERIES", {
      globalProfileId: "birch",
      profiles,
      categorySelections: [{ scope: "SERIES", effectiveProfileId: "cedar" }],
    }),
    "cedar",
  );
  assert.equal(
    tvDefaultQualityProfileId("MOVIE", {
      globalProfileId: "birch",
      profiles,
      categorySelections: [{ scope: "SERIES", effectiveProfileId: "cedar" }],
    }),
    "birch",
  );
  assert.equal(tvDefaultQualityProfileId("MOVIE", { profiles }), "alder");
  assert.equal(tvDefaultQualityProfileId("MOVIE", null), "");
});

test("a default that names a removed quality profile is passed over", () => {
  assert.equal(
    tvDefaultQualityProfileId("MOVIE", {
      globalProfileId: "birch",
      profiles: [{ id: "alder" }, { id: "birch" }],
      categorySelections: [{ scope: "MOVIE", effectiveProfileId: "gone" }],
    }),
    "birch",
  );
});

test("toggling adds last and takes out", () => {
  assert.deepEqual(tvToggled(["a", "b"], "c"), ["a", "b", "c"]);
  assert.deepEqual(tvToggled(["a", "b", "c"], "b"), ["a", "c"]);
});

test("ticking a required language chooses it, and unticking the last inherits again", () => {
  const one = tvRequiredAudioTicked(INHERIT_CATALOG_AUDIO_LANGUAGES, "jpn");
  assert.equal(one.requiredMode, "choose");
  assert.deepEqual(catalogAudioLanguagesForSubmit(one), { required: ["jpn"] });
  const none = tvRequiredAudioTicked(one, "jpn");
  assert.equal(none.requiredMode, "inherit");
  assert.deepEqual(catalogAudioLanguagesForSubmit(none), {});
});

test("ticking a language after requiring none chooses languages", () => {
  const ticked = tvRequiredAudioTicked(
    { ...INHERIT_CATALOG_AUDIO_LANGUAGES, requiredMode: "none" },
    "eng",
  );
  assert.deepEqual(catalogAudioLanguagesForSubmit(ticked), {
    required: ["eng"],
  });
});

test("preferred languages keep the order they were ticked in", () => {
  let draft = tvPreferredAudioTicked(INHERIT_CATALOG_AUDIO_LANGUAGES, "jpn");
  draft = tvPreferredAudioTicked(draft, "eng");
  assert.deepEqual(catalogAudioLanguagesForSubmit(draft), {
    preferred: ["jpn", "eng"],
  });
  draft = tvPreferredAudioTicked(draft, "jpn");
  draft = tvPreferredAudioTicked(draft, "eng");
  assert.equal(draft.preferredMode, "inherit");
});

test("a long list starts with the likely choices, each once", () => {
  const options = ["original", "ara", "deu", "eng", "jpn"].map((code) => ({
    code,
  }));
  assert.deepEqual(
    tvLikelyFirst(options, ["jpn", "original", "deu", "eng", "deu"]).map(
      (option) => option.code,
    ),
    ["jpn", "original", "deu", "eng", "ara"],
  );
  assert.deepEqual(
    tvLikelyFirst(options, [null, "unknown", undefined]).map(
      (option) => option.code,
    ),
    ["original", "ara", "deu", "eng", "jpn"],
  );
});

test("the rating shown is out of ten, from the source that comes first", () => {
  assert.equal(
    tvRatingOfTen([
      { source: "tmdb", normalized: 0.5 },
      { source: "imdb", normalized: 0.75 },
    ]),
    7.5,
  );
  assert.equal(tvRatingOfTen([{ source: "tmdb", normalized: 8 }]), 8);
  assert.equal(tvRatingOfTen([{ source: "tmdb", normalized: 0 }]), null);
  assert.equal(tvRatingOfTen([]), null);
});
