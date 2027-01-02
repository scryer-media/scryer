/**
 * Where the titles Scryer leaves out of a disc's list stand in that list.
 * They are only ever drawn among the listed titles: nothing that chooses,
 * maps or confirms titles reads what is made here.
 */

import type { OpticalTitleNotOffered } from "../graphql/optical.ts";

/** What of a disc title places it in a list. */
type PlacedTitle = { id: string; durationSeconds: number | null };

/** A line of a list of the disc's titles. */
export type DiscListEntry<T> =
  /** `index` is the title's place among the listed titles alone. */
  | { kind: "LISTED"; title: T; index: number }
  | { kind: "WITHHELD"; title: OpticalTitleNotOffered };

const titleIds = new Intl.Collator("en", { numeric: true });

/** The disc's order, by title id: how a series disc's titles are listed. */
export function inDiscOrder(a: PlacedTitle, b: PlacedTitle): number {
  return titleIds.compare(a.id, b.id);
}

/** Longest first, then the disc's order: how a film's titles are listed. */
export function longestFirst(a: PlacedTitle, b: PlacedTitle): number {
  return (
    (b.durationSeconds ?? -1) - (a.durationSeconds ?? -1) || inDiscOrder(a, b)
  );
}

/**
 * `listed` in the order it has, with each withheld title before the first
 * listed one that `order` puts after it. A withheld title that is listed all
 * the same has its own line already.
 */
export function withWithheldTitles<T extends PlacedTitle>(
  listed: readonly T[],
  withheld: readonly OpticalTitleNotOffered[],
  order: (a: PlacedTitle, b: PlacedTitle) => number,
): DiscListEntry<T>[] {
  const listedIds = new Set(listed.map((title) => title.id));
  const waiting = withheld
    .filter((title) => !listedIds.has(title.discTitleId))
    .map((title) => ({
      id: title.discTitleId,
      durationSeconds: title.durationSeconds,
      title,
    }))
    .sort(order);
  const entries: DiscListEntry<T>[] = [];
  let next = 0;
  listed.forEach((title, index) => {
    while (next < waiting.length && order(waiting[next], title) < 0) {
      entries.push({ kind: "WITHHELD", title: waiting[next].title });
      next += 1;
    }
    entries.push({ kind: "LISTED", title, index });
  });
  for (const { title } of waiting.slice(next)) {
    entries.push({ kind: "WITHHELD", title });
  }
  return entries;
}
