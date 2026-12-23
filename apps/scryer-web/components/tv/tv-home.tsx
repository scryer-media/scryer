import * as React from "react";
import { Info, Play, Search } from "lucide-react";
import { useNavigate } from "react-router";
import { useClient, useQuery } from "urql";

import { Choice, TvButton, useLanding } from "@/components/setup/tv/tv-kit";
import { formatRuntimeFromMinutes } from "@/components/views/series-overview/helpers";
import { useTranslate } from "@/lib/context/translate-context";
import { facetById, type FacetDefinition } from "@/lib/facets/registry";
import { useCatalogFacets } from "@/lib/facets/use-facets";
import {
  tvDownloadsQuery,
  tvTitleQuery,
  tvTitlesQuery,
} from "@/lib/graphql/queries";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import {
  newestTitle,
  TV_ROW_SIZE,
  tvBadges,
  tvLibraryPath,
  tvLibrarySortInput,
  tvTitlePath,
} from "@/lib/utils/tv-app";
import { watchAddress } from "@/lib/utils/tv-setup";

import {
  Backdrop,
  Meta,
  Poster,
  PosterGhosts,
  ScreenState,
  type TvPosterTitle,
  type TvTitlesPage,
} from "./tv-parts";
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
const DOWNLOAD_FILTERS = ["DOWNLOADING", "QUEUED", "POST_PROCESSING"];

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

function Downloads() {
  const t = useTranslate();
  const navigate = useNavigate();
  const [result, reload] = useQuery<TvDownloadsData>({
    query: tvDownloadsQuery,
    variables: { limit: DOWNLOADS_SHOWN, filters: DOWNLOAD_FILTERS },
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

  // A viewer who may not see downloads simply has no such row.
  const page = result.data?.downloadQueuePage;
  if (!page || page.items.length === 0) return null;
  return (
    <section>
      <div className="tva-row-head">
        <h2>{t("tvApp.downloading")}</h2>
        {page.totalCount > page.items.length ? (
          <span>{page.totalCount}</span>
        ) : null}
      </div>
      <div className="tva-strip" data-tvf-scroll="">
        {page.items.map((item) => {
          const facet = item.facet ? facetById(item.facet) : undefined;
          const titleId = item.titleId;
          const opens = facet != null && titleId != null;
          return (
            <Choice
              key={item.id}
              className="tva-card"
              unavailable={!opens}
              onClick={
                opens
                  ? () => navigate(tvTitlePath(facet.viewId, titleId))
                  : undefined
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
      </div>
    </section>
  );
}

function Hero({
  title,
  view,
  detail,
}: {
  title: TvPosterTitle;
  view: string;
  detail: TvTitle | null;
}) {
  const t = useTranslate();
  const navigate = useNavigate();
  const watch = detail?.playbackLinks ?? [];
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
        {watch.map((link, index) => (
          <TvButton
            key={link.connectionId}
            icon={Play}
            first={index === 0}
            onClick={() =>
              window.location.assign(watchAddress(link, navigator.userAgent))
            }
          >
            {t("tvApp.watchIn", { server: link.displayName })}
          </TvButton>
        ))}
        <TvButton
          icon={Info}
          first={watch.length === 0}
          onClick={() => navigate(tvTitlePath(view, title.id))}
        >
          {t("episode.details")}
        </TvButton>
      </div>
    </div>
  );
}

export function TvHome({
  onOpenFullApp,
  onSearch,
}: {
  onOpenFullApp: () => void;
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
  const opened = rows.state !== "loading" && heroSettled;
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
        <div className="tva-state-actions">
          {onSearch ? (
            <TvButton kind="primary" icon={Search} first onClick={onSearch}>
              {t("label.search")}
            </TvButton>
          ) : null}
          <TvButton
            kind={onSearch ? "plain" : "primary"}
            first={!onSearch}
            onClick={onOpenFullApp}
          >
            {t("tvApp.openFullApp")}
          </TvButton>
        </div>
      </ScreenState>
    );
  }

  const heroRow = rows.rows.find((row) => hero && row.titles.includes(hero));
  return (
    <>
      <Backdrop url={hero?.backgroundUrl} />
      <div className="tva-scroll" data-tvf-scroll="">
        {hero && heroRow ? (
          <Hero
            title={hero}
            view={heroRow.facet.viewId}
            detail={heroResult.data?.title ?? null}
          />
        ) : null}
        {rows.rows.map((row) => (
          <section key={row.facet.id}>
            <div className="tva-row-head">
              <h2>{t(row.facet.navLabelKey)}</h2>
              <span>{t("tvApp.recentlyAdded")}</span>
            </div>
            <div className="tva-strip" data-tvf-scroll="">
              {row.titles.map((title) => (
                <Poster
                  key={title.id}
                  title={title}
                  onOpen={(opened) =>
                    navigate(tvTitlePath(row.facet.viewId, opened.id))
                  }
                />
              ))}
              <TvButton
                className="tva-poster-more"
                onClick={() => navigate(tvLibraryPath(row.facet.viewId))}
              >
                {t("tvApp.seeAll")}
              </TvButton>
            </div>
          </section>
        ))}
        <Downloads />
      </div>
    </>
  );
}
