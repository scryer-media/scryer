import type { Translate } from "@/components/root/types";
import type {
  OpticalImport,
  OpticalImportAnswersInput,
  OpticalStartCheck,
  OpticalStartWarning,
} from "../graphql/optical.ts";
import {
  type OpticalRefusalReason,
  opticalReasonMessage,
} from "./optical-error-message.ts";

/**
 * The answers an import has, as they are changed and sent. An unvouched read
 * nobody answered for yet is shown as the server offers it.
 */
export function opticalAnswersOf(
  row: Pick<OpticalImport, "answers"> | null,
): OpticalImportAnswersInput {
  return {
    acceptUnvouched:
      row?.answers.acceptUnvouchedDefault ??
      row?.answers.acceptUnvouched ??
      false,
    existingFiles: row?.answers.existingFiles ?? null,
  };
}

/**
 * The answers to send with a start or a choice of titles: those changed here,
 * or those shown while nobody has answered yet. Null when what the import has
 * stands, so who gave it and when stays too.
 */
export function opticalAnswersToSend(
  row: Pick<OpticalImport, "answers">,
  changed: OpticalImportAnswersInput | null,
): OpticalImportAnswersInput | null {
  if (changed !== null) return changed;
  return row.answers.acceptUnvouchedDefault === null
    ? null
    : opticalAnswersOf(row);
}

/** The refusals the answers' own questions say already. */
const ASKED_REFUSALS: readonly OpticalRefusalReason[] = [
  "OPTICAL_EXISTING_FILES_UNANSWERED",
  "OPTICAL_DOLBY_VISION_LOST",
];

/** Whether the question a refusal is about is shown, so it says enough. */
export function opticalRefusalIsAsked(code: string): boolean {
  return ASKED_REFUSALS.some((asked) => asked === code);
}

function factText(
  facts: OpticalStartCheck["refusalFacts"],
  name: string,
): string | null {
  const value = facts?.[name];
  return typeof value === "string" ? value : null;
}

const PROFILE_NOT_ENCODABLE: OpticalRefusalReason =
  "OPTICAL_PROFILE_NOT_ENCODABLE";

/**
 * Why a start would be refused, in the viewer's language; null when it
 * would not. A profile no worker can encode with is named with its format.
 */
export function opticalStartRefusalMessage(
  check: Pick<OpticalStartCheck, "refusalCode" | "refusalFacts">,
  t: Translate,
): string | null {
  if (check.refusalCode === null) return null;
  const profile = factText(check.refusalFacts, "transcodeProfile");
  const format = factText(check.refusalFacts, "videoFormat");
  if (
    check.refusalCode === PROFILE_NOT_ENCODABLE &&
    profile !== null &&
    format !== null
  ) {
    return t("optical.start.profileNotEncodable", {
      profile,
      format: format.toUpperCase(),
    });
  }
  return (
    opticalReasonMessage(check.refusalCode, t) ??
    t("optical.status.attentionUnknown")
  );
}

/** What a warning before the start says; `formatTime` shows its opening. */
export function opticalStartWarningMessage(
  warning: OpticalStartWarning,
  t: Translate,
  formatTime: (at: string) => string,
): string {
  switch (warning.kind) {
    case "TRANSCODING_PAUSED":
      return t("optical.start.paused");
    case "OUTSIDE_SCHEDULE":
      return warning.opensAt === null
        ? t("optical.start.scheduleNever")
        : t("optical.start.scheduleOpens", {
            time: formatTime(warning.opensAt),
          });
  }
}
