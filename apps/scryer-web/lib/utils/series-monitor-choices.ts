import type { Client } from "urql";

import { metadataSeriesQuery } from "@/lib/graphql/queries";
import type { ExternalId } from "@/lib/types/titles";
import {
  monitorSelectionMovieKey,
  normalizeMonitorSelection,
  type MonitorSelectionDraft,
} from "@/lib/utils/monitor-selection";

/**
 * The seasons and series movies a series offers for an Advanced monitor
 * selection, and how they are read. Every screen that offers the selection
 * loads it here, so they share one cached read per series.
 */

export type SeasonChoice = {
  number: number;
  label: string;
};

export type SeriesMovieChoice = {
  key: string;
  name: string;
  year: number | null;
  canon: boolean;
  externalIds: ExternalId[];
};

export type SeriesMonitorChoices = {
  seasons: SeasonChoice[];
  seriesMovies: SeriesMovieChoice[];
};

type MetadataSeasonNode = {
  number?: number | null;
  label?: string | null;
};

type MetadataAnimeMovieNode = {
  name?: string | null;
  year?: number | null;
  associationConfidence?: string | null;
  continuityStatus?: string | null;
  externalIds?: ExternalId[] | null;
};

/**
 * Mirrors the backend's association filter: low-confidence associations are not
 * offered, because they are not linked to the series either.
 */
const OFFERED_ASSOCIATION_CONFIDENCE = new Set(["medium", "high"]);

/**
 * Season and movie metadata is only ever fetched because the user picked
 * ADVANCED, and the picker unmounts as soon as they pick something else. This
 * cache keeps that one fetch alive across such toggles (and across dialogs in
 * the same page session) so flipping the select never re-queries SMG.
 */
const CHOICES_CACHE_LIMIT = 20;
const choicesCache = new Map<string, Promise<SeriesMonitorChoices>>();

function cacheChoices(
  key: string,
  load: () => Promise<SeriesMonitorChoices>,
): Promise<SeriesMonitorChoices> {
  const cached = choicesCache.get(key);
  if (cached) {
    return cached;
  }
  const pending = load().catch((error: unknown) => {
    // A failed lookup must stay retryable.
    choicesCache.delete(key);
    throw error;
  });
  choicesCache.set(key, pending);
  while (choicesCache.size > CHOICES_CACHE_LIMIT) {
    const oldest = choicesCache.keys().next();
    if (oldest.done) {
      break;
    }
    choicesCache.delete(oldest.value);
  }
  return pending;
}

function compareSeasonNumbers(
  left: { number: number },
  right: { number: number },
): number {
  if (left.number === 0 || right.number === 0) {
    return left.number === right.number ? 0 : left.number === 0 ? 1 : -1;
  }
  return left.number - right.number;
}

function toSeasonChoices(nodes: MetadataSeasonNode[]): SeasonChoice[] {
  const byNumber = new Map<number, SeasonChoice>();
  for (const node of nodes) {
    const number = node.number;
    if (typeof number !== "number" || !Number.isFinite(number) || number < 0) {
      continue;
    }
    if (byNumber.has(number)) {
      continue;
    }
    byNumber.set(number, { number, label: node.label?.trim() ?? "" });
  }
  // Specials (season 0) read best after the numbered seasons.
  return [...byNumber.values()].sort(compareSeasonNumbers);
}

function toSeriesMovieChoices(
  nodes: MetadataAnimeMovieNode[],
): SeriesMovieChoice[] {
  const byKey = new Map<string, SeriesMovieChoice>();
  for (const node of nodes) {
    const confidence = node.associationConfidence?.trim().toLowerCase() ?? "";
    if (!OFFERED_ASSOCIATION_CONFIDENCE.has(confidence)) {
      continue;
    }
    const externalIds = (node.externalIds ?? []).filter(
      (externalId) => externalId.source?.trim() && externalId.value?.trim(),
    );
    const name = node.name?.trim() ?? "";
    const key = monitorSelectionMovieKey({ name, externalIds });
    if (!key || !name || byKey.has(key)) {
      continue;
    }
    byKey.set(key, {
      key,
      name,
      year: node.year ?? null,
      canon: node.continuityStatus?.trim().toLowerCase() === "canon",
      externalIds,
    });
  }
  return [...byKey.values()].sort((left, right) =>
    left.key.localeCompare(right.key),
  );
}

export function defaultMonitorSelection(
  choices: SeriesMonitorChoices,
  includeSpecials = false,
): MonitorSelectionDraft {
  return normalizeMonitorSelection({
    // Specials (season 0) start selected only when the caller's specials
    // setting monitors them, matching the non-advanced add.
    seasonNumbers: choices.seasons
      .filter((season) => includeSpecials || season.number !== 0)
      .map((season) => season.number),
    seriesMovies: choices.seriesMovies
      .filter((movie) => movie.canon)
      .map((movie) => ({ name: movie.name, externalIds: movie.externalIds })),
  });
}

/** What names a series for this read: its SMG title id, else its TVDB id. */
export function seriesMonitorIdentityKey(
  smgId: number | null | undefined,
  tvdbId: string,
): string {
  const tvdb = tvdbId.trim();
  return smgId != null && smgId > 0
    ? `smg:${smgId}`
    : tvdb
      ? `tvdb:${tvdb}`
      : "";
}

/** The key one series' choices are kept under, per metadata language. */
export function seriesMonitorChoicesKey(
  identityKey: string,
  language: string,
): string {
  return `${identityKey}|${language}`;
}

/**
 * Read a series' seasons and series movies. A second read of the same series
 * and language shares the first; a failed read is not kept.
 */
export function loadSeriesMonitorChoices(
  client: Client,
  series: { smgId: number | null; tvdbId: string; language: string },
): Promise<SeriesMonitorChoices> {
  const tvdbId = series.tvdbId.trim();
  const key = seriesMonitorChoicesKey(
    seriesMonitorIdentityKey(series.smgId, tvdbId),
    series.language,
  );
  return cacheChoices(key, async () => {
    const { data, error } = await client
      .query(metadataSeriesQuery, {
        input: {
          // Both ids go: the backend reads the SMG id first and still
          // resolves by TVDB id when SMG reports that id missing.
          smgId: series.smgId ?? undefined,
          tvdbId: tvdbId || undefined,
          includeEpisodes: false,
          language: series.language,
        },
      })
      .toPromise();
    if (error) {
      throw error;
    }
    const found = data?.metadataSeries;
    if (!found) {
      throw new Error("metadataSeries returned no series");
    }
    return {
      seasons: toSeasonChoices(found.seasons ?? []),
      seriesMovies: toSeriesMovieChoices(found.animeMovies ?? []),
    };
  });
}
