import type {
  TranscodeWindow,
  TranscodeWorkerScheduleMode,
} from "../graphql/transcoding.ts";

/** A worker schedule as it stands in the dialog. */
export type EditedSchedule = {
  mode: TranscodeWorkerScheduleMode;
  windows: readonly TranscodeWindow[];
};

/** Why a schedule was not saved, and the schedule that says it of. */
export type ScheduleRefusal = EditedSchedule & { message: string };

/** The refusal to show: gone once the schedule it speaks of was changed. */
export function shownScheduleRefusal(
  refusal: ScheduleRefusal | null,
  { mode, windows }: EditedSchedule,
): string | null {
  return refusal?.mode === mode && refusal.windows === windows
    ? refusal.message
    : null;
}
