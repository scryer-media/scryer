// The drawn graph as flat arrays, built once each time the graph changes, so a
// camera frame reads only the titles in view instead of every title.

import { convexHull, type LayoutPoint } from "./library-graph-layout.ts";
import { graphPosterInViewport } from "./library-graph-posters.ts";

/** Graph coordinates to viewport pixels, and graph sizes to pixel radii. */
export type GraphProjection = {
  x0: number;
  y0: number;
  xx: number;
  xy: number;
  yx: number;
  yy: number;
  sizeScale: number;
};

export type SceneNode = {
  x: number;
  y: number;
  size: number;
  clusterId: number;
  collapsedClusterId?: number;
  ghost?: boolean;
};

export function projectGraphPoint(
  projection: GraphProjection,
  x: number,
  y: number,
): LayoutPoint {
  return {
    x: projection.x0 + projection.xx * x + projection.yx * y,
    y: projection.y0 + projection.xy * x + projection.yy * y,
  };
}

/** About how many titles one grid cell holds. */
const TITLES_PER_CELL = 8;

type Grid = {
  left: number;
  top: number;
  cell: number;
  columns: number;
  rows: number;
  /** Cell `c` holds the entries of `slots` from `starts[c]` on. */
  starts: Uint32Array;
  slots: Uint32Array;
  /** The largest title, which may reach into view from outside it. */
  largest: number;
};

export type GraphScene<A extends SceneNode> = ReturnType<
  typeof createGraphScene<A>
>;

/**
 * Indexes the drawn nodes. A node's slot is its place in drawing order.
 * `zoneOf` names the neighbourhood a title is drawn in.
 */
export function createGraphScene<A extends SceneNode>(
  graph: { forEachNode(visit: (key: string, attributes: A) => void): void },
  zoneOf: (clusterId: number) => number,
) {
  const keys: string[] = [];
  const attributes: A[] = [];
  /** Slots of folded neighbourhoods, and of titles outside the library. */
  const collapsed: number[] = [];
  const ghosts: number[] = [];
  /** The clusters with a title of their own drawn. */
  const unfoldedClusters = new Set<number>();
  graph.forEachNode((key, node) => {
    const slot = keys.length;
    keys.push(key);
    attributes.push(node);
    if (node.collapsedClusterId !== undefined) collapsed.push(slot);
    else unfoldedClusters.add(node.clusterId);
    if (node.ghost) ghosts.push(slot);
  });

  let grid: Grid | null = null;
  let used = false;
  const buildGrid = (): Grid => {
    let left = Infinity,
      top = Infinity,
      right = -Infinity,
      bottom = -Infinity,
      largest = 0,
      count = 0;
    for (const { x, y, size, collapsedClusterId } of attributes) {
      if (collapsedClusterId !== undefined) continue;
      left = Math.min(left, x);
      right = Math.max(right, x);
      top = Math.min(top, y);
      bottom = Math.max(bottom, y);
      largest = Math.max(largest, size);
      count += 1;
    }
    const width = Math.max(1, right - left);
    const height = Math.max(1, bottom - top);
    // Titles strung along a line would make a cell sized by area tiny, so
    // neither side is cut into more cells than there are titles to hold.
    const cells = Math.max(1, Math.ceil(count / TITLES_PER_CELL));
    const cell = Math.max(
      Math.sqrt((width * height) / cells),
      width / cells,
      height / cells,
    );
    const columns = count ? Math.floor(width / cell) + 1 : 0;
    const rows = count ? Math.floor(height / cell) + 1 : 0;
    const cellOf = ({ x, y }: A) =>
      Math.min(rows - 1, Math.floor((y - top) / cell)) * columns +
      Math.min(columns - 1, Math.floor((x - left) / cell));
    const starts = new Uint32Array(columns * rows + 1);
    for (const node of attributes)
      if (node.collapsedClusterId === undefined) starts[cellOf(node) + 1] += 1;
    for (let at = 1; at < starts.length; at += 1) starts[at] += starts[at - 1];
    const next = starts.slice();
    const slots = new Uint32Array(count);
    attributes.forEach((node, slot) => {
      if (node.collapsedClusterId === undefined)
        slots[next[cellOf(node)]++] = slot;
    });
    return { left, top, cell, columns, rows, starts, slots, largest };
  };

  /** Slots that may be in view: every one that is, and some near it. */
  const candidates = (
    { x0, y0, xx, xy, yx, yy, sizeScale }: GraphProjection,
    width: number,
    height: number,
  ): Iterable<number> => {
    // A glide moves the titles, and so makes a new scene, every frame; the
    // grid is worth building only for a scene that is drawn again.
    if (!used) {
      used = true;
      return keys.keys();
    }
    grid ??= buildGrid();
    const { left, top, cell, columns, rows, starts, slots, largest } = grid;
    const determinant = xx * yy - xy * yx;
    if (
      !Number.isFinite(determinant) ||
      determinant === 0 ||
      !(columns * rows > 0)
    )
      return keys.keys();
    const margin = largest * sizeScale;
    let minX = Infinity,
      minY = Infinity,
      maxX = -Infinity,
      maxY = -Infinity;
    for (const px of [-margin, width + margin]) {
      for (const py of [-margin, height + margin]) {
        const x = (yy * (px - x0) - yx * (py - y0)) / determinant;
        const y = (xx * (py - y0) - xy * (px - x0)) / determinant;
        minX = Math.min(minX, x);
        maxX = Math.max(maxX, x);
        minY = Math.min(minY, y);
        maxY = Math.max(maxY, y);
      }
    }
    const clamp = (value: number, limit: number) =>
      Math.min(limit, Math.max(0, value));
    // One cell wider all round, so rounding cannot drop a title on the edge.
    const c0 = clamp(Math.floor((minX - left) / cell) - 1, columns);
    const c1 = clamp(Math.floor((maxX - left) / cell) + 2, columns);
    const r0 = clamp(Math.floor((minY - top) / cell) - 1, rows);
    const r1 = clamp(Math.floor((maxY - top) / cell) + 2, rows);
    // With most of the graph in view, walking it in order beats gathering
    // and sorting its cells.
    if ((c1 - c0) * (r1 - r0) * 2 > columns * rows) return keys.keys();
    const found: number[] = [...collapsed];
    for (let row = r0; row < r1; row += 1) {
      const end = starts[row * columns + c1];
      for (let at = starts[row * columns + c0]; at < end; at += 1)
        found.push(slots[at]);
    }
    return Uint32Array.from(found).sort();
  };

  let zones: Map<
    number,
    { x: Float64Array; y: Float64Array; slots: number[] }
  > | null = null;
  /** The library's own titles by zone, each axis sorted on its own. */
  const zonePoints = () => {
    if (zones) return zones;
    const slotsByZone = new Map<number, number[]>();
    attributes.forEach((node, slot) => {
      // Titles outside the library never stretch or shift a neighbourhood.
      if (node.collapsedClusterId !== undefined || node.ghost) return;
      const id = zoneOf(node.clusterId);
      const slots = slotsByZone.get(id);
      if (slots) slots.push(slot);
      else slotsByZone.set(id, [slot]);
    });
    zones = new Map(
      Array.from(slotsByZone, ([id, slots]) => [
        id,
        {
          x: Float64Array.from(slots, (slot) => attributes[slot].x).sort(),
          y: Float64Array.from(slots, (slot) => attributes[slot].y).sort(),
          slots,
        },
      ]),
    );
    return zones;
  };
  const projected = (projection: GraphProjection, slots: readonly number[]) =>
    slots.map((slot) =>
      projectGraphPoint(projection, attributes[slot].x, attributes[slot].y),
    );

  return {
    keys: keys as readonly string[],
    attributes: attributes as readonly A[],
    collapsed: collapsed as readonly number[],
    ghosts: ghosts as readonly number[],
    unfoldedClusters: unfoldedClusters as ReadonlySet<number>,

    /** Calls `visit` for each node whose poster touches the viewport, in
     * drawing order. */
    forEachInView(
      projection: GraphProjection,
      width: number,
      height: number,
      visit: (slot: number, point: LayoutPoint, size: number) => void,
    ) {
      for (const slot of candidates(projection, width, height)) {
        const node = attributes[slot];
        const point = projectGraphPoint(projection, node.x, node.y);
        const size = node.size * projection.sizeScale;
        if (graphPosterInViewport(point, size, width, height))
          visit(slot, point, size);
      }
    },

    hasZone: (id: number) => zonePoints().has(id),

    /** The outline round a zone's titles on screen. */
    zoneHull: (id: number, projection: GraphProjection): LayoutPoint[] =>
      convexHull(projected(projection, zonePoints().get(id)?.slots ?? [])),

    /**
     * The middle of a zone's titles on screen: the median across and the
     * median down, the upper one of an even count. Null for an empty zone.
     */
    zoneMiddle(id: number, projection: GraphProjection): LayoutPoint | null {
      const points = zonePoints().get(id);
      if (!points) return null;
      const { x0, y0, xx, xy, yx, yy } = projection;
      const count = points.x.length;
      const upper = count >> 1;
      if (xy === 0 && yx === 0) {
        // Each screen axis follows one layout axis, forwards or flipped, so
        // the order along it is already known.
        const pick = (scale: number) => (scale < 0 ? count - 1 - upper : upper);
        return {
          x: x0 + xx * points.x[pick(xx)],
          y: y0 + yy * points.y[pick(yy)],
        };
      }
      const onScreen = projected(projection, points.slots);
      return {
        x: Float64Array.from(onScreen, (point) => point.x).sort()[upper],
        y: Float64Array.from(onScreen, (point) => point.y).sort()[upper],
      };
    },
  };
}
