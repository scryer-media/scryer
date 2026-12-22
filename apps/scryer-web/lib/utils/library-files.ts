import type {
  DeleteMediaFileExclusionReason,
  DeleteMediaFilePreviewItem,
} from "@/lib/types/library-files";

/** The columns a viewer may hide; the rest always show. */
export const OPTIONAL_LIBRARY_FILE_COLUMNS = [
  "video",
  "audio",
  "added",
] as const;

export type OptionalLibraryFileColumn =
  (typeof OPTIONAL_LIBRARY_FILE_COLUMNS)[number];

/** Read a stored list of hidden columns, dropping anything not hideable. */
export function parseHiddenLibraryFileColumns(
  stored: string | null,
): OptionalLibraryFileColumn[] {
  if (stored === null) return [];
  try {
    const parsed: unknown = JSON.parse(stored);
    return Array.isArray(parsed)
      ? OPTIONAL_LIBRARY_FILE_COLUMNS.filter((column) =>
          parsed.includes(column),
        )
      : [];
  } catch {
    return [];
  }
}

export function totalFileSize(files: readonly { sizeBytes: number }[]): number {
  return files.reduce((total, file) => total + file.sizeBytes, 0);
}

/** Tick every file, or untick them all when every one is ticked already. */
export function toggleEveryFile(
  selectable: readonly { id: string }[],
  selected: ReadonlySet<string>,
): Set<string> {
  return selectable.every((file) => selected.has(file.id))
    ? new Set()
    : new Set(selectable.map((file) => file.id));
}

/**
 * "S01E03", followed by "+N" for the N other episodes the file covers; "S01"
 * for a file that names only its season, else null.
 */
export function fileEpisodeCode(file: {
  seasonNumber: string | null;
  episodeNumber: string | null;
  episodeCount: number;
}): string | null {
  if (file.seasonNumber === null) return null;
  const season = `S${file.seasonNumber.padStart(2, "0")}`;
  if (file.episodeNumber === null) return season;
  const code = `${season}E${file.episodeNumber.padStart(2, "0")}`;
  return file.episodeCount > 1 ? `${code} +${file.episodeCount - 1}` : code;
}

/** Labels for every reason a bulk delete leaves a file alone. */
export const DELETE_EXCLUSION_REASON_KEYS = {
  MEDIA_FILE_DELETE_NOT_FOUND: "error.reason.CATALOG_MEDIA_FILE_NOT_FOUND",
  MEDIA_FILE_DELETE_PERMISSION_DENIED:
    "error.reason.AUTHORIZATION_ACTION_PERMISSION_DENIED",
  MEDIA_FILE_DELETE_SHARED_WITH_ANOTHER_TITLE:
    "libraryFiles.excluded.linkedFilm",
  MEDIA_FILE_DELETE_TITLE_FOLDER_UNKNOWN: "libraryFiles.excluded.folderUnknown",
  MEDIA_FILE_DELETE_OUTSIDE_TITLE_FOLDER: "libraryFiles.excluded.outsideFolder",
  MEDIA_FILE_DELETE_OUTSIDE_LIBRARY_ROOTS: "libraryFiles.excluded.outsideRoots",
  MEDIA_FILE_DELETE_LIBRARY_ROOT_UNAVAILABLE:
    "libraryFiles.excluded.rootUnavailable",
  MEDIA_FILE_DELETE_RECYCLE_BIN_DISABLED:
    "libraryFiles.excluded.recycleBinDisabled",
  MEDIA_FILE_DELETE_PREVIEW_FAILED: "libraryFiles.excluded.preview",
} satisfies Record<DeleteMediaFileExclusionReason, string>;

/** The label for a reason, also for one a newer server adds. */
export function deleteExclusionReasonKey(
  reason: DeleteMediaFileExclusionReason,
): string {
  return Object.hasOwn(DELETE_EXCLUSION_REASON_KEYS, reason)
    ? DELETE_EXCLUSION_REASON_KEYS[reason]
    : DELETE_EXCLUSION_REASON_KEYS.MEDIA_FILE_DELETE_PREVIEW_FAILED;
}

/** The label of each reason files were left out for, once each. */
export function excludedReasonKeys(
  files: readonly { reason: DeleteMediaFileExclusionReason }[],
): string[] {
  return [
    ...new Set(files.map((file) => deleteExclusionReasonKey(file.reason))),
  ];
}

/** Split the requested files into those the delete removes and those it leaves. */
export function splitDeletePreview<TFile extends { id: string }>(
  files: readonly TFile[],
  items: readonly DeleteMediaFilePreviewItem[],
): {
  included: TFile[];
  excluded: { file: TFile; reason: DeleteMediaFileExclusionReason }[];
} {
  const itemsById = new Map(items.map((item) => [item.fileId, item]));
  const included: TFile[] = [];
  const excluded: { file: TFile; reason: DeleteMediaFileExclusionReason }[] =
    [];
  for (const file of files) {
    const item = itemsById.get(file.id);
    // A file the preview does not mention is not part of the delete.
    const reason =
      item === undefined
        ? "MEDIA_FILE_DELETE_PREVIEW_FAILED"
        : item.exclusionReason;
    if (reason === null) included.push(file);
    else excluded.push({ file, reason });
  }
  return { included, excluded };
}
