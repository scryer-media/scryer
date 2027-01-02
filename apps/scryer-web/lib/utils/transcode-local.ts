import type {
  TranscodeLocal,
  TranscodeLocalTool,
  TranscodeLocalWorker,
} from "../graphql/transcoding.ts";

/** A switch change that waits for a yes. */
export type TranscodeLocalConfirm = "TURN_ON" | "TURN_OFF" | "STOP_UPDATES";

/** What the button beside the installed tools does. */
export type TranscodeLocalAction = "INSTALL" | "UPDATE" | "CHECK";

/** The confirmation each confirmed switch change shows. */
export const TRANSCODE_LOCAL_CONFIRM_KEYS = {
  TURN_ON: {
    title: "transcoding.local.enableTitle",
    description: "transcoding.local.enableDescription",
    confirm: "transcoding.local.enableConfirm",
  },
  TURN_OFF: {
    title: "transcoding.local.disableTitle",
    description: "transcoding.local.disableDescription",
    confirm: "transcoding.local.disableConfirm",
  },
  STOP_UPDATES: {
    title: "transcoding.local.autoUpdateOffTitle",
    description: "transcoding.local.autoUpdateOffDescription",
    confirm: "transcoding.local.autoUpdateOffConfirm",
  },
} as const satisfies Readonly<
  Record<
    TranscodeLocalConfirm,
    { title: string; description: string; confirm: string }
  >
>;

/** The question a change of the main switch asks: both ways ask one. */
export function transcodeLocalSwitchConfirm(
  enabled: boolean,
): TranscodeLocalConfirm {
  return enabled ? "TURN_ON" : "TURN_OFF";
}

/** The question a change of automatic updates asks; turning them on asks none. */
export function transcodeLocalAutoUpdateConfirm(
  enabled: boolean,
): TranscodeLocalConfirm | null {
  return enabled ? null : "STOP_UPDATES";
}

/**
 * Whether the main switch can be changed: not while the tools are being
 * removed, and never on where they are not built for the platform. One
 * already on there can still be turned off.
 */
export function transcodeLocalSwitchDisabled(
  state: Pick<TranscodeLocal, "enabled" | "available" | "removing">,
): boolean {
  return state.removing || (!state.available && !state.enabled);
}

/**
 * Which tool has no build for the platform, as a message key; null where both
 * have one.
 */
export function transcodeLocalUnavailableKey(state: {
  available: boolean;
  worker: Pick<TranscodeLocalTool, "target">;
}):
  | "transcoding.managedWorker.unavailable"
  | "transcoding.managedFfmpeg.unavailable"
  | null {
  if (state.available) return null;
  return state.worker.target === null
    ? "transcoding.managedWorker.unavailable"
    : "transcoding.managedFfmpeg.unavailable";
}

type ToolsState = Pick<TranscodeLocal, "enabled" | "available" | "removing"> &
  Record<
    "worker" | "ffmpeg",
    Pick<
      TranscodeLocalTool,
      | "installedVersion"
      | "binaryMissing"
      | "heldReason"
      | "updateVersion"
      | "progress"
      | "lastFailure"
    >
  >;

/** Whether an install, an update or the removal is running. */
export function transcodeLocalRunning(
  state: Pick<ToolsState, "removing" | "worker" | "ffmpeg">,
): boolean {
  return (
    state.removing ||
    state.worker.progress !== null ||
    state.ffmpeg.progress !== null
  );
}

/**
 * Whether the state changes on its own soon, so the page follows it: work is
 * running, or a first install is due and none has failed.
 */
export function transcodeLocalFollowed(state: ToolsState): boolean {
  if (transcodeLocalRunning(state)) return true;
  return (
    state.enabled &&
    state.available &&
    [state.worker, state.ffmpeg].some(
      (tool) => !tool.installedVersion && !tool.lastFailure,
    )
  );
}

/**
 * What to show of Scryer's own worker. Its record outlives the installed
 * worker, so while none is installed nothing of the last one is shown and
 * there is none to restart.
 */
export function transcodeLocalWorkerShown(
  status: Pick<
    TranscodeLocalWorker,
    "worker" | "lastExitReason" | "restartingAt"
  >,
  installed: boolean,
): Pick<TranscodeLocalWorker, "worker" | "lastExitReason" | "restartingAt"> {
  return installed
    ? status
    : { worker: null, lastExitReason: null, restartingAt: null };
}

/**
 * The one action offered for both tools. A tool that is missing, or older than
 * this Scryer needs, is installed before anything is updated.
 */
export function transcodeLocalAction(
  state: ToolsState,
): TranscodeLocalAction | null {
  if (!state.enabled || state.removing) return null;
  const { worker, ffmpeg } = state;
  const needed = [worker, ffmpeg].some(
    (tool) => !tool.installedVersion || tool.binaryMissing || tool.heldReason,
  );
  if (needed) {
    return state.available ? "INSTALL" : null;
  }
  return worker.updateVersion || ffmpeg.updateVersion ? "UPDATE" : "CHECK";
}

/**
 * What is known about a newer release of an installed tool. The server keeps
 * the last answer in memory, so after a restart nothing is known until a
 * lookup has succeeded again.
 */
export function transcodeLocalUpdateKey(
  tool: Pick<TranscodeLocalTool, "updateVersion" | "lastCheckedAt">,
):
  | "transcoding.managedFfmpeg.updateAvailable"
  | "transcoding.managedFfmpeg.upToDate"
  | "transcoding.managedFfmpeg.notChecked" {
  if (tool.updateVersion) return "transcoding.managedFfmpeg.updateAvailable";
  return tool.lastCheckedAt
    ? "transcoding.managedFfmpeg.upToDate"
    : "transcoding.managedFfmpeg.notChecked";
}
