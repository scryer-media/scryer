import type { Facet, LibraryRecord, MonitorType } from "../types/titles.ts";

/** Monitoring choices a movie library may save as its default. */
export const MOVIE_DEFAULT_MONITOR_TYPES: readonly MonitorType[] = [
  "MONITORED",
  "UNMONITORED",
];

/**
 * Monitoring choices a series or anime library may save as its default.
 * ADVANCED is a per-title selection, never a saved default.
 */
export const EPISODIC_DEFAULT_MONITOR_TYPES: readonly MonitorType[] = [
  "FUTURE_EPISODES",
  "MISSING_AND_FUTURE_EPISODES",
  "ALL_EPISODES",
  "FIRST_SEASON",
  "PILOT",
  "ALL_SEASON_PILOTS",
  "NONE",
];

/** Translation key for each monitoring choice's label. */
export const MONITOR_TYPE_LABEL_KEYS: Record<MonitorType, string> = {
  MONITORED: "search.monitorType.monitored",
  UNMONITORED: "search.monitorType.unmonitored",
  FUTURE_EPISODES: "search.monitorType.futureEpisodes",
  MISSING_AND_FUTURE_EPISODES: "search.monitorType.missingAndFutureEpisodes",
  ALL_EPISODES: "search.monitorType.allEpisodes",
  FIRST_SEASON: "search.monitorType.firstSeason",
  PILOT: "search.monitorType.pilot",
  ALL_SEASON_PILOTS: "search.monitorType.allSeasonPilots",
  NONE: "search.monitorType.none",
  ADVANCED: "search.monitorType.advanced",
};

export function defaultMonitorTypesForFacet(
  facet: string,
): readonly MonitorType[] {
  return facet === "MOVIE"
    ? MOVIE_DEFAULT_MONITOR_TYPES
    : EPISODIC_DEFAULT_MONITOR_TYPES;
}

const MONITOR_TYPES: readonly MonitorType[] = [
  ...MOVIE_DEFAULT_MONITOR_TYPES,
  ...EPISODIC_DEFAULT_MONITOR_TYPES,
  "ADVANCED",
];

export function parseMonitorType(value: unknown): MonitorType | null {
  return MONITOR_TYPES.find((monitorType) => monitorType === value) ?? null;
}

export type LibraryMonitorTypePayload = Omit<
  LibraryRecord,
  "defaultMonitorType"
> & {
  defaultMonitorType?: unknown;
};

export function libraryMonitorTypeFromPayload(
  library: LibraryMonitorTypePayload,
): LibraryRecord {
  return {
    ...library,
    defaultMonitorType: parseMonitorType(library.defaultMonitorType),
  };
}

export function resolveDefaultMonitorType(
  facet: Facet,
  saved: MonitorType | null | undefined,
  fallback: MonitorType,
): MonitorType {
  return (
    defaultMonitorTypesForFacet(facet).find((value) => value === saved) ??
    fallback
  );
}
