import assert from "node:assert/strict";
import test from "node:test";
import { PALETTES, isGlassOnlyPalette, paletteHoneycomb } from "./palettes.ts";
import {
  HONEYCOMB_SCHEMES,
  cellLight,
  honeycombCells,
  honeycombScheme,
  islandsAt,
  neonAt,
  routeLength,
  routeUpTo,
  traceRoute,
} from "./honeycomb-wallpaper.ts";

test("every honeycomb palette has a scheme in both modes, and only those do", () => {
  const withHoneycomb = PALETTES.filter((palette) => paletteHoneycomb(palette));
  assert.deepEqual(
    withHoneycomb.map((palette) => palette.id).sort(),
    Object.keys(HONEYCOMB_SCHEMES).sort(),
  );
  for (const palette of withHoneycomb) {
    assert.ok(isGlassOnlyPalette(palette));
    assert.ok(honeycombScheme(palette.id, true));
    assert.ok(honeycombScheme(palette.id, false));
  }
  assert.equal(honeycombScheme("LAGOON", true), null);
  assert.equal(honeycombScheme(undefined, true), null);
});

test("the grid is the same on every call and has a few of each kind", () => {
  const first = honeycombCells();
  assert.deepEqual(first, honeycombCells());
  for (const kind of ["outline", "fill", "hot", "inner"]) {
    assert.ok(
      first.some((cell) => cell.kind === kind),
      kind,
    );
  }
});

test("islands leave blank areas and light their own cells", () => {
  const cells = honeycombCells();
  for (const seconds of [0, 90, 400]) {
    const lit = cells.filter(
      (cell) => cellLight(cell, islandsAt(seconds)).light > 0.01,
    ).length;
    assert.ok(lit > cells.length * 0.1, `some cells lit at ${seconds}s`);
    assert.ok(lit < cells.length * 0.6, `blank areas remain at ${seconds}s`);
  }
});

test("a trace runs level or along the 60 degree grain, and stops where the dot is", () => {
  const route = traceRoute([200, 200, 100], [1200, 800, 120]);
  for (let i = 1; i < route.length; i += 1) {
    const dx = route[i][0] - route[i - 1][0];
    const dy = route[i][1] - route[i - 1][1];
    const angle = Math.abs((Math.atan2(dy, dx) * 180) / Math.PI);
    assert.ok(
      Math.abs(dy) < 1e-9 || Math.abs(angle - 60) < 1e-6,
      `segment ${i} at ${angle} degrees`,
    );
  }
  const length = routeLength(route);
  assert.deepEqual(routeUpTo(route, length).at(-1), route.at(-1));
  assert.ok(
    Math.abs(routeLength(routeUpTo(route, length / 2)) - length / 2) < 1e-6,
  );
});

test("weighted schemes light every colour in proportion", () => {
  const scheme = honeycombScheme("PSYCHOSIS", true)!;
  const counts = new Map<string, number>();
  for (const cell of honeycombCells()) {
    const colour = neonAt(scheme, cell.tone);
    counts.set(colour, (counts.get(colour) ?? 0) + 1);
  }
  const total = honeycombCells().length;
  const totalWeight = scheme.weights!.reduce((sum, w) => sum + w, 0);
  scheme.neon.forEach((colour, index) => {
    const share = (counts.get(colour) ?? 0) / total;
    const expected = scheme.weights![index] / totalWeight;
    assert.ok(
      Math.abs(share - expected) < 0.05,
      `${colour}: ${share} vs ${expected}`,
    );
  });
});

test("unweighted schemes keep the leading colour first", () => {
  const scheme = honeycombScheme("NEON", true)!;
  assert.equal(neonAt(scheme, 0.1), scheme.neon[0]);
  assert.equal(neonAt(scheme, 0.6), scheme.neon[1]);
  assert.equal(neonAt(scheme, 0.9), scheme.neon[0]);
});
