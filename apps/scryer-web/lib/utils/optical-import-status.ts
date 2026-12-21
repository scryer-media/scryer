import type { Translate } from "@/components/root/types";
import { formatByteCount } from "./byte-size.ts";
import { opticalReasonMessage } from "./optical-error-message.ts";
import type {
  OpticalImport,
  OpticalImportState,
  OpticalReaderKind,
  OpticalReadPhase,
  OpticalSelectionPhase,
} from "../graphql/optical.ts";

export type {
  OpticalImportState,
  OpticalReaderKind,
  OpticalReadPhase,
  OpticalSelectionPhase,
};

/** Where one selected disc title stands after the read. */
export type OpticalTitleState =
  "PENDING" | "RUNNING" | "PLACED" | "HELD" | "FAILED" | "CANCELLED";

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

/**
 * What to say of an open import's disc once its read ended: it can be
 * removed, was ejected, or was not ejected and why. Null while the import
 * still needs it or is closed.
 */
export function opticalDiscReleaseMessage(
  row: Pick<OpticalImport, "state" | "discRelease" | "discEjectCode">,
  t: Translate,
): string | null {
  if (row.state !== "OPEN") return null;
  switch (row.discRelease) {
    case "NEEDED":
      return null;
    case "REMOVABLE":
      return t("optical.disc.removable");
    case "EJECTED":
      return t("optical.disc.ejected");
    case "EJECT_FAILED":
      return t("optical.disc.ejectFailed", {
        reason:
          opticalAttentionMessage(row.discEjectCode, t) ??
          t("optical.refusal.ejectFailed"),
      });
  }
}

/** A Long the API sent, as a number of bytes. */
function byteCount(value: number | string): number {
  const bytes = typeof value === "number" ? value : Number(value);
  return Number.isFinite(bytes) && bytes > 0 ? bytes : 0;
}

/**
 * The facts of an import as the API serves it. Title states and whether the
 * worker has MakeMKV ready are not served for an import yet, so they read as
 * none.
 */
export function opticalImportFacts(
  row: Pick<
    OpticalImport,
    | "state"
    | "readPhase"
    | "selectionPhase"
    | "attentionCode"
    | "totalBytes"
    | "receivedBytes"
    | "readersTried"
  >,
): OpticalImportFacts {
  return {
    state: row.state,
    readPhase: row.readPhase,
    selectionPhase: row.selectionPhase,
    attentionCode: row.attentionCode,
    totalBytes: byteCount(row.totalBytes),
    receivedBytes: byteCount(row.receivedBytes),
    readersTried: row.readersTried.map((tried) => tried.reader),
    makemkvReady: false,
    titleStates: [],
  };
}

/**
 * Whether the viewer can cancel an import: it is still open, and the server
 * says the viewer is its owner or an administrator.
 */
export function opticalImportCanCancel(
  row: Pick<OpticalImport, "state" | "viewerCanCancel">,
) {
  return row.state === "OPEN" && row.viewerCanCancel;
}

/**
 * Whether an import is inspected and waits for the library title its read
 * starts for.
 */
export function opticalImportAwaitsStart(
  row: Pick<OpticalImport, "state" | "readPhase" | "titleId">,
): boolean {
  return (
    row.state === "OPEN" && row.readPhase === "NONE" && row.titleId === null
  );
}

/**
 * Whether the disc's titles are mapped to episodes: a series or anime
 * title's. A film's disc gives one title to the film.
 */
export function opticalImportMapsEpisodes(facet: string | null): boolean {
  return facet !== null && facet !== "MOVIE";
}

/**
 * Whether an `opticalImportChanged` ring concerns the import `importId`. A
 * ring that does not say which import it is about counts as concerning it.
 */
export function opticalImportChangeConcerns(
  result: unknown,
  importId: string,
): boolean {
  const changed = (result as { data?: { opticalImportChanged?: unknown } })
    ?.data?.opticalImportChanged;
  return typeof changed !== "string" || changed === importId;
}
