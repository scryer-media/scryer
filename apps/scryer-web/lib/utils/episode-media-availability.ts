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
  /** Label of the additional file with the highest resolution. */
  additionalQualityLabel?: string | null;
};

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
 * The badge of an episode row, in the colours of the library's episode bar:
 * red is missing, blue is still to air.
 *
 * Without a file the row says whether the episode has aired; one with no air
 * date has not. Air dates carry no time, so on the day itself it says "Airing
 * today" instead of claiming either. A primary file with additional files reads "+N" for the
 * additional ones. With no primary file the badge is lime and names the additional file with the
 * highest resolution, and "+N" counts the others; one file alone has no "+N".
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
  const pill = episodeAvailabilityPill(availability, translate);
  if (!pill || availability.state === "MISSING") {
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
  const muted = availability.state === "AVAILABLE";
  const additional = availability.additionalFileCount ?? 0;
  if (additional === 0) return { ...pill, muted };
  if (availability.hasPrimaryFile)
    return { ...pill, label: `${pill.label} +${additional}`, muted };
  // No primary file: the additional files are all there is, so "+N" counts the
  // ones besides the file the badge names, whatever that file's state, and a
  // single file has no "+N".
  const others = additional - 1;
  const count = others > 0 ? ` +${others}` : "";
  if (!muted) return { ...pill, label: pill.label + count, muted };
  return {
    tone: "additional",
    label: (availability.additionalQualityLabel || pill.label) + count,
    muted,
  };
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

export type EpisodeBadgeShape = { label: string; icon: boolean };

/**
 * The different badges among a title's episodes, which every row sizes itself
 * to. A badge that needs attention also carries an icon.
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
    const { label, muted } = episodeRowAvailabilityPill(
      episode.mediaAvailability,
      translate,
      { airDate: episode.airDate, today },
    );
    shapes.set(`${muted} ${label}`, { label, icon: !muted });
  }
  return [...shapes.values()];
}
