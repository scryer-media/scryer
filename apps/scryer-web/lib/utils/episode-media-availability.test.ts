import assert from "node:assert/strict";
import test from "node:test";
import {
  calendarAvailabilityPill,
  episodeAvailabilityPill,
  episodeRowAvailabilityPill,
  localDateKey,
  msUntilNextLocalDay,
  type EpisodeMediaAvailability,
} from "./episode-media-availability.ts";

const translate = (key: string) =>
  ({
    "episode.fileOnDisk": "On disk",
    "mediaFile.pendingScan": "Pending scan",
    "mediaFile.scanFailed": "Scan failed",
    "mediaFile.reviewRequired": "Review required",
    "episode.missing": "Missing",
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

test("episode rows report files and missing episodes as muted", () => {
  assert.deepEqual(
    episodeRowAvailabilityPill(availability("UNMONITORED"), translate),
    { tone: "warning", label: "Missing", muted: true },
  );
  assert.deepEqual(
    episodeRowAvailabilityPill(availability("MISSING"), translate),
    { tone: "warning", label: "Missing", muted: true },
  );
  assert.deepEqual(
    episodeRowAvailabilityPill(availability("AVAILABLE", "720p"), translate),
    { tone: "positive", label: "720p", muted: true },
  );
  assert.deepEqual(
    episodeRowAvailabilityPill(availability("PENDING_SCAN"), translate),
    { tone: "warning", label: "Pending scan", muted: false },
  );
});

test("a calendar entry without a file says whether it has aired", () => {
  const words = (key: string) =>
    ({
      "episode.missing": "Missing",
      "episode.airingToday": "Airing today",
      "episode.notAired": "Not aired",
      "calendar.notReleased": "Not released",
    })[key] ?? key;
  const today = "2026-12-13";
  const pill = (airDate: string | null, isMovie = false) =>
    calendarAvailabilityPill(availability("MISSING"), words, {
      airDate,
      today,
      isMovie,
    });

  assert.deepEqual(pill("2026-12-12"), {
    tone: "negative",
    label: "Missing",
    airState: "missing",
  });
  assert.equal(pill("2026-12-13")?.airState, "airing-today");
  assert.equal(pill("2026-12-13")?.label, "Airing today");
  assert.equal(pill("2026-12-14")?.airState, "not-aired");
  assert.equal(pill("2026-12-14")?.label, "Not aired");
  assert.equal(pill(null)?.airState, "not-aired");
  // A movie reads as not released through the day it becomes wanted.
  assert.equal(pill("2026-12-13", true)?.label, "Not released");
  assert.equal(pill("2026-12-13", true)?.airState, "not-aired");
  assert.equal(pill("2026-12-12", true)?.airState, "missing");
});

test("a calendar entry with a file or unmonitored keeps its badge", () => {
  const options = {
    airDate: "2026-12-12",
    today: "2026-12-13",
    isMovie: false,
  };
  assert.deepEqual(
    calendarAvailabilityPill(
      availability("AVAILABLE", "1080p"),
      translate,
      options,
    ),
    { tone: "positive", label: "1080p", airState: null },
  );
  assert.equal(
    calendarAvailabilityPill(availability("UNMONITORED"), translate, options),
    null,
  );
});

test("the local day is the viewer's own date", () => {
  assert.equal(localDateKey(new Date(2026, 0, 5, 23, 59)), "2026-01-05");
  assert.equal(msUntilNextLocalDay(new Date(2026, 0, 5, 23, 59, 0, 0)), 60_000);
});
