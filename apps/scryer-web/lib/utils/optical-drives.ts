import type {
  OpticalDiscFormat,
  OpticalDiscKind,
  OpticalDrive,
  OpticalDriveState,
  OpticalImport,
} from "../graphql/optical.ts";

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

/** What each kind of disc is called; null for one nobody could tell. */
export const OPTICAL_DISC_KIND_KEYS: Record<OpticalDiscKind, string | null> = {
  DVD_VIDEO: "optical.discFormat.DVD",
  BLURAY_VIDEO: "optical.discFormat.BLU_RAY",
  UHD_BLURAY_VIDEO: "optical.discFormat.UHD",
  AUDIO_CD: "optical.discKind.audioCd",
  OTHER: null,
  UNKNOWN: null,
};

/** Whether a disc may hold video: one nobody could tell the kind of may. */
const KIND_MAY_HOLD_VIDEO: Record<OpticalDiscKind, boolean> = {
  DVD_VIDEO: true,
  BLURAY_VIDEO: true,
  UHD_BLURAY_VIDEO: true,
  AUDIO_CD: false,
  OTHER: false,
  UNKNOWN: true,
};

type OpticalDriveContent = Pick<
  OpticalDrive,
  "state" | "discKind" | "finishedImportId"
>;

/**
 * Why the disc in a drive is not offered for import, as a translation key:
 * it holds no video, or it was imported already. Null when it is offered, or
 * the drive has no disc ready.
 */
export function opticalDiscNoteKey(drive: OpticalDriveContent): string | null {
  if (drive.state !== "READY") return null;
  if (drive.discKind !== null && !KIND_MAY_HOLD_VIDEO[drive.discKind]) {
    return "optical.drive.notVideo";
  }
  return drive.finishedImportId === null ? null : "optical.drive.imported";
}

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

/**
 * Only a drive holding a disc that is not being read, may hold video and was
 * not imported yet can be inspected.
 */
export function opticalDriveCanInspect(drive: OpticalDriveContent): boolean {
  return drive.state === "READY" && opticalDiscNoteKey(drive) === null;
}

/**
 * Whether an open import holds its drive: its disc is being inspected or
 * read, or its read is queued. Any other open import leaves the drive free
 * for another disc.
 */
export function opticalImportHoldsDrive(
  row: Pick<OpticalImport, "state" | "readPhase">,
): boolean {
  return (
    row.state === "OPEN" &&
    (row.readPhase === "NAVIGATING" ||
      row.readPhase === "QUEUED" ||
      row.readPhase === "READING")
  );
}

/** What of a drive tells which disc is in it. */
type OpticalDriveDisc = Pick<OpticalDrive, "id" | "label"> &
  OpticalDriveContent;

/** What of an import tells which disc it is of. */
type OpticalImportDisc = Pick<
  OpticalImport,
  "driveId" | "state" | "readPhase" | "discLabel"
>;

/**
 * Whether an open import is of the disc its drive holds now: it holds the
 * drive, or its disc has the same name. A disc without a name counts as the
 * import's; one with another name went in after the import's disc left.
 *
 * The server counts the discs that wait by the same rule, in
 * `OpticalOpenImportDisc::is_of_disc`. The drives and the imports are loaded
 * apart and change at different times, so it is asked here again of what is
 * shown. Both are tested over `optical_import_of_disc_cases.json`: change them
 * together.
 */
export function opticalImportIsOfDisc(
  drive: Pick<OpticalDrive, "label">,
  row: Pick<OpticalImport, "state" | "readPhase" | "discLabel">,
): boolean {
  return (
    opticalImportHoldsDrive(row) ||
    row.discLabel === null ||
    drive.label === null ||
    row.discLabel === drive.label
  );
}

/**
 * The open import of the disc in each drive, by drive id: the one that holds
 * the drive, else the first listed. An import of a disc no longer in its
 * drive is left out. One pass over the imports.
 */
export function opticalOpenImportsByDrive<T extends OpticalImportDisc>(
  imports: readonly T[],
  drives: readonly OpticalDriveDisc[],
): Map<string, T> {
  const driveById = new Map(drives.map((drive) => [drive.id, drive]));
  const byDrive = new Map<string, T>();
  for (const row of imports) {
    if (row.state !== "OPEN") continue;
    const drive = driveById.get(row.driveId);
    if (drive && !opticalImportIsOfDisc(drive, row)) continue;
    if (!byDrive.has(row.driveId) || opticalImportHoldsDrive(row)) {
      byDrive.set(row.driveId, row);
    }
  }
  return byDrive;
}

/** What a drive offers where a disc is chosen for one library title. */
export type OpticalDriveChoice<T> = {
  /** Its disc can be inspected. */
  inspect: boolean;
  /** An open import on it to show: this title's own before any other. */
  view: T | null;
};

/**
 * What each drive offers for the library title `titleId`, by drive id, and
 * every other open import of the title: one whose drive is not listed now, or
 * offers another import. A drive whose disc has an open import offers that
 * import alone.
 */
export function opticalDriveChoices<
  T extends OpticalImportDisc & Pick<OpticalImport, "id" | "titleId">,
>(
  drives: readonly OpticalDriveDisc[],
  imports: readonly T[],
  titleId: string,
): { byDrive: Map<string, OpticalDriveChoice<T>>; elsewhere: T[] } {
  const shown = opticalOpenImportsByDrive(imports, drives);
  const own = imports.filter(
    (row) => row.state === "OPEN" && row.titleId === titleId,
  );
  const ownByDrive = opticalOpenImportsByDrive(own, drives);
  const viewed = new Set<string>();
  const byDrive = new Map<string, OpticalDriveChoice<T>>();
  for (const drive of drives) {
    const open = shown.get(drive.id) ?? null;
    const held = open !== null && opticalImportHoldsDrive(open);
    const view = held ? open : (ownByDrive.get(drive.id) ?? open);
    if (view) viewed.add(view.id);
    byDrive.set(drive.id, {
      inspect: view === null && opticalDriveCanInspect(drive),
      view,
    });
  }
  return {
    byDrive,
    elsewhere: own.filter((row) => !viewed.has(row.id)),
  };
}

/**
 * Whether a drive's tray can be opened: its disc is neither inspected nor
 * read. The server has the last word.
 */
export function opticalDriveCanEject(
  drive: Pick<OpticalDrive, "state">,
  openImport: Pick<OpticalImport, "state" | "readPhase"> | null,
): boolean {
  return (
    (drive.state === "READY" || drive.state === "EMPTY") &&
    (openImport === null || !opticalImportHoldsDrive(openImport))
  );
}

/**
 * The drives shown on their own: those whose disc no open import is of. An
 * import's row stands for its disc, so its drive is not shown beside it; a
 * drive without a disc is.
 */
export function opticalDrivesWithoutImport<
  T extends Pick<OpticalDrive, "id" | "state">,
>(drives: readonly T[], openByDrive: ReadonlyMap<string, unknown>): T[] {
  return drives.filter(
    (drive) => drive.state === "EMPTY" || !openByDrive.has(drive.id),
  );
}

/**
 * The drives with a disc to act on: one that is ready, to import or to eject,
 * or whose disc has an open import.
 */
export function opticalDrivesWithDisc<
  T extends Pick<OpticalDrive, "id" | "state">,
>(drives: readonly T[], openByDrive: ReadonlyMap<string, unknown>): T[] {
  return drives.filter(
    (drive) =>
      drive.state === "READY" ||
      (drive.state !== "EMPTY" && openByDrive.has(drive.id)),
  );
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
