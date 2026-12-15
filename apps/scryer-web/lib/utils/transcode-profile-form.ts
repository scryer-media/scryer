import type {
  Rav1eTune,
  TranscodeAudioAction,
  TranscodeAudioChannels,
  TranscodeAudioFormat,
  TranscodeAudioLanguages,
  TranscodeBitDepth,
  TranscodeEffort,
  TranscodeEncoder,
  TranscodeHardware,
  TranscodeHdr,
  TranscodeLevel,
  TranscodeLosslessAudio,
  TranscodeProfile,
  TranscodeQualityPreset,
  TranscodeResolution,
  TranscodeVideoFormat,
} from "../graphql/transcoding.ts";

/** The longest profile name the server keeps. */
export const TRANSCODE_PROFILE_NAME_MAX_CHARS = 100;
/** Intermediate and Expert video quality, higher is better and larger. */
export const TRANSCODE_QUALITY_SCALE_MIN = 1;
export const TRANSCODE_QUALITY_SCALE_MAX = 10;
/** The audio bitrates per channel Intermediate and Expert offer, in kbit/s. */
export const TRANSCODE_AUDIO_BITRATES_PER_CHANNEL_KBPS = [
  32, 48, 64, 80, 96, 128, 160,
] as const;

/**
 * The encoders a profile is offered. Encoding in Scryer is to be done in a
 * future phase and is left out until then.
 */
export const TRANSCODE_ENCODERS: readonly TranscodeEncoder[] = [
  "REMOTE_WORKER",
];
export const TRANSCODE_LEVELS: readonly TranscodeLevel[] = [
  "SIMPLE",
  "INTERMEDIATE",
  "EXPERT",
];
export const TRANSCODE_QUALITY_PRESETS: readonly TranscodeQualityPreset[] = [
  "HIGH",
  "BALANCED",
  "SMALL_FILE",
];
export const TRANSCODE_BIT_DEPTHS: readonly TranscodeBitDepth[] = [
  "TEN",
  "EIGHT",
  "SAME_AS_SOURCE",
];
export const TRANSCODE_EFFORTS: readonly TranscodeEffort[] = [
  "SLOW",
  "NORMAL",
  "FAST",
];
export const TRANSCODE_AUDIO_ACTIONS: readonly TranscodeAudioAction[] = [
  "CONVERT_EVERY_TRACK",
  "ADD_STEREO_TRACK",
];
export const TRANSCODE_AUDIO_FORMATS: readonly TranscodeAudioFormat[] = [
  "OPUS",
  "AAC",
];
export const TRANSCODE_AUDIO_CHANNELS: readonly TranscodeAudioChannels[] = [
  "SAME_AS_SOURCE",
  "STEREO",
  "SURROUND_51",
];
export const TRANSCODE_LOSSLESS_AUDIO: readonly TranscodeLosslessAudio[] = [
  "KEEP",
  "CONVERT",
];
export const TRANSCODE_AUDIO_LANGUAGES: readonly TranscodeAudioLanguages[] = [
  "ALL",
  "ORIGINAL_AND_USER",
];
export const RAV1E_TUNES: readonly Rav1eTune[] = ["PSYCHOVISUAL", "PSNR"];

/**
 * Settings no transcode carries out yet, by their path in the profile input:
 * the server refuses to save a profile that sets one
 * (`TRANSCODE_PROFILE_SETTING_NOT_CARRIED_OUT`), and the editor does not
 * offer them. `video.resolution` covers every size but the source's,
 * `video.hdr` covers `TO_SDR`, and `audio.format` covers `AAC`; the rest are
 * expert settings. The list is `crates/scryer-application/src/
 * transcode_profiles/not_carried_out.rs`, whose test reads this one.
 */
export const TRANSCODE_SETTINGS_NOT_CARRIED_OUT = [
  "video.resolution",
  "video.hdr",
  "video.ffmpeg.tune",
  "video.ffmpeg.pixelFormat",
  "video.ffmpeg.toneMap",
  "video.ffmpeg.scaler",
  "video.ffmpeg.deinterlace",
  "video.ffmpeg.encoderParams",
  "video.ffmpeg.extraArgs",
  "audio.format",
  "audio.ffmpeg.vbr",
  "audio.ffmpeg.frameDuration",
  "audio.ffmpeg.application",
  "audio.ffmpeg.downmix",
  "audio.ffmpeg.loudness",
  "audio.ffmpeg.trackRule",
  "audio.ffmpeg.extraArgs",
] as const;

/** The video formats an encoder makes. */
export function videoFormatsFor(
  encoder: TranscodeEncoder,
): readonly TranscodeVideoFormat[] {
  return encoder === "IN_SCRYER" ? ["AV_1"] : ["AV_1", "HEVC"];
}

const NOT_CARRIED_OUT: ReadonlySet<string> = new Set(
  TRANSCODE_SETTINGS_NOT_CARRIED_OUT,
);

/** Whether a transcode carries out the setting at `path` when it is set. */
export function transcodeSettingCarriedOut(path: string): boolean {
  return !NOT_CARRIED_OUT.has(path);
}

/**
 * The choices to offer: those a transcode carries out, and `current` when it
 * is one the level takes but no transcode carries out, so a profile saved
 * with it opens showing it and can be moved off it.
 */
function offered<T>(
  all: readonly T[],
  carriedOut: readonly T[],
  current: T | undefined,
): readonly T[] {
  return current !== undefined &&
    all.includes(current) &&
    !carriedOut.includes(current)
    ? [...carriedOut, current]
    : carriedOut;
}

/**
 * The output sizes to offer. Simple takes sizes up to 1080p and the other
 * levels up to 2160p, but no transcode scales yet, so only the source's size
 * is offered (`video.resolution`).
 */
export function resolutionsFor(
  level: TranscodeLevel,
  current?: TranscodeResolution,
): readonly TranscodeResolution[] {
  const all: readonly TranscodeResolution[] =
    level === "SIMPLE"
      ? ["SAME_AS_SOURCE", "P1080", "P720", "P480"]
      : ["SAME_AS_SOURCE", "P2160", "P1080", "P720", "P480"];
  return offered(all, ["SAME_AS_SOURCE"], current);
}

/**
 * The HDR handling to offer; Simple decides it automatically. No transcode
 * tone maps to SDR yet (`video.hdr`).
 */
export function hdrChoicesFor(
  level: TranscodeLevel,
  current?: TranscodeHdr,
): readonly TranscodeHdr[] {
  if (level === "SIMPLE") return ["AUTOMATIC"];
  return offered<TranscodeHdr>(
    ["KEEP", "KEEP_DROP_DOLBY_VISION", "TO_SDR"],
    ["KEEP", "KEEP_DROP_DOLBY_VISION"],
    current,
  );
}

/** The audio formats to offer. No transcode encodes AAC yet (`audio.format`). */
export function audioFormatsFor(
  current?: TranscodeAudioFormat,
): readonly TranscodeAudioFormat[] {
  return offered(TRANSCODE_AUDIO_FORMATS, ["OPUS"], current);
}

/**
 * The expert settings to show: those a transcode carries out, and any other
 * that holds a value, so it can be cleared.
 */
export function shownExpertFields<K extends string>(
  path: string,
  keys: readonly K[],
  values: Record<K, string>,
): readonly K[] {
  return keys.filter(
    (key) =>
      transcodeSettingCarriedOut(`${path}.${key}`) || values[key].trim() !== "",
  );
}

/** The hardware choices an encoder offers; encoding in Scryer has none. */
export function hardwareChoicesFor(
  encoder: TranscodeEncoder,
  level: TranscodeLevel,
): readonly TranscodeHardware[] {
  return encoder === "IN_SCRYER" || level === "SIMPLE"
    ? ["PREFER_GPU"]
    : ["PREFER_GPU", "GPU_ONLY", "CPU_ONLY"];
}

/** The expert ffmpeg video settings, each as typed into its field. */
export const FFMPEG_VIDEO_FIELDS = [
  "encoder",
  "crf",
  "preset",
  "filmGrain",
  "tune",
  "keyframeInterval",
  "pixelFormat",
  "toneMap",
  "scaler",
  "encoderParams",
  "extraArgs",
  "maxBitrateKbps",
  "bufferKbits",
] as const;
export type FfmpegVideoField = (typeof FFMPEG_VIDEO_FIELDS)[number];
const FFMPEG_VIDEO_NUMBERS: ReadonlySet<FfmpegVideoField> = new Set([
  "crf",
  "filmGrain",
  "keyframeInterval",
  "maxBitrateKbps",
  "bufferKbits",
]);

/** The expert ffmpeg audio settings, each as typed into its field. */
export const FFMPEG_AUDIO_FIELDS = [
  "encoder",
  "bitrateKbps",
  "vbr",
  "frameDuration",
  "application",
  "downmix",
  "loudness",
  "trackRule",
  "extraArgs",
] as const;
export type FfmpegAudioField = (typeof FFMPEG_AUDIO_FIELDS)[number];
const FFMPEG_AUDIO_NUMBERS: ReadonlySet<FfmpegAudioField> = new Set([
  "bitrateKbps",
]);

/** The expert rav1e number settings, each as typed into its field. */
export const RAV1E_NUMBER_FIELDS = [
  "speed",
  "quantizer",
  "tiles",
  "minKeyframeInterval",
  "maxKeyframeInterval",
  "filmGrain",
] as const;
export type Rav1eNumberField = (typeof RAV1E_NUMBER_FIELDS)[number];

export type VideoDraft = {
  format: TranscodeVideoFormat;
  resolution: TranscodeResolution;
  qualityPreset: TranscodeQualityPreset;
  qualityScale: number;
  hdr: TranscodeHdr;
  bitDepth: TranscodeBitDepth;
  effort: TranscodeEffort;
  hardware: TranscodeHardware;
  byContent: boolean;
  ffmpeg: Record<FfmpegVideoField, string>;
  deinterlace: boolean;
  rav1e: Record<Rav1eNumberField, string>;
  rav1eTune: Rav1eTune | "";
  rav1eLowLatency: boolean;
};

export type AudioDraft = {
  action: TranscodeAudioAction;
  format: TranscodeAudioFormat;
  qualityPreset: TranscodeQualityPreset;
  bitratePerChannelKbps: number;
  channels: TranscodeAudioChannels;
  lossless: TranscodeLosslessAudio;
  languages: TranscodeAudioLanguages;
  ffmpeg: Record<FfmpegAudioField, string>;
};

/**
 * A profile as the editor holds it. Turning video or audio off keeps what was
 * entered, so turning it back on restores it; only the input sent leaves it out.
 */
export type TranscodeProfileDraft = {
  id: string | null;
  name: string;
  encoder: TranscodeEncoder;
  level: TranscodeLevel;
  videoOn: boolean;
  video: VideoDraft;
  audioOn: boolean;
  audio: AudioDraft;
};

function blankRecord<K extends string>(keys: readonly K[]): Record<K, string> {
  return Object.fromEntries(keys.map((key) => [key, ""])) as Record<K, string>;
}

function text(value: string | number | null | undefined): string {
  return value === null || value === undefined ? "" : String(value);
}

export function emptyTranscodeProfileDraft(): TranscodeProfileDraft {
  return {
    id: null,
    name: "",
    encoder: "REMOTE_WORKER",
    level: "SIMPLE",
    videoOn: true,
    video: {
      format: "AV_1",
      resolution: "SAME_AS_SOURCE",
      qualityPreset: "BALANCED",
      qualityScale: 7,
      hdr: "AUTOMATIC",
      bitDepth: "TEN",
      effort: "SLOW",
      hardware: "PREFER_GPU",
      byContent: true,
      ffmpeg: blankRecord(FFMPEG_VIDEO_FIELDS),
      deinterlace: false,
      rav1e: blankRecord(RAV1E_NUMBER_FIELDS),
      rav1eTune: "",
      rav1eLowLatency: false,
    },
    audioOn: false,
    audio: {
      action: "CONVERT_EVERY_TRACK",
      format: "OPUS",
      qualityPreset: "BALANCED",
      bitratePerChannelKbps: 64,
      channels: "SAME_AS_SOURCE",
      lossless: "KEEP",
      languages: "ALL",
      ffmpeg: blankRecord(FFMPEG_AUDIO_FIELDS),
    },
  };
}

/** The editor's draft of a saved profile. */
export function draftFromTranscodeProfile(
  profile: TranscodeProfile,
): TranscodeProfileDraft {
  const draft = emptyTranscodeProfileDraft();
  draft.id = profile.id;
  draft.name = profile.name;
  draft.encoder = profile.encoder;
  draft.level = profile.level;
  draft.videoOn = profile.video !== null;
  draft.audioOn = profile.audio !== null;
  const video = profile.video;
  if (video) {
    draft.video = {
      ...draft.video,
      format: video.format,
      resolution: video.resolution,
      qualityPreset: video.qualityPreset ?? draft.video.qualityPreset,
      qualityScale: video.qualityScale ?? draft.video.qualityScale,
      hdr: video.hdr,
      bitDepth: video.bitDepth,
      effort: video.effort,
      hardware: video.hardware,
      byContent: video.byContent,
    };
    if (video.ffmpeg) {
      const ffmpeg = video.ffmpeg;
      draft.video.ffmpeg = Object.fromEntries(
        FFMPEG_VIDEO_FIELDS.map((key) => [key, text(ffmpeg[key])]),
      ) as Record<FfmpegVideoField, string>;
      draft.video.deinterlace = ffmpeg.deinterlace;
    }
    if (video.rav1E) {
      const rav1e = video.rav1E;
      draft.video.rav1e = Object.fromEntries(
        RAV1E_NUMBER_FIELDS.map((key) => [key, text(rav1e[key])]),
      ) as Record<Rav1eNumberField, string>;
      draft.video.rav1eTune = rav1e.tune ?? "";
      draft.video.rav1eLowLatency = rav1e.lowLatency;
    }
  }
  const audio = profile.audio;
  if (audio) {
    draft.audio = {
      ...draft.audio,
      action: audio.action,
      format: audio.format,
      qualityPreset: audio.qualityPreset ?? draft.audio.qualityPreset,
      bitratePerChannelKbps:
        audio.bitratePerChannelKbps ?? draft.audio.bitratePerChannelKbps,
      channels: audio.channels,
      lossless: audio.lossless,
      languages: audio.languages,
    };
    if (audio.ffmpeg) {
      const ffmpeg = audio.ffmpeg;
      draft.audio.ffmpeg = Object.fromEntries(
        FFMPEG_AUDIO_FIELDS.map((key) => [key, text(ffmpeg[key])]),
      ) as Record<FfmpegAudioField, string>;
    }
  }
  return normalizeTranscodeProfileDraft(draft);
}

function pick<T>(value: T, allowed: readonly T[]): T {
  return allowed.includes(value) ? value : allowed[0];
}

/**
 * Brings every choice in line with the draft's encoder and level, after
 * either changes: what the encoder does not offer moves to what it does, and
 * Simple's fixed settings return to their values.
 */
export function normalizeTranscodeProfileDraft(
  draft: TranscodeProfileDraft,
): TranscodeProfileDraft {
  const { encoder, level } = draft;
  const simple = level === "SIMPLE";
  const video: VideoDraft = {
    ...draft.video,
    format: pick(draft.video.format, videoFormatsFor(encoder)),
    resolution: pick(
      draft.video.resolution,
      resolutionsFor(level, draft.video.resolution),
    ),
    hdr: pick(draft.video.hdr, hdrChoicesFor(level, draft.video.hdr)),
    hardware: pick(draft.video.hardware, hardwareChoicesFor(encoder, level)),
    bitDepth: simple ? "TEN" : draft.video.bitDepth,
    effort: simple ? "SLOW" : draft.video.effort,
    byContent: simple || (level !== "EXPERT" && draft.video.byContent),
  };
  const audio: AudioDraft = simple
    ? {
        ...draft.audio,
        format: "OPUS",
        channels: "SAME_AS_SOURCE",
        lossless: "KEEP",
        languages: "ALL",
      }
    : {
        ...draft.audio,
        bitratePerChannelKbps: pick(
          draft.audio.bitratePerChannelKbps,
          TRANSCODE_AUDIO_BITRATES_PER_CHANNEL_KBPS as readonly number[],
        ),
      };
  return { ...draft, video, audio };
}

/** A typed number that is not a whole number, by the setting's input path. */
export class TranscodeDraftNumberError extends Error {
  readonly field: string;

  constructor(field: string) {
    super(field);
    this.field = field;
  }
}

function wholeNumber(value: string, field: string): number | null {
  const trimmed = value.trim();
  if (trimmed === "") return null;
  const parsed = Number(trimmed);
  if (!Number.isSafeInteger(parsed)) {
    throw new TranscodeDraftNumberError(field);
  }
  return parsed;
}

function optionalText(value: string): string | null {
  const trimmed = value.trim();
  return trimmed === "" ? null : trimmed;
}

type InputRecord = Record<string, string | number | boolean | null>;

function expertInput<K extends string>(
  values: Record<K, string>,
  keys: readonly K[],
  numbers: ReadonlySet<K>,
  path: string,
): InputRecord {
  const input: InputRecord = {};
  for (const key of keys) {
    input[key] = numbers.has(key)
      ? wholeNumber(values[key], `${path}.${key}`)
      : optionalText(values[key]);
  }
  return input;
}

function anySet(input: InputRecord): boolean {
  return Object.values(input).some(
    (value) => value !== null && value !== false,
  );
}

/**
 * The `TranscodeProfileInput` for a draft. Only the settings the draft's level
 * and encoder take are sent; expert settings left blank are left out. Throws
 * `TranscodeDraftNumberError` when a typed number is not a whole number.
 */
export function transcodeProfileInput(
  draft: TranscodeProfileDraft,
): Record<string, unknown> {
  const normalized = normalizeTranscodeProfileDraft(draft);
  const { encoder, level } = normalized;
  const simple = level === "SIMPLE";
  const expert = level === "EXPERT";
  const inScryer = encoder === "IN_SCRYER";

  let video: Record<string, unknown> | null = null;
  if (normalized.videoOn) {
    const v = normalized.video;
    video = {
      format: v.format,
      resolution: v.resolution,
      qualityPreset: simple ? v.qualityPreset : null,
      qualityScale: simple ? null : v.qualityScale,
      hdr: v.hdr,
      bitDepth: v.bitDepth,
      effort: v.effort,
      hardware: v.hardware,
      byContent: v.byContent,
      ffmpeg: null,
      rav1E: null,
    };
    if (expert && !inScryer) {
      const ffmpeg = {
        ...expertInput(
          v.ffmpeg,
          FFMPEG_VIDEO_FIELDS,
          FFMPEG_VIDEO_NUMBERS,
          "video.ffmpeg",
        ),
        deinterlace: v.deinterlace,
      };
      if (anySet(ffmpeg)) video.ffmpeg = ffmpeg;
    }
    if (expert && inScryer) {
      const rav1e = {
        ...expertInput(
          v.rav1e,
          RAV1E_NUMBER_FIELDS,
          new Set(RAV1E_NUMBER_FIELDS),
          "video.rav1e",
        ),
        tune: v.rav1eTune === "" ? null : v.rav1eTune,
        lowLatency: v.rav1eLowLatency,
      };
      if (anySet(rav1e)) video.rav1E = rav1e;
    }
  }

  let audio: Record<string, unknown> | null = null;
  if (normalized.audioOn) {
    const a = normalized.audio;
    audio = {
      action: a.action,
      format: a.format,
      qualityPreset: simple ? a.qualityPreset : null,
      bitratePerChannelKbps: simple ? null : a.bitratePerChannelKbps,
      channels: a.channels,
      lossless: a.lossless,
      languages: a.languages,
      ffmpeg: null,
    };
    if (expert && !inScryer) {
      const ffmpeg = expertInput(
        a.ffmpeg,
        FFMPEG_AUDIO_FIELDS,
        FFMPEG_AUDIO_NUMBERS,
        "audio.ffmpeg",
      );
      if (anySet(ffmpeg)) audio.ffmpeg = ffmpeg;
    }
  }

  return {
    name: normalized.name.trim(),
    encoder,
    level,
    video,
    audio,
  };
}
