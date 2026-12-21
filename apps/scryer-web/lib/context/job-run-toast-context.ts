import * as React from "react";
import type { JobRun } from "@/lib/types";

export type JobRunToastContextValue = {
  /** Every run the stream and the active-runs load have surfaced, newest state each. */
  runs: JobRun[];
  cancelAcquisitionSearch: (runId: string) => Promise<void>;
  registerInteractiveJobRun: (
    run: JobRun,
    onTerminal?: (run: JobRun) => void,
  ) => () => void;
};

// Kept apart from its provider, which depends on the translations, so that a
// live reload of those in development never leaves the page with two contexts.
export const JobRunToastContext =
  React.createContext<JobRunToastContextValue | null>(null);
