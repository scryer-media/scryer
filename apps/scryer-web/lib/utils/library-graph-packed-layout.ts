// Where a large library's titles sit: each neighbourhood is a spiral of its
// titles, and related neighbourhoods are packed side by side. Works on index
// arrays only, so it runs the same on the page and in the layout worker.

import type { GraphArrays, LayoutArrays } from "./library-graph-arrays.ts";
import { convexHull, type LayoutPoint } from "./library-graph-layout.ts";
import {
  assignSpiralSlots,
  canonicalLinks,
  packRelatedCircles,
  type AnchorArrays,
  type LinkArrays,
} from "./library-graph-spiral-slots.ts";

/** How strongly cross-neighbourhood ties pull a title toward its spiral's
 * facing side, relative to its ties within the neighbourhood. */
const CROSS_LEAN = 0.1;
/** The least and most room between two packed neighbourhoods. */
const MIN_GAP = 56;
const MAX_GAP = 160;
/** A spiral of `n` titles has a radius of this times the root of `n`. */
const SPIRAL_STEP = 24;
const GOLDEN_ANGLE_TURNS = 3 - Math.sqrt(5);
/** The most titles that stand in for a neighbourhood as overview dots. */
const MAX_DOTS = 600;
/** The least half-width the overview frames. */
const MIN_EXTENT = 160;

/** Nodes gathered by neighbourhood. */
type Members = {
  /** Every node, each neighbourhood's own as one run in node order. */
  nodes: Uint32Array;
  /** Where each neighbourhood's run starts, and one past the last. */
  starts: Uint32Array;
  /** Where each node is in `nodes`. */
  place: Uint32Array;
};

function gatherMembers(group: Uint32Array, groups: number): Members {
  const starts = new Uint32Array(groups + 1);
  for (const id of group) starts[id + 1]++;
  for (let id = 0; id < groups; id++) starts[id + 1] += starts[id];
  const next = starts.slice();
  const nodes = new Uint32Array(group.length);
  const place = new Uint32Array(group.length);
  for (let node = 0; node < group.length; node++) {
    const at = next[group[node]]++;
    nodes[at] = node;
    place[node] = at;
  }
  return { nodes, starts, place };
}

/**
 * The links split in two: those within a neighbourhood, by place among the
 * members, and those across, by code unit rank. The ranks give the crossing
 * sums one fixed order whatever the viewer's language sorts titles by.
 */
function splitLinks(
  { group, codeOrder, from, to, weight }: GraphArrays,
  place: Uint32Array,
): { inside: LinkArrays; across: LinkArrays } {
  let crossing = 0;
  for (let at = 0; at < from.length; at++)
    if (group[from[at]] !== group[to[at]]) crossing++;
  const room = (size: number): LinkArrays => ({
    a: new Uint32Array(size),
    b: new Uint32Array(size),
    weight: new Float64Array(size),
  });
  const inside = room(from.length - crossing);
  const across = room(crossing);
  let insideSize = 0;
  let acrossSize = 0;
  for (let at = 0; at < from.length; at++) {
    const a = from[at];
    const b = to[at];
    if (group[a] === group[b]) {
      inside.a[insideSize] = place[a];
      inside.b[insideSize] = place[b];
      inside.weight[insideSize++] = weight[at];
    } else {
      across.a[acrossSize] = codeOrder[a];
      across.b[acrossSize] = codeOrder[b];
      across.weight[acrossSize++] = weight[at];
    }
  }
  const count = group.length;
  return {
    inside: canonicalLinks(count, inside),
    across: canonicalLinks(count, across),
  };
}

/** Place the neighbourhoods as circles, related ones side by side, centred on
 * the origin, where the overview's frame and its camera at rest are centred. */
function placeNeighbourhoods(
  radii: readonly number[],
  affinity: Float64Array,
): LayoutPoint[] {
  // Neighbourhoods keep a gap in proportion to their size: a small library's
  // few neighbourhoods would otherwise float far apart, too small to read
  // once the overview is framed.
  const gap = Math.min(
    MAX_GAP,
    Math.max(MIN_GAP, Math.max(0, ...radii) * 0.45),
  );
  const packed = packRelatedCircles(radii, affinity, gap);
  if (packed.length === 0) return packed;
  let left = Infinity,
    right = -Infinity,
    top = Infinity,
    bottom = -Infinity;
  packed.forEach((centre, index) => {
    left = Math.min(left, centre.x - radii[index]);
    right = Math.max(right, centre.x + radii[index]);
    top = Math.min(top, centre.y - radii[index]);
    bottom = Math.max(bottom, centre.y + radii[index]);
  });
  const shiftX = (left + right) / 2;
  const shiftY = (top + bottom) / 2;
  return packed.map((centre) => ({
    x: centre.x - shiftX,
    y: centre.y - shiftY,
  }));
}

/**
 * The pull on each member toward the neighbourhoods it relates to elsewhere,
 * by place. A title leans toward the side of its own spiral that faces them,
 * so relations across neighbourhoods stay short. Opposing directions cancel
 * toward the centre, and the pull is weaker than the title's own ties.
 */
function facingAnchors(
  across: LinkArrays,
  nodeByCode: Uint32Array,
  group: Uint32Array,
  { nodes, place }: Members,
  centres: readonly LayoutPoint[],
  radii: readonly number[],
): AnchorArrays {
  const count = nodes.length;
  const x = new Float64Array(count);
  const y = new Float64Array(count);
  const weight = new Float64Array(count);
  const lean = (node: number, other: number, tie: number) => {
    const own = centres[group[node]];
    const facing = centres[group[other]];
    const length = Math.hypot(facing.x - own.x, facing.y - own.y);
    if (length < 1e-9) return;
    const at = place[node];
    x[at] += ((facing.x - own.x) / length) * tie;
    y[at] += ((facing.y - own.y) / length) * tie;
    weight[at] += tie;
  };
  for (let at = 0; at < across.weight.length; at++) {
    const a = nodeByCode[across.a[at]];
    const b = nodeByCode[across.b[at]];
    lean(a, b, across.weight[at]);
    lean(b, a, across.weight[at]);
  }
  for (let at = 0; at < count; at++) {
    if (!weight[at]) continue;
    const id = group[nodes[at]];
    x[at] = centres[id].x + (x[at] / weight[at]) * radii[id];
    y[at] = centres[id].y + (y[at] / weight[at]) * radii[id];
    weight[at] = Math.min(1, weight[at] * CROSS_LEAN);
  }
  return { x, y, weight };
}

export function layoutPackedGraph(graph: GraphArrays): LayoutArrays {
  const { group, groups, codeOrder } = graph;
  const count = group.length;
  const members = gatherMembers(group, groups);
  const { inside, across } = splitLinks(graph, members.place);

  const nodeByCode = new Uint32Array(count);
  for (let node = 0; node < count; node++) nodeByCode[codeOrder[node]] = node;
  // Relations across neighbourhoods decide which ones sit together.
  const affinity = new Float64Array(groups * groups);
  for (let at = 0; at < across.weight.length; at++) {
    const a = group[nodeByCode[across.a[at]]];
    const b = group[nodeByCode[across.b[at]]];
    affinity[a * groups + b] += across.weight[at];
    affinity[b * groups + a] += across.weight[at];
  }
  const radii = Array.from(
    { length: groups },
    (_, id) =>
      SPIRAL_STEP * Math.sqrt(members.starts[id + 1] - members.starts[id]),
  );
  const centres = placeNeighbourhoods(radii, affinity);
  const anchors = facingAnchors(
    across,
    nodeByCode,
    group,
    members,
    centres,
    radii,
  );

  const positions = new Float64Array(count * 2);
  const circles = new Float64Array(groups * 3);
  const hulls: number[] = [];
  const hullStarts = new Uint32Array(groups + 1);
  const dots: number[] = [];
  const dotStarts = new Uint32Array(groups + 1);
  let extent = MIN_EXTENT;
  let linkStart = 0;
  for (let id = 0; id < groups; id++) {
    const start = members.starts[id];
    const end = members.starts[id + 1];
    const size = end - start;
    const { x, y } = centres[id];
    const radius = radii[id];

    const slotX = new Float64Array(size);
    const slotY = new Float64Array(size);
    const points: (LayoutPoint & { slot: number })[] = [];
    for (let slot = 0; slot < size; slot++) {
      const angle = slot * Math.PI * GOLDEN_ANGLE_TURNS;
      const reach = SPIRAL_STEP * Math.sqrt(slot + 0.5);
      slotX[slot] = x + Math.cos(angle) * reach;
      slotY[slot] = y + Math.sin(angle) * reach;
      points.push({ x: slotX[slot], y: slotY[slot], slot });
    }

    // Places run neighbourhood by neighbourhood and links are sorted by
    // place, so this neighbourhood's own are the next run.
    let linkEnd = linkStart;
    while (linkEnd < inside.weight.length && inside.a[linkEnd] < end) linkEnd++;
    const slotOf = assignSpiralSlots(
      { x: slotX, y: slotY },
      {
        a: inside.a.subarray(linkStart, linkEnd).map((place) => place - start),
        b: inside.b.subarray(linkStart, linkEnd).map((place) => place - start),
        weight: inside.weight.subarray(linkStart, linkEnd),
      },
      {
        x: anchors.x.subarray(start, end),
        y: anchors.y.subarray(start, end),
        weight: anchors.weight.subarray(start, end),
      },
    );
    linkStart = linkEnd;

    const nodeAt = new Uint32Array(size);
    for (let member = 0; member < size; member++) {
      const node = members.nodes[start + member];
      const slot = slotOf[member];
      nodeAt[slot] = node;
      positions[node * 2] = slotX[slot];
      positions[node * 2 + 1] = slotY[slot];
    }
    for (const point of convexHull(points))
      hulls.push(nodeAt[point.slot]);
    hullStarts[id + 1] = hulls.length;
    // A bounded sample of the actual title positions, so overview dots and
    // the detail boundary occupy the same space through the crossfade.
    const sample = Math.min(MAX_DOTS, size);
    for (let rank = 0; rank < sample; rank++)
      dots.push(nodeAt[Math.floor((rank * size) / sample)]);
    dotStarts[id + 1] = dots.length;

    circles[id * 3] = x;
    circles[id * 3 + 1] = y;
    circles[id * 3 + 2] = radius;
    extent = Math.max(
      extent,
      Math.abs(x - radius),
      Math.abs(x + radius),
      Math.abs(y - radius),
      Math.abs(y + radius),
    );
  }
  return {
    extent,
    positions,
    circles,
    hulls: Uint32Array.from(hulls),
    hullStarts,
    dots: Uint32Array.from(dots),
    dotStarts,
  };
}
