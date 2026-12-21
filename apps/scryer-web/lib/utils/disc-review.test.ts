import assert from "node:assert/strict";
import test from "node:test";
import type {
  MediaAnalysisAttempt,
  MediaAnalysisDetails,
  MediaDiscMetadata,
  MediaDiscTitle,
  MediaStreamDetail,
} from "../types/media-analysis.ts";
import type {
  ManualDiscFolder,
  ManualDiscFolderTitle,
} from "./manual-import-video-facts.ts";
import {
  discEpisodeSelections,
  discFolderAudioTrackLabel,
  discFolderAudioTracks,
  discFolderLanguages,
  discFolderOutcome,
  discFolderSameClipsNote,
  discFolderTitleLabel,
  discNeedsReview,
  discOutcome,
  discReviewInventory,
  discTitleAudioCount,
  discTitleIdentity,
  discTitleLabel,
  discTitleSelectable,
  discTitleVideoSummary,
  formatDiscDuration,
  hasDiscInventory,
} from "./disc-review.ts";

const report: MediaAnalysisAttempt["report"] = {
  status: "INCOMPLETE",
  bytesRead: 0,
  seeks: 0,
  elapsedMs: 1,
  budgetExhausted: false,
  warnings: [],
};
function title(id: string, aliases: string[] = []): MediaDiscTitle {
  return {
    id,
    aliases,
    durationSeconds: 1800,
    angleCount: 1,
    segments: [],
    chapters: [],
    streams: [],
    report,
  };
}
const saved: MediaDiscMetadata = {
  discType: "bluray",
  filesystem: "UDF",
  volumeLabel: null,
  titles: [title("00001"), title("00002")],
  selectedTitleId: "00001",
  automaticSelection: false,
  selection: {
    titleId: "00001",
    episodeMappings: [{ discTitleId: "00002", episodeIds: ["episode-2"] }],
  },
};
const inspected: MediaDiscMetadata = {
  ...saved,
  titles: [title("00003", ["00002"]), title("00004")],
  selectedTitleId: "00004",
  selection: {
    titleId: "00004",
    episodeMappings: [
      { discTitleId: "00004", episodeIds: ["rejected-episode"] },
    ],
  },
};
const attempt: MediaAnalysisAttempt = {
  revision: 1,
  attemptedAt: "2026-09-08T00:00:00Z",
  succeeded: false,
  report,
  disc: inspected,
};

test("failed disc inspection shows new titles while keeping saved selection and coverage", () => {
  const inventory = discReviewInventory(saved, attempt);
  assert.deepEqual(
    inventory?.titles.map((item) => item.id),
    ["00003", "00004"],
  );
  assert.equal(
    discTitleIdentity(saved.selection.titleId!, inventory),
    "00001",
    "retain the missing override for explicit review",
  );
  assert.deepEqual(discEpisodeSelections(saved, inventory), {
    "00003": "episode-2",
  });
  assert.equal(saved.selection.titleId, "00001");
  assert.equal(saved.selection.episodeMappings[0].discTitleId, "00002");
});

test("disc controls are offered only when an inventory exists", () => {
  assert.equal(
    hasDiscInventory(saved),
    true,
    "stored disc metadata is reviewable",
  );
  assert.equal(
    hasDiscInventory(null, attempt),
    true,
    "a failed inspection supplies an inventory of its own",
  );
  assert.equal(
    hasDiscInventory(null),
    false,
    "a plain file has nothing to review",
  );
  assert.equal(hasDiscInventory(null, { ...attempt, disc: undefined }), false);
  assert.equal(
    hasDiscInventory(null, { ...attempt, succeeded: true, disc: inspected }),
    false,
    "a successful attempt defers to the stored inventory",
  );
});

test("legacy or successful attempts retain the stored inventory", () => {
  assert.equal(discReviewInventory(saved), saved);
  assert.equal(
    discReviewInventory(saved, { ...attempt, disc: undefined }),
    saved,
  );
  assert.equal(
    discReviewInventory(saved, { ...attempt, succeeded: true }),
    saved,
  );
  assert.deepEqual(discEpisodeSelections(saved, { ...inspected, titles: [] }), {
    "00002": "episode-2",
  });
  assert.equal(discReviewInventory(null, attempt), inspected);
});

const complete = { ...report, status: "COMPLETE" as const };
function analysisFor(
  disc: MediaDiscMetadata | null,
  status: MediaAnalysisAttempt["report"]["status"] = "COMPLETE",
): MediaAnalysisDetails {
  return {
    revision: 1,
    durationSeconds: 1800,
    overallBitrateBps: null,
    selectedProgramId: null,
    selectedVideoId: null,
    report: { ...complete, status },
    programs: [],
    streams: [],
    chapters: [],
    attachments: [],
    captionServices: [],
    disc,
  } as unknown as MediaAnalysisDetails;
}

test("disc outcome tells the four states apart and flags only the two needing a person", () => {
  const automatic: MediaDiscMetadata = {
    ...saved,
    titles: [{ ...title("00001"), report: complete }],
    selectedTitleId: "00001",
    automaticSelection: true,
    selection: { titleId: null, episodeMappings: [] },
  };
  assert.deepEqual(discOutcome(analysisFor(automatic)), {
    kind: "automatic",
    titleId: "00001",
  });
  assert.deepEqual(
    discOutcome(analysisFor({ ...automatic, automaticSelection: false })),
    { kind: "manual", titleId: "00001" },
  );
  assert.deepEqual(
    discOutcome(analysisFor({ ...automatic, selectedTitleId: null })),
    { kind: "unselected" },
  );
  assert.deepEqual(discOutcome(analysisFor(automatic, "INCOMPLETE")), {
    kind: "incomplete",
    status: "INCOMPLETE",
  });
  assert.deepEqual(
    discOutcome(analysisFor(automatic), attempt),
    { kind: "incomplete", status: "INCOMPLETE" },
    "a failed re-inspection outranks the saved outcome",
  );
  assert.equal(
    discOutcome(analysisFor(null)),
    null,
    "a plain file has no disc outcome",
  );
  assert.equal(discOutcome(null), null);
  assert.equal(discNeedsReview({ kind: "automatic", titleId: "00001" }), false);
  assert.equal(discNeedsReview({ kind: "manual", titleId: "00001" }), false);
  assert.equal(discNeedsReview({ kind: "unselected" }), true);
  assert.equal(
    discNeedsReview({ kind: "incomplete", status: "ENCRYPTED" }),
    true,
  );
  assert.equal(discNeedsReview(null), false);
});

test("disc title presentation helpers", () => {
  assert.equal(formatDiscDuration(6725), "1h 52m");
  assert.equal(formatDiscDuration(1390), "23m 10s");
  assert.equal(formatDiscDuration(45), "45s");
  assert.equal(formatDiscDuration(null), null);
  assert.equal(formatDiscDuration(Number.NaN), null);
  const video = {
    kind: "VIDEO",
    codec: "hevc",
    width: 3840,
    height: 2160,
  } as MediaStreamDetail;
  const audio = { kind: "AUDIO", codec: "truehd" } as MediaStreamDetail;
  const rich: MediaDiscTitle = {
    ...title("00007"),
    report: complete,
    streams: [video, audio, audio],
    durationSeconds: 6725,
  };
  assert.equal(discTitleVideoSummary(rich), "2160p HEVC");
  assert.equal(discTitleVideoSummary(title("00008")), null);
  assert.equal(discTitleAudioCount(rich), 2);
  assert.equal(discTitleSelectable(rich), true);
  assert.equal(
    discTitleSelectable(title("00009")),
    false,
    "an incompletely inspected title cannot be chosen",
  );
  const t = (key: string, values?: Record<string, string | number>) =>
    key === "mediaFile.discTitleIdentity"
      ? `Title ${values?.id}`
      : key === "label.unknown"
        ? "Unknown"
        : key;
  assert.equal(discTitleLabel(rich, t), "Title 00007 · 1h 52m · complete");
  assert.equal(
    discTitleLabel({ ...title("00009"), durationSeconds: null }, t),
    "Title 00009 · Unknown · incomplete",
  );
});

function folderTitle(
  id: string,
  durationSeconds: number | null,
): ManualDiscFolderTitle {
  return {
    id,
    durationSeconds,
    chapterCount: 12,
    clipCount: 1,
    angleCount: 1,
    audioTracks: [
      { language: "eng", codec: "TRUEHD", layout: "MULTI_CHANNEL" },
      { language: "deu", codec: "AC3", layout: "STEREO" },
    ],
    subtitleTracks: [],
    dolbyVision: false,
    sameClipsAs: [],
    sameClipsCopiedTitleId: null,
  };
}

test("a Blu-ray folder's outcome uses the disc kinds: automatic when Scryer would pick, unselected when it holds", () => {
  const clear: ManualDiscFolder = {
    holdReasonCode: null,
    automaticTitleId: "00001",
    titleCount: 2,
    titles: [folderTitle("00001", 7200), folderTitle("00002", 600)],
  };
  assert.deepEqual(discFolderOutcome(clear), {
    kind: "automatic",
    titleId: "00001",
  });
  assert.equal(discNeedsReview(discFolderOutcome(clear)), false);

  const held: ManualDiscFolder = {
    ...clear,
    holdReasonCode: "IMPORT_DISC_TITLE_UNCLEAR",
    automaticTitleId: null,
  };
  assert.deepEqual(discFolderOutcome(held), { kind: "unselected" });
  assert.equal(discNeedsReview(discFolderOutcome(held)), true);
  assert.equal(
    discFolderOutcome(null),
    null,
    "a plain clip has no disc outcome",
  );
  assert.equal(discFolderOutcome(undefined), null);
});

test("Blu-ray folder title presentation marks the automatic choice", () => {
  const folder: ManualDiscFolder = {
    holdReasonCode: null,
    automaticTitleId: "00001",
    titleCount: 2,
    titles: [folderTitle("00001", 7200), folderTitle("00002", null)],
  };
  const t = (key: string, values?: Record<string, string | number>) =>
    key === "mediaFile.discTitleIdentity"
      ? `Title ${values?.id}`
      : key === "label.unknown"
        ? "Unknown"
        : key === "mediaInfo.discFolderAutomatic"
          ? "Automatic choice"
          : key;
  assert.equal(
    discFolderTitleLabel(folder.titles[0], folder, t),
    "Title 00001 · 2h 00m · Automatic choice",
  );
  assert.equal(
    discFolderTitleLabel(folder.titles[1], folder, t),
    "Title 00002 · Unknown",
  );
});

const folderT = (key: string, values?: Record<string, string | number>) => {
  const layouts: Record<string, string> = {
    "mediaInfo.discAudioLayout.MONO": "Mono",
    "mediaInfo.discAudioLayout.STEREO": "Stereo",
    "mediaInfo.discAudioLayout.MULTI_CHANNEL": "Multichannel",
    "mediaInfo.discAudioLayout.STEREO_AND_MULTI_CHANNEL":
      "Stereo + multichannel",
    "mediaInfo.discAudioOtherCodec": "Other codec",
  };
  if (key === "mediaInfo.discFolderSameClips")
    return `Same clips as ${values?.titles}`;
  return layouts[key] ?? key;
};

test("a disc audio track reads codec, declared layout and language from codes", () => {
  assert.equal(
    discFolderAudioTrackLabel(
      { language: "eng", codec: "TRUEHD", layout: "MULTI_CHANNEL" },
      folderT,
    ),
    "TrueHD Multichannel · ENG",
  );
  assert.equal(
    discFolderAudioTrackLabel(
      { language: null, codec: "DTS_HD_MA", layout: null },
      folderT,
    ),
    "DTS-HD MA",
    "no layout and no language leave the codec alone",
  );
  assert.equal(
    discFolderAudioTrackLabel(
      { language: "fra", codec: "OTHER", layout: "STEREO_AND_MULTI_CHANNEL" },
      folderT,
    ),
    "Other codec Stereo + multichannel · FRA",
  );
  assert.equal(
    discFolderAudioTracks(folderTitle("00001", 7200).audioTracks, folderT),
    "TrueHD Multichannel · ENG, AC-3 Stereo · DEU",
  );
  assert.equal(discFolderAudioTracks([], folderT), null);
});

test("disc subtitle languages are listed once each, unnamed ones left out", () => {
  assert.equal(
    discFolderLanguages([
      { language: "eng" },
      { language: null },
      { language: "fra" },
      { language: "eng" },
    ]),
    "ENG, FRA",
  );
  assert.equal(discFolderLanguages([{ language: null }]), null);
  assert.equal(discFolderLanguages([]), null);
});

test("the same-clips note names the other titles and marks the one automatic import copies", () => {
  assert.equal(
    discFolderSameClipsNote(folderTitle("00001", 7200), folderT),
    null,
  );
  const fullest = {
    ...folderTitle("00001", 7200),
    sameClipsAs: ["00003"],
    sameClipsCopiedTitleId: "00001",
  };
  assert.deepEqual(discFolderSameClipsNote(fullest, folderT), {
    text: "Same clips as 00003",
    fullest: true,
  });
  const lean = {
    ...folderTitle("00003", 7200),
    sameClipsAs: ["00001"],
    sameClipsCopiedTitleId: "00001",
  };
  assert.deepEqual(discFolderSameClipsNote(lean, folderT), {
    text: "Same clips as 00001",
    fullest: false,
  });
  const neither = { ...lean, sameClipsCopiedTitleId: null };
  assert.equal(discFolderSameClipsNote(neither, folderT)?.fullest, false);
});
