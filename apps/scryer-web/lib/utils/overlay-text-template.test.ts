import assert from "node:assert/strict";
import test from "node:test";

import {
  matchOverlayFields,
  overlayFieldAtCursor,
  splitOverlayText,
} from "./overlay-text-template.ts";

const known = new Set(["audio_label", "audio_channels", "edition_label"]);

/** Splits `text|more` into the text and its cursor. */
function at(marked: string) {
  const cursor = marked.indexOf("|");
  assert.ok(
    cursor >= 0 && marked.indexOf("|", cursor + 1) < 0,
    `exactly one cursor marker in ${marked}`,
  );
  const text = marked.slice(0, cursor) + marked.slice(cursor + 1);
  const found = overlayFieldAtCursor(text, cursor);
  return (
    found && {
      query: found.query,
      replaced: text.slice(found.start, found.end),
    }
  );
}

test("placeholders naming a known field are tokens", () => {
  assert.deepEqual(splitOverlayText("In {{ audio_label }} now", known), [
    { text: "In ", isToken: false },
    { text: "{{ audio_label }}", isToken: true },
    { text: " now", isToken: false },
  ]);
});

test("unknown, unclosed and single-brace text is plain", () => {
  for (const text of [
    "{{audio_labe}} x",
    "{{audio_label",
    "{audio_label}",
    "}} {{",
    "",
  ]) {
    const segments = splitOverlayText(text, known);
    assert.equal(segments.map((part) => part.text).join(""), text);
    assert.ok(
      segments.every((part) => !part.isToken),
      text,
    );
  }
});

test("an unclosed placeholder does not hide the one before it", () => {
  assert.deepEqual(splitOverlayText("{{audio_label}}{{aud", known), [
    { text: "{{audio_label}}", isToken: true },
    { text: "{{aud", isToken: false },
  ]);
});

test("a placeholder is completed from its opening braces on", () => {
  assert.deepEqual(at("{{|"), { query: "", replaced: "{{" });
  assert.deepEqual(at("In {{Edition_labe|"), {
    query: "edition_labe",
    replaced: "{{Edition_labe",
  });
  assert.deepEqual(at("{{audio_label}} {{au| now"), {
    query: "au",
    replaced: "{{au",
  });
});

test("completing inside a placeholder replaces all of it", () => {
  assert.deepEqual(at("{{aud|io_label}} x"), {
    query: "aud",
    replaced: "{{audio_label}}",
  });
  assert.deepEqual(at("{{aud|io_label}"), {
    query: "aud",
    replaced: "{{audio_label}",
  });
  // The next placeholder is left alone.
  assert.deepEqual(at("{{au|{{edition_label}}"), {
    query: "au",
    replaced: "{{au",
  });
});

test("nothing is completed outside a placeholder", () => {
  for (const marked of [
    "|",
    "au|",
    "{au|",
    "{{audio_label}}|",
    "{{a b|",
    "|{{a",
  ]) {
    assert.equal(at(marked), null, marked);
  }
});

test("fields starting with the query come first", () => {
  const fields = ["hdr_label", "edition_label", "label_x"].map((field) => ({
    field,
  }));
  const names = (query: string) =>
    matchOverlayFields(fields, query).map(({ field }) => field);
  assert.deepEqual(names("label"), ["label_x", "hdr_label", "edition_label"]);
  assert.deepEqual(names(""), ["hdr_label", "edition_label", "label_x"]);
  assert.deepEqual(names("zzz"), []);
});
