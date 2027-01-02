import type { Translate } from "@/components/root/types";
import type { OpticalImport } from "../graphql/optical.ts";
import { opticalRefusalMessage } from "./optical-error-message.ts";

/**
 * What to say of a read that is tried again when it fails: which attempt it
 * is on, the files kept over them, when the next one starts, and how the
 * last one ended. Nothing while the first attempt runs, or once the read is
 * done. `time` formats when the next attempt starts.
 */
export function opticalReadAttemptLines(
  row: Pick<
    OpticalImport,
    "state" | "readPhase" | "attentionCode" | "readAttempts"
  >,
  t: Translate,
  time: (at: string) => string,
): string[] {
  const attempts = row.readAttempts;
  if (row.state !== "OPEN" || !attempts) return [];
  switch (row.readPhase) {
    case "NONE":
    case "NAVIGATING":
    case "NAVIGATION_FAILED":
    case "READY":
    case "FAILED":
      return [];
    case "QUEUED":
    case "READING":
    case "HELD_FOR_DISC":
    case "WAITING_FOR_WORKER":
    case "PAUSED":
      break;
  }
  if (attempts.lastFailure === null) return [];
  const lines = [
    t("optical.attempt.of", {
      attempt: attempts.attempt,
      most: attempts.mostAttempts,
    }),
  ];
  if (attempts.totalFiles > 0) {
    lines.push(
      t("optical.attempt.filesKept", {
        finished: attempts.finishedFiles,
        total: attempts.totalFiles,
      }),
    );
  }
  if (attempts.retryAt !== null) {
    lines.push(t("optical.attempt.nextAt", { time: time(attempts.retryAt) }));
  }
  if (row.readPhase === "PAUSED") {
    lines.push(t("optical.attempt.paused"));
  }
  // The import's own attention text may already say it.
  if (attempts.lastFailure !== row.attentionCode) {
    lines.push(
      t("optical.attempt.lastFailure", {
        reason: opticalRefusalMessage(attempts.lastFailure, t),
      }),
    );
  }
  return lines;
}
