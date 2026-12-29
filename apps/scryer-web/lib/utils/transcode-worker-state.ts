import type { TranscodeWorker } from "@/lib/graphql/transcoding";

/**
 * The health code of a worker still testing its scratch folder and ffmpeg
 * after it started. It is a state, not a problem.
 */
export const TRANSCODE_WORKER_PROBING = "WORKER_PROBING";

/**
 * The health code of a worker paused on its own machine: it is given nothing
 * new until it is resumed there. It is a state, not a problem.
 */
export const TRANSCODE_WORKER_PAUSED = "WORKER_PAUSED";

type Reported = Pick<TranscodeWorker, "checkIn">;

/**
 * Whether the worker is still running its first tests: what it reports of its
 * ffmpeg and encoders says nothing yet.
 */
export function workerIsProbing({ checkIn }: Reported): boolean {
  return checkIn?.healthProblems.includes(TRANSCODE_WORKER_PROBING) ?? false;
}

/** What can be said of a worker's ffmpeg and hardware. */
export type WorkerCapabilitiesStanding =
  "REPORTED" | "CHECKING" | "NOT_REPORTED";

/**
 * Whether the worker has reported its ffmpeg and hardware. While its first
 * tests run the lists it sends are empty, which says nothing of what it has;
 * one that disconnected during them reported nothing.
 */
export function workerCapabilitiesStanding(
  worker: Reported & Pick<TranscodeWorker, "connected">,
): WorkerCapabilitiesStanding {
  if (!workerIsProbing(worker)) return "REPORTED";
  return worker.connected ? "CHECKING" : "NOT_REPORTED";
}

/** Whether the worker is paused on its machine. */
export function workerIsPaused({ checkIn }: Reported): boolean {
  return checkIn?.healthProblems.includes(TRANSCODE_WORKER_PAUSED) ?? false;
}

/**
 * The health problems the worker reports, without those Scryer judged itself
 * and lists with their facts; still testing and being paused are no problems.
 */
export function workerReportedProblems({
  checkIn,
  problems,
}: Pick<TranscodeWorker, "checkIn" | "problems">): string[] {
  return (checkIn?.healthProblems ?? []).filter(
    (code) =>
      code !== TRANSCODE_WORKER_PROBING &&
      code !== TRANSCODE_WORKER_PAUSED &&
      !problems.some((problem) => problem.code === code),
  );
}
