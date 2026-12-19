import { useEffect, useRef } from "react";
import { useUiSettings } from "@/lib/context/ui-settings-context";
import { normalizeStyle } from "@/lib/palettes";

// Marked only once the switch is saved, so a style the user picks afterwards,
// even Standard, is never overridden for the rest of the browser session.
const GLASS_DEFAULT_APPLIED_KEY = "scryer.setup.glassDefaultApplied";

/** Setup starts on Glass for an account that is still on the default style. */
export function useGlassSetupDefault() {
  const { appearanceSettings, uiSettingsLoaded, changeAppearance } =
    useUiSettings();
  const style = normalizeStyle(appearanceSettings.style);
  const inFlight = useRef(false);
  useEffect(() => {
    if (!uiSettingsLoaded || inFlight.current) return;
    if (sessionStorage.getItem(GLASS_DEFAULT_APPLIED_KEY)) return;
    if (style !== "STANDARD") {
      sessionStorage.setItem(GLASS_DEFAULT_APPLIED_KEY, "1");
      return;
    }
    inFlight.current = true;
    void changeAppearance({ style: "GLASS" }).then((result) => {
      inFlight.current = false;
      if (result === "saved") {
        sessionStorage.setItem(GLASS_DEFAULT_APPLIED_KEY, "1");
      }
    });
  }, [uiSettingsLoaded, style, changeAppearance]);
}
