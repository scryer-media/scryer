import type {
  TranscodeWorkerLink,
  TranscodeWorkerLinkFailure,
} from "@/lib/graphql/transcoding";

export type WorkerLinkNotice = {
  kind: "info" | "problem";
  key: string;
  values?: { port: number };
};

const FAILED_KEY = "transcoding.link.failed";

const FAILURE_KEYS: Record<TranscodeWorkerLinkFailure, string> = {
  PORT_IN_USE: "transcoding.link.portInUse",
  SETTING_INVALID: "transcoding.link.settingInvalid",
  NOT_PERMITTED: FAILED_KEY,
  ADDRESS_UNAVAILABLE: FAILED_KEY,
  IDENTITY_UNAVAILABLE: FAILED_KEY,
  NOT_OPENED: FAILED_KEY,
  STOPPED: "transcoding.link.stopped",
};

/** What to say about the listener workers connect to; null while it is off. */
export function workerLinkNotice(
  link: TranscodeWorkerLink,
): WorkerLinkNotice | null {
  const values = link.port === null ? undefined : { port: link.port };
  switch (link.state) {
    case "OFF":
      return null;
    case "LISTENING":
      return values
        ? { kind: "info", key: "transcoding.link.listening", values }
        : null;
    case "FAILED": {
      const key = (link.failure && FAILURE_KEYS[link.failure]) ?? FAILED_KEY;
      return key === FAILURE_KEYS.PORT_IN_USE && !values
        ? { kind: "problem", key: FAILED_KEY }
        : { kind: "problem", key, values };
    }
  }
}
