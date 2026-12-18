import type {
  IndexerCategoryRoutingSettings,
  IndexerRecord,
  IndexerRoutingEntry,
  IndexerRoutingSettingsByIndexer,
} from "../types/index.ts";
import type { ViewCategoryId } from "../types/quality-profiles.ts";
import {
  INDEXER_ROUTING_EMPTY,
  getDefaultIndexerRouting,
} from "../constants/indexers.ts";
import { readConfigValueAsBoolean } from "./download-clients.ts";

/** The indexer fields a routing list shows. */
export type RoutingIndexer = Pick<
  IndexerRecord,
  "id" | "name" | "isEnabled" | "capsCategories"
>;

function parseIndexerCategories(rawValue: unknown): string[] {
  if (Array.isArray(rawValue)) {
    return rawValue
      .map((value) => (typeof value === "string" ? value.trim() : ""))
      .filter((value) => value.length > 0);
  }

  if (typeof rawValue === "string") {
    return rawValue
      .split(",")
      .map((value) => value.trim())
      .filter((value) => value.length > 0);
  }

  return [];
}

function parseIndexerPriority(rawValue: unknown): number | null {
  if (typeof rawValue === "number" && Number.isFinite(rawValue)) {
    return rawValue > 0 ? rawValue : null;
  }
  if (typeof rawValue === "string") {
    const parsed = Number(rawValue.trim());
    return Number.isFinite(parsed) && parsed > 0 ? parsed : null;
  }
  return null;
}

export function parseIndexerCategoryRoutingSetting(
  rawValue: unknown,
): IndexerCategoryRoutingSettings {
  if (!rawValue || typeof rawValue !== "object" || Array.isArray(rawValue)) {
    return INDEXER_ROUTING_EMPTY;
  }

  const value = rawValue as Record<string, unknown>;
  const rawEnabled = value.enabled ?? value.is_enabled ?? value.isEnabled;
  const enabled =
    typeof rawEnabled === "undefined"
      ? INDEXER_ROUTING_EMPTY.enabled
      : readConfigValueAsBoolean(rawEnabled);
  const priority = parseIndexerPriority(value.priority);

  return {
    categories: parseIndexerCategories(value.categories ?? value.category),
    enabled,
    priority: priority ?? INDEXER_ROUTING_EMPTY.priority,
  };
}

export function parseIndexerCategoryRoutingFromJson(
  rawValue?: string | null,
): IndexerRoutingSettingsByIndexer {
  if (!rawValue) {
    return {};
  }

  try {
    const parsed = JSON.parse(rawValue);
    if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) {
      return {};
    }

    const source = parsed as Record<string, unknown>;
    const output: IndexerRoutingSettingsByIndexer = {};
    for (const [indexerId, indexerValue] of Object.entries(source)) {
      const normalizedId = indexerId.trim();
      if (!normalizedId) {
        continue;
      }
      output[normalizedId] = parseIndexerCategoryRoutingSetting(indexerValue);
    }
    return output;
  } catch (error) {
    if (process.env.NODE_ENV !== "production") {
      console.warn("Failed to parse indexer category routing JSON", {
        rawValue,
        error,
      });
    }
    return {};
  }
}

export function areIndexerRoutingSettingsEqual(
  left: IndexerCategoryRoutingSettings,
  right: IndexerCategoryRoutingSettings,
) {
  const categoriesEqual =
    left.categories.length === right.categories.length &&
    left.categories.every(
      (category, index) => category === right.categories[index],
    );

  return (
    categoriesEqual &&
    left.enabled === right.enabled &&
    left.priority === right.priority
  );
}

export function areIndexerRoutingMapsEqual(
  left: IndexerRoutingSettingsByIndexer,
  right: IndexerRoutingSettingsByIndexer,
) {
  const leftIds = Object.keys(left);
  const rightIds = Object.keys(right);
  if (leftIds.length !== rightIds.length) {
    return false;
  }

  for (const indexerId of leftIds) {
    if (!Object.prototype.hasOwnProperty.call(right, indexerId)) {
      return false;
    }
    if (!areIndexerRoutingSettingsEqual(left[indexerId], right[indexerId])) {
      return false;
    }
  }

  return true;
}

export function buildIndexerRoutingOrder(
  indexerIds: string[],
  scopeRouting: IndexerRoutingSettingsByIndexer,
): string[] {
  const configuredIds = indexerIds.filter(
    (indexerId) => scopeRouting[indexerId],
  );
  const missingIds = indexerIds.filter((indexerId) => !scopeRouting[indexerId]);

  const hasExplicitPriority = configuredIds.some(
    (indexerId) => scopeRouting[indexerId]?.priority > 0,
  );
  if (!hasExplicitPriority) {
    return [...configuredIds, ...missingIds];
  }

  const positionById = new Map(indexerIds.map((id, index) => [id, index]));
  const sorted = [...configuredIds].sort((leftId, rightId) => {
    const leftPriority =
      scopeRouting[leftId]?.priority ?? Number.MAX_SAFE_INTEGER;
    const rightPriority =
      scopeRouting[rightId]?.priority ?? Number.MAX_SAFE_INTEGER;
    if (leftPriority !== rightPriority) {
      return leftPriority - rightPriority;
    }
    return (positionById.get(leftId) ?? 0) - (positionById.get(rightId) ?? 0);
  });

  return [...sorted, ...missingIds];
}

/**
 * A scope's routing for every listed indexer, and their order. An indexer the
 * entries leave out gets the scope's defaults, the way the search treats it.
 */
export function buildIndexerRoutingState(
  indexerIds: string[],
  routingEntries: IndexerRoutingEntry[],
  scope: ViewCategoryId,
): { routing: IndexerRoutingSettingsByIndexer; order: string[] } {
  const parsed = new Map(
    routingEntries.map((entry) => [
      entry.indexerId,
      {
        categories: entry.categories,
        enabled: entry.enabled,
        priority: entry.priority,
      },
    ]),
  );
  const scopeDefaults = getDefaultIndexerRouting(scope);
  const routing: IndexerRoutingSettingsByIndexer = {};
  for (const indexerId of indexerIds) {
    const entry = parsed.get(indexerId);
    routing[indexerId] = entry
      ? { ...scopeDefaults, ...entry }
      : { ...scopeDefaults };
  }
  return { routing, order: buildIndexerRoutingOrder(indexerIds, routing) };
}

/**
 * The entries that save a scope's routing: every listed indexer once, in the
 * given order with the rest after it, numbered by position.
 */
export function serializeIndexerRoutingEntries(
  indexerIds: string[],
  routing: IndexerRoutingSettingsByIndexer,
  order: string[],
  scope: ViewCategoryId,
): IndexerRoutingEntry[] {
  const scopeDefaults = getDefaultIndexerRouting(scope);
  const seen = new Set<string>();
  const entries: IndexerRoutingEntry[] = [];
  const push = (
    indexerId: string,
    settings: IndexerCategoryRoutingSettings,
  ) => {
    seen.add(indexerId);
    entries.push({
      indexerId,
      enabled: settings.enabled,
      categories: settings.categories,
      priority: entries.length + 1,
    });
  };
  for (const indexerId of order) {
    const settings = routing[indexerId];
    if (settings && !seen.has(indexerId)) {
      push(indexerId, settings);
    }
  }
  for (const indexerId of indexerIds) {
    if (!seen.has(indexerId)) {
      push(indexerId, routing[indexerId] ?? scopeDefaults);
    }
  }
  return entries;
}

/**
 * The `indexerRouting` a library save sends.
 *
 * `undefined` leaves the field out, so the library keeps its stored routing:
 * when the user cannot manage it, and while the indexer list has not loaded,
 * since a custom routing that cannot be shown must not be rewritten. `null`
 * inherits the catalog's routing. A custom list keeps every saved entry whose
 * indexer the loaded list does not show (deleted, or not visible here), after
 * the listed ones, so saving the library does not drop it.
 */
export function libraryIndexerRoutingInput(input: {
  canManage: boolean;
  indexersLoaded: boolean;
  mode: "inherit" | "custom";
  indexerIds: string[];
  routing: IndexerRoutingSettingsByIndexer;
  order: string[];
  scope: ViewCategoryId;
  savedEntries: IndexerRoutingEntry[] | null;
}): IndexerRoutingEntry[] | null | undefined {
  if (!input.canManage || !input.indexersLoaded) {
    return undefined;
  }
  if (input.mode !== "custom") {
    return null;
  }
  const entries = serializeIndexerRoutingEntries(
    input.indexerIds,
    input.routing,
    input.order,
    input.scope,
  );
  const listed = new Set(entries.map((entry) => entry.indexerId));
  const unlisted = [...(input.savedEntries ?? [])]
    .filter((entry) => !listed.has(entry.indexerId))
    .sort((left, right) => left.priority - right.priority);
  for (const entry of unlisted) {
    listed.add(entry.indexerId);
    entries.push({
      indexerId: entry.indexerId,
      enabled: entry.enabled,
      categories: entry.categories,
      priority: entries.length + 1,
    });
  }
  return entries;
}
