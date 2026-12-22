import type { OpticalSettings } from "../graphql/optical.ts";

/** The settings as they are saved. */
export function opticalSettingsInput(
  settings: OpticalSettings,
): OpticalSettings {
  return {
    enabled: settings.enabled,
    autoFallback: settings.autoFallback,
    ejectAfterRead: settings.ejectAfterRead,
    copyMode: settings.copyMode,
  };
}

/** Whether the edited settings would save as something other than `saved`. */
export function opticalSettingsDirty(
  saved: OpticalSettings,
  edited: OpticalSettings,
): boolean {
  return (
    saved.enabled !== edited.enabled ||
    saved.autoFallback !== edited.autoFallback ||
    saved.ejectAfterRead !== edited.ejectAfterRead ||
    saved.copyMode !== edited.copyMode
  );
}
