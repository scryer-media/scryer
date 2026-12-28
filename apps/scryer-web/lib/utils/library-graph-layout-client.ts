// Lays large library graphs out in a worker, off the page's thread. The newest
// graph wins: one request runs and at most one waits, and a graph replaced
// before its answer arrives is reported as superseded, never drawn. Without a
// working worker the page runs the same layout itself.

import {
  arrayBuffers,
  packLibraryGraph,
  unpackLibraryGraphLayout,
  type GraphArrays,
  type GraphNames,
  type LayoutArrays,
  type LibraryGraphLayout,
} from "./library-graph-arrays.ts";
import type { GraphState } from "./library-graph-merge.ts";
import {
  largeLibraryGraphLayout,
  libraryGraphNamedClusterIds,
} from "./library-graph-model.ts";

/** Up to this many titles the page lays the graph out at once: two or three
 * milliseconds, less than a round trip through a worker is worth. */
export const PAGE_LAYOUT_MAX_TITLES = 300;

export type LayoutRequest = { id: number; graph: GraphArrays };

export type LayoutReply =
  | { kind: "laidOut"; id: number; layout: LayoutArrays }
  | { kind: "failed"; id: number };

export type LayoutOutcome =
  | { kind: "laidOut"; layout: LibraryGraphLayout }
  | { kind: "superseded" };

/** The part of a `Worker` the client uses. */
export type LayoutWorker = {
  postMessage(message: LayoutRequest, transfer: Transferable[]): void;
  terminate(): void;
  onmessage: ((event: MessageEvent<LayoutReply>) => void) | null;
  onmessageerror: ((event: MessageEvent) => void) | null;
  onerror: ((event: ErrorEvent) => void) | null;
};

export type LibraryGraphLayoutClient = {
  layout(graph: GraphState): Promise<LayoutOutcome>;
  dispose(): void;
};

type Waiting = {
  graph: GraphState;
  resolve: (outcome: LayoutOutcome) => void;
};
type Running = Waiting & { id: number; names: GraphNames };

/** Finished layouts, for as long as something still holds their graph: going
 * back to a graph draws it at once. */
const finished = new WeakMap<GraphState, LibraryGraphLayout>();

function layoutOnPage(graph: GraphState): LibraryGraphLayout {
  const layout = largeLibraryGraphLayout(graph);
  finished.set(graph, layout);
  return layout;
}

/** The layout when it is known or quick to work out, and null when it is work
 * for the client. */
export function immediateLibraryGraphLayout(
  graph: GraphState,
): LibraryGraphLayout | null {
  return (
    finished.get(graph) ??
    (graph.nodes.length <= PAGE_LAYOUT_MAX_TITLES ? layoutOnPage(graph) : null)
  );
}

function createLayoutWorker(): LayoutWorker {
  return new Worker(
    new URL("./library-graph-layout-worker.ts", import.meta.url),
    { type: "module" },
  );
}

export function createLibraryGraphLayoutClient(
  createWorker: () => LayoutWorker = createLayoutWorker,
): LibraryGraphLayoutClient {
  let worker: LayoutWorker | null = null;
  /** Set once the worker breaks; the page does the work from then on. */
  let broken = false;
  let running: Running | null = null;
  let waiting: Waiting | null = null;
  let lastId = 0;

  /** Ends the running request, then starts the one that waits. */
  const finish = (result: () => LibraryGraphLayout) => {
    const request = running;
    if (!request) return;
    running = null;
    const next = waiting;
    waiting = null;
    if (next) {
      request.resolve({ kind: "superseded" });
      start(next);
    } else {
      request.resolve({ kind: "laidOut", layout: result() });
    }
  };
  const receive = (reply: LayoutReply) => {
    const request = running;
    if (!request || reply.id !== request.id) return;
    switch (reply.kind) {
      case "laidOut":
        finish(() => {
          const layout = unpackLibraryGraphLayout(request.names, reply.layout);
          finished.set(request.graph, layout);
          return layout;
        });
        return;
      case "failed":
        finish(() => layoutOnPage(request.graph));
        return;
      default:
        reply satisfies never;
    }
  };
  const giveUpOnWorker = () => {
    broken = true;
    worker?.terminate();
    worker = null;
    const request = running;
    if (request) finish(() => layoutOnPage(request.graph));
  };
  const connect = () => {
    const created = createWorker();
    created.onmessage = (event) => receive(event.data);
    created.onmessageerror = giveUpOnWorker;
    created.onerror = giveUpOnWorker;
    return created;
  };
  const start = ({ graph, resolve }: Waiting) => {
    const known = immediateLibraryGraphLayout(graph);
    if (known || broken) {
      resolve({ kind: "laidOut", layout: known ?? layoutOnPage(graph) });
      return;
    }
    const { arrays, names } = packLibraryGraph(
      graph,
      libraryGraphNamedClusterIds(graph.clusters),
    );
    const id = (lastId += 1);
    running = { graph, resolve, id, names };
    try {
      worker ??= connect();
      worker.postMessage({ id, graph: arrays }, arrayBuffers(arrays));
    } catch {
      giveUpOnWorker();
    }
  };

  return {
    layout: (graph) =>
      new Promise((resolve) => {
        if (!running) {
          start({ graph, resolve });
          return;
        }
        waiting?.resolve({ kind: "superseded" });
        waiting = { graph, resolve };
      }),
    dispose: () => {
      worker?.terminate();
      worker = null;
      running?.resolve({ kind: "superseded" });
      waiting?.resolve({ kind: "superseded" });
      running = null;
      waiting = null;
    },
  };
}
