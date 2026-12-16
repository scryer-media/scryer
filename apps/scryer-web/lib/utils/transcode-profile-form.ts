import type {
  TranscodeAudio,
  TranscodeVideoChoices,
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
  TranscodeProfileKind,
  TranscodeQualityPreset,
  TranscodeResolution,
  TranscodeVideo,
  TranscodeVideoFormat,
} from "../graphql/transcoding.ts";

/** The longest profile name the server keeps. */
export const TRANSCODE_PROFILE_NAME_MAX_CHARS = 100;
/** Intermediate video quality, higher is better and larger. */
export const TRANSCODE_QUALITY_SCALE_MIN = 1;
export const TRANSCODE_QUALITY_SCALE_MAX = 10;
/** The audio bitrates per channel Intermediate offers, in kbit/s. */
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
export const TRANSCODE_PROFILE_KINDS: readonly TranscodeProfileKind[] = [
  "ENCODE",
  "REMUX",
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

/**
 * Settings no transcode carries out yet, by their path in the profile input:
 * the server refuses to save a profile that sets one
 * (`TRANSCODE_PROFILE_SETTING_NOT_CARRIED_OUT`), and the editor does not
 * offer them. `video.hdr` covers `TO_SDR` and `audio.format` covers `AAC`.
 * The list is `crates/scryer-application/src/transcode_profiles/
 * not_carried_out.rs`, whose test reads this one.
 */
export const TRANSCODE_SETTINGS_NOT_CARRIED_OUT = [
  "video.hdr",
  "audio.format",
] as const;

/** The video formats an encoder makes. */
export function videoFormatsFor(
  encoder: TranscodeEncoder,
): readonly TranscodeVideoFormat[] {
  return encoder === "IN_SCRYER" ? ["AV_1"] : ["AV_1", "HEVC"];
}

/**
 * The video formats a profile is offered: those some machine of this
 * instance reported it can encode, and `current`, which a picker keeps.
 * While no machine has reported, every format the encoder writes.
 */
export function reportedVideoFormats(
  encoder: TranscodeEncoder,
  choices: TranscodeVideoChoices | null,
  current: TranscodeVideoFormat,
): readonly TranscodeVideoFormat[] {
  const all = videoFormatsFor(encoder);
  if (encoder !== "REMOTE_WORKER" || !choices?.machines.length) return all;
  return all.filter(
    (format) =>
      format === current ||
      machinesFor(choices, format, "PREFER_GPU").length > 0,
  );
}

/**
 * The hardware a profile is offered for `format`: CPU when a machine has a
 * software encoder for it, GPU when one has a hardware encoder that passed
 * its probe, either for Prefer GPU, and `current`, which a picker keeps.
 * While no machine has reported, every choice the encoder offers.
 */
export function reportedHardware(
  encoder: TranscodeEncoder,
  choices: TranscodeVideoChoices | null,
  format: TranscodeVideoFormat,
  current: TranscodeHardware,
): readonly TranscodeHardware[] {
  const all = hardwareChoicesFor(encoder);
  if (encoder !== "REMOTE_WORKER" || !choices?.machines.length) return all;
  return all.filter(
    (hardware) =>
      hardware === current || machinesFor(choices, format, hardware).length > 0,
  );
}

/** The ids of the machines that reported they can encode `format` on `hardware`. */
export function machinesFor(
  choices: TranscodeVideoChoices,
  format: TranscodeVideoFormat,
  hardware: TranscodeHardware,
): string[] {
  const choice = choices.formats.find((entry) => entry.format === format);
  if (!choice) return [];
  const software = hardware === "GPU_ONLY" ? [] : choice.softwareMachineIds;
  const gpu = hardware === "CPU_ONLY" ? [] : choice.hardwareMachineIds;
  return [...new Set([...gpu, ...software])];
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

/** The output sizes a level offers: Simple up to 1080p, Intermediate 2160p. */
export function resolutionsFor(
  level: TranscodeLevel,
): readonly TranscodeResolution[] {
  return level === "SIMPLE"
    ? ["SAME_AS_SOURCE", "P1080", "P720", "P480"]
    : ["SAME_AS_SOURCE", "P2160", "P1080", "P720", "P480"];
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
 * The hardware choices an encoder offers; encoding in Scryer has none. A
 * remote worker offers all three at Simple and Intermediate: with Prefer GPU
 * the form offers the GPU's settings and the encode falls back to the CPU.
 */
export function hardwareChoicesFor(
  encoder: TranscodeEncoder,
): readonly TranscodeHardware[] {
  return encoder === "IN_SCRYER"
    ? ["PREFER_GPU"]
    : ["CPU_ONLY", "PREFER_GPU", "GPU_ONLY"];
}

/** A video setting whose effect depends on whether the encode is on a GPU. */
export type TranscodeGpuSetting = "byContent" | "bitDepth" | "hdr" | "effort";

/**
 * How a GPU encode treats one setting, or one choice of it, and the note its
 * tooltip carries in each GPU mode (`null` for none). With Require GPU a
 * setting the encode ignores or refuses is not offered.
 */
export type TranscodeGpuRule = {
  setting: TranscodeGpuSetting;
  /** The one choice the rule is about, or `null` for the whole setting. */
  choice: string | null;
  preferGpu: string;
  requireGpu: { offered: boolean; note: string | null };
};

/**
 * What the planner does differently on a GPU. Only the software encoders
 * (SVT-AV1, libaom, x265) make 8-bit output or write Dolby Vision, only
 * SVT-AV1 and x265 are tuned by content type, and of the hardware encoders
 * only NVENC is given a speed by effort.
 */
export const TRANSCODE_GPU_RULES: readonly TranscodeGpuRule[] = [
  {
    setting: "byContent",
    choice: null,
    preferGpu: "transcoding.gpu.byContentOnCpu",
    requireGpu: { offered: false, note: null },
  },
  {
    setting: "bitDepth",
    choice: "EIGHT",
    preferGpu: "transcoding.gpu.eightBitOnCpu",
    requireGpu: { offered: false, note: "transcoding.gpu.eightBitRefused" },
  },
  {
    setting: "hdr",
    choice: "KEEP",
    preferGpu: "transcoding.gpu.dolbyVisionOnCpu",
    requireGpu: { offered: true, note: "transcoding.gpu.dolbyVisionRefused" },
  },
  // Simple's HDR, which keeps Dolby Vision as Keep HDR does.
  {
    setting: "hdr",
    choice: "AUTOMATIC",
    preferGpu: "transcoding.gpu.dolbyVisionOnCpu",
    requireGpu: {
      offered: true,
      note: "transcoding.gpu.dolbyVisionRefusedAutomatic",
    },
  },
  {
    setting: "effort",
    choice: null,
    preferGpu: "transcoding.gpu.effortNvencOnly",
    requireGpu: { offered: true, note: "transcoding.gpu.effortNvencOnly" },
  },
];

function gpuRule(
  setting: TranscodeGpuSetting,
  choice: string | null,
): TranscodeGpuRule | undefined {
  return TRANSCODE_GPU_RULES.find(
    (rule) => rule.setting === setting && rule.choice === choice,
  );
}

/** Whether the form offers a setting, or one choice of it, with this hardware. */
export function offeredOnHardware(
  hardware: TranscodeHardware,
  setting: TranscodeGpuSetting,
  choice: string | null = null,
): boolean {
  if (hardware !== "GPU_ONLY") return true;
  return gpuRule(setting, choice)?.requireGpu.offered ?? true;
}

/**
 * The choices of a setting to offer with this hardware. The choice the
 * profile holds stays offered, so a saved profile opens showing it.
 */
export function choicesOnHardware<T extends string>(
  hardware: TranscodeHardware,
  setting: TranscodeGpuSetting,
  choices: readonly T[],
  current: T,
): readonly T[] {
  return choices.filter(
    (choice) =>
      choice === current || offeredOnHardware(hardware, setting, choice),
  );
}

/**
 * The translation key of the note a setting, or one choice of it, carries
 * with this hardware; `null` when it works the same on any encoder.
 */
export function gpuNoteKey(
  hardware: TranscodeHardware,
  setting: TranscodeGpuSetting,
  choice: string | null = null,
): string | null {
  if (hardware === "CPU_ONLY") return null;
  const rule = gpuRule(setting, choice);
  if (rule === undefined) return null;
  return hardware === "PREFER_GPU" ? rule.preferGpu : rule.requireGpu.note;
}

/**
 * The notes on Simple's fixed settings with this hardware, for the hardware
 * field: Simple keeps Dolby Vision, chooses by content type and runs at Slow
 * effort without showing those settings.
 */
export function simpleGpuNoteKeys(hardware: TranscodeHardware): string[] {
  return [
    gpuNoteKey(hardware, "hdr", "AUTOMATIC"),
    gpuNoteKey(hardware, "byContent"),
    gpuNoteKey(hardware, "effort"),
  ].filter((key): key is string => key !== null);
}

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
};

export type AudioDraft = {
  action: TranscodeAudioAction;
  format: TranscodeAudioFormat;
  qualityPreset: TranscodeQualityPreset;
  bitratePerChannelKbps: number;
  channels: TranscodeAudioChannels;
  lossless: TranscodeLosslessAudio;
  languages: TranscodeAudioLanguages;
};

/**
 * A profile as the editor holds it. Switching the kind, the level, or video
 * or audio off keeps what was entered, so switching back restores it; only
 * the input sent leaves it out.
 */
export type TranscodeProfileDraft = {
  id: string | null;
  name: string;
  kind: TranscodeProfileKind;
  encoder: TranscodeEncoder;
  /** The level an Encode profile is at; a Remux profile sends none. */
  level: TranscodeLevel;
  videoOn: boolean;
  video: VideoDraft;
  audioOn: boolean;
  audio: AudioDraft;
  /** Expert's ffmpeg video arguments, as typed. */
  videoArguments: string;
  /** Expert's ffmpeg audio arguments, as typed. */
  audioArguments: string;
};

export function emptyTranscodeProfileDraft(): TranscodeProfileDraft {
  return {
    id: null,
    name: "",
    kind: "ENCODE",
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
    },
    videoArguments: "",
    audioArguments: "",
  };
}

function hasText(value: string | null | undefined): value is string {
  return typeof value === "string" && value.trim() !== "";
}

/** The editor's draft of a saved profile. */
export function draftFromTranscodeProfile(
  profile: TranscodeProfile,
): TranscodeProfileDraft {
  const draft = emptyTranscodeProfileDraft();
  draft.id = profile.id;
  draft.name = profile.name;
  draft.kind = profile.kind;
  draft.encoder = profile.encoder;
  draft.level = profile.level ?? draft.level;
  if (profile.kind === "ENCODE") {
    if (profile.level === "EXPERT") {
      draft.videoOn = hasText(profile.expert?.videoArguments);
      draft.audioOn = hasText(profile.expert?.audioArguments);
    } else {
      draft.videoOn = profile.video !== null;
      draft.audioOn = profile.audio !== null;
    }
  }
  draft.videoArguments = profile.expert?.videoArguments ?? "";
  draft.audioArguments = profile.expert?.audioArguments ?? "";
  const video = profile.video;
  if (video) {
    draft.video = {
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
  }
  const audio = profile.audio;
  if (audio) {
    draft.audio = {
      action: audio.action,
      format: audio.format,
      qualityPreset: audio.qualityPreset ?? draft.audio.qualityPreset,
      bitratePerChannelKbps:
        audio.bitratePerChannelKbps ?? draft.audio.bitratePerChannelKbps,
      channels: audio.channels,
      lossless: audio.lossless,
      languages: audio.languages,
    };
  }
  return draft;
}

/**
 * What a viewer may do with Expert. Expert runs the arguments it is given,
 * so it needs the permission that manages system settings, as SSH hosts do.
 * Without it Expert is not offered, and an Expert profile opens read-only:
 * it can still be moved to Simple or Intermediate, or deleted.
 */
export function transcodeExpertAccess(
  draft: Pick<TranscodeProfileDraft, "kind" | "level">,
  canManageSystem: boolean,
): { offered: boolean; readOnly: boolean } {
  return {
    offered: canManageSystem,
    readOnly:
      !canManageSystem && draft.kind === "ENCODE" && draft.level === "EXPERT",
  };
}

/**
 * Whether a draft differs from the one the editor opened with. Switching the
 * level and back changes nothing, since the draft keeps every level's values.
 */
export function transcodeDraftChanged(
  start: TranscodeProfileDraft,
  current: TranscodeProfileDraft,
): boolean {
  return canonicalJson(start) !== canonicalJson(current);
}

function canonicalJson(value: unknown): string {
  return JSON.stringify(value, (_key, inner: unknown) =>
    inner && typeof inner === "object" && !Array.isArray(inner)
      ? Object.fromEntries(
          Object.entries(inner).sort(([a], [b]) => (a < b ? -1 : 1)),
        )
      : inner,
  );
}

/** Whether two sets of Expert arguments are the same, as sent. */
export function sameExpertArguments(
  a: { videoArguments: string | null; audioArguments: string | null },
  b: { videoArguments: string | null; audioArguments: string | null },
): boolean {
  return (
    a.videoArguments === b.videoArguments &&
    a.audioArguments === b.audioArguments
  );
}

/**
 * Frames and seconds of a passed test, written for `locale` (an app locale
 * code such as `pt_BR`); seconds to one decimal place.
 */
export function formatTestNumbers(
  frames: number,
  seconds: number,
  locale: string | undefined,
): { frames: string; seconds: string } {
  const tag = locale?.replace("_", "-");
  const format = (options: Intl.NumberFormatOptions) => {
    try {
      return new Intl.NumberFormat(tag, options);
    } catch {
      return new Intl.NumberFormat(undefined, options);
    }
  };
  return {
    frames: format({ maximumFractionDigits: 0 }).format(frames),
    seconds: format({
      minimumFractionDigits: 1,
      maximumFractionDigits: 1,
    }).format(seconds),
  };
}

function pick<T>(value: T, allowed: readonly T[]): T {
  return allowed.includes(value) ? value : allowed[0];
}

/**
 * The draft as its encoder and level take it, for the pickers to show and
 * the input to send: a stored choice the encoder or level does not offer
 * reads as one it does, and Simple's fixed settings read as their values.
 * The stored draft is left alone, so a level switched to and back keeps
 * what was entered.
 */
export function effectiveTranscodeProfileDraft(
  draft: TranscodeProfileDraft,
): TranscodeProfileDraft {
  const { encoder, level } = draft;
  const simple = level === "SIMPLE";
  const video: VideoDraft = {
    ...draft.video,
    format: pick(draft.video.format, videoFormatsFor(encoder)),
    resolution: pick(draft.video.resolution, resolutionsFor(level)),
    hdr: pick(draft.video.hdr, hdrChoicesFor(level, draft.video.hdr)),
    hardware: pick(draft.video.hardware, hardwareChoicesFor(encoder)),
    bitDepth: simple ? "TEN" : draft.video.bitDepth,
    effort: simple ? "SLOW" : draft.video.effort,
    byContent: simple || draft.video.byContent,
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

function videoInput(v: VideoDraft, simple: boolean): Record<string, unknown> {
  return {
    format: v.format,
    resolution: v.resolution,
    qualityPreset: simple ? v.qualityPreset : null,
    qualityScale: simple ? null : v.qualityScale,
    hdr: v.hdr,
    bitDepth: v.bitDepth,
    effort: v.effort,
    hardware: v.hardware,
    byContent: v.byContent,
  };
}

function audioInput(a: AudioDraft, simple: boolean): Record<string, unknown> {
  return {
    action: a.action,
    format: a.format,
    qualityPreset: simple ? a.qualityPreset : null,
    bitratePerChannelKbps: simple ? null : a.bitratePerChannelKbps,
    channels: a.channels,
    lossless: a.lossless,
    languages: a.languages,
  };
}

/** The `TranscodeExpertInput` of a draft: blank or switched-off sides are null. */
export function transcodeExpertInput(draft: TranscodeProfileDraft): {
  videoArguments: string | null;
  audioArguments: string | null;
} {
  return {
    videoArguments:
      draft.videoOn && hasText(draft.videoArguments)
        ? draft.videoArguments.trim()
        : null,
    audioArguments:
      draft.audioOn && hasText(draft.audioArguments)
        ? draft.audioArguments.trim()
        : null,
  };
}

/**
 * Why a draft cannot be saved as it stands. An Encode profile that encodes
 * neither video nor audio would copy the file unchanged, which is what Remux
 * is for; it is refused here rather than saved as a hidden remux.
 */
export type TranscodeDraftProblem =
  | "NOTHING_ENCODED"
  /** Expert video is switched on with no arguments. */
  | "VIDEO_ARGUMENTS_BLANK"
  /** Expert audio is switched on with no arguments. */
  | "AUDIO_ARGUMENTS_BLANK";

export type TranscodeProfileInputResult =
  | { ok: true; input: Record<string, unknown> }
  | { ok: false; problem: TranscodeDraftProblem };

/**
 * The `TranscodeProfileInput` for a draft. A Remux profile sends its name and
 * encoder only; Expert sends its arguments and no modelled settings; Simple
 * and Intermediate send the settings their level takes for each side that is
 * on.
 */
export function transcodeProfileInput(
  draft: TranscodeProfileDraft,
): TranscodeProfileInputResult {
  const normalized = effectiveTranscodeProfileDraft(draft);
  const { encoder, level, kind } = normalized;
  const name = normalized.name.trim();
  if (kind === "REMUX") {
    return {
      ok: true,
      input: {
        name,
        kind,
        encoder,
        level: null,
        video: null,
        audio: null,
        expert: null,
      },
    };
  }
  if (level === "EXPERT") {
    // A side switched on is meant to be encoded; blank, it is refused rather
    // than copied.
    if (normalized.videoOn && !hasText(normalized.videoArguments)) {
      return { ok: false, problem: "VIDEO_ARGUMENTS_BLANK" };
    }
    if (normalized.audioOn && !hasText(normalized.audioArguments)) {
      return { ok: false, problem: "AUDIO_ARGUMENTS_BLANK" };
    }
    const expert = transcodeExpertInput(normalized);
    if (expert.videoArguments === null && expert.audioArguments === null) {
      return { ok: false, problem: "NOTHING_ENCODED" };
    }
    return {
      ok: true,
      input: { name, kind, encoder, level, video: null, audio: null, expert },
    };
  }
  if (!normalized.videoOn && !normalized.audioOn) {
    return { ok: false, problem: "NOTHING_ENCODED" };
  }
  const simple = level === "SIMPLE";
  return {
    ok: true,
    input: {
      name,
      kind,
      encoder,
      level,
      video: normalized.videoOn ? videoInput(normalized.video, simple) : null,
      audio: normalized.audioOn ? audioInput(normalized.audio, simple) : null,
      expert: null,
    },
  };
}

type Translate = (
  key: string,
  values?: Record<string, string | number | boolean | null | undefined>,
) => string;

/** What the profiles table says a profile does to the video. */
export function transcodeVideoSummary(
  profile: Pick<TranscodeProfile, "kind" | "level" | "video">,
  t: Translate,
): string {
  if (profile.kind === "REMUX") return t("transcoding.profile.copiedUnchanged");
  if (profile.level === "EXPERT") {
    return t("transcoding.profile.customArguments");
  }
  const video: TranscodeVideo | null = profile.video;
  if (!video) return t("transcoding.profile.videoCopied");
  const parts = [t(`transcoding.videoFormat.${video.format}`)];
  if (video.resolution !== "SAME_AS_SOURCE") {
    parts.push(t(`transcoding.resolution.${video.resolution}`));
  }
  if (profile.level === "SIMPLE" && video.qualityPreset) {
    parts.push(t(`transcoding.qualityPreset.${video.qualityPreset}`));
  } else if (video.qualityScale !== null) {
    parts.push(
      t("transcoding.profile.qualityValue", { value: video.qualityScale }),
    );
    parts.push(t(`transcoding.bitDepth.${video.bitDepth}`));
  }
  return parts.join(" · ");
}

/** What the profiles table says a profile does to the audio. */
export function transcodeAudioSummary(
  profile: Pick<TranscodeProfile, "kind" | "level" | "audio">,
  t: Translate,
): string {
  if (profile.kind === "REMUX") return t("transcoding.profile.copiedUnchanged");
  if (profile.level === "EXPERT") {
    return t("transcoding.profile.customArguments");
  }
  const audio: TranscodeAudio | null = profile.audio;
  if (!audio) return t("transcoding.profile.audioCopied");
  return [
    t(`transcoding.audioFormat.${audio.format}`),
    t(`transcoding.audioAction.${audio.action}`),
  ].join(" · ");
}

/**
 * How a picker names a transcode profile. A Remux profile says so beside its
 * name, since it applies to Blu-ray discs only.
 */
export function transcodeProfileOptionLabel(
  profile: Pick<TranscodeProfile, "name" | "kind">,
  t: Translate,
): string {
  return profile.kind === "REMUX"
    ? `${profile.name} · ${t("transcoding.profile.kind.REMUX")}`
    : profile.name;
}
