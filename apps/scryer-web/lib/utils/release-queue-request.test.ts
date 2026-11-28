import assert from "node:assert/strict";
import test from "node:test";

import {
  queueUnlessBusy,
  runReleaseQueueAction,
  type ReleaseQueueState,
} from "./release-queue-request.ts";

function recorder() {
  const states: ReleaseQueueState[] = [];
  return { states, set: (state: ReleaseQueueState) => states.push(state) };
}

test("a grab that succeeds marks the row queued", async () => {
  const row = recorder();
  await runReleaseQueueAction(async () => undefined, row.set);
  assert.deepEqual(row.states, ["pending", "queued"]);
});

test("a refused grab puts the row back to the queue button", async () => {
  const row = recorder();
  await runReleaseQueueAction(async () => {
    throw new Error("refused");
  }, row.set);
  assert.deepEqual(row.states, ["pending", "idle"]);
});

test("an action that throws before it starts puts the row back", async () => {
  const row = recorder();
  await runReleaseQueueAction(() => {
    throw new Error("no candidate token");
  }, row.set);
  assert.deepEqual(row.states, ["pending", "idle"]);
});

test("the row is not queued while the grab is still running", async () => {
  const row = recorder();
  let finish: () => void = () => {};
  const running = runReleaseQueueAction(
    () => new Promise<void>((resolve) => (finish = resolve)),
    row.set,
  );
  assert.deepEqual(row.states, ["pending"]);
  finish();
  await running;
  assert.deepEqual(row.states, ["pending", "queued"]);
});

test("a row asked to queue while a bulk action runs stays queueable", async () => {
  const row = recorder();
  let ran = false;
  await runReleaseQueueAction(
    () =>
      queueUnlessBusy(true, async () => {
        ran = true;
      }),
    row.set,
  );
  assert.equal(ran, false, "nothing was grabbed");
  assert.deepEqual(row.states, ["pending", "idle"]);

  const free = recorder();
  await runReleaseQueueAction(
    () =>
      queueUnlessBusy(false, async () => {
        ran = true;
      }),
    free.set,
  );
  assert.equal(ran, true);
  assert.deepEqual(free.states, ["pending", "queued"]);
});
