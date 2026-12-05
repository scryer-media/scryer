import type { ScheduleWeekdayValue } from "../types/scripts.ts";

/** Where a transcode profile's encodes run. */
export type TranscodeEncoder = "IN_SCRYER" | "REMOTE_WORKER";
/** How many of a profile's settings the editor offers. */
export type TranscodeLevel = "SIMPLE" | "INTERMEDIATE" | "EXPERT";
export type TranscodeVideoFormat = "AV_1" | "HEVC";
export type TranscodeResolution =
  "SAME_AS_SOURCE" | "P2160" | "P1080" | "P720" | "P480";
export type TranscodeQualityPreset = "HIGH" | "BALANCED" | "SMALL_FILE";
export type TranscodeHdr =
  "AUTOMATIC" | "TO_SDR" | "KEEP" | "KEEP_DROP_DOLBY_VISION";
export type TranscodeBitDepth = "TEN" | "EIGHT" | "SAME_AS_SOURCE";
export type TranscodeEffort = "SLOW" | "NORMAL" | "FAST";
export type TranscodeHardware = "PREFER_GPU" | "GPU_ONLY" | "CPU_ONLY";
export type TranscodeAudioAction = "CONVERT_EVERY_TRACK" | "ADD_STEREO_TRACK";
export type TranscodeAudioFormat = "OPUS" | "AAC";
export type TranscodeAudioChannels =
  "STEREO" | "SAME_AS_SOURCE" | "SURROUND_51";
export type TranscodeLosslessAudio = "KEEP" | "CONVERT";
export type TranscodeAudioLanguages = "ALL" | "ORIGINAL_AND_USER";
export type Rav1eTune = "PSNR" | "PSYCHOVISUAL";
/** What happens to the original file once its transcode is in the library. */
export type TranscodeOriginal = "KEEP" | "DELETE";

export type FfmpegVideoSettings = {
  encoder: string | null;
  crf: number | null;
  preset: string | null;
  filmGrain: number | null;
  tune: string | null;
  keyframeInterval: number | null;
  pixelFormat: string | null;
  toneMap: string | null;
  scaler: string | null;
  deinterlace: boolean;
  encoderParams: string | null;
  extraArgs: string | null;
};

export type FfmpegAudioSettings = {
  encoder: string | null;
  bitrateKbps: number | null;
  vbr: string | null;
  frameDuration: string | null;
  application: string | null;
  downmix: string | null;
  loudness: string | null;
  trackRule: string | null;
  extraArgs: string | null;
};

export type Rav1eSettings = {
  speed: number | null;
  quantizer: number | null;
  tiles: number | null;
  minKeyframeInterval: number | null;
  maxKeyframeInterval: number | null;
  tune: Rav1eTune | null;
  filmGrain: number | null;
  lowLatency: boolean;
};

export type TranscodeVideo = {
  format: TranscodeVideoFormat;
  resolution: TranscodeResolution;
  qualityPreset: TranscodeQualityPreset | null;
  qualityScale: number | null;
  hdr: TranscodeHdr;
  bitDepth: TranscodeBitDepth;
  effort: TranscodeEffort;
  hardware: TranscodeHardware;
  ffmpeg: FfmpegVideoSettings | null;
  rav1E: Rav1eSettings | null;
};

export type TranscodeAudio = {
  action: TranscodeAudioAction;
  format: TranscodeAudioFormat;
  qualityPreset: TranscodeQualityPreset | null;
  bitratePerChannelKbps: number | null;
  channels: TranscodeAudioChannels;
  lossless: TranscodeLosslessAudio;
  languages: TranscodeAudioLanguages;
  ffmpeg: FfmpegAudioSettings | null;
};

export type TranscodeProfile = {
  id: string;
  name: string;
  encoder: TranscodeEncoder;
  level: TranscodeLevel;
  video: TranscodeVideo | null;
  audio: TranscodeAudio | null;
};

/** A quality profile's choice of transcode profile. */
export type QualityProfileTranscoding = {
  qualityProfileId: string;
  transcodeProfileId: string;
  original: TranscodeOriginal;
};

export type TranscodeWindow = {
  days: ScheduleWeekdayValue[];
  startLocal: string;
  endLocal: string;
};

export type TranscodeSettings = {
  paused: boolean;
  windows: TranscodeWindow[];
  allowedNow: boolean;
  blockedBy: "PAUSED" | "OUTSIDE_WINDOW" | null;
  changesAt: string | null;
};

export type TranscodeWorkerStatus =
  | "REVOKED"
  | "AWAITING_ENROLMENT"
  | "ENROLMENT_EXPIRED"
  | "NEVER_CONNECTED"
  | "SEEN";

export type TranscodeWorkerStanding =
  | "NOT_REPORTED"
  | "REFUSED"
  | "TOO_NEW"
  | "LATEST_UNKNOWN"
  | "CURRENT"
  | "BEHIND";

export type TranscodeWorkerCheckIn = {
  runtime: "CONTAINER" | "NATIVE" | "UNKNOWN";
  osName: string | null;
  osVersion: string | null;
  architecture: string | null;
  cpuModel: string | null;
  cpuThreads: number | null;
  memoryTotalBytes: number | null;
  scratchTotalBytes: number | null;
  scratchFreeBytes: number | null;
  ffmpegFound: boolean;
  ffmpegVersion: string | null;
  encodersOffered: string[];
  hardwareEncodersPassed: string[];
  healthProblems: string[];
};

/** A problem Scryer found in a worker's check-in, with its facts. */
export type TranscodeWorkerProblem = {
  code: string;
  ffmpegRelease: string | null;
  minimumFfmpegRelease: string;
};

/** Where a worker's ffmpeg came from. */
export type TranscodeWorkerFfmpegSource =
  | "BUNDLED"
  | "OPERATOR"
  | "PATH"
  | "JELLYFIN"
  | "UNKNOWN";

export type TranscodeWorker = {
  id: string;
  name: string;
  status: TranscodeWorkerStatus;
  standing: TranscodeWorkerStanding;
  enrolmentExpiresAt: string | null;
  lastSeenAt: string | null;
  workerVersion: string | null;
  busy: boolean;
  takesJobs: boolean;
  /** Whether the worker link holds a connection from it now. */
  connected: boolean;
  problems: TranscodeWorkerProblem[];
  ffmpegRelease: string | null;
  ffmpegSource: TranscodeWorkerFfmpegSource;
  checkIn: TranscodeWorkerCheckIn | null;
};

export type TranscodeWorkers = {
  workers: TranscodeWorker[];
  latestReleaseState: "UNKNOWN" | "NO_RELEASES" | "KNOWN";
  latestVersion: string | null;
};

const PROFILE_FIELDS = `
    id
    name
    encoder
    level
    video {
      format resolution qualityPreset qualityScale hdr bitDepth effort hardware
      ffmpeg {
        encoder crf preset filmGrain tune keyframeInterval pixelFormat toneMap
        scaler deinterlace encoderParams extraArgs
      }
      rav1E {
        speed quantizer tiles minKeyframeInterval maxKeyframeInterval tune
        filmGrain lowLatency
      }
    }
    audio {
      action format qualityPreset bitratePerChannelKbps channels lossless languages
      ffmpeg {
        encoder bitrateKbps vbr frameDuration application downmix loudness
        trackRule extraArgs
      }
    }`;

const SETTINGS_FIELDS = `
    paused
    windows { days startLocal endLocal }
    allowedNow
    blockedBy
    changesAt`;

const WORKER_FIELDS = `
    id
    name
    status
    standing
    enrolmentExpiresAt
    lastSeenAt
    workerVersion
    busy
    takesJobs
    connected
    problems { code ffmpegRelease minimumFfmpegRelease }
    ffmpegRelease
    ffmpegSource
    checkIn {
      runtime osName osVersion architecture cpuModel cpuThreads memoryTotalBytes
      scratchTotalBytes scratchFreeBytes ffmpegFound ffmpegVersion
      encodersOffered hardwareEncodersPassed healthProblems
    }`;

export const transcodeProfilesQuery = `query TranscodeProfiles {
  transcodeProfiles {${PROFILE_FIELDS}
  }
}`;

/** The profile names a quality profile's picker offers, and the choices made. */
export const qualityProfileTranscodingQuery = `query QualityProfileTranscoding {
  transcodeProfiles { id name }
  qualityProfileTranscodings { qualityProfileId transcodeProfileId original }
}`;

export const transcodeSettingsQuery = `query TranscodeSettings {
  transcodeSettings {${SETTINGS_FIELDS}
  }
}`;

export const transcodeWorkersQuery = `query TranscodeWorkers {
  transcodeWorkers {
    latestReleaseState
    latestVersion
    workers {${WORKER_FIELDS}
    }
  }
}`;

export const createTranscodeProfileMutation = `mutation CreateTranscodeProfile($input: TranscodeProfileInput!) {
  createTranscodeProfile(input: $input) {${PROFILE_FIELDS}
  }
}`;

export const updateTranscodeProfileMutation = `mutation UpdateTranscodeProfile($id: ID!, $input: TranscodeProfileInput!) {
  updateTranscodeProfile(id: $id, input: $input) {${PROFILE_FIELDS}
  }
}`;

export const deleteTranscodeProfileMutation = `mutation DeleteTranscodeProfile($id: ID!) {
  deleteTranscodeProfile(id: $id)
}`;

export const setQualityProfileTranscodingMutation = `mutation SetQualityProfileTranscoding($qualityProfileId: ID!, $transcodeProfileId: ID, $original: TranscodeOriginalValue) {
  setQualityProfileTranscoding(qualityProfileId: $qualityProfileId, transcodeProfileId: $transcodeProfileId, original: $original) {
    qualityProfileId
    transcodeProfileId
    original
  }
}`;

export const updateTranscodeSettingsMutation = `mutation UpdateTranscodeSettings($input: UpdateTranscodeSettingsInput!) {
  updateTranscodeSettings(input: $input) {${SETTINGS_FIELDS}
  }
}`;

export const registerTranscodeWorkerMutation = `mutation RegisterTranscodeWorker($name: String!) {
  registerTranscodeWorker(name: $name) {
    enrolmentToken
    enrolmentString
    worker {${WORKER_FIELDS}
    }
  }
}`;

export const renameTranscodeWorkerMutation = `mutation RenameTranscodeWorker($id: ID!, $name: String!) {
  renameTranscodeWorker(id: $id, name: $name) {${WORKER_FIELDS}
  }
}`;

export const revokeTranscodeWorkerMutation = `mutation RevokeTranscodeWorker($id: ID!) {
  revokeTranscodeWorker(id: $id) {${WORKER_FIELDS}
  }
}`;

export const removeTranscodeWorkerMutation = `mutation RemoveTranscodeWorker($id: ID!) {
  removeTranscodeWorker(id: $id)
}`;
