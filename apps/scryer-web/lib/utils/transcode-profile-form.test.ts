import assert from "node:assert/strict";
import test from "node:test";

import type { TranscodeProfile } from "../graphql/transcoding.ts";
import {
  TRANSCODE_GPU_RULES,
  audioFormatsFor,
  choicesOnHardware,
  draftFromTranscodeProfile,
  emptyTranscodeProfileDraft,
  gpuNoteKey,
  hardwareChoicesFor,
  hdrChoicesFor,
  offeredOnHardware,
  normalizeTranscodeProfileDraft,
  resolutionsFor,
  transcodeAudioSummary,
  transcodeExpertInput,
  transcodeProfileInput,
  transcodeVideoSummary,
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
    encoder: "REMOTE_WORKER",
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
  const draft = normalizeTranscodeProfileDraft({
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
      encoder: "REMOTE_WORKER",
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
      videoArguments: "   ",
      audioOn: true,
    }),
    { ok: false, problem: "NOTHING_ENCODED" },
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
      encoder: "REMOTE_WORKER",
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

test("encoding in Scryer forces AV1 and drops the hardware choice", () => {
  const base = emptyTranscodeProfileDraft();
  const draft = normalizeTranscodeProfileDraft({
    ...base,
    encoder: "IN_SCRYER",
    level: "INTERMEDIATE",
    video: { ...base.video, format: "HEVC", hardware: "GPU_ONLY" },
  });
  assert.equal(draft.video.format, "AV_1");
  assert.equal(draft.video.hardware, "PREFER_GPU");
});

test("a remote worker offers every hardware choice at Intermediate, and Simple is Prefer GPU", () => {
  assert.deepEqual(hardwareChoicesFor("REMOTE_WORKER", "INTERMEDIATE"), [
    "CPU_ONLY",
    "PREFER_GPU",
    "GPU_ONLY",
  ]);
  assert.deepEqual(hardwareChoicesFor("REMOTE_WORKER", "SIMPLE"), [
    "PREFER_GPU",
  ]);
  const base = emptyTranscodeProfileDraft();
  const intermediate = normalizeTranscodeProfileDraft({
    ...base,
    level: "INTERMEDIATE",
    video: { ...base.video, hardware: "GPU_ONLY" },
  });
  assert.equal(intermediate.video.hardware, "GPU_ONLY");
  assert.equal(
    normalizeTranscodeProfileDraft({ ...intermediate, level: "SIMPLE" }).video
      .hardware,
    "PREFER_GPU",
  );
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
  const draft = normalizeTranscodeProfileDraft({
    ...base,
    level: "INTERMEDIATE",
    video: { ...base.video, resolution: "P2160" },
  });
  assert.equal(draft.video.resolution, "P2160");
  // Back at Simple, 2160p is not offered.
  assert.equal(
    normalizeTranscodeProfileDraft({ ...draft, level: "SIMPLE" }).video
      .resolution,
    "SAME_AS_SOURCE",
  );
  assert.equal(
    normalizeTranscodeProfileDraft({
      ...draft,
      level: "SIMPLE",
      video: { ...draft.video, resolution: "P720" },
    }).video.resolution,
    "P720",
  );
});

test("going back to Simple restores its fixed settings", () => {
  const base = emptyTranscodeProfileDraft();
  const draft = normalizeTranscodeProfileDraft({
    ...base,
    level: "SIMPLE",
    video: {
      ...base.video,
      hdr: "TO_SDR",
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
    encoder: "REMOTE_WORKER",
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
    encoder: "REMOTE_WORKER",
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
    encoder: "REMOTE_WORKER",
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
  assert.deepEqual(hdrChoicesFor("INTERMEDIATE"), [
    "KEEP",
    "KEEP_DROP_DOLBY_VISION",
  ]);
  assert.deepEqual(hdrChoicesFor("INTERMEDIATE", "TO_SDR"), [
    "KEEP",
    "KEEP_DROP_DOLBY_VISION",
    "TO_SDR",
  ]);
  assert.deepEqual(audioFormatsFor(), ["OPUS"]);
  assert.deepEqual(audioFormatsFor("AAC"), ["OPUS", "AAC"]);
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
