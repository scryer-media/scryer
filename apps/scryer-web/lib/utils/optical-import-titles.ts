import type { Translate } from "@/components/root/types";
import type {
  OpticalImport,
  OpticalImportTitle,
  OpticalImportTitleProgress,
  OpticalImportTitleState,
} from "../graphql/optical.ts";
import {
  OPTICAL_REFUSAL_KEYS,
  type OpticalRefusalReason,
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

/** The order the counts of an import's titles are told in. */
const COUNTED_STATES: readonly OpticalImportTitleState[] = [
  "PENDING",
  "RUNNING",
  "PLACED",
  "HELD",
  "FAILED",
  "CANCELLED",
];

/**
 * How many of an import's titles are in each state, on one line; null while
 * no title is chosen.
 */
export function opticalTitleCountsLine(
  counts: OpticalImport["titleCounts"],
  t: Translate,
): string | null {
  const told = COUNTED_STATES.flatMap((state) => {
    const count = counts.find((each) => each.state === state)?.count ?? 0;
    return count > 0 ? [`${t(OPTICAL_TITLE_STATE_KEYS[state])}: ${count}`] : [];
  });
  return told.length > 0 ? told.join(" · ") : null;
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
