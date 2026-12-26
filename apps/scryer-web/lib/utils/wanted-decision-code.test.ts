import assert from "node:assert/strict";
import test from "node:test";

import en from "../i18n/locales/en.ts";
import {
  WANTED_DECISION_CODES,
  wantedDecisionCode,
  wantedDecisionText,
  wantedDecisionTone,
} from "./wanted-decision-code.ts";

const translations = en as Record<string, string>;

test("every known decision code converts and names an existing key", () => {
  assert.equal(
    new Set(WANTED_DECISION_CODES).size,
    WANTED_DECISION_CODES.length,
  );
  for (const code of WANTED_DECISION_CODES) {
    assert.equal(wantedDecisionCode(code), code);
    const text = wantedDecisionText(code, (key) => key);
    assert.ok(translations[text], `${code} -> ${text}`);
  }
});

test("tones and labels follow the code", () => {
  const t = (key: string) => translations[key] ?? key;
  assert.equal(wantedDecisionTone("eligible"), "success");
  assert.equal(wantedDecisionTone("accept_upgrade"), "success");
  assert.equal(wantedDecisionTone("title_mismatch"), "danger");
  assert.equal(wantedDecisionTone("repack_group_mismatch"), "danger");
  assert.equal(wantedDecisionTone("reject_cooldown"), "warning");
  assert.equal(wantedDecisionTone("download_client_unavailable"), "warning");
  assert.equal(wantedDecisionTone("already_active"), "neutral");
  assert.equal(wantedDecisionText("title_mismatch", t), "Title mismatch");
  assert.equal(wantedDecisionText("db_blocklisted", t), "Blocklisted");
  assert.equal(
    wantedDecisionText("episode_not_monitored", t),
    "Episode not monitored",
  );
});

test("an unknown code is neutral and shown as sent", () => {
  for (const code of ["something_newer", "toString", ""]) {
    assert.equal(wantedDecisionCode(code), null);
    assert.equal(wantedDecisionTone(code), "neutral");
    assert.equal(
      wantedDecisionText(code, (key) => key),
      code,
    );
  }
  assert.equal(wantedDecisionCode(null), null);
});
