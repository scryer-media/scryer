/** The two files of a comparison: the stretch as it is, and its encode. */
export type TranscodeComparisonHalf = "source" | "encode";

/** Where the server serves a comparison's files, from the root. */
const COMPARISON_PREFIX = "/api/transcode-comparisons/";

/**
 * The same-origin path of one half of a comparison, under the base path
 * Scryer is served from.
 */
export function transcodeComparisonFilePath(
  id: string,
  half: TranscodeComparisonHalf,
  basePath = "/",
): string {
  const prefix = basePath === "/" ? "" : basePath.replace(/\/+$/, "");
  return `${prefix}${COMPARISON_PREFIX}${encodeURIComponent(id)}/${half}`;
}

/**
 * Fetch one half of a comparison, as a Blob the page plays from an object
 * URL. A session's token travels in a header, never in the URL; an authless
 * local session has none, and `fetchFile` answers for it.
 */
export async function fetchTranscodeComparisonFile(
  id: string,
  half: TranscodeComparisonHalf,
  token: string | null,
  signal: AbortSignal,
  fetchFile: typeof fetch,
  basePath = "/",
): Promise<Blob> {
  const response = await fetchFile(
    transcodeComparisonFilePath(id, half, basePath),
    { headers: token ? { Authorization: `Bearer ${token}` } : {}, signal },
  );
  if (!response.ok) {
    throw new TypeError("Failed to load the comparison's file");
  }
  return response.blob();
}

/** The last part of a file's path, for a choice that shows files by name. */
export function fileNameOf(path: string): string {
  const parts = path.split(/[\\/]/).filter(Boolean);
  return parts.at(-1) ?? path;
}

/** `value` held within 0 and 1. */
export function clampFraction(value: number): number {
  if (!Number.isFinite(value)) return 0.5;
  return Math.min(1, Math.max(0, value));
}

/**
 * The start a person typed, in seconds, or null when it is not a number at
 * or after 0. Accepts `90`, `1:30` and `1:02:03`.
 */
export function parseStartSeconds(text: string): number | null {
  const trimmed = text.trim();
  if (trimmed === "") return null;
  const parts = trimmed.split(":");
  if (parts.length > 3) return null;
  let seconds = 0;
  for (const [index, part] of parts.entries()) {
    if (!/^\d+(\.\d+)?$/.test(part)) return null;
    const value = Number(part);
    // Minutes and seconds after the first part stay below 60.
    if (index > 0 && value >= 60) return null;
    seconds = seconds * 60 + value;
  }
  return Number.isFinite(seconds) ? seconds : null;
}

/**
 * The comparison a dialog shows after a successful status read: the answer
 * when it is the dialog's own comparison, nothing when the dialog's running
 * comparison is no longer there (it expired or another one replaced it), and
 * otherwise what the dialog already showed.
 */
export function comparisonAfterPoll<T extends { id: string; state: string }>(
  last: T | null,
  found: T | null,
): T | null {
  if (!last) return last;
  if (found && found.id === last.id) return found;
  return last.state === "RUNNING" ? null : last;
}
