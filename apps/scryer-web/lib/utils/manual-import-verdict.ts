import { EPISODE_TARGET_PREFIX, episodeTargetIds } from "./episode-target.ts";

/** The server's estimated comparison of a file with what its episodes hold. */
export type ManualImportVerdict =
  "UPGRADE" | "EQUAL" | "DOWNGRADE" | "NO_CURRENT_FILE";

/** The server refuses a request with more files than this. */
export const MANUAL_IMPORT_VERDICT_MAX_ROWS = 2_000;
/** The server refuses a request with a file mapped to more episodes than this. */
export const MANUAL_IMPORT_VERDICT_MAX_EPISODES_PER_ROW = 500;

export type ManualImportVerdictRequest = {
  candidateId: string;
  episodeIds: string[];
  /** The quality profile chosen for the file; absent keeps the download's. */
  qualityProfileKey?: string;
};

/** An estimate, remembered with the mapping it was asked for. */
export type ManualImportVerdictEstimate = {
  key: string;
  verdict: ManualImportVerdict | null;
  episodeCount: number;
};

export const MANUAL_IMPORT_VERDICT_TONES: Record<
  ManualImportVerdict,
  "positive" | "neutral" | "warning" | "info"
> = {
  UPGRADE: "positive",
  EQUAL: "neutral",
  DOWNGRADE: "warning",
  NO_CURRENT_FILE: "info",
};

/**
 * Identifies one mapping of a file, whatever order its episodes are in, and
 * the quality profile chosen for it, if any.
 */
export function manualImportVerdictKey(
  episodeIds: readonly string[],
  qualityProfileKey?: string,
): string {
  const episodes = [...episodeIds].sort().join(",");
  return qualityProfileKey === undefined
    ? episodes
    : `${episodes}|${qualityProfileKey}`;
}

/** The episodes an episode target maps a file to; empty for any other target. */
export function manualImportTargetEpisodeIds(
  target: string | undefined,
): string[] {
  if (!target || !target.startsWith(EPISODE_TARGET_PREFIX)) return [];
  return episodeTargetIds(target);
}

/**
 * The episode mappings not yet asked about: a file whose mapping or chosen
 * quality profile changed since its last request, and only files mapped to
 * episodes. A file mapped to more episodes than the server estimates is left
 * out. `qualityProfileKeys` holds each file's chosen quality profile key; a
 * file without one keeps the download's own.
 */
export function pendingManualImportVerdictRequests(
  mappings: Readonly<Record<string, string>>,
  requested: Readonly<Record<string, string>>,
  qualityProfileKeys: Readonly<Record<string, string>> = {},
): ManualImportVerdictRequest[] {
  const pending: ManualImportVerdictRequest[] = [];
  for (const [candidateId, target] of Object.entries(mappings)) {
    const episodeIds = manualImportTargetEpisodeIds(target);
    if (
      episodeIds.length === 0 ||
      episodeIds.length > MANUAL_IMPORT_VERDICT_MAX_EPISODES_PER_ROW
    ) {
      continue;
    }
    const qualityProfileKey = Object.hasOwn(qualityProfileKeys, candidateId)
      ? qualityProfileKeys[candidateId]
      : undefined;
    if (
      requested[candidateId] ===
      manualImportVerdictKey(episodeIds, qualityProfileKey)
    ) {
      continue;
    }
    pending.push(
      qualityProfileKey === undefined
        ? { candidateId, episodeIds }
        : { candidateId, episodeIds, qualityProfileKey },
    );
  }
  return pending;
}

/** Splits requests into batches the server accepts. */
export function chunkManualImportVerdictRequests(
  requests: readonly ManualImportVerdictRequest[],
  size: number = MANUAL_IMPORT_VERDICT_MAX_ROWS,
): ManualImportVerdictRequest[][] {
  const chunks: ManualImportVerdictRequest[][] = [];
  for (let start = 0; start < requests.length; start += size) {
    chunks.push(requests.slice(start, start + size));
  }
  return chunks;
}

/**
 * The estimate for a file's current mapping and chosen quality profile, or
 * null when it is stale or absent.
 */
export function currentManualImportVerdict(
  estimate: ManualImportVerdictEstimate | undefined,
  target: string | undefined,
  qualityProfileKey?: string,
): ManualImportVerdictEstimate | null {
  const episodeIds = manualImportTargetEpisodeIds(target);
  if (!estimate || episodeIds.length === 0 || !estimate.verdict) return null;
  return estimate.key === manualImportVerdictKey(episodeIds, qualityProfileKey)
    ? estimate
    : null;
}
