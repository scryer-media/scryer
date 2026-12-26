import type {
  ActiveImportStream,
  DownloadDisplayState,
  DownloadQueueItem,
  TitleMatchType,
} from "../types/download-queue.ts";
import {
  DOWNLOAD_ATTENTION_REASON_CODES,
  type DownloadAttentionReasonCode,
} from "../constants/download-attention-reasons.ts";
import { resolveFacetId } from "../facets/visibility.ts";

/** A download as the server sends it, before its codes are read. */
export type DownloadQueueItemWire = Omit<
  DownloadQueueItem,
  "facet" | "displayState" | "attentionReasonCode" | "trackedMatchType"
> & {
  facet: string | null;
  displayState: string;
  attentionReasonCode?: string | null;
  trackedMatchType: string | null;
};

/** An active import as the server sends it, before its facet is read. */
export type ActiveImportStreamWire = Omit<ActiveImportStream, "facet"> & {
  facet: string;
};

const DISPLAY_STATES: Record<DownloadDisplayState, true> = {
  QUEUED: true,
  DOWNLOADING: true,
  PAUSED: true,
  POST_PROCESSING: true,
  COMPLETED: true,
  IMPORTED_SEEDING: true,
  FAILED: true,
  WARNING: true,
  IMPORTING: true,
  IMPORT_PENDING: true,
  IMPORT_BLOCKED: true,
  IMPORT_FAILED: true,
  IGNORED: true,
  REMOVING: true,
  REMOVE_FAILED: true,
  UNKNOWN: true,
};

const MATCH_TYPES: Record<TitleMatchType, true> = {
  SUBMISSION: true,
  CLIENT_PARAMETER: true,
  TITLE_PARSE: true,
  ID_ONLY: true,
  UNMATCHED: true,
};

const ATTENTION_REASON_CODES: ReadonlySet<string> = new Set(
  DOWNLOAD_ATTENTION_REASON_CODES,
);

/** The display state a server value names; `UNKNOWN` for one this client does not know. */
export function downloadDisplayStateFromWire(
  value: string | null | undefined,
): DownloadDisplayState {
  return value && Object.hasOwn(DISPLAY_STATES, value)
    ? (value as DownloadDisplayState)
    : "UNKNOWN";
}

/** How a download was matched to its title; `null` for none, or a way this client does not know. */
export function titleMatchTypeFromWire(
  value: string | null | undefined,
): TitleMatchType | null {
  return value && Object.hasOwn(MATCH_TYPES, value)
    ? (value as TitleMatchType)
    : null;
}

/** The attention reason a server code names; `UNKNOWN` for one this client does not know. */
export function attentionReasonCodeFromWire(
  value: string | null | undefined,
): DownloadAttentionReasonCode | null {
  if (!value) return null;
  return ATTENTION_REASON_CODES.has(value)
    ? (value as DownloadAttentionReasonCode)
    : "UNKNOWN";
}

/**
 * Reads the codes of a download the server sent. A download whose every code
 * is known is returned as it is, so an unchanged row keeps its identity.
 */
export function downloadQueueItemFromWire(
  wire: DownloadQueueItemWire,
): DownloadQueueItem {
  const facet = resolveFacetId(wire.facet);
  const displayState = downloadDisplayStateFromWire(wire.displayState);
  const attentionReasonCode = attentionReasonCodeFromWire(
    wire.attentionReasonCode,
  );
  const trackedMatchType = titleMatchTypeFromWire(wire.trackedMatchType);
  if (
    facet === wire.facet &&
    displayState === wire.displayState &&
    attentionReasonCode === (wire.attentionReasonCode ?? null) &&
    trackedMatchType === wire.trackedMatchType
  ) {
    return wire as DownloadQueueItem;
  }
  return {
    ...wire,
    facet,
    displayState,
    attentionReasonCode,
    trackedMatchType,
  };
}

export function downloadQueueItemsFromWire(
  items: readonly DownloadQueueItemWire[] | null | undefined,
): DownloadQueueItem[] {
  return (items ?? []).map(downloadQueueItemFromWire);
}

export function activeImportStreamsFromWire(
  streams: readonly ActiveImportStreamWire[] | null | undefined,
): ActiveImportStream[] {
  return (streams ?? []).map((stream) => ({
    ...stream,
    facet: resolveFacetId(stream.facet),
  }));
}
