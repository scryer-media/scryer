import assert from "node:assert/strict";
import test from "node:test";

import { RefreshWindow } from "./refresh-window.ts";

test("changes inside the window are read once, when it closes", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout", "Date"], now: 1_000 });
  const window = new RefreshWindow(2_000);
  let reads = 0;
  const read = () => {
    window.open();
    reads += 1;
  };
  const changed = () => {
    if (window.isOpen()) window.whenClosed(read);
    else read();
  };

  changed();
  assert.equal(reads, 1);
  t.mock.timers.tick(500);
  changed();
  changed();
  assert.equal(reads, 1);
  t.mock.timers.tick(1_499);
  assert.equal(reads, 1);
  t.mock.timers.tick(1);
  assert.equal(reads, 2);

  // Nothing further changed, so nothing further is read.
  t.mock.timers.tick(60_000);
  assert.equal(reads, 2);
  assert.equal(window.isOpen(), false);
});

test("a read that starts first answers the one waiting for the close", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout", "Date"], now: 1_000 });
  const window = new RefreshWindow(2_000);
  let late = 0;
  window.open();
  window.whenClosed(() => {
    late += 1;
  });
  t.mock.timers.tick(1_000);
  window.open();
  t.mock.timers.tick(10_000);
  assert.equal(late, 0);
});

test("a reset drops the waiting read and closes the window", (t) => {
  t.mock.timers.enable({ apis: ["setTimeout", "Date"], now: 1_000 });
  const window = new RefreshWindow(2_000);
  let late = 0;
  window.open();
  window.whenClosed(() => {
    late += 1;
  });
  window.reset();
  assert.equal(window.isOpen(), false);
  t.mock.timers.tick(10_000);
  assert.equal(late, 0);
});
