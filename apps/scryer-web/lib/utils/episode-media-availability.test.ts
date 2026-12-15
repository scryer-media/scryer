import assert from "node:assert/strict";
import test from "node:test";
import {
  calendarAvailabilityPill,
  episodeBadgeShapes,
  localDateKey,
  msUntilNextLocalDay,
  episodeAvailabilityPill,
  episodeRowAvailabilityPill,
  type EpisodeMediaAvailability,
} from "./episode-media-availability.ts";

const translate = (key: string) =>
  ({
    "episode.fileOnDisk": "On disk",
    "mediaFile.pendingScan": "Pending scan",
    "mediaFile.scanFailed": "Scan failed",
    "mediaFile.reviewRequired": "Review required",
    "episode.missing": "Missing",
    "episode.notAired": "Not aired",
    "episode.airingToday": "Airing today",
    "calendar.notReleased": "Not released",
  })[key] ?? key;

function availability(
  state: EpisodeMediaAvailability["state"],
  primaryQualityLabel: string | null = null,
): EpisodeMediaAvailability {
  return { state, primaryQualityLabel };
}

test("episode availability maps every compact state to its collapsed-row pill", () => {
  assert.deepEqual(
    episodeAvailabilityPill(availability("AVAILABLE", "1080p"), translate),
    { tone: "positive", label: "1080p" },
  );
  assert.deepEqual(
    episodeAvailabilityPill(availability("AVAILABLE"), translate),
    { tone: "positive", label: "On disk" },
  );
  assert.deepEqual(
    episodeAvailabilityPill(availability("PENDING_SCAN"), translate),
    { tone: "warning", label: "Pending scan" },
  );
  assert.deepEqual(
    episodeAvailabilityPill(availability("SCAN_FAILED"), translate),
    { tone: "negative", label: "Scan failed" },
  );
  assert.deepEqual(
    episodeAvailabilityPill(availability("REVIEW_REQUIRED"), translate),
    { tone: "warning", label: "Review required" },
  );
  assert.deepEqual(
    episodeAvailabilityPill(availability("MISSING"), translate),
    { tone: "warning", label: "Missing" },
  );
  assert.equal(
    episodeAvailabilityPill(availability("UNMONITORED"), translate),
    null,
  );
});

const row = (
  state: EpisodeMediaAvailability["state"],
  files: Partial<EpisodeMediaAvailability> = {},
  airDate: string | null = "2026-01-01",
) =>
  episodeRowAvailabilityPill(
    { ...availability(state, "1080p"), ...files },
    translate,
    { airDate, today: "2026-06-01" },
  );

test("a row without a file says whether the episode has aired", () => {
  const missing = { tone: "negative", label: "Missing", muted: true };
  assert.deepEqual(row("MISSING"), missing);
  assert.deepEqual(row("UNMONITORED"), missing);
  assert.deepEqual(row("MISSING", {}, "2026-05-31"), missing);
  const unaired = { tone: "info", label: "Not aired", muted: true };
  assert.deepEqual(row("MISSING", {}, "2026-06-02"), unaired);
  assert.deepEqual(row("UNMONITORED", {}, null), unaired);
});

test("a row counts additional files and marks the ones with no primary", () => {
  assert.deepEqual(row("AVAILABLE", { hasPrimaryFile: true }), {
    tone: "positive",
    label: "1080p",
    muted: true,
  });
  assert.deepEqual(
    row("AVAILABLE", { hasPrimaryFile: true, additionalFileCount: 1 }),
    { tone: "positive", label: "1080p +1", muted: true },
  );
  assert.deepEqual(
    row("AVAILABLE", {
      additionalFileCount: 2,
      additionalQualityLabel: "4K",
    }),
    { tone: "additional", label: "4K +1", muted: true },
  );
  assert.deepEqual(
    row("AVAILABLE", {
      additionalFileCount: 1,
      additionalQualityLabel: "4K",
    }),
    { tone: "additional", label: "4K", muted: true },
  );
  // A scan state is read the same way: with no primary file its own file is
  // one of the additional ones, so "+N" counts the others.
  assert.deepEqual(row("PENDING_SCAN", { additionalFileCount: 1 }), {
    tone: "warning",
    label: "Pending scan",
    muted: false,
  });
  assert.equal(
    row("REVIEW_REQUIRED", { additionalFileCount: 2 }).label,
    "Review required +1",
  );
  assert.equal(
    row("SCAN_FAILED", { hasPrimaryFile: true, additionalFileCount: 1 }).label,
    "Scan failed +1",
  );
});

test("a calendar entry follows the rows, and a movie says not released", () => {
  const entry = (
    state: EpisodeMediaAvailability["state"],
    airDate: string,
    isMovie = false,
  ) =>
    calendarAvailabilityPill(availability(state, "1080p"), translate, {
      airDate,
      today: "2026-06-01",
      isMovie,
    });
  assert.equal(entry("MISSING", "2026-06-01T23:00:00").label, "Airing today");
  assert.equal(entry("UNMONITORED", "2026-05-01").label, "Missing");
  assert.equal(entry("MISSING", "2026-06-02").label, "Not aired");
  assert.equal(entry("MISSING", "2026-06-02", true).label, "Not released");
  assert.equal(entry("MISSING", "2026-06-01", true).label, "Not released");
  assert.equal(entry("MISSING", "2026-05-31", true).label, "Missing");
  assert.equal(entry("UNMONITORED", "2026-05-01", true).tone, "negative");
  assert.equal(entry("AVAILABLE", "2026-05-01", true).label, "1080p");
});

test("the day changes at the next local midnight", () => {
  assert.equal(
    msUntilNextLocalDay(new Date(2026, 5, 1, 23, 59, 30, 0)),
    30_000,
  );
  assert.equal(
    msUntilNextLocalDay(new Date(2026, 11, 31, 0, 0, 0, 0)),
    24 * 60 * 60 * 1000,
  );
});

test("today is the local calendar day, not a locale's date format", () => {
  assert.equal(localDateKey(new Date(2026, 0, 5, 23, 59)), "2026-01-05");
});

test("on the air date an episode without a file is airing today", () => {
  const today = "2026-06-01";
  const on = { airDate: today, today };
  assert.deepEqual(
    episodeRowAvailabilityPill(availability("MISSING"), translate, on),
    { tone: "today", label: "Airing today", muted: true },
  );
  assert.equal(
    episodeRowAvailabilityPill(
      availability("AVAILABLE", "1080p"),
      translate,
      on,
    ).label,
    "1080p",
  );
  assert.equal(
    calendarAvailabilityPill(availability("MISSING"), translate, {
      ...on,
      isMovie: true,
    }).label,
    "Not released",
  );
});

test("a title's badges are listed once each, with whether they carry an icon", () => {
  const episode = (state: EpisodeMediaAvailability["state"]) => ({
    airDate: "2026-01-01",
    mediaAvailability: availability(state, "1080p"),
  });
  assert.deepEqual(
    episodeBadgeShapes(
      ["AVAILABLE", "MISSING", "AVAILABLE", "SCAN_FAILED"].map((state) =>
        episode(state as EpisodeMediaAvailability["state"]),
      ),
      translate,
      "2026-06-01",
    ),
    [
      { label: "1080p", icon: false },
      { label: "Missing", icon: false },
      { label: "Scan failed", icon: true },
    ],
  );
});
