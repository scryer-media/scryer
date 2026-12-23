import type { OpticalDrive, OpticalImport } from "../graphql/optical.ts";
import {
  opticalDriveCanInspect,
  opticalImportHoldsDrive,
} from "./optical-drives.ts";
import { opticalImportAwaitsStart } from "./optical-import-status.ts";

/** What the dashboard reads of an open import. */
export type DashboardDiscImport = Pick<
  OpticalImport,
  | "id"
  | "driveId"
  | "discLabel"
  | "state"
  | "readPhase"
  | "selectionPhase"
  | "attentionCode"
  | "totalBytes"
  | "receivedBytes"
  | "readerReadBytes"
  | "readerTotalBytes"
  | "readerPhase"
  | "discPlace"
  | "titleId"
  | "titleName"
  | "progress"
> & {
  readAttempts: Pick<
    NonNullable<OpticalImport["readAttempts"]>,
    "attempt" | "mostAttempts"
  > | null;
};

export type DashboardDiscDrive = Pick<
  OpticalDrive,
  "id" | "workerName" | "state" | "label"
>;

/** What an import that waits for the operator asks for. */
export type DiscAsk = "START" | "INSERT_DISC" | "RETRY" | "REVIEW";

export const DISC_ASK_KEYS: Record<DiscAsk, string> = {
  START: "dashboard.discReadingStart",
  INSERT_DISC: "dashboard.discReadingInsert",
  RETRY: "label.retry",
  REVIEW: "optical.action.review",
};

/** What the import asks of the operator; null while it goes on by itself. */
export function discAsk(row: DashboardDiscImport): DiscAsk | null {
  if (row.progress.state !== "NEEDS_YOU") return null;
  if (opticalImportAwaitsStart(row)) return "START";
  switch (row.readPhase) {
    case "HELD_FOR_DISC":
      return "INSERT_DISC";
    case "NAVIGATION_FAILED":
    case "FAILED":
    case "PAUSED":
      return "RETRY";
    case "NONE":
    case "NAVIGATING":
    case "QUEUED":
    case "READING":
    case "WAITING_FOR_WORKER":
    case "READY":
      return "REVIEW";
  }
}

/** The imports that wait for the operator first, each group as it was listed. */
export function discImportsByNeed(
  imports: readonly DashboardDiscImport[],
): DashboardDiscImport[] {
  const waits = (row: DashboardDiscImport) =>
    row.progress.state === "NEEDS_YOU";
  return [...imports.filter(waits), ...imports.filter((row) => !waits(row))];
}

/**
 * The drives whose disc nobody inspected yet. An open import on the drive has
 * the disc in it when it holds the drive or names the same disc; one that
 * names another disc was read before this one went in.
 */
export function drivesWaitingForInspection(
  drives: readonly DashboardDiscDrive[],
  imports: readonly DashboardDiscImport[],
): DashboardDiscDrive[] {
  const byDrive = new Map<string, DashboardDiscImport[]>();
  for (const row of imports) {
    const rows = byDrive.get(row.driveId);
    if (rows) rows.push(row);
    else byDrive.set(row.driveId, [row]);
  }
  return drives.filter(
    (drive) =>
      opticalDriveCanInspect(drive) &&
      !(byDrive.get(drive.id) ?? []).some(
        (row) =>
          opticalImportHoldsDrive(row) ||
          row.discLabel === null ||
          drive.label === null ||
          row.discLabel === drive.label,
      ),
  );
}
