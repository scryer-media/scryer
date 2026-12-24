/**
 * The posters TV setup shows: real ones from discovery when it has them, the
 * drawn ones that ship with the app when it does not.
 */
import type { Facet } from "@/lib/types/titles";
import {
  SETUP_MEDIA_PATH_FIELDS,
  type SetupMediaPathField,
} from "./setup-media-paths.ts";

/** One discovery item, as far as setup's posters need it. */
export type SetupPosterItem = {
  targetKey: string;
  posterUrl: string | null;
  isAdult: boolean;
  facet: Facet | null;
};

export type SetupPosters = {
  /** Posters for the welcome wall, in the order to show them. */
  wall: string[];
  /** Posters for each media type's card. */
  byField: Record<SetupMediaPathField, string[]>;
};

/** How many posters the welcome wall holds. */
export const SETUP_WALL_SIZE = 20;
/** How many posters each media type's card fans out. */
export const SETUP_FAN_SIZE = 3;

const FIELD_OF: Partial<Record<Facet, SetupMediaPathField>> = {
  MOVIE: "movies",
  SERIES: "series",
  ANIME: "anime",
};

/**
 * Picks setup's posters from discovery items, each title once and none that
 * is adult or has no poster. The wall takes the media types in turn, so that
 * no one of them fills it.
 */
export function setupPosters(items: readonly SetupPosterItem[]): SetupPosters {
  const byField: Record<SetupMediaPathField, string[]> = {
    movies: [],
    series: [],
    anime: [],
  };
  const seen = new Set<string>();
  for (const item of items) {
    const poster = item.posterUrl?.trim();
    const field = item.facet ? FIELD_OF[item.facet] : undefined;
    if (!poster || !field || item.isAdult || seen.has(item.targetKey)) continue;
    seen.add(item.targetKey);
    byField[field].push(poster);
  }
  const wall: string[] = [];
  // The cards show each type's first posters, so the wall starts after them.
  for (let turn = SETUP_FAN_SIZE; wall.length < SETUP_WALL_SIZE; turn += 1) {
    let added = false;
    for (const field of SETUP_MEDIA_PATH_FIELDS) {
      const poster = byField[field][turn];
      if (poster && wall.length < SETUP_WALL_SIZE) {
        wall.push(poster);
        added = true;
      }
    }
    if (!added) break;
  }
  return { wall, byField };
}
