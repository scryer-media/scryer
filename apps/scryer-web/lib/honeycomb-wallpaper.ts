/**
 * The honeycomb wallpaper behind the Glass style's neon palettes: islands of
 * hexagon cells that drift by lighting cells on their leading edge and
 * dimming them on their trailing edge, with a dot now and then running
 * between two islands and leaving a fading trace.
 *
 * Everything here is pure and works in a 1600 x 1000 frame that the canvas
 * scales to cover the window, so the same time gives the same picture.
 */

export type HoneycombPaletteId =
  "PSYCHOSIS" | "NEON" | "REACTOR" | "ACID" | "SYNTHWAVE";

export type HoneycombScheme = {
  /** Top-left and bottom-right of the ground. */
  ground: readonly [string, string];
  /** The neon colours cells and traces are drawn in. */
  neon: readonly string[];
  /** How often each neon colour lights a cell, in proportion. Without
   *  weights the first colour leads and the rest follow. */
  weights?: readonly number[];
};

export const HONEYCOMB_SCHEMES: Record<
  HoneycombPaletteId,
  /** A palette with no light scheme is shown dark only. */
  { dark: HoneycombScheme; light?: HoneycombScheme }
> = {
  PSYCHOSIS: {
    dark: {
      ground: ["#030a03", "#06201e"],
      // Yellow and green lead, teal and blue follow, pink is a rare spark.
      neon: ["#f9e900", "#64ff33", "#2ee6c0", "#14c8f5", "#ff2e88"],
      weights: [32, 32, 20, 10, 6],
    },
  },
  NEON: {
    dark: { ground: ["#05070d", "#0b1020"], neon: ["#22e5ff", "#ff2fb4"] },
    light: { ground: ["#eef3f8", "#dfe7f1"], neon: ["#0099b8", "#d0168a"] },
  },
  REACTOR: {
    dark: { ground: ["#0a0604", "#1a0d06"], neon: ["#ffb020", "#ff3b30"] },
    light: { ground: ["#f8f2ea", "#efe2d2"], neon: ["#c77800", "#d4261c"] },
  },
  ACID: {
    dark: { ground: ["#030a07", "#081a14"], neon: ["#7dff3a", "#18e0c0"] },
    light: { ground: ["#eef6f0", "#dcebe2"], neon: ["#3c9a10", "#0a9e86"] },
  },
  SYNTHWAVE: {
    dark: { ground: ["#08051a", "#150b30"], neon: ["#b07bff", "#ff4fd8"] },
    light: { ground: ["#f2eefa", "#e3dcf3"], neon: ["#7446d8", "#c42aa6"] },
  },
};

export function honeycombScheme(
  palette: string | undefined,
  dark: boolean,
): HoneycombScheme | null {
  const schemes =
    palette && palette in HONEYCOMB_SCHEMES
      ? HONEYCOMB_SCHEMES[palette as HoneycombPaletteId]
      : null;
  if (!schemes) return null;
  return dark ? schemes.dark : (schemes.light ?? schemes.dark);
}

/** The neon colour for a cell's tone, a roll from 0 to 1. */
export function neonAt(scheme: HoneycombScheme, tone: number): string {
  const { neon, weights } = scheme;
  if (!weights) {
    const index = tone < 0.45 ? 0 : tone < 0.75 ? 1 : 2;
    return neon[index % neon.length];
  }
  const total = weights.reduce((sum, weight) => sum + weight, 0);
  let edge = 0;
  for (let index = 0; index < neon.length; index++) {
    edge += (weights[index] ?? 0) / total;
    if (tone < edge) return neon[index];
  }
  return neon[neon.length - 1];
}

export const FRAME_WIDTH = 1600;
export const FRAME_HEIGHT = 1000;
export const CELL_RADIUS = 40;

export type Point = readonly [number, number];

/** x, y, radius, drift x, drift y, period in seconds, phase. */
const ISLANDS: readonly (readonly [
  number,
  number,
  number,
  number,
  number,
  number,
  number,
])[] = [
  [1180, 300, 250, 240, 130, 200, 0],
  [1300, 740, 210, 200, 110, 240, 2],
  [440, 780, 200, 220, 100, 220, 4],
  [820, 520, 140, 180, 140, 260, 1],
  [260, 240, 130, 160, 110, 190, 3],
];

/** Island pairs a dot may run between. */
export const ISLAND_LINKS: readonly (readonly [number, number])[] = [
  [0, 3],
  [3, 2],
  [1, 3],
  [0, 1],
  [4, 3],
  [2, 1],
];

/** Where an island stands at `seconds`, and how far it reaches. */
export function islandAt(
  index: number,
  seconds: number,
): [number, number, number] {
  const [x, y, radius, driftX, driftY, period, phase] = ISLANDS[index];
  const w = (2 * Math.PI) / period;
  return [
    x + driftX * Math.cos(w * seconds + phase),
    y + driftY * Math.sin(w * seconds * 1.3 + phase),
    radius * (1 + 0.1 * Math.sin(w * seconds * 2 + phase)),
  ];
}

export function islandsAt(seconds: number): [number, number, number][] {
  return ISLANDS.map((_, index) => islandAt(index, seconds));
}

export type CellKind = "outline" | "fill" | "hot" | "inner";

export type HoneycombCell = {
  x: number;
  y: number;
  /** A roll from 0 to 1 that picks the cell's neon colour; see neonAt. */
  tone: number;
  /** How deep inside an island the cell must be to light. */
  threshold: number;
  /** A fixed ripple that makes island edges ragged. */
  ripple: number;
  kind: CellKind;
  /** Opacity of a faint fill. */
  fillOpacity: number;
};

function seeded(seed: number): () => number {
  let s = seed;
  return () => {
    s = (Math.imul(s ^ (s >>> 15), 1 | s) + 0x6d2b79f5) | 0;
    return ((s ^ (s >>> 7)) >>> 0) / 4294967296;
  };
}

/** Every cell of the grid, the same on every call. */
export function honeycombCells(): HoneycombCell[] {
  const random = seeded(7);
  const step = Math.sqrt(3) * CELL_RADIUS;
  const cells: HoneycombCell[] = [];
  for (
    let row = 0, y = -CELL_RADIUS;
    y < FRAME_HEIGHT + CELL_RADIUS;
    row += 1, y += 1.5 * CELL_RADIUS
  ) {
    for (
      let x = (row % 2) * (step / 2) - step;
      x < FRAME_WIDTH + step;
      x += step
    ) {
      const toneRoll = random();
      const kindRoll = random();
      const ripple =
        ((Math.sin(x / 170 + 0.7) +
          Math.sin(y / 130 - 1.4) +
          Math.sin((x + y) / 230 + 2.1)) /
          3) *
        0.25;
      cells.push({
        x,
        y,
        tone: toneRoll,
        threshold: 0.05 + random() * 0.45,
        ripple,
        kind:
          kindRoll < 0.03
            ? "hot"
            : kindRoll < 0.2
              ? "fill"
              : kindRoll < 0.28
                ? "inner"
                : "outline",
        fillOpacity: 0.06 + 0.16 * random(),
      });
    }
  }
  return cells;
}

function smoothstep(from: number, to: number, value: number): number {
  const t = Math.min(1, Math.max(0, (value - from) / (to - from)));
  return t * t * (3 - 2 * t);
}

/**
 * How deep a cell sits in the nearest island (`depth`, 0 to 1) and how lit
 * it is (`light`, 0 to 1). A cell lights gradually as an island's edge
 * reaches it, so islands grow and fade rather than slide.
 */
export function cellLight(
  cell: HoneycombCell,
  islands: readonly (readonly [number, number, number])[],
): { depth: number; light: number } {
  let reach = 0;
  for (const [x, y, radius] of islands) {
    reach = Math.max(reach, 1 - Math.hypot(cell.x - x, cell.y - y) / radius);
  }
  const depth = Math.min(1, Math.max(0, (reach + cell.ripple) * 1.4));
  return {
    depth,
    light: smoothstep(cell.threshold, cell.threshold + 0.3, depth),
  };
}

export function hexagonPoints(x: number, y: number, radius: number): Point[] {
  return [0, 1, 2, 3, 4, 5].map((k) => {
    const angle = ((-90 + 60 * k) * Math.PI) / 180;
    return [
      x + radius * Math.cos(angle),
      y + radius * Math.sin(angle),
    ] as const;
  });
}

/**
 * A circuit route from one island's edge to another's: level runs at both
 * ends and a diagonal along the honeycomb's 60 degree grain between them.
 */
export function traceRoute(
  from: readonly [number, number, number],
  to: readonly [number, number, number],
): Point[] {
  const angle = Math.atan2(to[1] - from[1], to[0] - from[0]);
  const start: Point = [
    from[0] + Math.cos(angle) * from[2] * 0.7,
    from[1] + Math.sin(angle) * from[2] * 0.7,
  ];
  const end: Point = [
    to[0] - Math.cos(angle) * to[2] * 0.7,
    to[1] - Math.sin(angle) * to[2] * 0.7,
  ];
  const diagonal = Math.abs(end[1] - start[1]) / Math.tan(Math.PI / 3);
  const level = Math.abs(end[0] - start[0]) - diagonal;
  if (level <= 0) return [start, end];
  const direction = Math.sign(end[0] - start[0]) || 1;
  return [
    start,
    [start[0] + direction * level * 0.5, start[1]],
    [end[0] - direction * level * 0.5, end[1]],
    end,
  ];
}

export function routeLength(route: readonly Point[]): number {
  let length = 0;
  for (let i = 1; i < route.length; i += 1) {
    length += Math.hypot(
      route[i][0] - route[i - 1][0],
      route[i][1] - route[i - 1][1],
    );
  }
  return length;
}

/** The route up to `distance` along it, ending at the exact point reached. */
export function routeUpTo(route: readonly Point[], distance: number): Point[] {
  const out: Point[] = [route[0]];
  let left = distance;
  for (let i = 1; i < route.length; i += 1) {
    const [ax, ay] = route[i - 1];
    const [bx, by] = route[i];
    const segment = Math.hypot(bx - ax, by - ay);
    if (left >= segment) {
      out.push(route[i]);
      left -= segment;
      continue;
    }
    const t = segment === 0 ? 0 : left / segment;
    out.push([ax + (bx - ax) * t, ay + (by - ay) * t]);
    break;
  }
  return out;
}

/** Seconds a dot takes to cross, and its trace takes to fade after. */
export const DOT_TRAVEL_SECONDS = 4.2;
export const TRACE_FADE_SECONDS = 3.5;

/** Ease in and out, so a dot gathers speed and settles. */
export function easeInOut(t: number): number {
  return t < 0.5 ? 2 * t * t : 1 - Math.pow(-2 * t + 2, 2) / 2;
}
