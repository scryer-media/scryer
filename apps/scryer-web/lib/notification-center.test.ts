import assert from "node:assert/strict";
import test from "node:test";
import {
  createNotificationCenter,
  appPath,
  fromServerHistory,
  fromServerTone,
  MAX_DISMISSED_NOTIFICATIONS,
  notificationBadgeCount,
  toServerTone,
  type NotificationCenterRemote,
} from "./notification-center.ts";

function recordingRemote() {
  const calls: unknown[][] = [];
  const remote: NotificationCenterRemote = {
    record: (entry) => calls.push(["record", entry.key, entry.title]),
    markSeen: (keys) => calls.push(["markSeen", keys]),
    remove: (key) => calls.push(["remove", key]),
    clear: () => calls.push(["clear"]),
  };
  return { calls, remote };
}

test("a dismissed toast is listed newest first and counts until seen", () => {
  const center = createNotificationCenter(() => 1);
  center.recordDismissed({ key: "1", tone: "success", title: "First" });
  center.recordDismissed({ key: "2", tone: "error", title: "Second" });

  assert.deepEqual(
    center.getSnapshot().dismissed.map((entry) => entry.title),
    ["Second", "First"],
  );
  assert.equal(notificationBadgeCount(center.getSnapshot()), 2);

  center.markAllSeen();
  assert.equal(notificationBadgeCount(center.getSnapshot()), 0);
  assert.equal(center.getSnapshot().dismissed.length, 2);
});

test("a key recorded again replaces its earlier entry; blank titles are skipped", () => {
  const center = createNotificationCenter(() => 1);
  center.recordDismissed({ key: "status", tone: "info", title: "Old" });
  center.recordDismissed({ key: "3", tone: "info", title: "Other" });
  center.recordDismissed({ key: "status", tone: "warning", title: "New" });
  center.recordDismissed({ key: "4", tone: "info", title: "  " });

  assert.deepEqual(
    center.getSnapshot().dismissed.map((entry) => [entry.key, entry.title]),
    [
      ["status", "New"],
      ["3", "Other"],
    ],
  );
});

test("the list keeps the newest hundred", () => {
  const center = createNotificationCenter(() => 1);
  for (let index = 0; index < MAX_DISMISSED_NOTIFICATIONS + 5; index += 1) {
    center.recordDismissed({
      key: String(index),
      tone: "info",
      title: `T${index}`,
    });
  }
  const { dismissed } = center.getSnapshot();
  assert.equal(dismissed.length, MAX_DISMISSED_NOTIFICATIONS);
  assert.equal(dismissed[0]?.title, `T${MAX_DISMISSED_NOTIFICATIONS + 4}`);
});

test("changes go to the attached remote, and only real changes", () => {
  const center = createNotificationCenter(() => 1);
  const { calls, remote } = recordingRemote();
  center.recordDismissed({ key: "before", tone: "info", title: "Local only" });
  const detach = center.attachRemote(remote);

  center.markAllSeen();
  center.markAllSeen();
  center.recordDismissed({ key: "a", tone: "info", title: "A" });
  center.removeDismissed("missing");
  center.removeDismissed("a");
  center.clearDismissed();
  center.clearDismissed();
  detach();
  center.recordDismissed({ key: "after", tone: "info", title: "Detached" });

  assert.deepEqual(calls, [
    ["markSeen", ["before"]],
    ["record", "a", "A"],
    ["remove", "a"],
    ["clear"],
  ]);
});

test("the server's list replaces the local one", () => {
  const center = createNotificationCenter(() => 1);
  center.recordDismissed({ key: "local", tone: "info", title: "Local" });
  center.applyServerHistory(
    fromServerHistory([
      {
        key: "srv",
        tone: "WARNING",
        title: "From the phone",
        description: null,
        dismissedAt: "2026-12-03T20:00:00Z",
        seen: false,
      },
      {
        key: "odd",
        tone: "LOUD" as never,
        title: "Unknown tone",
        dismissedAt: "not a date",
        seen: true,
      },
    ]),
  );
  const { dismissed } = center.getSnapshot();
  assert.deepEqual(
    dismissed.map((entry) => [entry.key, entry.tone, entry.at, entry.seen]),
    [
      ["srv", "warning", Date.parse("2026-12-03T20:00:00Z"), false],
      ["odd", "neutral", 0, true],
    ],
  );
  assert.equal(dismissed[0]?.description, undefined);
});

test("background tasks count toward the badge until removed", () => {
  const center = createNotificationCenter(() => 1);
  center.putBackground({ key: "scan", render: () => "a" });
  center.putBackground({ key: "scan", render: () => "b" });
  center.putBackground({ key: "move", render: () => "c" });

  assert.deepEqual(
    center.getSnapshot().background.map((task) => [task.key, task.render()]),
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
  const center = createNotificationCenter(() => 1);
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

test("a title card travels to the remote and back from the server", () => {
  const center = createNotificationCenter(() => 1);
  const recorded: unknown[] = [];
  center.attachRemote({
    record: (entry) => recorded.push(entry.card),
    markSeen: () => {},
    remove: () => {},
    clear: () => {},
  });
  const card = {
    name: "Example Film",
    year: 2020,
    releaseName: "Example.Film.2020.1080p.WEB-DL",
    titlePath: "/movies/example-film",
  };
  center.recordDismissed({ key: "g", tone: "success", title: "Grabbed", card });
  assert.deepEqual(recorded, [card]);

  const [fromServer] = fromServerHistory([
    {
      key: "g",
      tone: "SUCCESS",
      title: "Grabbed",
      card: {
        name: "Example Film",
        year: null,
        posterUrl: null,
        releaseName: "Example.Film.2020.1080p.WEB-DL",
        titlePath: "/movies/example-film",
        activityPath: null,
      },
      dismissedAt: "2026-12-03T20:00:00Z",
      seen: false,
    },
  ]);
  assert.deepEqual(fromServer?.card, {
    name: "Example Film",
    year: undefined,
    posterUrl: undefined,
    releaseName: "Example.Film.2020.1080p.WEB-DL",
    titlePath: "/movies/example-film",
    activityPath: undefined,
  });
});

test("only in-app paths are followed", () => {
  assert.equal(appPath("/movies/example"), "/movies/example");
  assert.equal(appPath("//evil.example"), undefined);
  assert.equal(appPath("/\\evil.example"), undefined);
  assert.equal(appPath("https://evil.example"), undefined);
  assert.equal(appPath("javascript:alert(1)"), undefined);
  assert.equal(appPath(undefined), undefined);
});

test("a change of signed-in account drops the previous account's entries", () => {
  const center = createNotificationCenter(() => 1);
  const { calls, remote } = recordingRemote();
  center.attachRemote(remote);
  center.adoptAccount("user-a");
  center.recordDismissed({ key: "1", tone: "success", title: "Synthetic" });
  center.putBackground({ key: "task", render: () => null });

  center.adoptAccount("user-a");
  assert.equal(center.getSnapshot().dismissed.length, 1, "same account keeps");

  center.adoptAccount(null);
  assert.deepEqual(center.getSnapshot(), { dismissed: [], background: [] });
  assert.ok(
    !calls.some(([kind]) => kind === "clear"),
    "the server's history is not cleared",
  );
});

test("the first account a page sees keeps what was recorded before it", () => {
  const center = createNotificationCenter(() => 1);
  center.recordDismissed({ key: "1", tone: "success", title: "Synthetic" });
  center.adoptAccount("user-a");
  assert.equal(center.getSnapshot().dismissed.length, 1);
});

test("every tone crosses to the server and back, and an unknown server tone reads as neutral", () => {
  for (const tone of [
    "success",
    "error",
    "warning",
    "info",
    "neutral",
  ] as const) {
    assert.equal(fromServerTone(toServerTone(tone)), tone);
  }
  assert.equal(toServerTone("warning"), "WARNING");
  assert.equal(fromServerTone("SYNTHETIC_TONE"), "neutral");
  assert.equal(fromServerTone("constructor"), "neutral");
});
