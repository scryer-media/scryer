/** What the server says about an episode's file. */
export type EpisodeMediaAvailabilityState =
  | "AVAILABLE"
  | "PENDING_SCAN"
  | "SCAN_FAILED"
  | "REVIEW_REQUIRED"
  | "MISSING"
  | "UNMONITORED";

export type EpisodeMediaAvailability = {
  state: EpisodeMediaAvailabilityState;
  primaryQualityLabel: string | null;
};

export type EpisodeAvailabilityPill = {
  tone: "positive" | "warning" | "negative";
  label: string;
};

export type EpisodeRowAvailabilityPill = EpisodeAvailabilityPill & {
  muted: boolean;
};

export function episodeAvailabilityPill(
  availability: EpisodeMediaAvailability,
  translate: (key: string) => string,
): EpisodeAvailabilityPill | null {
  switch (availability.state) {
    case "AVAILABLE":
      return {
        tone: "positive",
        label:
          availability.primaryQualityLabel || translate("episode.fileOnDisk"),
      };
    case "PENDING_SCAN":
      return { tone: "warning", label: translate("mediaFile.pendingScan") };
    case "REVIEW_REQUIRED":
      return { tone: "warning", label: translate("mediaFile.reviewRequired") };
    case "SCAN_FAILED":
      return { tone: "negative", label: translate("mediaFile.scanFailed") };
    case "MISSING":
      return { tone: "warning", label: translate("episode.missing") };
    case "UNMONITORED":
      return null;
  }
}

/**
 * Episode rows say when there is no file even for an unmonitored episode.
 * UNMONITORED is only ever reported for an episode with no file. Having a file
 * or not is the normal case for a season, so only states that need attention
 * stay at full strength.
 */
export function episodeRowAvailabilityPill(
  availability: EpisodeMediaAvailability,
  translate: (key: string) => string,
): EpisodeRowAvailabilityPill {
  const pill = episodeAvailabilityPill(availability, translate);
  if (!pill || availability.state === "MISSING") {
    return {
      tone: "warning",
      label: translate("episode.missing"),
      muted: true,
    };
  }
  return { ...pill, muted: availability.state === "AVAILABLE" };
}

/**
 * Where a calendar entry with no file stands against today: red once it has
 * aired, blue before, yellow on the day itself. Air dates usually carry no
 * time, so on the day an episode reads "Airing today" rather than either.
 */
export type CalendarAirState = "missing" | "not-aired" | "airing-today";

export type CalendarAvailabilityPill = EpisodeAvailabilityPill & {
  /** Set only for an entry with no file. */
  airState: CalendarAirState | null;
};

/** The viewer's own calendar day as YYYY-MM-DD, whatever their locale. */
export function localDateKey(date: Date): string {
  const month = String(date.getMonth() + 1).padStart(2, "0");
  const day = String(date.getDate()).padStart(2, "0");
  return `${date.getFullYear()}-${month}-${day}`;
}

/** Milliseconds from `now` to the next local midnight, when "today" changes. */
export function msUntilNextLocalDay(now: Date): number {
  const next = new Date(now.getFullYear(), now.getMonth(), now.getDate() + 1);
  return next.getTime() - now.getTime();
}

/** The viewer's day of an air date; one with a time is read in their zone. */
function localAirDay(airDate: string | null): string | null {
  if (!airDate) return null;
  if (!airDate.includes("T")) return airDate.slice(0, 10);
  const date = new Date(airDate);
  return Number.isNaN(date.getTime())
    ? airDate.slice(0, 10)
    : localDateKey(date);
}

/**
 * A movie sits on the day it becomes wanted and still reads as not released
 * through that day; an episode with no air date has not aired.
 */
export function calendarAirState(
  airDate: string | null,
  today: string,
  isMovie: boolean,
): CalendarAirState {
  const day = localAirDay(airDate);
  if (!day) return "not-aired";
  if (day === today) return isMovie ? "not-aired" : "airing-today";
  return day < today ? "missing" : "not-aired";
}

/**
 * The badge of a calendar entry. An entry with a file keeps the badge of
 * {@link episodeAvailabilityPill}; a monitored one without a file says
 * whether it has aired.
 */
export function calendarAvailabilityPill(
  availability: EpisodeMediaAvailability,
  translate: (key: string) => string,
  {
    airDate,
    today,
    isMovie,
  }: { airDate: string | null; today: string; isMovie: boolean },
): CalendarAvailabilityPill | null {
  if (availability.state !== "MISSING") {
    const pill = episodeAvailabilityPill(availability, translate);
    return pill ? { ...pill, airState: null } : null;
  }
  const airState = calendarAirState(airDate, today, isMovie);
  switch (airState) {
    case "missing":
      return {
        tone: "negative",
        label: translate("episode.missing"),
        airState,
      };
    case "airing-today":
      return {
        tone: "warning",
        label: translate("episode.airingToday"),
        airState,
      };
    case "not-aired":
      return {
        tone: "warning",
        label: translate(isMovie ? "calendar.notReleased" : "episode.notAired"),
        airState,
      };
  }
}
