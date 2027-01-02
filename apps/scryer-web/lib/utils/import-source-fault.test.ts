import test from "node:test";
import assert from "node:assert/strict";
import { t } from "../i18n/index.ts";
import {
  IMPORT_SOURCE_FAULT_KEYS,
  importSourceFaultLabelKey,
} from "./import-source-fault.ts";

test("every source fault has its own label", () => {
  const labels = Object.values(IMPORT_SOURCE_FAULT_KEYS).map((key) => {
    const label = t(key, "eng");
    assert.notEqual(label, key);
    return label;
  });
  assert.equal(new Set(labels).size, labels.length);
  for (const code of Object.keys(IMPORT_SOURCE_FAULT_KEYS))
    assert.equal(
      importSourceFaultLabelKey(code),
      `importHistory.sourceFault.${code}`,
    );
});

test("an unknown or absent source fault has no label", () => {
  for (const code of ["IMPORT_SOURCE_FUTURE", "toString", "", null, undefined])
    assert.equal(importSourceFaultLabelKey(code), null);
});
