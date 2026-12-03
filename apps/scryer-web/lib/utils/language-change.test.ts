import assert from "node:assert/strict";
import test from "node:test";
import { languageSelectAction } from "./language-change.ts";

test("offers to rehydrate when the interface already matches but metadata does not", () => {
  // A Russian browser shows a Russian interface while the instance still
  // fetches metadata in English.
  assert.equal(languageSelectAction("rus", "rus", "eng"), "rehydrate");
});

test("switches only the interface when metadata already matches", () => {
  assert.equal(languageSelectAction("rus", "eng", "rus"), "ui-only");
  assert.equal(languageSelectAction("zh-HK", "zho", "zho"), "ui-only");
});

test("does nothing when interface and metadata both match", () => {
  assert.equal(languageSelectAction("rus", "rus", "rus"), "none");
  assert.equal(languageSelectAction("zh-TW", "zh-TW", "zho"), "none");
});

test("rehydrates when the chosen language differs from metadata", () => {
  assert.equal(languageSelectAction("deu", "eng", "eng"), "rehydrate");
});

test("falls back to comparing interface languages while metadata is unknown", () => {
  assert.equal(languageSelectAction("rus", "rus", null), "none");
  assert.equal(languageSelectAction("rus", "eng", null), "rehydrate");
});
