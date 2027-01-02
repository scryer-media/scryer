import {
  useEffect,
  useLayoutEffect,
  useMemo,
  useCallback,
  useRef,
  useState,
  type CSSProperties,
  type MouseEvent as ReactMouseEvent,
  type ReactNode,
} from "react";
import { createPortal } from "react-dom";
import { useTranslate } from "@/lib/context/translate-context";
import FullCalendar from "@fullcalendar/react";
import ruCalendarLocale from "@fullcalendar/react/locales/ru";
import dayGridPlugin from "@fullcalendar/react/daygrid";
import classicThemePlugin from "@fullcalendar/react/themes/classic";
import "@fullcalendar/react/skeleton.css";
import "@fullcalendar/react/themes/classic/theme.css";
import "@fullcalendar/react/themes/classic/palette.css";
import type {
  CalendarApi,
  DatesSetInfo,
  DayCellInfo,
  DayHeaderInfo,
  EventClickInfo,
  EventDisplayInfo,
  EventHoveringInfo,
  MoreLinkAction,
  MoreLinkInfo,
  MountInfo,
} from "@fullcalendar/react";
import { CalendarDayPanel } from "@/components/views/calendar-day-panel";
import { LibraryMultiSelect } from "@/components/common/library-multi-select";
import {
  WatchInMediaServerMenu,
  type MediaServerPlaybackLink,
} from "@/components/common/watch-in-media-server-menu";
import { CalendarClock, Eye, EyeOff } from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { Card, CardContent } from "@/components/ui/card";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { useIsMobile } from "@/lib/hooks/use-mobile";
import { useLocalDay } from "@/lib/hooks/use-local-day";
import type { LibraryRecord } from "@/lib/types";
import { artworkFallbackStyle } from "@/lib/utils/artwork-fallback";
import {
  episodeNumberLabel,
  groupEpisodeRuns,
  hasRealEpisodeTitle,
  realText,
} from "@/lib/utils/calendar-episode-runs";
import { buildCalendarEventHref } from "@/lib/utils/calendar-event-href";
import {
  readStoredCalendarViewMode,
  writeStoredCalendarViewMode,
} from "@/lib/utils/calendar-view-mode";
import {
  calendarAvailabilityPill,
  type EpisodeMediaAvailability,
} from "@/lib/utils/episode-media-availability";
import { episodeTitleOrTba } from "@/lib/utils/episode-title";
import { useFacets } from "@/lib/facets/use-facets";

export type CalendarEpisodeItem = {
  id: string;
  titleId: string;
  libraryId: string;
  libraryName?: string | null;
  librarySlug?: string | null;
  titleName: string;
  titleSlug?: string | null;
  titleFacet: string;
  seasonNumber: string | null;
  episodeNumber: string | null;
  episodeTitle: string | null;
  overview: string | null;
  imageUrl: string | null;
  /** The parent title's background, shown when an episode has no still of its own. */
  titleBackgroundUrl?: string | null;
  airDate: string | null;
  airDateEstimated?: boolean;
  monitored: boolean;
  playbackLinks: MediaServerPlaybackLink[];
  mediaAvailability: EpisodeMediaAvailability;
  /** Every episode of a run shown as this one item, this one first. */
  run?: CalendarEpisodeItem[];
};

type CalendarMonitoringStatus = "monitored" | "unmonitored";

function CalendarMonitoringFilterControl({
  visibleStatuses,
  counts,
  onValueChange,
  className = "",
}: {
  visibleStatuses: CalendarMonitoringStatus[];
  counts: Record<CalendarMonitoringStatus, number>;
  onValueChange: (statuses: CalendarMonitoringStatus[]) => void;
  className?: string;
}) {
  const t = useTranslate();
  return (
    <ToggleGroup
      type="multiple"
      variant="outline"
      size="sm"
      value={visibleStatuses}
      onValueChange={(values) => {
        const statuses = values.filter(
          (value): value is CalendarMonitoringStatus =>
            value === "monitored" || value === "unmonitored",
        );
        if (statuses.length > 0) onValueChange(statuses);
      }}
      aria-label={t("uiAttr.Calendar_monitoring_filter")}
      className={`shrink-0 ${className}`}
    >
      <ToggleGroupItem
        value="monitored"
        variant="outline"
        size="sm"
        className="gap-1.5 max-sm:flex-1"
      >
        <Eye
          aria-hidden="true"
          className="h-3.5 w-3.5 text-[var(--scry-success-text)]"
        />
        <span>{t("search.monitored")}</span>
        <Badge
          tone="neutral"
          className="h-4 min-w-5 rounded-full px-1 py-0 text-[10px] max-sm:text-[11px]"
        >
          {counts.monitored}
        </Badge>
      </ToggleGroupItem>
      <ToggleGroupItem
        value="unmonitored"
        variant="outline"
        size="sm"
        className="gap-1.5 max-sm:flex-1"
      >
        <EyeOff
          aria-hidden="true"
          className="h-3.5 w-3.5 text-[var(--scry-danger-text)]"
        />
        <span>{t("search.unmonitored")}</span>
        <Badge
          tone="neutral"
          className="h-4 min-w-5 rounded-full px-1 py-0 text-[10px] max-sm:text-[11px]"
        >
          {counts.unmonitored}
        </Badge>
      </ToggleGroupItem>
    </ToggleGroup>
  );
}

type CalendarViewProps = {
  episodes: CalendarEpisodeItem[];
  loading: boolean;
  libraries: LibraryRecord[];
  librariesLoading: boolean;
  selectedLibraryIds: string[];
  onSelectedLibraryIdsChange: (value: string[]) => void;
  onDateRangeChange: (start: string, end: string) => void;
  onEpisodeClick?: (episode: CalendarEpisodeItem) => void;
  /** The Filters button, shown with the library and facet filters. */
  filterControl?: ReactNode;
};

const FACET_COLORS: Record<string, string> = {
  anime: "var(--scry-facet-anime)",
  movie: "var(--scry-facet-movie)",
  series: "var(--scry-facet-series)",
};

const FACET_GRADIENTS: Record<string, string> = {
  anime: "var(--scry-facet-anime-grad)",
  movie: "var(--scry-facet-movie-grad)",
  series: "var(--scry-facet-series-grad)",
};

const FACET_RGB: Record<string, string> = {
  anime: "var(--scry-facet-anime-rgb)",
  movie: "var(--scry-facet-movie-rgb)",
  series: "var(--scry-facet-series-rgb)",
};

// FullCalendar rebuilds its view, refires datesSet and resets scroll whenever
// an option changes identity, so every non-primitive option it receives is
// either hoisted here or memoized in CalendarView.
const CALENDAR_PLUGINS = [dayGridPlugin, classicThemePlugin];
const CALENDAR_LOCALES = [ruCalendarLocale];

// A month grid scrolls to the row that holds the calendar's current date,
// when it opens and when Today is pressed. Months are shown from their first
// day, so the grid always opens at the top, while Today and Week still go to
// the week that holds today.
function startOfMonth(date: Date): Date {
  return new Date(date.getFullYear(), date.getMonth(), 1);
}

function calendarButtonClass(arg: { isSelected: boolean }): string {
  return `touch-target fc-scryer-button max-sm:text-xs!${arg.isSelected ? " is-selected" : ""}`;
}

function episodeTileClass(ep: CalendarEpisodeItem): string {
  return [
    "fc-scryer-event",
    `fc-scryer-facet-${ep.titleFacet}`,
    ep.monitored ? "is-monitored" : "is-unmonitored",
  ].join(" ");
}

function calendarEventClass(arg: EventDisplayInfo): string {
  return episodeTileClass(arg.event.extendedProps as CalendarEpisodeItem);
}

function episodeTileVars(ep: CalendarEpisodeItem): Record<string, string> {
  const color = FACET_COLORS[ep.titleFacet] ?? "#6b7280";
  return {
    "--scryer-event-color": color,
    "--scryer-event-accent": color,
    "--scryer-event-gradient": FACET_GRADIENTS[ep.titleFacet] ?? color,
    "--scryer-event-rgb": FACET_RGB[ep.titleFacet] ?? "107, 114, 128",
  };
}

// Handoff orders the filter pills Anime · Movie · Series.
// eslint-disable-next-line no-restricted-syntax -- display order only; every use goes through useFacets().values
const FACET_ORDER = ["anime", "movie", "series"] as const;

const FACET_LABELS: Record<string, string> = {
  anime: "calendar.type.anime",
  movie: "calendar.type.movie",
  series: "calendar.type.series",
};

function CalendarLibraryFacetFilters({
  libraries,
  librariesLoading,
  selectedLibraryIds,
  onSelectedLibraryIdsChange,
  facetFilter,
  onFacetFilterChange,
  filterControl,
}: {
  libraries: LibraryRecord[];
  librariesLoading: boolean;
  selectedLibraryIds: string[];
  onSelectedLibraryIdsChange: (value: string[]) => void;
  facetFilter: string[];
  onFacetFilterChange: (value: string[]) => void;
  filterControl?: ReactNode;
}) {
  const t = useTranslate();
  const { values: visibleFacetValues } = useFacets();
  return (
    <div className="fc-scryer-calendar-filters flex w-full flex-wrap items-center gap-2 sm:w-auto sm:flex-nowrap">
      <LibraryMultiSelect
        libraries={libraries}
        selectedLibraryIds={selectedLibraryIds}
        onSelectedLibraryIdsChange={onSelectedLibraryIdsChange}
        disabled={librariesLoading || libraries.length === 0}
        triggerClassName="h-8 w-full rounded-[10px] text-[12.5px] max-sm:w-auto max-sm:min-w-0 max-sm:flex-1 sm:w-[150px]"
      />
      {filterControl}
      <ToggleGroup
        type="multiple"
        variant="outline"
        size="sm"
        value={facetFilter}
        onValueChange={(values) => {
          if (values.length > 0) onFacetFilterChange(values);
        }}
        aria-label={t("uiAttr.Calendar_media_types")}
        className="w-full sm:w-auto"
      >
        {visibleFacetValues(FACET_ORDER).map((facet) => {
          const active = facetFilter.includes(facet);
          const color = FACET_COLORS[facet];
          return (
            <ToggleGroupItem
              key={facet}
              value={facet}
              variant="outline"
              size="sm"
              className="flex-1 gap-1.5 sm:flex-none"
            >
              <span
                data-ui="calendar-facet-dot"
                className="h-[9px] w-[9px] rounded-full"
                style={{
                  background: color,
                  opacity: active ? 1 : 0.35,
                }}
              />
              {t(FACET_LABELS[facet])}
            </ToggleGroupItem>
          );
        })}
      </ToggleGroup>
    </div>
  );
}

// Whether the item is an episode, whose missing title reads as "TBA". Movies
// and title-level items carry no episode title at all.
function showsEpisodeTitle(ep: CalendarEpisodeItem): boolean {
  return (
    ep.titleFacet !== "movie" &&
    Boolean(ep.episodeTitle?.trim() || ep.episodeNumber)
  );
}

function formatEpisodeLabel(
  ep: CalendarEpisodeItem,
  t: ReturnType<typeof useTranslate>,
): string {
  const parts: string[] = [ep.titleName];
  const number = episodeNumberLabel(ep);
  if (ep.seasonNumber && number) {
    parts.push(`S${ep.seasonNumber}E${number}`);
  } else if (number) {
    parts.push(`E${number}`);
  }
  if (!ep.run && showsEpisodeTitle(ep)) {
    parts.push(`- ${episodeTitleOrTba(ep.episodeTitle, t)}`);
  }
  return parts.join(" ");
}

function formatEpisodeBadge(
  ep: CalendarEpisodeItem,
  t: ReturnType<typeof useTranslate>,
): string | null {
  const number = episodeNumberLabel(ep);
  if (ep.seasonNumber && number) return `S${ep.seasonNumber}E${number}`;
  if (number) return `E${number}`;
  return ep.titleFacet === "movie" ? t("calendar.type.movie") : null;
}

function calendarPillOf(
  ep: CalendarEpisodeItem,
  t: ReturnType<typeof useTranslate>,
  today: string,
) {
  return calendarAvailabilityPill(ep.mediaAvailability, t, {
    airDate: ep.airDate,
    today,
    isMovie: ep.titleFacet === "movie",
  });
}

/** A run has a pill only when all of its episodes share it. */
function availabilityPillOf(
  ep: CalendarEpisodeItem,
  t: ReturnType<typeof useTranslate>,
  today: string,
) {
  const pill = calendarPillOf(ep, t, today);
  const shared = ep.run?.every(
    (other) => calendarPillOf(other, t, today)?.label === pill?.label,
  );
  return shared === false ? null : pill;
}

/** The colour class of a badge for an entry with no file. */
function airStateClass(pill: { airState: string | null } | null): string {
  return pill?.airState ? ` is-${pill.airState}` : "";
}

// The comp chip shows an air time next to the code badge. Only render it when
// the air date actually carries a time component (otherwise it's date-only).
function formatAirTime(airDate: string | null): string | null {
  if (!airDate || !airDate.includes("T")) return null;
  const time = airDate.slice(11, 16);
  return /^\d{2}:\d{2}$/.test(time) ? time : null;
}

function formatDateKey(date: Date): string {
  const year = date.getFullYear();
  const month = String(date.getMonth() + 1).padStart(2, "0");
  const day = String(date.getDate()).padStart(2, "0");
  return `${year}-${month}-${day}`;
}

function formatTooltip(
  ep: CalendarEpisodeItem,
  t: ReturnType<typeof useTranslate>,
): string {
  const lines: string[] = [ep.titleName];
  const number = episodeNumberLabel(ep);
  if (ep.seasonNumber && number) {
    lines.push(
      t("calendar.seasonEpisode", { season: ep.seasonNumber, episode: number }),
    );
  } else if (number) {
    lines.push(t("calendar.episode", { episode: number }));
  }
  if (!ep.run && showsEpisodeTitle(ep)) {
    lines.push(episodeTitleOrTba(ep.episodeTitle, t));
  }
  lines.push(
    t("calendar.library", { library: ep.libraryName ?? ep.libraryId }),
  );
  lines.push(
    t("calendar.typeLabel", {
      type: FACET_LABELS[ep.titleFacet]
        ? t(FACET_LABELS[ep.titleFacet])
        : ep.titleFacet,
    }),
  );
  if (!ep.monitored) {
    lines.push(t("calendar.notMonitored"));
  }
  return lines.join("\n");
}

const PHONE_BADGE_CLASS = "max-sm:text-[11px]!";

/** A phone's month cell is narrow, so there the title takes the icon's room. */
const PHONE_MONTH_ICON_CLASS = "max-sm:[.is-month_&]:hidden!";

function EpisodeTile({ ep }: { ep: CalendarEpisodeItem }) {
  const t = useTranslate();
  const today = useLocalDay();
  const badge = formatEpisodeBadge(ep, t);
  const availabilityPill = availabilityPillOf(ep, t, today);
  const time = formatAirTime(ep.airDate);

  return (
    <div className="fc-scryer-event-card max-sm:[.is-month_&]:pr-0.5! max-sm:[.is-month_&]:pl-1!">
      <div className="fc-scryer-event-title-row">
        <span
          role="img"
          aria-label={t(
            ep.monitored ? "search.monitored" : "search.unmonitored",
          )}
          className={`fc-scryer-event-monitoring-icon ${PHONE_MONTH_ICON_CLASS}${
            ep.monitored ? " is-monitored" : " is-unmonitored"
          }`}
        >
          {ep.monitored ? (
            <Eye aria-hidden="true" />
          ) : (
            <EyeOff aria-hidden="true" />
          )}
        </span>
        <div className="fc-scryer-event-title max-sm:text-[11px]!">
          {ep.titleName}
        </div>
      </div>
      {badge || availabilityPill || time ? (
        <div className="fc-scryer-event-meta">
          {badge ? (
            <span className={`fc-scryer-event-badge ${PHONE_BADGE_CLASS}`}>
              {badge}
            </span>
          ) : null}
          {ep.airDateEstimated ? (
            <span className={`fc-scryer-event-badge ${PHONE_BADGE_CLASS}`}>
              {t("settings.movieAvailability.estimated")}
            </span>
          ) : null}
          {availabilityPill ? (
            <span
              className={`fc-scryer-event-badge ${PHONE_BADGE_CLASS}${airStateClass(availabilityPill)}`}
            >
              {availabilityPill.label}
            </span>
          ) : null}
          {time ? (
            <span className="fc-scryer-event-time max-sm:text-[11px]!">
              {time}
            </span>
          ) : null}
        </div>
      ) : null}
    </div>
  );
}

function renderEventContent(arg: EventDisplayInfo) {
  return <EpisodeTile ep={arg.event.extendedProps as CalendarEpisodeItem} />;
}

export type CalendarHoverPreview = {
  episode: CalendarEpisodeItem;
  anchor: {
    top: number;
    right: number;
    bottom: number;
    left: number;
  };
  /** What is above this line stays uncovered. */
  ceiling?: number;
};

/** The least height the card keeps, whatever it would cover. */
const HOVER_CARD_MIN_HEIGHT = 280;

function formatAirDateLabel(
  airDate: string | null,
  t: ReturnType<typeof useTranslate>,
): string | null {
  if (!airDate) return null;
  const [year, month, day] = airDate.slice(0, 10).split("-").map(Number);
  if (!year || !month || !day) return airDate;
  const dateLabel = new Intl.DateTimeFormat(t("calendar.locale"), {
    month: "short",
    day: "numeric",
    year: "numeric",
  }).format(new Date(year, month - 1, day));
  const time = formatAirTime(airDate);
  return time ? t("calendar.dateAtTime", { date: dateLabel, time }) : dateLabel;
}

export function CalendarEventHoverCard({
  preview,
  posterFallbackUrl,
  onMouseEnter,
  onMouseLeave,
}: {
  preview: CalendarHoverPreview;
  posterFallbackUrl?: string | null;
  onMouseEnter: () => void;
  onMouseLeave: () => void;
}) {
  const t = useTranslate();
  const today = useLocalDay();
  const { episode, anchor, ceiling = 0 } = preview;
  const [failedImages, setFailedImages] = useState<string[]>([]);
  const cardRef = useRef<HTMLElement | null>(null);
  const [measuredHeight, setMeasuredHeight] = useState<number | null>(null);
  useLayoutEffect(() => {
    const card = cardRef.current;
    // Its whole height, also while it is held to less and scrolls.
    setMeasuredHeight(
      card ? card.scrollHeight + card.offsetHeight - card.clientHeight : null,
    );
  }, [episode]);
  // The episode's own still first, then its title's background, then a poster.
  const imageUrl =
    [
      episode.imageUrl,
      ...(episode.run ?? []).map((ep) => ep.imageUrl),
      episode.titleBackgroundUrl,
      posterFallbackUrl,
    ].find((url) => url && !failedImages.includes(url)) ?? null;
  const isPoster =
    imageUrl === posterFallbackUrl || episode.titleFacet === "movie";

  if (typeof document === "undefined") return null;

  const isMovie = episode.titleFacet === "movie";
  const fallbackTone = isMovie
    ? "MOVIE"
    : episode.titleFacet === "anime"
      ? "ANIME"
      : episode.titleFacet === "series"
        ? "SERIES"
        : "neutral";
  const gap = 12;
  const viewportPadding = 12;
  const width = Math.min(
    isMovie ? 360 : 380,
    window.innerWidth - viewportPadding * 2,
  );
  const height = measuredHeight ?? (isMovie ? 220 : 370);
  const fitsOnRight =
    anchor.right + gap + width <= window.innerWidth - viewportPadding;
  const unclampedLeft = fitsOnRight
    ? anchor.right + gap
    : anchor.left - gap - width;
  const left = Math.max(
    viewportPadding,
    Math.min(unclampedLeft, window.innerWidth - width - viewportPadding),
  );
  const topLimit = Math.max(
    viewportPadding,
    Math.min(
      ceiling,
      window.innerHeight - HOVER_CARD_MIN_HEIGHT - viewportPadding,
    ),
  );
  const top = Math.max(
    topLimit,
    Math.min(
      anchor.top + (anchor.bottom - anchor.top - height) / 2,
      window.innerHeight - height - viewportPadding,
    ),
  );
  const badge = formatEpisodeBadge(episode, t);
  const availabilityPill = availabilityPillOf(episode, t, today);
  // A run lists all of its episodes once any of them has details of its own.
  const runHasDetails = episode.run?.some(
    (ep) =>
      hasRealEpisodeTitle(ep) ||
      realText(ep.overview) ||
      ep.playbackLinks.length,
  );
  const airDate = formatAirDateLabel(episode.airDate, t);

  return createPortal(
    <aside
      ref={cardRef}
      role="dialog"
      aria-label={t("calendar.watchOptionsFor", { title: episode.titleName })}
      className={`fc-scryer-hover-card${isMovie ? " is-movie" : " is-episode"}`}
      style={{
        left,
        top,
        width,
        maxHeight: window.innerHeight - top - viewportPadding,
        overflowY: "auto",
      }}
      onMouseEnter={onMouseEnter}
      onMouseLeave={onMouseLeave}
    >
      <div
        className="fc-scryer-hover-card-image-wrap"
        style={artworkFallbackStyle(
          episode.id || episode.titleId,
          fallbackTone,
        )}
      >
        {imageUrl ? (
          <img
            src={imageUrl}
            alt=""
            className="fc-scryer-hover-card-image"
            style={
              isPoster
                ? { objectFit: "contain", objectPosition: "center" }
                : undefined
            }
            onError={() => setFailedImages((urls) => [...urls, imageUrl])}
          />
        ) : null}
      </div>
      <div className="fc-scryer-hover-card-copy">
        <div className="fc-scryer-hover-card-badges">
          {episode.titleFacet ? (
            <span className="fc-scryer-hover-card-meta-badge">
              {FACET_LABELS[episode.titleFacet]
                ? t(FACET_LABELS[episode.titleFacet])
                : episode.titleFacet}
            </span>
          ) : null}
          {badge ? (
            <span className="fc-scryer-hover-card-meta-badge">{badge}</span>
          ) : null}
          {availabilityPill ? (
            <span
              className={`fc-scryer-hover-card-meta-badge${airStateClass(availabilityPill)}`}
            >
              {availabilityPill.label}
            </span>
          ) : null}
          {!episode.monitored ? (
            <span className="fc-scryer-hover-card-meta-badge">
              {t("search.unmonitored")}
            </span>
          ) : null}
        </div>
        <h3 className="fc-scryer-hover-card-title">{episode.titleName}</h3>
        {episode.run ? (
          runHasDetails ? (
            <ul className="fc-scryer-hover-card-episodes">
              {episode.run.map((ep) => {
                const overview = realText(ep.overview);
                return (
                  <li key={ep.id}>
                    <span className="fc-scryer-hover-card-episode-number">
                      E{ep.episodeNumber}
                    </span>
                    <div className="fc-scryer-hover-card-episode-copy">
                      {hasRealEpisodeTitle(ep) ? (
                        <span className="fc-scryer-hover-card-episode-name">
                          {ep.episodeTitle}
                        </span>
                      ) : !overview ? (
                        <span className="fc-scryer-hover-card-episode-name is-tba">
                          {t("episode.titleTba")}
                        </span>
                      ) : null}
                      {overview ? <p>{overview}</p> : null}
                    </div>
                    <WatchInMediaServerMenu links={ep.playbackLinks} compact />
                  </li>
                );
              })}
            </ul>
          ) : (
            <p className="fc-scryer-hover-card-episode-title">
              {t("episode.titleTba")}
            </p>
          )
        ) : (
          <>
            {!isMovie && showsEpisodeTitle(episode) ? (
              <p className="fc-scryer-hover-card-episode-title">
                {episodeTitleOrTba(episode.episodeTitle, t)}
              </p>
            ) : null}
            {realText(episode.overview) ? (
              <p className="fc-scryer-hover-card-overview">
                {episode.overview}
              </p>
            ) : null}
            <WatchInMediaServerMenu
              links={episode.playbackLinks}
              showLabel
              className="mt-2"
            />
          </>
        )}
        <div className="fc-scryer-hover-card-footer">
          {airDate ? (
            <span>
              <CalendarClock aria-hidden="true" />
              {airDate}
              {episode.airDateEstimated
                ? ` (${t("settings.movieAvailability.estimated")})`
                : ""}
            </span>
          ) : null}
          <span>{episode.libraryName ?? episode.libraryId}</span>
        </div>
      </div>
    </aside>,
    document.body,
  );
}

export function CalendarView({
  episodes,
  loading,
  libraries,
  librariesLoading,
  selectedLibraryIds,
  onSelectedLibraryIdsChange,
  onDateRangeChange,
  onEpisodeClick,
  filterControl,
}: CalendarViewProps) {
  const t = useTranslate();
  const isMobile = useIsMobile();
  const [initialCalendarView] = useState(readStoredCalendarViewMode);
  const [initialCalendarDate] = useState(() =>
    initialCalendarView === "dayGridMonth"
      ? startOfMonth(new Date())
      : new Date(),
  );
  const calendarApiRef = useRef<CalendarApi | null>(null);
  const [selectedFacetFilter, setFacetFilter] = useState<string[]>([
    ...FACET_ORDER,
  ]);
  // A hidden facet's chip is gone, so its titles leave the calendar with it.
  const { values: visibleFacetValues } = useFacets();
  const facetFilter = useMemo(() => {
    const visible = visibleFacetValues(selectedFacetFilter);
    return visible.length > 0 ? visible : visibleFacetValues(FACET_ORDER);
  }, [selectedFacetFilter, visibleFacetValues]);
  const [visibleMonitoringStatuses, setVisibleMonitoringStatuses] = useState<
    CalendarMonitoringStatus[]
  >(["monitored", "unmonitored"]);
  const [hoverPreview, setHoverPreview] = useState<CalendarHoverPreview | null>(
    null,
  );
  const [calendarEl, setCalendarEl] = useState<HTMLDivElement | null>(null);
  const [openDay, setOpenDay] = useState<string | null>(null);
  const panelHoverRef = useRef<string | null>(null);
  const hoverTimerRef = useRef<number | null>(null);

  const clearHoverTimer = useCallback(() => {
    if (hoverTimerRef.current !== null) {
      window.clearTimeout(hoverTimerRef.current);
      hoverTimerRef.current = null;
    }
  }, []);

  const scheduleHoverPreviewClose = useCallback(() => {
    clearHoverTimer();
    hoverTimerRef.current = window.setTimeout(() => {
      setHoverPreview(null);
      hoverTimerRef.current = null;
    }, 180);
  }, [clearHoverTimer]);

  const handleHoverCardMouseEnter = useCallback(() => {
    clearHoverTimer();
  }, [clearHoverTimer]);

  useEffect(() => () => clearHoverTimer(), [clearHoverTimer]);

  useEffect(() => {
    if (!hoverPreview) return;
    const closePreview = (event: Event) => {
      // The card's own episode list scrolls without closing it.
      if (
        event.target instanceof Element &&
        event.target.closest(".fc-scryer-hover-card")
      ) {
        return;
      }
      setHoverPreview(null);
    };
    window.addEventListener("resize", closePreview);
    window.addEventListener("scroll", closePreview, true);
    return () => {
      window.removeEventListener("resize", closePreview);
      window.removeEventListener("scroll", closePreview, true);
    };
  }, [hoverPreview]);

  const monitoringCounts = useMemo(() => {
    const counts: Record<CalendarMonitoringStatus, number> = {
      monitored: 0,
      unmonitored: 0,
    };
    for (const episode of episodes) {
      if (!facetFilter.includes(episode.titleFacet)) continue;
      counts[episode.monitored ? "monitored" : "unmonitored"] += 1;
    }
    return counts;
  }, [episodes, facetFilter]);

  const filteredEpisodes = useMemo(
    () =>
      episodes.filter(
        (ep) =>
          facetFilter.includes(ep.titleFacet) &&
          visibleMonitoringStatuses.includes(
            ep.monitored ? "monitored" : "unmonitored",
          ),
      ),
    [episodes, facetFilter, visibleMonitoringStatuses],
  );

  const calendarItems = useMemo(
    () => groupEpisodeRuns(filteredEpisodes),
    [filteredEpisodes],
  );

  const dayEventCounts = useMemo(() => {
    const counts = new Map<string, number>();
    for (const ep of calendarItems) {
      if (!ep.airDate) continue;
      counts.set(ep.airDate, (counts.get(ep.airDate) ?? 0) + 1);
    }
    return counts;
  }, [calendarItems]);

  const events = useMemo(
    () =>
      calendarItems
        .filter((ep) => ep.airDate)
        .map((ep) => ({
          id: ep.id,
          title: formatEpisodeLabel(ep, t),
          date: ep.airDate!,
          url: buildCalendarEventHref(ep) ?? undefined,
          extendedProps: ep,
        })),
    [calendarItems, t],
  );

  const lastDateRangeRef = useRef<string | null>(null);
  const handleDatesSet = useCallback(
    (arg: DatesSetInfo) => {
      calendarApiRef.current = arg.view.calendar;
      if (arg.view.type === "dayGridMonth" || arg.view.type === "dayGridWeek") {
        writeStoredCalendarViewMode(arg.view.type);
      }
      const start = arg.startStr.slice(0, 10);
      const end = arg.endStr.slice(0, 10);
      // datesSet can refire for the range already shown; refetching it would
      // flip the loading state and rerender the grid for nothing.
      const rangeKey = `${start}/${end}`;
      if (lastDateRangeRef.current === rangeKey) return;
      lastDateRangeRef.current = rangeKey;
      setOpenDay(null);
      onDateRangeChange(start, end);
    },
    [onDateRangeChange],
  );

  const openEpisode = useCallback(
    (ep: CalendarEpisodeItem, event: MouseEvent) => {
      if (
        !onEpisodeClick ||
        event.button !== 0 ||
        event.metaKey ||
        event.ctrlKey ||
        event.shiftKey ||
        event.altKey
      ) {
        return;
      }
      event.preventDefault();
      onEpisodeClick(ep);
    },
    [onEpisodeClick],
  );

  const handleEventClick = useCallback(
    (arg: EventClickInfo) =>
      openEpisode(arg.event.extendedProps as CalendarEpisodeItem, arg.jsEvent),
    [openEpisode],
  );

  const scheduleHoverPreview = useCallback(
    (episode: CalendarEpisodeItem, el: HTMLElement) => {
      if (isMobile) return;
      clearHoverTimer();
      const rect = el.getBoundingClientRect();
      hoverTimerRef.current = window.setTimeout(() => {
        setHoverPreview({
          episode,
          anchor: {
            top: rect.top,
            right: rect.right,
            bottom: rect.bottom,
            left: rect.left,
          },
          // The filters, the view switch and the arrows are above the grid.
          ceiling: calendarEl
            ?.querySelector(".fc-scryer-daygrid-body")
            ?.getBoundingClientRect().top,
        });
        hoverTimerRef.current = null;
      }, 180);
    },
    [calendarEl, clearHoverTimer, isMobile],
  );

  const handleEventMouseEnter = useCallback(
    (arg: EventHoveringInfo) =>
      scheduleHoverPreview(
        arg.event.extendedProps as CalendarEpisodeItem,
        arg.el,
      ),
    [scheduleHoverPreview],
  );

  const handleEventMouseLeave = useCallback(() => {
    scheduleHoverPreviewClose();
  }, [scheduleHoverPreviewClose]);

  const handleEventDidMount = useCallback(
    (arg: MountInfo<EventDisplayInfo>) => {
      const ep = arg.event.extendedProps as CalendarEpisodeItem;
      arg.el.setAttribute("aria-label", formatTooltip(ep, t));
      for (const [name, value] of Object.entries(episodeTileVars(ep))) {
        arg.el.style.setProperty(name, value);
      }
    },
    [t],
  );

  const renderDayHeaderContent = useCallback(
    (arg: DayHeaderInfo) => (
      <span className="fc-scryer-header-label max-sm:text-xs">{arg.text}</span>
    ),
    [],
  );

  const renderDayCellContent = useCallback((arg: DayCellInfo) => {
    if (arg.view.type !== "dayGridMonth") {
      return (
        <div className="fc-scryer-day-chip">
          <span className="fc-scryer-day-label">{arg.dayNumberText}</span>
        </div>
      );
    }

    return (
      <div className="fc-scryer-day-chip">
        <span className="fc-scryer-day-pill max-sm:text-xs!">
          {arg.dayNumberText}
        </span>
      </div>
    );
  }, []);

  // The library's own popover is attached to the page and drifts out of the
  // calendar, so the day opens in our panel. The library opens its popover for
  // any falsy answer and changes view for a string; `true` does neither.
  const handleMoreLinkClick = useMemo(
    () =>
      ((arg: { date: Date }) => {
        setOpenDay(formatDateKey(arg.date));
        return true;
      }) as unknown as MoreLinkAction,
    [],
  );
  const closeDay = useCallback(() => {
    clearHoverTimer();
    panelHoverRef.current = null;
    setHoverPreview(null);
    setOpenDay(null);
  }, [clearHoverTimer]);

  const openDayEpisodes = useMemo(
    () =>
      openDay
        ? calendarItems
            .filter((ep) => ep.airDate?.slice(0, 10) === openDay)
            .map((ep) => ({ ep, label: formatEpisodeLabel(ep, t) }))
            .sort((a, b) =>
              a.label.localeCompare(b.label, undefined, { numeric: true }),
            )
            .map(({ ep }) => ep)
        : [],
    [calendarItems, openDay, t],
  );

  const renderMoreLinkContent = useCallback(
    (arg: MoreLinkInfo) => (
      <span className="fc-scryer-more-link-text max-sm:text-[11px]">
        {isMobile ? `+${arg.num}` : `+${arg.num} ${t("uiText.more")}`}
      </span>
    ),
    [isMobile, t],
  );

  const handleFacetChange = useCallback((values: string[]) => {
    if (values.length > 0) setFacetFilter(values);
  }, []);

  const dayCellClass = useCallback(
    (arg: DayCellInfo) => {
      const classes = ["fc-scryer-day-cell"];
      if (arg.isToday) classes.push("is-today");
      if (arg.isOther) classes.push("is-other");
      if ((dayEventCounts.get(formatDateKey(arg.date)) ?? 0) > 0) {
        classes.push("has-events");
      }
      if (arg.view.type === "dayGridMonth") {
        classes.push("is-month");
        if (!isMobile) classes.push("is-condensed");
      }
      return classes.join(" ");
    },
    [dayEventCounts, isMobile],
  );

  const calendarButtons = useMemo(
    () => ({
      today: {
        text: t("calendar.today"),
        click: (event: MouseEvent) => {
          const api = calendarApiRef.current;
          if (!api) return;
          event.preventDefault();
          const now = new Date();
          api.gotoDate(
            api.view.type === "dayGridMonth" ? startOfMonth(now) : now,
          );
        },
      },
      dayGridMonth: {
        text: t("calendar.month"),
        click: (event: MouseEvent) => {
          const api = calendarApiRef.current;
          if (!api) return;
          event.preventDefault();
          api.changeView("dayGridMonth", startOfMonth(api.getDate()));
        },
      },
      dayGridWeek: {
        text: t("calendar.week"),
        click: (event: MouseEvent) => {
          const api = calendarApiRef.current;
          if (!api) return;
          event.preventDefault();
          const now = new Date();
          const showsToday =
            api.view.currentStart <= now && now < api.view.currentEnd;
          api.changeView("dayGridWeek", showsToday ? now : undefined);
        },
      },
    }),
    [t],
  );

  const toolbarElements = useMemo(
    () => ({
      calendarLibraryFacetFilters: () => (
        <CalendarLibraryFacetFilters
          libraries={libraries}
          librariesLoading={librariesLoading}
          selectedLibraryIds={selectedLibraryIds}
          onSelectedLibraryIdsChange={onSelectedLibraryIdsChange}
          facetFilter={facetFilter}
          onFacetFilterChange={handleFacetChange}
          filterControl={filterControl}
        />
      ),
      calendarMonitoringFilter: () => (
        <CalendarMonitoringFilterControl
          visibleStatuses={visibleMonitoringStatuses}
          counts={monitoringCounts}
          onValueChange={setVisibleMonitoringStatuses}
        />
      ),
    }),
    [
      libraries,
      librariesLoading,
      selectedLibraryIds,
      onSelectedLibraryIdsChange,
      facetFilter,
      handleFacetChange,
      filterControl,
      visibleMonitoringStatuses,
      monitoringCounts,
    ],
  );

  const headerToolbar = useMemo(
    () =>
      isMobile
        ? { left: "prev,next", center: "title", right: "today" }
        : {
            left: "calendarLibraryFacetFilters calendarMonitoringFilter",
            center: "title",
            right: "today dayGridMonth,dayGridWeek prev,next",
          },
    [isMobile],
  );

  const calendarViews = useMemo(
    () => ({
      dayGrid: {
        className: "fc-scryer-daygrid",
        tableBodyClass: "fc-scryer-daygrid-body",
      },
      dayGridMonth: {
        fixedWeekCount: !isMobile,
        showNonCurrentDates: true,
        dayMaxEvents: isMobile ? 1 : 6,
      },
      dayGridWeek: {
        dayMaxEvents: false,
      },
    }),
    [isMobile],
  );

  return (
    <>
      <Card className="flex min-h-0 flex-1 flex-col rounded-none border-0 bg-transparent p-0 shadow-none">
        <CardContent className="flex min-h-0 flex-1 flex-col p-0">
          {isMobile ? (
            <div className="mb-3 flex w-full flex-col gap-2">
              <CalendarLibraryFacetFilters
                libraries={libraries}
                librariesLoading={librariesLoading}
                selectedLibraryIds={selectedLibraryIds}
                onSelectedLibraryIdsChange={onSelectedLibraryIdsChange}
                facetFilter={facetFilter}
                onFacetFilterChange={handleFacetChange}
                filterControl={filterControl}
              />
              <CalendarMonitoringFilterControl
                visibleStatuses={visibleMonitoringStatuses}
                counts={monitoringCounts}
                onValueChange={setVisibleMonitoringStatuses}
                className="w-full"
              />
            </div>
          ) : null}
          <div
            ref={setCalendarEl}
            className="fc-scryer relative min-h-0 flex-1"
          >
            <FullCalendar
              key={isMobile ? "calendar-mobile" : "calendar-desktop"}
              plugins={CALENDAR_PLUGINS}
              locales={CALENDAR_LOCALES}
              locale={t("calendar.locale")}
              initialView={initialCalendarView}
              initialDate={initialCalendarDate}
              headerToolbarClass="fc-scryer-header-toolbar max-sm:mb-0!"
              toolbarSectionClass="fc-scryer-toolbar-section"
              toolbarTitleClass="fc-scryer-toolbar-title"
              buttonClass={calendarButtonClass}
              events={events}
              eventClick={handleEventClick}
              eventMouseEnter={handleEventMouseEnter}
              eventMouseLeave={handleEventMouseLeave}
              eventDidMount={handleEventDidMount}
              datesSet={handleDatesSet}
              eventContent={renderEventContent}
              eventClass={calendarEventClass}
              dayHeaderClass="fc-scryer-day-header"
              dayHeaderInnerClass="fc-scryer-day-header-inner"
              dayHeaderContent={renderDayHeaderContent}
              dayCellTopContent={renderDayCellContent}
              dayCellTopClass="fc-scryer-day-cell-top"
              dayCellTopInnerClass="fc-scryer-day-cell-top-inner"
              dayCellInnerClass="fc-scryer-day-cell-inner max-sm:mx-0! max-sm:px-0.5!"
              dayCellBottomClass="fc-scryer-day-cell-bottom"
              dayCellClass={dayCellClass}
              moreLinkClick={handleMoreLinkClick}
              moreLinkClass="fc-scryer-more-link max-sm:px-1.5!"
              moreLinkContent={renderMoreLinkContent}
              buttonGroupClass="fc-scryer-button-group"
              buttons={calendarButtons}
              toolbarElements={toolbarElements}
              headerToolbar={headerToolbar}
              views={calendarViews}
              height={isMobile ? "auto" : "100%"}
              contentHeight={isMobile ? "auto" : "100%"}
              expandRows={!isMobile}
              eventDisplay="block"
              displayEventTime={false}
            />
            {calendarEl && openDay && openDayEpisodes.length > 0 ? (
              <CalendarDayPanel
                key={openDay}
                calendar={calendarEl}
                dateKey={openDay}
                onClose={closeDay}
              >
                {openDayEpisodes.map((ep) => (
                  <a
                    key={ep.id}
                    href={buildCalendarEventHref(ep) ?? undefined}
                    aria-label={formatTooltip(ep, t)}
                    className={episodeTileClass(ep)}
                    style={episodeTileVars(ep) as CSSProperties}
                    onClick={(event: ReactMouseEvent) =>
                      openEpisode(ep, event.nativeEvent)
                    }
                    onMouseMove={(event) => {
                      // The panel opens under the pointer, so only a pointer
                      // that moves onto a tile asks for its preview.
                      if (
                        panelHoverRef.current === ep.id ||
                        (event.movementX === 0 && event.movementY === 0)
                      ) {
                        return;
                      }
                      panelHoverRef.current = ep.id;
                      scheduleHoverPreview(ep, event.currentTarget);
                    }}
                    onMouseLeave={() => {
                      panelHoverRef.current = null;
                      scheduleHoverPreviewClose();
                    }}
                  >
                    <EpisodeTile ep={ep} />
                  </a>
                ))}
              </CalendarDayPanel>
            ) : null}
          </div>
          {loading ? (
            <p
              aria-live="polite"
              className="mt-2 text-[12.5px] text-[var(--scry-muted3)]"
            >
              {t("label.loading")}
            </p>
          ) : null}
        </CardContent>
      </Card>
      {!isMobile && hoverPreview ? (
        <CalendarEventHoverCard
          preview={hoverPreview}
          onMouseEnter={handleHoverCardMouseEnter}
          onMouseLeave={scheduleHoverPreviewClose}
        />
      ) : null}
    </>
  );
}
