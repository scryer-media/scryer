import assert from "node:assert/strict";
import test from "node:test";
import {
  createNotificationCenter,
  DISMISSED_NOTIFICATION_TTL_MS,
  MAX_DISMISSED_NOTIFICATIONS,
  notificationBadgeCount,
} from "./notification-center.ts";

function clock(start = 1_000_000) {
  let value = start;
  return {
    now: () => value,
    advance: (ms: number) => {
      value += ms;
    },
  };
}

test("a dismissed toast is listed newest first and counts until seen", () => {
  const center = createNotificationCenter(clock().now);
  center.recordDismissed({ id: 1, tone: "success", title: "First" });
  center.recordDismissed({ id: 2, tone: "error", title: "Second" });

  const { dismissed } = center.getSnapshot();
  assert.deepEqual(
    dismissed.map((entry) => entry.title),
    ["Second", "First"],
  );
  assert.equal(notificationBadgeCount(center.getSnapshot()), 2);

  center.markAllSeen();
  assert.equal(notificationBadgeCount(center.getSnapshot()), 0);
  assert.equal(center.getSnapshot().dismissed.length, 2);
});

test("a toast id recorded again replaces its earlier entry", () => {
  const center = createNotificationCenter(clock().now);
  center.recordDismissed({ id: "status", tone: "info", title: "Old" });
  center.recordDismissed({ id: 3, tone: "info", title: "Other" });
  center.recordDismissed({ id: "status", tone: "warning", title: "New" });

  const { dismissed } = center.getSnapshot();
  assert.deepEqual(
    dismissed.map((entry) => [entry.key, entry.title]),
    [
      ["status", "New"],
      ["3", "Other"],
    ],
  );
});

test("the list keeps only recent entries and caps its length", () => {
  const time = clock();
  const center = createNotificationCenter(time.now);
  center.recordDismissed({ id: "old", tone: "info", title: "Old" });
  time.advance(DISMISSED_NOTIFICATION_TTL_MS + 1);
  center.markAllSeen();
  assert.equal(center.getSnapshot().dismissed.length, 0);

  for (let index = 0; index < MAX_DISMISSED_NOTIFICATIONS + 5; index += 1) {
    center.recordDismissed({ id: index, tone: "info", title: `T${index}` });
  }
  const { dismissed } = center.getSnapshot();
  assert.equal(dismissed.length, MAX_DISMISSED_NOTIFICATIONS);
  assert.equal(dismissed[0]?.title, `T${MAX_DISMISSED_NOTIFICATIONS + 4}`);
});

test("background tasks count toward the badge until removed", () => {
  const center = createNotificationCenter(clock().now);
  center.putBackground({ key: "scan", render: () => "a" });
  center.putBackground({ key: "scan", render: () => "b" });
  center.putBackground({ key: "move", render: () => "c" });

  const { background } = center.getSnapshot();
  assert.deepEqual(
    background.map((task) => [task.key, task.render()]),
    [
      ["scan", "b"],
      ["move", "c"],
    ],
  );
  assert.equal(notificationBadgeCount(center.getSnapshot()), 2);

  center.removeBackground("scan");
  assert.equal(notificationBadgeCount(center.getSnapshot()), 1);
});

test("no-op changes keep the same snapshot and notify nobody", () => {
  const center = createNotificationCenter(clock().now);
  let calls = 0;
  center.subscribe(() => {
    calls += 1;
  });
  const before = center.getSnapshot();
  center.markAllSeen();
  center.clearDismissed();
  center.removeDismissed("missing");
  center.removeBackground("missing");
  assert.equal(center.getSnapshot(), before);
  assert.equal(calls, 0);
});
