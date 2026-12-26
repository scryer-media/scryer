/** The steps of a fresh setup its summary lists, unless they are left out. */
export type SetupSummaryStep =
  "quality" | "mediaPaths" | "downloadClient" | "indexer";

export type SetupStepOutcomes = Partial<
  Record<SetupSummaryStep, "saved" | "skipped">
>;

/**
 * What became of a step once it was left. Skipping a step that was already
 * saved leaves it saved: going back and past it undoes nothing.
 */
export function withSetupStepOutcome(
  outcomes: SetupStepOutcomes,
  step: SetupSummaryStep,
  outcome: "saved" | "skipped",
): SetupStepOutcomes {
  if (outcomes[step] === outcome || outcomes[step] === "saved") return outcomes;
  return { ...outcomes, [step]: outcome };
}
