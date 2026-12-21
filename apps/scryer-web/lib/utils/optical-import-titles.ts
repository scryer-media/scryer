import type {
  OpticalImport,
  OpticalImportTitle,
  OpticalImportTitleProgress,
  OpticalImportTitleState,
} from "../graphql/optical.ts";
import {
  OPTICAL_REFUSAL_KEYS,
  isOpticalRefusalReason,
} from "./optical-error-message.ts";

/**
 * How long to wait between reads of the copying titles' progress. The
 * progress is kept in memory, and a title's start and end ring
 * `opticalImportChanged`, so only the bars between them are read on this
 * slow interval, and only while a title copies and the tab is shown.
 */
export const OPTICAL_TITLE_PROGRESS_DELAY_MS = [10_000];

/** The i18n key of each title state's chip. */
export const OPTICAL_TITLE_STATE_KEYS: Record<OpticalImportTitleState, string> =
  {
    PENDING: "optical.title.pending",
    RUNNING: "optical.title.running",
    PLACED: "optical.title.placed",
    HELD: "optical.title.held",
    FAILED: "optical.title.failed",
    CANCELLED: "optical.title.cancelled",
  };

/** Whether a title copies now, so its progress is read. */
export function opticalTitlesCopying(
  titles: readonly Pick<OpticalImportTitle, "state">[],
): boolean {
  return titles.some((title) => title.state === "RUNNING");
}

/**
 * How far each copying title has come, as a percentage by disc title; a
 * title whose copy reports no total yet is left out and shows as copying.
 */
export function opticalTitlePercents(
  progress: readonly OpticalImportTitleProgress[],
): Map<string, number> {
  const percents = new Map<string, number>();
  for (const { discTitleId, progress: each } of progress) {
    const done = Number(each.done);
    const total = Number(each.total);
    if (each.done === null || each.total === null) continue;
    if (!Number.isFinite(done) || !Number.isFinite(total) || total <= 0) {
      continue;
    }
    percents.set(discTitleId, Math.min(100, Math.max(0, (done / total) * 100)));
  }
  return percents;
}

/** Whether a title ended without its file and can be tried again. */
export function opticalTitleRetryable(state: OpticalImportTitleState): boolean {
  return state === "HELD" || state === "FAILED" || state === "CANCELLED";
}

/** How many chosen titles are in the library, and of how many. */
export function opticalTitlesPlaced(
  titles: readonly Pick<OpticalImportTitle, "state">[],
): { placed: number; total: number } {
  return {
    placed: titles.filter((title) => title.state === "PLACED").length,
    total: titles.length,
  };
}

/**
 * Whether the chosen titles can be confirmed: the import is open, its read
 * was started for a library title, a title is chosen and no title of an
 * earlier confirmation runs or was placed.
 */
export function opticalCanConfirm(
  row: Pick<OpticalImport, "state" | "titleId">,
  chosen: number,
  titles: readonly Pick<OpticalImportTitle, "state">[],
): boolean {
  return (
    row.state === "OPEN" &&
    row.titleId !== null &&
    chosen > 0 &&
    !titles.some(
      (title) => title.state === "RUNNING" || title.state === "PLACED",
    )
  );
}

/**
 * The i18n key for why a title is held or failed: an optical reason, else
 * an import hold's reason as `importHoldKey` knows it; null for a code the
 * web does not know.
 */
export function opticalTitleReasonKey(
  code: string,
  importHoldKey: (code: string) => string | null,
): string | null {
  if (isOpticalRefusalReason(code)) {
    return OPTICAL_REFUSAL_KEYS[code];
  }
  return importHoldKey(code);
}
