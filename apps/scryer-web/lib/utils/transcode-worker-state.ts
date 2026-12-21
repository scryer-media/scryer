import type { TranscodeWorker } from "@/lib/graphql/transcoding";

/**
 * The health code of a worker still testing its scratch folder and ffmpeg
 * after it started. It is a state, not a problem.
 */
export const TRANSCODE_WORKER_PROBING = "WORKER_PROBING";

type Reported = Pick<TranscodeWorker, "checkIn">;

/**
 * Whether the worker is still running its first tests: what it reports of its
 * ffmpeg and encoders says nothing yet.
 */
export function workerIsProbing({ checkIn }: Reported): boolean {
  return checkIn?.healthProblems.includes(TRANSCODE_WORKER_PROBING) ?? false;
}

/** The health problems the worker reports; still testing is not one. */
export function workerReportedProblems({ checkIn }: Reported): string[] {
  return (checkIn?.healthProblems ?? []).filter(
    (code) => code !== TRANSCODE_WORKER_PROBING,
  );
}
