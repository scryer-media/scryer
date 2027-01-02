import assert from "node:assert/strict";
import test from "node:test";

import { AVAILABLE_LANGUAGES, loadLocaleDictionary } from "../i18n/index.ts";
import { followedListsEmptyKey } from "./followed-lists-empty.ts";

test("the personal tab never points at the public tab's catalog", () => {
  assert.equal(
    followedListsEmptyKey("personal", true),
    "lists.followed.emptyPersonal",
  );
  assert.equal(
    followedListsEmptyKey("personal", false),
    "lists.followed.emptyPersonal",
  );
  assert.equal(
    followedListsEmptyKey("public", true),
    "lists.followed.emptyManager",
  );
  assert.equal(followedListsEmptyKey("public", false), "lists.followed.empty");
});

test("the public tab names the places it points to as the page does", async () => {
  for (const { code } of AVAILABLE_LANGUAGES) {
    const dictionary = await loadLocaleDictionary(code);
    const text = dictionary["lists.followed.emptyManager"];
    assert.ok(text.includes(dictionary["lists.catalog.heading"]), code);
    assert.ok(text.includes(dictionary["label.custom"]), code);
  }
});
