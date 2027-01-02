import type { Translate } from "@/components/root/types";
import type {
  OpticalCopyMode,
  OpticalImport,
  OpticalImportAnswersInput,
  OpticalStartCheck,
  OpticalStartWarning,
} from "../graphql/optical.ts";
import {
  type OpticalRefusalReason,
  opticalReasonMessage,
} from "./optical-error-message.ts";
import { formatByteCount } from "./byte-size.ts";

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
 * stands, so who gave it and when stays too. The answer for an unvouched read
 * is sent only as the import has it where it is not asked for.
 */
export function opticalAnswersToSend(
  row: Pick<OpticalImport, "answers">,
  changed: OpticalImportAnswersInput | null,
  copyMode: OpticalCopyMode | null,
): OpticalImportAnswersInput | null {
  if (!opticalAsksUnvouched(copyMode)) {
    return changed === null
      ? null
      : { ...changed, acceptUnvouched: row.answers.acceptUnvouched };
  }
  if (changed !== null) return changed;
  return row.answers.acceptUnvouchedDefault === null
    ? null
    : opticalAnswersOf(row);
}

/**
 * Whether a read of `copyMode` needs an answer for titles its reader cannot
 * vouch for. The files MakeMKV makes of single titles are proof enough.
 */
export function opticalAsksUnvouched(copyMode: OpticalCopyMode | null) {
  return copyMode !== "SELECTED_TITLES";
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

/**
 * What the start would read of the disc, how much that is, and what becomes
 * of it, in one line; null while the server cannot say what it reads. A remux
 * says its size where that is not what is read; a transcode's is not known.
 */
export function opticalStartPlan(
  check: Pick<
    OpticalStartCheck,
    | "copyMode"
    | "readBytes"
    | "plannedWork"
    | "chosenTitlesBytes"
    | "transcodeProfileName"
  >,
  chosen: number,
  t: Translate,
): string | null {
  if (check.copyMode === null) return null;
  const parts = [
    check.copyMode === "SELECTED_TITLES"
      ? t("optical.start.planTitles", { count: chosen })
      : t("optical.start.planDisc"),
  ];
  const sizeOf = (bytes: number | string | null) =>
    bytes === null ? null : formatByteCount(Number(bytes));
  const read = sizeOf(check.readBytes);
  if (read !== null) parts.push(t("optical.start.planSize", { size: read }));
  switch (check.plannedWork) {
    case "REMUX": {
      const size = sizeOf(check.chosenTitlesBytes);
      parts.push(
        size === null || size === read
          ? t("optical.start.planRemux")
          : t("optical.start.planRemuxSize", { size }),
      );
      break;
    }
    case "TRANSCODE":
      parts.push(
        check.transcodeProfileName === null
          ? t("optical.start.planTranscode")
          : t("optical.start.planTranscodeWith", {
              profile: check.transcodeProfileName,
            }),
      );
      break;
    case null:
      break;
  }
  return parts.join(" · ");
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
