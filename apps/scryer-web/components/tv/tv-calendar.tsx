import * as React from "react";
import { useNavigate } from "react-router";
import { useQuery } from "urql";

import { Choice, useLanding } from "@/components/setup/tv/tv-kit";
import { useTranslate } from "@/lib/context/translate-context";
import { facetById } from "@/lib/facets/registry";
import { useCatalogFacets } from "@/lib/facets/use-facets";
import { resolveFacetId } from "@/lib/facets/visibility";
import { tvCalendarQuery } from "@/lib/graphql/queries";
import {
  episodeNumberLabel,
  type WithRun,
} from "@/lib/utils/calendar-episode-runs";
import { episodeTitleOrTba } from "@/lib/utils/episode-title";
import {
  selectMediaImageVariantUrl,
  selectPosterVariantUrl,
} from "@/lib/utils/poster-images";
import { tvTitlePath } from "@/lib/utils/tv-app";
import {
  tvCalendarDayName,
  tvCalendarDays,
  tvCalendarRange,
  tvCalendarReady,
  tvDayDate,
  type TvCalendarEntry,
} from "@/lib/utils/tv-calendar";

import { ScreenState } from "./tv-parts";

type TvCalendarItem = TvCalendarEntry & {
  imageUrl: string | null;
  titleBackgroundUrl: string | null;
  mediaAvailability: { state: string };
};

type TvCalendarData = { calendarEpisodes?: TvCalendarItem[] | null };

/** The row the remote was on, so coming back from a title returns to it. */
let keptRow: string | null = null;

function Art({ item, film }: { item: TvCalendarItem; film: boolean }) {
  const src = film
    ? selectPosterVariantUrl(item.imageUrl, "w250")
    : selectMediaImageVariantUrl(
        item.imageUrl ?? item.titleBackgroundUrl,
        "w300",
      );
  const [failed, setFailed] = React.useState(false);
  return (
    <span className="tva-cal-art" aria-hidden="true">
      {src && !failed ? (
        <img
          src={src}
          alt=""
          loading="lazy"
          decoding="async"
          onError={() => setFailed(true)}
        />
      ) : null}
    </span>
  );
}

/** What comes out over the next two weeks, a day at a time. */
export function TvCalendar({ language }: { language: string }) {
  const t = useTranslate();
  const navigate = useNavigate();
  const facets = useCatalogFacets();
  const [range, setRange] = React.useState(() => tvCalendarRange(new Date()));
  // A TV left on overnight moves to the new day when it is looked at again.
  React.useEffect(() => {
    const again = () => {
      if (document.visibilityState !== "visible") return;
      const next = tvCalendarRange(new Date());
      setRange((held) => (held.startDate === next.startDate ? held : next));
    };
    document.addEventListener("visibilitychange", again);
    return () => document.removeEventListener("visibilitychange", again);
  }, []);
  const variables = React.useMemo(
    () => ({ startDate: range.startDate, endDate: range.endDate }),
    [range],
  );
  const [result, reload] = useQuery<TvCalendarData>({
    query: tvCalendarQuery,
    variables,
    requestPolicy: "cache-and-network",
  });

  const hidden = facets.hidden;
  const days = React.useMemo(
    () =>
      tvCalendarDays(result.data?.calendarEpisodes ?? [], range, (value) => {
        const facet = resolveFacetId(value);
        return facet !== null && !hidden.has(facet);
      }),
    [result.data, range, hidden],
  );
  const dayText = React.useMemo(() => {
    const locale = language.replace("_", "-");
    return {
      weekday: new Intl.DateTimeFormat(locale, { weekday: "long" }),
      date: new Intl.DateTimeFormat(locale, { month: "long", day: "numeric" }),
    };
  }, [language]);

  const waiting = !result.data && result.fetching;
  const failed = !result.data && result.error != null;
  const firstRow = days[0]?.entries[0]?.id ?? null;
  const landing =
    keptRow !== null &&
    days.some((day) => day.entries.some((item) => item.id === keptRow))
      ? keptRow
      : firstRow;
  useLanding(waiting ? "calendar-loading" : `calendar:${landing ?? "empty"}`);

  if (failed) {
    return (
      <ScreenState
        centred
        title={t("tvApp.loadFailed")}
        onRetry={() => reload({ requestPolicy: "network-only" })}
      />
    );
  }

  const row = (item: WithRun<TvCalendarItem>) => {
    const facetId = resolveFacetId(item.titleFacet);
    const facet = facetId ? facetById(facetId) : undefined;
    const film = facet != null && !facet.hasEpisodes;
    const number = episodeNumberLabel(item);
    const code = film
      ? null
      : item.seasonNumber && number
        ? `S${item.seasonNumber}E${number}`
        : number
          ? `E${number}`
          : null;
    const detail = film
      ? facet
        ? t(facet.searchLabelKey)
        : null
      : item.run
        ? code
        : [code, episodeTitleOrTba(item.episodeTitle, t)]
            .filter(Boolean)
            .join(" · ");
    const ready = tvCalendarReady(
      (item.run ?? [item]).map((one) => one.mediaAvailability.state),
    );
    return (
      <Choice
        key={item.id}
        first={item.id === landing}
        className={`tva-act tva-cal-row${ready ? " is-done" : ""}`}
        unavailable={!facet}
        onFocus={() => {
          keptRow = item.id;
        }}
        onClick={
          facet
            ? () => navigate(tvTitlePath(facet.viewId, item.titleId))
            : undefined
        }
      >
        <Art item={item} film={film} />
        <span className="tva-act-text">
          <span className="tva-act-name">{item.titleName}</span>
          {detail ? <span className="tva-act-sub">{detail}</span> : null}
        </span>
        {ready ? (
          <span className="tva-act-end">
            <span className="tva-act-state">
              {t("lists.membershipState.inLibrary")}
            </span>
          </span>
        ) : null}
      </Choice>
    );
  };

  return (
    <div className="tva-lib">
      <div className="tva-lib-head">
        <h1>{t("nav.calendar")}</h1>
      </div>
      {waiting ? (
        <p className="tvs-p tva-act-wait" role="status">
          {t("label.loading")}
        </p>
      ) : days.length === 0 ? (
        <ScreenState
          title={t("tvApp.calendarEmpty")}
          note={t("tvApp.calendarEmptyNote")}
        />
      ) : (
        <div className="tva-act-list tva-cal-list" data-tvf-scroll="">
          {days.map((day) => {
            const name = tvCalendarDayName(day.key, range);
            const date = tvDayDate(day.key);
            const weekday = date ? dayText.weekday.format(date) : day.key;
            return (
              <section key={day.key} className="tva-cal-day">
                <h2>
                  {name === "today"
                    ? t("calendar.today")
                    : name === "tomorrow"
                      ? t("tvApp.tomorrow")
                      : weekday}
                  {date ? <span>{dayText.date.format(date)}</span> : null}
                </h2>
                {day.entries.map(row)}
              </section>
            );
          })}
        </div>
      )}
    </div>
  );
}
