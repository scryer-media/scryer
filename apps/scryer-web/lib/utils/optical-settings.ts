import type { OpticalSettings } from "../graphql/optical.ts";

/** The settings as they are saved. */
export function opticalSettingsInput(
  settings: OpticalSettings,
): OpticalSettings {
  return {
    enabled: settings.enabled,
    autoFallback: settings.autoFallback,
    ejectAfterRead: settings.ejectAfterRead,
  };
}
