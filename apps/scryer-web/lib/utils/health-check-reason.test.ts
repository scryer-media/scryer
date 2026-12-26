import assert from "node:assert/strict";
import test from "node:test";

import en from "../i18n/locales/en.ts";
import {
  healthCheckMessage,
  parseHealthCheckFacts,
} from "./health-check-reason.ts";

const translate = (
  key: string,
  values?: Record<string, string | number | boolean | null | undefined>,
) => `${key}:${JSON.stringify(values ?? {})}`;

test("a known reason is translated with its counts", () => {
  assert.equal(
    healthCheckMessage(
      {
        reason: "ARCHIVE_WORKSPACE_UNMARKED_ENTRIES",
        facts: { unmarked: 4 },
        message: "server sentence",
      },
      translate,
    ),
    'jobs.healthCheckReason.ARCHIVE_WORKSPACE_UNMARKED_ENTRIES:{"unmarked":4}',
  );
});

test("unreadable media types are translated with both counts", () => {
  assert.equal(
    healthCheckMessage(
      {
        reason: "CATALOG_FACET_UNREADABLE",
        facts: { titles: 2, libraries: 1 },
        message: "server sentence",
      },
      translate,
    ),
    'jobs.healthCheckReason.CATALOG_FACET_UNREADABLE:{"titles":2,"libraries":1}',
  );
});

test("a network share that gives no answer is explained in the reader's language", () => {
  for (const reason of [
    "FS_SAFETY_NETWORK_SHARE_NOT_CONNECTED",
    "FS_SAFETY_NETWORK_SHARE_ACCESS_DENIED",
    "FS_SAFETY_NETWORK_SHARE_UNREACHABLE",
    "FS_SAFETY_NETWORK_SHARE_UNREADABLE",
  ]) {
    assert.equal(
      healthCheckMessage(
        { reason, facts: {}, message: "server sentence" },
        (key) => en[key] ?? "missing",
      ),
      en[`error.reason.${reason}`],
    );
    assert.ok(en[`error.reason.${reason}`]);
  }
});

test("an unknown or missing reason shows the server sentence", () => {
  for (const reason of [undefined, null, "SOMETHING_NEW"]) {
    assert.equal(
      healthCheckMessage({ reason, message: "server sentence" }, translate),
      "server sentence",
    );
  }
});

test("facts keep only finite counts", () => {
  assert.deepEqual(
    parseHealthCheckFacts({ blocked: 2, label: "x", bad: Number.NaN }),
    { blocked: 2 },
  );
  assert.deepEqual(parseHealthCheckFacts(null), {});
  assert.deepEqual(parseHealthCheckFacts([1]), {});
});
