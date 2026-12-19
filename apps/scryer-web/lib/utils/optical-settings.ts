import type { OpticalSettings } from "../graphql/optical.ts";

function blankToNull(value: string | null): string | null {
  const trimmed = value?.trim() ?? "";
  return trimmed === "" ? null : trimmed;
}

/**
 * The settings as they are saved: drive paths trimmed with blank lines
 * dropped, and blank reader paths sent as none.
 */
export function opticalSettingsInput(
  settings: OpticalSettings,
): OpticalSettings {
  return {
    enabled: settings.enabled,
    autoFallback: settings.autoFallback,
    ejectAfterRead: settings.ejectAfterRead,
    localWorkerEnabled: settings.localWorkerEnabled,
    localWorkerDrives: settings.localWorkerDrives
      .map((drive) => drive.trim())
      .filter((drive) => drive !== ""),
    freemkvKeydbPath: blankToNull(settings.freemkvKeydbPath),
    makemkvPath: blankToNull(settings.makemkvPath),
    makemkvRegistered: settings.makemkvRegistered,
  };
}

/** Whether the edited settings would save as something other than `saved`. */
export function opticalSettingsDirty(
  saved: OpticalSettings,
  edited: OpticalSettings,
): boolean {
  const a = opticalSettingsInput(saved);
  const b = opticalSettingsInput(edited);
  return (
    a.enabled !== b.enabled ||
    a.autoFallback !== b.autoFallback ||
    a.ejectAfterRead !== b.ejectAfterRead ||
    a.localWorkerEnabled !== b.localWorkerEnabled ||
    a.freemkvKeydbPath !== b.freemkvKeydbPath ||
    a.makemkvPath !== b.makemkvPath ||
    a.makemkvRegistered !== b.makemkvRegistered ||
    a.localWorkerDrives.length !== b.localWorkerDrives.length ||
    a.localWorkerDrives.some(
      (drive, index) => drive !== b.localWorkerDrives[index],
    )
  );
}
