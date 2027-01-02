/**
 * The most candidates one page asks for. The listing carries each candidate's
 * step progress, which the server reads for at most this many at once.
 */
export const LIFECYCLE_CANDIDATE_PAGE_SIZE = 100;

/** The candidates loaded so far for one set of filters. */
export type LifecycleCandidatePages<T extends { id: string }> = {
  rows: T[];
  /** How many candidates the filters match across every page. */
  total: number;
  /** Where the next page starts, or null once every candidate is loaded. */
  nextOffset: number | null;
};

export const NO_LIFECYCLE_CANDIDATES: LifecycleCandidatePages<never> = {
  rows: [],
  total: 0,
  nextOffset: null,
};

/**
 * Adds the page read at `offset`. Page 0 starts the list over. A candidate
 * that moved between two reads is kept once, where it was first seen, and a
 * short page ends the list whatever the count says.
 */
export function withLifecycleCandidatePage<T extends { id: string }>(
  loaded: LifecycleCandidatePages<T>,
  page: { rows: readonly T[]; total: number; offset: number },
): LifecycleCandidatePages<T> {
  const before = page.offset === 0 ? [] : loaded.rows;
  const seen = new Set(before.map((row) => row.id));
  const read = page.offset + page.rows.length;
  return {
    rows: [...before, ...page.rows.filter((row) => !seen.has(row.id))],
    total: page.total,
    nextOffset:
      page.rows.length === LIFECYCLE_CANDIDATE_PAGE_SIZE && read < page.total
        ? read
        : null,
  };
}
