import assert from "node:assert/strict";
import test from "node:test";

import { convexHull } from "./library-graph-layout.ts";
import { graphPosterInViewport } from "./library-graph-posters.ts";
import {
  createGraphScene,
  projectGraphPoint,
  type GraphProjection,
  type SceneNode,
} from "./library-graph-scene.ts";

const WIDTH = 800;
const HEIGHT = 500;
const UNPLACED = -1;

/** Titles scattered without order, with a folded neighbourhood and some
 * titles from outside the library among them. */
function nodesOf(count: number): Map<string, SceneNode> {
  return new Map(
    Array.from({ length: count }, (_, index) => [
      `invented:${index}`,
      {
        x: ((index * 7919) % 2003) - 1000,
        y: ((index * 104729) % 1709) - 850,
        size: 3 + (index % 9),
        clusterId: index % 5,
        ...(index % 97 === 3 ? { collapsedClusterId: 4, size: 60 } : {}),
        ...(index % 41 === 5 ? { ghost: true } : {}),
      },
    ]),
  );
}

const sceneOf = (nodes: ReadonlyMap<string, SceneNode>) =>
  createGraphScene(
    { forEachNode: (visit) => nodes.forEach((node, key) => visit(key, node)) },
    (clusterId) => (clusterId === 2 ? UNPLACED : clusterId),
  );

const projections: GraphProjection[] = [0.2, 0.7, 2, 9].flatMap((scale) =>
  [
    [0, 0],
    [900, -700],
    [5000, 0],
  ].map(([x, y]) => ({
    x0: WIDTH / 2 - x * scale,
    y0: HEIGHT / 2 + y * scale,
    xx: scale,
    xy: 0,
    yx: 0,
    yy: -scale,
    sizeScale: scale,
  })),
);
const turned: GraphProjection = {
  x0: 300,
  y0: 260,
  xx: 0.8,
  xy: 0.6,
  yx: 0.6,
  yy: -0.8,
  sizeScale: 1,
};

test("the titles in view are exactly those whose posters touch it, in drawing order", () => {
  for (const count of [0, 1, 40, 3000]) {
    const nodes = nodesOf(count);
    const scene = sceneOf(nodes);
    // The first frame of a scene takes another path than the later ones.
    for (const projection of [projections[0], ...projections, turned]) {
      const expected: unknown[] = [];
      nodes.forEach((node, key) => {
        const point = projectGraphPoint(projection, node.x, node.y);
        const size = node.size * projection.sizeScale;
        if (graphPosterInViewport(point, size, WIDTH, HEIGHT))
          expected.push([key, point, size]);
      });
      const seen: unknown[] = [];
      scene.forEachInView(projection, WIDTH, HEIGHT, (slot, point, size) =>
        seen.push([scene.keys[slot], point, size]),
      );
      assert.deepEqual(seen, expected);
    }
  }
});

test("a view with no usable projection still answers", () => {
  const scene = sceneOf(nodesOf(40));
  const flat = { ...turned, xx: 0, xy: 0, yx: 0, yy: 0, sizeScale: 0 };
  let visits = 0;
  for (let frame = 0; frame < 2; frame += 1)
    scene.forEachInView(flat, WIDTH, HEIGHT, () => (visits += 1));
  assert.equal(visits, 80);
});

test("a zone's middle and outline follow its own titles on screen", () => {
  const nodes = nodesOf(903);
  const scene = sceneOf(nodes);
  for (const projection of [...projections, turned]) {
    for (const zone of [UNPLACED, 0, 1, 3, 4]) {
      const points = [...nodes.values()]
        .filter(
          (node) =>
            node.collapsedClusterId === undefined &&
            !node.ghost &&
            (node.clusterId === 2 ? UNPLACED : node.clusterId) === zone,
        )
        .map((node) => projectGraphPoint(projection, node.x, node.y));
      const median = (values: number[]) =>
        values.sort((a, b) => a - b)[values.length >> 1];
      assert.deepEqual(scene.zoneMiddle(zone, projection), {
        x: median(points.map((point) => point.x)),
        y: median(points.map((point) => point.y)),
      });
      assert.deepEqual(scene.zoneHull(zone, projection), convexHull(points));
    }
  }
  assert.equal(scene.hasZone(2), false);
  assert.equal(scene.zoneMiddle(2, turned), null);
  assert.deepEqual(scene.zoneHull(2, turned), []);
});

test("folded neighbourhoods and titles outside the library are listed apart", () => {
  const nodes = new Map<string, SceneNode>([
    ["a", { x: 0, y: 0, size: 1, clusterId: 1 }],
    ["b", { x: 0, y: 0, size: 1, clusterId: 2, collapsedClusterId: 2 }],
    ["c", { x: 0, y: 0, size: 1, clusterId: 1, ghost: true }],
  ]);
  const scene = sceneOf(nodes);
  assert.deepEqual(
    scene.collapsed.map((slot) => scene.keys[slot]),
    ["b"],
  );
  assert.deepEqual(
    scene.ghosts.map((slot) => scene.keys[slot]),
    ["c"],
  );
});
