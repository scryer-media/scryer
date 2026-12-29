import { compareInstants } from "./instants.ts";

export function buildRecycleBinItemHref(itemId: string): string {
  return `/system/recycle-bin?${new URLSearchParams({ itemId })}`;
}

export type RecycleBinFilterItem = {
  id: string;
  fileName: string;
  titleId: string | null;
  titleName: string | null;
  libraryId: string;
  libraryName: string;
  recycledAt: string;
};

export type RecycleBinGroup<TItem extends RecycleBinFilterItem> = {
  id: string;
  titleName: string;
  libraryName: string;
  items: TItem[];
};

/**
 * Groups recycle-bin entries by title for display. A title match keeps its
 * complete group visible; otherwise the text filter narrows individual files.
 */
export function groupRecycleBinItems<TItem extends RecycleBinFilterItem>(
  items: TItem[],
  filter: string,
  unassociatedTitleName: string,
): RecycleBinGroup<TItem>[] {
  const normalizedFilter = filter.trim().toLocaleLowerCase();
  const byTitle = new Map<string, RecycleBinGroup<TItem>>();
  for (const item of items) {
    const titleName = item.titleName?.trim() || unassociatedTitleName;
    const groupId = item.titleId
      ? `title:${item.titleId}`
      : `unassociated:${item.libraryId}`;
    const group = byTitle.get(groupId) ?? {
      id: groupId,
      titleName,
      libraryName: item.libraryName,
      items: [],
    };
    group.items.push(item);
    byTitle.set(groupId, group);
  }

  return Array.from(byTitle.values())
    .map((group) => {
      const titleMatches =
        normalizedFilter.length === 0 ||
        group.titleName.toLocaleLowerCase().includes(normalizedFilter);
      const visibleItems = titleMatches
        ? group.items
        : group.items.filter((item) =>
            item.fileName.toLocaleLowerCase().includes(normalizedFilter),
          );
      return {
        ...group,
        items: [...visibleItems].sort((a, b) =>
          compareInstants(b.recycledAt, a.recycledAt),
        ),
      };
    })
    .filter((group) => group.items.length > 0)
    .sort((a, b) =>
      compareInstants(b.items[0].recycledAt, a.items[0].recycledAt),
    );
}

/** Retention bounds the server accepts for recycled items, in days. */
export const RECYCLE_BIN_MIN_RETENTION_DAYS = 1;
export const RECYCLE_BIN_MAX_RETENTION_DAYS = 3650;

/** What a save did with entries in the previous recycle-bin location. */
export type RecycleBinRelocation = {
  movedCount: number;
  failures: Array<{ entryId: string; fromPath: string; reason: string }>;
};

export type RecycleBinFreeSpaceUnit = "PERCENT" | "GIGABYTES";

/**
 * Purging the oldest recycled files early when the bin's disk runs low:
 * whether it is on, and how much of the disk is kept free.
 */
export type RecycleBinFreeSpaceClearing = {
  enabled: boolean;
  unit: RecycleBinFreeSpaceUnit;
  value: number;
};

/** The largest free-space threshold the server accepts for each unit. */
export const RECYCLE_BIN_FREE_SPACE_MAX: Record<
  RecycleBinFreeSpaceUnit,
  number
> = {
  PERCENT: 95,
  GIGABYTES: 10_000_000,
};

/**
 * Parses the free-space threshold field for `unit`. Returns null for anything
 * the server would reject, so the form can refuse to save it.
 */
export function parseRecycleBinFreeSpaceValue(
  value: string,
  unit: RecycleBinFreeSpaceUnit,
): number | null {
  const trimmed = value.trim();
  if (!/^\d+$/.test(trimmed)) return null;
  const amount = Number(trimmed);
  return amount >= 1 && amount <= RECYCLE_BIN_FREE_SPACE_MAX[unit]
    ? amount
    : null;
}

/** Fields to change; an omitted field keeps the stored value on the server. */
export type RecycleBinSettingsChanges = {
  enabled?: boolean;
  path?: string | null;
  retentionDays?: number;
  freeSpace?: RecycleBinFreeSpaceClearing;
};

export type RecycleBinSettingsInput = {
  enabled?: boolean;
  path?: string | null;
  retentionDays?: number;
  freeSpace?: RecycleBinFreeSpaceClearing;
};

/**
 * Parses the retention field. Returns null for anything the server would
 * reject, so the form can refuse to save it.
 */
export function parseRecycleBinRetentionDays(value: string): number | null {
  const trimmed = value.trim();
  if (!/^\d+$/.test(trimmed)) return null;
  const days = Number(trimmed);
  return days >= RECYCLE_BIN_MIN_RETENTION_DAYS &&
    days <= RECYCLE_BIN_MAX_RETENTION_DAYS
    ? days
    : null;
}

/**
 * The changes a location-form save carries: only the fields that differ from
 * the stored settings. Resending an unchanged path would revalidate it, so a
 * stored path a later library root invalidated would block a retention change.
 */
export function recycleBinLocationChanges(
  stored: { path: string | null; retentionDays: number },
  draft: { path: string; retentionDays: number },
): RecycleBinSettingsChanges {
  const changes: RecycleBinSettingsChanges = {};
  const draftPath = draft.path.trim();
  if (draftPath !== (stored.path ?? ""))
    changes.path = draftPath === "" ? null : draftPath;
  if (draft.retentionDays !== stored.retentionDays)
    changes.retentionDays = draft.retentionDays;
  return changes;
}

/**
 * Builds a partial update input carrying only the fields being changed, so a
 * toggle never overwrites the stored path or retention. A blank path is sent
 * as null, which restores the default `.scryer-recycle` folder under each
 * library root.
 */
export function buildRecycleBinSettingsInput(
  changes: RecycleBinSettingsChanges,
): RecycleBinSettingsInput {
  const input: RecycleBinSettingsInput = {};
  if (changes.enabled !== undefined) input.enabled = changes.enabled;
  if (changes.path !== undefined) {
    const trimmedPath = changes.path?.trim() ?? "";
    input.path = trimmedPath === "" ? null : trimmedPath;
  }
  if (changes.retentionDays !== undefined)
    input.retentionDays = changes.retentionDays;
  if (changes.freeSpace !== undefined)
    input.freeSpace = {
      enabled: changes.freeSpace.enabled,
      unit: changes.freeSpace.unit,
      value: changes.freeSpace.value,
    };
  return input;
}
