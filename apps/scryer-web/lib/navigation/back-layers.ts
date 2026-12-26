/**
 * Back closes the open layer (a dialog, sheet or full-screen overlay) instead
 * of leaving the page.
 *
 * Each open layer owns one history entry on top of the page's own entry, with
 * the page's address and a depth marker. Back pops that entry and the topmost
 * layer closes; the router never hears of it. A layer closed any other way has
 * its entry taken off again, so no extra press of back is left behind.
 *
 * The Android app has Back to itself and asks the page before it goes back in
 * the history, so there the layers keep no entries and `back` closes one.
 */

const DEPTH_KEY = "scryerLayerDepth";

export type BackLayer = { back: () => void };

type RouterEntry = {
  /** The `history.state` the router keeps for its current location. */
  state: { usr: unknown; key: string };
  href: string;
};

export type BackLayersEnvironment = {
  /** False where Back is asked for through `back` and needs no entries. */
  keepsEntries: boolean;
  history: Pick<History, "state" | "pushState" | "replaceState" | "go">;
  /** The router's current location, the truth for the page's own entry. */
  routerEntry: () => RouterEntry;
  /** Runs once the current render and any navigation it started are done. */
  settle: (run: () => void) => void;
  /** Runs when a history move we asked for has clearly been dropped. */
  expire: (run: () => void) => void;
};

type Traversal =
  | { kind: "expected"; steps: number; index: number; depth: number }
  | { kind: "undo" };

function readEntry(state: unknown): { index: number; depth: number } {
  const entry = (state ?? {}) as Record<string, unknown>;
  const index = entry.idx;
  const depth = entry[DEPTH_KEY];
  return {
    index: typeof index === "number" ? index : 0,
    depth: typeof depth === "number" ? depth : 0,
  };
}

export class BackLayers {
  private readonly environment: BackLayersEnvironment;
  private readonly layers: BackLayer[] = [];
  /** Layer entries standing on top of the page's own entry. */
  private depth = 0;
  private index: number;
  /** The furthest page entry there is to go forward to. */
  private lastIndex: number;
  private traversal: Traversal | null = null;
  private settling = false;

  constructor(environment: BackLayersEnvironment) {
    this.environment = environment;
    const entry = readEntry(environment.history.state);
    this.index = entry.index;
    this.lastIndex = entry.index;
    // A reload with a layer open starts on that layer's entry.
    this.depth = entry.depth;
    if (entry.depth > 0) this.scheduleReconcile();
  }

  /** Adds an open layer on top. Returns the call that takes it off. */
  add(layer: BackLayer): () => void {
    this.layers.push(layer);
    this.scheduleReconcile();
    return () => {
      const position = this.layers.indexOf(layer);
      if (position < 0) return;
      this.layers.splice(position, 1);
      this.scheduleReconcile();
    };
  }

  /** Back, asked for by the app. False when nothing is open over the page. */
  back(): boolean {
    const top = this.layers.at(-1);
    if (!top) return false;
    // A layer that refuses to close has still used the press.
    top.back();
    return true;
  }

  /** The router finished a navigation. */
  navigated(pushed: boolean): void {
    const { index } = readEntry(this.environment.history.state);
    if (index !== this.index) {
      // Any layer entries are below the new page now, and are skipped over
      // when back reaches them.
      this.depth = 0;
      this.index = index;
      if (pushed) this.lastIndex = index;
    }
    this.scheduleReconcile();
  }

  /** Handles a history move. True means the router must not see it. */
  popped(): boolean {
    const { history } = this.environment;
    const landed = readEntry(history.state);

    const traversal = this.traversal;
    if (traversal) {
      this.traversal = null;
      if (traversal.kind === "undo") {
        this.scheduleReconcile();
        return true;
      }
      if (
        landed.index === traversal.index &&
        landed.depth === traversal.depth
      ) {
        this.landOn(landed.depth);
        this.scheduleReconcile();
        return true;
      }
      // A page was opened while the move was on its way: return to it.
      this.travel(-traversal.steps, { kind: "undo" });
      return true;
    }

    if (landed.index === this.index && landed.depth < this.depth) {
      const closing = this.layers.slice(landed.depth).reverse();
      this.landOn(landed.depth);
      for (const layer of closing) layer.back();
      // A layer that refused to close gets its entry back.
      this.scheduleReconcile();
      return true;
    }

    const samePage = landed.index === this.index;
    if (!samePage) this.depth = 0;
    if (landed.depth === 0) return false;

    // An entry whose layer is long closed.
    if (samePage && this.lastIndex > this.index) {
      history.go(1);
    } else if (samePage) {
      this.travel(-landed.depth, {
        kind: "expected",
        steps: -landed.depth,
        index: landed.index,
        depth: 0,
      });
    } else {
      // The page's own entry is next, and the router handles that one.
      history.go(-landed.depth);
    }
    return true;
  }

  private landOn(depth: number): void {
    this.depth = depth;
    if (depth > 0) return;
    // The page may have rewritten its address while a layer was open. That
    // went to the layer's entry, so carry it over to the page's own.
    const { history, routerEntry } = this.environment;
    const current = routerEntry();
    const landedKey = (history.state as { key?: string } | null)?.key;
    if ((landedKey ?? "default") === current.state.key) return;
    history.replaceState(
      { ...current.state, idx: this.index },
      "",
      current.href,
    );
  }

  private travel(steps: number, traversal: Traversal): void {
    this.traversal = traversal;
    this.environment.history.go(steps);
    this.environment.expire(() => {
      if (this.traversal !== traversal) return;
      this.traversal = null;
      this.scheduleReconcile();
    });
  }

  private scheduleReconcile(): void {
    if (this.settling) return;
    this.settling = true;
    this.environment.settle(() => {
      this.settling = false;
      this.reconcile();
    });
  }

  private reconcile(): void {
    if (this.traversal) return;
    const { history, keepsEntries } = this.environment;
    const wanted = keepsEntries ? this.layers.length : 0;
    if (this.depth > wanted) {
      const steps = wanted - this.depth;
      this.travel(steps, {
        kind: "expected",
        steps,
        index: this.index,
        depth: wanted,
      });
      return;
    }
    while (this.depth < wanted) {
      this.depth += 1;
      this.lastIndex = this.index;
      history.pushState(
        { ...(history.state as object | null), [DEPTH_KEY]: this.depth },
        "",
      );
    }
  }
}
