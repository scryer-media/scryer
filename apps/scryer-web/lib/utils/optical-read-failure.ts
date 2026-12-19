import type { OpticalImport, OpticalReaderKind } from "../graphql/optical.ts";

/** A choice in the reader picker: null reads in the default order. */
export type OpticalReaderOption = {
  reader: OpticalReaderKind | null;
  /** Why the reader cannot be chosen, as an `OPTICAL_*` code; null when it can. */
  unavailable: string | null;
};

type ReadRow = Pick<OpticalImport, "state" | "readPhase" | "discType"> & {
  readersTried: readonly OpticalImport["readersTried"][number][];
};

/** Whether the reader of the next read can be named: no read is queued or running. */
export function opticalReaderChoosable(
  row: Pick<OpticalImport, "state" | "readPhase">,
): boolean {
  return (
    row.state === "OPEN" &&
    (row.readPhase === "NONE" || row.readPhase === "FAILED")
  );
}

/** Whether a failed read can be started again for the title it was read for. */
export function opticalCanReadAgain(
  row: Pick<OpticalImport, "state" | "readPhase" | "titleId">,
): boolean {
  return (
    row.state === "OPEN" && row.readPhase === "FAILED" && row.titleId !== null
  );
}

/**
 * The reader picker: Automatic, FreeMKV and MakeMKV. MakeMKV reads no DVD,
 * and once a read found MakeMKV unregistered it stays unavailable here; the
 * server refuses it the same way.
 */
export function opticalReaderOptions(row: ReadRow): OpticalReaderOption[] {
  const makemkvUnregistered = row.readersTried.some(
    (tried) =>
      tried.reader === "MAKE_MKV" &&
      tried.endCode === "OPTICAL_READER_REGISTRATION_REQUIRED",
  );
  return [
    { reader: null, unavailable: null },
    { reader: "FREE_MKV", unavailable: null },
    {
      reader: "MAKE_MKV",
      unavailable:
        row.discType === "DVD"
          ? "OPTICAL_READER_UNSUITED"
          : makemkvUnregistered
            ? "OPTICAL_READER_REGISTRATION_REQUIRED"
            : null,
    },
  ];
}
