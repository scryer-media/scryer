import {
  TRANSCODE_WORKER_FIELDS,
  TRANSCODE_WORKER_SCHEDULE_FIELDS,
  type TranscodeExecutorThreads,
  type TranscodeWorker,
  type TranscodeWorkerSchedule,
} from "@/lib/graphql/transcoding";

/**
 * An SSH transcode host: a machine Scryer reaches over an SSH tunnel proxy
 * and starts its worker on.
 */
export type TranscodeSshHost = {
  id: string;
  name: string;
  proxyConfigId: string;
  /** Null when the proxy configuration is gone or is not an SSH tunnel. */
  proxyName: string | null;
  proxyEnabled: boolean;
  ffmpegPath: string;
  workerPath: string;
  scratchDir: string;
  isEnabled: boolean;
  createdAt: string;
  updatedAt: string;
  cpuThreads: TranscodeExecutorThreads;
  /** When its worker may run jobs; there before the worker first starts. */
  schedule: TranscodeWorkerSchedule;
  /** The worker Scryer started on the host, once it has started there. */
  worker: TranscodeWorker | null;
  /** Why the worker last ended with a failure, as a stable code. */
  workerExitReason: string | null;
  /** That failure's sentence, shown only for a code this client lacks. */
  workerExitMessage: string | null;
  /** When Scryer starts the worker again, while it waits to. */
  workerStartingAgainAt: string | null;
};

export type TranscodeSshHostSettingsInput = {
  name: string;
  proxyConfigId: string;
  ffmpegPath: string | null;
  workerPath: string;
  scratchDir: string;
  isEnabled: boolean;
};

const SSH_HOST_FIELDS = `
    id
    name
    proxyConfigId
    proxyName
    proxyEnabled
    ffmpegPath
    workerPath
    scratchDir
    isEnabled
    createdAt
    updatedAt
    cpuThreads { mode count }${TRANSCODE_WORKER_SCHEDULE_FIELDS}
    worker {${TRANSCODE_WORKER_FIELDS}
    }
    workerExitReason
    workerExitMessage
    workerStartingAgainAt`;

export const transcodeSshHostsQuery = `query TranscodeSshHosts {
  transcodeSshHosts {${SSH_HOST_FIELDS}
  }
}`;

export const createTranscodeSshHostMutation = `mutation CreateTranscodeSshHost($input: TranscodeSshHostSettingsInput!) {
  createTranscodeSshHost(input: $input) {${SSH_HOST_FIELDS}
  }
}`;

export const updateTranscodeSshHostMutation = `mutation UpdateTranscodeSshHost($id: ID!, $input: TranscodeSshHostSettingsInput!) {
  updateTranscodeSshHost(id: $id, input: $input) {${SSH_HOST_FIELDS}
  }
}`;

export const setTranscodeSshHostEnabledMutation = `mutation SetTranscodeSshHostEnabled($id: ID!, $enabled: Boolean!) {
  setTranscodeSshHostEnabled(id: $id, enabled: $enabled) {${SSH_HOST_FIELDS}
  }
}`;

export const resetTranscodeSshHostWorkerKeyMutation = `mutation ResetTranscodeSshHostWorkerKey($id: ID!) {
  resetTranscodeSshHostWorkerKey(id: $id)
}`;

export const removeTranscodeSshHostMutation = `mutation RemoveTranscodeSshHost($id: ID!) {
  removeTranscodeSshHost(id: $id)
}`;
