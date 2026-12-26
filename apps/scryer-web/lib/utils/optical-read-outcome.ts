import type { Translate } from "@/components/root/types";
import type {
  OpticalImport,
  OpticalReadCause,
  OpticalReaderKind,
} from "../graphql/optical.ts";
import { formatByteCount } from "./byte-size.ts";
import { opticalReasonMessage } from "./optical-error-message.ts";
import { OPTICAL_READ_CAUSE_KEYS } from "./optical-read-cause.ts";

/** One reader a read tried and what to say of how it ended. */
export type OpticalReaderOutcome = {
  reader: OpticalReaderKind;
  text: string;
  cause: OpticalReadCause | null;
};

/** What to say of a read that did not end well, below its reason. */
export type OpticalReadOutcome = {
  /** What ended the read, when the readers below do not say it. */
  cause: OpticalReadCause | null;
  /** How much of the disc was read; null when no reader told. */
  read: string | null;
  /** Each reader, when more than one was tried: one alone ended for the
   * read's own reason. */
  readers: OpticalReaderOutcome[];
  /** The worker's own words, only when this client cannot name an end. */
  said: string | null;
};

type OutcomeRow = Pick<
  OpticalImport,
  | "attentionCode"
  | "readersTried"
  | "readCause"
  | "readDetail"
  | "readerReadBytes"
  | "readerTotalBytes"
  | "earlierReadKept"
>;

function causeUnknown(cause: OpticalReadCause | null): boolean {
  // A newer server's cause is not in the table at all.
  return (
    cause !== null && (OPTICAL_READ_CAUSE_KEYS[cause.kind] ?? null) === null
  );
}

/**
 * Whether the codes leave something of the read's end unsaid: it has none,
 * or one this client does not know.
 */
function endUnknown(row: OutcomeRow, t: Translate): boolean {
  const unknown = (code: string) => opticalReasonMessage(code, t) === null;
  const named =
    row.attentionCode !== null ||
    row.readCause !== null ||
    row.readersTried.some((tried) => tried.endCode !== null);
  return (
    !named ||
    (row.attentionCode !== null && unknown(row.attentionCode)) ||
    causeUnknown(row.readCause) ||
    row.readersTried.some(
      (tried) =>
        (tried.endCode !== null && unknown(tried.endCode)) ||
        causeUnknown(tried.cause),
    )
  );
}

/** How much of the disc was read, as the reader's last report has it. */
function readSoFar(row: OutcomeRow, t: Translate): string | null {
  // An earlier read stands, so these are not the failed one's bytes.
  if (row.earlierReadKept) return null;
  if (row.readerReadBytes === null || row.readerTotalBytes === null) {
    return null;
  }
  const read = Number(row.readerReadBytes);
  const total = Number(row.readerTotalBytes);
  if (!(read >= 0) || !(total > 0)) return null;
  return t("optical.fact.read", {
    // A reader counts what it reads twice.
    read: formatByteCount(Math.min(read, total)),
    total: formatByteCount(total),
  });
}

/** Whether an import's last read did not end well, so its end is worth telling. */
export function opticalReadEndedBadly(
  row: Pick<OpticalImport, "readPhase" | "readDetail">,
): boolean {
  return (
    row.readPhase === "FAILED" ||
    row.readPhase === "PAUSED" ||
    row.readDetail !== null
  );
}

/** What to say of how a read ended, from its codes, causes and sizes. */
export function opticalReadOutcome(
  row: OutcomeRow,
  t: Translate,
): OpticalReadOutcome {
  const [first] = row.readersTried;
  const alone = row.readersTried.length === 1;
  return {
    cause: row.readCause ?? (alone ? first.cause : null),
    read: readSoFar(row, t),
    readers: alone
      ? []
      : row.readersTried.map((tried) => ({
          reader: tried.reader,
          text:
            tried.endCode === null
              ? t("optical.read.triedFinished")
              : tried.endCode === row.attentionCode
                ? t("optical.read.triedSame")
                : (opticalReasonMessage(tried.endCode, t) ??
                  t("optical.status.attentionUnknown")),
          cause: tried.cause,
        })),
    said: row.readDetail && endUnknown(row, t) ? row.readDetail : null,
  };
}
