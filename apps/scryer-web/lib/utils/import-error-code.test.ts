import assert from "node:assert/strict";
import test from "node:test";

import en from "../i18n/locales/en.ts";
import {
  IMPORT_ERROR_CODES,
  importErrorCodeFromWire,
  importErrorCodeText,
} from "./import-error-code.ts";

const translations: Record<string, string> = en;
const t = (key: string) => {
  assert.ok(translations[key], `missing ${key}`);
  return translations[key];
};

test("every import error but the unknown one is said in words", () => {
  for (const code of IMPORT_ERROR_CODES) {
    assert.equal(importErrorCodeFromWire(code), code);
    const text = importErrorCodeText(code, t);
    if (code === "UNKNOWN") assert.equal(text, code);
    else assert.notEqual(text, code);
  }
});

test("a code this client does not know is shown as sent", () => {
  for (const code of ["SOME_FUTURE_CODE", "toString"]) {
    assert.equal(importErrorCodeFromWire(code), null);
    assert.equal(importErrorCodeText(code, t), code);
  }
});
