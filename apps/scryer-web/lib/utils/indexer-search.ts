// Pure helpers behind the Indexers › Search pane (spec 0002, D5/D9/D10/D14).
// Facets, filters, sorting, health tones and saved searches are all derived in
// the browser from the snapshot the interactive-search job already returns, so
// every one of them is a plain function over `Release[]` that a test can drive.
import type { InteractiveSearchIndexerProgress } from "@/lib/graphql/release-search";
import type { Release } from "@/lib/types";
import {
  canonicalAudioLanguageCode,
  formatSearchLanguageLabels,
} from "../constants/audio-languages.ts";
import { formatByteCount } from "./byte-size.ts";
import { indexerSearchResultRowId } from "./dom-ids.ts";

/** An indexer that answered slower than this reads as "slow" (D15). */
export const SLOW_INDEXER_MS = 1_000;

export type IndexerSearchSortKey =
  `${"release" | "indexer" | "size" | "age" | "peers"}-${"asc" | "desc"}`;

export type IndexerSearchFacetGroupKey =
  | "protocol"
  | "resolution"
  | "source"
  | "videoCodec"
  | "audioCodec"
  | "audioChannels"
  | "audio"
  | "language"
  | "flags"
  | "indexer";

export type IndexerSearchFacetItem = {
  /** `<group>:<value>`; the identity the selection set stores. */
  key: string;
  value: string;
  /** Translation key for semantic values; absent when the value is scene vocabulary. */
  labelKey?: string;
  label: string;
  count: number;
};

export type IndexerSearchFacetGroup = {
  key: IndexerSearchFacetGroupKey;
  labelKey: string;
  items: IndexerSearchFacetItem[];
};

export type IndexerSearchFilters = {
  /** Selected facet keys; within a group they OR, across groups they AND. */
  facets: string[];
  minSizeGiB: number | null;
  maxSizeGiB: number | null;
  minSeeders: number | null;
  maxAgeDays: number | null;
  /** Refine-rail range, in GiB, over the bounds of the current result set. */
  sizeRangeGiB: [number, number] | null;
};

export const EMPTY_INDEXER_SEARCH_FILTERS: IndexerSearchFilters = {
  facets: [],
  minSizeGiB: null,
  maxSizeGiB: null,
  minSeeders: null,
  maxAgeDays: null,
  sizeRangeGiB: null,
};

const GIB = 1024 * 1024 * 1024;

export function indexerSearchRowKey(release: Release): string {
  return indexerSearchResultRowId(release);
}

export type ReleaseProtocol = "usenet" | "torrent" | "http";

export function releaseProtocol(release: Release): ReleaseProtocol | null {
  switch (release.sourceKind) {
    case "NZB_FILE":
    case "NZB_URL":
      return "usenet";
    case "TORRENT_FILE":
    case "MAGNET_URI":
      return "torrent";
    case "HTTP_RESOURCE":
      return "http";
    default:
      return null;
  }
}

/**
 * Whether the release has a file Scryer can hand the browser (D17). A magnet is
 * a pointer, not a file, and a release with no URL at all has nothing to fetch.
 */
export function isDownloadableRelease(release: Release): boolean {
  const url = (release.downloadUrl ?? release.link ?? "").trim();
  return /^https?:\/\//i.test(url);
}

/** The subset of `releases` a browser download can actually produce a file for. */
export function downloadableReleases(releases: Release[]): Release[] {
  return releases.filter((release) => isDownloadableRelease(release));
}

/**
 * Coarse resolution bucket. The parser reports the raw `<height>p` token, which
 * would scatter the facet across a dozen one-hit values; the operator only ever
 * refines by the four buckets the handoff names.
 */
export function resolutionBucket(
  quality: string | null | undefined,
): string | null {
  const match = /^(\d{3,4})p$/i.exec(quality?.trim() ?? "");
  if (!match) {
    return null;
  }
  const height = Number(match[1]);
  if (height >= 2160) return "2160p";
  if (height >= 1080) return "1080p";
  if (height >= 720) return "720p";
  return "SD";
}

function facetKey(group: IndexerSearchFacetGroupKey, value: string): string {
  return `${group}:${value}`;
}

/** Every facet key one release carries; the basis for both counts and filtering. */
export function releaseFacetKeys(release: Release): string[] {
  const keys: string[] = [];
  const protocol = releaseProtocol(release);
  if (protocol) {
    keys.push(facetKey("protocol", protocol));
  }
  const parsed = release.parsedRelease;
  const resolution = resolutionBucket(parsed?.quality);
  if (resolution) {
    keys.push(facetKey("resolution", resolution));
  }
  const source = parsed?.isRemux ? "REMUX" : parsed?.source?.trim();
  if (source) {
    keys.push(facetKey("source", source));
  }
  const videoCodec = parsed?.videoCodec?.trim();
  if (videoCodec) {
    keys.push(facetKey("videoCodec", videoCodec));
  }
  const audioCodec = parsed?.audio?.trim();
  if (audioCodec) {
    keys.push(facetKey("audioCodec", audioCodec));
  }
  const audioChannels = parsed?.audioChannels?.trim();
  if (audioChannels) {
    keys.push(facetKey("audioChannels", audioChannels));
  }
  if (parsed?.isAtmos) keys.push(facetKey("audio", "atmos"));
  if (parsed?.isDolbyVision) keys.push(facetKey("audio", "dolbyVision"));
  if (parsed?.detectedHdr) keys.push(facetKey("audio", "hdr"));
  // One key per audio language, from what the indexer reported and what the
  // title names together. Both spell the same language differently ("ger",
  // "deu", "German"), so a known language keys on its stored code and counts
  // once per release.
  const languages = new Map<string, string>();
  for (const language of [
    ...(release.languages ?? []),
    ...(parsed?.audioLanguages ?? []),
  ]) {
    const value = language.trim();
    if (!value) continue;
    const code = canonicalAudioLanguageCode(value) ?? value;
    const identity = code.toLowerCase();
    if (!languages.has(identity)) languages.set(identity, code);
  }
  for (const language of languages.values()) {
    keys.push(facetKey("language", language));
  }
  if (release.freeleech === true) keys.push(facetKey("flags", "freeleech"));
  if (parsed?.isProperUpload) keys.push(facetKey("flags", "proper"));
  const indexer = release.source?.trim();
  if (indexer) {
    keys.push(facetKey("indexer", indexer));
  }
  return keys;
}

const SEMANTIC_FACET_LABEL_KEYS: Record<string, string> = {
  "protocol:usenet": "indexerSearch.facet.usenet",
  "protocol:torrent": "indexerSearch.facet.torrent",
  "audio:atmos": "indexerSearch.facet.atmos",
  "audio:dolbyVision": "indexerSearch.facet.dolbyVision",
  "audio:hdr": "indexerSearch.facet.hdr",
  "flags:freeleech": "indexerSearch.facet.freeleech",
  "flags:proper": "indexerSearch.facet.proper",
};

const FACET_GROUPS: { key: IndexerSearchFacetGroupKey; labelKey: string }[] = [
  { key: "protocol", labelKey: "indexerSearch.facet.protocol" },
  { key: "resolution", labelKey: "indexerSearch.facet.resolution" },
  { key: "source", labelKey: "indexerSearch.facet.source" },
  { key: "videoCodec", labelKey: "indexerSearch.facet.videoCodec" },
  { key: "audioCodec", labelKey: "indexerSearch.facet.audioCodec" },
  { key: "audioChannels", labelKey: "indexerSearch.facet.audioChannels" },
  { key: "audio", labelKey: "indexerSearch.facet.audio" },
  { key: "language", labelKey: "label.language" },
  { key: "flags", labelKey: "indexerSearch.facet.flags" },
  { key: "indexer", labelKey: "indexerSearch.facet.indexer" },
];

const RESOLUTION_ORDER = ["2160p", "1080p", "720p", "SD"];

function facetGroupOf(key: string): string {
  const separator = key.indexOf(":");
  return separator < 0 ? key : key.slice(0, separator);
}

function facetValueOf(key: string): string {
  return key.slice(key.indexOf(":") + 1);
}

/** Selected facet keys bucketed by group; within a bucket they OR. */
function selectedFacetsByGroup(facets: string[]): Map<string, Set<string>> {
  const byGroup = new Map<string, Set<string>>();
  for (const key of facets) {
    const group = facetGroupOf(key);
    const bucket = byGroup.get(group) ?? new Set<string>();
    bucket.add(key);
    byGroup.set(group, bucket);
  }
  return byGroup;
}

function hasAnyKey(keys: Set<string>, selected: Set<string>): boolean {
  for (const key of selected) {
    if (keys.has(key)) {
      return true;
    }
  }
  return false;
}

function facetItemLabel(group: string, value: string): string {
  return group === "language" ? formatSearchLanguageLabels([value]) : value;
}

/**
 * Facet groups with disjunctive counts. An item's count is the number of
 * releases that pass every active filter except its own group's facet
 * selection: the other groups' selections and the size, seeder and age
 * limits all narrow it, so a count says how many rows ticking that item
 * would leave. The item list and its order come from the full result set,
 * so rows never jump or vanish as boxes are ticked; an item nothing matches
 * keeps its row with a count of zero, and a selected item is always listed.
 */
export function buildIndexerSearchFacets(
  releases: Release[],
  filters: IndexerSearchFilters = EMPTY_INDEXER_SEARCH_FILTERS,
  nowMs: number = 0,
): IndexerSearchFacetGroup[] {
  const selectedByGroup = selectedFacetsByGroup(filters.facets);
  const fullCounts = new Map<string, number>();
  const counts = new Map<string, number>();
  const bump = (map: Map<string, number>, key: string) =>
    map.set(key, (map.get(key) ?? 0) + 1);

  for (const release of releases) {
    const keys = releaseFacetKeys(release);
    for (const key of keys) {
      bump(fullCounts, key);
    }
    if (!passesLimitFilters(release, filters, nowMs)) {
      continue;
    }
    // A release missing two selected groups is excluded whichever group is
    // relaxed; missing exactly one, it counts only toward that group's items.
    const keySet = new Set(keys);
    let missedGroup: string | null = null;
    let missedCount = 0;
    for (const [group, selected] of selectedByGroup) {
      if (!hasAnyKey(keySet, selected)) {
        missedGroup = group;
        missedCount += 1;
        if (missedCount > 1) break;
      }
    }
    if (missedCount > 1) {
      continue;
    }
    for (const key of keys) {
      if (missedGroup === null || facetGroupOf(key) === missedGroup) {
        bump(counts, key);
      }
    }
  }

  for (const key of filters.facets) {
    if (!fullCounts.has(key)) {
      fullCounts.set(key, 0);
    }
  }

  const itemsByGroup = new Map<string, IndexerSearchFacetItem[]>();
  for (const key of fullCounts.keys()) {
    const group = facetGroupOf(key);
    const value = facetValueOf(key);
    const items = itemsByGroup.get(group) ?? [];
    items.push({
      key,
      value,
      labelKey: SEMANTIC_FACET_LABEL_KEYS[key],
      label: facetItemLabel(group, value),
      count: counts.get(key) ?? 0,
    });
    itemsByGroup.set(group, items);
  }

  return FACET_GROUPS.map(({ key: groupKey, labelKey }) => {
    const items = itemsByGroup.get(groupKey) ?? [];
    items.sort((left, right) => {
      if (groupKey === "resolution") {
        return (
          RESOLUTION_ORDER.indexOf(left.value) -
          RESOLUTION_ORDER.indexOf(right.value)
        );
      }
      if (groupKey === "audioChannels") {
        // Widest layout first; a layout the parser spells otherwise sorts last.
        const leftChannels = Number.parseFloat(left.value);
        const rightChannels = Number.parseFloat(right.value);
        const leftKnown = Number.isFinite(leftChannels);
        const rightKnown = Number.isFinite(rightChannels);
        if (leftKnown && rightKnown && leftChannels !== rightChannels) {
          return rightChannels - leftChannels;
        }
        if (leftKnown !== rightKnown) {
          return leftKnown ? -1 : 1;
        }
        return left.value.localeCompare(right.value);
      }
      const leftFull = fullCounts.get(left.key) ?? 0;
      const rightFull = fullCounts.get(right.key) ?? 0;
      if (leftFull !== rightFull) {
        return rightFull - leftFull;
      }
      return left.value.localeCompare(right.value);
    });
    return { key: groupKey, labelKey, items };
  }).filter((group) => group.items.length > 0);
}

/** Size bounds of the result set in GiB, rounded outwards; null when unknown. */
export function releaseSizeBoundsGiB(
  releases: Release[],
): [number, number] | null {
  let min = Number.POSITIVE_INFINITY;
  let max = 0;
  for (const release of releases) {
    const bytes = release.sizeBytes;
    if (bytes == null || bytes <= 0) {
      continue;
    }
    const gib = bytes / GIB;
    if (gib < min) min = gib;
    if (gib > max) max = gib;
  }
  if (!Number.isFinite(min) || max <= 0) {
    return null;
  }
  return [Math.floor(min * 10) / 10, Math.ceil(max * 10) / 10];
}

export function releaseAgeMs(release: Release, nowMs: number): number | null {
  if (!release.publishedAt) {
    return null;
  }
  const published = Date.parse(release.publishedAt);
  if (Number.isNaN(published)) {
    return null;
  }
  return Math.max(0, nowMs - published);
}

export type ReleaseAge = {
  unitKey: string;
  value: number;
};

/** Coarse age, as the handoff prints it: `4 h`, `12 d`, `6 mo`, `2 y`. */
export function formatReleaseAge(ageMs: number | null): ReleaseAge | null {
  if (ageMs == null) {
    return null;
  }
  const hours = Math.floor(ageMs / 3_600_000);
  if (hours < 24) {
    return { unitKey: "indexerSearch.age.hours", value: hours };
  }
  const days = Math.floor(hours / 24);
  if (days < 60) {
    return { unitKey: "indexerSearch.age.days", value: days };
  }
  const months = Math.floor(days / 30);
  if (months < 24) {
    return { unitKey: "indexerSearch.age.months", value: months };
  }
  return { unitKey: "indexerSearch.age.years", value: Math.floor(days / 365) };
}

/** Binary size, one decimal from GiB up, as the results table prints it. */
export function formatReleaseSize(bytes: number | null | undefined): string {
  if (bytes == null || bytes <= 0) {
    return "—";
  }
  return formatByteCount(Math.max(bytes, 1024), {
    fractionDigits: (_, unit) => (unit === "KiB" || unit === "MiB" ? 0 : 1),
    minUnit: "KiB",
    maxUnit: "GiB",
  });
}

export function totalReleaseBytes(releases: Release[]): number {
  return releases.reduce(
    (total, release) => total + (release.sizeBytes ?? 0),
    0,
  );
}

export function filterIndexerSearchReleases(
  releases: Release[],
  filters: IndexerSearchFilters,
  nowMs: number,
): Release[] {
  const selectedByGroup = selectedFacetsByGroup(filters.facets);

  return releases.filter((release) => {
    if (selectedByGroup.size > 0) {
      const keys = new Set(releaseFacetKeys(release));
      for (const selected of selectedByGroup.values()) {
        if (!hasAnyKey(keys, selected)) {
          return false;
        }
      }
    }
    return passesLimitFilters(release, filters, nowMs);
  });
}

/** The size, seeder and age limits; everything but the facet selection. */
function passesLimitFilters(
  release: Release,
  filters: IndexerSearchFilters,
  nowMs: number,
): boolean {
  const bytes = release.sizeBytes ?? null;
  if (bytes != null) {
    const gib = bytes / GIB;
    if (filters.minSizeGiB != null && gib < filters.minSizeGiB) return false;
    if (filters.maxSizeGiB != null && gib > filters.maxSizeGiB) return false;
    if (filters.sizeRangeGiB) {
      const [low, high] = filters.sizeRangeGiB;
      if (gib < low || gib > high) return false;
    }
  }

  // A seeder floor is a torrent question; usenet results report no swarm and
  // are never excluded by it.
  if (
    filters.minSeeders != null &&
    release.seeders != null &&
    release.seeders < filters.minSeeders
  ) {
    return false;
  }

  if (filters.maxAgeDays != null) {
    const ageMs = releaseAgeMs(release, nowMs);
    if (ageMs != null && ageMs > filters.maxAgeDays * 86_400_000) {
      return false;
    }
  }

  return true;
}

export function sortIndexerSearchReleases(
  releases: Release[],
  sortKey: IndexerSearchSortKey,
): Release[] {
  const [column, direction] = sortKey.split("-");
  const value = (release: Release): string | number | null => {
    switch (column) {
      case "release":
        return release.title?.trim() || null;
      case "indexer":
        return release.source?.trim() || null;
      case "size":
        return release.sizeBytes ?? null;
      case "peers":
        return release.seeders ?? release.grabs ?? null;
      default: {
        const date = release.publishedAt
          ? Date.parse(release.publishedAt)
          : NaN;
        return Number.isFinite(date) ? -date : null;
      }
    }
  };
  return [...releases].sort((left, right) => {
    const a = value(left),
      b = value(right);
    if (a == null && b != null) return 1;
    if (b == null && a != null) return -1;
    const compared =
      a == null || b == null
        ? 0
        : typeof a === "string" && typeof b === "string"
          ? a.localeCompare(b, undefined, {
              sensitivity: "base",
              numeric: true,
            })
          : Number(a) - Number(b);
    return (
      compared * (direction === "desc" ? -1 : 1) ||
      indexerSearchRowKey(left).localeCompare(indexerSearchRowKey(right))
    );
  });
}

/**
 * Retry-failed merge (D9): rows the retry returned replace their earlier
 * selves, rows it did not return survive, and new rows land at the end so the
 * table does not reshuffle under the operator.
 */
export function mergeIndexerSearchReleases(
  base: Release[],
  incoming: Release[],
): Release[] {
  const incomingByKey = new Map(
    incoming.map((release) => [indexerSearchRowKey(release), release]),
  );
  const merged = base.map((release) => {
    const key = indexerSearchRowKey(release);
    const replacement = incomingByKey.get(key);
    if (replacement) {
      incomingByKey.delete(key);
      return replacement;
    }
    return release;
  });
  return [...merged, ...incomingByKey.values()];
}

export function mergeIndexerProgress(
  base: InteractiveSearchIndexerProgress[],
  incoming: InteractiveSearchIndexerProgress[],
): InteractiveSearchIndexerProgress[] {
  const incomingById = new Map(
    incoming.map((entry) => [entry.indexerId, entry]),
  );
  const merged = base.map((entry) => {
    const replacement = incomingById.get(entry.indexerId);
    if (replacement) {
      incomingById.delete(entry.indexerId);
      return replacement;
    }
    return entry;
  });
  return [...merged, ...incomingById.values()];
}

export type IndexerHealthTone =
  "pending" | "ok" | "slow" | "partial" | "failed" | "skipped" | "cooling";

export function indexerHealthTone(
  entry: InteractiveSearchIndexerProgress,
): IndexerHealthTone {
  switch (entry.status) {
    case "FAILED":
      // A cooldown outranks the failed status the snapshot carries it under:
      // the indexer answered, it just asked to be asked again later.
      if (entry.rateLimited) {
        return entry.resultCount > 0 ? "partial" : "cooling";
      }
      return entry.resultCount > 0 ? "partial" : "failed";
    case "SKIPPED":
      return "skipped";
    case "COMPLETED":
      // There is no SLOW status on the wire; slow is a reading of elapsed time.
      return (entry.elapsedMs ?? 0) > SLOW_INDEXER_MS ? "slow" : "ok";
    default:
      return "pending";
  }
}

export type IndexerSearchHealth = {
  total: number;
  answered: number;
  pending: number;
  failedIndexerIds: string[];
  /** Slowest indexer call; with a concurrent fan-out that is the wall time. */
  elapsedMs: number;
};

export function summarizeIndexerHealth(
  indexers: InteractiveSearchIndexerProgress[],
): IndexerSearchHealth {
  let answered = 0;
  let pending = 0;
  let elapsedMs = 0;
  const failedIndexerIds: string[] = [];
  for (const entry of indexers) {
    if (entry.status === "PENDING" || entry.status === "SEARCHING") {
      pending += 1;
    } else {
      answered += 1;
    }
    if (entry.status === "FAILED") {
      failedIndexerIds.push(entry.indexerId);
    }
    elapsedMs = Math.max(elapsedMs, entry.elapsedMs ?? 0);
  }
  return {
    total: indexers.length,
    answered,
    pending,
    failedIndexerIds,
    elapsedMs,
  };
}

/** A raw query's limit is a page size per indexer, not a cap on the merged list. */
export const RAW_SEARCH_DEFAULT_PAGE_SIZE = 100;
export const RAW_SEARCH_MAX_PAGE_SIZE = 500;

/** The typed per-indexer page size, clamped to 1..=500; undefined leaves the server default. */
export function rawSearchPageSize(raw: string): number | undefined {
  const value = Math.trunc(Number(raw.trim()));
  if (!raw.trim() || !Number.isFinite(value)) return undefined;
  return Math.min(RAW_SEARCH_MAX_PAGE_SIZE, Math.max(1, value));
}

/** Newznab categories are typed as a comma- or space-separated numeric list. */
export function parseCategoryList(raw: string): string[] {
  return [
    ...new Set(
      raw
        .split(/[\s,]+/)
        .map((value) => value.trim())
        .filter((value) => /^\d+$/.test(value)),
    ),
  ];
}

export type SavedIndexerSearch = {
  query: string;
  indexerIds: string[];
  categories: string[];
};

export const SAVED_INDEXER_SEARCHES_KEY = "scryer.indexer-search.saved";
export const MAX_SAVED_INDEXER_SEARCHES = 20;

export function parseSavedIndexerSearches(
  raw: string | null | undefined,
): SavedIndexerSearch[] {
  if (!raw) {
    return [];
  }
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return [];
  }
  if (!Array.isArray(parsed)) {
    return [];
  }
  const entries: SavedIndexerSearch[] = [];
  for (const candidate of parsed) {
    if (typeof candidate !== "object" || candidate === null) {
      continue;
    }
    const record = candidate as Record<string, unknown>;
    const query = typeof record.query === "string" ? record.query.trim() : "";
    if (!query) {
      continue;
    }
    entries.push({
      query,
      indexerIds: Array.isArray(record.indexerIds)
        ? record.indexerIds.filter(
            (value): value is string => typeof value === "string",
          )
        : [],
      categories: Array.isArray(record.categories)
        ? record.categories.filter(
            (value): value is string => typeof value === "string",
          )
        : [],
    });
    if (entries.length >= MAX_SAVED_INDEXER_SEARCHES) {
      break;
    }
  }
  return entries;
}

/** Newest first, one entry per query, capped at 20. */
export function addSavedIndexerSearch(
  saved: SavedIndexerSearch[],
  entry: SavedIndexerSearch,
): SavedIndexerSearch[] {
  const query = entry.query.trim();
  if (!query) {
    return saved;
  }
  const next = saved.filter((candidate) => candidate.query !== query);
  return [{ ...entry, query }, ...next].slice(0, MAX_SAVED_INDEXER_SEARCHES);
}

export function readSavedIndexerSearches(): SavedIndexerSearch[] {
  if (typeof window === "undefined") {
    return [];
  }
  try {
    return parseSavedIndexerSearches(
      window.localStorage.getItem(SAVED_INDEXER_SEARCHES_KEY),
    );
  } catch {
    // Private-mode or storage-disabled browsers: saved searches are a
    // convenience, never a precondition for searching.
    return [];
  }
}

export function writeSavedIndexerSearches(saved: SavedIndexerSearch[]): void {
  if (typeof window === "undefined") {
    return;
  }
  try {
    window.localStorage.setItem(
      SAVED_INDEXER_SEARCHES_KEY,
      JSON.stringify(saved),
    );
  } catch {
    // Ignored for the same reason as the read above.
  }
}
