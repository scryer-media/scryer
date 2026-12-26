import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { buildSchema, isEnumType } from "graphql";
import en from "../i18n/locales/en.ts";
import type { MediaDvdNavigationWarning } from "../types/media-analysis.ts";
import { probeWarningText } from "./probe-warning.ts";

const t = (key: string) => (en as Record<string, string>)[key] ?? "";

test("every DVD navigation warning of the schema has its own sentence", () => {
  const schema = buildSchema(
    readFileSync(
      new URL("../../../../api/graphql/schema.graphql", import.meta.url),
      "utf8",
    ),
  );
  const type = schema.getType("MediaDvdNavigationWarningValue");
  assert.ok(isEnumType(type));
  const sentences = type.getValues().map((value) =>
    probeWarningText(
      {
        message: "Server sentence",
        dvdNavigation: value.name as MediaDvdNavigationWarning,
      },
      t,
    ),
  );
  assert.equal(sentences.length, 10);
  assert.equal(new Set(sentences).size, 10);
  assert.ok(!sentences.includes("Server sentence"));
  assert.ok(!sentences.includes(""));
});

test("a warning this version does not know keeps the server sentence", () => {
  const message = "Server sentence";
  assert.equal(probeWarningText({ message, dvdNavigation: null }, t), message);
  assert.equal(
    probeWarningText(
      {
        message,
        dvdNavigation: "SOMETHING_LATER" as MediaDvdNavigationWarning,
      },
      t,
    ),
    message,
  );
});
