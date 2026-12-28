export type ExternalSubtitleSourceKind =
  "downloaded" | "discovered" | "adjusted" | "generated";

export type ImageSubtitleSource = {
  sourceId: string;
  kind: "EMBEDDED" | "SUP" | "IDX_SUB";
  codec: "PGS" | "VOBSUB";
  label: string | null;
  language: string | null;
  forced: boolean;
  hearingImpaired: boolean;
  generatorAvailable: boolean;
};

export type ExternalSubtitleRecord = {
  id: string;
  mediaFileId: string;
  titleId: string;
  episodeId: string | null;
  sourceKind: ExternalSubtitleSourceKind;
  language: string;
  provider: string | null;
  providerFileId: string | null;
  filePath: string;
  score: number | null;
  scorePercent: number | null;
  hearingImpaired: boolean;
  forced: boolean;
  aiTranslated: boolean;
  machineTranslated: boolean;
  uploader: string | null;
  releaseInfo: string | null;
  synced: boolean;
  downloadedAt: string;
};

export type ExternalSubtitleBlocklistEntryRecord = {
  id: string;
  mediaFileId: string;
  provider: string;
  providerFileId: string;
  language: string;
  reason: string | null;
  createdAt: string;
};

export type SubtitleTextPreview = {
  externalSubtitleId: string;
  format: string;
  sizeBytes: number;
  text: string;
  truncated: boolean;
  shiftedCues: number | null;
  /** Replacements a cleanup preview made; null for other previews. */
  cleanupChanges: number | null;
  /** BLAKE3 of the whole previewed content; an apply sends it back. */
  contentHash: string;
};

/** An installed plugin that makes text subtitles from image subtitles. */
export type SubtitleOcrGenerator = {
  providerType: string;
  /** Subtitle language codes; empty when it takes any language. */
  languages: string[];
};

export type SubtitleOcrState = "IMMEDIATE" | "BACKLOG" | "FAILED";

/** Which files the Wanted subtitles list keeps by their OCR state. */
export type SubtitleMissingOcrFilter = "ANY" | SubtitleOcrState | "NONE";

/** Why the sync engine left a subtitle's timing alone. */
export type SubtitleSyncSkipReason =
  | "DISABLED"
  | "FORCED_SUBTITLE"
  | "SCORE_ABOVE_THRESHOLD"
  | "SUBTITLE_SYNC_PLUGIN_NOT_INSTALLED"
  | "SUBTITLE_SYNC_PLUGIN_REQUIRED"
  | "UNSUPPORTED_SUBTITLE_FORMAT"
  | "AUDIO_DECODE_FAILED"
  | "NOT_ENOUGH_REFERENCE_SPANS"
  | "WEAK_ALIGNMENT"
  | "LOW_ALIGNMENT_CONSISTENCY"
  | "OFFSET_EXCEEDS_MAXIMUM"
  | "OFFSET_TOO_SMALL";

export type SubtitleResyncPreview = {
  externalSubtitleId: string;
  aligned: boolean;
  offsetMs: number;
  skippedReason: SubtitleSyncSkipReason | null;
  preview: SubtitleTextPreview | null;
};

/** The streams of a media file the subtitle tools offer as sync targets. */
export type SubtitleToolsMediaFile = {
  id: string;
  containerFormat?: string | null;
  audioStreams?:
    | {
        codec: string | null;
        language: string | null;
        name?: string | null;
      }[]
    | null;
  subtitleStreams?:
    | {
        codec: string | null;
        language: string | null;
        name: string | null;
        forced: boolean | null;
      }[]
    | null;
};
