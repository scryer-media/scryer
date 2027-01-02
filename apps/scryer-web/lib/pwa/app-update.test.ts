import assert from "node:assert/strict";
import test from "node:test";
import {
  APP_UPDATE_INTERVAL_MS,
  APP_UPDATE_MIN_GAP_MS,
  compareBuild,
  entryAssetOf,
  watchForNewBuild,
  type BuildCheck,
} from "./app-update.ts";

const settle = () => new Promise<void>((resolve) => setImmediate(resolve));

function harness(results: Array<BuildCheck | Error>) {
  const state = {
    visible: true,
    now: 0,
    checks: 0,
    found: 0,
    timer: null as { callback: () => void; ms: number } | null,
    visibleListeners: new Set<() => void>(),
    reconnectListeners: new Set<() => void>(),
  };
  const subscribe = (set: Set<() => void>) => (listener: () => void) => {
    set.add(listener);
    return () => void set.delete(listener);
  };
  const stop = watchForNewBuild(
    {
      check: async () => {
        const result = results[state.checks] ?? "current";
        state.checks += 1;
        if (result instanceof Error) throw result;
        return result;
      },
      now: () => state.now,
      isVisible: () => state.visible,
      onVisible: subscribe(state.visibleListeners),
      onReconnected: subscribe(state.reconnectListeners),
      setTimeout: (callback, ms) => (state.timer = { callback, ms }),
      clearTimeout: () => {
        state.timer = null;
      },
    },
    () => {
      state.found += 1;
    },
  );
  const emit = async (listeners: Set<() => void>) => {
    for (const listener of [...listeners]) listener();
    await settle();
  };
  return {
    state,
    stop,
    reconnect: () => emit(state.reconnectListeners),
    show: () => {
      state.visible = true;
      return emit(state.visibleListeners);
    },
    tick: async () => {
      const timer = state.timer;
      assert.ok(timer);
      assert.equal(timer.ms, APP_UPDATE_INTERVAL_MS);
      timer.callback();
      await settle();
    },
  };
}

test("reads the entry asset from a script URL", () => {
  assert.equal(
    entryAssetOf("https://host/base/assets/index-abc.js?v=1"),
    "assets/index-abc.js",
  );
  assert.equal(entryAssetOf("http://localhost:3000/src/main.tsx"), null);
  assert.equal(entryAssetOf(null), null);
});

test("compares the page's entry with the server's build", () => {
  const manifest = { version: 1, files: ["assets/index-a.js"] };
  assert.equal(compareBuild("assets/index-a.js", manifest), "current");
  assert.equal(compareBuild("assets/index-b.js", manifest), "new-build");
  for (const unusable of [null, {}, { files: [] }, { files: "x" }, "html"]) {
    assert.equal(compareBuild("assets/index-a.js", unusable), "unknown");
  }
});

test("reports a new build once, after a reconnect, and then stops", async () => {
  const h = harness(["new-build"]);
  await h.reconnect();
  assert.equal(h.state.found, 1);
  assert.equal(h.state.timer, null);
  assert.equal(h.state.visibleListeners.size, 0);
  assert.equal(h.state.reconnectListeners.size, 0);
});

test("a hidden page checks nothing until it is seen again", async () => {
  const h = harness(["new-build"]);
  h.state.visible = false;
  await h.reconnect();
  await h.tick();
  assert.equal(h.state.checks, 0);
  await h.show();
  assert.equal(h.state.checks, 1);
  assert.equal(h.state.found, 1);
});

test("quick returns to the page do not check again", async () => {
  const h = harness(["current"]);
  await h.show();
  assert.equal(h.state.checks, 0);
  h.state.now = APP_UPDATE_MIN_GAP_MS;
  await h.show();
  await h.show();
  assert.equal(h.state.checks, 1);
});

test("a failed check is not taken as an answer", async () => {
  const h = harness([new Error("offline"), "unknown", "new-build"]);
  h.state.now = APP_UPDATE_MIN_GAP_MS;
  await h.show();
  await h.show();
  assert.equal(h.state.found, 0);
  await h.show();
  assert.equal(h.state.checks, 3);
  assert.equal(h.state.found, 1);
});

test("an open page checks at the slow interval", async () => {
  const h = harness(["current", "new-build"]);
  await h.tick();
  assert.equal(h.state.found, 0);
  await h.tick();
  assert.equal(h.state.found, 1);
});

test("stopping ends the checks", async () => {
  const h = harness(["new-build"]);
  h.stop();
  assert.equal(h.state.timer, null);
  assert.equal(h.state.reconnectListeners.size, 0);
  assert.equal(h.state.checks, 0);
});
