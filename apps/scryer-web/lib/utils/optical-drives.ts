import type {
  OpticalDiscFormat,
  OpticalDrive,
  OpticalDriveState,
  OpticalImport,
} from "../graphql/optical.ts";
import { opticalImportCanCancel } from "./optical-import-status.ts";

export const OPTICAL_DRIVE_STATE_KEYS: Record<OpticalDriveState, string> = {
  EMPTY: "optical.driveState.EMPTY",
  LOADING: "optical.driveState.LOADING",
  READY: "optical.driveState.READY",
  READING: "optical.driveState.READING",
  PERMISSION_DENIED: "optical.driveState.PERMISSION_DENIED",
  UNAVAILABLE: "optical.driveState.UNAVAILABLE",
  FAULTED: "optical.driveState.FAULTED",
  UNKNOWN: "optical.driveState.UNKNOWN",
};

export const OPTICAL_DISC_FORMAT_KEYS: Record<OpticalDiscFormat, string> = {
  BLU_RAY: "optical.discFormat.BLU_RAY",
  UHD: "optical.discFormat.UHD",
  DVD: "optical.discFormat.DVD",
  UNKNOWN: "optical.discFormat.UNKNOWN",
};

/** The tone a drive's state is shown in. */
export function opticalDriveTone(
  state: OpticalDriveState,
): "ok" | "warn" | "bad" | "muted" | null {
  switch (state) {
    case "READY":
      return "ok";
    case "READING":
    case "LOADING":
      return null;
    case "PERMISSION_DENIED":
    case "FAULTED":
      return "bad";
    case "UNAVAILABLE":
      return "warn";
    default:
      return "muted";
  }
}

/** Only a drive holding a disc that is not being read can be inspected. */
export function opticalDriveCanInspect(drive: Pick<OpticalDrive, "state">) {
  return drive.state === "READY";
}

/** The open import of each drive, by drive id. One pass over the imports. */
export function opticalOpenImportsByDrive<
  T extends Pick<OpticalImport, "driveId" | "state">,
>(imports: readonly T[]): Map<string, T> {
  const byDrive = new Map<string, T>();
  for (const row of imports) {
    if (row.state === "OPEN" && !byDrive.has(row.driveId)) {
      byDrive.set(row.driveId, row);
    }
  }
  return byDrive;
}

/**
 * The actions a drive offers. A disc ready in a drive with no open import is
 * imported; a drive with one opens it, and cancels it for a viewer who may. The tray opens while the
 * disc is neither inspected nor read; the server has the last word.
 */
export function opticalDriveActions(
  drive: Pick<OpticalDrive, "state">,
  openImport: Pick<
    OpticalImport,
    "readPhase" | "state" | "viewerCanCancel"
  > | null,
): { import: boolean; view: boolean; cancel: boolean; eject: boolean } {
  const busy =
    drive.state === "READING" ||
    drive.state === "LOADING" ||
    openImport?.readPhase === "NAVIGATING" ||
    openImport?.readPhase === "READING";
  return {
    import: openImport === null && opticalDriveCanInspect(drive),
    view: openImport !== null,
    cancel: openImport !== null && opticalImportCanCancel(openImport),
    eject: !busy && (drive.state === "READY" || drive.state === "EMPTY"),
  };
}

export type OpticalWorkerDrives = {
  workerId: string;
  workerName: string;
  drives: OpticalDrive[];
};

/**
 * Drives grouped by their worker, workers by name and drives in the order the
 * worker reported them. One pass over the list.
 */
export function groupOpticalDrivesByWorker(
  drives: readonly OpticalDrive[],
): OpticalWorkerDrives[] {
  const byWorker = new Map<string, OpticalWorkerDrives>();
  for (const drive of drives) {
    let group = byWorker.get(drive.workerId);
    if (!group) {
      group = {
        workerId: drive.workerId,
        workerName: drive.workerName,
        drives: [],
      };
      byWorker.set(drive.workerId, group);
    }
    group.drives.push(drive);
  }
  return [...byWorker.values()].sort(
    (a, b) =>
      a.workerName.localeCompare(b.workerName) ||
      a.workerId.localeCompare(b.workerId),
  );
}
