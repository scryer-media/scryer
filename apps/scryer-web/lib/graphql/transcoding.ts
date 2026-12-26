import type { ScheduleWeekdayValue } from "../types/scripts.ts";

/** How many of a profile's settings the editor offers. */
export type TranscodeLevel = "SIMPLE" | "INTERMEDIATE" | "EXPERT";
export type TranscodeVideoFormat = "AV_1" | "HEVC" | "H264";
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
/** What happens to the original file once its transcode is in the library. */
export type TranscodeOriginal = "KEEP" | "DELETE";

export type TranscodeVideo = {
  format: TranscodeVideoFormat;
  resolution: TranscodeResolution;
  qualityPreset: TranscodeQualityPreset | null;
  qualityScale: number | null;
  hdr: TranscodeHdr;
  bitDepth: TranscodeBitDepth;
  effort: TranscodeEffort;
  hardware: TranscodeHardware;
  byContent: boolean;
};

export type TranscodeAudio = {
  action: TranscodeAudioAction;
  format: TranscodeAudioFormat;
  qualityPreset: TranscodeQualityPreset | null;
  bitratePerChannelKbps: number | null;
  channels: TranscodeAudioChannels;
  lossless: TranscodeLosslessAudio;
  languages: TranscodeAudioLanguages;
};

/** Whether a profile encodes, or copies a disc into one MKV unchanged. */
export type TranscodeProfileKind = "ENCODE" | "REMUX";

/** An Expert profile's own ffmpeg arguments; null or blank copies that side. */
export type TranscodeExpert = {
  videoArguments: string | null;
  audioArguments: string | null;
};

export type TranscodeProfile = {
  id: string;
  name: string;
  kind: TranscodeProfileKind;
  /** Null for a Remux profile. */
  level: TranscodeLevel | null;
  video: TranscodeVideo | null;
  audio: TranscodeAudio | null;
  expert: TranscodeExpert | null;
};

/** A quality profile or rule that uses a transcode profile. */
export type TranscodeProfileUser = { id: string; name: string };

/** A transcode profile as the profiles table shows it, with what uses it. */
export type TranscodeProfileRow = TranscodeProfile & {
  usedBy: {
    qualityProfiles: TranscodeProfileUser[];
    rules: TranscodeProfileUser[];
  };
};

/** One part of a command line; `fixed` parts are Scryer's own. */
export type TranscodeCommandSegment = { text: string; fixed: boolean };

/** The kinds of machine an Expert profile's arguments can be tested on. */
export type TranscodeTestMachineKind =
  "SCRYER_FFMPEG" | "SSH_HOST" | "REMOTE_WORKER";

/** The result of a short test encode of an Expert profile's arguments. */
export type TranscodeArgumentsTest = {
  passed: boolean;
  frames: number | null;
  seconds: number | null;
  errorOutput: string | null;
  reason: string | null;
  /** The argument the machine refused, when it named one. */
  argument: string | null;
  /** The spelling the machine accepts instead, when it named one. */
  accepted: string | null;
};

export type TranscodeComparisonState = "RUNNING" | "READY" | "FAILED";

/** A comparison of a profile's encode with a stretch of its source. */
export type TranscodeComparison = {
  id: string;
  state: TranscodeComparisonState;
  startSeconds: number;
  lengthSeconds: number;
  encodedSeconds: number;
  sourceBytes: number | null;
  encodeBytes: number | null;
  /** Why it failed: a `TRANSCODE_TEST_*` reason or the machine's code. */
  reason: string | null;
  errorOutput: string | null;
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

/** Why transcoding may not run now. */
export type TranscodeBlock = "PAUSED" | "OUTSIDE_WINDOW";

export type TranscodeSettings = {
  paused: boolean;
  windows: TranscodeWindow[];
  allowedNow: boolean;
  blockedBy: TranscodeBlock | null;
  changesAt: string | null;
};

/** Which schedule a transcode worker keeps to. */
export type TranscodeWorkerScheduleMode =
  "FOLLOW_INSTANCE" | "OWN_WINDOWS" | "ALWAYS";

/** When a transcode worker may run jobs, and whether it may now. */
export type TranscodeWorkerSchedule = {
  /** Names the worker to `setTranscodeWorkerSchedule`. */
  workerId: string;
  mode: TranscodeWorkerScheduleMode;
  /** Its own windows; empty unless `mode` is `OWN_WINDOWS`. */
  windows: TranscodeWindow[];
  allowedNow: boolean;
  blockedBy: TranscodeBlock | null;
  changesAt: string | null;
};

/** Where an install or update of Scryer's ffmpeg has got to. */
export type TranscodeManagedFfmpegPhase =
  "VERIFYING" | "DOWNLOADING" | "UNPACKING";

/** Scryer's own ffmpeg build, as the transcoding settings page shows it. */
export type TranscodeManagedFfmpeg = {
  target: string | null;
  installedVersion: string | null;
  path: string | null;
  /** The installed release's binary is gone; install or update puts it back. */
  binaryMissing: boolean;
  defaultVersion: string;
  /**
   * Why the installed release is held back; null when it is not. For ffmpeg
   * `TRANSCODE_LOCAL_FFMPEG_OUTDATED`: it encodes but does no disc or menu
   * work. For the worker `TRANSCODE_MANAGED_WORKER_OUTDATED`: it is not
   * started.
   */
  heldReason: string | null;
  updateVersion: string | null;
  autoUpdate: boolean;
  progress: {
    version: string;
    phase: TranscodeManagedFfmpegPhase;
    downloadedBytes: number;
    totalBytes: number;
  } | null;
  lastCheckedAt: string | null;
  lastFailure: TranscodeManagedFfmpegFailure | null;
  /** Whether Scryer's own ffmpeg takes transcode jobs. */
  enabled: boolean;
  /** False on a host too small to transcode itself. */
  available: boolean;
};

/** The managed transcode worker Scryer installs and runs on this machine. */
export type TranscodeManagedWorker = Omit<
  TranscodeManagedFfmpeg,
  "enabled" | "available"
>;

/** The last install, update or check of Scryer's ffmpeg that failed. */
export type TranscodeManagedFfmpegFailure = {
  code: string;
  message: string;
  at: string;
  /** Beside `TRANSCODE_LOCAL_FFMPEG_GLIBC_TOO_OLD`. */
  hostGlibc: string | null;
  /** Beside `TRANSCODE_LOCAL_FFMPEG_GLIBC_TOO_OLD`. */
  requiredGlibc: string | null;
  /** The release the install or update was for. */
  version: string | null;
  /** The release that stays in use, beside `TRANSCODE_LOCAL_FFMPEG_NEW_BINARY_CHECK_FAILED`. */
  keptVersion: string | null;
  /** Why the new binary failed its check, beside `TRANSCODE_LOCAL_FFMPEG_NEW_BINARY_CHECK_FAILED`. */
  checkReason: string | null;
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
  "BUNDLED" | "OPERATOR" | "PATH" | "JELLYFIN" | "UNKNOWN";

/** Whose build a worker's ffmpeg is; only `CURRENT` does disc and menu work. */
export type TranscodeWorkerFfmpegBuild =
  "CURRENT" | "OUTDATED" | "OUTSIDE" | "UNKNOWN";

export type TranscodeWorker = {
  id: string;
  name: string;
  status: TranscodeWorkerStatus;
  standing: TranscodeWorkerStanding;
  enrolmentExpiresAt: string | null;
  lastSeenAt: string | null;
  workerVersion: string | null;
  /** The worker link version agreed with it when it last connected. */
  protocolVersion: number | null;
  busy: boolean;
  takesJobs: boolean;
  /** Whether the worker link holds a connection from it now. */
  connected: boolean;
  /** Bytes of disc reads kept on its scratch to go on with; a Long scalar. */
  scratchKeptBytes: number | string;
  problems: TranscodeWorkerProblem[];
  ffmpegRelease: string | null;
  ffmpegSource: TranscodeWorkerFfmpegSource;
  ffmpegBuild: TranscodeWorkerFfmpegBuild;
  checkIn: TranscodeWorkerCheckIn | null;
  /** Jobs it parked that wait for an administrator to release them. */
  parkedJobCount: number;
  /** False while it holds too many parked jobs to be given any. */
  acceptsDispatch: boolean;
  /** Why `acceptsDispatch` is false, as a stable reason code. */
  dispatchRefusalReason: string | null;
  /** The CPU threads it gives a pass's software work. */
  cpuThreads: TranscodeExecutorThreads;
};

/** A worker as the workers list shows it, with its schedule. */
export type ListedTranscodeWorker = TranscodeWorker & {
  schedule: TranscodeWorkerSchedule;
};

/** A job a worker parked after its passes kept failing. */
export type TranscodeWorkerParkedJob = {
  jobId: string;
  run: number;
  /** `WORKER_PANIC_LOOP`, `WORKER_CRASH_LOOP` or `UNKNOWN`. */
  reason: string;
  strikes: number;
  error: string;
  parkedAt: string;
  /** What the job transcodes; null when the job or its title is gone. */
  subject: {
    titleName: string;
    seasonNumber: string | null;
    episodeNumber: string | null;
  } | null;
};

export type TranscodeWorkerHardwareFamily =
  "VAAPI" | "QSV" | "NVENC" | "VIDEOTOOLBOX" | "VULKAN" | "AMF" | "UNKNOWN";

export type TranscodeWorkerFfmpegLicence =
  | "LGPL21_OR_LATER"
  | "LGPL3_OR_LATER"
  | "GPL2_OR_LATER"
  | "GPL3_OR_LATER"
  | "NONFREE"
  | "UNKNOWN";

export type TranscodeWorkerFfmpegListing =
  | "DECODERS"
  | "ENCODERS"
  | "ENCODER_HELP"
  | "HWACCELS"
  | "DEMUXERS"
  | "MUXERS"
  | "FILTERS"
  | "BITSTREAM_FILTERS"
  | "PROTOCOLS"
  | "BUILD_CONF"
  | "UNKNOWN";

export type TranscodeWorkerGpuVendor =
  | "INTEL"
  | "AMD"
  | "NVIDIA"
  | "APPLE"
  | "QUALCOMM"
  | "ARM"
  | "VIRTIO"
  | "UNKNOWN";

export type TranscodeWorkerProbeKind = "ENCODE" | "DECODE" | "UNKNOWN";

export type TranscodeWorkerProbeFailure =
  | "DEVICE_MISSING"
  | "SPAWN_FAILED"
  | "EXITED_NON_ZERO"
  | "TIMEOUT"
  | "NO_OUTPUT"
  | "UNKNOWN";

export type TranscodeWorkerCodec = {
  name: string;
  hardware: boolean;
  description: string;
};

export type TranscodeWorkerLibVersion = {
  major: number;
  minor: number;
  micro: number;
};

export type TranscodeWorkerCapabilities = {
  ffmpeg: {
    decoders: TranscodeWorkerCodec[];
    encoders: TranscodeWorkerCodec[];
    videoEncoders: Array<{
      name: string;
      hardware: boolean;
      hardwareDevices: string[];
      pixelFormats: string[];
      bitDepths: number[];
      profiles: string[];
    }>;
    demuxers: string[];
    muxers: string[];
    filters: string[];
    bitstreamFilters: string[];
    inputProtocols: string[];
    outputProtocols: string[];
    build: {
      configuration: string[];
      libraries: Array<{
        name: string;
        built: TranscodeWorkerLibVersion | null;
        linked: TranscodeWorkerLibVersion | null;
      }>;
      licence: TranscodeWorkerFfmpegLicence;
      compiler: string | null;
    };
    unavailable: TranscodeWorkerFfmpegListing[];
  };
  hwaccels: string[];
  devices: Array<{
    id: string;
    families: TranscodeWorkerHardwareFamily[];
    vendor: TranscodeWorkerGpuVendor;
    vendorId: number | null;
    deviceId: number | null;
    driver: string | null;
    encoders: string[];
    decoders: string[];
  }>;
  probes: Array<{
    kind: TranscodeWorkerProbeKind;
    name: string;
    family: TranscodeWorkerHardwareFamily;
    device: string | null;
    failure: TranscodeWorkerProbeFailure | null;
  }>;
};

/** Why Scryer does not listen for workers. */
export type TranscodeWorkerLinkFailure =
  | "PORT_IN_USE"
  | "NOT_PERMITTED"
  | "ADDRESS_UNAVAILABLE"
  | "SETTING_INVALID"
  | "IDENTITY_UNAVAILABLE"
  | "NOT_OPENED"
  | "STOPPED";

/** The listener workers connect to. */
export type TranscodeWorkerLink = {
  state: "OFF" | "LISTENING" | "FAILED";
  port: number | null;
  failure: TranscodeWorkerLinkFailure | null;
};

export type TranscodeWorkers = {
  workers: ListedTranscodeWorker[];
  latestVersion: string | null;
  link: TranscodeWorkerLink;
};

const PROFILE_FIELDS = `
    id
    name
    kind
    level
    video {
      format resolution qualityPreset qualityScale hdr bitDepth effort hardware
      byContent
    }
    audio {
      action format qualityPreset bitratePerChannelKbps channels lossless languages
    }
    expert { videoArguments audioArguments }`;

const SETTINGS_FIELDS = `
    paused
    windows { days startLocal endLocal }
    allowedNow
    blockedBy
    changesAt`;

export const TRANSCODE_WORKER_SCHEDULE_FIELDS = `
    schedule {
      workerId mode windows { days startLocal endLocal }
      allowedNow blockedBy changesAt
    }`;

export const TRANSCODE_WORKER_FIELDS = `
    id
    name
    status
    standing
    enrolmentExpiresAt
    lastSeenAt
    workerVersion
    protocolVersion
    busy
    takesJobs
    connected
    scratchKeptBytes
    problems { code ffmpegRelease minimumFfmpegRelease }
    ffmpegRelease
    ffmpegSource
    ffmpegBuild
    checkIn {
      runtime osName osVersion architecture cpuModel cpuThreads memoryTotalBytes
      scratchTotalBytes scratchFreeBytes ffmpegFound
      encodersOffered hardwareEncodersPassed healthProblems
    }
    parkedJobCount
    acceptsDispatch
    dispatchRefusalReason
    cpuThreads { mode count }`;

/** The profiles table: every profile, what uses it, and the video choices. */
/** The id of Scryer's own worker. */
export const LOCAL_TRANSCODE_WORKER_ID = "local";

/**
 * The video formats and hardware a profile is offered, from what this
 * instance's machines last reported. `machines` is empty while none has.
 */
export type TranscodeVideoChoices = {
  machines: Array<{ id: string; name: string }>;
  formats: Array<{
    format: TranscodeVideoFormat;
    softwareMachineIds: string[];
    hardwareMachineIds: string[];
    hardwareEncoders: string[];
  }>;
  /** The machines that convert HDR to SDR. */
  toneMappingMachineIds: string[];
};

export const transcodeProfilesQuery = `query TranscodeProfiles {
  transcodeProfiles {${PROFILE_FIELDS}
    usedBy {
      qualityProfiles { id name }
      rules { id name }
    }
  }
  transcodeProfileVideoChoices {
    machines { id name }
    formats { format softwareMachineIds hardwareMachineIds hardwareEncoders }
    toneMappingMachineIds
  }
}`;

/** The command line Scryer would run for an Expert profile's arguments. */
export const transcodeCommandPreviewQuery = `query TranscodeCommandPreview($expert: TranscodeExpertInput!) {
  transcodeCommandPreview(expert: $expert) {
    segments { text fixed }
  }
}`;

/** The machines an Expert profile's arguments can be tested on. */
export const transcodeTestMachinesQuery = `query TranscodeTestMachines {
  transcodeManagedFfmpeg { enabled }
  transcodeSshHosts { id name isEnabled }
  transcodeWorkers {
    workers { id name connected }
  }
}`;

/** A very short encode of a generated test pattern with the arguments given. */
export const testTranscodeArgumentsMutation = `mutation TestTranscodeArguments($expert: TranscodeExpertInput!, $machine: TranscodeTestMachineInput!) {
  testTranscodeArguments(expert: $expert, machine: $machine) {
    passed
    frames
    seconds
    errorOutput
    reason
    argument
    accepted
  }
}`;

const TRANSCODE_COMPARISON_FIELDS = `
    id
    state
    startSeconds
    lengthSeconds
    encodedSeconds
    sourceBytes
    encodeBytes
    reason
    errorOutput`;

/** The viewer's comparison, if they have one. */
export const transcodeComparisonQuery = `query TranscodeComparison {
  transcodeComparison {${TRANSCODE_COMPARISON_FIELDS}
  }
}`;

/** Compare a saved profile's encode with 30 seconds of a library file. */
export const startTranscodeComparisonMutation = `mutation StartTranscodeComparison($input: TranscodeComparisonInput!) {
  startTranscodeComparison(input: $input) {${TRANSCODE_COMPARISON_FIELDS}
  }
}`;

/** Stop the viewer's running test of Expert arguments. */
export const cancelTranscodeArgumentsTestMutation = `mutation CancelTranscodeArgumentsTest {
  cancelTranscodeArgumentsTest
}`;

/** Stop the viewer's running comparison; whether one was stopped. */
export const cancelTranscodeComparisonMutation = `mutation CancelTranscodeComparison($id: ID!) {
  cancelTranscodeComparison(id: $id)
}`;

/** A title's files, as the comparison's file choice shows them. */
export const transcodeComparisonFilesQuery = `query TranscodeComparisonFiles($id: ID!) {
  title(id: $id) {
    id
    mediaFiles { id filePath durationSeconds }
  }
}`;

export type TranscodeRecordQualityKind = "PRESET" | "SCALE" | "FACTOR";
/** `QUALITY` is a hardware encoder's own constant-quality setting. */
export type TranscodeRecordRateKind = "CRF" | "CQ" | "QUALITY" | "BITRATE";
export type TranscodeRecordPresetSource = "PROFILE" | "EFFORT_DEFAULT";
export type TranscodeRecordHdr =
  "SDR" | "KEPT" | "KEPT_WITHOUT_METADATA" | "TONE_MAPPED";
/** What the worker's samples found the source's pictures to be. */
export type TranscodeRecordFields =
  | "PROGRESSIVE"
  | "SOFT_TELECINE"
  | "HARD_TELECINE"
  | "INTERLACED"
  | "MIXED"
  | "UNKNOWN";
/** What became of film flagged for pulldown when film's rate was asked for. */
export type TranscodeRecordFilmRateKind = "APPLIED" | "KEPT" | "UNKNOWN";
/** Why flagged film kept its own times. */
export type TranscodeRecordFilmRateKept =
  | "NO_FIRST_FRAME"
  | "NO_TIME"
  | "UNEVEN_STEP"
  | "OFF_RATE"
  | "UNREAD"
  | "OUT_OF_TIME"
  | "COMPARISON"
  | "UNKNOWN";
export type TranscodeRecordFilmRate = {
  kind: TranscodeRecordFilmRateKind;
  keptReason: TranscodeRecordFilmRateKept | null;
  /** The frame that decided it, counted from 0. */
  frame: number | null;
};
export type TranscodeRecordBitDepth = "SOURCE" | "EIGHT" | "TEN";
export type TranscodeRecordArgumentsOrigin =
  "RUN_BY_SCRYER" | "AWAITING_REPORT" | "REPORTED_BY_WORKER" | "NOT_REPORTED";
export type TranscodeRecordExecutor =
  "SCRYER_FFMPEG" | "SSH_HOST" | "REMOTE_WORKER";
export type TranscodeRecordContentType =
  "ANIME" | "ANIMATION" | "ACTION" | "STANDARD";
export type TranscodeRecordFfmpegDistribution =
  | "SCRYER_MANAGED"
  | "SCRYER_FORK"
  | "BUNDLED"
  | "OPERATOR"
  | "PATH"
  | "JELLYFIN"
  | "UNKNOWN";

/** What a transcode was made with (`TranscodeRecord`). */
export type TranscodeRecord = {
  run: number;
  profile: {
    name: string;
    level: TranscodeLevel | null;
    video: TranscodeVideo | null;
    audio: TranscodeAudio | null;
    revision: number;
  };
  choices: {
    encoder: string | null;
    quality: {
      kind: TranscodeRecordQualityKind;
      preset: TranscodeQualityPreset | null;
      value: number | null;
    } | null;
    rate: { kind: TranscodeRecordRateKind; value: number } | null;
    preset: string | null;
    presetSource: TranscodeRecordPresetSource | null;
    hdr: TranscodeRecordHdr | null;
    fields: TranscodeRecordFields | null;
    filmRate: TranscodeRecordFilmRate | null;
    bitDepth: TranscodeRecordBitDepth | null;
    sourceBitDepth: number | null;
    notices: Array<{
      code: string;
      facts: Array<{
        key: string;
        value: string | null;
        values: string[];
      }>;
    }>;
    content: {
      contentType: TranscodeRecordContentType;
      evidence: string[];
    } | null;
    tuning: Array<{
      setting: string;
      before: string | null;
      after: string;
      tableVersion: number;
    }>;
    tuningNone: string | null;
    tuningSkipped: Array<{ setting: string; reason: string }>;
  };
  input: {
    origin: TranscodeRecordArgumentsOrigin;
    arguments: string[] | null;
    refused: string | null;
    cut: boolean;
  } | null;
  tool: {
    executor: TranscodeRecordExecutor;
    /** The worker's name when it ran it; null for an older run. */
    workerName: string | null;
    encoderLibrary: string | null;
    ffmpegVersion: string | null;
    ffmpegRelease: string | null;
    distribution: TranscodeRecordFfmpegDistribution;
    forkReleaseTag: string | null;
    forkLevel: number | null;
  } | null;
};

/** The record of the transcode a library file was placed from. */
export const mediaFileTranscodeRecordQuery = `query MediaFileTranscodeRecord($mediaFileId: ID!) {
  mediaFileTranscodeRecord(mediaFileId: $mediaFileId) {
    run
    profile {
      name
      level
      revision
      video {
        format resolution qualityPreset qualityScale hdr bitDepth effort hardware
        byContent
      }
      audio {
        action format qualityPreset bitratePerChannelKbps channels lossless languages
      }
    }
    choices {
      encoder
      quality { kind preset value }
      rate { kind value }
      preset
      presetSource
      hdr
      fields
      filmRate { kind keptReason frame }
      bitDepth
      sourceBitDepth
      notices { code facts { key value values } }
      content { contentType evidence }
      tuning { setting before after tableVersion }
      tuningNone
      tuningSkipped { setting reason }
    }
    input { origin arguments refused cut }
    tool {
      executor workerName encoderLibrary ffmpegVersion ffmpegRelease distribution
      forkReleaseTag forkLevel
    }
  }
}`;

/** The profiles a file's Transcode action picks from. */
export const transcodeFileProfilesQuery = `query TranscodeFileProfiles {
  transcodeProfiles { id name kind }
}`;

/**
 * Queue one media file to be encoded. The Transcode action keeps the
 * original; `DELETE` is sent only for an explicit replace choice.
 */
export const queueTranscodeJobMutation = `mutation QueueTranscodeJob($mediaFileId: ID!, $profileId: ID!, $original: TranscodeOriginalValue) {
  queueTranscodeJob(mediaFileId: $mediaFileId, profileId: $profileId, original: $original) {
    id
  }
}`;

/** The profile names a rule's transcode action picks from. */
export const transcodeProfileNamesQuery = `query TranscodeProfileNames {
  transcodeProfiles { name kind }
}`;

/** The profile names a quality profile's picker offers, and the choices made. */
export const qualityProfileTranscodingQuery = `query QualityProfileTranscoding {
  transcodeProfiles { id name kind }
  qualityProfileTranscodings { qualityProfileId transcodeProfileId original }
}`;

export const transcodeSettingsQuery = `query TranscodeSettings {
  transcodeSettings {${SETTINGS_FIELDS}
  }
}`;

const MANAGED_FFMPEG_FIELDS = `
    target
    installedVersion
    path
    binaryMissing
    defaultVersion
    heldReason
    updateVersion
    autoUpdate
    progress {
      version
      phase
      downloadedBytes
      totalBytes
    }
    lastCheckedAt
    lastFailure {
      code
      message
      at
      hostGlibc
      requiredGlibc
      version
      keptVersion
      checkReason
    }
    enabled
    available`;

const MANAGED_WORKER_FIELDS = `
    target
    installedVersion
    path
    binaryMissing
    defaultVersion
    heldReason
    updateVersion
    autoUpdate
    progress {
      version
      phase
      downloadedBytes
      totalBytes
    }
    lastCheckedAt
    lastFailure {
      code
      message
      at
      hostGlibc
      requiredGlibc
      version
      keptVersion
      checkReason
    }`;

export const transcodeManagedWorkerQuery = `query TranscodeManagedWorker {
  transcodeManagedWorker {${MANAGED_WORKER_FIELDS}
  }
}`;

export const installTranscodeManagedWorkerMutation = `mutation InstallTranscodeManagedWorker {
  installTranscodeManagedWorker {${MANAGED_WORKER_FIELDS}
  }
}`;

export const checkTranscodeManagedWorkerUpdateMutation = `mutation CheckTranscodeManagedWorkerUpdate {
  checkTranscodeManagedWorkerUpdate {${MANAGED_WORKER_FIELDS}
  }
}`;

export const updateTranscodeManagedWorkerMutation = `mutation UpdateTranscodeManagedWorker {
  updateTranscodeManagedWorker {${MANAGED_WORKER_FIELDS}
  }
}`;

export const setTranscodeManagedWorkerAutoUpdateMutation = `mutation SetTranscodeManagedWorkerAutoUpdate($enabled: Boolean!) {
  setTranscodeManagedWorkerAutoUpdate(enabled: $enabled) {${MANAGED_WORKER_FIELDS}
  }
}`;

export const transcodeManagedFfmpegQuery = `query TranscodeManagedFfmpeg {
  transcodeManagedFfmpeg {${MANAGED_FFMPEG_FIELDS}
  }
}`;

export const installTranscodeManagedFfmpegMutation = `mutation InstallTranscodeManagedFfmpeg {
  installTranscodeManagedFfmpeg {${MANAGED_FFMPEG_FIELDS}
  }
}`;

export const checkTranscodeManagedFfmpegUpdateMutation = `mutation CheckTranscodeManagedFfmpegUpdate {
  checkTranscodeManagedFfmpegUpdate {${MANAGED_FFMPEG_FIELDS}
  }
}`;

export const updateTranscodeManagedFfmpegMutation = `mutation UpdateTranscodeManagedFfmpeg {
  updateTranscodeManagedFfmpeg {${MANAGED_FFMPEG_FIELDS}
  }
}`;

export const setTranscodeManagedFfmpegAutoUpdateMutation = `mutation SetTranscodeManagedFfmpegAutoUpdate($enabled: Boolean!) {
  setTranscodeManagedFfmpegAutoUpdate(enabled: $enabled) {${MANAGED_FFMPEG_FIELDS}
  }
}`;

export const setTranscodeLocalFfmpegEnabledMutation = `mutation SetTranscodeLocalFfmpegEnabled($enabled: Boolean!) {
  setTranscodeLocalFfmpegEnabled(enabled: $enabled) {${MANAGED_FFMPEG_FIELDS}
  }
}`;

/** Scryer's own worker, which runs while transcoding on this machine is on. */
export type TranscodeLocalWorker = {
  /** Its worker record; null before it first started. */
  worker: TranscodeWorker | null;
  /** When it may run jobs; there before it first starts. */
  schedule: TranscodeWorkerSchedule;
  /** How its last process ended (`TRANSCODE_LOCAL_WORKER_EXIT_*`). */
  lastExitReason: string | null;
  /** When it starts again, while it waits after ending. */
  restartingAt: string | null;
};

export const transcodeLocalWorkerQuery = `query TranscodeLocalWorker {
  transcodeLocalWorker {
    worker {${TRANSCODE_WORKER_FIELDS}
    }${TRANSCODE_WORKER_SCHEDULE_FIELDS}
    lastExitReason
    restartingAt
  }
}`;

export const restartTranscodeLocalWorkerMutation = `mutation RestartTranscodeLocalWorker {
  restartTranscodeLocalWorker {
    worker {${TRANSCODE_WORKER_FIELDS}
    }${TRANSCODE_WORKER_SCHEDULE_FIELDS}
    lastExitReason
    restartingAt
  }
}`;

export const localTranscodeWorkerChangedSubscription = `subscription LocalTranscodeWorkerChanged {
  localTranscodeWorkerChanged
}`;

/** Rings when the lists of workers or SSH hosts may read differently. */
export const transcodeWorkersChangedSubscription = `subscription TranscodeWorkersChanged {
  transcodeWorkersChanged
}`;

export const transcodeWorkersQuery = `query TranscodeWorkers {
  transcodeWorkers {
    latestVersion
    link { state port failure }
    workers {${TRANSCODE_WORKER_FIELDS}${TRANSCODE_WORKER_SCHEDULE_FIELDS}
    }
  }
}`;

/** What kind of machine a waiting worker says it runs on. */
export type TranscodeWorkerPlatform = "WINDOWS" | "MACOS" | "LINUX";

/** A worker that asked to connect and waits for an administrator. */
export type TranscodeWorkerPairing = {
  id: string;
  /** Null when the person at the worker gave it no name. */
  name: string | null;
  platform: TranscodeWorkerPlatform;
  version: string;
  /** The address the request came from, for display only. */
  address: string | null;
  /** The six digits its app shows too. */
  code: string;
  expiresAt: string;
};

export const transcodeWorkerPairingsQuery = `query TranscodeWorkerPairings {
  transcodeWorkerPairings {
    id
    name
    platform
    version
    address
    code
    expiresAt
  }
}`;

/** Rings when the list of waiting workers may read differently. */
export const transcodeWorkerPairingsChangedSubscription = `subscription TranscodeWorkerPairingsChanged {
  transcodeWorkerPairingsChanged
}`;

/** The workers list rings for the new worker, so its name is enough here. */
export const approveTranscodeWorkerPairingMutation = `mutation ApproveTranscodeWorkerPairing($id: ID!, $name: String) {
  approveTranscodeWorkerPairing(id: $id, name: $name) {
    id
    name
  }
}`;

export const denyTranscodeWorkerPairingMutation = `mutation DenyTranscodeWorkerPairing($id: ID!) {
  denyTranscodeWorkerPairing(id: $id)
}`;

/** One page of a worker's parked jobs, newest first. */
export const transcodeWorkerParkedJobsQuery = `query TranscodeWorkerParkedJobs($workerId: ID!, $limit: Int, $offset: Int!) {
  transcodeWorkerParkedJobs(workerId: $workerId, limit: $limit, offset: $offset) {
    jobId
    run
    reason
    strikes
    error
    parkedAt
    subject {
      titleName
      seasonNumber
      episodeNumber
    }
  }
}`;

/** Every capability field, shared by the worker and SSH host views. */
const CAPABILITIES_FIELDS = `
    ffmpeg {
      decoders { name hardware description }
      encoders { name hardware description }
      videoEncoders {
        name hardware hardwareDevices pixelFormats bitDepths profiles
      }
      demuxers
      muxers
      filters
      bitstreamFilters
      inputProtocols
      outputProtocols
      build {
        configuration
        libraries {
          name
          built { major minor micro }
          linked { major minor micro }
        }
        licence
        compiler
      }
      unavailable
    }
    hwaccels
    devices {
      id families vendor vendorId deviceId driver encoders decoders
    }
    probes { kind name family device failure }`;

/** What one worker's ffmpeg and hardware can do. */
export const transcodeWorkerCapabilitiesQuery = `query TranscodeWorkerCapabilities($workerId: ID!) {
  transcodeWorkerCapabilities(workerId: $workerId) {${CAPABILITIES_FIELDS}
  }
}`;

/** Saving answers with the id alone; the table reloads to show what uses it. */
export const createTranscodeProfileMutation = `mutation CreateTranscodeProfile($input: TranscodeProfileInput!) {
  createTranscodeProfile(input: $input) {
    id
  }
}`;

export const updateTranscodeProfileMutation = `mutation UpdateTranscodeProfile($id: ID!, $input: TranscodeProfileInput!) {
  updateTranscodeProfile(id: $id, input: $input) {
    id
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
    worker {${TRANSCODE_WORKER_FIELDS}${TRANSCODE_WORKER_SCHEDULE_FIELDS}
    }
  }
}`;

export const renameTranscodeWorkerMutation = `mutation RenameTranscodeWorker($id: ID!, $name: String!) {
  renameTranscodeWorker(id: $id, name: $name) {${TRANSCODE_WORKER_FIELDS}
  }
}`;

export const revokeTranscodeWorkerMutation = `mutation RevokeTranscodeWorker($id: ID!) {
  revokeTranscodeWorker(id: $id) {${TRANSCODE_WORKER_FIELDS}
  }
}`;

export const releaseTranscodeWorkerParkedJobMutation = `mutation ReleaseTranscodeWorkerParkedJob($workerId: ID!, $jobId: String!) {
  releaseTranscodeWorkerParkedJob(workerId: $workerId, jobId: $jobId) {${TRANSCODE_WORKER_FIELDS}
  }
}`;

export const removeTranscodeWorkerMutation = `mutation RemoveTranscodeWorker($id: ID!) {
  removeTranscodeWorker(id: $id)
}`;

// Transcode executors: the storage mappings and threads of workers and SSH
// hosts, and the proxies an SSH host can use.

export type TranscodeExecutorKind = "WORKER" | "SSH_HOST";

/** The CPU threads a worker or SSH host gives a pass's software work. */
export type TranscodeExecutorThreads = {
  mode: "AUTOMATIC" | "COUNT";
  /** 1 to 1024 with `COUNT`; null when automatic. */
  count: number | null;
};

/** The most CPU threads the server lets an executor be given. */
export const MAX_TRANSCODE_EXECUTOR_THREADS = 1024;

export type TranscodeStorageMapping = {
  scryerPrefix: string;
  hostPrefix: string;
};

/** An SSH tunnel proxy, as the SSH host picker lists it. */
export type TranscodeSshProxyOption = {
  id: string;
  name: string;
  providerType: string;
  isEnabled: boolean;
};

export const transcodeStorageMappingsQuery = `query TranscodeStorageMappings($executorKind: TranscodeExecutorKindValue!, $executorId: ID!) {
  transcodeStorageMappings(executorKind: $executorKind, executorId: $executorId) {
    scryerPrefix
    hostPrefix
  }
}`;

export const setTranscodeStorageMappingsMutation = `mutation SetTranscodeStorageMappings($executorKind: TranscodeExecutorKindValue!, $executorId: ID!, $mappings: [TranscodeStorageMappingInput!]!) {
  setTranscodeStorageMappings(executorKind: $executorKind, executorId: $executorId, mappings: $mappings) {
    scryerPrefix
    hostPrefix
  }
}`;

export const setTranscodeExecutorThreadsMutation = `mutation SetTranscodeExecutorThreads($executorKind: TranscodeExecutorKindValue!, $executorId: ID!, $threads: TranscodeExecutorThreadsInput!) {
  setTranscodeExecutorThreads(executorKind: $executorKind, executorId: $executorId, threads: $threads) {
    mode
    count
  }
}`;

export const setTranscodeWorkerScheduleMutation = `mutation SetTranscodeWorkerSchedule($workerId: ID!, $schedule: TranscodeWorkerScheduleInput!) {
  setTranscodeWorkerSchedule(workerId: $workerId, schedule: $schedule) {
    workerId
    mode
    windows { days startLocal endLocal }
    allowedNow
    blockedBy
    changesAt
  }
}`;

/** The proxies the SSH host picker offers; it keeps only SSH tunnels. */
export const transcodeSshProxyOptionsQuery = `query TranscodeSshProxyOptions {
  proxyConfigs {
    id
    name
    providerType
    isEnabled
  }
}`;
