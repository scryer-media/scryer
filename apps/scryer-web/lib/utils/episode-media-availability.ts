export type EpisodeMediaAvailability = {
  state:
    | "AVAILABLE"
    | "PENDING_SCAN"
    | "SCAN_FAILED"
    | "REVIEW_REQUIRED"
    | "MISSING"
    | "UNMONITORED";
  primaryQualityLabel: string | null;
  hasPrimaryFile?: boolean;
  additionalFileCount?: number;
  /** Label of the usable additional file with the highest resolution. */
  additionalQualityLabel?: string | null;
  /** The most serious problem among all the files, when there is one. */
  problemState?: EpisodeMediaAvailability["state"] | null;
};

const PROBLEM_STATES: EpisodeMediaAvailability["state"][] = [
  "SCAN_FAILED",
  "REVIEW_REQUIRED",
  "PENDING_SCAN",
];

/**
 * Whether a usable primary file exists. A server that does not say (it has no
 * `hasPrimaryFile`) is read from the state of its one file.
 */
function hasUsablePrimary(availability: EpisodeMediaAvailability): boolean {
  return (
    availability.hasPrimaryFile ??
    (availability.state === "AVAILABLE" &&
      availability.additionalFileCount === undefined)
  );
}

/**
 * Whether an item says anything about its files. The calendar read does; an
 * item another screen builds (the history table) carries no file state.
 */
export function saysAboutFiles(
  availability: EpisodeMediaAvailability,
): boolean {
  return (
    availability.state !== "UNMONITORED" ||
    availability.hasPrimaryFile !== undefined
  );
}

/** The problem among the files: the server's, else the state of the one file. */
function problemOf(
  availability: EpisodeMediaAvailability,
): EpisodeMediaAvailability["state"] | null {
  if (availability.problemState !== undefined) return availability.problemState;
  return PROBLEM_STATES.includes(availability.state)
    ? availability.state
    : null;
}

export type EpisodeAvailabilityPill = {
  tone: "positive" | "warning" | "negative";
  label: string;
};

export type EpisodeRowAvailabilityPill = {
  /** `additional` (lime) is only additional files, `today` (yellow) an episode airing today. */
  tone: EpisodeAvailabilityPill["tone"] | "info" | "additional" | "today";
  label: string;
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
 * The first badge of an episode row, in the colours of the library's episode
 * bar: red is missing, blue is still to air.
 *
 * It names the files that can be used. A usable primary file is green with its
 * resolution, and "+N" counts the usable additional files. With no usable
 * primary file the badge is lime and names the usable additional file with the
 * highest resolution, and "+N" counts the other usable ones; one file alone has
 * no "+N". A file that failed its scan or is held for review is never in the
 * count: the second badge ({@link episodeProblemPill}) says so. With no usable
 * file the problem is the badge, as it is when it is the only file.
 *
 * Without any file the row says whether the episode has aired; one with no air
 * date has not. Air dates carry no time, so on the day itself it says "Airing
 * today" instead of claiming either.
 *
 * UNMONITORED is only ever reported for an episode with no file. Having a file
 * or not is the normal case for a season, so only states that need attention
 * stay at full strength.
 */
export function episodeRowAvailabilityPill(
  availability: EpisodeMediaAvailability,
  translate: (key: string) => string,
  {
    airDate,
    today,
    isMovie = false,
  }: {
    /** The episode's air date and today's, as YYYY-MM-DD. */
    airDate: string | null;
    today: string;
    /** A movie has a day it becomes wanted, not a day it airs. */
    isMovie?: boolean;
  },
): EpisodeRowAvailabilityPill {
  const additional = availability.additionalFileCount ?? 0;
  if (hasUsablePrimary(availability)) {
    const label =
      availability.primaryQualityLabel || translate("episode.fileOnDisk");
    return {
      tone: "positive",
      label: additional > 0 ? `${label} +${additional}` : label,
      muted: true,
    };
  }
  if (additional > 0) {
    // The additional files are all there is: "+N" counts the others, and a
    // single file has no "+N".
    const others = additional - 1;
    return {
      tone: "additional",
      label:
        (availability.additionalQualityLabel ||
          translate("episode.fileOnDisk")) + (others > 0 ? ` +${others}` : ""),
      muted: true,
    };
  }
  const problem = problemOf(availability);
  if (problem) {
    return { ...problemPill(problem, translate), muted: false };
  }
  // No file at all.
  const day = airDate?.slice(0, 10);
  if (day === today && !isMovie)
    return {
      tone: "today",
      label: translate("episode.airingToday"),
      muted: true,
    };
  // A movie is wanted from the day it becomes so, and still reads as not
  // released through that day, as an episode does through its air day.
  const aired = !!day && (isMovie ? day < today : day <= today);
  return aired
    ? { tone: "negative", label: translate("episode.missing"), muted: true }
    : { tone: "info", label: translate("episode.notAired"), muted: true };
}

function problemPill(
  state: EpisodeMediaAvailability["state"],
  translate: (key: string) => string,
): EpisodeAvailabilityPill {
  if (state === "SCAN_FAILED")
    return { tone: "negative", label: translate("mediaFile.scanFailed") };
  if (state === "REVIEW_REQUIRED")
    return { tone: "warning", label: translate("mediaFile.reviewRequired") };
  return { tone: "warning", label: translate("mediaFile.pendingScan") };
}

/**
 * The second badge: the most serious problem among the files, shown beside the
 * badge of the usable files so that neither hides the other. A failed scan is
 * red; a file held for review or still to scan is amber. There is none when the
 * episode has no usable file, because the first badge is then the problem.
 */
export function episodeProblemPill(
  availability: EpisodeMediaAvailability,
  translate: (key: string) => string,
): EpisodeAvailabilityPill | null {
  const usable =
    hasUsablePrimary(availability) ||
    (availability.additionalFileCount ?? 0) > 0;
  const problem = problemOf(availability);
  return usable && problem ? problemPill(problem, translate) : null;
}

/**
 * The badge of a calendar entry: the episode rows' rule, so a colour means the
 * same on the calendar. A movie sits on the day it becomes wanted and has no
 * air date to speak of, so before it the badge says "Not released".
 */
export function calendarAvailabilityPill(
  availability: EpisodeMediaAvailability,
  translate: (key: string) => string,
  {
    airDate,
    today,
    isMovie,
  }: { airDate: string | null; today: string; isMovie: boolean },
): EpisodeRowAvailabilityPill {
  const pill = episodeRowAvailabilityPill(availability, translate, {
    airDate,
    today,
    isMovie,
  });
  return isMovie && pill.tone === "info"
    ? { ...pill, label: translate("calendar.notReleased") }
    : pill;
}

/** The viewer's own calendar day as YYYY-MM-DD, whatever their locale. */
export function localDateKey(date: Date): string {
  const month = String(date.getMonth() + 1).padStart(2, "0");
  const day = String(date.getDate()).padStart(2, "0");
  return `${date.getFullYear()}-${month}-${day}`;
}

/** Milliseconds from `now` to the next local midnight, when "today" changes. */
export function msUntilNextLocalDay(now: Date): number {
  const next = new Date(
    now.getFullYear(),
    now.getMonth(),
    now.getDate() + 1,
    0,
    0,
    0,
    0,
  );
  return next.getTime() - now.getTime();
}

export type EpisodeBadgeShape = { label: string };

/**
 * The different badges among a title's episodes, which every row sizes itself
 * to.
 */
export function episodeBadgeShapes(
  episodes: {
    airDate: string | null;
    mediaAvailability: EpisodeMediaAvailability;
  }[],
  translate: (key: string) => string,
  today: string,
): EpisodeBadgeShape[] {
  const shapes = new Map<string, EpisodeBadgeShape>();
  for (const episode of episodes) {
    const { label } = episodeRowAvailabilityPill(
      episode.mediaAvailability,
      translate,
      { airDate: episode.airDate, today },
    );
    shapes.set(label, { label });
  }
  return [...shapes.values()];
}
