import assert from "node:assert/strict";
import test from "node:test";

import {
  DISCOVERY_DISMISSAL_BATCH_SIZE,
  DiscoveryDismissals,
  LEGACY_HIDDEN_ITEMS_STORAGE_KEY,
  legacyHiddenTargetKeys,
  nextFeaturedCard,
  sectionsWithoutHiddenTitles,
} from "./discovery-dismissals.ts";
import type { DiscoverySectionKind } from "../types/discovery.ts";

type Call =
  | { kind: "dismiss"; keys: string[]; skipUnknown: boolean }
  | { kind: "restore"; keys: string[] }
  | { kind: "restoreAll" };

/** A server that answers when told to, in the order it was asked. */
function server() {
  const calls: Call[] = [];
  const waiting: { resolve: () => void; reject: (error: Error) => void }[] = [];
  let arrived: (() => void) | null = null;
  const ask = (call: Call) =>
    new Promise<void>((resolve, reject) => {
      calls.push(call);
      waiting.push({ resolve, reject });
      arrived?.();
      arrived = null;
    });
  const next = async () => {
    while (waiting.length === 0) {
      await new Promise<void>((resolve) => {
        arrived = resolve;
      });
    }
    return waiting.shift()!;
  };
  return {
    calls,
    /** Accepts the oldest open request; gives the calls made by then. */
    answer: async () => {
      const request = await next();
      const made = calls.length;
      request.resolve();
      return made;
    },
    refuse: async () => (await next()).reject(new Error("synthetic refusal")),
    dismissals: new DiscoveryDismissals({
      dismiss: (keys, skipUnknown) =>
        ask({ kind: "dismiss", keys, skipUnknown }),
      restore: (keys) => ask({ kind: "restore", keys }),
      restoreAll: () => ask({ kind: "restoreAll" }),
    }),
  };
}

function storage(value: string | null) {
  const values = new Map<string, string>();
  if (value !== null) values.set(LEGACY_HIDDEN_ITEMS_STORAGE_KEY, value);
  return {
    getItem: (key: string) => values.get(key) ?? null,
    removeItem: (key: string) => void values.delete(key),
  };
}

function hidden(dismissals: DiscoveryDismissals) {
  return [...dismissals.hidden()].sort();
}

test("a dismissed title goes at once and undo brings it back", async () => {
  const { dismissals, calls, answer } = server();
  let changes = 0;
  dismissals.subscribe(() => {
    changes += 1;
  });
  const dismissed = dismissals.dismiss("TMDB:movie:1");
  assert.deepEqual(hidden(dismissals), ["tmdb:movie:1"]);
  const undone = dismissals.restore("tmdb:movie:1");
  assert.deepEqual(hidden(dismissals), []);
  assert.equal(changes, 2);

  // The undo is asked for only after the dismissal was answered.
  assert.equal(await answer(), 1);
  await dismissed;
  await answer();
  await undone;
  assert.deepEqual(calls, [
    { kind: "dismiss", keys: ["tmdb:movie:1"], skipUnknown: false },
    { kind: "restore", keys: ["tmdb:movie:1"] },
  ]);
});

test("a refused dismissal puts the title back and reports it", async () => {
  const { dismissals, refuse } = server();
  const dismissed = dismissals.dismiss("tmdb:movie:1");
  const reported = assert.rejects(dismissed, /synthetic refusal/);
  await refuse();
  await reported;
  assert.deepEqual(hidden(dismissals), []);
});

test("a refused undo hides the title again", async () => {
  const { dismissals, answer, refuse } = server();
  const dismissed = dismissals.dismiss("tmdb:movie:1");
  const reported = assert.rejects(dismissals.restore("tmdb:movie:1"));
  await answer();
  await dismissed;
  await refuse();
  await reported;
  assert.deepEqual(hidden(dismissals), ["tmdb:movie:1"]);
});

test("an older refusal does not overrule a newer choice", async () => {
  const { dismissals, answer, refuse } = server();
  const first = assert.rejects(dismissals.dismiss("tmdb:movie:1"));
  const undo = dismissals.restore("tmdb:movie:1");
  const again = dismissals.dismiss("tmdb:movie:1");
  await refuse();
  await first;
  assert.deepEqual(hidden(dismissals), ["tmdb:movie:1"]);
  await answer();
  await undo;
  await answer();
  await again;
  await dismissals.settled();
  assert.deepEqual(hidden(dismissals), ["tmdb:movie:1"]);
});

test("the old list reads target keys and ignores what it cannot read", () => {
  assert.deepEqual(legacyHiddenTargetKeys(null), []);
  assert.deepEqual(legacyHiddenTargetKeys("not json"), []);
  assert.deepEqual(legacyHiddenTargetKeys('{"a":1}'), []);
  assert.deepEqual(
    legacyHiddenTargetKeys(
      JSON.stringify([
        "MOVIE:TMDB:movie:1",
        "MOVIE:tmdb:movie:1",
        "ANIME:tvdb:series:2",
        "no-separator",
        7,
      ]),
    ),
    ["tmdb:movie:1", "tvdb:series:2"],
  );
});

test("the old list moves to the server in batches and is then removed", async () => {
  const { dismissals, calls, answer } = server();
  const count = DISCOVERY_DISMISSAL_BATCH_SIZE + 1;
  const kept = storage(
    JSON.stringify(
      Array.from({ length: count }, (_, index) => `MOVIE:tmdb:movie:${index}`),
    ),
  );
  const imported = dismissals.importLegacyList(kept);
  assert.equal(dismissals.hidden().size, count);
  await answer();
  assert.notEqual(kept.getItem(LEGACY_HIDDEN_ITEMS_STORAGE_KEY), null);
  await answer();
  await imported;
  assert.deepEqual(
    calls.map((call) =>
      call.kind === "dismiss" ? [call.keys.length, call.skipUnknown] : call,
    ),
    [
      [DISCOVERY_DISMISSAL_BATCH_SIZE, true],
      [1, true],
    ],
  );
  assert.equal(kept.getItem(LEGACY_HIDDEN_ITEMS_STORAGE_KEY), null);
});

test("the old list stays when a part of it failed", async () => {
  const { dismissals, answer, refuse } = server();
  const kept = storage(
    JSON.stringify(
      Array.from(
        { length: DISCOVERY_DISMISSAL_BATCH_SIZE + 1 },
        (_, index) => `MOVIE:tmdb:movie:${index}`,
      ),
    ),
  );
  const imported = assert.rejects(dismissals.importLegacyList(kept));
  await refuse();
  await answer();
  await imported;
  assert.notEqual(kept.getItem(LEGACY_HIDDEN_ITEMS_STORAGE_KEY), null);
});

test("no old list asks the server nothing", async () => {
  const { dismissals, calls } = server();
  await dismissals.importLegacyList(storage(null));
  assert.deepEqual(calls, []);
});

test("hidden titles leave every section but the watchlist", () => {
  const section = (kind: DiscoverySectionKind, ...keys: string[]) => ({
    kind,
    items: keys.map((targetKey) => ({ targetKey })),
  });
  const shown = sectionsWithoutHiddenTitles(
    [
      section("FOR_YOU", "tmdb:movie:1", "TMDB:movie:2"),
      section("TOP_RATED", "tmdb:movie:2"),
      section("FROM_YOUR_WATCHLIST", "tmdb:movie:2"),
    ],
    new Set(["tmdb:movie:2"]),
  );
  assert.deepEqual(shown, [
    section("FOR_YOU", "tmdb:movie:1"),
    section("FROM_YOUR_WATCHLIST", "tmdb:movie:2"),
  ]);
});

test("the featured place goes to the first card the viewer lacks", () => {
  const owned = { ownedInInput: true, title: "Synthetic Owned" };
  const unnamed = { ownedInInput: false, title: "" };
  const next = { ownedInInput: false, title: "Synthetic Next" };
  const eligible = (item: { title: string }) => item.title !== "";
  assert.equal(
    nextFeaturedCard(
      [{ items: [owned, unnamed] }, { items: [next] }],
      eligible,
    ),
    next,
  );
  assert.equal(nextFeaturedCard([{ items: [owned] }], eligible), null);
});
