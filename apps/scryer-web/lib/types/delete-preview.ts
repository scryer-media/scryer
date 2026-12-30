export type DeletePreview = {
  fingerprint: string;
  totalFileCount: number;
  mediaCount: number;
  subtitleCount: number;
  imageCount: number;
  otherCount: number;
  directoryCount: number;
  requiresTypedConfirmation: boolean;
  typedConfirmationPrompt: string | null;
  targetLabel: string;
  samplePaths: string[];
  /** Present when the film file is shared with another title; only selected where a choice is shown. */
  linkedFilm?: LinkedFilmPreview | null;
  /** Whether the file's recycle bin is on; selected only by the single-file delete preview. */
  recycleBinEnabled?: boolean | null;
  /** The media files themselves; selected only by the media-file delete previews. */
  mediaFiles?: MediaFilesDeletePreview | null;
  /** Selected only by the single-file delete preview. */
  stopMonitoringDefault?: StopMonitoringDefault | null;
};

/**
 * The media files a delete covers. A recycle moves these and nothing else; the
 * preview's own counts and paths are what a permanent delete removes.
 */
export type MediaFilesDeletePreview = {
  recycledCount: number;
  recycledSamplePaths: string[];
  /** Files the catalog lists that are not on disk. */
  missingCount: number;
};

/**
 * What a delete does to monitoring when the request does not say, from the
 * settings of every library that holds the files.
 */
export type StopMonitoringDefault = "STOP" | "KEEP" | "MIXED";

const STOP_MONITORING_DEFAULT_STATE = {
  STOP: true,
  KEEP: false,
  MIXED: "indeterminate",
} as const satisfies Record<StopMonitoringDefault, boolean | "indeterminate">;

/** The checkbox state: the user's own choice, else what the settings do. */
export function stopMonitoringCheckedState(
  settingsDefault: StopMonitoringDefault,
  choice: boolean | null,
): boolean | "indeterminate" {
  return choice ?? STOP_MONITORING_DEFAULT_STATE[settingsDefault];
}

/** An untouched checkbox sends nothing, so each library's setting applies. */
export function stopMonitoringInput(choice: boolean | null): {
  stopMonitoring?: boolean;
} {
  return choice === null ? {} : { stopMonitoring: choice };
}

/** What a single media-file delete does with the file on disk. */
export type MediaFileDisposal = "PERMANENT" | "RECYCLE";

/**
 * The delete choices the single-file dialog offers: with the recycle bin on,
 * recycling is the default and a permanent delete is the secondary choice;
 * with it off, only the permanent delete it has always made.
 */
export function mediaFileDisposalChoices(
  preview: Pick<DeletePreview, "recycleBinEnabled"> | null | undefined,
): { primary: MediaFileDisposal; secondary: MediaFileDisposal | null } {
  return preview?.recycleBinEnabled === true
    ? { primary: "RECYCLE", secondary: "PERMANENT" }
    : { primary: "PERMANENT", secondary: null };
}

/** How a delete treats a film file shared by a movie and a series movie. */
export type LinkedFilmChoice = "THIS_NAME_ONLY" | "BOTH_NAMES";

export type LinkedFilmOtherPreview = {
  /** Null when the user cannot manage the other title. */
  titleId: string | null;
  titleName: string | null;
  otherVisible: boolean;
  fileId: string | null;
  /** Null when the other title is hidden or its file could not be read. */
  bytesShared: boolean | null;
  previewFingerprint: string | null;
};

export type LinkedFilmRemoval = {
  titleIds: string[];
  paths: string[];
};

export type LinkedFilmPreview = {
  others: LinkedFilmOtherPreview[];
  thisNameOnly: LinkedFilmRemoval;
  bothNames: LinkedFilmRemoval;
};

/** Whether every other side may be removed too, so `BOTH_NAMES` can be offered. */
export function linkedFilmBothNamesAllowed(
  linked: LinkedFilmPreview | null | undefined,
): boolean {
  return Boolean(
    linked &&
    linked.others.length > 0 &&
    linked.others.every(
      (other) => other.otherVisible && other.previewFingerprint !== null,
    ),
  );
}

/**
 * The mutation fields for a linked-film choice. For a file delete the other
 * side is the other film file; for a title delete it is the other title.
 */
export function linkedFilmDeleteInput(
  linked: LinkedFilmPreview | null | undefined,
  choice: LinkedFilmChoice | null,
  target: "file" | "title",
): {
  linkedFilmChoice?: LinkedFilmChoice;
  linkedFilmOthers?: { id: string; previewFingerprint: string }[];
} {
  if (!linked || !choice) {
    return {};
  }
  if (choice === "THIS_NAME_ONLY") {
    return { linkedFilmChoice: choice };
  }
  return {
    linkedFilmChoice: choice,
    linkedFilmOthers: linked.others.flatMap((other) => {
      const id = target === "file" ? other.fileId : other.titleId;
      return id && other.previewFingerprint
        ? [{ id, previewFingerprint: other.previewFingerprint }]
        : [];
    }),
  };
}

export type DeleteTitlePreviewResult = {
  titleId: string;
  preview: DeletePreview | null;
  error: string | null;
};

export type DeleteTitlesPreview = {
  preview: DeletePreview;
  items: DeleteTitlePreviewResult[];
  failedCount: number;
  /** Requested titles whose film file is shared with a title outside the request. */
  linkedFilmTitleIds?: string[];
  /** The other titles a both-names delete also removes. */
  linkedFilmOthers?: LinkedFilmOtherTitlePreview[];
  /** Whether a both-names delete, counting the other titles' files, needs typed confirmation. */
  bothNamesRequiresTypedConfirmation?: boolean;
};

/** One other title a multi-title both-names delete also removes. */
export type LinkedFilmOtherTitlePreview = {
  /** Null when the user cannot manage the other title. */
  titleId: string | null;
  titleName: string | null;
  otherVisible: boolean;
  fileCount: number | null;
  sizeBytes: number | null;
  previewFingerprint: string | null;
  /**
   * The other title's film file. A bulk delete can reach several film files
   * of one title, so each is confirmed by its own file id. Null when hidden
   * or when the title holds more than one film file.
   */
  fileId: string | null;
};

/**
 * Both names is offered for a multi-title delete only when every other title
 * is visible and has a fingerprint to confirm.
 */
export function linkedFilmOthersRemovable(
  others: readonly LinkedFilmOtherTitlePreview[],
): boolean {
  return others.every(
    (other) =>
      other.otherVisible &&
      other.titleId !== null &&
      other.previewFingerprint !== null,
  );
}

/**
 * The other film files a multi-title both-names delete confirms. Each is named
 * by its film file, so two film files of one other title stay distinct; a
 * title that holds more than one film file is named by the title.
 */
export function linkedFilmOthersInput(
  others: readonly LinkedFilmOtherTitlePreview[],
): { id: string; previewFingerprint: string }[] {
  return others.flatMap((other) => {
    const id = other.fileId ?? other.titleId;
    return id && other.previewFingerprint
      ? [{ id, previewFingerprint: other.previewFingerprint }]
      : [];
  });
}

export type DeleteEpisodeFilePreviewResult = {
  fileId: string;
  episodeId: string;
  /** Every requested episode the file covers; a multi-episode file lists each. */
  episodeIds: string[];
  error: string | null;
};

/**
 * The selected episodes whose files a batch delete resolved. One file can
 * cover several episodes (S01E04-E05), so this is not one episode per item.
 */
export function episodeIdsCoveredByEpisodeFileDelete(
  items: readonly DeleteEpisodeFilePreviewResult[],
): Set<string> {
  return new Set(items.flatMap((item) => item.episodeIds));
}

export type DeleteEpisodeFilesPreview = {
  preview: DeletePreview;
  items: DeleteEpisodeFilePreviewResult[];
  fileCount: number;
  failedCount: number;
  stopMonitoringDefault: StopMonitoringDefault;
};
