import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import ts from "typescript";

import {
  anchoredScrollTop,
  captureScrollAnchors,
  pickScrollAnchors,
  resolveAnchoredScrollTop,
  type ScrollTarget,
  type persistOverviewElementRow,
  type useOverviewElementScrollRestoration,
  type useOverviewWindowScrollRestoration,
} from "./use-overview-window-scroll-restoration.ts";

const ROW_HEIGHT = 100;

/** Rows stacked from `firstTop`, three to a line, as a grid lays them out. */
function gridRows(keys: string[], firstTop: number) {
  return keys.map((key, index) => {
    const top = firstTop + Math.floor(index / 3) * ROW_HEIGHT;
    return { key, top, bottom: top + ROW_HEIGHT };
  });
}

test("anchors are the first rows still showing, with their offset from the viewport top", () => {
  const rows = gridRows(["a", "b", "c", "d", "e", "f", "g", "h", "i"], -150);
  let reads = 0;
  const anchors = pickScrollAnchors(
    rows.length,
    (index) => {
      reads += 1;
      return rows[index] ?? null;
    },
    0,
  );
  assert.deepEqual(anchors, [
    { key: "d", offset: -50 },
    { key: "e", offset: -50 },
    { key: "f", offset: -50 },
  ]);
  assert.ok(reads <= 8, `read ${reads} rows for a list of ${rows.length}`);
});

test("no rows gives no anchors, and rows all above the viewport give none", () => {
  assert.deepEqual(
    pickScrollAnchors(0, () => null, 0),
    [],
  );
  const rows = gridRows(["a", "b", "c"], -500);
  assert.deepEqual(
    pickScrollAnchors(rows.length, (index) => rows[index] ?? null, 0),
    [],
  );
});

test("the anchored offset puts the row back where it was after rows above changed height", () => {
  const anchors = [{ key: "d", offset: -50 }];
  // The row now sits 70px lower than it did: the rows above grew.
  const next = resolveAnchoredScrollTop(anchors, 1000, 200, (key) =>
    key === "d" ? 220 : null,
  );
  assert.equal(next, 1070);
});

test("a removed anchor falls back to the next one, and none present gives null", () => {
  const anchors = [
    { key: "d", offset: -50 },
    { key: "e", offset: -50 },
  ];
  const next = resolveAnchoredScrollTop(anchors, 1000, 200, (key) =>
    key === "e" ? 150 : null,
  );
  assert.equal(next, 1000);
  assert.equal(
    resolveAnchoredScrollTop(anchors, 1000, 200, () => null),
    null,
  );
});

test("the anchored offset never goes above the top", () => {
  const next = resolveAnchoredScrollTop(
    [{ key: "a", offset: 40 }],
    10,
    0,
    () => 0,
  );
  assert.equal(next, 0);
});

const ANCHOR_ATTRIBUTE = "data-catalog-title-id";
const GRID_SELECTOR = "[data-catalog-poster-grid='true']";

/** A container holding rows laid out like `gridRows`, as the DOM reports them. */
function fakeRowRoot(keys: string[], firstTop: number) {
  const rows = gridRows(keys, firstTop).map((row) => ({
    getAttribute: (name: string) =>
      name === ANCHOR_ATTRIBUTE ? row.key : null,
    getBoundingClientRect: () => ({ top: row.top, bottom: row.bottom }),
    key: row.key,
  }));
  const root = {
    querySelectorAll: (selector: string) => {
      assert.equal(selector, `[${ANCHOR_ATTRIBUTE}]`);
      return rows;
    },
    querySelector: (selector: string) =>
      rows.find((row) => selector === `[${ANCHOR_ATTRIBUTE}="${row.key}"]`) ??
      null,
  };
  return root as unknown as ParentNode;
}

test("window mode takes anchors only from the list's own container", () => {
  const page = { scrollY: 400 } as unknown as ScrollTarget;
  const grid = fakeRowRoot(["a", "b", "c", "d", "e", "f"], -150);
  assert.deepEqual(
    captureScrollAnchors(page, "window", ANCHOR_ATTRIBUTE, grid),
    [
      { key: "d", offset: -50 },
      { key: "e", offset: -50 },
      { key: "f", offset: -50 },
    ],
  );
  // With no container mounted there is nothing to anchor to, rather than
  // whatever else on the page carries the attribute.
  assert.deepEqual(
    captureScrollAnchors(page, "window", ANCHOR_ATTRIBUTE, null),
    [],
  );
});

test("window mode restores to the row found in the list's container", () => {
  const css = globalThis as { CSS?: { escape: (value: string) => string } };
  const previousCss = css.CSS;
  css.CSS = { escape: (value) => value };
  try {
    const page = { scrollY: 400 } as unknown as ScrollTarget;
    // Row "d" now sits 30px lower than its saved offset of -50.
    const grid = fakeRowRoot(["a", "b", "c", "d", "e", "f"], -120);
    assert.equal(
      anchoredScrollTop(
        page,
        "window",
        ANCHOR_ATTRIBUTE,
        [{ key: "d", offset: -50 }],
        grid,
      ),
      430,
    );
    assert.equal(
      anchoredScrollTop(
        page,
        "window",
        ANCHOR_ATTRIBUTE,
        [{ key: "d", offset: -50 }],
        null,
      ),
      null,
    );
  } finally {
    css.CSS = previousCss;
  }
});

type EffectPhase = "layout" | "passive";
type EffectSlot = {
  phase: EffectPhase;
  deps: unknown[];
  run: (() => void | (() => void)) | null;
  cleanup: (() => void) | undefined;
};

/**
 * Runs the real hook against a page that scrolls. Effects commit in React's
 * order: every changed layout cleanup, then the layout effects, then the
 * passive cleanups and effects. The page reports a scroll as it happens, so a
 * listener that is still attached while a layout effect scrolls is caught.
 */
function pageHarness(t: test.TestContext) {
  const slots: unknown[] = [];
  let cursor = 0;
  let pathname = "/movies";
  const scrollListeners = new Set<() => void>();
  const storage = new Map<string, string>();
  const frames = new Map<number, () => void>();
  let nextFrame = 0;
  const timers = new Map<number, () => void>();
  let nextTimer = 0;
  const page = {
    scrollY: 0,
    innerHeight: 800,
    addEventListener(type: string, listener: () => void) {
      if (type === "scroll") scrollListeners.add(listener);
    },
    removeEventListener(type: string, listener: () => void) {
      if (type === "scroll") scrollListeners.delete(listener);
    },
    scrollTo({ top }: { top: number }) {
      page.scrollY = top;
      for (const listener of [...scrollListeners]) listener();
    },
    sessionStorage: {
      getItem: (key: string) => storage.get(key) ?? null,
      setItem: (key: string, value: string) => {
        storage.set(key, value);
      },
    },
    requestAnimationFrame(callback: () => void) {
      frames.set(++nextFrame, callback);
      return nextFrame;
    },
    cancelAnimationFrame(id: number) {
      frames.delete(id);
    },
    setTimeout(callback: () => void) {
      timers.set(++nextTimer, callback);
      return nextTimer;
    },
    clearTimeout(id: number) {
      timers.delete(id);
    },
    performance: { now: () => 0 },
  };
  // The grid's rows on the page, when a test lays them out.
  let gridTop: number | null = null;
  const globals: Record<string, unknown> = {
    window: page,
    document: {
      documentElement: { scrollHeight: 10_000 },
      querySelector: (selector: string) => {
        assert.equal(selector, GRID_SELECTOR);
        return gridTop === null
          ? null
          : fakeRowRoot(["a", "b", "c", "d", "e", "f"], gridTop - page.scrollY);
      },
    },
    CSS: { escape: (value: string) => value },
  };
  for (const [name, value] of Object.entries(globals)) {
    const previous = Object.getOwnPropertyDescriptor(globalThis, name);
    Object.defineProperty(globalThis, name, { configurable: true, value });
    t.after(() => {
      if (previous) Object.defineProperty(globalThis, name, previous);
      else Reflect.deleteProperty(globalThis, name);
    });
  }

  const same = (a: unknown[], b: unknown[]) =>
    a.length === b.length &&
    a.every((value, index) => Object.is(value, b[index]));
  const effectHook =
    (phase: EffectPhase) =>
    (run: () => void | (() => void), deps: unknown[]) => {
      const index = cursor++;
      const prior = slots[index] as EffectSlot | undefined;
      if (prior && same(prior.deps, deps)) return;
      slots[index] = { phase, deps, run, cleanup: prior?.cleanup };
    };
  const react = {
    useRef(initial: unknown) {
      const index = cursor++;
      slots[index] ??= { current: initial };
      return slots[index];
    },
    useMemo<T>(create: () => T, deps: unknown[]) {
      const index = cursor++;
      const prior = slots[index] as { deps: unknown[]; value: T } | undefined;
      if (prior && same(prior.deps, deps)) return prior.value;
      const value = create();
      slots[index] = { deps, value };
      return value;
    },
    useCallback<T>(callback: T, deps: unknown[]) {
      return react.useMemo(() => callback, deps);
    },
    useLayoutEffect: effectHook("layout"),
    useEffect: effectHook("passive"),
  };
  const commit = (phase: EffectPhase) => {
    const changed = slots.filter(
      (slot): slot is EffectSlot =>
        (slot as Partial<EffectSlot>).phase === phase &&
        (slot as EffectSlot).run !== null,
    );
    for (const slot of changed) {
      slot.cleanup?.();
      slot.cleanup = undefined;
    }
    for (const slot of changed) {
      slot.cleanup = slot.run?.() ?? undefined;
      slot.run = null;
    }
  };

  const code = ts.transpileModule(
    readFileSync(
      new URL("./use-overview-window-scroll-restoration.ts", import.meta.url),
      "utf8",
    ),
    {
      compilerOptions: {
        module: ts.ModuleKind.CommonJS,
        target: ts.ScriptTarget.ES2022,
      },
    },
  ).outputText;
  const module = {
    exports: {} as {
      persistOverviewElementRow: typeof persistOverviewElementRow;
      useOverviewElementScrollRestoration: typeof useOverviewElementScrollRestoration;
      useOverviewWindowScrollRestoration: typeof useOverviewWindowScrollRestoration;
    },
  };
  new Function("require", "module", "exports", code)(
    (id: string) =>
      id === "react" ? react : { useLocation: () => ({ pathname }) },
    module,
    module.exports,
  );

  return {
    page,
    savedOffset: (path: string) =>
      storage.get(`scryer:overview-scroll:${path}:window`),
    render(path: string, openTitleId: string | null, titleShowing: boolean) {
      pathname = path;
      cursor = 0;
      const saveScroll = module.exports.useOverviewWindowScrollRestoration({
        enabled: true,
        ready: true,
        openTitleId,
        titleShowing,
        anchorAttribute: ANCHOR_ATTRIBUTE,
        anchorRootSelector: GRID_SELECTOR,
      });
      commit("layout");
      commit("passive");
      return saveScroll;
    },
    /** The poster grid, which scrolls itself and has one position beside an
     *  open title and another without one. */
    renderGrid(path: string, grid: HTMLElement, besideTitle: boolean) {
      pathname = path;
      cursor = 0;
      const scrollRef = react.useRef(grid) as { current: HTMLElement };
      for (const beside of [false, true]) {
        module.exports.useOverviewElementScrollRestoration({
          enabled: besideTitle === beside,
          ready: true,
          storageKeySuffix: beside ? "grid-beside-title" : "grid",
          positionKey: beside ? "movies" : undefined,
          scrollRef,
          anchorAttribute: ANCHOR_ATTRIBUTE,
        });
      }
      commit("layout");
      commit("passive");
    },
    openFromGrid(grid: HTMLElement, titleId: string) {
      module.exports.persistOverviewElementRow(
        "movies",
        "grid-beside-title",
        grid,
        ANCHOR_ATTRIBUTE,
        titleId,
      );
    },
    layOutGrid(top: number | null) {
      gridTop = top;
    },
    runTimers() {
      const due = [...timers.values()];
      timers.clear();
      for (const callback of due) callback();
    },
  };
}

test("a title opens at the top, and going back returns to the grid's position", (t) => {
  const { page, render, savedOffset } = pageHarness(t);
  render("/movies", null, false);
  page.scrollTo({ top: 2400 });

  render("/movies/films/sample-title", "title-a", true);
  assert.equal(page.scrollY, 0);
  assert.equal(savedOffset("/movies"), "2400");

  page.scrollTo({ top: 600 });
  render("/movies", null, false);
  assert.equal(page.scrollY, 2400);
});

test("the reset keeps the grid's offset when the title id opens without a new path", (t) => {
  // A title without a slug opens by query parameter, so the grid and the
  // title share a pathname, and with it the saved position.
  const { page, render, savedOffset } = pageHarness(t);
  render("/movies", null, false);
  page.scrollTo({ top: 2400 });

  render("/movies", "title-a", true);
  assert.equal(page.scrollY, 0);
  assert.equal(savedOffset("/movies"), "2400");

  render("/movies", null, false);
  assert.equal(page.scrollY, 2400);
});

test("scrolling while a title is still being looked up is not the grid's", (t) => {
  const { page, render, savedOffset } = pageHarness(t);
  render("/movies", null, false);
  page.scrollTo({ top: 2400 });

  render("/movies", null, true);
  page.scrollTo({ top: 150 });
  assert.equal(savedOffset("/movies"), "2400");
});

test("moving from one title to another starts the next one at the top", (t) => {
  const { page, render } = pageHarness(t);
  render("/movies/films/sample-title", "title-a", true);
  page.scrollTo({ top: 900 });

  render("/movies/films/other-title", "title-b", true);
  assert.equal(page.scrollY, 0);

  // Reading on in the same title is left alone.
  page.scrollTo({ top: 500 });
  render("/movies/films/other-title", "title-b", true);
  assert.equal(page.scrollY, 500);
});

test("opening a title from another title's list keeps the grid's offset", (t) => {
  // The open title shares the grid's pathname, and the list drawer over it
  // holds the same posters, which save the position as they open a title.
  const { page, render, savedOffset } = pageHarness(t);
  const saveScroll = render("/movies", null, false);
  page.scrollTo({ top: 2400 });
  page.scrollY = 2500;
  saveScroll();
  assert.equal(savedOffset("/movies"), "2500", "the grid's own tap is saved");

  assert.equal(render("/movies", "title-a", true), saveScroll);
  page.scrollTo({ top: 700 });
  saveScroll();
  assert.equal(savedOffset("/movies"), "2500");

  render("/movies", "title-b", true);
  render("/movies", null, false);
  assert.equal(page.scrollY, 2500);
});

test("going back returns to the same row after the rows above it grew", (t) => {
  const { page, render, layOutGrid, runTimers } = pageHarness(t);
  layOutGrid(2300);
  render("/movies", null, false);
  page.scrollTo({ top: 2450 });
  runTimers();

  // Row "d" sat 50px above the top of the page. The title replaces the grid,
  // whose rows sit 120px lower when it comes back.
  layOutGrid(null);
  render("/movies/films/sample-title", "title-a", true);
  assert.equal(page.scrollY, 0);
  layOutGrid(2420);
  render("/movies", null, false);
  assert.equal(page.scrollY, 2570);
});

/** A scrolling grid of 60 cards, `columns` to a row, below a 120px header. */
function scrollingGrid(columns: number) {
  const listeners = new Set<() => void>();
  let scrollTop = 0;
  const grid = {
    columns,
    clientHeight: 400,
    get scrollHeight() {
      return Math.ceil(60 / grid.columns) * ROW_HEIGHT;
    },
    get scrollTop() {
      return scrollTop;
    },
    set scrollTop(next: number) {
      scrollTop = next;
      for (const listener of [...listeners]) listener();
    },
    addEventListener(type: string, listener: () => void) {
      if (type === "scroll") listeners.add(listener);
    },
    removeEventListener(type: string, listener: () => void) {
      if (type === "scroll") listeners.delete(listener);
    },
    getBoundingClientRect: () => ({ top: 120 }),
    cardTop(id: string) {
      const index = Number(id.slice("title-".length));
      return (
        120 + Math.floor(index / grid.columns) * ROW_HEIGHT - grid.scrollTop
      );
    },
    querySelector(selector: string) {
      const id = /="(.*)"]$/.exec(selector)?.[1];
      return id
        ? { getBoundingClientRect: () => ({ top: grid.cardTop(id) }) }
        : null;
    },
  };
  return grid;
}

test("the card that opens a title keeps its height in the narrower grid beside it", (t) => {
  const { renderGrid, openFromGrid } = pageHarness(t);
  const grid = scrollingGrid(6);
  const element = grid as unknown as HTMLElement;
  renderGrid("/movies", element, false);
  grid.scrollTop = 450;
  const top = grid.cardTop("title-32");

  openFromGrid(element, "title-32");
  grid.columns = 3;
  renderGrid("/movies/films/sample-title", element, true);
  assert.equal(grid.cardTop("title-32"), top);

  // Picking another title from the list beside it moves nothing.
  grid.scrollTop = 1200;
  openFromGrid(element, "title-38");
  renderGrid("/movies/films/other-title", element, true);
  assert.equal(grid.scrollTop, 1200);

  // Closing the title goes back to where the full grid was.
  grid.columns = 6;
  renderGrid("/movies", element, false);
  assert.equal(grid.scrollTop, 450);
});
