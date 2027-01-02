// The library graph's layout worker: answers one request at a time with the
// same layout the page would run.

import { arrayBuffers } from "./library-graph-arrays.ts";
import type {
  LayoutReply,
  LayoutRequest,
} from "./library-graph-layout-client.ts";
import { layoutPackedGraph } from "./library-graph-packed-layout.ts";

type WorkerScope = {
  onmessage: ((event: MessageEvent<LayoutRequest>) => void) | null;
  postMessage(message: LayoutReply, transfer: Transferable[]): void;
};
const scope = globalThis as unknown as WorkerScope;

function answer({ id, graph }: LayoutRequest): LayoutReply {
  try {
    return { kind: "laidOut", id, layout: layoutPackedGraph(graph) };
  } catch {
    return { kind: "failed", id };
  }
}

scope.onmessage = (event) => {
  const reply = answer(event.data);
  scope.postMessage(
    reply,
    reply.kind === "laidOut" ? arrayBuffers(reply.layout) : [],
  );
};
