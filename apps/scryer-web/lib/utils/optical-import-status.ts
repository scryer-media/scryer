import type { Translate } from "@/components/root/types";
import { formatByteCount } from "./byte-size.ts";
import { opticalReasonMessage } from "./optical-error-message.ts";

/** Whether an optical import is still live. */
export type OpticalImportState =
  "OPEN" | "COMPLETED" | "CANCELLED" | "EXPIRED" | "FAILED";

/** Where the disc's read stands. */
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

/** Whether the operator has confirmed which titles to import. */
export type OpticalSelectionPhase = "AWAITING" | "CONFIRMED";

/** Where one selected disc title stands after the read. */
export type OpticalTitleState =
  "PENDING" | "RUNNING" | "PLACED" | "HELD" | "FAILED" | "CANCELLED";

export type OpticalReaderKind = "FREE_MKV" | "MAKE_MKV";

/** The facts of an import that its status is shown from. */
export type OpticalImportFacts = {
  state: OpticalImportState;
  readPhase: OpticalReadPhase;
  selectionPhase: OpticalSelectionPhase;
  attentionCode: string | null;
  totalBytes: number;
  receivedBytes: number;
  /** The readers already tried on this disc. */
  readersTried: readonly OpticalReaderKind[];
  /** Whether the drive's worker has MakeMKV ready to read with. */
  makemkvReady: boolean;
  titleStates: readonly OpticalTitleState[];
};

export type OpticalStatusTone =
  "info" | "warning" | "success" | "danger" | "accent" | "neutral";

export type OpticalImportStatus =
  | "inspecting"
  | "inspectionFailed"
  | "inspected"
  | "queued"
  | "reading"
  | "heldForDisc"
  | "waitingForWorker"
  | "readFailed"
  | "awaitingSelection"
  | "importing"
  | "titleFailed"
  | "completed"
  | "cancelled"
  | "expired"
  | "failed";

/** The one action offered beside an import's status. */
export type OpticalImportAction =
  "VIEW" | "REVIEW" | "TRY_MAKEMKV" | "RETRY" | null;

export type OpticalImportPresentation = {
  status: OpticalImportStatus;
  /** The translation key of the status. */
  labelKey: string;
  tone: OpticalStatusTone;
  action: OpticalImportAction;
  /** The attention code, when the import carries one. */
  attentionCode: string | null;
};

const STATUS_TONE: Record<OpticalImportStatus, OpticalStatusTone> = {
  inspecting: "info",
  inspectionFailed: "danger",
  inspected: "accent",
  queued: "warning",
  reading: "info",
  heldForDisc: "warning",
  waitingForWorker: "warning",
  readFailed: "danger",
  awaitingSelection: "accent",
  importing: "info",
  titleFailed: "danger",
  completed: "success",
  cancelled: "neutral",
  expired: "neutral",
  failed: "danger",
};

function present(
  status: OpticalImportStatus,
  action: OpticalImportAction,
  facts: Pick<OpticalImportFacts, "attentionCode">,
): OpticalImportPresentation {
  return {
    status,
    labelKey: `optical.status.${status}`,
    tone: STATUS_TONE[status],
    action,
    attentionCode: facts.attentionCode,
  };
}

/** The status after the read, from the selected titles' own states. */
function afterRead(facts: OpticalImportFacts): OpticalImportPresentation {
  if (facts.selectionPhase === "AWAITING") {
    return present("awaitingSelection", "REVIEW", facts);
  }
  const states = facts.titleStates;
  if (states.some((state) => state === "FAILED" || state === "HELD")) {
    return present("titleFailed", "RETRY", facts);
  }
  if (states.length > 0 && states.every((state) => state === "PLACED")) {
    return present("completed", "VIEW", facts);
  }
  return present("importing", "VIEW", facts);
}

/**
 * One status for an import, its tone, and the one action offered: a disc to
 * review while it is inspected or read, MakeMKV when FreeMKV failed and
 * MakeMKV is ready but untried, Retry for anything else that failed.
 */
export function opticalImportPresentation(
  facts: OpticalImportFacts,
): OpticalImportPresentation {
  switch (facts.state) {
    case "COMPLETED":
      return present("completed", "VIEW", facts);
    case "CANCELLED":
      return present("cancelled", null, facts);
    case "EXPIRED":
      return present("expired", null, facts);
    case "FAILED":
      return present("failed", "VIEW", facts);
    case "OPEN":
      break;
  }
  const reviewWhileReading =
    facts.selectionPhase === "AWAITING" ? "REVIEW" : "VIEW";
  switch (facts.readPhase) {
    case "NAVIGATING":
      return present("inspecting", null, facts);
    case "NAVIGATION_FAILED":
      return present("inspectionFailed", "RETRY", facts);
    case "NONE":
      return present("inspected", "REVIEW", facts);
    case "QUEUED":
      return present("queued", reviewWhileReading, facts);
    case "READING":
      return present("reading", reviewWhileReading, facts);
    case "HELD_FOR_DISC":
      return present("heldForDisc", reviewWhileReading, facts);
    case "WAITING_FOR_WORKER":
      return present("waitingForWorker", reviewWhileReading, facts);
    case "FAILED": {
      const makemkvLeft =
        facts.makemkvReady && !facts.readersTried.includes("MAKE_MKV");
      return present(
        "readFailed",
        makemkvLeft ? "TRY_MAKEMKV" : "RETRY",
        facts,
      );
    }
    case "READY":
      return afterRead(facts);
  }
}

export type OpticalReadProgress = {
  /** Read so far, 0 to 1; null while the disc's size is unknown. */
  fraction: number | null;
  receivedBytes: number;
  totalBytes: number | null;
};

/** How far the read has come, while it runs. Null when no read is running. */
export function opticalReadProgress(
  facts: Pick<
    OpticalImportFacts,
    "state" | "readPhase" | "totalBytes" | "receivedBytes"
  >,
): OpticalReadProgress | null {
  if (facts.state !== "OPEN" || facts.readPhase !== "READING") return null;
  const received = Math.max(facts.receivedBytes, 0);
  if (facts.totalBytes <= 0) {
    return { fraction: null, receivedBytes: received, totalBytes: null };
  }
  return {
    fraction: Math.min(received / facts.totalBytes, 1),
    receivedBytes: received,
    totalBytes: facts.totalBytes,
  };
}

/** The progress line: bytes read of the disc's size, or so far. */
export function opticalReadProgressLabel(
  progress: OpticalReadProgress,
  t: Translate,
): string {
  const received = formatByteCount(progress.receivedBytes);
  return progress.totalBytes === null
    ? t("optical.progress.readSoFar", { received })
    : t("optical.progress.readOf", {
        received,
        total: formatByteCount(progress.totalBytes),
      });
}

/**
 * The attention text for an import's stored code, in the viewer's language;
 * a code this client does not know gets the general attention text.
 */
export function opticalAttentionMessage(
  code: string | null,
  t: Translate,
): string | null {
  if (!code) return null;
  return opticalReasonMessage(code, t) ?? t("optical.status.attentionUnknown");
}
