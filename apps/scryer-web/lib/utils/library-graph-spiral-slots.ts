import type { LayoutPoint } from "./library-graph-layout.ts";
import { clampEdgeWeight } from "./library-graph-merge.ts";

/** Links between nodes by index, as three parallel arrays. */
export type LinkArrays = {
  a: Uint32Array;
  b: Uint32Array;
  weight: Float64Array;
};

/** Points by index: the x and y of point `i` are `x[i]` and `y[i]`. */
export type PointArrays = { x: Float64Array; y: Float64Array };

/** Fixed points titles are drawn toward, such as the side of a neighbourhood
 * that faces the titles they relate to elsewhere. A weight of 0 is no anchor. */
export type AnchorArrays = PointArrays & { weight: Float64Array };

/**
 * The links in one canonical form: the lower index first, sorted, each pair
 * once with its strongest weight. Links to oneself and links that weigh
 * nothing drop out. Summing in this order makes floating-point scores, and so
 * the layout, independent of the order links arrived in.
 */
export function canonicalLinks(count: number, links: LinkArrays): LinkArrays {
  const size = links.weight.length;
  const a = new Uint32Array(size);
  const b = new Uint32Array(size);
  const weight = new Float64Array(size);
  let used = 0;
  for (let at = 0; at < size; at++) {
    const from = links.a[at];
    const to = links.b[at];
    const clamped = clampEdgeWeight(links.weight[at]);
    if (clamped === 0 || from === to) continue;
    a[used] = Math.min(from, to);
    b[used] = Math.max(from, to);
    weight[used++] = clamped;
  }
  const kept: LinkArrays = {
    a: a.subarray(0, used),
    b: b.subarray(0, used),
    weight: weight.subarray(0, used),
  };
  // Two stable counting sorts order by `a`, then `b`, without comparisons.
  const sorted = sortLinksBy("a", sortLinksBy("b", kept, count), count);
  let merged = 0;
  for (let at = 0; at < used; at++) {
    const last = merged - 1;
    if (
      merged > 0 &&
      sorted.a[last] === sorted.a[at] &&
      sorted.b[last] === sorted.b[at]
    ) {
      sorted.weight[last] = Math.max(sorted.weight[last], sorted.weight[at]);
      continue;
    }
    sorted.a[merged] = sorted.a[at];
    sorted.b[merged] = sorted.b[at];
    sorted.weight[merged++] = sorted.weight[at];
  }
  return {
    a: sorted.a.subarray(0, merged),
    b: sorted.b.subarray(0, merged),
    weight: sorted.weight.subarray(0, merged),
  };
}

function sortLinksBy(
  end: "a" | "b",
  links: LinkArrays,
  count: number,
): LinkArrays {
  const keys = links[end];
  const size = keys.length;
  const next = new Uint32Array(count + 1);
  for (let at = 0; at < size; at++) next[keys[at] + 1]++;
  for (let index = 1; index <= count; index++) next[index] += next[index - 1];
  const sorted: LinkArrays = {
    a: new Uint32Array(size),
    b: new Uint32Array(size),
    weight: new Float64Array(size),
  };
  for (let at = 0; at < size; at++) {
    const to = next[keys[at]]++;
    sorted.a[to] = links.a[at];
    sorted.b[to] = links.b[at];
    sorted.weight[to] = links.weight[at];
  }
  return sorted;
}

/** The most slots a leaf of the slot tree holds. */
const LEAF_SLOTS = 16;

/**
 * A balanced tree over the slots, for finding one near a point. A lookup
 * follows one path to a leaf and scans at most `LEAF_SLOTS` slots, even for a
 * dense hub or a nearly full spiral. Full subtrees are pruned.
 */
class SlotTree {
  readonly used: Uint8Array;
  /** Every slot, ordered so each leaf's slots are one run. */
  readonly order: Uint32Array;
  /** Per tree node: where its run of `order` starts and how long it is. */
  readonly start: Int32Array;
  readonly length: Int32Array;
  private readonly slots: PointArrays;
  private readonly left: Float64Array;
  private readonly right: Float64Array;
  private readonly top: Float64Array;
  private readonly bottom: Float64Array;
  /** The first child and the second, or -1 for a leaf. */
  private readonly first: Int32Array;
  private readonly second: Int32Array;
  private readonly parent: Int32Array;
  /** Free slots under each tree node. */
  private readonly remaining: Int32Array;
  private size = 0;

  constructor(slots: PointArrays) {
    const count = slots.x.length;
    this.slots = slots;
    this.used = new Uint8Array(count);
    this.order = Uint32Array.from({ length: count }, (_, slot) => slot);
    // Halving stops at `LEAF_SLOTS`, so a split leaves at least half as many.
    const most = Math.max(1, Math.ceil((4 * count) / LEAF_SLOTS));
    this.start = new Int32Array(most);
    this.length = new Int32Array(most);
    this.left = new Float64Array(most);
    this.right = new Float64Array(most);
    this.top = new Float64Array(most);
    this.bottom = new Float64Array(most);
    this.first = new Int32Array(most).fill(-1);
    this.second = new Int32Array(most).fill(-1);
    this.parent = new Int32Array(most);
    this.remaining = new Int32Array(most);
    this.build(0, count, -1);
  }

  private build(start: number, end: number, parent: number): number {
    const { x, y } = this.slots;
    const node = this.size++;
    let left = Infinity,
      right = -Infinity,
      top = Infinity,
      bottom = -Infinity;
    for (let at = start; at < end; at++) {
      const slot = this.order[at];
      left = Math.min(left, x[slot]);
      right = Math.max(right, x[slot]);
      top = Math.min(top, y[slot]);
      bottom = Math.max(bottom, y[slot]);
    }
    this.left[node] = left;
    this.right[node] = right;
    this.top[node] = top;
    this.bottom[node] = bottom;
    this.start[node] = start;
    this.length[node] = end - start;
    this.remaining[node] = end - start;
    this.parent[node] = parent;
    if (end - start > LEAF_SLOTS) {
      const axis = right - left >= bottom - top ? x : y;
      this.order
        .subarray(start, end)
        .sort((a, b) => axis[a] - axis[b] || a - b);
      const middle = start + ((end - start) >> 1);
      this.first[node] = this.build(start, middle, node);
      this.second[node] = this.build(middle, end, node);
    }
    return node;
  }

  private boxDistance(node: number, x: number, y: number): number {
    const dx = Math.max(this.left[node] - x, 0, x - this.right[node]);
    const dy = Math.max(this.top[node] - y, 0, y - this.bottom[node]);
    return dx * dx + dy * dy;
  }

  /** The leaf nearest the point, whether or not its slots are taken. */
  leafNear(x: number, y: number): number {
    let node = 0;
    while (this.first[node] >= 0) {
      const a = this.first[node];
      const b = this.second[node];
      node = this.boxDistance(a, x, y) <= this.boxDistance(b, x, y) ? a : b;
    }
    return node;
  }

  /** Take a free slot near the point. */
  take(x: number, y: number): number {
    let node = 0;
    while (this.first[node] >= 0) {
      const a = this.first[node];
      const b = this.second[node];
      node =
        this.remaining[a] &&
        (!this.remaining[b] ||
          this.boxDistance(a, x, y) <= this.boxDistance(b, x, y))
          ? a
          : b;
    }
    let best = -1;
    let distance = Infinity;
    const end = this.start[node] + this.length[node];
    for (let at = this.start[node]; at < end; at++) {
      const slot = this.order[at];
      if (this.used[slot]) continue;
      const dx = this.slots.x[slot] - x;
      const dy = this.slots.y[slot] - y;
      const candidate = dx * dx + dy * dy;
      if (candidate < distance || (candidate === distance && slot < best)) {
        best = slot;
        distance = candidate;
      }
    }
    this.used[best] = 1;
    for (; node >= 0; node = this.parent[node]) this.remaining[node]--;
    return best;
  }
}

/** The links of each node as one run per node: node `i` has the entries from
 * `offsets[i]` to `offsets[i + 1]`. */
type Relations = {
  offsets: Uint32Array;
  neighbour: Uint32Array;
  weight: Float64Array;
  /** Where the same link sits among its other end's entries. */
  reverse: Uint32Array;
  /** The summed weight of each node's links. */
  degree: Float64Array;
};

function relationsOf(count: number, links: LinkArrays): Relations {
  const size = links.weight.length;
  const degree = new Float64Array(count);
  const offsets = new Uint32Array(count + 1);
  for (let at = 0; at < size; at++) {
    degree[links.a[at]] += links.weight[at];
    degree[links.b[at]] += links.weight[at];
    offsets[links.a[at] + 1]++;
    offsets[links.b[at] + 1]++;
  }
  for (let index = 1; index <= count; index++)
    offsets[index] += offsets[index - 1];
  const next = offsets.slice();
  const neighbour = new Uint32Array(size * 2);
  const weight = new Float64Array(size * 2);
  const reverse = new Uint32Array(size * 2);
  for (let at = 0; at < size; at++) {
    const forward = next[links.a[at]]++;
    const back = next[links.b[at]]++;
    neighbour[forward] = links.b[at];
    neighbour[back] = links.a[at];
    weight[forward] = links.weight[at];
    weight[back] = links.weight[at];
    reverse[forward] = back;
    reverse[back] = forward;
  }
  return { offsets, neighbour, weight, reverse, degree };
}

/** Plain, not squared, length: squaring rewards parking a title between
 * distant ties, which breaks up tight groups of related titles. */
function distance(ax: number, ay: number, bx: number, by: number): number {
  return Math.sqrt((ax - bx) * (ax - bx) + (ay - by) * (ay - by));
}

/** How many times every title may trade places after the growth. */
const SWAP_PASSES = 2;

/**
 * Assign titles to a fixed spiral's slots; entry `i` of the answer is the slot
 * title `i` takes. The strongest ties grow first; each title takes a free slot
 * near its neighbours' weighted centre, and its anchor when it has one. The
 * bounded swap passes then shorten incident relationships without changing any
 * spiral point or accepting a worse assignment.
 *
 * `links` must be canonical (see `canonicalLinks`).
 */
export function assignSpiralSlots(
  slots: PointArrays,
  links: LinkArrays,
  anchors: AnchorArrays,
  swapPasses: number = SWAP_PASSES,
): Int32Array {
  const count = slots.x.length;
  const identity = Int32Array.from({ length: count }, (_, index) => index);
  const anchored = anchors.weight.some((weight) => weight > 0);
  if (count < 2 || (links.weight.length === 0 && !anchored)) return identity;
  const relations = relationsOf(count, links);
  const { degree } = relations;
  // The most tied titles first; also the order the swap passes visit them in.
  const seeds = Uint32Array.from(identity).sort(
    (a, b) =>
      degree[b] - degree[a] || anchors.weight[b] - anchors.weight[a] || a - b,
  );
  const tree = new SlotTree(slots);
  const grown = growAssignment(slots, relations, anchors, seeds, tree);
  const cost = (assignment: Int32Array) =>
    assignmentCost(assignment, slots, links, anchors);
  const assignment = cost(identity) < cost(grown) ? identity : grown;
  improveBySwapping(
    assignment,
    slots,
    relations,
    anchors,
    seeds,
    tree,
    swapPasses,
  );
  return assignment;
}

/** The weighted length of every link and every pull toward an anchor. */
function assignmentCost(
  assignment: Int32Array,
  { x, y }: PointArrays,
  links: LinkArrays,
  anchors: AnchorArrays,
): number {
  let sum = 0;
  for (let at = 0; at < links.weight.length; at++) {
    const a = assignment[links.a[at]];
    const b = assignment[links.b[at]];
    sum += links.weight[at] * distance(x[a], y[a], x[b], y[b]);
  }
  for (let node = 0; node < assignment.length; node++) {
    const weight = anchors.weight[node];
    if (!weight) continue;
    const slot = assignment[node];
    sum +=
      weight * distance(x[slot], y[slot], anchors.x[node], anchors.y[node]);
  }
  return sum;
}

/**
 * Place every title once. The title with the largest share of its ties already
 * placed goes next, so a group of related titles fills in before the growth
 * moves on; with none waiting, the next seed starts a new group.
 */
function growAssignment(
  slots: PointArrays,
  { offsets, neighbour, weight, degree }: Relations,
  anchors: AnchorArrays,
  seeds: Uint32Array,
  tree: SlotTree,
): Int32Array {
  const count = slots.x.length;
  const assignment = new Int32Array(count).fill(-1);
  /** The weight of a title's ties already placed, and the strongest one. */
  const support = new Float64Array(count);
  const strongest = new Float64Array(count);
  // Targets start at each title's anchor; placed neighbours add to them. A
  // title's target is its weighted sum of points over `pull`.
  const pull = Float64Array.from(anchors.weight);
  const sumX = anchors.x.map((x, node) => x * anchors.weight[node]);
  const sumY = anchors.y.map((y, node) => y * anchors.weight[node]);

  // An indexed heap holds at most one entry per title, rather than one entry
  // per score update in a dense neighbourhood.
  const heap = new Int32Array(count);
  const heapIndex = new Int32Array(count).fill(-1);
  let heapSize = 0;
  const preferred = (a: number, b: number) => {
    // The shares `support / degree` compared without dividing.
    const shareA = support[a] * degree[b];
    const shareB = support[b] * degree[a];
    if (shareA !== shareB) return shareA > shareB;
    if (strongest[a] !== strongest[b]) return strongest[a] > strongest[b];
    if (degree[a] !== degree[b]) return degree[a] > degree[b];
    return a < b;
  };
  const settle = (node: number, index: number) => {
    heap[index] = node;
    heapIndex[node] = index;
  };
  const raise = (node: number) => {
    let index = heapIndex[node] < 0 ? heapSize++ : heapIndex[node];
    while (index > 0) {
      const parent = (index - 1) >> 1;
      if (!preferred(node, heap[parent])) break;
      settle(heap[parent], index);
      index = parent;
    }
    settle(node, index);
  };
  const pop = () => {
    const node = heap[0];
    heapIndex[node] = -1;
    const last = heap[--heapSize];
    if (heapSize === 0) return node;
    let index = 0;
    for (;;) {
      let child = index * 2 + 1;
      if (child >= heapSize) break;
      if (child + 1 < heapSize && preferred(heap[child + 1], heap[child]))
        child++;
      if (!preferred(heap[child], last)) break;
      settle(heap[child], index);
      index = child;
    }
    settle(last, index);
    return node;
  };

  let seed = 0;
  let firstFree = 0;
  for (let placed = 0; placed < count; placed++) {
    while (assignment[seeds[seed]] >= 0) seed++;
    const node = heapSize > 0 ? pop() : seeds[seed];
    while (tree.used[firstFree]) firstFree++;
    const slot =
      pull[node] > 0
        ? tree.take(sumX[node] / pull[node], sumY[node] / pull[node])
        : tree.take(slots.x[firstFree], slots.y[firstFree]);
    assignment[node] = slot;
    const x = slots.x[slot];
    const y = slots.y[slot];
    for (let at = offsets[node]; at < offsets[node + 1]; at++) {
      const other = neighbour[at];
      if (assignment[other] >= 0) continue;
      const tie = weight[at];
      support[other] += tie;
      pull[other] += tie;
      strongest[other] = Math.max(strongest[other], tie);
      sumX[other] += x * tie;
      sumY[other] += y * tie;
      raise(other);
    }
  }
  return assignment;
}

/** The most relations examined for one title's swap, so a hub stays cheap. */
const SWAP_BUDGET = 2048;
/** A swap must shorten the relations by more than rounding could. */
const SWAP_GAIN = 1e-6;

/**
 * Let each title trade places, in place, with the one whose slot shortens both
 * their relations most. Candidates sit in the leaf nearest the title's target
 * and in the leaf around its strongest neighbour.
 */
function improveBySwapping(
  assignment: Int32Array,
  slots: PointArrays,
  { offsets, neighbour, weight, reverse, degree }: Relations,
  anchors: AnchorArrays,
  seeds: Uint32Array,
  tree: SlotTree,
  passes: number,
): void {
  const count = assignment.length;
  const occupant = new Int32Array(count);
  // Where each title is now, and how long each of its relations is, so that
  // scoring a swap only measures the new lengths.
  const nodeX = new Float64Array(count);
  const nodeY = new Float64Array(count);
  const lengths = new Float64Array(neighbour.length);
  const move = (node: number, slot: number) => {
    assignment[node] = slot;
    occupant[slot] = node;
    nodeX[node] = slots.x[slot];
    nodeY[node] = slots.y[slot];
  };
  const measure = (node: number) => {
    for (let at = offsets[node]; at < offsets[node + 1]; at++) {
      const other = neighbour[at];
      const length = distance(
        nodeX[node],
        nodeY[node],
        nodeX[other],
        nodeY[other],
      );
      lengths[at] = length;
      lengths[reverse[at]] = length;
    }
  };
  for (let node = 0; node < count; node++) move(node, assignment[node]);
  for (let node = 0; node < count; node++) measure(node);

  // The candidates for one title's swap: the slot, who holds it, the point,
  // the change in the title's own lengths, and the relation the two share.
  const most = LEAF_SLOTS * 2;
  const slotAt = new Int32Array(most);
  const holder = new Int32Array(most);
  const shared = new Int32Array(most);
  const candidateX = new Float64Array(most);
  const candidateY = new Float64Array(most);
  const delta = new Float64Array(most);
  /** A holder's candidate number plus one, or 0 for any other title. */
  const candidateOf = new Uint8Array(count);

  for (let pass = 0; pass < passes; pass++) {
    for (const node of seeds) {
      const first = offsets[node];
      const end = offsets[node + 1];
      const pull = anchors.weight[node];
      if (first === end && !pull) continue;
      const anchorX = anchors.x[node];
      const anchorY = anchors.y[node];

      let sumX = anchorX * pull;
      let sumY = anchorY * pull;
      let strongestAt = first;
      for (let at = first; at < end; at++) {
        sumX += nodeX[neighbour[at]] * weight[at];
        sumY += nodeY[neighbour[at]] * weight[at];
        if (weight[at] > weight[strongestAt]) strongestAt = at;
      }
      const total = degree[node] + pull;
      const targetLeaf = tree.leafNear(sumX / total, sumY / total);
      const tieLeaf =
        first === end
          ? targetLeaf
          : tree.leafNear(
              nodeX[neighbour[strongestAt]],
              nodeY[neighbour[strongestAt]],
            );

      let candidates = 0;
      let budget = SWAP_BUDGET;
      const gather = (leaf: number) => {
        const stop = tree.start[leaf] + tree.length[leaf];
        for (let at = tree.start[leaf]; at < stop; at++) {
          const slot = tree.order[at];
          const other = occupant[slot];
          if (other === node) continue;
          const work = end - first + offsets[other + 1] - offsets[other] + 2;
          if (work > budget) continue;
          budget -= work;
          slotAt[candidates] = slot;
          holder[candidates] = other;
          shared[candidates] = -1;
          candidateX[candidates] = slots.x[slot];
          candidateY[candidates] = slots.y[slot];
          delta[candidates] = 0;
          candidateOf[other] = ++candidates;
        }
      };
      gather(targetLeaf);
      if (tieLeaf !== targetLeaf) gather(tieLeaf);

      const x = nodeX[node];
      const y = nodeY[node];
      if (pull) {
        const current = distance(x, y, anchorX, anchorY);
        for (let index = 0; index < candidates; index++)
          delta[index] +=
            pull *
            (distance(candidateX[index], candidateY[index], anchorX, anchorY) -
              current);
      }
      // One pass over the title's relations scores every candidate at once.
      for (let at = first; at < end; at++) {
        const other = neighbour[at];
        const otherX = nodeX[other];
        const otherY = nodeY[other];
        const tie = weight[at];
        const current = lengths[at];
        // The relation between the two titles trading places keeps its
        // length, so it must not count toward that candidate.
        const own = candidateOf[other] - 1;
        const kept = own >= 0 ? delta[own] : 0;
        for (let index = 0; index < candidates; index++) {
          const dx = candidateX[index] - otherX;
          const dy = candidateY[index] - otherY;
          delta[index] += tie * (Math.sqrt(dx * dx + dy * dy) - current);
        }
        if (own >= 0) {
          delta[own] = kept;
          shared[own] = reverse[at];
        }
      }

      let best = -1;
      let bestDelta = -SWAP_GAIN;
      for (let index = 0; index < candidates; index++) {
        const other = holder[index];
        candidateOf[other] = 0;
        let otherDelta = 0;
        const otherPull = anchors.weight[other];
        if (otherPull) {
          const toX = anchors.x[other];
          const toY = anchors.y[other];
          otherDelta +=
            otherPull *
            (distance(x, y, toX, toY) -
              distance(nodeX[other], nodeY[other], toX, toY));
        }
        const skip = shared[index];
        for (let at = offsets[other]; at < offsets[other + 1]; at++) {
          if (at === skip) continue;
          const dx = x - nodeX[neighbour[at]];
          const dy = y - nodeY[neighbour[at]];
          otherDelta +=
            weight[at] * (Math.sqrt(dx * dx + dy * dy) - lengths[at]);
        }
        const change = delta[index] + otherDelta;
        if (change < bestDelta) {
          best = index;
          bestDelta = change;
        }
      }
      if (best < 0) continue;
      const other = holder[best];
      const from = assignment[node];
      move(node, slotAt[best]);
      move(other, from);
      measure(node);
      measure(other);
    }
  }
}

/**
 * Pack circles so the most related ones touch. Circles join in order of
 * their ties to those already placed, each at the free tangent position
 * nearest the weighted centre of its placed relations. Unrelated circles
 * gather around the origin. `affinity` is a symmetric row-major matrix.
 */
export function packRelatedCircles(
  radii: readonly number[],
  affinity: Float64Array,
  gap: number,
): LayoutPoint[] {
  const count = radii.length;
  const centres: LayoutPoint[] = Array.from({ length: count }, () => ({
    x: 0,
    y: 0,
  }));
  if (count < 2) return centres;
  const placed: number[] = [];
  const isPlaced = new Uint8Array(count);
  const link = new Float64Array(count);
  const total = new Float64Array(count);
  for (let a = 0; a < count; a++)
    for (let b = 0; b < count; b++)
      if (a !== b) total[a] += affinity[a * count + b];
  const better = (a: number, b: number, score: Float64Array) =>
    score[a] > score[b] ||
    (score[a] === score[b] &&
      (radii[a] > radii[b] || (radii[a] === radii[b] && a < b)));
  const fits = (point: LayoutPoint, radius: number) =>
    placed.every(
      (other) =>
        Math.hypot(point.x - centres[other].x, point.y - centres[other].y) >=
        radii[other] + radius + gap - 1e-6,
    );
  for (let step = 0; step < count; step++) {
    let next = -1;
    for (let index = 0; index < count; index++) {
      if (isPlaced[index]) continue;
      if (next < 0 || better(index, next, step ? link : total)) next = index;
    }
    const radius = radii[next];
    if (step > 0) {
      let target = { x: 0, y: 0 };
      if (link[next] > 0) {
        let x = 0,
          y = 0;
        for (const other of placed) {
          const weight = affinity[next * count + other];
          x += centres[other].x * weight;
          y += centres[other].y * weight;
        }
        target = { x: x / link[next], y: y / link[next] };
      }
      // Tangent positions around the circles nearest the target bound the
      // search; a far-side tangent always exists, so one of them fits.
      const near = placed
        .slice()
        .sort(
          (a, b) =>
            Math.hypot(centres[a].x - target.x, centres[a].y - target.y) -
              radii[a] -
              (Math.hypot(centres[b].x - target.x, centres[b].y - target.y) -
                radii[b]) || a - b,
        )
        .slice(0, 16);
      const candidates: LayoutPoint[] = [];
      for (const other of near) {
        const centre = centres[other];
        const reach = radii[other] + radius + gap;
        let dx = target.x - centre.x,
          dy = target.y - centre.y;
        let length = Math.hypot(dx, dy);
        if (length < 1e-9) {
          dx = centre.x;
          dy = centre.y;
          length = Math.hypot(dx, dy);
          if (length < 1e-9) [dx, dy, length] = [1, 0, 1];
        }
        candidates.push({
          x: centre.x + (dx / length) * reach,
          y: centre.y + (dy / length) * reach,
        });
      }
      for (let i = 0; i < near.length; i++) {
        for (let j = i + 1; j < near.length; j++) {
          const a = centres[near[i]];
          const b = centres[near[j]];
          const ra = radii[near[i]] + radius + gap;
          const rb = radii[near[j]] + radius + gap;
          const span = Math.hypot(b.x - a.x, b.y - a.y);
          if (span < 1e-9 || span > ra + rb || span < Math.abs(ra - rb))
            continue;
          const along = (ra * ra - rb * rb + span * span) / (2 * span);
          const across = Math.sqrt(Math.max(0, ra * ra - along * along));
          const ux = (b.x - a.x) / span,
            uy = (b.y - a.y) / span;
          const mx = a.x + ux * along,
            my = a.y + uy * along;
          candidates.push({ x: mx - uy * across, y: my + ux * across });
          candidates.push({ x: mx + uy * across, y: my - ux * across });
        }
      }
      let best: LayoutPoint | null = null;
      let distance = Infinity;
      for (const candidate of candidates) {
        const candidateDistance = Math.hypot(
          candidate.x - target.x,
          candidate.y - target.y,
        );
        if (candidateDistance < distance - 1e-9 && fits(candidate, radius)) {
          best = candidate;
          distance = candidateDistance;
        }
      }
      if (!best) {
        const extent = Math.max(
          ...placed.map(
            (other) =>
              Math.hypot(centres[other].x, centres[other].y) + radii[other],
          ),
        );
        best = { x: extent + radius + gap, y: 0 };
      }
      centres[next] = best;
    }
    placed.push(next);
    isPlaced[next] = 1;
    for (let index = 0; index < count; index++)
      if (!isPlaced[index]) link[index] += affinity[index * count + next];
  }
  // Centre the packing's bounding box so the framing extent stays tight.
  const left = Math.min(...centres.map((c, i) => c.x - radii[i]));
  const right = Math.max(...centres.map((c, i) => c.x + radii[i]));
  const top = Math.min(...centres.map((c, i) => c.y - radii[i]));
  const bottom = Math.max(...centres.map((c, i) => c.y + radii[i]));
  const shiftX = (left + right) / 2;
  const shiftY = (top + bottom) / 2;
  return centres.map((c) => ({ x: c.x - shiftX, y: c.y - shiftY }));
}
