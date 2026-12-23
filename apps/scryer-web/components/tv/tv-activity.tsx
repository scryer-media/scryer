import * as React from "react";
import { useNavigate } from "react-router";
import { useQuery } from "urql";

import { Choice, useLanding } from "@/components/setup/tv/tv-kit";
import { useTranslate } from "@/lib/context/translate-context";
import { facetById } from "@/lib/facets/registry";
import { tvActivityQuery } from "@/lib/graphql/queries";
import {
  formatBytes,
  formatRemainingDuration,
} from "@/lib/utils/activity-utils";
import {
  TV_ACTIVITY_FILTERS,
  TV_ACTIVITY_LIMIT,
  TV_DOWNLOAD_STATE_KEYS,
  tvDownloadState,
  tvDownloadTone,
  tvTitlePath,
} from "@/lib/utils/tv-app";

import { ScreenState } from "./tv-parts";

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

const REFRESH_MS = 5_000;
const VARIABLES = {
  limit: TV_ACTIVITY_LIMIT,
  filters: TV_ACTIVITY_FILTERS,
};

/** The row the remote was on, so coming back from a title returns to it. */
let keptRow: string | null = null;

/** The downloads in hand, newest work first, refreshed while on screen. */
export function TvActivity() {
  const t = useTranslate();
  const navigate = useNavigate();
  const [result, reload] = useQuery<TvActivityData>({
    query: tvActivityQuery,
    variables: VARIABLES,
    requestPolicy: "cache-and-network",
  });
  // Quiet while the screen is not in view; once more when it comes back.
  React.useEffect(() => {
    const again = () => {
      if (document.visibilityState === "visible") {
        reload({ requestPolicy: "network-only" });
      }
    };
    const timer = window.setInterval(again, REFRESH_MS);
    document.addEventListener("visibilitychange", again);
    return () => {
      window.clearInterval(timer);
      document.removeEventListener("visibilitychange", again);
    };
  }, [reload]);

  const page = result.data?.downloadQueuePage;
  const waiting = !result.data && result.fetching;
  const failed = !result.data && result.error != null;
  const count = page?.items.length ?? 0;
  const landing =
    keptRow !== null && page?.items.some((item) => item.id === keptRow)
      ? keptRow
      : (page?.items[0]?.id ?? null);
  useLanding(waiting ? "activity-loading" : `activity:${count > 0}`);

  if (failed) {
    return (
      <ScreenState
        centred
        title={t("tvApp.loadFailed")}
        onRetry={() => reload({ requestPolicy: "network-only" })}
      />
    );
  }
  return (
    <div className="tva-lib">
      <div className="tva-lib-head">
        <h1>{t("nav.activity")}</h1>
        {page && page.totalCount > 0 ? <span>{page.totalCount}</span> : null}
      </div>
      {waiting ? (
        <p className="tvs-p tva-act-wait" role="status">
          {t("label.loading")}
        </p>
      ) : count === 0 ? (
        <ScreenState
          title={t("tvApp.activityEmpty")}
          note={t("tvApp.activityEmptyNote")}
        />
      ) : (
        <div className="tva-act-list" data-tvf-scroll="">
          {page?.items.map((item) => {
            const state = tvDownloadState(item.displayState);
            const tone = state ? tvDownloadTone(state) : "idle";
            const facet = item.facet ? facetById(item.facet) : undefined;
            const titleId = item.titleId;
            const opens = facet != null && titleId != null;
            const left =
              state === "DOWNLOADING"
                ? formatRemainingDuration(item.remainingSeconds)
                : null;
            const size =
              item.sizeBytes == null ? null : formatBytes(item.sizeBytes);
            return (
              <Choice
                key={item.id}
                first={item.id === landing}
                className={`tva-act is-${tone}`}
                onFocus={() => {
                  keptRow = item.id;
                }}
                unavailable={!opens}
                onClick={
                  opens
                    ? () => navigate(tvTitlePath(facet.viewId, titleId))
                    : undefined
                }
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
                    {state
                      ? t(TV_DOWNLOAD_STATE_KEYS[state])
                      : item.displayState}
                  </span>
                  <span className="tva-act-sub">
                    {left
                      ? t("tvApp.timeLeft", { time: left })
                      : `${item.progressPercent}%`}
                  </span>
                </span>
              </Choice>
            );
          })}
        </div>
      )}
    </div>
  );
}
