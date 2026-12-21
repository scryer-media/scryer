import * as React from "react";
import { createPortal } from "react-dom";
import {
  CELL_RADIUS,
  DOT_TRAVEL_SECONDS,
  FRAME_HEIGHT,
  FRAME_WIDTH,
  ISLAND_LINKS,
  TRACE_FADE_SECONDS,
  cellLight,
  easeInOut,
  hexagonPoints,
  honeycombCells,
  honeycombScheme,
  islandAt,
  islandsAt,
  neonAt,
  routeLength,
  routeUpTo,
  traceRoute,
  type HoneycombCell,
  type HoneycombScheme,
  type Point,
} from "@/lib/honeycomb-wallpaper";

/** Frame gaps: islands drift slowly, a running dot needs smoother steps. */
const IDLE_FRAME_MS = 1000 / 12;
const DOT_FRAME_MS = 1000 / 30;
/** Pause between dots, before a random extra of up to DOT_GAP_SPREAD_MS. */
const DOT_GAP_MS = 3500;
const DOT_GAP_SPREAD_MS = 8000;
/** Drift stands still at this moment when motion is reduced. */
const STILL_SECONDS = 0;
/** Frames further apart than this are a pause, not elapsed drift. */
const DRIFT_GAP_MS = 1000;
const DRIFT_STORAGE_KEY = "scryer.honeycombDrift";

/**
 * The wallpaper's own clock: it runs only while frames are drawn, so the
 * islands pick up where they were after the page was hidden, unfocused,
 * remounted or reloaded, instead of jumping to wherever wall-clock time
 * would have carried them.
 */
const drift = {
  seconds: readStoredDrift(),
  lastFrameAt: 0,
};

function readStoredDrift(): number {
  try {
    const stored = Number(window.sessionStorage.getItem(DRIFT_STORAGE_KEY));
    if (Number.isFinite(stored) && stored > 0) return stored;
  } catch {
    // Storage can be unavailable; the drift then starts fresh.
  }
  return Date.now() / 1000;
}

function advanceDrift(now: number): number {
  if (drift.lastFrameAt && now - drift.lastFrameAt <= DRIFT_GAP_MS) {
    drift.seconds += (now - drift.lastFrameAt) / 1000;
  }
  drift.lastFrameAt = now;
  return drift.seconds;
}

function pauseDrift() {
  drift.lastFrameAt = 0;
  try {
    window.sessionStorage.setItem(DRIFT_STORAGE_KEY, String(drift.seconds));
  } catch {
    // Storage can be unavailable; the drift then restarts on reload.
  }
}

function readAppearance(): string {
  const root = document.documentElement;
  return [
    root.dataset.style ?? "",
    root.dataset.palette ?? "",
    root.classList.contains("dark") ? "dark" : "light",
  ].join("|");
}

function subscribeAppearance(onChange: () => void): () => void {
  const observer = new MutationObserver(onChange);
  observer.observe(document.documentElement, {
    attributes: true,
    attributeFilter: ["class", "data-style", "data-palette"],
  });
  return () => observer.disconnect();
}

function subscribeReducedMotion(onChange: () => void): () => void {
  const query = window.matchMedia("(prefers-reduced-motion: reduce)");
  query.addEventListener("change", onChange);
  return () => query.removeEventListener("change", onChange);
}

function readReducedMotion(): boolean {
  return window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

type CellPaths = {
  cell: HoneycombCell;
  outline: Path2D;
  inner: Path2D | null;
};

function hexPath(points: readonly Point[]): Path2D {
  const path = new Path2D();
  points.forEach(([x, y], index) =>
    index === 0 ? path.moveTo(x, y) : path.lineTo(x, y),
  );
  path.closePath();
  return path;
}

type Trace = {
  route: Point[];
  length: number;
  colour: string;
  startedAt: number;
};

function drawFrame(
  context: CanvasRenderingContext2D,
  canvas: HTMLCanvasElement,
  scheme: HoneycombScheme,
  dark: boolean,
  cells: readonly CellPaths[],
  seconds: number,
  trace: Trace | null,
  now: number,
) {
  const ratio = canvas.width / Math.max(1, canvas.clientWidth);
  const width = canvas.clientWidth;
  const height = canvas.clientHeight;
  const scale = Math.max(width / FRAME_WIDTH, height / FRAME_HEIGHT);
  context.setTransform(1, 0, 0, 1, 0, 0);
  context.clearRect(0, 0, canvas.width, canvas.height);
  context.setTransform(
    ratio * scale,
    0,
    0,
    ratio * scale,
    (ratio * (width - FRAME_WIDTH * scale)) / 2,
    (ratio * (height - FRAME_HEIGHT * scale)) / 2,
  );
  context.lineJoin = "round";

  const islands = islandsAt(seconds);
  for (const { cell, outline, inner } of cells) {
    const { depth, light } = cellLight(cell, islands);
    if (light < 0.01) continue;
    const colour = neonAt(scheme, cell.tone);
    const strength = light * (0.25 + 0.6 * depth);
    context.strokeStyle = colour;
    context.fillStyle = colour;
    // A wide faint stroke under the line stands in for a neon glow, far
    // cheaper than a blur over the whole frame.
    if (dark) {
      context.globalAlpha = strength * 0.16;
      context.lineWidth = 8;
      context.stroke(outline);
    }
    context.globalAlpha = strength;
    context.lineWidth = 2.2;
    context.stroke(outline);
    if (cell.kind === "fill") {
      context.globalAlpha = light * cell.fillOpacity;
      context.fill(outline);
    } else if (cell.kind === "hot") {
      context.globalAlpha = light * (dark ? 0.9 : 0.75);
      context.fill(outline);
    } else if (cell.kind === "inner" && inner) {
      context.globalAlpha = light * 0.7;
      context.lineWidth = 2;
      context.stroke(inner);
    }
  }

  if (trace) drawTrace(context, trace, dark, now);
  context.globalAlpha = 1;
}

function drawTrace(
  context: CanvasRenderingContext2D,
  trace: Trace,
  dark: boolean,
  now: number,
) {
  const elapsed = (now - trace.startedAt) / 1000;
  const travel = Math.min(1, elapsed / DOT_TRAVEL_SECONDS);
  const distance = easeInOut(travel) * trace.length;
  const fade =
    elapsed <= DOT_TRAVEL_SECONDS
      ? Math.min(1, elapsed / 0.4)
      : 1 -
        easeInOut(
          Math.min(1, (elapsed - DOT_TRAVEL_SECONDS) / TRACE_FADE_SECONDS),
        );
  const drawn = routeUpTo(trace.route, distance);
  const [startX, startY] = trace.route[0];
  const [dotX, dotY] = drawn[drawn.length - 1];

  context.strokeStyle = trace.colour;
  context.fillStyle = trace.colour;
  context.lineCap = "round";
  if (dark) {
    context.globalAlpha = fade * 0.14;
    context.lineWidth = 8;
    strokeRoute(context, drawn);
  }
  context.globalAlpha = fade * (dark ? 0.55 : 0.6);
  context.lineWidth = 2;
  strokeRoute(context, drawn);
  context.globalAlpha = fade;
  dotAt(context, startX, startY, 5);
  if (travel >= 1) {
    const [endX, endY] = trace.route[trace.route.length - 1];
    dotAt(context, endX, endY, 5);
    return;
  }
  const dotFade = Math.min(1, travel * 6, (1 - travel) * 5);
  if (dark) {
    context.globalAlpha = dotFade * 0.2;
    dotAt(context, dotX, dotY, 12);
    context.fillStyle = "#ffffff";
  }
  context.globalAlpha = dotFade;
  dotAt(context, dotX, dotY, dark ? 4 : 5);
}

function strokeRoute(
  context: CanvasRenderingContext2D,
  route: readonly Point[],
) {
  context.beginPath();
  route.forEach(([x, y], index) =>
    index === 0 ? context.moveTo(x, y) : context.lineTo(x, y),
  );
  context.stroke();
}

function dotAt(
  context: CanvasRenderingContext2D,
  x: number,
  y: number,
  r: number,
) {
  context.beginPath();
  context.arc(x, y, r, 0, Math.PI * 2);
  context.fill();
}

function HoneycombCanvas({
  scheme,
  dark,
  still,
}: {
  scheme: HoneycombScheme;
  dark: boolean;
  still: boolean;
}) {
  const canvasRef = React.useRef<HTMLCanvasElement>(null);
  const cells = React.useMemo<CellPaths[]>(
    () =>
      honeycombCells().map((cell) => ({
        cell,
        outline: hexPath(hexagonPoints(cell.x, cell.y, CELL_RADIUS - 4)),
        inner:
          cell.kind === "inner"
            ? hexPath(hexagonPoints(cell.x, cell.y, (CELL_RADIUS - 4) * 0.55))
            : null,
      })),
    [],
  );

  React.useEffect(() => {
    const canvas = canvasRef.current;
    const context = canvas?.getContext("2d");
    if (!canvas || !context) return;

    let trace: Trace | null = null;
    let nextDotAt = performance.now() + DOT_GAP_MS;
    let lastFrame = 0;
    let frame = 0;
    let timer = 0;
    const render = (now: number) =>
      drawFrame(
        context,
        canvas,
        scheme,
        dark,
        cells,
        still ? STILL_SECONDS : drift.seconds,
        trace,
        now,
      );

    const resize = () => {
      const ratio = Math.min(window.devicePixelRatio || 1, 2);
      canvas.width = Math.round(canvas.clientWidth * ratio);
      canvas.height = Math.round(canvas.clientHeight * ratio);
      render(performance.now());
    };

    // Each frame is booked by a timer at the rate the picture needs and then
    // drawn on the next display frame. Asking for every display frame instead
    // would wake the page 60 to 120 times a second to draw 12.
    const schedule = () => {
      const gap = trace ? DOT_FRAME_MS : IDLE_FRAME_MS;
      timer = window.setTimeout(
        () => {
          frame = requestAnimationFrame(tick);
        },
        Math.max(0, lastFrame + gap - performance.now()),
      );
    };

    const tick = (now: number) => {
      // A long gap means the dot's moment has passed, so it is dropped
      // rather than shown jumping ahead.
      if (lastFrame && now - lastFrame > 1000) {
        trace = null;
        nextDotAt = now + DOT_GAP_MS;
      }
      lastFrame = now;
      advanceDrift(now);
      if (
        trace &&
        now - trace.startedAt > (DOT_TRAVEL_SECONDS + TRACE_FADE_SECONDS) * 1000
      ) {
        trace = null;
        nextDotAt = now + DOT_GAP_MS + Math.random() * DOT_GAP_SPREAD_MS;
      }
      if (!trace && now >= nextDotAt)
        trace = startTrace(scheme, now, drift.seconds);
      render(now);
      schedule();
    };

    const stop = () => {
      window.clearTimeout(timer);
      cancelAnimationFrame(frame);
      pauseDrift();
    };
    // The loop runs only while the page is in front: it stops in a hidden
    // tab, where timers keep running, and in a window without focus.
    const active = () => !document.hidden && document.hasFocus();
    const onActivity = () => {
      stop();
      if (active()) frame = requestAnimationFrame(tick);
    };

    resize();
    window.addEventListener("resize", resize);
    window.addEventListener("pagehide", pauseDrift);
    if (!still) {
      document.addEventListener("visibilitychange", onActivity);
      window.addEventListener("focus", onActivity);
      window.addEventListener("blur", onActivity);
      if (active()) frame = requestAnimationFrame(tick);
    }
    return () => {
      window.removeEventListener("resize", resize);
      window.removeEventListener("pagehide", pauseDrift);
      document.removeEventListener("visibilitychange", onActivity);
      window.removeEventListener("focus", onActivity);
      window.removeEventListener("blur", onActivity);
      stop();
    };
  }, [cells, dark, scheme, still]);

  return (
    <canvas
      ref={canvasRef}
      aria-hidden="true"
      data-slot="glass-honeycomb-wallpaper"
      className="pointer-events-none fixed inset-0 -z-10 h-full w-full"
    />
  );
}

function startTrace(
  scheme: HoneycombScheme,
  now: number,
  seconds: number,
): Trace {
  const [a, b] = ISLAND_LINKS[Math.floor(Math.random() * ISLAND_LINKS.length)];
  const [from, to] = Math.random() < 0.5 ? [a, b] : [b, a];
  const route = traceRoute(islandAt(from, seconds), islandAt(to, seconds));
  return {
    route,
    length: routeLength(route),
    colour: scheme.weights
      ? neonAt(scheme, Math.random())
      : scheme.neon[Math.floor(Math.random() * scheme.neon.length)],
    startedAt: now,
  };
}

/**
 * Draws the honeycomb behind the app while the Glass style and one of the
 * neon palettes are active. It reads the appearance from the document, so
 * previews and the sign-in screens show it as well.
 */
export function GlassHoneycombWallpaper() {
  const appearance = React.useSyncExternalStore(
    subscribeAppearance,
    readAppearance,
    () => "",
  );
  const still = React.useSyncExternalStore(
    subscribeReducedMotion,
    readReducedMotion,
    () => true,
  );
  const [style, palette, mode] = appearance.split("|");
  const dark = mode === "dark";
  const scheme = style === "GLASS" ? honeycombScheme(palette, dark) : null;
  if (!scheme) return null;
  return createPortal(
    <HoneycombCanvas scheme={scheme} dark={dark} still={still} />,
    document.body,
  );
}
