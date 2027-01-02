import * as React from "react";
import { Eye, Play, Search, X } from "lucide-react";
import { useClient, useQuery } from "urql";

import { Choice, TvButton, useLanding } from "@/components/setup/tv/tv-kit";
import { useTranslate } from "@/lib/context/translate-context";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import {
  setEpisodeMonitoredMutation,
  triggerAcquisitionSearchMutation,
} from "@/lib/graphql/mutations";
import { tvSeasonQuery } from "@/lib/graphql/queries";
import { episodeTitleOrTba } from "@/lib/utils/episode-title";
import { tvSeasonNumber, type TvSeason } from "@/lib/utils/tv-app";
import { tvDayDate, tvDayKey } from "@/lib/utils/tv-calendar";
import {
  tvEpisodeCount,
  tvEpisodeMark,
  tvEpisodes,
  type TvEpisode,
  type TvEpisodeMark,
} from "@/lib/utils/tv-season";
import { watchAddress } from "@/lib/utils/tv-setup";

import { TvMenu, type TvMenuItem } from "./tv-menu";
import { ScreenState, Still, useTvToast } from "./tv-parts";

type TvSeasonEpisode = TvEpisode & {
  overview: string | null;
  imageUrl: string | null;
  monitored: boolean;
  playbackLinks: Array<{
    connectionId: string;
    displayName: string;
    href: string;
    appHref: string | null;
  }>;
};
type TvSeasonData = {
  collectionById?: { id: string; episodes: TvSeasonEpisode[] } | null;
};

const MARK_TONE: Record<TvEpisodeMark, string> = {
  have: "is-done",
  missing: "is-warn",
  coming: "is-idle",
  undated: "is-idle",
};

/**
 * One season of a show: every episode, whether it is here, and what can be
 * done with it.
 */
export function TvSeasonScreen({
  titleName,
  season,
  language,
  canManage,
  busy,
  onSearch,
  onChanged,
}: {
  titleName: string;
  season: TvSeason;
  language: string;
  canManage: boolean;
  /** A search of the season is being started. */
  busy: boolean;
  onSearch: () => void;
  /** An episode changed in a way the show's counts read. */
  onChanged: () => void;
}) {
  const t = useTranslate();
  const client = useClient();
  const toast = useTvToast();
  const [openId, setOpenId] = React.useState<string | null>(null);
  const [saving, setSaving] = React.useState(false);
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
  const { have, aired: airedCount } = tvEpisodeCount(episodes, today);
  // The search takes a season by its number, so specials have none.
  const canSearchSeason = canManage && number != null && have < airedCount;
  const nameOf = (episode: TvSeasonEpisode) =>
    [episode.episodeNumber, episodeTitleOrTba(episode.title, t)]
      .filter(Boolean)
      .join(" · ");

  const searchEpisode = async (episode: TvSeasonEpisode) => {
    if (saving) return;
    setSaving(true);
    const { error } = await client
      .mutation(triggerAcquisitionSearchMutation, {
        input: { wantedItemId: `episode:${episode.id}` },
      })
      .toPromise();
    setSaving(false);
    toast(
      error
        ? {
            bad: true,
            text: userFacingGraphQlErrorMessage(
              error,
              t("tvApp.searchFailed"),
              t,
            ),
          }
        : { text: t("tvApp.searchStarted", { title: nameOf(episode) }) },
    );
  };

  const toggleEpisode = async (episode: TvSeasonEpisode) => {
    if (saving) return;
    setSaving(true);
    const { error } = await client
      .mutation(setEpisodeMonitoredMutation, {
        input: { episodeId: episode.id, monitored: !episode.monitored },
      })
      .toPromise();
    setSaving(false);
    if (error) {
      toast({
        bad: true,
        text: userFacingGraphQlErrorMessage(error, t("tvApp.saveFailed"), t),
      });
      return;
    }
    reload({ requestPolicy: "network-only" });
    onChanged();
  };

  const episodeItems = (episode: TvSeasonEpisode): TvMenuItem[] => {
    const items: TvMenuItem[] = episode.playbackLinks.map((link) => ({
      key: `watch:${link.connectionId}`,
      name: t("tvApp.watchIn", { server: link.displayName }),
      icon: Play,
      onSelect: () =>
        window.location.assign(watchAddress(link, navigator.userAgent)),
    }));
    if (canManage) {
      if (tvEpisodeMark(episode, today) === "missing") {
        items.push({
          key: "search",
          name: t("tvApp.searchEpisode"),
          icon: Search,
          busy: saving,
          onSelect: () => void searchEpisode(episode),
        });
      }
      items.push({
        key: "monitored",
        name: t("title.monitored"),
        icon: Eye,
        checked: episode.monitored,
        busy: saving,
        onSelect: () => void toggleEpisode(episode),
      });
    }
    // Someone who may only look still gets the episode's story, and a way out.
    if (items.length === 0) {
      items.push({
        key: "close",
        name: t("label.close"),
        icon: X,
        onSelect: () => {},
      });
    }
    return items;
  };
  const open = episodes.find((episode) => episode.id === openId) ?? null;

  return (
    <>
      <div className="tva-lib">
        <div className="tva-lib-head">
          <h1>
            {number != null
              ? t("title.seasonNumber", { number })
              : season.label?.trim() || t("tvApp.specials")}
          </h1>
          <span>{titleName}</span>
          {airedCount > 0 ? (
            <span>
              {t("tvApp.episodesHave", { have, expected: airedCount })}
            </span>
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
            {canSearchSeason ? (
              <div className="tva-actions tva-set-actions">
                <TvButton
                  className="tva-focus"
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
                const aired = episode.airDate
                  ? tvDayDate(episode.airDate)
                  : null;
                return (
                  <Choice
                    key={episode.id}
                    first={index === 0 && !canSearchSeason}
                    className={`tva-focus tva-act tva-cal-row ${MARK_TONE[mark]}`}
                    aria-haspopup="menu"
                    onClick={() => setOpenId(episode.id)}
                  >
                    <Still url={episode.imageUrl} />
                    <span className="tva-act-text">
                      <span className="tva-act-name">{nameOf(episode)}</span>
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
      {open ? (
        <TvMenu
          title={nameOf(open)}
          note={open.overview}
          items={episodeItems(open)}
          onClose={() => setOpenId(null)}
        />
      ) : null}
    </>
  );
}
