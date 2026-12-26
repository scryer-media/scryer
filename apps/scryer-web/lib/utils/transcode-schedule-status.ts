import type { Translate } from "@/components/root/types";
import type { TranscodeSettings } from "../graphql/transcoding.ts";

/** Whether the pause switch and the schedule let encodes run now. */
export type TranscodeScheduleState = Pick<
  TranscodeSettings,
  "allowedNow" | "blockedBy"
>;

/**
 * Says whether encodes may run now, and until when. `changesAt` is when that
 * changes, already in the viewer's format; null when it does not.
 */
export function transcodeScheduleStatusText(
  state: TranscodeScheduleState,
  changesAt: string | null,
  t: Translate,
): string {
  if (state.allowedNow) {
    return changesAt
      ? t("transcoding.settings.allowedUntil", { time: changesAt })
      : t("transcoding.settings.allowedAlways");
  }
  if (state.blockedBy === "PAUSED") {
    return t("transcoding.settings.blockedPaused");
  }
  return changesAt
    ? t("transcoding.settings.blockedUntil", { time: changesAt })
    : t("transcoding.settings.blockedOutsideWindow");
}
