import type { TranscodeManagedFfmpeg } from "../graphql/transcoding.ts";

/** How the switch that turns Scryer's own ffmpeg on or off is drawn. */
export type LocalFfmpegSwitch = {
  /**
   * Whether the switch is drawn. A small host cannot turn it on, so it
   * shows there only to turn off a setting saved before.
   */
  shown: boolean;
  checked: boolean;
  /** The help line's message key. */
  helpKey:
    | "transcoding.managedFfmpeg.enabledHelp"
    | "transcoding.managedFfmpeg.enabledHelpNotInstalled"
    | "transcoding.refusal.managedFfmpegHostTooSmall";
};

/**
 * The switch for the managed ffmpeg's state. It may be turned on before an
 * install, as the server allows: it takes jobs once one is installed.
 */
export function localFfmpegSwitch(
  state: Pick<
    TranscodeManagedFfmpeg,
    "enabled" | "available" | "installedVersion"
  >,
): LocalFfmpegSwitch {
  return {
    shown: state.available || state.enabled,
    checked: state.enabled,
    helpKey: !state.available
      ? "transcoding.refusal.managedFfmpegHostTooSmall"
      : state.installedVersion
        ? "transcoding.managedFfmpeg.enabledHelp"
        : "transcoding.managedFfmpeg.enabledHelpNotInstalled",
  };
}

/** The variables of `setTranscodeLocalFfmpegEnabled` for a switch change. */
export function localFfmpegSwitchVariables(checked: boolean): {
  enabled: boolean;
} {
  return { enabled: checked };
}
