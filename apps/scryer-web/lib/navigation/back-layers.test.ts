import assert from "node:assert/strict";
import test from "node:test";

import { BackLayers } from "./back-layers.ts";

type Entry = { state: Record<string, unknown> | null; href: string };

/** A browser tab: its history, a router and the back-button layers. */
function openTab({
  entries,
  at,
  keepsEntries = true,
}: { entries?: Entry[]; at?: number; keepsEntries?: boolean } = {}) {
  const stack: Entry[] = entries ?? [
    { state: { usr: null, key: "a", idx: 0 }, href: "/a" },
  ];
  let position = at ?? stack.length - 1;
  const start = stack[position];
  let location = {
    state: { usr: null as unknown, key: String(start.state?.key) },
    href: start.href,
  };
  const moves: number[] = [];
  const settled: Array<() => void> = [];
  const seenByRouter: string[] = [];

  const history = {
    get state() {
      return stack[position].state;
    },
    pushState(state: unknown, _title: string, href?: string | URL | null) {
      stack.splice(position + 1);
      stack.push({
        state: state as Entry["state"],
        href: href == null ? stack[position].href : String(href),
      });
      position += 1;
    },
    replaceState(state: unknown, _title: string, href?: string | URL | null) {
      stack[position] = {
        state: state as Entry["state"],
        href: href == null ? stack[position].href : String(href),
      };
    },
    go(steps = 0) {
      moves.push(steps);
    },
  };

  const layers = new BackLayers({
    keepsEntries,
    history,
    routerEntry: () => location,
    settle: (run) => settled.push(run),
    expire: () => {},
  });

  function land(steps: number) {
    const next = position + steps;
    if (next < 0 || next >= stack.length) return;
    position = next;
    if (layers.popped()) return;
    const entry = stack[position];
    location = {
      state: { usr: null, key: String(entry.state?.key) },
      href: entry.href,
    };
    seenByRouter.push(entry.href);
    layers.navigated(false);
  }

  /** Runs everything that is waiting, until the tab is quiet. */
  function settle() {
    while (settled.length > 0 || moves.length > 0) {
      const run = settled.shift();
      if (run) run();
      else land(moves.shift()!);
    }
  }

  settle();
  return {
    layers,
    settle,
    seenByRouter,
    /** Asks for the history moves that are due, without landing them. */
    renderSettled() {
      for (const run of settled.splice(0)) run();
    },
    back() {
      land(-1);
      settle();
    },
    forward() {
      land(1);
      settle();
    },
    navigate(href: string, replace = false) {
      const index = Number(stack[position].state?.idx ?? 0);
      const key = href;
      const state = { usr: null, key, idx: replace ? index : index + 1 };
      location = { state: { usr: null, key }, href };
      if (replace) history.replaceState(state, "", href);
      else history.pushState(state, "", href);
      layers.navigated(!replace);
    },
    get href() {
      return stack[position].href;
    },
    get entriesBelow() {
      return position;
    },
  };
}

function openLayer(
  tab: ReturnType<typeof openTab>,
  closed: string[],
  name: string,
) {
  const remove = tab.layers.add({
    back: () => {
      closed.push(name);
      remove();
    },
  });
  tab.settle();
  return remove;
}

test("back closes the open layer and stays on the page", () => {
  const tab = openTab();
  const closed: string[] = [];
  openLayer(tab, closed, "dialog");

  tab.back();

  assert.deepEqual(closed, ["dialog"]);
  assert.equal(tab.href, "/a");
  assert.equal(tab.entriesBelow, 0);
  assert.deepEqual(tab.seenByRouter, []);
});

test("back closes nested layers one at a time, topmost first", () => {
  const tab = openTab();
  const closed: string[] = [];
  openLayer(tab, closed, "dialog");
  openLayer(tab, closed, "confirm");

  tab.back();
  assert.deepEqual(closed, ["confirm"]);
  tab.back();
  assert.deepEqual(closed, ["confirm", "dialog"]);
  assert.equal(tab.entriesBelow, 0);
});

test("a layer closed by its own button leaves no history entry", () => {
  const tab = openTab();
  tab.navigate("/b");
  tab.settle();
  const remove = openLayer(tab, [], "dialog");

  remove();
  tab.settle();
  assert.equal(tab.href, "/b");
  assert.equal(tab.entriesBelow, 1);

  tab.back();
  assert.equal(tab.href, "/a");
  assert.deepEqual(tab.seenByRouter, ["/a"]);
});

test("one layer replacing another in the same render keeps a single entry", () => {
  const tab = openTab();
  const closed: string[] = [];
  const remove = openLayer(tab, closed, "first");

  remove();
  openLayer(tab, closed, "second");
  assert.equal(tab.entriesBelow, 1);

  tab.back();
  assert.deepEqual(closed, ["second"]);
  assert.equal(tab.entriesBelow, 0);
});

test("a layer that refuses to close still catches the next back", () => {
  const tab = openTab();
  let presses = 0;
  tab.layers.add({ back: () => (presses += 1) });
  tab.settle();

  tab.back();
  tab.back();

  assert.equal(presses, 2);
  assert.equal(tab.href, "/a");
  assert.equal(tab.entriesBelow, 1);
});

test("following a link inside a layer: one back returns to the page", () => {
  const tab = openTab();
  const remove = openLayer(tab, [], "menu");
  tab.navigate("/b");
  remove();
  tab.settle();
  assert.equal(tab.href, "/b");

  tab.back();
  assert.equal(tab.href, "/a");
  assert.equal(tab.entriesBelow, 0);
  assert.deepEqual(tab.seenByRouter, ["/a"]);

  tab.forward();
  assert.equal(tab.href, "/b");
  assert.deepEqual(tab.seenByRouter, ["/a", "/b"]);
});

test("a layer that opens pages while it stays up closes on back where it is", () => {
  const tab = openTab();
  const closed: string[] = [];
  openLayer(tab, closed, "tour");
  tab.navigate("/b");
  tab.settle();

  tab.back();
  assert.deepEqual(closed, ["tour"]);
  assert.equal(tab.href, "/b");
  assert.deepEqual(tab.seenByRouter, []);

  tab.back();
  assert.equal(tab.href, "/a");
  assert.equal(tab.entriesBelow, 0);
  assert.deepEqual(tab.seenByRouter, ["/a"]);
});

test("a page opened while a closed layer's entry is coming off stays open", () => {
  const tab = openTab();
  const remove = openLayer(tab, [], "dialog");
  remove();
  tab.renderSettled();
  tab.navigate("/b");
  tab.settle();

  assert.equal(tab.href, "/b");
  assert.deepEqual(tab.seenByRouter, []);
  tab.back();
  assert.equal(tab.href, "/a");
});

test("an address the page rewrote behind an open layer survives closing it", () => {
  const tab = openTab();
  openLayer(tab, [], "filters");
  tab.navigate("/a?missing=1", true);
  tab.settle();

  tab.back();

  assert.equal(tab.href, "/a?missing=1");
  assert.equal(tab.entriesBelow, 0);
  assert.deepEqual(tab.seenByRouter, []);
});

test("forward onto a closed layer's entry returns to the page", () => {
  const tab = openTab();
  openLayer(tab, [], "dialog");
  tab.back();

  tab.forward();

  assert.equal(tab.href, "/a");
  assert.equal(tab.entriesBelow, 0);
  assert.deepEqual(tab.seenByRouter, []);
});

test("a reload with a layer open drops that layer's entry", () => {
  const page = { usr: null, key: "a", idx: 0 };
  const tab = openTab({
    entries: [
      { state: page, href: "/a" },
      { state: { ...page, scryerLayerDepth: 1 }, href: "/a" },
    ],
  });

  assert.equal(tab.entriesBelow, 0);
  assert.deepEqual(tab.seenByRouter, []);
});

test("the app's back closes what is open, topmost first, before it leaves", () => {
  const tab = openTab({ keepsEntries: false });
  tab.navigate("/b");
  const closed: string[] = [];
  openLayer(tab, closed, "dialog");
  openLayer(tab, closed, "menu");
  assert.equal(tab.entriesBelow, 1, "open layers add nothing to the history");

  assert.equal(tab.layers.back(), true);
  assert.deepEqual(closed, ["menu"]);
  assert.equal(tab.layers.back(), true);
  assert.deepEqual(closed, ["menu", "dialog"]);
  tab.settle();
  assert.equal(tab.href, "/b");

  assert.equal(tab.layers.back(), false);
  tab.back();
  assert.equal(tab.href, "/a");
  assert.deepEqual(tab.seenByRouter, ["/a"]);
  assert.equal(tab.layers.back(), false);
});

test("the app's back stays on a layer that refuses to close", () => {
  const tab = openTab({ keepsEntries: false });
  let presses = 0;
  const remove = tab.layers.add({ back: () => (presses += 1) });

  assert.equal(tab.layers.back(), true);
  assert.equal(tab.layers.back(), true);
  assert.equal(presses, 2);

  remove();
  assert.equal(tab.layers.back(), false);
});
