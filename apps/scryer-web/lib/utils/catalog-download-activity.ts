import type { DownloadDisplayState, DownloadQueueItem } from "@/lib/types";
import { downloadDisplayStateFromWire } from "./download-queue-wire.ts";

/**
 * The slice of a queue item the catalog download indicator cares about. Kept as
 * a `Pick` so the predicate stays trivially testable and works for both live
 * subscription payloads and query results.
 */
export type CatalogDownloadActivityInput = Pick<
  DownloadQueueItem,
  "titleId" | "displayState"
>;

export type PendingDownloadActivityInput = Pick<
  DownloadQueueItem,
  "displayState"
>;

/**
 * Display states that mean "work is still pending for this title": everything
 * from sitting in the client queue through the import finishing.
 *
 * `PAUSED` is out because the user parked it, the blocked and failed states
 * need a human rather than progress, `REMOVING` is being torn down, and the
 * completed ones are history.
 */
const IS_PENDING: Record<DownloadDisplayState, boolean> = {
  QUEUED: true,
  DOWNLOADING: true,
  POST_PROCESSING: true,
  IMPORT_PENDING: true,
  IMPORTING: true,
  PAUSED: false,
  COMPLETED: false,
  IMPORTED_SEEDING: false,
  FAILED: false,
  WARNING: false,
  IMPORT_BLOCKED: false,
  IMPORT_FAILED: false,
  IGNORED: false,
  REMOVING: false,
  REMOVE_FAILED: false,
  UNKNOWN: false,
};

/**
 * True when a queue item represents live work that should surface as a
 * pulsing "Downloading" pill.
 */
export function isPendingDownloadQueueItem(
  item: PendingDownloadActivityInput,
): boolean {
  return IS_PENDING[
    downloadDisplayStateFromWire(item.displayState.trim().toUpperCase())
  ];
}

export function isPendingCatalogDownloadQueueItem(
  item: CatalogDownloadActivityInput,
): boolean {
  // Items with no linked title cannot be attributed to a catalog row.
  return Boolean(item.titleId?.trim()) && isPendingDownloadQueueItem(item);
}

/**
 * Collapse a queue snapshot into the set of title ids with pending work.
 * Several queue items for one title collapse to a single entry.
 */
export function collectActiveDownloadTitleIds(
  items: readonly CatalogDownloadActivityInput[],
): Set<string> {
  const titleIds = new Set<string>();
  for (const item of items) {
    if (isPendingCatalogDownloadQueueItem(item)) {
      titleIds.add(item.titleId as string);
    }
  }
  return titleIds;
}
