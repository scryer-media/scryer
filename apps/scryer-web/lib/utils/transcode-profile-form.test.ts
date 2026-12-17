import assert from "node:assert/strict";
import test from "node:test";

import type {
  TranscodeProfile,
  TranscodeVideoChoices,
} from "../graphql/transcoding.ts";
import {
  TRANSCODE_GPU_RULES,
  TRANSCODE_HARDWARE_CHOICES,
  TRANSCODE_SETTINGS_NOT_CARRIED_OUT,
  audioFormatsFor,
  bitDepthsFor,
  toneMappingMachines,
  choicesOnHardware,
  draftFromTranscodeProfile,
  emptyTranscodeProfileDraft,
  formatTestNumbers,
  gpuNoteKey,
  hdrChoicesFor,
  offeredOnHardware,
  sameExpertArguments,
  simpleGpuNoteKeys,
  transcodeDraftChanged,
  transcodeExpertAccess,
  effectiveTranscodeProfileDraft,
  resolutionsFor,
  transcodeProfileOptionLabel,
  transcodeAudioSummary,
  transcodeExpertInput,
  transcodeProfileInput,
  transcodeVideoSummary,
  machinesFor,
  reportedHardware,
  reportedVideoFormats,
} from "./transcode-profile-form.ts";

function sent(result: ReturnType<typeof transcodeProfileInput>) {
  assert.equal(result.ok, true);
  return (result as { ok: true; input: Record<string, unknown> }).input;
}

test("a new Simple profile sends a preset, never a scale", () => {
  const draft = { ...emptyTranscodeProfileDraft(), name: "  Lantern  " };
  assert.deepEqual(sent(transcodeProfileInput(draft)), {
    name: "Lantern",
    kind: "ENCODE",
    level: "SIMPLE",
    video: {
      format: "AV_1",
      resolution: "SAME_AS_SOURCE",
      qualityPreset: "BALANCED",
      qualityScale: null,
      hdr: "AUTOMATIC",
      bitDepth: "TEN",
      effort: "SLOW",
      hardware: "PREFER_GPU",
      byContent: true,
    },
    audio: null,
    expert: null,
  });
});

test("Intermediate sends a scale and a bitrate, and never Automatic HDR", () => {
  const draft = effectiveTranscodeProfileDraft({
    ...emptyTranscodeProfileDraft(),
    name: "Mid",
    level: "INTERMEDIATE",
    audioOn: true,
  });
  assert.equal(draft.video.hdr, "KEEP");
  const input = sent(transcodeProfileInput(draft));
  const video = input.video as Record<string, unknown>;
  const audio = input.audio as Record<string, unknown>;
  assert.equal(video.qualityPreset, null);
  assert.equal(video.qualityScale, 7);
  assert.equal(audio.qualityPreset, null);
  assert.equal(audio.bitratePerChannelKbps, 64);
  assert.equal(input.expert, null);
});

test("a Remux profile sends no level and no settings", () => {
  const base = emptyTranscodeProfileDraft();
  assert.deepEqual(
    sent(
      transcodeProfileInput({
        ...base,
        name: "Disc copy",
        kind: "REMUX",
        level: "EXPERT",
        videoArguments: "-c:v libx265",
      }),
    ),
    {
      name: "Disc copy",
      kind: "REMUX",
      level: null,
      video: null,
      audio: null,
      expert: null,
    },
  );
});

test("an Encode profile with video and audio both off is refused, not saved as a remux", () => {
  const base = emptyTranscodeProfileDraft();
  assert.deepEqual(
    transcodeProfileInput({ ...base, name: "Nothing", videoOn: false }),
    { ok: false, problem: "NOTHING_ENCODED" },
  );
  assert.deepEqual(
    transcodeProfileInput({
      ...base,
      name: "Nothing",
      level: "EXPERT",
      videoOn: false,
      videoArguments: "-c:v libx265",
    }),
    { ok: false, problem: "NOTHING_ENCODED" },
  );
});

test("an Expert side switched on with blank arguments is refused, not copied", () => {
  const base = {
    ...emptyTranscodeProfileDraft(),
    name: "X",
    level: "EXPERT" as const,
  };
  assert.deepEqual(transcodeProfileInput({ ...base, videoArguments: "   " }), {
    ok: false,
    problem: "VIDEO_ARGUMENTS_BLANK",
  });
  assert.deepEqual(
    transcodeProfileInput({
      ...base,
      videoArguments: "-c:v libx265",
      audioOn: true,
      audioArguments: "",
    }),
    { ok: false, problem: "AUDIO_ARGUMENTS_BLANK" },
  );
});

test("Expert sends its trimmed arguments and no modelled settings", () => {
  const base = emptyTranscodeProfileDraft();
  assert.deepEqual(
    sent(
      transcodeProfileInput({
        ...base,
        name: "Expert",
        level: "EXPERT",
        videoArguments: "  -c:v libsvtav1 -crf 28 ",
        audioOn: true,
        audioArguments: "-c:a libopus -b:a 128k",
      }),
    ),
    {
      name: "Expert",
      kind: "ENCODE",
      level: "EXPERT",
      video: null,
      audio: null,
      expert: {
        videoArguments: "-c:v libsvtav1 -crf 28",
        audioArguments: "-c:a libopus -b:a 128k",
      },
    },
  );
  // A side switched off sends no arguments, even when some were typed.
  assert.deepEqual(
    transcodeExpertInput({
      ...base,
      level: "EXPERT",
      videoArguments: "-c:v libx265",
      audioOn: false,
      audioArguments: "-c:a libopus",
    }),
    { videoArguments: "-c:v libx265", audioArguments: null },
  );
});

test("every hardware choice is offered at Simple and Intermediate", () => {
  assert.deepEqual(TRANSCODE_HARDWARE_CHOICES, [
    "CPU_ONLY",
    "PREFER_GPU",
    "GPU_ONLY",
  ]);
  const base = emptyTranscodeProfileDraft();
  const simple = effectiveTranscodeProfileDraft({
    ...base,
    video: { ...base.video, hardware: "GPU_ONLY" },
  });
  assert.equal(simple.video.hardware, "GPU_ONLY");
});

test("Simple's hidden settings carry their GPU notes on the hardware choice", () => {
  assert.deepEqual(simpleGpuNoteKeys("CPU_ONLY"), []);
  assert.deepEqual(simpleGpuNoteKeys("PREFER_GPU"), [
    "transcoding.gpu.byContentOnCpu",
    "transcoding.gpu.effortNvencOnly",
  ]);
  assert.deepEqual(simpleGpuNoteKeys("GPU_ONLY"), [
    "transcoding.gpu.effortNvencOnly",
  ]);
  // Simple's dynamic range carries its own note.
  assert.equal(
    gpuNoteKey("GPU_ONLY", "hdr", "AUTOMATIC"),
    "transcoding.gpu.dolbyVisionRefusedAutomatic",
  );
});

test("switching to Simple and back keeps the Intermediate settings", () => {
  const base = emptyTranscodeProfileDraft();
  const draft = {
    ...base,
    level: "INTERMEDIATE" as const,
    video: {
      ...base.video,
      hdr: "KEEP_DROP_DOLBY_VISION" as const,
      bitDepth: "EIGHT" as const,
      effort: "FAST" as const,
      byContent: false,
      resolution: "P2160" as const,
    },
    audio: { ...base.audio, channels: "STEREO" as const },
  };
  // What Simple shows and sends is its own fixed set.
  const simple = effectiveTranscodeProfileDraft({ ...draft, level: "SIMPLE" });
  assert.equal(simple.video.bitDepth, "TEN");
  assert.equal(simple.video.resolution, "SAME_AS_SOURCE");
  const sentVideo = sent(
    transcodeProfileInput({ ...draft, name: "S", level: "SIMPLE" }),
  ).video as Record<string, unknown>;
  assert.equal(sentVideo.effort, "SLOW");
  assert.equal(sentVideo.byContent, true);
  // The stored draft is untouched, so Intermediate reads as before.
  const back = effectiveTranscodeProfileDraft({
    ...draft,
    level: "INTERMEDIATE",
  });
  assert.deepEqual(back.video, draft.video);
  assert.equal(back.audio.channels, "STEREO");
});

test("a draft is changed only when it differs from where it started", () => {
  const start = emptyTranscodeProfileDraft();
  assert.equal(transcodeDraftChanged(start, { ...start }), false);
  assert.equal(
    transcodeDraftChanged(start, { ...start, name: "Lantern" }),
    true,
  );
  // Key order does not count as a change.
  const { name, ...rest } = start;
  assert.equal(transcodeDraftChanged(start, { ...rest, name }), false);
});

test("a test result belongs to the arguments it was sent with", () => {
  const sentWith = { videoArguments: "-c:v libx265", audioArguments: null };
  assert.equal(sameExpertArguments(sentWith, { ...sentWith }), true);
  assert.equal(
    sameExpertArguments(sentWith, {
      videoArguments: "-c:v libx265 -crf 20",
      audioArguments: null,
    }),
    false,
  );
});

test("test numbers follow the locale", () => {
  assert.deepEqual(formatTestNumbers(2400, 3.14, "en"), {
    frames: "2,400",
    seconds: "3.1",
  });
  assert.deepEqual(formatTestNumbers(2400, 3.14, "de"), {
    frames: "2.400",
    seconds: "3,1",
  });
  // App codes use an underscore; Intl wants a hyphen.
  assert.equal(formatTestNumbers(2400, 3.14, "pt_BR").seconds, "3,1");
});

test("Require GPU does not offer what only a CPU encode does", () => {
  assert.equal(offeredOnHardware("GPU_ONLY", "byContent"), false);
  assert.equal(offeredOnHardware("PREFER_GPU", "byContent"), true);
  assert.equal(offeredOnHardware("CPU_ONLY", "byContent"), true);
  assert.equal(offeredOnHardware("GPU_ONLY", "effort"), true);
  assert.deepEqual(
    choicesOnHardware(
      "GPU_ONLY",
      "bitDepth",
      ["TEN", "EIGHT", "SAME_AS_SOURCE"],
      "TEN",
    ),
    ["TEN", "SAME_AS_SOURCE"],
  );
  assert.deepEqual(
    choicesOnHardware(
      "PREFER_GPU",
      "bitDepth",
      ["TEN", "EIGHT", "SAME_AS_SOURCE"],
      "TEN",
    ),
    ["TEN", "EIGHT", "SAME_AS_SOURCE"],
  );
  // A profile saved with 8-bit opens showing it.
  assert.deepEqual(
    choicesOnHardware(
      "GPU_ONLY",
      "bitDepth",
      ["TEN", "EIGHT", "SAME_AS_SOURCE"],
      "EIGHT",
    ),
    ["TEN", "EIGHT", "SAME_AS_SOURCE"],
  );
  // Keeping HDR stays offered: only a Dolby Vision source is refused.
  assert.deepEqual(
    choicesOnHardware(
      "GPU_ONLY",
      "hdr",
      ["KEEP", "KEEP_DROP_DOLBY_VISION"],
      "KEEP_DROP_DOLBY_VISION",
    ),
    ["KEEP", "KEEP_DROP_DOLBY_VISION"],
  );
});

test("each GPU mode names its note, and CPU only has none", () => {
  assert.equal(
    gpuNoteKey("PREFER_GPU", "byContent"),
    "transcoding.gpu.byContentOnCpu",
  );
  assert.equal(gpuNoteKey("GPU_ONLY", "byContent"), null);
  assert.equal(
    gpuNoteKey("PREFER_GPU", "bitDepth", "EIGHT"),
    "transcoding.gpu.eightBitOnCpu",
  );
  assert.equal(
    gpuNoteKey("GPU_ONLY", "bitDepth", "EIGHT"),
    "transcoding.gpu.eightBitRefused",
  );
  assert.equal(gpuNoteKey("GPU_ONLY", "bitDepth", "TEN"), null);
  assert.equal(
    gpuNoteKey("PREFER_GPU", "hdr", "KEEP"),
    "transcoding.gpu.dolbyVisionOnCpu",
  );
  assert.equal(
    gpuNoteKey("GPU_ONLY", "hdr", "KEEP"),
    "transcoding.gpu.dolbyVisionRefused",
  );
  assert.equal(gpuNoteKey("GPU_ONLY", "hdr", "KEEP_DROP_DOLBY_VISION"), null);
  assert.equal(
    gpuNoteKey("GPU_ONLY", "effort"),
    "transcoding.gpu.effortNvencOnly",
  );
  for (const rule of TRANSCODE_GPU_RULES) {
    assert.equal(gpuNoteKey("CPU_ONLY", rule.setting, rule.choice), null);
  }
});

test("resolution is a real choice: Simple up to 1080p, Intermediate 2160p", () => {
  assert.deepEqual(resolutionsFor("SIMPLE"), [
    "SAME_AS_SOURCE",
    "P1080",
    "P720",
    "P480",
  ]);
  assert.deepEqual(resolutionsFor("INTERMEDIATE"), [
    "SAME_AS_SOURCE",
    "P2160",
    "P1080",
    "P720",
    "P480",
  ]);
  const base = emptyTranscodeProfileDraft();
  const draft = effectiveTranscodeProfileDraft({
    ...base,
    level: "INTERMEDIATE",
    video: { ...base.video, resolution: "P2160" },
  });
  assert.equal(draft.video.resolution, "P2160");
  // Back at Simple, 2160p is not offered.
  assert.equal(
    effectiveTranscodeProfileDraft({ ...draft, level: "SIMPLE" }).video
      .resolution,
    "SAME_AS_SOURCE",
  );
  assert.equal(
    effectiveTranscodeProfileDraft({
      ...draft,
      level: "SIMPLE",
      video: { ...draft.video, resolution: "P720" },
    }).video.resolution,
    "P720",
  );
});

test("Simple reads as its fixed settings", () => {
  const base = emptyTranscodeProfileDraft();
  const draft = effectiveTranscodeProfileDraft({
    ...base,
    level: "SIMPLE",
    video: {
      ...base.video,
      hdr: "KEEP",
      bitDepth: "EIGHT",
      effort: "FAST",
    },
    audio: { ...base.audio, format: "AAC", channels: "STEREO" },
  });
  assert.equal(draft.video.hdr, "AUTOMATIC");
  assert.equal(draft.video.bitDepth, "TEN");
  assert.equal(draft.video.effort, "SLOW");
  assert.equal(draft.audio.format, "OPUS");
  assert.equal(draft.audio.channels, "SAME_AS_SOURCE");
});

test("a saved Expert profile round-trips through the draft", () => {
  const profile: TranscodeProfile = {
    id: "p1",
    name: "Harbor",
    kind: "ENCODE",
    level: "EXPERT",
    video: null,
    audio: null,
    expert: { videoArguments: "-c:v libx265 -crf 20", audioArguments: null },
  };
  const draft = draftFromTranscodeProfile(profile);
  assert.equal(draft.videoOn, true);
  assert.equal(draft.audioOn, false);
  assert.deepEqual(sent(transcodeProfileInput(draft)), {
    name: "Harbor",
    kind: "ENCODE",
    level: "EXPERT",
    video: null,
    audio: null,
    expert: { videoArguments: "-c:v libx265 -crf 20", audioArguments: null },
  });
});

test("a saved Remux profile opens as Remux and keeps Simple ready for Encode", () => {
  const draft = draftFromTranscodeProfile({
    id: "p2",
    name: "Discs",
    kind: "REMUX",
    level: null,
    video: null,
    audio: null,
    expert: null,
  });
  assert.equal(draft.kind, "REMUX");
  assert.equal(draft.level, "SIMPLE");
  assert.equal(draft.videoOn, true);
});

test("content tuning is always on for Simple and a choice for Intermediate", () => {
  const base = emptyTranscodeProfileDraft();
  const send = (level: "SIMPLE" | "INTERMEDIATE", byContent: boolean) =>
    (
      sent(
        transcodeProfileInput({
          ...base,
          name: "Ember",
          level,
          video: { ...base.video, byContent },
        }),
      ).video as Record<string, unknown>
    ).byContent;
  assert.equal(base.video.byContent, true);
  assert.equal(send("SIMPLE", false), true);
  assert.equal(send("INTERMEDIATE", true), true);
  assert.equal(send("INTERMEDIATE", false), false);
});

test("settings no transcode carries out are offered only while a profile holds them", () => {
  assert.deepEqual(TRANSCODE_SETTINGS_NOT_CARRIED_OUT, ["audio.format"]);
  assert.deepEqual(audioFormatsFor(), ["OPUS"]);
  assert.deepEqual(audioFormatsFor("AAC"), ["OPUS", "AAC"]);
});

test("every level offers SDR, and H.264 is 8-bit SDR only", () => {
  assert.deepEqual(hdrChoicesFor("SIMPLE", "AV_1"), ["AUTOMATIC", "TO_SDR"]);
  assert.deepEqual(hdrChoicesFor("INTERMEDIATE", "HEVC"), [
    "KEEP",
    "KEEP_DROP_DOLBY_VISION",
    "TO_SDR",
  ]);
  assert.deepEqual(hdrChoicesFor("SIMPLE", "H264"), ["TO_SDR"]);
  assert.deepEqual(hdrChoicesFor("INTERMEDIATE", "H264"), ["TO_SDR"]);
  assert.deepEqual(bitDepthsFor("H264"), ["EIGHT"]);
  const base = emptyTranscodeProfileDraft();
  for (const level of ["SIMPLE", "INTERMEDIATE"] as const) {
    const sentVideo = sent(
      transcodeProfileInput({
        ...base,
        name: "Lantern",
        level,
        video: { ...base.video, format: "H264", hdr: "KEEP", bitDepth: "TEN" },
      }),
    ).video as Record<string, unknown>;
    assert.equal(sentVideo.format, "H264");
    assert.equal(sentVideo.hdr, "TO_SDR");
    assert.equal(sentVideo.bitDepth, "EIGHT");
  }
  // Simple keeps an SDR choice for AV1 and HEVC.
  const simpleSdr = effectiveTranscodeProfileDraft({
    ...base,
    video: { ...base.video, hdr: "TO_SDR" },
  });
  assert.equal(simpleSdr.video.hdr, "TO_SDR");
  assert.equal(simpleSdr.video.bitDepth, "TEN");
  // A GPU writes 8-bit H.264, so its 8-bit note is AV1's and HEVC's.
  assert.equal(gpuNoteKey("GPU_ONLY", "bitDepth", "EIGHT", "H264"), null);
  assert.equal(
    gpuNoteKey("GPU_ONLY", "bitDepth", "EIGHT", "HEVC"),
    "transcoding.gpu.eightBitRefused",
  );
  assert.deepEqual(toneMappingMachines(REPORTED), ["gpu"]);
});

test("the table summarises each kind and level", () => {
  const t = (key: string, values?: Record<string, unknown>) =>
    values ? `${key}(${JSON.stringify(values)})` : key;
  const remux = {
    kind: "REMUX" as const,
    level: null,
    video: null,
    audio: null,
  };
  assert.equal(
    transcodeVideoSummary(remux, t),
    "transcoding.profile.copiedUnchanged",
  );
  assert.equal(
    transcodeAudioSummary(remux, t),
    "transcoding.profile.copiedUnchanged",
  );
  const expert = {
    ...remux,
    kind: "ENCODE" as const,
    level: "EXPERT" as const,
  };
  assert.equal(
    transcodeVideoSummary(expert, t),
    "transcoding.profile.customArguments",
  );
  const simple = {
    kind: "ENCODE" as const,
    level: "SIMPLE" as const,
    video: {
      format: "AV_1" as const,
      resolution: "P1080" as const,
      qualityPreset: "HIGH" as const,
      qualityScale: null,
      hdr: "AUTOMATIC" as const,
      bitDepth: "TEN" as const,
      effort: "SLOW" as const,
      hardware: "PREFER_GPU" as const,
      byContent: true,
    },
    audio: null,
  };
  assert.equal(
    transcodeVideoSummary(simple, t),
    "transcoding.videoFormat.AV_1 · transcoding.resolution.P1080 · transcoding.qualityPreset.HIGH",
  );
  assert.equal(
    transcodeAudioSummary(simple, t),
    "transcoding.profile.audioCopied",
  );
  assert.equal(
    transcodeVideoSummary(
      {
        ...simple,
        level: "INTERMEDIATE",
        video: { ...simple.video, qualityPreset: null, qualityScale: 8 },
      },
      t,
    ),
    'transcoding.videoFormat.AV_1 · transcoding.resolution.P1080 · transcoding.profile.qualityValue({"value":8}) · transcoding.bitDepth.TEN',
  );
});

test("a picker names a Remux profile as Remux and an Encode profile by name", () => {
  const t = (key: string) =>
    key === "transcoding.profile.kind.REMUX" ? "Remux" : key;
  assert.equal(
    transcodeProfileOptionLabel({ name: "Discs", kind: "REMUX" }, t),
    "Discs · Remux",
  );
  assert.equal(
    transcodeProfileOptionLabel({ name: "Smaller", kind: "ENCODE" }, t),
    "Smaller",
  );
});

test("Expert needs the system settings permission", () => {
  const expert = { kind: "ENCODE" as const, level: "EXPERT" as const };
  assert.deepEqual(transcodeExpertAccess(expert, true), {
    offered: true,
    readOnly: false,
  });
  // Without it an Expert profile is shown, not edited.
  assert.deepEqual(transcodeExpertAccess(expert, false), {
    offered: false,
    readOnly: true,
  });
  // Moved to another level, it is the viewer's to edit again.
  assert.deepEqual(
    transcodeExpertAccess({ ...expert, level: "INTERMEDIATE" }, false),
    { offered: false, readOnly: false },
  );
  assert.equal(
    transcodeExpertAccess({ kind: "REMUX", level: "EXPERT" }, false).readOnly,
    false,
  );
});

const REPORTED: TranscodeVideoChoices = {
  machines: [
    { id: "local", name: "local" },
    { id: "gpu", name: "Basement" },
  ],
  formats: [
    {
      format: "AV_1",
      softwareMachineIds: ["local"],
      hardwareMachineIds: [],
      hardwareEncoders: [],
    },
    {
      format: "HEVC",
      softwareMachineIds: [],
      hardwareMachineIds: ["gpu"],
      hardwareEncoders: ["hevc_nvenc"],
    },
  ],
  toneMappingMachineIds: ["gpu"],
};

test("a profile is offered what the machines reported", () => {
  assert.deepEqual(reportedHardware(REPORTED, "AV_1", "CPU_ONLY"), [
    "CPU_ONLY",
    "PREFER_GPU",
  ]);
  assert.deepEqual(reportedHardware(REPORTED, "HEVC", "PREFER_GPU"), [
    "PREFER_GPU",
    "GPU_ONLY",
  ]);
  assert.deepEqual(machinesFor(REPORTED, "HEVC", "PREFER_GPU"), ["gpu"]);
  assert.deepEqual(machinesFor(REPORTED, "AV_1", "GPU_ONLY"), []);
});

test("a picker keeps the saved choice no machine reports", () => {
  assert.deepEqual(reportedHardware(REPORTED, "AV_1", "GPU_ONLY"), [
    "CPU_ONLY",
    "PREFER_GPU",
    "GPU_ONLY",
  ]);
  const avOnly: TranscodeVideoChoices = {
    ...REPORTED,
    formats: [REPORTED.formats[0]],
  };
  assert.deepEqual(reportedVideoFormats(avOnly, "AV_1"), ["AV_1"]);
  assert.deepEqual(reportedVideoFormats(avOnly, "HEVC"), ["AV_1", "HEVC"]);
});

test("with no machine reported every choice is offered", () => {
  const none: TranscodeVideoChoices = {
    machines: [],
    formats: [],
    toneMappingMachineIds: [],
  };
  assert.deepEqual(reportedVideoFormats(none, "AV_1"), [
    "AV_1",
    "HEVC",
    "H264",
  ]);
  assert.equal(toneMappingMachines(none), null);
  assert.deepEqual(reportedHardware(null, "HEVC", "CPU_ONLY"), [
    "CPU_ONLY",
    "PREFER_GPU",
    "GPU_ONLY",
  ]);
});
