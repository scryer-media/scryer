import type {
  DeletePreview,
  StopMonitoringDefault,
} from "@/lib/types/delete-preview";
import type { Facet } from "@/lib/types/titles";

/** The columns the server sorts the Files page by. */
export type LibraryFileSort =
  "TITLE" | "SIZE" | "QUALITY" | "RELEASE_GROUP" | "ADDED";

export type LibraryFileSortDirection = "ASC" | "DESC";

export type MediaFileRole = "PRIMARY" | "ADDITIONAL";

/** One media file of a library, with the title and episode it belongs to. */
export type LibraryMediaFile = {
  id: string;
  titleId: string;
  titleName: string;
  titleYear: number | null;
  libraryId: string;
  facet: Facet;
  episodeId: string | null;
  seasonNumber: string | null;
  episodeNumber: string | null;
  episodeTitle: string | null;
  /** How many episodes the file covers; the numbers above are the lowest. */
  episodeCount: number;
  role: MediaFileRole;
  filePath: string;
  sizeBytes: number;
  qualityLabel: string | null;
  releaseGroup: string | null;
  audioLanguages: string[];
  videoCodec: string | null;
  videoWidth: number | null;
  videoHeight: number | null;
  videoHdrFormat: string | null;
  audioCodec: string | null;
  audioChannels: number | null;
  createdAt: string;
};

/** The count and size of every file a set of filters keeps. */
export type LibraryMediaFilesTotals = {
  totalCount: number;
  totalSizeBytes: number;
};

export type LibraryMediaFilesPage = LibraryMediaFilesTotals & {
  items: LibraryMediaFile[];
};

export type LibraryMediaFilesVariables = {
  facet: Facet;
  libraryIds: string[] | null;
  titleId: string | null;
  seasonNumber: number | null;
  search: string | null;
  qualityLabels: string[] | null;
  releaseGroups: string[] | null;
  roles: MediaFileRole[] | null;
  unassignedOnly: boolean;
  sort: LibraryFileSort;
  direction: LibraryFileSortDirection;
  limit: number;
  offset: number;
};

export type LibraryMediaFileFilterOptions = {
  qualityLabels: string[];
  releaseGroups: string[];
};

/** The title the Files page is narrowed to, with what its season filter needs. */
export type LibraryFilesTitle = {
  id: string;
  libraryId: string;
  name: string;
  year: number | null;
  collections: { collectionIndex: string }[];
};

/** Why a bulk delete leaves one of the requested files alone. */
export type DeleteMediaFileExclusionReason =
  | "MEDIA_FILE_DELETE_NOT_FOUND"
  | "MEDIA_FILE_DELETE_PERMISSION_DENIED"
  | "MEDIA_FILE_DELETE_SHARED_WITH_ANOTHER_TITLE"
  | "MEDIA_FILE_DELETE_TITLE_FOLDER_UNKNOWN"
  | "MEDIA_FILE_DELETE_OUTSIDE_TITLE_FOLDER"
  | "MEDIA_FILE_DELETE_OUTSIDE_LIBRARY_ROOTS"
  | "MEDIA_FILE_DELETE_LIBRARY_ROOT_UNAVAILABLE"
  | "MEDIA_FILE_DELETE_RECYCLE_BIN_DISABLED"
  | "MEDIA_FILE_DELETE_PREVIEW_FAILED";

export type DeleteMediaFilePreviewItem = {
  fileId: string;
  /** Null when the file is part of the delete. */
  exclusionReason: DeleteMediaFileExclusionReason | null;
};

export type DeleteMediaFilesPreview = {
  preview: DeletePreview;
  items: DeleteMediaFilePreviewItem[];
  fileCount: number;
  failedCount: number;
  stopMonitoringDefault: StopMonitoringDefault;
};

export type ExcludedMediaFile = {
  fileId: string;
  reason: DeleteMediaFileExclusionReason;
};

/** `jobRun` stays unread until `normalizeJobRun` checks it. */
export type DeleteMediaFilesResult = {
  jobRun: unknown;
  acceptedFileIds: string[];
  excludedFiles: ExcludedMediaFile[];
};
