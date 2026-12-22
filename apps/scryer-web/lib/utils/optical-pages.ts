/** The most pages one walk of an optical list reads. */
export const MOST_OPTICAL_PAGES = 50;

/**
 * The cursor to read the next page after, or null when the walk ends: the
 * page is the last, names no new cursor, or is the `read`th of the most a
 * walk reads.
 */
export function nextOpticalPage(
  page: { endCursor: string | null; hasNextPage: boolean },
  after: string | null,
  read: number,
): string | null {
  if (!page.hasNextPage || !page.endCursor || page.endCursor === after) {
    return null;
  }
  return read < MOST_OPTICAL_PAGES ? page.endCursor : null;
}
