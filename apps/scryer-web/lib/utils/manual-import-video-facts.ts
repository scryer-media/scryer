import type {
  MediaDiscMetadata,
  MediaProbeWarning,
} from "../types/media-analysis";
import type {
  OpticalChapterRange,
  OpticalPieceOrigin,
  OpticalSplitStatus,
  OpticalTitleChapter,
  OpticalTitlePart,
} from "./optical-piece-types.ts";

export type ManualDiscSelection = {
  titleId: string | null;
  episodeMappings: { discTitleId: string; episodeId: string }[];
};

export type ManualDiscInventory = Pick<
  MediaDiscMetadata,
  "discType" | "selectedTitleId" | "automaticSelection" | "titles"
>;

/** The codec of a Blu-ray audio stream, by the coding type the disc declares. */
export type ManualDiscAudioCodec =
  | "LPCM"
  | "AC3"
  | "DTS"
  | "TRUEHD"
  | "EAC3"
  | "DTS_HD_HRA"
  | "DTS_HD_MA"
  | "OTHER";

/** The channel layout a Blu-ray clip declares for an audio stream. */
export type ManualDiscAudioLayout =
  "MONO" | "STEREO" | "MULTI_CHANNEL" | "STEREO_AND_MULTI_CHANNEL";

export type ManualDiscAudioTrack = {
  language: string | null;
  codec: ManualDiscAudioCodec;
  layout: ManualDiscAudioLayout | null;
};

/** A title of a Blu-ray folder, as the manual import preview lists it. */
export type ManualDiscFolderTitle = {
  id: string;
  durationSeconds: number | null;
  chapterCount: number;
  clipCount: number;
  angleCount: number;
  audioTracks: ManualDiscAudioTrack[];
  subtitleTracks: { language: string | null }[];
  dolbyVision: boolean;
  sameClipsAs: string[];
  sameClipsCopiedTitleId: string | null;
  /**
   * The title this one is a play item or a run of chapters of; asked for
   * only where it is shown.
   */
  partOf?: OpticalTitlePart | null;
  /** Who split its title there, for a run of chapters. */
  pieceOrigin?: OpticalPieceOrigin | null;
  /** The chapters no listed run plays, for a split title. */
  unusedChapters?: OpticalChapterRange[];
  /** The chapters it can be split at; asked for only where it can be. */
  chapters?: OpticalTitleChapter[];
  /** What the disc's menu says about splitting it. */
  splitStatus?: OpticalSplitStatus | null;
  /** How many titles the disc reader made of this title's play items. */
  partCount?: number;
  /**
   * A series disc's play-all, which plays listed titles one after another
   * and is not offered; asked for only where it is shown.
   */
  playAll?: boolean;
  /** A series disc's title that plays two others; it can be chosen. */
  possiblePlayAll?: boolean;
};

/** The titles of a Blu-ray folder to pick the film from, longest first. */
export type ManualDiscFolder = {
  holdReasonCode: string | null;
  automaticTitleId: string | null;
  titleCount: number;
  titles: ManualDiscFolderTitle[];
};

export type ManualImportVideoFacts = {
  containerFormat: string | null;
  videoCodec: string | null;
  audioCodec: string | null;
  videoWidth: number | null;
  videoHeight: number | null;
  durationSeconds: number | null;
  disc?: ManualDiscInventory | null;
  report?: {
    status: string;
    warnings: Pick<MediaProbeWarning, "code" | "message" | "dvdNavigation">[];
  };
};

function formatCodec(value: string): string {
  const normalized = value.trim().toLowerCase();
  const labels: Record<string, string> = {
    ac3: "AC-3",
    av1: "AV1",
    eac3: "E-AC-3",
    h264: "H.264",
    hevc: "HEVC",
    vp9: "VP9",
  };
  return labels[normalized] ?? value.toUpperCase();
}

export function formatManualImportVideoFacts(
  facts: ManualImportVideoFacts | null,
): string {
  if (!facts) return "Media details unavailable for this format";

  const parts: string[] = [];
  if (facts.containerFormat) parts.push(facts.containerFormat);
  if (facts.videoWidth && facts.videoHeight) {
    parts.push(`${facts.videoWidth}×${facts.videoHeight}`);
  }
  if (facts.videoCodec) parts.push(formatCodec(facts.videoCodec));
  if (facts.audioCodec) parts.push(formatCodec(facts.audioCodec));
  if (facts.durationSeconds && facts.durationSeconds > 0) {
    const totalMinutes = Math.round(facts.durationSeconds / 60);
    const hours = Math.floor(totalMinutes / 60);
    const minutes = totalMinutes % 60;
    parts.push(hours > 0 ? `${hours}h ${minutes}m` : `${minutes}m`);
  }
  return parts.join(" · ");
}
