import assert from "node:assert/strict";
import test from "node:test";

import {
  arrayBuffers,
  packLibraryGraph,
  unpackLibraryGraphLayout,
} from "./library-graph-arrays.ts";
import {
  createLibraryGraphLayoutClient,
  immediateLibraryGraphLayout,
  PAGE_LAYOUT_MAX_TITLES,
  type LayoutReply,
  type LayoutRequest,
  type LayoutWorker,
} from "./library-graph-layout-client.ts";
import type { GraphState } from "./library-graph-merge.ts";
import {
  largeLibraryGraphLayout,
  libraryGraphNamedClusterIds,
} from "./library-graph-model.ts";
import { layoutPackedGraph } from "./library-graph-packed-layout.ts";

function graphOf(count: number): GraphState {
  const key = (index: number) => `invented:Title ${index % 7}_${index}`;
  return {
    nodes: Array.from({ length: count }, (_, index) => ({
      subjectKey: key(index),
      targetKey: `tmdb:movie:${index + 1}`,
      clusterId: (index % 4) - 1,
      ghost: false,
    })),
    edges: [
      ...Array.from({ length: count * 3 }, (_, index) => ({
        from: key(index % count),
        to: key((index * 31 + (index % 5)) % count),
        weight: ((index * 17) % 100) / 100,
        kinds: ["semantic"],
      })),
      { from: key(0), to: "missing", weight: 1, kinds: [] },
    ],
    clusters: [0, 1, 2].map((id) => ({
      id,
      labelKey: id === 1 ? null : `theme:invented-${id}`,
      label: `Cluster ${id}`,
      medoid: key(id),
      size: count,
    })),
  };
}
const large = (extra: number) => graphOf(PAGE_LAYOUT_MAX_TITLES + extra);
const laidOut = (graph: GraphState) => ({
  kind: "laidOut",
  layout: largeLibraryGraphLayout(graph),
});

/** A worker answered by hand, one request at a time. */
function handWorker() {
  const requests: LayoutRequest[] = [];
  const state = { created: 0, terminated: 0 };
  const worker: LayoutWorker = {
    onmessage: null,
    onmessageerror: null,
    onerror: null,
    postMessage: (request, transfer) => {
      assert.deepEqual(transfer, arrayBuffers(request.graph));
      requests.push(request);
    },
    terminate: () => void (state.terminated += 1),
  };
  const reply = (data: LayoutReply) =>
    worker.onmessage?.({ data } as MessageEvent<LayoutReply>);
  return {
    worker,
    requests,
    state,
    reply,
    create: () => {
      state.created += 1;
      return worker;
    },
    answer: () => {
      const { id, graph } = requests.shift()!;
      reply({ kind: "laidOut", id, layout: layoutPackedGraph(graph) });
    },
  };
}

test("a graph survives being packed, and its layout being unpacked", () => {
  const graph = graphOf(40);
  const { arrays, names } = packLibraryGraph(
    graph,
    libraryGraphNamedClusterIds(graph.clusters),
  );
  assert.deepEqual(
    [...names.keys].sort(),
    graph.nodes.map((node) => node.subjectKey).sort(),
  );
  // Unplaced titles and the unnamed neighbourhood are one group.
  assert.deepEqual(names.clusterIds, [-1, 0, 2]);
  graph.nodes.forEach((node) => {
    const place = names.keys.indexOf(node.subjectKey);
    assert.equal(
      names.clusterIds[arrays.group[place]],
      node.clusterId === 1 ? -1 : node.clusterId,
    );
  });
  // Every link but the one to a title that is not there, in order.
  assert.deepEqual(
    Array.from(arrays.weight, (weight, index) => ({
      from: names.keys[arrays.from[index]],
      to: names.keys[arrays.to[index]],
      weight,
    })),
    graph.edges
      .slice(0, -1)
      .map(({ from, to, weight }) => ({ from, to, weight })),
  );

  const packed = layoutPackedGraph(arrays);
  const layout = unpackLibraryGraphLayout(names, packed);
  assert.equal(layout.extent, packed.extent);
  names.keys.forEach((key, index) =>
    assert.deepEqual(layout.positions.get(key), {
      x: packed.positions[index * 2],
      y: packed.positions[index * 2 + 1],
    }),
  );
  assert.deepEqual(
    layout.regions.map((region) => region.id),
    names.clusterIds,
  );
});

test("a small graph is laid out at once and a large one is left to the client", async () => {
  const small = graphOf(PAGE_LAYOUT_MAX_TITLES);
  assert.deepEqual(
    immediateLibraryGraphLayout(small),
    largeLibraryGraphLayout(small),
  );
  const hand = handWorker();
  const client = createLibraryGraphLayoutClient(hand.create);
  assert.deepEqual(await client.layout(small), laidOut(small));
  assert.equal(hand.state.created, 0);

  const graph = large(1);
  assert.equal(immediateLibraryGraphLayout(graph), null);
  const outcome = client.layout(graph);
  hand.answer();
  assert.deepEqual(await outcome, laidOut(graph));
  // Once laid out, the same graph needs no second request.
  assert.deepEqual(
    immediateLibraryGraphLayout(graph),
    largeLibraryGraphLayout(graph),
  );
});

test("the newest graph wins, and graphs in between never start", async () => {
  const hand = handWorker();
  const client = createLibraryGraphLayoutClient(hand.create);
  const graphs = [large(1), large(2), large(3)];
  const outcomes = graphs.map((graph) => client.layout(graph));
  assert.equal(hand.requests.length, 1);
  hand.answer();
  assert.equal(hand.requests.length, 1);
  hand.answer();
  assert.equal(hand.requests.length, 0);
  assert.deepEqual(await Promise.all(outcomes), [
    { kind: "superseded" },
    { kind: "superseded" },
    laidOut(graphs[2]),
  ]);
  assert.equal(hand.state.created, 1);
});

test("an answer to a request that is over is ignored", async () => {
  const hand = handWorker();
  const client = createLibraryGraphLayoutClient(hand.create);
  const [first, second] = [large(1), large(2)];
  const superseded = client.layout(first);
  const outcome = client.layout(second);
  const { id } = hand.requests[0];
  hand.answer();
  hand.reply({ kind: "failed", id });
  hand.answer();
  assert.deepEqual(await superseded, { kind: "superseded" });
  assert.deepEqual(await outcome, laidOut(second));
});

test("without a worker the page lays the graph out", async () => {
  let attempts = 0;
  const client = createLibraryGraphLayoutClient(() => {
    attempts += 1;
    throw new Error("no workers here");
  });
  for (const graph of [large(1), large(2)])
    assert.deepEqual(await client.layout(graph), laidOut(graph));
  assert.equal(attempts, 1);
});

test("a worker that breaks hands its graph to the page and is not used again", async () => {
  for (const event of ["onerror", "onmessageerror"] as const) {
    const hand = handWorker();
    const client = createLibraryGraphLayoutClient(hand.create);
    const graph = large(1);
    const outcome = client.layout(graph);
    hand.worker[event]?.({} as ErrorEvent & MessageEvent);
    assert.deepEqual(await outcome, laidOut(graph));
    assert.equal(hand.state.terminated, 1);
    const next = large(2);
    assert.deepEqual(await client.layout(next), laidOut(next));
    assert.equal(hand.state.created, 1);
    assert.equal(hand.requests.length, 1);
  }
});

test("a failed layout is done on the page, unless a newer graph waits", async () => {
  const hand = handWorker();
  const client = createLibraryGraphLayoutClient(hand.create);
  const fail = () => {
    const { id } = hand.requests.shift()!;
    hand.reply({ kind: "failed", id });
  };
  const graphs = [large(1), large(2)];
  const [first, second] = graphs.map((graph) => client.layout(graph));
  fail();
  assert.deepEqual(await first, { kind: "superseded" });
  fail();
  assert.deepEqual(await second, laidOut(graphs[1]));
  assert.equal(hand.state.terminated, 0);
});

test("closing the client stops its worker and settles what is left", async () => {
  const hand = handWorker();
  const client = createLibraryGraphLayoutClient(hand.create);
  const outcomes = [large(1), large(2)].map((graph) => client.layout(graph));
  client.dispose();
  assert.equal(hand.state.terminated, 1);
  assert.deepEqual(await Promise.all(outcomes), [
    { kind: "superseded" },
    { kind: "superseded" },
  ]);
});
