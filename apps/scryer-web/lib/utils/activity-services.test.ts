import assert from "node:assert/strict";
import test from "node:test";

import en from "../i18n/locales/en.ts";
import {
  applyServiceStatus,
  normalizeServiceStatus,
  normalizeServiceStatuses,
  SERVICE_KEYS,
  SERVICE_NAME_KEYS,
  SERVICE_STATE_KEYS,
  type ServiceStatus,
} from "./activity-services.ts";

function status(overrides: Partial<ServiceStatus> = {}): ServiceStatus {
  return {
    key: "WANTED_WALK",
    state: "IDLE",
    lastActivityAt: null,
    nextWakeAt: null,
    lastError: null,
    activeRunId: null,
    ...overrides,
  };
}

test("service statuses the client does not know are left out", () => {
  assert.deepEqual(
    normalizeServiceStatuses([
      { key: "WANTED_WALK", state: "WORKING", activeRunId: "run-1" },
      { key: "SOMETHING_NEW", state: "IDLE" },
      { key: "TITLE_HYDRATION", state: "SLEEPING" },
      null,
    ]),
    [status({ state: "WORKING", activeRunId: "run-1" })],
  );
  assert.equal(normalizeServiceStatus("WANTED_WALK"), null);
});

test("a status replaces its service's and keeps the list order", () => {
  const first = applyServiceStatus(
    [],
    status({ key: "POSTER_OVERLAYS", state: "WORKING" }),
  );
  const second = applyServiceStatus(first, status({ key: "WANTED_WALK" }));
  assert.deepEqual(
    second.map((item) => item.key),
    ["WANTED_WALK", "POSTER_OVERLAYS"],
  );
  const third = applyServiceStatus(
    second,
    status({ key: "POSTER_OVERLAYS", state: "FAILING", lastError: "boom" }),
  );
  assert.equal(third.length, 2);
  assert.equal(third[1]?.state, "FAILING");
  assert.equal(third[1]?.lastError, "boom");
});

test("a repeated status leaves the list as it was", () => {
  const list = applyServiceStatus([], status());
  assert.equal(applyServiceStatus(list, status()), list);
});

test("every service and state has English copy", () => {
  for (const key of SERVICE_KEYS) {
    assert.ok(en[SERVICE_NAME_KEYS[key] as keyof typeof en], key);
  }
  for (const key of Object.values(SERVICE_STATE_KEYS)) {
    assert.ok(en[key as keyof typeof en], key);
  }
});
