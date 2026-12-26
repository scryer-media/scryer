/**
 * The looks a TV offers during setup: a short, curated set of the app's
 * palettes that have a dark form, each with the style that suits it. The TV
 * has no light look, so every one is saved as dark.
 */
import { PALETTES } from "../palettes.ts";
import type { UiPalette, UiStyle } from "../types/settings.ts";

export type TvLook = {
  palette: UiPalette;
  style: UiStyle;
};

export const TV_LOOKS: readonly TvLook[] = [
  { palette: "CLASSIC", style: "STANDARD" },
  { palette: "OCEAN", style: "STANDARD" },
  { palette: "FOREST", style: "STANDARD" },
  { palette: "PLUM", style: "STANDARD" },
  { palette: "GRAPHITE", style: "STANDARD" },
  { palette: "NEON", style: "GLASS" },
  { palette: "SYNTHWAVE", style: "GLASS" },
  { palette: "REACTOR", style: "GLASS" },
  { palette: "ACID", style: "GLASS" },
  { palette: "PSYCHOSIS", style: "GLASS" },
];

/** The colours a look's tile is painted in: ground, then up to three inks. */
export type TvLookSwatch = {
  labelKey: string;
  ground: string;
  marks: readonly string[];
};

/**
 * What a look's tile shows. A honeycomb palette is drawn in its night ground
 * and neon colours, since its listed colours are its light form.
 */
export function tvLookSwatch(look: TvLook): TvLookSwatch | null {
  const palette = PALETTES.find((entry) => entry.id === look.palette);
  if (!palette) return null;
  if ("honeycomb" in palette) {
    const [ground, ...neon] = palette.honeycomb;
    return { labelKey: palette.labelKey, ground, marks: neon.slice(0, 3) };
  }
  return {
    labelKey: palette.labelKey,
    ground: palette.background,
    marks: [palette.accent, palette.surface, palette.ink],
  };
}

/** Whether these saved settings are this look. */
export function isTvLook(
  look: TvLook,
  saved: { palette: UiPalette; style: UiStyle },
): boolean {
  return look.palette === saved.palette && look.style === saved.style;
}
