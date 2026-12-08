import assert from "node:assert/strict";
import test from "node:test";

import {
  AUDIO_FFMPEG_KEYS,
  RAV1E_KEYS,
  VIDEO_FFMPEG_KEYS,
  expertEntries,
} from "./transcode-record-rows.ts";

test("only listed settings show, so __typename never becomes a row", () => {
  const settings = {
    __typename: "FfmpegVideoSettings",
    encoder: "libx265",
    crf: 20,
    preset: null,
    deinterlace: true,
    extraArgs: "-x265-params aq-mode=3",
  };
  assert.deepEqual(expertEntries(settings, VIDEO_FFMPEG_KEYS), [
    { key: "encoder", value: "libx265" },
    { key: "crf", value: 20 },
    { key: "deinterlace", value: true },
    { key: "extraArgs", value: "-x265-params aq-mode=3" },
  ]);
});

test("unset, false and missing settings are left out", () => {
  const settings = {
    __typename: "Rav1eSettings",
    speed: 4,
    tune: "PSYCHOVISUAL",
    lowLatency: false,
    filmGrain: null,
  };
  assert.deepEqual(expertEntries(settings, RAV1E_KEYS), [
    { key: "speed", value: 4 },
    { key: "tune", value: "PSYCHOVISUAL" },
  ]);
  assert.deepEqual(expertEntries(null, AUDIO_FFMPEG_KEYS), []);
});

test("rows follow the key list's order, not the response's", () => {
  const settings = {
    __typename: "FfmpegAudioSettings",
    loudness: "ebu",
    encoder: "libopus",
  };
  assert.deepEqual(
    expertEntries(settings, AUDIO_FFMPEG_KEYS).map((entry) => entry.key),
    ["encoder", "loudness"],
  );
});
