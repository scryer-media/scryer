import type {
  OpticalImport,
  OpticalImportTitle,
  OpticalReaderKind,
} from "../graphql/optical.ts";
import { isOpticalTitleReason } from "./optical-copy-mode.ts";
import type { OpticalRefusalReason } from "./optical-error-message.ts";
import { opticalTitleUnreadableFiles } from "./optical-import-titles.ts";

/** Why a title is held once its worker lost the copy it is made from. */
const COPY_LOST: ReadonlySet<string> = new Set<OpticalRefusalReason>([
  "OPTICAL_WORKER_COPY_GONE",
  "OPTICAL_WORKER_COPY_DAMAGED",
]);

/**
 * Whether a title is held for want of the disc: its own read did not deliver
 * it, or its worker no longer has a whole copy to make it from.
 */
export function opticalTitleNotDelivered(
  title: Pick<OpticalImportTitle, "state" | "reasonCode">,
): boolean {
  return (
    title.state === "HELD" &&
    title.reasonCode !== null &&
    (isOpticalTitleReason(title.reasonCode) || COPY_LOST.has(title.reasonCode))
  );
}

/** MakeMKV has no working registration on the worker that read. */
const READER_UNREGISTERED: OpticalRefusalReason =
  "OPTICAL_READER_REGISTRATION_REQUIRED";

/** A choice in the reader picker: null reads in the default order. */
export type OpticalReaderOption = {
  reader: OpticalReaderKind | null;
  /** Why the reader cannot be chosen; null when it can. */
  unavailable: OpticalRefusalReason | null;
};

type ReadRow = Pick<OpticalImport, "state" | "readPhase"> & {
  readersTried: readonly Pick<
    OpticalImport["readersTried"][number],
    "reader" | "endCode"
  >[];
};

/**
 * Whether the reader of the next read can be named: one could be started,
 * and it copies the whole disc. Only MakeMKV reads chosen titles.
 */
export function opticalReaderChoosable(
  row: Pick<
    OpticalImport,
    "state" | "readPhase" | "discRelease" | "copyMode" | "titleId"
  >,
  titles: readonly OpticalReadTitle[] = [],
): boolean {
  return (
    row.state === "OPEN" &&
    (row.titleId === null || row.copyMode === "WHOLE_DISC") &&
    (row.readPhase === "NONE" ||
      readStopped(row) ||
      waitsForTheDisc(row, titles))
  );
}

/** Whether the read ended without its files, tried again or not. */
function readStopped(row: Pick<OpticalImport, "readPhase">): boolean {
  return row.readPhase === "FAILED" || row.readPhase === "PAUSED";
}

type OpticalReadTitle = Pick<
  OpticalImportTitle,
  "state" | "reasonCode" | "reasonFacts"
>;

/**
 * Whether a finished read can be started again: a title is held for files
 * it could not read whole or was not delivered by it, and no title is being
 * copied from it.
 */
function waitsForTheDisc(
  row: Pick<OpticalImport, "readPhase" | "discRelease">,
  titles: readonly OpticalReadTitle[],
): boolean {
  return (
    row.readPhase === "READY" &&
    row.discRelease === "NEEDED" &&
    titles.some(
      (title) =>
        opticalTitleUnreadableFiles(title) !== null ||
        opticalTitleNotDelivered(title),
    ) &&
    !titles.some((title) => title.state === "RUNNING")
  );
}

/**
 * Whether to say that the last read failed: the import has no read's files,
 * or went back to an earlier read's while a title still waits for them.
 */
export function opticalReadFailed(
  row: Pick<
    OpticalImport,
    "state" | "readPhase" | "titleId" | "discRelease" | "earlierReadKept"
  >,
  titles: readonly OpticalReadTitle[] = [],
): boolean {
  return (
    row.state === "OPEN" &&
    (readStopped(row) ||
      (row.readPhase === "READY" &&
        row.earlierReadKept &&
        opticalCanReadAgain(row, titles)))
  );
}

/**
 * Whether the disc can be read again for the title it was read for: its
 * read failed, or left a title waiting for files it could not read whole or
 * for its own read.
 */
export function opticalCanReadAgain(
  row: Pick<OpticalImport, "state" | "readPhase" | "titleId" | "discRelease">,
  titles: readonly OpticalReadTitle[] = [],
): boolean {
  return (
    row.state === "OPEN" &&
    row.titleId !== null &&
    (readStopped(row) || waitsForTheDisc(row, titles))
  );
}

/**
 * The reader picker: Automatic, FreeMKV and MakeMKV, and for a DVD
 * libdvdcss, which reads nothing else. Once a read found MakeMKV
 * unregistered it stays unavailable here; the server refuses it the same
 * way, and libdvdcss on a worker without it.
 */
export function opticalReaderOptions(
  row: ReadRow & Pick<OpticalImport, "discType" | "readerChoice">,
): OpticalReaderOption[] {
  const makemkvUnregistered = row.readersTried.some(
    (tried) =>
      tried.reader === "MAKE_MKV" && tried.endCode === READER_UNREGISTERED,
  );
  return [
    { reader: null, unavailable: null },
    // A saved choice stays in the list.
    ...(row.discType === "DVD" || row.readerChoice === "DVD_CSS"
      ? [{ reader: "DVD_CSS" as const, unavailable: null }]
      : []),
    { reader: "FREE_MKV", unavailable: null },
    {
      reader: "MAKE_MKV",
      unavailable: makemkvUnregistered ? READER_UNREGISTERED : null,
    },
  ];
}
