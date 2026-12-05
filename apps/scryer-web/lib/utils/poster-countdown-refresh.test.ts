import assert from "node:assert/strict";
import test from "node:test";

import type { DomainEvent } from "../reactive/domain-event-feed.ts";
import type { PosterCountdown } from "./poster-countdown.ts";
import {
  createPosterCountdownRefresher,
  forgetRefreshedPosterCountdowns,
  lifecycleDeletionDatesChangedFor,
  posterCountdownKey,
  refreshedPosterCountdown,
  storeRefreshedPosterCountdowns,
  subscribeRefreshedPosterCountdowns,
} from "./poster-countdown-refresh.ts";

function event(eventType: string, payloadJson?: unknown): DomainEvent {
  return {
    sequence: 1,
    eventId: "event-1",
    eventType,
    titleId: null,
    facet: null,
    streamKind: null,
    streamId: null,
    payloadJson,
  };
}

const datesChanged = (data: unknown) =>
  event("LIFECYCLE_DELETION_DATES_CHANGED", {
    type: "lifecycle_deletion_dates_changed",
    data,
  });

test("a surface reads again only for dates of the titles it shows", () => {
  const changed = lifecycleDeletionDatesChangedFor(
    new Set(["title-1", "title-2"]),
  );
  assert.equal(
    changed(datesChanged({ library_id: "library-1", title_ids: ["title-2"] })),
    true,
  );
  assert.equal(
    changed(datesChanged({ library_id: "library-1", title_ids: ["title-9"] })),
    false,
  );
  // A rule's settings changed, or the server's midnight passed.
  assert.equal(
    changed(datesChanged({ library_id: null, title_ids: [] })),
    true,
  );
  assert.equal(
    changed(datesChanged({ library_id: "library-1", title_ids: [] })),
    true,
  );
  assert.equal(changed(event("TITLE_UPDATED")), false);
  assert.equal(
    lifecycleDeletionDatesChangedFor(new Set())(
      datesChanged({ title_ids: [] }),
    ),
    false,
  );
});

test("countdowns read again are shared until no surface shows them", () => {
  const key = posterCountdownKey("episode", "episode-1");
  const other = posterCountdownKey("title", "title-1");
  const dated: PosterCountdown = {
    dueDate: "2026-03-10",
    daysLeft: 2,
    rolloverAt: "2026-03-09T06:00:00Z",
  };
  let notified = 0;
  const unsubscribe = subscribeRefreshedPosterCountdowns(() => {
    notified += 1;
  });
  try {
    storeRefreshedPosterCountdowns(
      "owner-a",
      [key, other],
      new Map([[key, dated]]),
    );
    assert.deepEqual(refreshedPosterCountdown(key), dated);
    assert.equal(refreshedPosterCountdown(other), null, "no longer dated");
    assert.equal(notified, 1);

    // The same answer again changes nothing and wakes no poster.
    const stored = refreshedPosterCountdown(key);
    storeRefreshedPosterCountdowns(
      "owner-b",
      [key],
      new Map([[key, { ...dated }]]),
    );
    assert.equal(refreshedPosterCountdown(key), stored);
    assert.equal(notified, 1);

    forgetRefreshedPosterCountdowns("owner-a");
    assert.equal(refreshedPosterCountdown(other), undefined);
    assert.equal(
      refreshedPosterCountdown(key),
      stored,
      "owner-b still shows it",
    );
    forgetRefreshedPosterCountdowns("owner-b");
    assert.equal(refreshedPosterCountdown(key), undefined);
  } finally {
    unsubscribe();
  }
});

function harness() {
  const timers = new Map<number, { handler: () => void; dueMs: number }>();
  let nextTimer = 1;
  const clock = { now: 0, hidden: false };
  const reads: number[] = [];
  let finishRead: (() => void) | null = null;
  const refresher = createPosterCountdownRefresher({
    refresh: () => {
      reads.push(clock.now);
      return new Promise<void>((resolve) => {
        finishRead = resolve;
      });
    },
    isHidden: () => clock.hidden,
    now: () => clock.now,
    graceMs: 1_000,
    scheduler: {
      setTimeout(handler, timeoutMs) {
        const id = nextTimer++;
        timers.set(id, { handler, dueMs: clock.now + timeoutMs });
        return id;
      },
      clearTimeout(handle) {
        timers.delete(handle as number);
      },
    },
  });
  const settle = () => new Promise<void>((resolve) => setImmediate(resolve));
  return {
    clock,
    reads,
    refresher,
    timers,
    async advanceTo(ms: number) {
      clock.now = ms;
      for (const [id, timer] of [...timers]) {
        if (timer.dueMs <= ms) {
          timers.delete(id);
          timer.handler();
        }
      }
      await settle();
    },
    async finish() {
      finishRead?.();
      finishRead = null;
      await settle();
      await settle();
    },
    settle,
  };
}

test("a change reads once, and a change during a read reads once more after it", async () => {
  const h = harness();
  h.refresher.changed();
  await h.settle();
  assert.deepEqual(h.reads, [0]);
  h.refresher.changed();
  h.refresher.changed();
  await h.settle();
  assert.equal(h.reads.length, 1, "never two reads at once");
  await h.finish();
  assert.equal(h.reads.length, 2, "one more read for the changes it missed");
  await h.finish();
  assert.equal(h.reads.length, 2);
  h.refresher.dispose();
});

test("a hidden tab reads nothing, then once on return", async () => {
  const h = harness();
  h.clock.hidden = true;
  h.refresher.changed();
  h.refresher.changed();
  await h.settle();
  assert.deepEqual(h.reads, []);
  h.clock.hidden = false;
  h.refresher.visible();
  await h.settle();
  assert.equal(h.reads.length, 1);
  await h.finish();
  h.refresher.visible();
  await h.settle();
  assert.equal(h.reads.length, 1, "nothing was missed the second time");
  h.refresher.dispose();
});

test("after a midnight the server's own announcement is the read", async () => {
  const h = harness();
  const midnight = 10_000;
  await h.advanceTo(midnight);
  h.refresher.rolledOver(midnight);
  await h.advanceTo(midnight + 200);
  h.refresher.changed();
  await h.finish();
  assert.deepEqual(h.reads, [midnight + 200]);
  await h.advanceTo(midnight + 1_000);
  assert.equal(h.reads.length, 1, "no second read for the same midnight");
  h.refresher.dispose();
});

test("after a midnight the server did not announce, one read follows", async () => {
  const h = harness();
  const midnight = 10_000;
  await h.advanceTo(midnight);
  h.refresher.rolledOver(midnight);
  await h.advanceTo(midnight + 999);
  assert.deepEqual(h.reads, []);
  await h.advanceTo(midnight + 1_000);
  assert.deepEqual(h.reads, [midnight + 1_000]);
  await h.finish();

  // Hidden at the time: one read on return instead.
  const next = midnight + 50_000;
  h.clock.hidden = true;
  await h.advanceTo(next);
  h.refresher.rolledOver(next);
  await h.advanceTo(next + 1_000);
  assert.equal(h.reads.length, 1);
  h.clock.hidden = false;
  h.refresher.visible();
  await h.settle();
  assert.equal(h.reads.length, 2);
  await h.finish();
  h.refresher.dispose();
  assert.equal(h.timers.size, 0);
});
