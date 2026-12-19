import type { OpticalReaderKind, OpticalWorker } from "../graphql/optical.ts";

/** What a reader misses, as the reader line shows it; null when ready. */
export type OpticalReaderMissing = "EXECUTABLE" | "KEYS" | "REGISTRATION";

/** One row of the disc reading list. */
export type OpticalWorkerRow = {
  /** Not for display. */
  workerId: string;
  /** The worker's name; null for a worker Scryer has no record of. */
  name: string | null;
  /** Scryer's own worker. */
  builtIn: boolean;
  enabled: boolean;
  /** The worker itself was started without disc reading. */
  startedWithout: boolean;
  readers: { kind: OpticalReaderKind; missing: OpticalReaderMissing | null }[];
};

/**
 * The disc reading list: every worker that reads discs or could, Scryer's
 * own first and the rest by name. A worker that does not understand disc
 * reading has nothing to switch and is left out.
 */
export function opticalWorkerRows(
  workers: readonly OpticalWorker[],
): OpticalWorkerRow[] {
  return workers
    .filter((worker) => worker.reading !== "NOT_UNDERSTOOD")
    .map((worker) => ({
      workerId: worker.workerId,
      name: worker.name,
      builtIn: worker.own,
      enabled: worker.enabled,
      startedWithout: worker.reading === "OFF",
      readers: worker.readers.map((reader) => ({
        kind: reader.kind,
        missing:
          reader.missing === "NONE" || reader.missing === "UNKNOWN"
            ? null
            : reader.missing,
      })),
    }))
    .sort((a, b) => {
      if (a.builtIn !== b.builtIn) return a.builtIn ? -1 : 1;
      return (a.name ?? "").localeCompare(b.name ?? "");
    });
}
