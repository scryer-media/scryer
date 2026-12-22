import type { ManualDiscFolder } from "./manual-import-video-facts";
import type {
  OpticalCopyChoices,
  OpticalCopyMode,
  OpticalImport,
  OpticalTitleNotOffered,
  OpticalTitleReason,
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
    reason: OpticalTitleReason;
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
