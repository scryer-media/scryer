import type { UiPalette, UiSettings, UiStyle } from "./types/settings.ts";
import { fromUiThemeValue, type ThemePreference } from "./theme.ts";

export const PALETTES = [
  {
    id: "CLASSIC",
    labelKey: "palette.scryerDefault",
    mode: null,
    background: "#070d1c",
    surface: "#0a1120",
    accent: "#5b64ff",
    ink: "#dbe5ff",
  },
  {
    id: "SLATE",
    labelKey: "palette.slate",
    mode: "light",
    background: "#edf0f4",
    surface: "#ffffff",
    accent: "#315f9c",
    ink: "#202b3a",
  },
  {
    id: "OCEAN",
    labelKey: "palette.ocean",
    mode: "dark",
    background: "#061b26",
    surface: "#0b2937",
    accent: "#087e98",
    ink: "#e1f5fa",
  },
  {
    id: "FOREST",
    labelKey: "palette.forest",
    mode: "dark",
    background: "#101e19",
    surface: "#1a2c23",
    accent: "#25835a",
    ink: "#e7f3e9",
  },
  {
    id: "PLUM",
    labelKey: "palette.plum",
    mode: "dark",
    background: "#211426",
    surface: "#302039",
    accent: "#9254bb",
    ink: "#f7eafa",
  },
  {
    id: "EMBER",
    labelKey: "palette.ember",
    mode: "light",
    background: "#f7efe4",
    surface: "#fffaf3",
    accent: "#b64b1e",
    ink: "#38271e",
  },
  {
    id: "GRAPHITE",
    labelKey: "palette.graphite",
    mode: "dark",
    background: "#1a1b1e",
    surface: "#1f2024",
    accent: "#3fb39c",
    ink: "#ecebe6",
  },
  {
    id: "PAPYRUS",
    labelKey: "palette.papyrus",
    mode: "light",
    background: "#d8d0c4",
    surface: "#ece6dc",
    accent: "#80634b",
    ink: "#37312b",
  },
  {
    id: "TERMINAL",
    labelKey: "palette.terminal",
    mode: "dark",
    background: "#000000",
    surface: "#0a0a0a",
    accent: "#00ff00",
    ink: "#ffffff",
  },
  {
    id: "CATPPUCCIN_FRAPPE",
    labelKey: "palette.catppuccinFrappe",
    mode: "dark",
    background: "#303446",
    surface: "#292c3c",
    accent: "#ca9ee6",
    ink: "#c6d0f5",
  },
  {
    id: "ARCTIC",
    labelKey: "palette.arctic",
    mode: null,
    background: "#d3dee9",
    surface: "#f4f7fa",
    accent: "#0071e3",
    ink: "#1d1d1f",
    wave: ["#e4ebf2", "#d3dee9", "#c3d1df", "#b3c3d4", "#a2b4c7"],
  },
  {
    id: "HIGH_CONTRAST",
    labelKey: "palette.highContrast",
    mode: null,
    background: "#000000",
    surface: "#000000",
    accent: "#ffd400",
    ink: "#ffffff",
  },
  {
    id: "DUNE",
    labelKey: "palette.dune",
    mode: null,
    background: "#f3ede4",
    surface: "#fbf8f3",
    accent: "#b05a17",
    ink: "#2a2118",
    wave: ["#f3ede4", "#e8dccb", "#dccab2", "#cfb798", "#c1a37f"],
    glassOnly: true,
  },
  {
    id: "SEQUOIA",
    labelKey: "palette.sequoia",
    mode: null,
    background: "#e8eee8",
    surface: "#f7faf7",
    accent: "#248a3d",
    ink: "#18231b",
    wave: ["#e8eee8", "#d5e2d6", "#c1d4c3", "#adc5b0", "#98b59c"],
    glassOnly: true,
  },
  {
    id: "DUSK",
    labelKey: "palette.dusk",
    mode: null,
    background: "#eeeaf3",
    surface: "#f9f7fb",
    accent: "#8944ab",
    ink: "#221d2b",
    wave: ["#eeeaf3", "#e0d8ea", "#d2c6df", "#c3b3d3", "#b3a0c6"],
    glassOnly: true,
  },
  {
    id: "LAGOON",
    labelKey: "palette.lagoon",
    mode: null,
    background: "#e5f0ef",
    surface: "#f6fafa",
    accent: "#00808a",
    ink: "#142424",
    wave: ["#e5f0ef", "#d0e4e1", "#bad7d3", "#a4cac5", "#8dbcb6"],
    glassOnly: true,
  },
  {
    id: "PSYCHOSIS",
    labelKey: "palette.psychosis",
    mode: "dark",
    background: "#07110a",
    surface: "#0e3c46",
    accent: "#f9e900",
    ink: "#eefcf3",
    honeycomb: ["#030a03", "#f9e900", "#64ff33", "#2ee6c0", "#14c8f5"],
    glassOnly: true,
  },
  {
    id: "NEON",
    labelKey: "palette.neon",
    mode: null,
    background: "#eef3f8",
    surface: "#fbfdff",
    accent: "#0089a6",
    ink: "#152030",
    honeycomb: ["#05070d", "#22e5ff", "#ff2fb4"],
    glassOnly: true,
  },
  {
    id: "REACTOR",
    labelKey: "palette.reactor",
    mode: null,
    background: "#f8f2ea",
    surface: "#fefbf6",
    accent: "#b86e00",
    ink: "#2b1f12",
    honeycomb: ["#0a0604", "#ffb020", "#ff3b30"],
    glassOnly: true,
  },
  {
    id: "ACID",
    labelKey: "palette.acid",
    mode: null,
    background: "#eef6f0",
    surface: "#fbfefc",
    accent: "#2f8a0a",
    ink: "#14241a",
    honeycomb: ["#030a07", "#7dff3a", "#18e0c0"],
    glassOnly: true,
  },
  {
    id: "SYNTHWAVE",
    labelKey: "palette.synthwave",
    mode: null,
    background: "#f2eefa",
    surface: "#fcfbff",
    accent: "#6a3ed0",
    ink: "#1f1736",
    honeycomb: ["#08051a", "#b07bff", "#ff4fd8"],
    glassOnly: true,
  },
] as const;

/** Layered wave colours, page first, drawn behind the Glass style. */
export function paletteWave(
  palette: (typeof PALETTES)[number],
): readonly string[] | null {
  return "wave" in palette ? palette.wave : null;
}

/** The ground and neon colours of a honeycomb palette, ground first. */
export function paletteHoneycomb(
  palette: (typeof PALETTES)[number],
): readonly string[] | null {
  return "honeycomb" in palette ? palette.honeycomb : null;
}

/** Palettes made for Glass, offered only while Glass is chosen. */
export function isGlassOnlyPalette(
  palette: (typeof PALETTES)[number],
): boolean {
  return "glassOnly" in palette && palette.glassOnly;
}

export const STYLES = [
  { id: "STANDARD", labelKey: "palette.styleStandard" },
  { id: "SQUARE", labelKey: "palette.styleSquare" },
  { id: "GLASS", labelKey: "palette.styleGlass" },
] as const satisfies readonly { id: UiStyle; labelKey: string }[];

export function normalizeStyle(value: unknown): UiStyle {
  return STYLES.find((style) => style.id === value)?.id ?? "STANDARD";
}

export function normalizePalette(value: unknown): UiPalette {
  // Both saved identifiers refer to the single default appearance.
  if (value === "SCRYER_DEFAULT") return "CLASSIC";
  return PALETTES.find((palette) => palette.id === value)?.id ?? "CLASSIC";
}

export function getPalette(value: unknown) {
  return PALETTES.find((palette) => palette.id === normalizePalette(value))!;
}

export function effectiveTheme(
  settings: Pick<UiSettings, "palette" | "theme">,
): ThemePreference {
  return getPalette(settings.palette).mode ?? fromUiThemeValue(settings.theme);
}
