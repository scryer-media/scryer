/** The optical import settings, all saved together. */
export type OpticalSettings = {
  enabled: boolean;
  autoFallback: boolean;
  ejectAfterRead: boolean;
  localWorkerEnabled: boolean;
  /** Device paths Scryer's own worker is limited to; empty for every drive. */
  localWorkerDrives: string[];
  freemkvKeydbPath: string | null;
  makemkvPath: string | null;
  makemkvRegistered: boolean;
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
    ejectAfterRead
    localWorkerEnabled
    localWorkerDrives
    freemkvKeydbPath
    makemkvPath
    makemkvRegistered`;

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
