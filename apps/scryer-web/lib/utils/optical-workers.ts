import type {
  OpticalReaderKind,
  OpticalReaderRegistration,
  OpticalWorker,
} from "../graphql/optical.ts";

/** What a reader misses, as the reader line shows it; null when ready. */
export type OpticalReaderMissing = "EXECUTABLE" | "KEYS" | "REGISTRATION";

/** What the disc reading list says of a MakeMKV registration's source. */
export const OPTICAL_REGISTRATION_KEYS = {
  WORKER: "optical.registration.worker",
  SCRYER: "optical.registration.scryer",
  UNREGISTERED: "optical.registration.unregistered",
  UNSUPPORTED: "optical.registration.unsupported",
  UNKNOWN: "optical.registration.unknown",
} as const satisfies Record<OpticalReaderRegistration, string>;

/** Said beside the registration when a key the worker holds is not used. */
export const OPTICAL_KEY_UNUSED_KEY = "optical.registration.keyUnused";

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
  /** Its ffmpeg does no disc or menu work, so it reads no discs. */
  ffmpegUnsupported: boolean;
  readers: { kind: OpticalReaderKind; missing: OpticalReaderMissing | null }[];
  /** Where its MakeMKV registration comes from; null without MakeMKV. */
  registration: OpticalReaderRegistration | null;
  /** The host's own registration is used, not the key the worker holds. */
  keyUnused: boolean;
  /** MakeMKV lacks a registration here and takes the key kept in Scryer. */
  takesKey: boolean;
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
      ffmpegUnsupported: worker.doesDiscAndMenuWork === false,
      readers: worker.readers.map((reader) => ({
        kind: reader.kind,
        missing:
          reader.missing === "NONE" || reader.missing === "UNKNOWN"
            ? null
            : reader.missing,
      })),
      registration:
        worker.readers.find((reader) => reader.registration !== null)
          ?.registration ?? null,
      keyUnused: worker.readers.some((reader) => reader.keyUnused),
      takesKey: worker.readers.some(
        (reader) =>
          reader.missing === "REGISTRATION" &&
          reader.registration === "UNREGISTERED",
      ),
    }))
    .sort((a, b) => {
      if (a.builtIn !== b.builtIn) return a.builtIn ? -1 : 1;
      return (a.name ?? "").localeCompare(b.name ?? "");
    });
}
