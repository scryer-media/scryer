import * as React from "react";
import { ArrowRight, Info, Play, Search } from "lucide-react";
import { useNavigate, useNavigationType } from "react-router";
import { useClient, useQuery } from "urql";

import { Choice, TvButton, useLanding } from "@/components/setup/tv/tv-kit";
import { formatRuntimeFromMinutes } from "@/components/views/series-overview/helpers";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import { facetById, type FacetDefinition } from "@/lib/facets/registry";
import { useCatalogFacets } from "@/lib/facets/use-facets";
import { resolveFacetId } from "@/lib/facets/visibility";
import {
  tvCalendarQuery,
  tvDownloadsQuery,
  tvTitleQuery,
  tvTitlesQuery,
} from "@/lib/graphql/queries";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import { formatUiDate } from "@/lib/utils/date-format";
import {
  newestTitle,
  TV_ACTIVITY_PATH,
  TV_ROW_SIZE,
  tvBadges,
  tvLibraryPath,
  tvLibrarySortInput,
  tvTitlePath,
} from "@/lib/utils/tv-app";
import {
  TV_CALENDAR_PATH,
  tvCalendarDayName,
  tvCalendarRange,
  tvEpisodeCode,
  type TvCalendarRange,
} from "@/lib/utils/tv-calendar";
import { tvComingUp, type TvComingUp } from "@/lib/utils/tv-home";
import { watchAddress } from "@/lib/utils/tv-setup";

import "./tv-browse.css";
import {
  tvEntryArt,
  tvEntryFacet,
  useOpenEntry,
  type TvCalendarData,
  type TvCalendarItem,
} from "./tv-episode";
import {
  Backdrop,
  Meta,
  Poster,
  PosterGhosts,
  ScreenState,
  TvStill,
  type TvPosterTitle,
  type TvTitlesPage,
} from "./tv-parts";
import { TvCardRow, TvRows } from "./tv-rows";
import type { TvTitle, TvTitleData } from "./tv-title";

type HomeRow = { facet: FacetDefinition; titles: TvPosterTitle[] };

type HomeRows =
  | { state: "loading" }
  | { state: "failed"; message: string }
  | { state: "ready"; rows: HomeRow[] };

type TvDownload = {
  id: string;
  titleId: string | null;
  titleName: string;
  facet: string | null;
  progressPercent: number;
};

type TvDownloadsData = {
  downloadQueuePage?: { items: TvDownload[]; totalCount: number } | null;
};

/** How often the downloads row is read again while the screen is in view. */
const DOWNLOADS_MS = 10_000;
const DOWNLOADS_SHOWN = 8;
const DOWNLOADS_VARIABLES = {
  limit: DOWNLOADS_SHOWN,
  filters: ["DOWNLOADING", "QUEUED", "POST_PROCESSING"],
};

function useHomeRows(facets: FacetDefinition[]): [HomeRows, () => void] {
  const client = useClient();
  const t = useTranslate();
  const [rows, setRows] = React.useState<HomeRows>({ state: "loading" });
  const [attempt, setAttempt] = React.useState(0);
  const key = facets.map((facet) => facet.id).join(",");
  React.useEffect(() => {
    let live = true;
    const wanted = key ? key.split(",") : [];
    Promise.all(
      wanted.map((facet) =>
        client
          .query<TvTitlesPage>(
            tvTitlesQuery,
            {
              facet,
              sort: tvLibrarySortInput("added"),
              limit: TV_ROW_SIZE,
              offset: 0,
            },
            { requestPolicy: "cache-and-network" },
          )
          .toPromise(),
      ),
    ).then((results) => {
      if (!live) return;
      const failed = results.find((result) => result.error);
      if (failed) {
        setRows({
          state: "failed",
          message: userFacingGraphQlErrorMessage(
            failed.error,
            t("tvApp.loadFailed"),
            t,
          ),
        });
        return;
      }
      const ready: HomeRow[] = [];
      results.forEach((result, index) => {
        const facet = facetById(wanted[index]);
        const titles = result.data?.titles?.items ?? [];
        if (facet && titles.length > 0) ready.push({ facet, titles });
      });
      setRows({ state: "ready", rows: ready });
    });
    return () => {
      live = false;
    };
  }, [attempt, client, key, t]);
  const retry = React.useCallback(() => {
    setRows({ state: "loading" });
    setAttempt((value) => value + 1);
  }, []);
  return [rows, retry];
}

/** The downloads in hand; a viewer who may not see them has none. */
function useDownloads() {
  const [result, reload] = useQuery<TvDownloadsData>({
    query: tvDownloadsQuery,
    variables: DOWNLOADS_VARIABLES,
    requestPolicy: "cache-and-network",
  });
  // Quiet while the screen is not in view; once more when it comes back.
  React.useEffect(() => {
    const again = () => {
      if (document.visibilityState === "visible") {
        reload({ requestPolicy: "network-only" });
      }
    };
    const timer = window.setInterval(again, DOWNLOADS_MS);
    document.addEventListener("visibilitychange", again);
    return () => {
      window.clearInterval(timer);
      document.removeEventListener("visibilitychange", again);
    };
  }, [reload]);
  return result.data?.downloadQueuePage ?? null;
}

/** What comes out next; null until the calendar has answered. */
function useComingUp(
  range: TvCalendarRange,
  hidden: ReadonlySet<string>,
): TvComingUp<TvCalendarItem>[] | null {
  const variables = React.useMemo(
    () => ({ startDate: range.startDate, endDate: range.endDate }),
    [range],
  );
  const [result] = useQuery<TvCalendarData>({
    query: tvCalendarQuery,
    variables,
    requestPolicy: "cache-and-network",
  });
  const entries = result.data?.calendarEpisodes;
  const cards = React.useMemo(
    () =>
      tvComingUp(entries ?? [], range, (value) => {
        const facet = resolveFacetId(value);
        return facet !== null && !hidden.has(facet);
      }),
    [entries, range, hidden],
  );
  // A calendar that cannot be read is a home screen without this row.
  return result.data || result.error ? cards : null;
}

/**
 * The card the remote was on when Home was left, so BACK returns to it. It
 * is used only on the way back; opening Home starts at its top.
 */
let keptCard: string | null = null;

type CardPlace = { first: boolean; onFocus: () => void };

/** The last card of a row: everything the row is a part of. */
function SeeAll({ shape, onClick }: { shape: string; onClick: () => void }) {
  const t = useTranslate();
  return (
    <Choice
      className={`tva-poster tva-more tva-focus${shape}`}
      data-tvf-aside=""
      onClick={onClick}
    >
      <ArrowRight size={40} strokeWidth={1.8} aria-hidden="true" />
      {t("tvApp.seeAll")}
    </Choice>
  );
}

function ComingUp({
  cards,
  range,
  place,
}: {
  cards: TvComingUp<TvCalendarItem>[];
  range: TvCalendarRange;
  place: (id: string) => CardPlace;
}) {
  const t = useTranslate();
  const navigate = useNavigate();
  const open = useOpenEntry();
  const dateTimeFormat = useUiDateTimeFormat();
  const dayText = (day: string) => {
    const name = tvCalendarDayName(day, range);
    if (name === "today") return t("calendar.today");
    if (name === "tomorrow") return t("tvApp.tomorrow");
    return formatUiDate(day, dateTimeFormat);
  };
  return (
    <TvCardRow>
      <div className="tva-row-head">
        <h2>{t("tvApp.comingUp")}</h2>
      </div>
      <div className="tva-strip" data-tvf-scroll="">
        {cards.map(({ day, entry }) => {
          const { facet, film } = tvEntryFacet(entry);
          return (
            <Choice
              key={entry.id}
              {...place(`soon:${entry.id}`)}
              className="tva-soon tva-focus"
              onClick={() => open(entry)}
            >
              <TvStill
                className="tva-soon-art"
                sources={tvEntryArt(entry, film)}
                icon={facet?.icon}
              />
              <span className="tva-soon-text">
                <span className="tva-soon-name">{entry.titleName}</span>
                <span className="tva-soon-when">
                  {[dayText(day), film ? null : tvEpisodeCode(entry)]
                    .filter(Boolean)
                    .join(" · ")}
                </span>
              </span>
            </Choice>
          );
        })}
        <SeeAll shape=" is-wide" onClick={() => navigate(TV_CALENDAR_PATH)} />
      </div>
    </TvCardRow>
  );
}

function Downloads({
  page,
  place,
}: {
  page: { items: TvDownload[]; totalCount: number };
  place: (id: string) => CardPlace;
}) {
  const t = useTranslate();
  const navigate = useNavigate();
  return (
    <TvCardRow>
      <div className="tva-row-head">
        <h2>{t("tvApp.downloading")}</h2>
        {page.totalCount > page.items.length ? (
          <span>{page.totalCount}</span>
        ) : null}
      </div>
      <div className="tva-strip" data-tvf-scroll="">
        {page.items.map((item) => {
          const facet = item.facet ? facetById(item.facet) : undefined;
          return (
            <Choice
              key={item.id}
              {...place(`run:${item.id}`)}
              className="tva-card tva-focus"
              onClick={() =>
                // Activity says more about a download without a title.
                navigate(
                  facet && item.titleId
                    ? tvTitlePath(facet.viewId, item.titleId)
                    : TV_ACTIVITY_PATH,
                )
              }
            >
              <span className="tva-card-name">{item.titleName}</span>
              <span className="tva-bar">
                <i>
                  <b style={{ width: `${item.progressPercent}%` }} />
                </i>
                {item.progressPercent}%
              </span>
            </Choice>
          );
        })}
        <SeeAll shape=" is-low" onClick={() => navigate(TV_ACTIVITY_PATH)} />
      </div>
    </TvCardRow>
  );
}

function Hero({
  title,
  view,
  detail,
  first,
}: {
  title: TvPosterTitle;
  view: string;
  detail: TvTitle | null;
  /** Whether the remote starts here. */
  first: boolean;
}) {
  const t = useTranslate();
  const navigate = useNavigate();
  // One press plays; a second server is a choice for the title's own screen.
  const watch = detail?.playbackLinks[0];
  const leave = () => {
    keptCard = null;
  };
  return (
    <div className="tva-hero">
      <div className="tva-tags">
        <span className="tva-tag is-ok">{t("tvApp.newest")}</span>
      </div>
      <h1 className={`tva-name${title.name.length > 28 ? " is-long" : ""}`}>
        {title.name}
      </h1>
      <Meta
        facts={[
          title.year ? String(title.year) : null,
          formatRuntimeFromMinutes(title.runtimeMinutes),
        ]}
        rating={detail?.ratings.rating}
        badges={tvBadges(
          title.mediaResolution,
          title.mediaHdr,
          detail?.mediaAudioCodec,
        )}
      />
      {detail?.overview ? (
        <p className="tva-overview">{detail.overview}</p>
      ) : null}
      <div className="tva-actions">
        {watch ? (
          <TvButton
            className="tva-focus"
            icon={Play}
            first={first}
            onFocus={leave}
            onClick={() =>
              window.location.assign(watchAddress(watch, navigator.userAgent))
            }
          >
            {t("tvApp.watchIn", { server: watch.displayName })}
          </TvButton>
        ) : null}
        <TvButton
          className="tva-focus"
          icon={Info}
          first={first && !watch}
          onFocus={leave}
          onClick={() => navigate(tvTitlePath(view, title.id))}
        >
          {t("episode.details")}
        </TvButton>
      </div>
    </div>
  );
}

export function TvHome({
  onSearch,
}: {
  /** Opens Search, for someone who may add titles. */
  onSearch?: () => void;
}) {
  const t = useTranslate();
  const navigate = useNavigate();
  const facets = useCatalogFacets();
  const [rows, retry] = useHomeRows(facets.facets);
  const hero =
    rows.state === "ready"
      ? newestTitle(rows.rows.map((row) => row.titles))
      : null;
  // The large title's story and where it plays are read for it alone. The
  // screen opens once that is in, so the remote lands on its first button.
  const [heroResult] = useQuery<TvTitleData>({
    query: tvTitleQuery,
    variables: { id: hero?.id, withFiles: false, withSeasons: false },
    pause: !hero,
  });
  const heroSettled =
    !hero || heroResult.data != null || heroResult.error != null;
  const [range] = React.useState(() => tvCalendarRange(new Date()));
  const soon = useComingUp(range, facets.hidden);
  const downloads = useDownloads();
  const opened = rows.state !== "loading" && heroSettled && soon != null;

  const returning = useNavigationType() === "POP";
  const [wanted] = React.useState(() => (returning ? keptCard : null));
  const cards = [
    ...(soon ?? []).map(({ entry }) => `soon:${entry.id}`),
    ...(rows.state === "ready"
      ? rows.rows.flatMap((row) => row.titles.map((title) => title.id))
      : []),
    ...(downloads?.items ?? []).map((item) => `run:${item.id}`),
  ];
  const landing = wanted !== null && cards.includes(wanted) ? wanted : null;
  const place = (id: string): CardPlace => ({
    first: id === landing,
    onFocus: () => {
      keptCard = id;
    },
  });
  useLanding(`${rows.state}:${opened}`);

  if (rows.state === "loading" || !opened) {
    return (
      <div className="tva-scroll">
        <div className="tva-hero" />
        <div className="tva-strip">
          <PosterGhosts count={8} />
        </div>
      </div>
    );
  }
  if (rows.state === "failed") {
    return (
      <ScreenState
        centred
        title={t("tvApp.loadFailed")}
        note={rows.message}
        onRetry={retry}
      />
    );
  }
  if (rows.rows.length === 0) {
    return (
      <ScreenState
        centred
        title={t("tvApp.emptyHome")}
        note={t(onSearch ? "tvApp.emptyHomeSearchNote" : "tvApp.emptyHomeNote")}
      >
        {onSearch ? (
          <div className="tva-state-actions">
            <TvButton kind="primary" icon={Search} first onClick={onSearch}>
              {t("label.search")}
            </TvButton>
          </div>
        ) : null}
      </ScreenState>
    );
  }

  const heroRow = rows.rows.find((row) => hero && row.titles.includes(hero));
  return (
    <TvRows className="tva-scroll tva-home">
      <Backdrop url={hero?.backgroundUrl} />
      {hero && heroRow ? (
        <Hero
          title={hero}
          view={heroRow.facet.viewId}
          detail={heroResult.data?.title ?? null}
          first={landing === null}
        />
      ) : null}
      {soon.length > 0 ? (
        <ComingUp cards={soon} range={range} place={place} />
      ) : null}
      {rows.rows.map((row) => (
        <TvCardRow key={row.facet.id}>
          <div className="tva-row-head">
            <h2>{t(row.facet.navLabelKey)}</h2>
            <span>{t("tvApp.recentlyAdded")}</span>
          </div>
          <div className="tva-strip" data-tvf-scroll="">
            {row.titles.map((title) => (
              <Poster
                key={title.id}
                title={title}
                icon={row.facet.icon}
                {...place(title.id)}
                onOpen={(opened) =>
                  navigate(tvTitlePath(row.facet.viewId, opened.id))
                }
              />
            ))}
            <SeeAll
              shape=""
              onClick={() => navigate(tvLibraryPath(row.facet.viewId))}
            />
          </div>
        </TvCardRow>
      ))}
      {downloads && downloads.items.length > 0 ? (
        <Downloads page={downloads} place={place} />
      ) : null}
    </TvRows>
  );
}
