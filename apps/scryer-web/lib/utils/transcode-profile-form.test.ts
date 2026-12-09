import assert from "node:assert/strict";
import test from "node:test";

import type { TranscodeProfile } from "../graphql/transcoding.ts";
import {
  TranscodeDraftNumberError,
  draftFromTranscodeProfile,
  emptyTranscodeProfileDraft,
  normalizeTranscodeProfileDraft,
  transcodeProfileInput,
} from "./transcode-profile-form.ts";

test("a new Simple profile sends a preset, never a scale", () => {
  const draft = { ...emptyTranscodeProfileDraft(), name: "  Lantern  " };
  const input = transcodeProfileInput(draft);
  assert.equal(input.name, "Lantern");
  const video = input.video as Record<string, unknown>;
  assert.equal(video.qualityPreset, "BALANCED");
  assert.equal(video.qualityScale, null);
  assert.equal(video.hdr, "AUTOMATIC");
  assert.equal(input.audio, null, "audio left as is is not sent");
});

test("Intermediate sends a scale and a bitrate, and never Automatic HDR", () => {
  const draft = normalizeTranscodeProfileDraft({
    ...emptyTranscodeProfileDraft(),
    name: "Mid",
    level: "INTERMEDIATE",
    audioOn: true,
  });
  assert.equal(draft.video.hdr, "KEEP");
  const input = transcodeProfileInput(draft);
  const video = input.video as Record<string, unknown>;
  const audio = input.audio as Record<string, unknown>;
  assert.equal(video.qualityPreset, null);
  assert.equal(video.qualityScale, 7);
  assert.equal(audio.qualityPreset, null);
  assert.equal(audio.bitratePerChannelKbps, 64);
});

test("encoding in Scryer forces AV1 and drops the hardware choice", () => {
  const base = emptyTranscodeProfileDraft();
  const draft = normalizeTranscodeProfileDraft({
    ...base,
    encoder: "IN_SCRYER",
    level: "EXPERT",
    video: { ...base.video, format: "HEVC", hardware: "GPU_ONLY" },
  });
  assert.equal(draft.video.format, "AV_1");
  assert.equal(draft.video.hardware, "PREFER_GPU");
});

test("going back to Simple restores its fixed settings", () => {
  const base = emptyTranscodeProfileDraft();
  const draft = normalizeTranscodeProfileDraft({
    ...base,
    level: "SIMPLE",
    video: {
      ...base.video,
      resolution: "P2160",
      hdr: "TO_SDR",
      bitDepth: "EIGHT",
      effort: "FAST",
      hardware: "CPU_ONLY",
    },
    audio: { ...base.audio, format: "AAC", channels: "STEREO" },
  });
  assert.equal(draft.video.resolution, "SAME_AS_SOURCE");
  assert.equal(draft.video.hdr, "AUTOMATIC");
  assert.equal(draft.video.bitDepth, "TEN");
  assert.equal(draft.video.effort, "SLOW");
  assert.equal(draft.video.hardware, "PREFER_GPU");
  assert.equal(draft.audio.format, "OPUS");
  assert.equal(draft.audio.channels, "SAME_AS_SOURCE");
});

test("expert settings go to the encoder that uses them, blanks left out", () => {
  const base = emptyTranscodeProfileDraft();
  const remote = transcodeProfileInput({
    ...base,
    name: "Expert",
    level: "EXPERT",
    video: {
      ...base.video,
      ffmpeg: { ...base.video.ffmpeg, crf: " 24 ", preset: "slow" },
      rav1e: { ...base.video.rav1e, speed: "4" },
    },
  });
  const video = remote.video as Record<string, unknown>;
  const ffmpeg = video.ffmpeg as Record<string, unknown>;
  assert.equal(ffmpeg.crf, 24);
  assert.equal(ffmpeg.preset, "slow");
  assert.equal(ffmpeg.tune, null);
  assert.equal(video.rav1E, null);

  const untouched = transcodeProfileInput({
    ...base,
    name: "Plain expert",
    level: "EXPERT",
  });
  assert.equal((untouched.video as Record<string, unknown>).ffmpeg, null);
});

test("a typed number that is not whole names its setting", () => {
  const base = emptyTranscodeProfileDraft();
  assert.throws(
    () =>
      transcodeProfileInput({
        ...base,
        level: "EXPERT",
        video: { ...base.video, ffmpeg: { ...base.video.ffmpeg, crf: "2.5" } },
      }),
    (error: unknown) =>
      error instanceof TranscodeDraftNumberError &&
      error.field === "video.ffmpeg.crf",
  );
});

test("a saved profile round-trips through the draft", () => {
  const profile: TranscodeProfile = {
    id: "p1",
    name: "Harbor",
    encoder: "IN_SCRYER",
    level: "EXPERT",
    video: {
      format: "AV_1",
      resolution: "P1080",
      qualityPreset: null,
      qualityScale: 8,
      hdr: "TO_SDR",
      bitDepth: "TEN",
      effort: "NORMAL",
      hardware: "PREFER_GPU",
      byContent: false,
      ffmpeg: null,
      rav1E: {
        speed: 6,
        quantizer: null,
        tiles: 4,
        minKeyframeInterval: null,
        maxKeyframeInterval: 240,
        tune: "PSYCHOVISUAL",
        filmGrain: null,
        lowLatency: false,
      },
    },
    audio: null,
  };
  const draft = draftFromTranscodeProfile(profile);
  assert.equal(draft.audioOn, false);
  const input = transcodeProfileInput(draft);
  const video = input.video as Record<string, unknown>;
  assert.equal(video.qualityScale, 8);
  assert.equal(video.hdr, "TO_SDR");
  assert.deepEqual(video.rav1E, {
    speed: 6,
    quantizer: null,
    tiles: 4,
    minKeyframeInterval: null,
    maxKeyframeInterval: 240,
    filmGrain: null,
    tune: "PSYCHOVISUAL",
    lowLatency: false,
  });
  assert.equal(input.audio, null);
});

test("content tuning is always on for Simple, a choice for Intermediate and off for Expert", () => {
  const base = emptyTranscodeProfileDraft();
  const send = (
    level: "SIMPLE" | "INTERMEDIATE" | "EXPERT",
    byContent: boolean,
  ) =>
    (
      transcodeProfileInput({
        ...base,
        name: "Ember",
        level,
        video: { ...base.video, byContent },
      }).video as Record<string, unknown>
    ).byContent;
  assert.equal(base.video.byContent, true);
  assert.equal(send("SIMPLE", false), true);
  assert.equal(send("INTERMEDIATE", true), true);
  assert.equal(send("INTERMEDIATE", false), false);
  assert.equal(send("EXPERT", true), false);
});
