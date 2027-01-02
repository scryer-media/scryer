import type {
  SubtitleResyncPreview,
  SubtitleTextPreview,
} from "../types/subtitles.ts";

/** The tools of the subtitle dialog, one tab each. */
export type SubtitleToolMode = "view" | "shift" | "resync" | "cleanup";

export type SubtitleResyncInput = {
  externalSubtitleId: string;
  audioStream: number | null;
  referenceSubtitleId: string | null;
  embeddedSubtitleStream: number | null;
};

/**
 * The inputs of a preview and the hash of what it would write: Apply puts
 * exactly that in place, or is refused.
 */
export type SubtitleToolChange =
  | { kind: "shift"; offsetMs: number; contentHash: string }
  | { kind: "resync"; input: SubtitleResyncInput; contentHash: string }
  | { kind: "cleanup"; contentHash: string };

/** What one tool last answered. */
export type SubtitleToolResult = {
  /** The run it belongs to; an answer to an older run is dropped. */
  runId: number;
  loading: boolean;
  error: string | null;
  preview: SubtitleTextPreview | null;
  resync: SubtitleResyncPreview | null;
  previewed: SubtitleToolChange | null;
};

/** Each tool's own result; a tool that has not run has none. */
export type SubtitleToolResults = Readonly<
  Partial<Record<SubtitleToolMode, SubtitleToolResult>>
>;

/** A run of `mode` started: its last result goes, the other tools keep theirs. */
export function subtitleToolStarted(
  results: SubtitleToolResults,
  mode: SubtitleToolMode,
  runId: number,
): SubtitleToolResults {
  return {
    ...results,
    [mode]: {
      runId,
      loading: true,
      error: null,
      preview: null,
      resync: null,
      previewed: null,
    },
  };
}

/** Run `runId` of `mode` answered. */
export function subtitleToolFinished(
  results: SubtitleToolResults,
  mode: SubtitleToolMode,
  runId: number,
  outcome: {
    preview: SubtitleTextPreview | null;
    resync?: SubtitleResyncPreview | null;
    previewed: SubtitleToolChange | null;
  },
): SubtitleToolResults {
  const current = results[mode];
  if (current?.runId !== runId) return results;
  return {
    ...results,
    [mode]: {
      ...current,
      loading: false,
      preview: outcome.preview,
      resync: outcome.resync ?? null,
      previewed: outcome.previewed,
    },
  };
}

/** Run `runId` of `mode` failed. */
export function subtitleToolFailed(
  results: SubtitleToolResults,
  mode: SubtitleToolMode,
  runId: number,
  error: string,
): SubtitleToolResults {
  const current = results[mode];
  if (current?.runId !== runId) return results;
  return { ...results, [mode]: { ...current, loading: false, error } };
}

/**
 * Applying the change `mode` previewed failed, or `null` when it is tried
 * again. The preview stays.
 */
export function subtitleToolApplyFailed(
  results: SubtitleToolResults,
  mode: SubtitleToolChange["kind"],
  error: string | null,
): SubtitleToolResults {
  const current = results[mode];
  return current ? { ...results, [mode]: { ...current, error } } : results;
}
