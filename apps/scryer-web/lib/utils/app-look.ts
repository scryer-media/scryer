import { isTvShell } from "./tv-setup.ts";

/**
 * The colours the page is drawn in, for the Android app's own screens.
 *
 * The app asks for them so that the screens it draws itself look like the
 * page they open. It gets resolved, opaque colours only: it knows no palette
 * and no style by name.
 */

type LookColour =
  "ground" | "surface" | "ink" | "muted" | "accent" | "onAccent";

/** The order the app reads them in. Its `Look` holds the other end of this. */
const LOOK_ORDER = [
  "ground",
  "surface",
  "ink",
  "muted",
  "accent",
  "onAccent",
] as const satisfies readonly LookColour[];

/** On a TV the stage has the say: under Glass its solid colours are these. */
const TV_COLOURS: Record<LookColour, string> = {
  ground: "var(--tvs-veil)",
  surface: "var(--tvs-pane)",
  ink: "var(--tvs-hi)",
  muted: "var(--tvs-mute)",
  accent: "var(--tvs-acc)",
  onAccent: "var(--tvs-on-acc)",
};

const PAGE_COLOURS: Record<LookColour, string> = {
  ground: "var(--palette-page)",
  surface: "var(--palette-surface)",
  ink: "var(--palette-ink)",
  muted: "var(--scry-muted)",
  accent: "var(--scry-accent)",
  onAccent: "var(--palette-on-accent, #ffffff)",
};

type Rgba = readonly [red: number, green: number, blue: number, alpha: number];

const NUMBER = String.raw`(\d*\.?\d+(?:e[+-]?\d+)?)`;
const COMMA_RGB = new RegExp(
  `^rgba?\\(${NUMBER}, ${NUMBER}, ${NUMBER}(?:, ${NUMBER})?\\)$`,
);
const SPACED_RGB = new RegExp(
  `^rgba?\\(${NUMBER} ${NUMBER} ${NUMBER}(?: / ${NUMBER})?\\)$`,
);
const COLOR_SRGB = new RegExp(
  `^color\\(srgb ${NUMBER} ${NUMBER} ${NUMBER}(?: / ${NUMBER})?\\)$`,
);

/** A computed colour's channels, 0 to 255, and its alpha, 0 to 1. */
export function parseComputedColour(text: string): Rgba | null {
  const mixed = COLOR_SRGB.exec(text);
  const match = mixed ?? COMMA_RGB.exec(text) ?? SPACED_RGB.exec(text);
  if (!match) return null;
  const scale = mixed ? 255 : 1;
  const channel = (index: number) =>
    Math.min(255, Number(match[index]) * scale);
  const alpha = match[4] === undefined ? 1 : Math.min(1, Number(match[4]));
  return [channel(1), channel(2), channel(3), alpha];
}

function hex(channels: readonly number[]): string {
  return `#${channels
    .map((channel) => Math.round(channel).toString(16).padStart(2, "0"))
    .join("")}`;
}

/**
 * The look as the app reads it: six `#rrggbb` colours, one space apart. A
 * see-through colour is given as it shows on the ground. Null when a colour
 * could not be read.
 */
export function lookText(
  computed: (colour: LookColour) => string,
): string | null {
  const ground = parseComputedColour(computed("ground"));
  if (!ground || ground[3] < 1) return null;
  const colours: string[] = [];
  for (const name of LOOK_ORDER) {
    const colour = parseComputedColour(computed(name));
    if (!colour) return null;
    const [red, green, blue, alpha] = colour;
    colours.push(
      hex(
        [red, green, blue].map(
          (channel, index) => channel * alpha + ground[index] * (1 - alpha),
        ),
      ),
    );
  }
  return colours.join(" ");
}

/** The look on screen now; null before the user's palette is applied. */
function readLook(): string | null {
  const root = document.documentElement;
  if (!root.dataset.palette) return null;
  const tv = isTvShell(navigator.userAgent);
  const host = tv ? document.querySelector(".tvs-stage") : document.body;
  if (!host) return null;
  const colours = tv ? TV_COLOURS : PAGE_COLOURS;
  // Only an element's own colour comes back resolved; a custom property
  // keeps its color-mix() as written.
  const probe = document.createElement("span");
  probe.hidden = true;
  probe.style.setProperty("transition", "none", "important");
  host.append(probe);
  try {
    return lookText((name) => {
      probe.style.setProperty("color", colours[name], "important");
      return getComputedStyle(probe).color;
    });
  } finally {
    probe.remove();
  }
}

declare global {
  interface Window {
    /** Asked by the Android app for the colours of its own screens. */
    scryerLook?: () => string | null;
  }
}

export function installAppLook(): void {
  window.scryerLook = readLook;
}
