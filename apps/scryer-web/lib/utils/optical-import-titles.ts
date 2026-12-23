import type { Translate } from "@/components/root/types";
import type {
  OpticalImport,
  OpticalImportTitle,
  OpticalImportTitleState,
  OpticalTitleStage,
} from "../graphql/optical.ts";
import {
  OPTICAL_REFUSAL_KEYS,
  type OpticalRefusalReason,
  isOpticalRefusalReason,
} from "./optical-error-message.ts";

/** The i18n key of each title stage's chip. */
export const OPTICAL_TITLE_STAGE_KEYS: Record<OpticalTitleStage, string> = {
  WAITING_FOR_DISC: "optical.status.heldForDisc",
  QUEUED: "optical.status.queued",
  PAUSED: "jobs.status.paused",
  COPYING: "optical.title.running",
  ENCODING: "transcoding.job.phase.encoding",
  JOINING: "transcoding.job.phase.assembling",
  PLACING: "transcoding.job.phase.placing",
  PLACED: "optical.title.placed",
  HELD: "optical.title.held",
  FAILED: "optical.title.failed",
  CANCELLED: "optical.title.cancelled",
};

/** Whether something is done with a title at this stage now. */
const STAGE_WORKING: Record<OpticalTitleStage, boolean> = {
  WAITING_FOR_DISC: false,
  QUEUED: false,
  PAUSED: false,
  COPYING: true,
  ENCODING: true,
  JOINING: true,
  PLACING: true,
  PLACED: false,
  HELD: false,
  FAILED: false,
  CANCELLED: false,
};

/**
 * What a title's bar shows: nothing while nothing is done with it, else how
 * far its stage has come as a whole percentage, null while its copy reports
 * no total.
 */
export function opticalTitleBar(
  progress: OpticalImportTitle["progress"],
): { percent: number | null } | null {
  if (!STAGE_WORKING[progress.stage]) return null;
  const { done = null, total = null } = progress.copy ?? {};
  if (done === null || total === null) return { percent: null };
  const fraction = Number(done) / Number(total);
  if (!Number.isFinite(fraction) || Number(total) <= 0) {
    return { percent: null };
  }
  return { percent: Math.round(Math.min(1, Math.max(0, fraction)) * 100) };
}

/** Whether a title ended without its file and can be tried again. */
export function opticalTitleRetryable(state: OpticalImportTitleState): boolean {
  return state === "HELD" || state === "FAILED" || state === "CANCELLED";
}

/** Why a held title's read can still be accepted. */
export type OpticalReadDoubt = "DAMAGED" | "DISAGREEING" | "UNVOUCHED";

/** What to say of a title held for files of its read, which it names. */
export const OPTICAL_READ_DOUBT_KEYS: Record<OpticalReadDoubt, string> = {
  DAMAGED: "optical.import.unreadableHeld",
  DISAGREEING: "optical.import.readsDisagreeHeld",
  UNVOUCHED: "optical.import.unvouchedHeld",
};

/**
 * The reasons a title is held with for files of its read: damage the reader
 * reported, files two attempts got different bytes of, or files it reported
 * nothing wrong with and cannot vouch for.
 */
const READ_DOUBTS: Partial<Record<OpticalRefusalReason, OpticalReadDoubt>> = {
  OPTICAL_DISC_UNREADABLE: "DAMAGED",
  OPTICAL_READS_DISAGREE: "DISAGREEING",
  OPTICAL_READ_UNVOUCHED: "UNVOUCHED",
};

/** What a held title's read is doubted for; null when it is not. */
export function opticalTitleReadDoubt(
  title: Pick<OpticalImportTitle, "state" | "reasonCode">,
): OpticalReadDoubt | null {
  if (
    title.state !== "HELD" ||
    title.reasonCode === null ||
    !isOpticalRefusalReason(title.reasonCode)
  ) {
    return null;
  }
  return READ_DOUBTS[title.reasonCode] ?? null;
}

/**
 * The stream files a held title plays that its read did not surely read
 * whole, as its `files` fact names them; null when the title is not held
 * for them, so its read cannot be accepted.
 */
export function opticalTitleUnreadableFiles(
  title: Pick<OpticalImportTitle, "state" | "reasonCode" | "reasonFacts">,
): string[] | null {
  if (opticalTitleReadDoubt(title) === null) return null;
  const files = title.reasonFacts?.files;
  if (!Array.isArray(files)) return null;
  const named = files.filter(
    (file): file is string => typeof file === "string",
  );
  return named.length > 0 ? named : null;
}

/**
 * How many of an import's titles stand at each stage, on one line, in the
 * order a title goes through them; null while no title is chosen.
 */
export function opticalTitleStagesLine(
  counts: OpticalImport["progress"]["stageCounts"],
  t: Translate,
): string | null {
  if (counts.length === 0) return null;
  return counts
    .map(
      ({ stage, count }) => `${t(OPTICAL_TITLE_STAGE_KEYS[stage])}: ${count}`,
    )
    .join(" · ");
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
