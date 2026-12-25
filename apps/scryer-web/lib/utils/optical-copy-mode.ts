import type { ManualDiscFolder } from "./manual-import-video-facts";
import type {
  OpticalCopyChoices,
  OpticalCopyMode,
  OpticalImport,
  OpticalTitleNotOffered,
  OpticalTitleReason,
  OpticalTitleWithheldReason,
  OpticalUploadReason,
} from "../graphql/optical.ts";

/** Why a disc title cannot be, or was not, read alone. */
const TITLE_REASONS: Readonly<Record<OpticalTitleReason, true>> = {
  OPTICAL_TITLE_NOT_MAPPED: true,
  OPTICAL_TITLE_NOT_LISTED: true,
  OPTICAL_TITLE_CLIP_NOT_OFFERED: true,
  OPTICAL_TITLE_LISTED_MORE_THAN_ONCE: true,
  OPTICAL_TITLE_CLIPS_DIFFER: true,
  OPTICAL_TITLE_CLIPS_UNKNOWN: true,
  OPTICAL_TITLE_OUTPUT_UNNAMED: true,
  OPTICAL_TITLE_PART_OF_CLIP: true,
  OPTICAL_TITLE_TOO_LARGE: true,
  OPTICAL_TITLE_READ_ERROR: true,
  OPTICAL_TITLE_HASH_MISMATCH: true,
  OPTICAL_TITLE_READ_FAILED: true,
  OPTICAL_TITLE_READ_SKIPPED: true,
  OPTICAL_TITLE_NOT_READ: true,
};

/** Whether a code says a title's own read did not deliver it. */
export function isOpticalTitleReason(code: string): code is OpticalTitleReason {
  return Object.hasOwn(TITLE_REASONS, code);
}

/** Why Scryer leaves a title out of the disc's list. */
const WITHHELD_REASONS: Readonly<Record<OpticalTitleWithheldReason, true>> = {
  OPTICAL_TITLE_NAVIGATION_UNSUPPORTED: true,
  OPTICAL_TITLE_UNSUPPORTED: true,
  OPTICAL_TITLE_STILL: true,
  OPTICAL_TITLE_REPEATS_CLIP: true,
};

/** The titles Scryer leaves out of the disc's list itself. */
export function opticalTitlesWithheld(
  notOffered: readonly OpticalTitleNotOffered[],
): OpticalTitleNotOffered[] {
  return notOffered.filter((title) =>
    Object.hasOwn(WITHHELD_REASONS, title.reason),
  );
}

/** The sentence for each reason a read sends the disc to Scryer. */
const UPLOAD_REASON_KEYS: Readonly<Record<OpticalUploadReason, string>> = {
  OPTICAL_UPLOAD_PROFILE_ENCODES: "optical.place.profileEncodes",
  OPTICAL_UPLOAD_DISC_FORMAT: "optical.place.discFormat",
  OPTICAL_UPLOAD_TITLES_NOT_CHOSEN: "optical.place.titlesNotChosen",
  OPTICAL_UPLOAD_WORKER_TOO_OLD: "optical.place.workerTooOld",
  OPTICAL_UPLOAD_WORKER_CANNOT_COPY: "optical.place.workerCannotCopy",
  OPTICAL_UPLOAD_ALREADY_STARTED: "optical.place.alreadyStarted",
};

/**
 * What to say of where an open import's read leaves the disc's files; null
 * when there is nothing to say of it.
 */
export function opticalDiscPlaceKey(
  row: Pick<OpticalImport, "state" | "discPlace" | "discUploadReason">,
): string | null {
  if (row.state !== "OPEN") return null;
  switch (row.discPlace) {
    case "WORKER":
      return "optical.place.worker";
    case "SCRYER":
      return row.discUploadReason === null
        ? null
        : (UPLOAD_REASON_KEYS[row.discUploadReason] ?? null);
  }
}

/** Whether a read of chosen titles can be picked for the disc now. */
export function opticalTitlesModeOffered(
  choices: OpticalCopyChoices | null,
): boolean {
  return choices?.available.includes("SELECTED_TITLES") ?? false;
}

/**
 * What the import's read copies: what its read was started with, else the
 * operator's choice here, else what the settings say; only a mode the disc
 * and its worker allow.
 */
export function opticalCopyModeShown(
  row: Pick<OpticalImport, "titleId" | "copyMode">,
  chosen: OpticalCopyMode | null,
  choices: OpticalCopyChoices | null,
): OpticalCopyMode {
  if (row.titleId !== null) return row.copyMode;
  const mode = chosen ?? choices?.default ?? "WHOLE_DISC";
  return choices?.available.includes(mode) ? mode : "WHOLE_DISC";
}

/**
 * The disc's titles as MakeMKV can deliver each alone: those to choose
 * from, and those it cannot with why.
 */
export function opticalTitlesOffered(
  folder: ManualDiscFolder,
  notOffered: readonly OpticalTitleNotOffered[],
): {
  folder: ManualDiscFolder;
  refused: {
    title: ManualDiscFolder["titles"][number];
    reason: OpticalTitleNotOffered["reason"];
  }[];
} {
  const reasons = new Map(
    notOffered.map((title) => [title.discTitleId, title.reason]),
  );
  const refused = folder.titles.flatMap((title) => {
    const reason = reasons.get(title.id);
    return reason ? [{ title, reason }] : [];
  });
  const automatic = folder.automaticTitleId;
  return {
    folder: {
      ...folder,
      titles: folder.titles.filter((title) => !reasons.has(title.id)),
      titleCount: folder.titleCount - refused.length,
      automaticTitleId: automatic && !reasons.has(automatic) ? automatic : null,
    },
    refused,
  };
}
