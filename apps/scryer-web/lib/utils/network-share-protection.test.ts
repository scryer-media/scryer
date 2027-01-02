import assert from "node:assert/strict";
import test from "node:test";
import en from "../i18n/locales/en.ts";
import { networkShareProtectionLabelKey } from "./network-share-protection.ts";

test("every protection has an English label, and an unknown one has none", () => {
  for (const protection of ["ENCRYPTED", "SIGNED", "UNPROTECTED"]) {
    const key = networkShareProtectionLabelKey(protection);
    assert.ok(key && en[key]?.trim(), protection);
  }
  assert.equal(networkShareProtectionLabelKey("SOMETHING_NEW"), null);
});
