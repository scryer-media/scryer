/** The optical import settings, all saved together. */
export type OpticalSettings = {
  enabled: boolean;
  autoFallback: boolean;
  ejectAfterRead: boolean;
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

export const startOpticalImportMutation = `mutation StartOpticalImport($importId: ID!, $titleId: ID!) {
  startOpticalImport(importId: $importId, titleId: $titleId)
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
  /** Long scalars, as the API sends them. */
  totalBytes: number | string;
  receivedBytes: number | string;
  titleId: string | null;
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
    totalBytes
    receivedBytes
    titleId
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

export const opticalImportQuery = `query OpticalImport($id: ID!) {
  opticalImport(id: $id) {${IMPORT_FIELDS}
  }
}`;

export const opticalDiscTitlesQuery = `query OpticalDiscTitles($importId: ID!, $first: Int, $after: String) {
  opticalDiscTitles(importId: $importId, first: $first, after: $after) {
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
    }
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

/** One worker's disc reading: Scryer's switch and what the worker reports. */
export type OpticalWorker = {
  enabled: boolean;
  reading: OpticalWorkerReading;
  readers: {
    kind: OpticalReaderKind;
    missing: "NONE" | "KEYS" | "REGISTRATION" | "EXECUTABLE" | "UNKNOWN";
  }[];
};

export const opticalWorkerQuery = `query OpticalWorker($workerId: ID!) {
  opticalWorker(workerId: $workerId) {
    enabled
    reading
    readers {
      kind
      missing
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
          resolved { kind titleIds chapter page }
        }
      }
    }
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
