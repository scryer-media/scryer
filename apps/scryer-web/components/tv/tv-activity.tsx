import * as React from "react";
import { Search } from "lucide-react";
import { useNavigate } from "react-router";
import { useQuery } from "urql";

import { Choice, TvButton, useLanding } from "@/components/setup/tv/tv-kit";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import { facetById } from "@/lib/facets/registry";
import { tvActivityQuery, tvFinishedQuery } from "@/lib/graphql/queries";
import {
  formatBytes,
  formatRemainingDuration,
} from "@/lib/utils/activity-utils";
import { formatUiDate, formatUiTime } from "@/lib/utils/date-format";
import { selectPosterVariantUrl } from "@/lib/utils/poster-images";
import {
  TV_FINISHED_FILTER,
  TV_FINISHED_KEYS,
  tvFinishedEvent,
  tvFinishedTone,
  tvIsToday,
  tvSomethingEnded,
} from "@/lib/utils/tv-activity";
import {
  TV_ACTIVITY_FILTERS,
  TV_ACTIVITY_LIMIT,
  TV_DOWNLOAD_STATE_KEYS,
  tvDownloadState,
  tvDownloadTone,
  tvTitlePath,
} from "@/lib/utils/tv-app";
import { TV_SEARCH_PATH } from "@/lib/utils/tv-search";

import "./tv-browse.css";
import { ScreenState, TvStill, useTvToast } from "./tv-parts";

type TvActivityItem = {
  id: string;
  titleId: string | null;
  titleName: string;
  facet: string | null;
  displayState: string;
  progressPercent: number;
  sizeBytes: number | string | null;
  remainingSeconds: number | null;
  clientName: string;
};

type TvActivityData = {
  downloadQueuePage?: { items: TvActivityItem[]; totalCount: number } | null;
};

type TvFinishedItem = {
  id: string;
  titleId: string | null;
  titleName: string | null;
  displayTitle: string | null;
  facet: string | null;
  posterUrl: string | null;
  eventType: string;
  quality: string | null;
  occurredAt: string;
};

type TvFinishedData = { titleHistory?: { items: TvFinishedItem[] } | null };

const REFRESH_MS = 5_000;
/** An import ends a while after its download leaves the queue. */
const FINISHED_REFRESH_MS = 30_000;
const VARIABLES = {
  limit: TV_ACTIVITY_LIMIT,
  filters: TV_ACTIVITY_FILTERS,
};
const FINISHED_VARIABLES = { filter: TV_FINISHED_FILTER };

/** Quiet while the screen is not in view; once more when it comes back. */
function useReread(reread: () => void, every: number) {
  React.useEffect(() => {
    const again = () => {
      if (document.visibilityState === "visible") reread();
    };
    const timer = window.setInterval(again, every);
    document.addEventListener("visibilitychange", again);
    return () => {
      window.clearInterval(timer);
      document.removeEventListener("visibilitychange", again);
    };
  }, [reread, every]);
}

/** The row the remote was on, so coming back from a title returns to it. */
let keptRow: string | null = null;

/** The downloads in hand, and under them the ones that ended last. */
export function TvActivity() {
  const t = useTranslate();
  const navigate = useNavigate();
  const toast = useTvToast();
  const dateTimeFormat = useUiDateTimeFormat();
  const [result, reload] = useQuery<TvActivityData>({
    query: tvActivityQuery,
    variables: VARIABLES,
    requestPolicy: "cache-and-network",
  });
  const [ended, reloadEnded] = useQuery<TvFinishedData>({
    query: tvFinishedQuery,
    variables: FINISHED_VARIABLES,
    requestPolicy: "cache-and-network",
  });
  const reread = React.useCallback(
    () => reload({ requestPolicy: "network-only" }),
    [reload],
  );
  const rereadEnded = React.useCallback(
    () => reloadEnded({ requestPolicy: "network-only" }),
    [reloadEnded],
  );
  useReread(reread, REFRESH_MS);
  useReread(rereadEnded, FINISHED_REFRESH_MS);

  const page = result.data?.downloadQueuePage;
  // A download that left the list has most likely just ended.
  const before = React.useRef<string[]>([]);
  React.useEffect(() => {
    if (!page) return;
    const now = page.items.map((item) => item.id);
    if (tvSomethingEnded(before.current, now)) rereadEnded();
    before.current = now;
  }, [page, rereadEnded]);

  const running = page?.items ?? [];
  // A viewer who may not see the history simply has no such list.
  const finished = ended.data?.titleHistory?.items ?? [];
  const waiting =
    (!result.data && result.fetching) || (!ended.data && ended.fetching);
  const failed = !result.data && result.error != null && finished.length === 0;
  const rows = [
    ...running.map((item) => `run:${item.id}`),
    ...finished.map((item) => `end:${item.id}`),
  ];
  const landing =
    keptRow !== null && rows.includes(keptRow) ? keptRow : (rows[0] ?? null);
  useLanding(waiting ? "activity-loading" : `activity:${rows.length > 0}`);

  if (failed && !waiting) {
    return (
      <ScreenState
        centred
        title={t("tvApp.loadFailed")}
        onRetry={() => {
          reread();
          rereadEnded();
        }}
      />
    );
  }

  const open = (
    name: string,
    facetId: string | null,
    titleId: string | null,
  ) => {
    const facet = facetId ? facetById(facetId) : undefined;
    if (facet && titleId) navigate(tvTitlePath(facet.viewId, titleId));
    else toast({ text: t("tvApp.downloadNoTitle", { name }) });
  };
  const choice = (row: string) => ({
    first: row === landing,
    onFocus: () => {
      keptRow = row;
    },
  });

  const runningRow = (item: TvActivityItem) => {
    const state = tvDownloadState(item.displayState);
    const tone = state ? tvDownloadTone(state) : "idle";
    const left =
      state === "DOWNLOADING"
        ? formatRemainingDuration(item.remainingSeconds)
        : null;
    const size = item.sizeBytes == null ? null : formatBytes(item.sizeBytes);
    return (
      <Choice
        key={item.id}
        {...choice(`run:${item.id}`)}
        className={`tva-act tva-focus is-${tone}`}
        onClick={() => open(item.titleName, item.facet, item.titleId)}
      >
        <span className="tva-act-text">
          <span className="tva-act-name">{item.titleName}</span>
          <span className="tva-act-sub">
            {[item.clientName, size].filter(Boolean).join(" · ")}
          </span>
          <i>
            <b style={{ width: `${item.progressPercent}%` }} />
          </i>
        </span>
        <span className="tva-act-end">
          <span className="tva-act-state">
            {state ? t(TV_DOWNLOAD_STATE_KEYS[state]) : item.displayState}
          </span>
          <span className="tva-act-sub">
            {left
              ? t("tvApp.timeLeft", { time: left })
              : `${item.progressPercent}%`}
          </span>
        </span>
      </Choice>
    );
  };

  const now = new Date();
  const finishedRow = (item: TvFinishedItem) => {
    const event = tvFinishedEvent(item.eventType);
    const name = item.titleName ?? item.displayTitle ?? "";
    // The release tells episodes of one show apart.
    const detail = [
      item.displayTitle !== name ? item.displayTitle : null,
      item.quality,
    ].filter(Boolean);
    return (
      <Choice
        key={item.id}
        {...choice(`end:${item.id}`)}
        className={`tva-act tva-focus is-finished is-${event ? tvFinishedTone(event) : "idle"}`}
        onClick={() => open(name, item.facet, item.titleId)}
      >
        <TvStill
          className="tva-act-art"
          sources={[selectPosterVariantUrl(item.posterUrl, "w70")]}
          icon={item.facet ? facetById(item.facet)?.icon : undefined}
        />
        <span className="tva-act-text">
          <span className="tva-act-name">{name}</span>
          {detail.length > 0 ? (
            <span className="tva-act-sub tva-act-release">
              {detail.join(" · ")}
            </span>
          ) : null}
        </span>
        <span className="tva-act-end">
          <span className="tva-act-state">
            {t(event ? TV_FINISHED_KEYS[event] : "history.unknownEvent")}
          </span>
          <span className="tva-act-sub">
            {tvIsToday(item.occurredAt, now)
              ? formatUiTime(item.occurredAt, dateTimeFormat)
              : formatUiDate(item.occurredAt, dateTimeFormat)}
          </span>
        </span>
      </Choice>
    );
  };

  return (
    <div className="tva-lib">
      <div className="tva-lib-head">
        <h1>{t("nav.activity")}</h1>
      </div>
      {waiting ? (
        <p className="tvs-p tva-act-wait" role="status">
          {t("label.loading")}
        </p>
      ) : rows.length === 0 ? (
        <ScreenState
          title={t("tvApp.activityEmpty")}
          note={t("tvApp.activityEmptyNote")}
        >
          <TvButton
            className="tva-focus"
            icon={Search}
            first
            onClick={() => navigate(TV_SEARCH_PATH)}
          >
            {t("label.search")}
          </TvButton>
        </ScreenState>
      ) : (
        <div className="tva-act-list tva-cal-list" data-tvf-scroll="">
          {running.length > 0 ? (
            <section className="tva-cal-day">
              <h2>
                {t("tvApp.downloading")}
                {page ? <span>{page.totalCount}</span> : null}
              </h2>
              {running.map(runningRow)}
            </section>
          ) : null}
          {finished.length > 0 ? (
            <section className="tva-cal-day">
              <h2>{t("tvApp.recentlyFinished")}</h2>
              {finished.map(finishedRow)}
            </section>
          ) : null}
        </div>
      )}
    </div>
  );
}
