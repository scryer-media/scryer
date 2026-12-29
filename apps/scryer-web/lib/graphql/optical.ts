import type {
  MediaDvdNavigationWarning,
  MediaUnsupportedTitleCause,
} from "../types/media-analysis.ts";
import { OPTICAL_TITLE_PIECE_FIELDS } from "../utils/optical-piece-types.ts";

/** Where the files a disc's read copied are kept for its titles. */
export type OpticalDiscPlace = "SCRYER" | "WORKER";

/** Why a read sends what it reads of the disc to Scryer. */
export type OpticalUploadReason =
  | "OPTICAL_UPLOAD_PROFILE_ENCODES"
  | "OPTICAL_UPLOAD_DISC_FORMAT"
  | "OPTICAL_UPLOAD_TITLES_NOT_CHOSEN"
  | "OPTICAL_UPLOAD_WORKER_TOO_OLD"
  | "OPTICAL_UPLOAD_WORKER_CANNOT_COPY"
  | "OPTICAL_UPLOAD_WORKER_GETS_NO_JOBS"
  | "OPTICAL_UPLOAD_WORKER_LACKS_ROOM"
  | "OPTICAL_UPLOAD_ALREADY_STARTED";

/** The optical import settings, all saved together. */
export type OpticalSettings = {
  enabled: boolean;
  autoFallback: boolean;
  ejectAfterRead: boolean;
};

/** What a disc read copies. */
export type OpticalCopyMode = "WHOLE_DISC" | "SELECTED_TITLES";

/** Where MakeMKV's scan of a disc for its titles stands. */
export type OpticalTitleScan = "NONE" | "SCANNING" | "READY" | "FAILED";

/** What becomes of the chosen titles between the disc and the library. */
export type OpticalPlannedWork = "REMUX" | "TRANSCODE";

/** Why a disc title cannot be, or was not, read alone. */
export type OpticalTitleReason =
  | "OPTICAL_TITLE_NOT_MAPPED"
  | "OPTICAL_TITLE_NOT_LISTED"
  | "OPTICAL_TITLE_CLIP_NOT_OFFERED"
  | "OPTICAL_TITLE_LISTED_MORE_THAN_ONCE"
  | "OPTICAL_TITLE_CLIPS_DIFFER"
  | "OPTICAL_TITLE_CLIPS_UNKNOWN"
  | "OPTICAL_TITLE_OUTPUT_UNNAMED"
  | "OPTICAL_TITLE_PART_OF_CLIP"
  | "OPTICAL_TITLE_TOO_LARGE"
  | "OPTICAL_TITLE_READ_ERROR"
  | "OPTICAL_TITLE_HASH_MISMATCH"
  | "OPTICAL_TITLE_READ_FAILED"
  | "OPTICAL_TITLE_READ_SKIPPED"
  | "OPTICAL_TITLE_NOT_READ"
  | "OPTICAL_TITLE_NOT_DECRYPTED"
  | "OPTICAL_TITLE_SYNC_LOST"
  | "OPTICAL_TITLE_LIBRARY_ENDED"
  | "OPTICAL_TITLE_LIBRARY_MISSING"
  | "OPTICAL_TITLE_LIBRARY_NOT_LOADED"
  | "OPTICAL_TITLE_DISC_NOT_OPENED"
  | "OPTICAL_TITLE_DISC_CHANGED"
  | "OPTICAL_TITLE_NO_REGISTRATION"
  | "OPTICAL_TITLE_NOT_ON_DISC"
  | "OPTICAL_TITLE_READ_STOPPED"
  | "OPTICAL_TITLE_READ_TIMED_OUT"
  | "OPTICAL_TITLE_NO_ROOM"
  | "OPTICAL_TITLE_NOT_WRITTEN"
  | "OPTICAL_TITLE_HELPER_FAILED";

/** Why Scryer leaves a title of the disc out, before anything reads it. */
export type OpticalTitleWithheldReason =
  | "OPTICAL_TITLE_NAVIGATION_UNSUPPORTED"
  | "OPTICAL_TITLE_UNSUPPORTED"
  | "OPTICAL_TITLE_STILL"
  | "OPTICAL_TITLE_REPEATS_CLIP";

/**
 * A title of the disc that is not offered: Scryer leaves it out, or MakeMKV
 * cannot deliver it alone.
 */
export type OpticalTitleNotOffered = {
  discTitleId: string;
  reason: OpticalTitleReason | OpticalTitleWithheldReason;
  /** What of its navigation Scryer could not follow. */
  navigation: readonly MediaDvdNavigationWarning[];
  /** Why Scryer cannot read what it plays. */
  unsupportedCauses: readonly MediaUnsupportedTitleCause[];
  /** Null for a title MakeMKV cannot deliver alone. */
  durationSeconds: number | null;
};

/** One page of the titles of a disc that are not offered. */
export type OpticalTitlesNotOfferedPage = {
  titles: OpticalTitleNotOffered[];
  endCursor: string | null;
  hasNextPage: boolean;
};

/** The settings, and whether a MakeMKV key is kept; the key never comes back. */
export type OpticalSettingsRecord = OpticalSettings & {
  makemkvKeySet: boolean;
};

export type OpticalDriveState =
  | "EMPTY"
  | "LOADING"
  | "READY"
  | "READING"
  | "PERMISSION_DENIED"
  | "UNAVAILABLE"
  | "FAULTED"
  | "UNKNOWN";

export type OpticalDiscFormat = "BLU_RAY" | "UHD" | "DVD" | "UNKNOWN";

/** What kind of disc is in a drive. */
export type OpticalDiscKind =
  | "DVD_VIDEO"
  | "BLURAY_VIDEO"
  | "UHD_BLURAY_VIDEO"
  | "AUDIO_CD"
  | "OTHER"
  | "UNKNOWN";

/** An optical drive on a connected worker. Its ids are not for display. */
export type OpticalDrive = {
  id: string;
  workerId: string;
  workerName: string;
  state: OpticalDriveState;
  formats: OpticalDiscFormat[];
  label: string | null;
  /** Null when no disc is known to be in it. */
  discKind: OpticalDiscKind | null;
  /** The import that brought in the disc it holds; null when none did. */
  finishedImportId: string | null;
};

const SETTINGS_FIELDS = `
    enabled
    autoFallback
    ejectAfterRead`;

export const opticalSettingsQuery = `query OpticalSettings {
  opticalSettings {${SETTINGS_FIELDS}
    makemkvKeySet
  }
}`;

export const setOpticalMakemkvKeyMutation = `mutation SetOpticalMakemkvKey($registrationKey: String!) {
  setOpticalMakemkvKey(registrationKey: $registrationKey) {${SETTINGS_FIELDS}
    makemkvKeySet
  }
}`;

export const removeOpticalMakemkvKeyMutation = `mutation RemoveOpticalMakemkvKey {
  removeOpticalMakemkvKey {${SETTINGS_FIELDS}
    makemkvKeySet
  }
}`;

export const updateOpticalSettingsMutation = `mutation UpdateOpticalSettings($input: UpdateOpticalSettingsInput!) {
  updateOpticalSettings(input: $input) {${SETTINGS_FIELDS}
  }
}`;

export const opticalDrivesQuery = `query OpticalDrives {
  opticalDrives {
    id
    workerId
    workerName
    state
    formats
    label
    discKind
    finishedImportId
  }
}`;

/** The drives a worker detail shows: no worker name, it is the row's own. */
export const opticalDrivesForWorkersQuery = `query OpticalDrivesForWorkers {
  opticalDrives {
    id
    workerId
    state
    formats
    label
  }
}`;

export const inspectOpticalDiscMutation = `mutation InspectOpticalDisc($driveId: ID!) {
  inspectOpticalDisc(driveId: $driveId)
}`;

/** What becomes of a chosen episode or film that has a file already. */
export type OpticalExistingFiles = "REPLACE" | "KEEP";

/** What the operator answers ahead, so an import can be left alone. */
export type OpticalImportAnswersInput = {
  /**
   * Use files a reader reports nothing wrong with and cannot vouch for.
   * Reported damage still holds the titles that play it.
   */
  acceptUnvouched: boolean;
  existingFiles: OpticalExistingFiles | null;
};

/** The answers an import has, and who accepted an unvouched read. */
export type OpticalImportAnswers = OpticalImportAnswersInput & {
  /**
   * What to offer as `acceptUnvouched` while nobody answered it; null once
   * it was answered or the import ended.
   */
  acceptUnvouchedDefault: boolean | null;
  acceptedBy: string | null;
  acceptedAt: string | null;
};

export type OpticalStartWarningKind = "TRANSCODING_PAUSED" | "OUTSIDE_SCHEDULE";

/** What does not stop a start and makes its encodes wait. */
export type OpticalStartWarning = {
  kind: OpticalStartWarningKind;
  /** When the schedule next allows encodes; null when it never does. */
  opensAt: string | null;
};

/** What a start of an import as it is mapped and answered would meet. */
export type OpticalStartCheck = {
  /** Why it would be refused, as an `OPTICAL_*` code; null when it starts. */
  refusalCode: string | null;
  refusalFacts: Record<string, unknown> | null;
  warnings: OpticalStartWarning[];
  /** Chosen titles whose episode or film has a file already. */
  titleIdsWithFiles: string[];
  /** Chosen titles whose Dolby Vision the quality profile would lose. */
  titleIdsLosingDolbyVision: string[];
  /** Null when the quality profile is gone. */
  plannedWork: OpticalPlannedWork | null;
  /** The transcode profile that encodes them; null for a remux. */
  transcodeProfileName: string | null;
  /**
   * What the chosen titles take on the disc, which the files of a remux come
   * to about; null when not known.
   */
  chosenTitlesBytes: number | string | null;
  /** What Scryer decided from the chosen titles that the read copies. */
  copyMode: OpticalCopyMode | null;
  /** The bytes that read takes from the disc; null when not known. */
  readBytes: number | string | null;
};

export const opticalStartCheckQuery = `query OpticalStartCheck($importId: ID!, $titleId: ID!, $qualityProfileId: ID, $titles: [OpticalSelectedTitleInput!], $answers: OpticalImportAnswersInput) {
  opticalStartCheck(importId: $importId, titleId: $titleId, qualityProfileId: $qualityProfileId, titles: $titles, answers: $answers) {
    refusalCode
    refusalFacts
    warnings { kind opensAt }
    titleIdsWithFiles
    titleIdsLosingDolbyVision
    plannedWork
    transcodeProfileName
    chosenTitlesBytes
    copyMode
    readBytes
  }
}`;

export const opticalTitlesNotOfferedQuery = `query OpticalTitlesNotOffered($importId: ID!, $first: Int, $after: String, $titleId: ID) {
  opticalTitlesNotOffered(importId: $importId, first: $first, after: $after, titleId: $titleId) {
    titles { discTitleId reason navigation unsupportedCauses durationSeconds }
    endCursor
    hasNextPage
  }
}`;

export const selectOpticalReaderMutation = `mutation SelectOpticalReader($importId: ID!, $reader: OpticalReaderKind) {
  selectOpticalReader(importId: $importId, reader: $reader) {
    id
    readerChoice
  }
}`;

export type OpticalImportState =
  "OPEN" | "COMPLETED" | "CANCELLED" | "EXPIRED" | "FAILED";

export type OpticalReadPhase =
  | "NONE"
  | "NAVIGATING"
  | "NAVIGATION_FAILED"
  | "QUEUED"
  | "READING"
  | "HELD_FOR_DISC"
  | "WAITING_FOR_WORKER"
  | "READY"
  | "FAILED"
  | "PAUSED";

/** How an attempt at reading a disc failed, where another may do better. */
export type OpticalReadFailureCode =
  | "OPTICAL_DISC_UNREADABLE"
  | "OPTICAL_DRIVE_READ_ERROR"
  | "OPTICAL_READ_HASH_MISMATCH"
  | "OPTICAL_READER_STALLED"
  | "OPTICAL_READER_FAILED";

/** How far a read has come over its attempts. */
export type OpticalReadAttempts = {
  /** The attempt under way, waiting or last ended, counted from 1. */
  attempt: number;
  mostAttempts: number;
  /** Files, or chosen titles, Scryer holds whole; kept between attempts. */
  finishedFiles: number;
  /** 0 while unknown. */
  totalFiles: number;
  lastFailure: OpticalReadFailureCode | null;
  /** When the next attempt starts at the earliest; null unless waiting. */
  retryAt: string | null;
};

export type OpticalSelectionPhase = "AWAITING" | "CONFIRMED";

/**
 * What the worker's reader does in a running read: `PREPARING` while it opens
 * the disc and has read none of it, `CHECKING` while its worker checks what
 * it read before sending it.
 */
export type OpticalReaderPhase =
  "PREPARING" | "READING" | "CHECKING" | "FINISHED";

export type OpticalReaderKind = "DVD_CSS" | "FREE_MKV" | "MAKE_MKV";

/** The kind of disc an import holds. */
export type OpticalDiscType = "BLU_RAY" | "UHD" | "DVD";

/** Why the disc of an import was not ejected. */
export type OpticalEjectCode =
  | "OPTICAL_DISABLED"
  | "OPTICAL_DRIVE_NOT_FOUND"
  | "OPTICAL_DRIVE_BUSY"
  | "OPTICAL_DRIVE_PERMISSION_DENIED"
  | "OPTICAL_DISC_CHANGED"
  | "OPTICAL_DISC_REMOVED"
  | "OPTICAL_DISC_UNREADABLE"
  | "OPTICAL_WORKER_DISCONNECTED"
  | "OPTICAL_EJECT_FAILED";

/** What ended a disc read, or one of its readers. */
export type OpticalReadCauseKind =
  | "READ_DRIVE_CHECK_FAILED"
  | "READ_NAVIGATION_FAILED"
  | "READ_MENU_CLIPS_FAILED"
  | "READ_SCRATCH_ROOM"
  | "READ_REREAD_ROOM"
  | "READ_SCRATCH_FOLDER"
  | "READ_READER_NOT_STARTED"
  | "READ_READER_OUTPUT_OVERLONG"
  | "READ_READER_OUTPUT_GARBLED"
  | "READ_READER_MESSAGE"
  | "READ_READER_ERROR"
  | "READ_READER_EXITED"
  | "READ_READER_KILLED"
  | "READ_READER_NO_END"
  | "READ_READER_NO_TREE"
  | "READ_IMAGE_UNREADABLE"
  | "READ_IMAGE_NOT_UNPACKED"
  | "READ_DVD_NOT_OPENED"
  | "READ_DVD_KEY_NOT_FOUND"
  | "READ_DVD_STILL_SCRAMBLED"
  | "READ_DVD_KEY_WRONG"
  | "READ_DVD_NOT_PLACED"
  | "READ_DVD_SECTOR_NOT_READ"
  | "READ_DVD_CHECKS_FAILED"
  | "READ_SCAN_TIMED_OUT"
  | "READ_SCAN_TOO_LONG"
  | "READ_SCAN_TOO_MANY"
  | "READ_FILE_NOT_REPORTED"
  | "READ_FILE_INCOMPLETE"
  | "READ_FILE_MISSING"
  | "READ_FILE_AMBIGUOUS"
  | "READ_FILE_SHARED"
  | "READ_FILE_LENGTH"
  | "READ_FILE_UNOPENED"
  | "READ_FOLDER_TOO_MANY"
  | "READ_FOLDER_UNLISTABLE"
  | "READ_UPLOAD_FAILED"
  | "READ_FILE_KEPT"
  | "READ_KEPT_IN_USE"
  | "READ_DAMAGED"
  | "READ_UNVOUCHED"
  | "READ_READS_DISAGREE"
  | "READ_DISC_NOT_HELD"
  | "READ_TITLE_NOT_SENT"
  | "READ_TITLE_NOT_MAPPED"
  | "READ_TITLE_ESTIMATE_TOO_LARGE"
  | "READ_TITLE_TOO_LARGE"
  | "READ_TITLE_UNNAMED"
  | "READ_TITLE_NO_FILE"
  | "READ_RANGES_NOT_READ"
  | "UNKNOWN";

/** How a file's upload from the worker to Scryer failed. */
export type OpticalUploadFaultKind =
  | "UPLOAD_REFUSED"
  | "UPLOAD_BUSY"
  | "UPLOAD_TIMED_OUT"
  | "UPLOAD_CONNECTION_FAILED"
  | "UPLOAD_SOURCE_UNREADABLE"
  | "UPLOAD_SOURCE_DAMAGED"
  | "UPLOAD_STOPPED"
  | "UPLOAD_WORKER_FAILED"
  | "UNKNOWN";

/** Why Scryer did not take a file; UNKNOWN is one the server cannot name. */
export type OpticalUploadRefusal =
  | "UPLOAD_STORE_FULL"
  | "UPLOAD_STORE_FAILED"
  | "UPLOAD_CHUNK_MISMATCH"
  | "UPLOAD_INCOMPLETE"
  | "UNKNOWN";

/** How an operation of the worker's system failed. */
export type OpticalIoFaultKind =
  | "IO_NOT_FOUND"
  | "IO_PERMISSION_DENIED"
  | "IO_BUSY"
  | "IO_DEVICE_ERROR"
  | "IO_COPY_PROTECTED"
  | "IO_DEVICE_NOT_READY"
  | "IO_DEVICE_GONE"
  | "IO_NO_MEDIA"
  | "IO_MEDIA_CHANGED"
  | "IO_INVALID_DATA"
  | "IO_INVALID_INPUT"
  | "IO_END_OF_FILE"
  | "IO_TOO_LARGE"
  | "IO_UNSUPPORTED"
  | "IO_TIMED_OUT"
  | "IO_INTERRUPTED"
  | "IO_OUT_OF_MEMORY"
  | "IO_OTHER"
  | "UNKNOWN";

/** A cause and its facts; a fact is null when it does not apply. */
export type OpticalReadCause = {
  kind: OpticalReadCauseKind;
  /** The path on the disc of the first file affected. */
  file: string | null;
  /** Long scalars, as the API sends them. */
  count: number | string | null;
  of: number | string | null;
  expectedBytes: number | string | null;
  actualBytes: number | string | null;
  message: number | string | null;
  error: number | string | null;
  exitStatus: number | null;
  /** How the worker's system failed at the file, or at the disc. */
  ioFault: OpticalIoFaultKind | null;
  uploadFault: OpticalUploadFaultKind | null;
  uploadStatus: number | null;
  uploadRefusal: OpticalUploadRefusal | null;
};

/** Whether an import still needs its disc in the drive. */
export type OpticalDiscRelease =
  "NEEDED" | "REMOVABLE" | "EJECTED" | "EJECT_FAILED";

/**
 * Where an import stands as a whole: it goes on by itself, some of it waits
 * for the operator, every chosen title not cancelled is in the library, or
 * it ended without any.
 */
export type OpticalImportProgressState =
  "RUNNING" | "NEEDS_YOU" | "DONE" | "ENDED";

/** Where one chosen title stands on its way from the disc to the library. */
export type OpticalTitleStage =
  | "WAITING_FOR_DISC"
  | "QUEUED"
  | "PAUSED"
  | "COPYING"
  | "ENCODING"
  | "JOINING"
  | "PLACING"
  | "PLACED"
  | "HELD"
  | "FAILED"
  | "CANCELLED";

/** An optical import as the Activity lists it. Its ids are not for display. */
export type OpticalImport = {
  id: string;
  driveId: string;
  workerId: string;
  discLabel: string | null;
  discType: OpticalDiscType | null;
  state: OpticalImportState;
  readPhase: OpticalReadPhase;
  selectionPhase: OpticalSelectionPhase;
  attentionCode: string | null;
  readersTried: {
    reader: OpticalReaderKind;
    endCode: string | null;
    /** What made it end so; null when the worker told nothing. */
    cause: OpticalReadCause | null;
    /**
     * Bytes it said it had read of those there were for it, as Long scalars;
     * both null when it did not start to read or that is not known.
     */
    readBytes: number | string | null;
    totalBytes: number | string | null;
  }[];
  /**
   * The worker's own words on a read that did not end well, untranslated;
   * null when it said nothing. For showing only.
   */
  readDetail: string | null;
  /** How far the read came over its attempts; null before one started. */
  readAttempts: OpticalReadAttempts | null;
  /** What ended the last read before any reader took part. */
  readCause: OpticalReadCause | null;
  /** The reader named for the next read; null reads in the default order. */
  readerChoice: OpticalReaderKind | null;
  /** The last read could not check the disc's hashes. Not a failure. */
  hashesUnverified: boolean;
  /**
   * Reading the disc again failed and the import went back to the read
   * before it. `attentionCode` and `readersTried` are about the one that
   * failed.
   */
  earlierReadKept: boolean;
  /** Whether the disc can leave the drive. */
  discRelease: OpticalDiscRelease;
  /** Why ejecting the disc after its read failed; null otherwise. */
  discEjectCode: OpticalEjectCode | null;
  /**
   * Long scalars, as the API sends them. `receivedBytes` counts towards
   * `totalBytes`: what the chosen titles take where only those are read, else
   * the disc's size.
   */
  totalBytes: number | string;
  receivedBytes: number | string;
  /** Bytes the worker's reader has read and will read; null when unknown. */
  readerReadBytes: number | string | null;
  readerTotalBytes: number | string | null;
  /** Whether that reader still reads the disc; null when unknown. */
  readerPhase: OpticalReaderPhase | null;
  /** What the last read copied, or the next one would. */
  copyMode: OpticalCopyMode;
  titleScan: OpticalTitleScan;
  /** Why the scan failed, as an `OPTICAL_*` code; null otherwise. */
  titleScanCode: string | null;
  /** Where its read leaves the disc's files. */
  discPlace: OpticalDiscPlace;
  /** Why the read sends the disc to Scryer; null when it does not. */
  discUploadReason: OpticalUploadReason | null;
  titleId: string | null;
  /** The library title's name; null until the read starts. */
  titleName: string | null;
  /** The library title's facet; null until the read starts. */
  titleFacet: "MOVIE" | "SERIES" | "ANIME" | null;
  /** The quality profile the read was started with; null until it starts. */
  qualityProfileName: string | null;
  /** What was answered ahead. */
  answers: OpticalImportAnswers;
  /** How far it has come, from its disc to the library. */
  progress: {
    state: OpticalImportProgressState;
    /** The chosen titles by stage, in order; a stage with none is left out. */
    stageCounts: { stage: OpticalTitleStage; count: number }[];
  };
  /** Whether the viewer may cancel it: its owner or an administrator. */
  viewerCanCancel: boolean;
  /** A start was asked for and waits for the scan of the disc's titles. */
  startWaiting: boolean;
  /** The import that already had this disc, which ended this one. */
  sameDiscImportId: string | null;
  expiresAt: string;
  updatedAt: string;
};

/**
 * What a draft says of one title: nobody decided, chosen, not imported by the
 * operator's word, or taken off the import.
 */
export type OpticalDraftTitleState =
  "UNDECIDED" | "CHOSEN" | "CLEARED" | "REMOVED";

/** Whether the operator said it or Scryer filled it in. */
export type OpticalDraftOrigin = "OPERATOR" | "SUGGESTED";

export type OpticalDraftTitle = {
  discTitleId: string;
  state: OpticalDraftTitleState;
  origin: OpticalDraftOrigin;
  /** The operator asked for it by name, off a menu or a list. */
  askedFor: boolean;
  /** Empty unless chosen, and for a film. */
  episodeIds: string[];
};

/** How one title is divided; no chapters keeps it whole. */
export type OpticalDraftPieces = {
  discTitleId: string;
  firstChapters: number[];
  lastChapter: number | null;
};

/** What was picked for an import so far, kept by the server. */
export type OpticalImportDraft = {
  titleId: string | null;
  titleName: string | null;
  titleFacet: "MOVIE" | "SERIES" | "ANIME" | null;
  qualityProfileId: string | null;
  titles: OpticalDraftTitle[];
  pieces: OpticalDraftPieces[];
};

/** One import with what was picked for it. */
export type OpticalImportDetail = OpticalImport & {
  draft: OpticalImportDraft;
};

export type OpticalDraftTitleInput = {
  discTitleId: string;
  state: OpticalDraftTitleState;
  episodeIds?: string[];
  /** Left out to keep what the draft has. */
  askedFor?: boolean;
};

const CAUSE_FIELDS = `kind file count of expectedBytes actualBytes message error exitStatus ioFault uploadFault uploadStatus uploadRefusal`;

const IMPORT_FIELDS = `
    id
    driveId
    workerId
    discLabel
    discType
    state
    readPhase
    selectionPhase
    attentionCode
    readAttempts { attempt mostAttempts finishedFiles totalFiles lastFailure retryAt }
    readersTried { reader endCode cause { ${CAUSE_FIELDS} } readBytes totalBytes }
    readDetail
    readCause { ${CAUSE_FIELDS} }
    readerChoice
    hashesUnverified
    earlierReadKept
    discRelease
    discEjectCode
    totalBytes
    receivedBytes
    readerReadBytes
    readerTotalBytes
    readerPhase
    copyMode
    titleScan
    titleScanCode
    discPlace
    discUploadReason
    titleId
    titleName
    titleFacet
    qualityProfileName
    answers { acceptUnvouched acceptUnvouchedDefault acceptedBy acceptedAt existingFiles }
    progress { state stageCounts { stage count } }
    viewerCanCancel
    startWaiting
    sameDiscImportId
    expiresAt
    updatedAt`;

const IMPORT_DETAIL_FIELDS = `${IMPORT_FIELDS}
    draft {
      titleId
      titleName
      titleFacet
      qualityProfileId
      titles { discTitleId state origin askedFor episodeIds }
      pieces { discTitleId firstChapters lastChapter }
    }`;

export const opticalImportsQuery = `query OpticalImports($first: Int, $after: String, $state: OpticalImportState) {
  opticalImports(first: $first, after: $after, state: $state) {
    items {${IMPORT_FIELDS}
    }
    endCursor
    hasNextPage
  }
}`;

// The open imports, to offer a drive's import where a disc is chosen. Read
// page by page: a drive can have several, of which at most one holds it.
export const opticalOpenImportsQuery = `query OpticalOpenImports($after: String) {
  opticalImports(first: 200, after: $after, state: OPEN) {
    items {
      id
      driveId
      state
      readPhase
      titleId
      discLabel
      viewerCanCancel
    }
    endCursor
    hasNextPage
  }
}`;

export const opticalImportQuery = `query OpticalImport($id: ID!) {
  opticalImport(id: $id) {${IMPORT_DETAIL_FIELDS}
  }
}`;

// Without a quality profile the server uses the draft's, else the one the
// title resolves to. What the read copies is the server's to decide, from the
// chosen titles; it lists the disc's titles by itself when it needs them, and
// `startWaiting` says so meanwhile.
export const startOpticalImportMutation = `mutation StartOpticalImport($importId: ID!, $titleId: ID!, $qualityProfileId: ID, $titles: [OpticalSelectedTitleInput!], $answers: OpticalImportAnswersInput) {
  startOpticalImport(importId: $importId, titleId: $titleId, qualityProfileId: $qualityProfileId, titles: $titles, answers: $answers) {${IMPORT_DETAIL_FIELDS}
  }
}`;

// Before a start or after it, until the import ends.
export const answerOpticalImportMutation = `mutation AnswerOpticalImport($importId: ID!, $answers: OpticalImportAnswersInput!) {
  answerOpticalImport(importId: $importId, answers: $answers) {${IMPORT_DETAIL_FIELDS}
  }
}`;

export const setOpticalImportTargetMutation = `mutation SetOpticalImportTarget($importId: ID!, $titleId: ID, $qualityProfileId: ID) {
  setOpticalImportTarget(importId: $importId, titleId: $titleId, qualityProfileId: $qualityProfileId) {${IMPORT_DETAIL_FIELDS}
  }
}`;

export const editOpticalImportTitlesMutation = `mutation EditOpticalImportTitles($importId: ID!, $origin: OpticalDraftOrigin!, $titles: [OpticalDraftTitleInput!]!) {
  editOpticalImportTitles(importId: $importId, origin: $origin, titles: $titles) {${IMPORT_DETAIL_FIELDS}
  }
}`;

export const setOpticalImportPiecesMutation = `mutation SetOpticalImportPieces($importId: ID!, $pieces: [OpticalTitlePiecesInput!]!) {
  setOpticalImportPieces(importId: $importId, pieces: $pieces) {${IMPORT_DETAIL_FIELDS}
  }
}`;

export const opticalDiscTitlesQuery = `query OpticalDiscTitles($importId: ID!, $first: Int, $after: String, $ids: [String!], $titleId: ID, $pieces: [OpticalTitlePiecesInput!]) {
  opticalDiscTitles(importId: $importId, first: $first, after: $after, ids: $ids, titleId: $titleId, pieces: $pieces) {
    holdReasonCode
    automaticTitleId
    titleCount
    titles {
      id
      durationSeconds
      chapterCount
      clipCount
      angleCount
      audioTracks { language codec layout }
      subtitleTracks { language }
      dolbyVision
      sameClipsAs
      sameClipsCopiedTitleId${OPTICAL_TITLE_PIECE_FIELDS}
      partCount
      playAll
      possiblePlayAll
    }
    endCursor
    hasNextPage
  }
}`;

export const opticalEpisodeSuggestionsQuery = `query OpticalEpisodeSuggestions($importId: ID!, $first: Int, $after: String, $titleId: ID) {
  opticalEpisodeSuggestions(importId: $importId, first: $first, after: $after, titleId: $titleId) {
    status
    menuText
    suggestions { titleId episodeId sources }
    endCursor
    hasNextPage
  }
}`;

export const cancelOpticalImportMutation = `mutation CancelOpticalImport($id: ID!) {
  cancelOpticalImport(id: $id) {${IMPORT_FIELDS}
  }
}`;

export const ejectOpticalDiscMutation = `mutation EjectOpticalDisc($driveId: ID!) {
  ejectOpticalDisc(driveId: $driveId)
}`;

export const opticalImportChangedSubscription = `subscription OpticalImportChanged {
  opticalImportChanged
}`;

/**
 * RECORDED: the operator added it and Scryer keeps its record. UNRECORDED: it
 * is in the key folder without a record, and is sent to no worker.
 */
export type OpticalKeyFileState = "RECORDED" | "UNRECORDED";

/** One of the operator's own disc key files. Its id is not for display. */
export type OpticalKeyFileRecord = {
  id: string;
  state: OpticalKeyFileState;
  /** Null, like `createdAt`, for a file without a record. */
  name: string | null;
  sizeBytes: number | null;
  createdAt: string | null;
  /** Connected workers that hold the file and use it. */
  heldBy: number;
};

const KEY_FILE_FIELDS = `
    id
    state
    name
    sizeBytes
    createdAt
    heldBy`;

export const opticalKeyFilesQuery = `query OpticalKeyFiles {
  opticalKeyFiles {${KEY_FILE_FIELDS}
  }
}`;

export const removeOpticalKeyFileMutation = `mutation RemoveOpticalKeyFile($id: ID!) {
  removeOpticalKeyFile(id: $id)
}`;

export type OpticalWorkerReading =
  "ON" | "OFF" | "NOT_UNDERSTOOD" | "DISCONNECTED";

/** Where a worker's MakeMKV registration comes from. */
export type OpticalReaderRegistration =
  "WORKER" | "SCRYER" | "UNREGISTERED" | "UNSUPPORTED" | "UNKNOWN";

/** One worker's disc reading: Scryer's switch and what the worker reports. */
export type OpticalWorker = {
  /** Not for display. */
  workerId: string;
  /** The worker's name; null for a worker Scryer has no record of. */
  name: string | null;
  /** Scryer's own worker. */
  own: boolean;
  enabled: boolean;
  reading: OpticalWorkerReading;
  /** Whether its ffmpeg does disc and menu work; null while not connected. */
  doesDiscAndMenuWork: boolean | null;
  readers: {
    kind: OpticalReaderKind;
    missing: "NONE" | "KEYS" | "REGISTRATION" | "EXECUTABLE" | "UNKNOWN";
    /** Null for a reader that needs no registration. */
    registration: OpticalReaderRegistration | null;
    /** The host's own registration is used; the worker's key is not. */
    keyUnused: boolean;
  }[];
};

/** Every connected worker's disc reading, each with its name. */
export const opticalWorkersQuery = `query OpticalWorkers {
  opticalWorkers {
    workerId
    name
    own
    enabled
    reading
    doesDiscAndMenuWork
    readers {
      kind
      missing
      registration
      keyUnused
    }
  }
}`;

export const setOpticalWorkerEnabledMutation = `mutation SetOpticalWorkerEnabled($workerId: ID!, $enabled: Boolean!) {
  setOpticalWorkerEnabled(workerId: $workerId, enabled: $enabled)
}`;

const opticalMenuPictureFields = `state rect { x y width height } url`;

export const opticalDiscMenuQuery = `query OpticalDiscMenu($importId: ID!) {
  opticalDiscMenu(importId: $importId) {
    status
    pages {
      number
      passesOn
      width
      height
      aspect
      background
      still { ${opticalMenuPictureFields} }
      buttons {
        number
        autoAction
        rect { x y width height }
        wordsArea { x y width height }
        pictures { ${opticalMenuPictureFields} }
        targets {
          kind
          number
          chapter
          audio
          subtitle
          angle
          computed
          resolved { kind titleIds chapter page playAll }
        }
        written
        edge
        dependsOn
      }
    }
    language
    origin
    fetchingAhead
    aheadFetchProgress { phase readBytes totalBytes }
    aheadFetch
    aheadFetchCause { ${CAUSE_FIELDS} }
    pagesOutcome {
      state
      failure
      cause { ${CAUSE_FIELDS} }
    }
  }
}`;

export type OpticalPreviewKind = "CHAPTER_FRAMES" | "SCRUB_STRIP" | "CLIP";

export type OpticalPreviewState = "WAITING" | "RUNNING" | "READY" | "FAILED";

export type OpticalPreview = {
  number: number;
  kind: OpticalPreviewKind;
  titleId: string;
  startMs: number | null;
  state: OpticalPreviewState;
  reasonCode: string | null;
  files: { index: number; url: string }[];
};

const opticalPreviewFields = `number kind titleId startMs state reasonCode files { index url }`;

/** Whether a title of an import's disc can be previewed, and why not. */
export type OpticalPreviewAvailability =
  | "AVAILABLE"
  | "NOT_COPIED_YET"
  | "READ_FAILED"
  | "SELECTED_TITLES_ONLY"
  | "DISC_ON_WORKER"
  | "IMPORT_ENDED";

export type OpticalTitlePreviewAvailability = {
  titleId: string;
  availability: OpticalPreviewAvailability;
};

/** The most titles one `opticalPreviewAvailability` query takes. */
export const PREVIEW_AVAILABILITY_TITLES = 200;

export const opticalPreviewAvailabilityQuery = `query OpticalPreviewAvailability($importId: ID!, $ids: [String!]!) {
  opticalPreviewAvailability(importId: $importId, ids: $ids) { titleId availability }
}`;

export const opticalPreviewsQuery = `query OpticalPreviews($importId: ID!) {
  opticalPreviews(importId: $importId) { ${opticalPreviewFields} }
}`;

export type OpticalPreviewRequestInput =
  | { chapterFrames: { titleId: string } }
  | { scrubStrip: { titleId: string } }
  | { clip: { titleId: string; startMs: number } };

export const requestOpticalPreviewMutation = `mutation RequestOpticalPreview($importId: ID!, $request: OpticalPreviewRequestInput!) {
  requestOpticalPreview(importId: $importId, request: $request) { ${opticalPreviewFields} }
}`;

export type OpticalEarlyPreviewsState =
  "COMPLETE" | "PARTIAL" | "FAILED" | "UNKNOWN";

/** Why stills taken before the read are missing, one or all of them. */
export type OpticalEarlyPreviewCause =
  | "STOPPED"
  | "NOT_SUPPORTED"
  | "NO_REGISTRATION"
  | "LIBRARY_MISSING"
  | "LIBRARY_NOT_LOADED"
  | "DISC_NOT_OPENED"
  | "DISC_UNREADABLE"
  | "DISC_CHANGED"
  | "DRIVE_BUSY"
  | "NO_TITLES"
  | "TITLE_LIMIT"
  | "SCRAMBLED"
  | "NO_ACCESS_POINT"
  | "CLIP_NOT_FOUND"
  | "CLIP_UNREADABLE"
  | "DECRYPT_FAILED"
  | "NOT_DECODED"
  | "TOO_LARGE"
  | "NO_ROOM"
  | "TIMED_OUT"
  | "HELPER_FAILED"
  | "UPLOAD_FAILED"
  | "UNKNOWN";

export type OpticalEarlyStill = {
  sample: number;
  /** A Long scalar, as the API sends it. */
  atMs: number | string;
  chapter: number | null;
  /** Of this server, fetched with the session like every preview file. */
  url: string;
};

/** The stills taken of a disc's titles before its read. */
export type OpticalEarlyPreviews = {
  running: boolean;
  /** Null while none ended. */
  state: OpticalEarlyPreviewsState | null;
  cause: OpticalEarlyPreviewCause | null;
  titles: {
    discTitleId: string;
    stills: OpticalEarlyStill[];
    missing: { sample: number; cause: OpticalEarlyPreviewCause }[];
  }[];
};

export const opticalEarlyPreviewsQuery = `query OpticalEarlyPreviews($importId: ID!) {
  opticalEarlyPreviews(importId: $importId) {
    running
    state
    cause
    titles {
      discTitleId
      stills { sample atMs chapter url }
      missing { sample cause }
    }
  }
}`;

/** A short-lived ticket a `<video>` element opens one preview file with. */
export type OpticalPreviewTicket = { ticket: string; expiresAt: string };

export const requestOpticalPreviewTicketMutation = `mutation RequestOpticalPreviewTicket($importId: ID!, $number: Int!, $index: Int!) {
  requestOpticalPreviewTicket(importId: $importId, number: $number, index: $index) { ticket expiresAt }
}`;

/** How far one chosen title of a read disc has come. */
export type OpticalImportTitleState =
  "PENDING" | "RUNNING" | "PLACED" | "HELD" | "FAILED" | "CANCELLED";

/** What the checks of a disc read make of one title. */
export type OpticalTitleVerdict =
  "VOUCHED" | "DAMAGED" | "NOT_DESCRAMBLED" | "INCOMPLETE" | "INCONCLUSIVE";

/** One title chosen from a read disc. Its ids are not for display. */
export type OpticalImportTitle = {
  discTitleId: string;
  episodeIds: string[];
  state: OpticalImportTitleState;
  reasonCode: string | null;
  /** The facts beside `reasonCode`: fact name to a string or a list. */
  reasonFacts: Record<string, unknown> | null;
  /** What was found of its bytes; null when nobody looked at them. */
  evidence: {
    verdict: OpticalTitleVerdict;
    /** Long scalars, as the API sends them. */
    badSectors: number | string;
    firstFault: {
      firstFile: string | null;
      firstSector: number | string;
    } | null;
  } | null;
  /** Where it stands, and how far its copy has come while one runs. */
  progress: {
    stage: OpticalTitleStage;
    /** Long scalars, as the API sends them. */
    copy: {
      done: number | string | null;
      total: number | string | null;
    } | null;
  };
};

export const opticalImportTitlesQuery = `query OpticalImportTitles($importId: ID!) {
  opticalImportTitles(importId: $importId) {
    discTitleId
    episodeIds
    state
    reasonCode
    reasonFacts
    evidence { verdict badSectors firstFault { firstFile firstSector } }
    progress { stage copy { done total } }
  }
}`;

export type OpticalSelectedTitleInput = {
  discTitleId: string;
  episodeIds?: string[];
};

export const confirmOpticalImportMutation = `mutation ConfirmOpticalImport($importId: ID!, $titles: [OpticalSelectedTitleInput!]!, $answers: OpticalImportAnswersInput) {
  confirmOpticalImport(importId: $importId, titles: $titles, answers: $answers) {
    id
  }
}`;

export const acceptOpticalReadMutation = `mutation AcceptOpticalRead($importId: ID!, $discTitleId: ID) {
  acceptOpticalRead(importId: $importId, discTitleId: $discTitleId) {
    id
  }
}`;

export const retryOpticalTitlesMutation = `mutation RetryOpticalTitles($importId: ID!, $discTitleId: ID) {
  retryOpticalTitles(importId: $importId, discTitleId: $discTitleId) {
    id
  }
}`;
