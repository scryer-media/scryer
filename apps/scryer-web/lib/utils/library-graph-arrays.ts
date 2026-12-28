// The library graph as index arrays, which is what its layout works on, and
// the layout's answer as the shape the graph view reads. Subject keys stay
// here: only numbers go to the layout, and to its worker.

import { UNPLACED_CLUSTER_ID } from "../types/library-graph.ts";
import type { LayoutPoint } from "./library-graph-layout.ts";
import { clusterNodeKey, type GraphState } from "./library-graph-merge.ts";
import type { GraphDetailRegion } from "./library-graph-model.ts";

/** Where everything in the overview sits. */
export type LibraryGraphLayout = {
  /** Titles by subject key, and neighbourhood centres by cluster key. */
  positions: Map<string, LayoutPoint>;
  regions: GraphDetailRegion[];
  extent: number;
  hulls: Map<number, LayoutPoint[]>;
  dots: Map<number, LayoutPoint[]>;
};

/** A graph by index: nodes in subject key order, neighbourhoods by id. */
export type GraphArrays = {
  groups: number;
  /** Each node's neighbourhood. */
  group: Uint32Array<ArrayBuffer>;
  /** Each node's rank in code unit order, unlike the locale order above. */
  codeOrder: Uint32Array<ArrayBuffer>;
  from: Uint32Array<ArrayBuffer>;
  to: Uint32Array<ArrayBuffer>;
  weight: Float64Array<ArrayBuffer>;
};

/** A layout by index. */
export type LayoutArrays = {
  extent: number;
  /** x, y per node. */
  positions: Float64Array<ArrayBuffer>;
  /** x, y, radius per neighbourhood. */
  circles: Float64Array<ArrayBuffer>;
  /** The nodes on each neighbourhood's outline; neighbourhood `i` has those
   * from `hullStarts[i]` to `hullStarts[i + 1]`. */
  hulls: Uint32Array<ArrayBuffer>;
  hullStarts: Uint32Array<ArrayBuffer>;
  /** The nodes drawn as each neighbourhood's overview dots, likewise. */
  dots: Uint32Array<ArrayBuffer>;
  dotStarts: Uint32Array<ArrayBuffer>;
};

/** What the page keeps to read the answer: the names behind the indices. */
export type GraphNames = { keys: string[]; clusterIds: number[] };

export type PackedGraph = { arrays: GraphArrays; names: GraphNames };

/** `named` holds the clusters drawn as neighbourhoods; titles of every other
 * cluster are laid out together as unplaced. */
export function packLibraryGraph(
  graph: GraphState,
  named: ReadonlySet<number>,
): PackedGraph {
  // The same order as `localeCompare`, without finding the locale per call.
  const compare = new Intl.Collator().compare;
  const nodes = [...graph.nodes].sort((a, b) =>
    compare(a.subjectKey, b.subjectKey),
  );
  const keys = nodes.map((node) => node.subjectKey);
  const clusterOf = nodes.map((node) =>
    named.has(node.clusterId) ? node.clusterId : UNPLACED_CLUSTER_ID,
  );
  const clusterIds = [...new Set(clusterOf)].sort((a, b) => a - b);
  const groupOf = new Map(clusterIds.map((id, index) => [id, index]));
  const group = Uint32Array.from(clusterOf, (id) => groupOf.get(id) ?? 0);

  const byCode = keys
    .map((_, index) => index)
    .sort((a, b) => (keys[a] < keys[b] ? -1 : keys[a] > keys[b] ? 1 : 0));
  const codeOrder = new Uint32Array(keys.length);
  byCode.forEach((node, rank) => {
    codeOrder[node] = rank;
  });

  const indexOf = new Map(keys.map((key, index) => [key, index]));
  const from = new Uint32Array(graph.edges.length);
  const to = new Uint32Array(graph.edges.length);
  const weight = new Float64Array(graph.edges.length);
  let used = 0;
  for (const edge of graph.edges) {
    const a = indexOf.get(edge.from);
    const b = indexOf.get(edge.to);
    if (a === undefined || b === undefined) continue;
    from[used] = a;
    to[used] = b;
    weight[used++] = edge.weight;
  }
  const whole = used === graph.edges.length;
  return {
    arrays: {
      groups: clusterIds.length,
      group,
      codeOrder,
      from: whole ? from : from.slice(0, used),
      to: whole ? to : to.slice(0, used),
      weight: whole ? weight : weight.slice(0, used),
    },
    names: { keys, clusterIds },
  };
}

export function unpackLibraryGraphLayout(
  { keys, clusterIds }: GraphNames,
  arrays: LayoutArrays,
): LibraryGraphLayout {
  const points: LayoutPoint[] = keys.map((_, node) => ({
    x: arrays.positions[node * 2],
    y: arrays.positions[node * 2 + 1],
  }));
  const pick = (nodes: Uint32Array, starts: Uint32Array, index: number) =>
    Array.from(
      nodes.subarray(starts[index], starts[index + 1]),
      (node) => points[node],
    );
  const positions = new Map<string, LayoutPoint>();
  const regions: GraphDetailRegion[] = [];
  const hulls = new Map<number, LayoutPoint[]>();
  const dots = new Map<number, LayoutPoint[]>();
  clusterIds.forEach((id, index) => {
    const x = arrays.circles[index * 3];
    const y = arrays.circles[index * 3 + 1];
    const radius = arrays.circles[index * 3 + 2];
    positions.set(clusterNodeKey(id), { x, y });
    regions.push({
      id,
      left: x - radius,
      right: x + radius,
      top: y - radius,
      bottom: y + radius,
    });
    hulls.set(id, pick(arrays.hulls, arrays.hullStarts, index));
    dots.set(id, pick(arrays.dots, arrays.dotStarts, index));
  });
  keys.forEach((key, node) => positions.set(key, points[node]));
  return { positions, regions, extent: arrays.extent, hulls, dots };
}

/** The buffers to hand to another thread rather than copy. */
export function arrayBuffers(
  arrays: GraphArrays | LayoutArrays,
): ArrayBuffer[] {
  return Object.values(arrays).flatMap((value) =>
    typeof value === "number" ? [] : [value.buffer],
  );
}
