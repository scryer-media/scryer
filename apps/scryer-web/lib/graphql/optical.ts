/** The optical import settings, all saved together. */
export type OpticalSettings = {
  enabled: boolean;
  autoFallback: boolean;
  ejectAfterRead: boolean;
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

/** An optical drive on a connected worker. Its ids are not for display. */
export type OpticalDrive = {
  id: string;
  workerId: string;
  workerName: string;
  state: OpticalDriveState;
  formats: OpticalDiscFormat[];
  label: string | null;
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
  setOpticalMakemkvKey(registrationKey: $registrationKey) {
    makemkvKeySet
  }
}`;

export const removeOpticalMakemkvKeyMutation = `mutation RemoveOpticalMakemkvKey {
  removeOpticalMakemkvKey {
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

// The quality profile is the one the title resolves to on the server.
export const startOpticalImportMutation = `mutation StartOpticalImport($importId: ID!, $titleId: ID!) {
  startOpticalImport(importId: $importId, titleId: $titleId)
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
  | "FAILED";

export type OpticalSelectionPhase = "AWAITING" | "CONFIRMED";

export type OpticalReaderKind = "FREE_MKV" | "MAKE_MKV";

/** The kind of disc an import holds. */
export type OpticalDiscType = "BLU_RAY" | "UHD" | "DVD";

/** Whether an import still needs its disc in the drive. */
export type OpticalDiscRelease =
  "NEEDED" | "REMOVABLE" | "EJECTED" | "EJECT_FAILED";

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
  readersTried: { reader: OpticalReaderKind; endCode: string | null }[];
  /** The reader named for the next read; null reads in the default order. */
  readerChoice: OpticalReaderKind | null;
  /** The last read could not check the disc's hashes. Not a failure. */
  hashesUnverified: boolean;
  /** Whether the disc can leave the drive. */
  discRelease: OpticalDiscRelease;
  /** Why ejecting the disc after its read failed; null otherwise. */
  discEjectCode: string | null;
  /** Long scalars, as the API sends them. */
  totalBytes: number | string;
  receivedBytes: number | string;
  /** Bytes the worker's reader has read and will read; null when unknown. */
  readerReadBytes: number | string | null;
  readerTotalBytes: number | string | null;
  titleId: string | null;
  /** The library title's name; null until the read starts. */
  titleName: string | null;
  /** The library title's facet; null until the read starts. */
  titleFacet: "MOVIE" | "SERIES" | "ANIME" | null;
  /** The quality profile the read was started with; null until it starts. */
  qualityProfileName: string | null;
  /** Whether the viewer may cancel it: its owner or an administrator. */
  viewerCanCancel: boolean;
  expiresAt: string;
  updatedAt: string;
};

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
    readersTried { reader endCode }
    readerChoice
    hashesUnverified
    discRelease
    discEjectCode
    totalBytes
    receivedBytes
    readerReadBytes
    readerTotalBytes
    titleId
    titleName
    titleFacet
    qualityProfileName
    viewerCanCancel
    expiresAt
    updatedAt`;

export const opticalImportsQuery = `query OpticalImports($first: Int, $after: String, $state: OpticalImportState) {
  opticalImports(first: $first, after: $after, state: $state) {
    items {${IMPORT_FIELDS}
    }
    endCursor
    hasNextPage
  }
}`;

// The open imports, to offer a drive's import where a disc is chosen. A
// drive holds at most one open import.
export const opticalOpenImportsQuery = `query OpticalOpenImports {
  opticalImports(first: 200, state: OPEN) {
    items {
      id
      driveId
      state
    }
  }
}`;

export const opticalImportQuery = `query OpticalImport($id: ID!) {
  opticalImport(id: $id) {${IMPORT_FIELDS}
  }
}`;

export const opticalDiscTitlesQuery = `query OpticalDiscTitles($importId: ID!, $first: Int, $after: String, $ids: [String!]) {
  opticalDiscTitles(importId: $importId, first: $first, after: $after, ids: $ids) {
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
      sameClipsCopiedTitleId
      partOf { titleId item }
      partCount
      playAll
    }
    endCursor
    hasNextPage
  }
}`;

export const opticalEpisodeSuggestionsQuery = `query OpticalEpisodeSuggestions($importId: ID!, $first: Int, $after: String) {
  opticalEpisodeSuggestions(importId: $importId, first: $first, after: $after) {
    status
    suggestions { titleId episodeId }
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

/** One of the operator's own disc key files. Its id is not for display. */
export type OpticalKeyFileRecord = {
  id: string;
  name: string;
  sizeBytes: number;
  createdAt: string;
  /** Connected workers that hold the file and use it. */
  heldBy: number;
};

const KEY_FILE_FIELDS = `
    id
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
  readers: {
    kind: OpticalReaderKind;
    missing: "NONE" | "KEYS" | "REGISTRATION" | "EXECUTABLE" | "UNKNOWN";
    /** Null for a reader that needs no registration. */
    registration: OpticalReaderRegistration | null;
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
    readers {
      kind
      missing
      registration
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
      hasBackground
      composites { ${opticalMenuPictureFields} }
      buttons {
        number
        autoAction
        rect { x y width height }
        pictures { ${opticalMenuPictureFields} }
        targets {
          kind
          number
          chapter
          computed
          resolved { kind titleIds chapter page playAll }
        }
      }
    }
    language
  }
}`;

export type OpticalPreviewKind =
  "BACKGROUND" | "CHAPTER_FRAMES" | "SCRUB_STRIP" | "CLIP";

export type OpticalPreviewState = "WAITING" | "RUNNING" | "READY" | "FAILED";

export type OpticalPreview = {
  number: number;
  kind: OpticalPreviewKind;
  page: number | null;
  titleId: string | null;
  startMs: number | null;
  state: OpticalPreviewState;
  reasonCode: string | null;
  files: { index: number; url: string }[];
};

const opticalPreviewFields = `number kind page titleId startMs state reasonCode files { index url }`;

export const opticalPreviewsQuery = `query OpticalPreviews($importId: ID!) {
  opticalPreviews(importId: $importId) { ${opticalPreviewFields} }
}`;

export type OpticalPreviewRequestInput =
  | { background: { page: number } }
  | { chapterFrames: { titleId: string } }
  | { scrubStrip: { titleId: string } }
  | { clip: { titleId: string; startMs: number } };

export const requestOpticalPreviewMutation = `mutation RequestOpticalPreview($importId: ID!, $request: OpticalPreviewRequestInput!) {
  requestOpticalPreview(importId: $importId, request: $request) { ${opticalPreviewFields} }
}`;

/** A short-lived ticket a `<video>` element opens one preview file with. */
export type OpticalPreviewTicket = { ticket: string; expiresAt: string };

export const requestOpticalPreviewTicketMutation = `mutation RequestOpticalPreviewTicket($importId: ID!, $number: Int!, $index: Int!) {
  requestOpticalPreviewTicket(importId: $importId, number: $number, index: $index) { ticket expiresAt }
}`;

/** How far one chosen title of a read disc has come. */
export type OpticalImportTitleState =
  "PENDING" | "RUNNING" | "PLACED" | "HELD" | "FAILED" | "CANCELLED";

/** One title chosen from a read disc. Its ids are not for display. */
export type OpticalImportTitle = {
  discTitleId: string;
  episodeIds: string[];
  state: OpticalImportTitleState;
  reasonCode: string | null;
  /** The facts beside `reasonCode`: fact name to a string or a list. */
  reasonFacts: Record<string, unknown> | null;
};

export const opticalImportTitlesQuery = `query OpticalImportTitles($importId: ID!) {
  opticalImportTitles(importId: $importId) {
    discTitleId
    episodeIds
    state
    reasonCode
    reasonFacts
  }
}`;

/** How far one copying title has come, as its copy last reported it. */
export type OpticalImportTitleProgress = {
  discTitleId: string;
  progress: {
    /** Long scalars, as the API sends them. */
    done: number | string | null;
    total: number | string | null;
    unit: string | null;
    estimatedFinishAt: string | null;
  };
};

export const opticalImportTitleProgressQuery = `query OpticalImportTitleProgress($importId: ID!) {
  opticalImportTitleProgress(importId: $importId) {
    discTitleId
    progress { done total unit estimatedFinishAt }
  }
}`;

export type OpticalSelectedTitleInput = {
  discTitleId: string;
  episodeIds?: string[];
};

export const confirmOpticalImportMutation = `mutation ConfirmOpticalImport($importId: ID!, $titles: [OpticalSelectedTitleInput!]!) {
  confirmOpticalImport(importId: $importId, titles: $titles) {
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
