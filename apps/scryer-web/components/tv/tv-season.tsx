import * as React from "react";
import { Search } from "lucide-react";
import { useQuery } from "urql";

import { Choice, TvButton, useLanding } from "@/components/setup/tv/tv-kit";
import { useTranslate } from "@/lib/context/translate-context";
import { tvSeasonQuery } from "@/lib/graphql/queries";
import { episodeTitleOrTba } from "@/lib/utils/episode-title";
import { selectMediaImageVariantUrl } from "@/lib/utils/poster-images";
import { tvSeasonNumber, type TvSeason } from "@/lib/utils/tv-app";
import { tvDayDate, tvDayKey } from "@/lib/utils/tv-calendar";
import {
  tvEpisodeMark,
  tvEpisodes,
  type TvEpisode,
  type TvEpisodeMark,
} from "@/lib/utils/tv-season";

import { ScreenState } from "./tv-parts";

type TvSeasonEpisode = TvEpisode & { imageUrl: string | null };
type TvSeasonData = {
  collectionById?: { id: string; episodes: TvSeasonEpisode[] } | null;
};

const MARK_TONE: Record<TvEpisodeMark, string> = {
  have: "is-done",
  missing: "is-warn",
  coming: "is-idle",
  undated: "is-idle",
};

function Still({ url }: { url: string | null }) {
  const src = selectMediaImageVariantUrl(url, "w300");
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

/** One season of a show: every episode, and whether it is here. */
export function TvSeasonScreen({
  titleName,
  season,
  language,
  canSearch,
  busy,
  onSearch,
}: {
  titleName: string;
  season: TvSeason;
  language: string;
  canSearch: boolean;
  busy: boolean;
  onSearch: () => void;
}) {
  const t = useTranslate();
  const [result, reload] = useQuery<TvSeasonData>({
    query: tvSeasonQuery,
    variables: { id: season.id },
    requestPolicy: "cache-and-network",
  });
  const waiting = !result.data && result.fetching;
  const failed = !result.data && result.error != null;
  const episodes = React.useMemo(
    () => tvEpisodes(result.data?.collectionById?.episodes ?? []),
    [result.data],
  );
  const dateText = React.useMemo(
    () =>
      new Intl.DateTimeFormat(language.replace("_", "-"), {
        day: "numeric",
        month: "long",
        year: "numeric",
      }),
    [language],
  );
  useLanding(`season:${season.id}:${waiting}`);

  if (failed) {
    return (
      <ScreenState
        centred
        title={t("tvApp.loadFailed")}
        onRetry={() => reload({ requestPolicy: "network-only" })}
      />
    );
  }

  const number = tvSeasonNumber(season);
  const today = tvDayKey(new Date());
  const have = season.episodesOnDisk ?? 0;
  const expected = season.episodesExpected ?? 0;
  return (
    <div className="tva-lib">
      <div className="tva-lib-head">
        <h1>
          {number != null
            ? t("title.seasonNumber", { number })
            : season.label?.trim() || t("tvApp.specials")}
        </h1>
        <span>{titleName}</span>
        {expected > 0 ? (
          <span>{t("tvApp.episodesHave", { have, expected })}</span>
        ) : null}
      </div>
      {waiting ? (
        <p className="tvs-p tva-act-wait" role="status">
          {t("label.loading")}
        </p>
      ) : episodes.length === 0 ? (
        <ScreenState title={t("tvApp.seasonEmpty")} />
      ) : (
        <div className="tva-set tva-season-list" data-tvf-scroll="">
          {canSearch && number != null ? (
            <div className="tva-actions tva-set-actions">
              <TvButton
                icon={Search}
                first
                unavailable={busy}
                onClick={onSearch}
              >
                {t("tvApp.searchEpisodes")}
              </TvButton>
            </div>
          ) : null}
          <div className="tva-set-block">
            {episodes.map((episode, index) => {
              const mark = tvEpisodeMark(episode, today);
              const aired = episode.airDate ? tvDayDate(episode.airDate) : null;
              return (
                <Choice
                  key={episode.id}
                  unavailable
                  first={index === 0 && !(canSearch && number != null)}
                  className={`tva-act tva-cal-row ${MARK_TONE[mark]}`}
                >
                  <Still url={episode.imageUrl} />
                  <span className="tva-act-text">
                    <span className="tva-act-name">
                      {[
                        episode.episodeNumber,
                        episodeTitleOrTba(episode.title, t),
                      ]
                        .filter(Boolean)
                        .join(" · ")}
                    </span>
                    {aired ? (
                      <span className="tva-act-sub">
                        {dateText.format(aired)}
                      </span>
                    ) : null}
                  </span>
                  {mark === "have" || mark === "missing" ? (
                    <span className="tva-act-end">
                      <span className="tva-act-state">
                        {mark === "have"
                          ? t("lists.membershipState.inLibrary")
                          : t("episode.missing")}
                      </span>
                    </span>
                  ) : null}
                </Choice>
              );
            })}
          </div>
        </div>
      )}
    </div>
  );
}
