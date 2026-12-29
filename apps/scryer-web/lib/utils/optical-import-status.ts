import type { Translate } from "@/components/root/types";
import { formatByteCount } from "./byte-size.ts";
import {
  opticalReasonMessage,
  opticalRefusalMessage,
} from "./optical-error-message.ts";
import type {
  OpticalDiscPlace,
  OpticalImport,
  OpticalImportState,
  OpticalReaderKind,
  OpticalReaderPhase,
  OpticalReadPhase,
  OpticalSelectionPhase,
  OpticalTitleStage,
} from "../graphql/optical.ts";

export type {
  OpticalImportState,
  OpticalReaderKind,
  OpticalReadPhase,
  OpticalSelectionPhase,
};

/** The facts of an import that its status is shown from. */
export type OpticalImportFacts = {
  /** A start waits for the list of the disc's titles. */
  startWaiting: boolean;
  state: OpticalImportState;
  readPhase: OpticalReadPhase;
  selectionPhase: OpticalSelectionPhase;
  attentionCode: string | null;
  totalBytes: number;
  receivedBytes: number;
  /** Where the read leaves the disc's files. */
  discPlace: OpticalDiscPlace;
  /** How far the worker's reader has read the disc; null when unknown. */
  readerProgress: {
    readBytes: number;
    totalBytes: number;
    phase: OpticalReaderPhase;
  } | null;
  /** The stages the chosen titles are at, in any order. */
  titleStages: readonly OpticalTitleStage[];
};

export type OpticalStatusTone =
  "info" | "warning" | "success" | "danger" | "accent" | "neutral";

export type OpticalImportStatus =
  | "inspecting"
  | "inspectionFailed"
  | "inspected"
  | "starting"
  | "queued"
  | "reading"
  | "heldForDisc"
  | "waitingForWorker"
  | "readFailed"
  | "readPaused"
  | "awaitingSelection"
  | "importing"
  | "titleFailed"
  | "titleHeld"
  | "completed"
  | "cancelled"
  | "expired"
  | "failed";

export type OpticalImportPresentation = {
  status: OpticalImportStatus;
  /** The translation key of the status. */
  labelKey: string;
  tone: OpticalStatusTone;
  /** The attention code, when the import carries one. */
  attentionCode: string | null;
};

const STATUS_TONE: Record<OpticalImportStatus, OpticalStatusTone> = {
  inspecting: "info",
  inspectionFailed: "danger",
  inspected: "accent",
  starting: "info",
  queued: "warning",
  reading: "info",
  heldForDisc: "warning",
  waitingForWorker: "warning",
  readFailed: "danger",
  readPaused: "warning",
  awaitingSelection: "accent",
  importing: "info",
  titleFailed: "danger",
  titleHeld: "warning",
  completed: "success",
  cancelled: "neutral",
  expired: "neutral",
  failed: "danger",
};

function present(
  status: OpticalImportStatus,
  facts: Pick<OpticalImportFacts, "attentionCode">,
): OpticalImportPresentation {
  return {
    status,
    labelKey: `optical.status.${status}`,
    tone: STATUS_TONE[status],
    attentionCode: facts.attentionCode,
  };
}

/** The stages a title goes no further from. */
const TITLE_ENDS: ReadonlySet<OpticalTitleStage> = new Set([
  "PLACED",
  "HELD",
  "FAILED",
  "CANCELLED",
]);

/** The status after the read, from where the selected titles stand. */
function afterRead(facts: OpticalImportFacts): OpticalImportPresentation {
  if (facts.selectionPhase === "AWAITING") {
    return present("awaitingSelection", facts);
  }
  const some = (stage: OpticalTitleStage) => facts.titleStages.includes(stage);
  // What waits for the operator is said first, though others still copy.
  if (some("FAILED")) return present("titleFailed", facts);
  if (some("HELD")) return present("titleHeld", facts);
  if (facts.titleStages.some((stage) => !TITLE_ENDS.has(stage))) {
    return present("importing", facts);
  }
  if (some("PLACED")) return present("completed", facts);
  if (some("CANCELLED")) return present("cancelled", facts);
  return present("importing", facts);
}

/** One status for an import, and its tone. */
export function opticalImportPresentation(
  facts: OpticalImportFacts,
): OpticalImportPresentation {
  switch (facts.state) {
    case "COMPLETED":
      return present("completed", facts);
    case "CANCELLED":
      return present("cancelled", facts);
    case "EXPIRED":
      return present("expired", facts);
    case "FAILED":
      return present("failed", facts);
    case "OPEN":
      break;
  }
  switch (facts.readPhase) {
    case "NAVIGATING":
      return present("inspecting", facts);
    case "NAVIGATION_FAILED":
      return present("inspectionFailed", facts);
    case "NONE":
      return present(facts.startWaiting ? "starting" : "inspected", facts);
    case "QUEUED":
      return present("queued", facts);
    case "READING":
      return present("reading", facts);
    case "HELD_FOR_DISC":
      return present("heldForDisc", facts);
    case "WAITING_FOR_WORKER":
      return present("waitingForWorker", facts);
    case "FAILED":
      return present("readFailed", facts);
    case "PAUSED":
      return present("readPaused", facts);
    case "READY":
      return afterRead(facts);
  }
}

/**
 * The stage a running read is in: the worker's reader opening the disc,
 * going on with an earlier read whose files Scryer still holds, the reader
 * reading the disc, the worker checking what it read, or Scryer receiving it.
 */
export type OpticalReadStage =
  "STARTING" | "RESUMING" | "WORKER_READ" | "WORKER_CHECK" | "COPY_TO_SCRYER";

/** A stage's progress as the bar shows it, a whole percentage. */
export function opticalProgressPercent(fraction: number): number {
  return Math.round(fraction * 100);
}

export type OpticalReadProgress = {
  stage: OpticalReadStage;
  /** The stage's progress, 0 to 1; null while its size is unknown. */
  fraction: number | null;
  /** Bytes the stage has done. */
  doneBytes: number;
  totalBytes: number | null;
};

/**
 * How far the read has come, while it runs. Null when no read is running.
 * Until the worker's reader says how far it is, what an earlier read left,
 * or that the read is starting; then the reader's stage until it has
 * finished, however far it read; then the worker's check of what it read,
 * when it makes one; then the copy to Scryer: one stage at a time, never
 * their sum.
 */
export function opticalReadProgress(
  facts: Pick<
    OpticalImportFacts,
    | "state"
    | "readPhase"
    | "totalBytes"
    | "receivedBytes"
    | "discPlace"
    | "readerProgress"
  >,
): OpticalReadProgress | null {
  if (facts.state !== "OPEN" || facts.readPhase !== "READING") return null;
  // Opening the disc takes a reader up to a minute or so, in which it has
  // nothing to show yet: the same as before it said anything.
  const reader =
    facts.readerProgress?.phase === "PREPARING" ? null : facts.readerProgress;
  if (reader && reader.phase === "READING" && reader.totalBytes > 0) {
    const read = Math.max(reader.readBytes, 0);
    return {
      stage: "WORKER_READ",
      fraction: Math.min(read / reader.totalBytes, 1),
      doneBytes: read,
      totalBytes: reader.totalBytes,
    };
  }
  if (reader?.phase === "CHECKING") {
    const checked = Math.max(reader.readBytes, 0);
    return {
      stage: "WORKER_CHECK",
      fraction:
        reader.totalBytes > 0 ? Math.min(checked / reader.totalBytes, 1) : null,
      doneBytes: checked,
      totalBytes: reader.totalBytes,
    };
  }
  // What stays on the worker is not copied: its read ends with its reader.
  if (reader && facts.discPlace === "WORKER") {
    return {
      stage: "WORKER_READ",
      fraction: 1,
      doneBytes: reader.totalBytes,
      totalBytes: reader.totalBytes,
    };
  }
  const received = Math.max(facts.receivedBytes, 0);
  // Every reader reports before its first byte is sent.
  if (reader === null && received === 0) {
    return {
      stage: "STARTING",
      fraction: null,
      doneBytes: 0,
      totalBytes: null,
    };
  }
  // What a finished reader read is what is copied. Before it says, the size of
  // the read: of the selected titles where only those are read.
  const total =
    reader?.phase === "FINISHED" && reader.totalBytes > 0
      ? reader.totalBytes
      : facts.totalBytes;
  if (total <= 0) {
    return {
      stage: "COPY_TO_SCRYER",
      fraction: null,
      doneBytes: received,
      totalBytes: null,
    };
  }
  return {
    // Bytes held without a reader's report are an earlier read's.
    stage: reader === null && received > 0 ? "RESUMING" : "COPY_TO_SCRYER",
    fraction: Math.min(received / total, 1),
    doneBytes: received,
    totalBytes: total,
  };
}

/** The progress line: the stage, and its bytes of its size or so far. */
export function opticalReadProgressLabel(
  progress: OpticalReadProgress,
  t: Translate,
): string {
  const done = formatByteCount(progress.doneBytes);
  switch (progress.stage) {
    case "STARTING":
      return t("optical.progress.starting");
    case "RESUMING":
      return t("optical.progress.resuming", {
        received: done,
        total: formatByteCount(progress.totalBytes ?? 0),
      });
    case "WORKER_READ":
      return t("optical.progress.workerReadOf", {
        read: done,
        total: formatByteCount(progress.totalBytes ?? 0),
      });
    case "WORKER_CHECK":
      return t("optical.progress.checkingOf", {
        checked: done,
        total: formatByteCount(progress.totalBytes ?? 0),
      });
    case "COPY_TO_SCRYER":
      return progress.totalBytes === null
        ? t("optical.progress.copySoFar", { received: done })
        : t("optical.progress.copyOf", {
            received: done,
            total: formatByteCount(progress.totalBytes),
          });
  }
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
        reason: opticalRefusalMessage(
          row.discEjectCode ?? "OPTICAL_EJECT_FAILED",
          t,
        ),
      });
  }
}

/** A Long the API sent, as a number of bytes. */
function byteCount(value: number | string): number {
  const bytes = typeof value === "number" ? value : Number(value);
  return Number.isFinite(bytes) && bytes > 0 ? bytes : 0;
}

/**
 * How much of a failed read had reached Scryer when it stopped; null when
 * nothing had, or the read's size is unknown.
 */
export function opticalReadStoppedAt(
  row: Pick<OpticalImport, "readPhase" | "receivedBytes" | "totalBytes">,
  t: Translate,
): string | null {
  const received = byteCount(row.receivedBytes);
  const total = byteCount(row.totalBytes);
  const stopped = row.readPhase === "FAILED" || row.readPhase === "PAUSED";
  if (!stopped || received === 0 || total === 0) return null;
  return t("optical.read.gotAsFar", {
    received: formatByteCount(received),
    total: formatByteCount(total),
  });
}

/** The facts of an import as the API serves it. */
export function opticalImportFacts(
  row: Pick<
    OpticalImport,
    | "state"
    | "startWaiting"
    | "readPhase"
    | "selectionPhase"
    | "attentionCode"
    | "totalBytes"
    | "receivedBytes"
    | "discPlace"
    | "readerReadBytes"
    | "readerTotalBytes"
    | "readerPhase"
    | "progress"
  >,
): OpticalImportFacts {
  const readerRead = row.readerReadBytes;
  const readerTotal = row.readerTotalBytes;
  const readerPhase = row.readerPhase;
  return {
    startWaiting: row.startWaiting,
    state: row.state,
    readPhase: row.readPhase,
    selectionPhase: row.selectionPhase,
    attentionCode: row.attentionCode,
    totalBytes: byteCount(row.totalBytes),
    receivedBytes: byteCount(row.receivedBytes),
    discPlace: row.discPlace,
    readerProgress:
      readerRead === null || readerTotal === null || readerPhase === null
        ? null
        : {
            readBytes: byteCount(readerRead),
            totalBytes: byteCount(readerTotal),
            phase: readerPhase,
          },
    titleStages: row.progress.stageCounts.map(({ stage }) => stage),
  };
}

/** What opening an import does, or null when it has nothing to show. */
export type OpticalImportOpens = "CONTINUE" | "VIEW" | null;

/**
 * What an import's row opens: an open import goes on where it was left, one
 * that finished or failed shows how it ended, and one that was cancelled or
 * lapsed has nothing more to show.
 */
export function opticalImportOpens(
  state: OpticalImportState,
): OpticalImportOpens {
  switch (state) {
    case "OPEN":
      return "CONTINUE";
    case "COMPLETED":
    case "FAILED":
      return "VIEW";
    case "CANCELLED":
    case "EXPIRED":
      return null;
  }
}

/**
 * Whether an import is at work by itself: it goes on with its window closed
 * and nothing waits for the operator.
 */
export function opticalImportRunsUnattended(
  status: OpticalImportStatus,
): boolean {
  switch (status) {
    case "starting":
    case "queued":
    case "reading":
    case "waitingForWorker":
    case "importing":
      return true;
    case "inspecting":
    case "inspectionFailed":
    case "inspected":
    case "heldForDisc":
    case "readFailed":
    case "readPaused":
    case "awaitingSelection":
    case "titleFailed":
    case "titleHeld":
    case "completed":
    case "cancelled":
    case "expired":
    case "failed":
      return false;
  }
}

/**
 * Whether the viewer can cancel an import: it is open or failed, and the
 * server says the viewer is its owner or an administrator.
 */
export function opticalImportCanCancel(
  row: Pick<OpticalImport, "state" | "viewerCanCancel">,
) {
  return (
    (row.state === "OPEN" || row.state === "FAILED") && row.viewerCanCancel
  );
}

/**
 * Whether an import is inspected and waits for the library title its read
 * starts for. One whose start was asked for goes on by itself.
 */
export function opticalImportAwaitsStart(
  row: Pick<OpticalImport, "state" | "readPhase" | "titleId" | "startWaiting">,
): boolean {
  return (
    row.state === "OPEN" &&
    row.readPhase === "NONE" &&
    row.titleId === null &&
    !row.startWaiting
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
