import { normalizePalette, normalizeStyle } from "./palettes.ts";
import { fromUiThemeValue, toUiThemeValue } from "./theme.ts";
import type { UiSettings } from "./types/settings.ts";

/**
 * The appearance of the last profile loaded in this browser. A reload paints
 * in it instead of the defaults while the profile is still loading; the
 * profile stays authoritative and replaces it once it arrives.
 */
export type AppearanceHint = Pick<
  UiSettings,
  "theme" | "palette" | "style" | "highlightColor"
>;

export const APPEARANCE_HINT_KEY = "scryer.ui.appearance.profile";

export function parseAppearanceHint(raw: string | null): AppearanceHint | null {
  if (!raw) return null;
  let value: unknown;
  try {
    value = JSON.parse(raw);
  } catch {
    return null;
  }
  if (typeof value !== "object" || value === null) return null;
  const hint = value as Partial<Record<keyof AppearanceHint, unknown>>;
  return {
    theme: toUiThemeValue(
      fromUiThemeValue(typeof hint.theme === "string" ? hint.theme : undefined),
    ),
    palette: normalizePalette(hint.palette),
    style: normalizeStyle(hint.style),
    highlightColor:
      typeof hint.highlightColor === "string" ? hint.highlightColor : null,
  };
}

export function appearanceHintFromSettings(
  settings: UiSettings,
): AppearanceHint {
  return {
    theme: settings.theme,
    palette: settings.palette,
    style: settings.style,
    highlightColor: settings.highlightColor,
  };
}

export function readAppearanceHint(): AppearanceHint | null {
  try {
    return parseAppearanceHint(
      window.localStorage.getItem(APPEARANCE_HINT_KEY),
    );
  } catch {
    return null;
  }
}

export function writeAppearanceHint(hint: AppearanceHint) {
  try {
    window.localStorage.setItem(APPEARANCE_HINT_KEY, JSON.stringify(hint));
  } catch {
    // The hint only speeds up the first paint; the profile remains authoritative.
  }
}
