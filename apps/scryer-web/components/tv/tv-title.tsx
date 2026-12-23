import * as React from "react";
import { ArrowUp, Eye, EyeOff, Play, Search } from "lucide-react";
import { useLocation, useNavigate } from "react-router";
import { useClient, useQuery } from "urql";

import { useActivityEventStream } from "@/lib/hooks/use-activity-event-stream";
import {
  TITLE_OVERVIEW_FILE_ANALYZED_KIND,
  TITLE_OVERVIEW_HYDRATION_COMPLETED_KIND,
  TITLE_OVERVIEW_IMPORT_REFRESH_KINDS,
} from "@/lib/utils/title-overview-refresh-policy";

import { Choice, TvButton, useLanding } from "@/components/setup/tv/tv-kit";
import { formatRuntimeFromMinutes } from "@/components/views/series-overview/helpers";
import { useTranslate } from "@/lib/context/translate-context";
import type { FacetDefinition } from "@/lib/facets/registry";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import {
  setTitleMonitoredMutation,
  triggerAcquisitionSearchMutation,
} from "@/lib/graphql/mutations";
import { tvTitleQuery } from "@/lib/graphql/queries";
import type { AuthUser } from "@/lib/hooks/use-auth";
import { canManageOverviewTitle } from "@/lib/hooks/use-title-overview-access";
import { formatBytes } from "@/lib/utils/activity-utils";
import { selectPosterVariantUrl } from "@/lib/utils/poster-images";
import { watchAddress } from "@/lib/utils/tv-setup";
import {
  fileNameOf,
  tvBadges,
  tvSeasonNumber,
  tvSeasons,
  type TvSeason,
} from "@/lib/utils/tv-app";

import { Backdrop, Meta, ScreenState, useTvToast } from "./tv-parts";
import { TvSeasonScreen } from "./tv-season";

type TvMediaFile = {
  id: string;
  filePath: string;
  sizeBytes: number | string;
  qualityLabel: string | null;
  videoCodec: string | null;
  videoHeight: number | null;
  videoHdrFormat: string | null;
  audioCodec: string | null;
  audioChannels: number | null;
  subtitleLanguages: string[];
};

export type TvTitle = {
  id: string;
  name: string;
  facet: FacetDefinition["id"];
  libraryId: string;
  libraryName: string | null;
  year: number | null;
  overview: string | null;
  posterUrl: string | null;
  backgroundUrl: string | null;
  runtimeMinutes: number | null;
  monitored: boolean;
  certificationLabel: string | null;
  createdAt: string;
  sizeBytes: number | string | null;
  mediaResolution: string | null;
  mediaHdr: string | null;
  mediaAudioCodec: string | null;
  episodesOnDisk: number | null;
  episodesExpected: number | null;
  ratings: { rating: number | null };
  playbackLinks: Array<{
    connectionId: string;
    displayName: string;
    href: string;
    appHref: string | null;
  }>;
  mediaFiles?: TvMediaFile[];
  collections?: TvSeason[];
};

export type TvTitleData = { title?: TvTitle | null };

/** Sent when a title's own record changes, a new title's details arriving included. */
const TITLE_UPDATED_KIND = "title_updated";

/** Activity that changes what this screen shows about its title. */
const TITLE_REFRESH_KINDS: ReadonlySet<string> = new Set([
  TITLE_UPDATED_KIND,
  ...TITLE_OVERVIEW_IMPORT_REFRESH_KINDS,
  TITLE_OVERVIEW_FILE_ANALYZED_KIND,
  TITLE_OVERVIEW_HYDRATION_COMPLETED_KIND,
]);

/** The season last opened, so coming back to its show lands on its card. */
let keptSeason: { titleId: string; seasonId: string } | null = null;

function Spec({ name, value }: { name: string; value: string | null }) {
  if (!value) return null;
  return (
    <div className="tva-spec">
      <span>{name}</span>
      <strong>{value}</strong>
    </div>
  );
}

function Fact({ name, value }: { name: string; value: string | null }) {
  if (!value) return null;
  return (
    <div className="tva-fact">
      <span>{name}</span>
      <strong>{value}</strong>
    </div>
  );
}

function FilePanel({ file }: { file: TvMediaFile }) {
  const t = useTranslate();
  return (
    <div className="tva-panel is-file">
      <h2>{t("settings.lifecycleFileColPath")}</h2>
      <div className="tva-file-name">{fileNameOf(file.filePath)}</div>
      <div className="tva-specs">
        <Spec
          name={t("mediaInfo.sectionVideo")}
          value={
            [
              file.videoHeight ? `${file.videoHeight}p` : null,
              file.videoCodec?.toUpperCase(),
            ]
              .filter(Boolean)
              .join(" ") || null
          }
        />
        <Spec name={t("tvApp.factHdr")} value={file.videoHdrFormat} />
        <Spec
          name={t("settings.overlays.badgeKindAudio")}
          value={
            [
              file.audioCodec?.toUpperCase(),
              file.audioChannels ? `${file.audioChannels}ch` : null,
            ]
              .filter(Boolean)
              .join(" ") || null
          }
        />
        <Spec
          name={t("deletePreview.subtitles")}
          value={
            file.subtitleLanguages.length > 0
              ? file.subtitleLanguages
                  .slice(0, 4)
                  .map((language) => language.toUpperCase())
                  .join(", ")
              : null
          }
        />
        <Spec
          name={t("title.table.size")}
          value={formatBytes(file.sizeBytes)}
        />
      </div>
    </div>
  );
}

export function TvTitleScreen({
  id,
  facet,
  user,
  language,
}: {
  id: string;
  facet: FacetDefinition;
  user: AuthUser;
  language: string;
}) {
  const t = useTranslate();
  const client = useClient();
  const toast = useTvToast();
  const location = useLocation();
  const navigate = useNavigate();
  const seasonId =
    typeof location.state?.tvSeason === "string"
      ? location.state.tvSeason
      : null;
  const [result, reload] = useQuery<TvTitleData>({
    query: tvTitleQuery,
    variables: {
      id,
      withFiles: !facet.hasEpisodes,
      withSeasons: facet.hasEpisodes,
    },
    requestPolicy: "cache-and-network",
  });
  const [busy, setBusy] = React.useState(false);
  const title = result.data?.title ?? null;
  const settled = !result.fetching || title != null;
  useLanding(`${id}:${seasonId ?? ""}:${settled}`);

  // A title just added arrives bare; its seasons and artwork follow, and an
  // import changes what is on disk. Either one reloads the screen.
  useActivityEventStream({
    kinds: TITLE_REFRESH_KINDS,
    titleId: id,
    onStart: () => reload({ requestPolicy: "network-only" }),
    onEvent: () => reload({ requestPolicy: "network-only" }),
  });

  if (!settled) return null;
  if (result.error && !title) {
    return (
      <ScreenState
        centred
        title={t("tvApp.loadFailed")}
        note={userFacingGraphQlErrorMessage(
          result.error,
          t("tvApp.loadFailed"),
          t,
        )}
        onRetry={() => reload({ requestPolicy: "network-only" })}
      />
    );
  }
  if (!title) {
    return <ScreenState centred title={t("tvApp.titleGone")} />;
  }

  const canManage = canManageOverviewTitle(user, title.libraryId);
  const files = title.mediaFiles ?? [];
  const seasons = tvSeasons(title.collections ?? []);
  const hasFile = files.length > 0;

  const search = async (season: TvSeason | null) => {
    if (busy) return;
    const seasonNumber = season ? tvSeasonNumber(season) : null;
    if (season && seasonNumber == null) return;
    setBusy(true);
    const { error } = await client
      .mutation(triggerAcquisitionSearchMutation, {
        input: {
          intent: "AUTOMATIC",
          titleId: title.id,
          ...(seasonNumber == null ? {} : { seasonNumber }),
        },
      })
      .toPromise();
    setBusy(false);
    if (error) {
      toast({
        bad: true,
        text: userFacingGraphQlErrorMessage(error, t("tvApp.searchFailed"), t),
      });
      return;
    }
    toast({
      text:
        seasonNumber == null
          ? t("tvApp.searchStarted", { title: title.name })
          : t("tvApp.searchSeasonStarted", {
              number: seasonNumber,
              title: title.name,
            }),
    });
  };

  const toggleMonitored = async () => {
    if (busy) return;
    setBusy(true);
    const { error } = await client
      .mutation(setTitleMonitoredMutation, {
        input: { titleId: title.id, monitored: !title.monitored },
      })
      .toPromise();
    setBusy(false);
    if (error) {
      toast({
        bad: true,
        text: userFacingGraphQlErrorMessage(error, t("tvApp.saveFailed"), t),
      });
      return;
    }
    reload({ requestPolicy: "network-only" });
  };

  const added = new Date(title.createdAt);
  const addedOn = Number.isNaN(added.getTime())
    ? null
    : new Intl.DateTimeFormat(language.replace("_", "-"), {
        day: "numeric",
        month: "long",
        year: "numeric",
      }).format(added);
  const watch = title.playbackLinks;
  const openSeason = seasons.find((season) => season.id === seasonId);
  if (openSeason) {
    return (
      <TvSeasonScreen
        key={openSeason.id}
        titleName={title.name}
        season={openSeason}
        language={language}
        canSearch={canManage}
        busy={busy}
        onSearch={() => void search(openSeason)}
      />
    );
  }
  // Back from a season, the remote returns to that season's card.
  const backTo =
    keptSeason?.titleId === title.id
      ? (seasons.find((season) => season.id === keptSeason?.seasonId) ?? null)
      : null;

  return (
    <>
      <Backdrop url={title.backgroundUrl} />
      <div className="tva-scroll" data-tvf-scroll="">
        <div className="tva-hero is-tall">
          <h1 className={`tva-name${title.name.length > 28 ? " is-long" : ""}`}>
            {title.name}
          </h1>
          <Meta
            facts={[
              title.year ? String(title.year) : null,
              formatRuntimeFromMinutes(title.runtimeMinutes),
              title.certificationLabel,
            ]}
            rating={title.ratings.rating}
            badges={tvBadges(
              title.mediaResolution,
              title.mediaHdr,
              title.mediaAudioCodec,
            )}
          />
          {title.overview ? (
            <p className="tva-overview">{title.overview}</p>
          ) : null}
          <div className="tva-actions">
            {watch.map((link, index) => (
              <TvButton
                key={link.connectionId}
                icon={Play}
                first={index === 0 && !backTo}
                onClick={() =>
                  window.location.assign(
                    watchAddress(link, navigator.userAgent),
                  )
                }
              >
                {t("tvApp.watchIn", { server: link.displayName })}
              </TvButton>
            ))}
            {canManage ? (
              <>
                <TvButton
                  icon={hasFile ? ArrowUp : Search}
                  first={watch.length === 0 && !backTo}
                  unavailable={busy}
                  onClick={() => void search(null)}
                >
                  {facet.hasEpisodes
                    ? t("tvApp.searchEpisodes")
                    : hasFile
                      ? t("tvApp.searchBetter")
                      : t("tvApp.searchTitle")}
                </TvButton>
                <TvButton
                  icon={title.monitored ? Eye : EyeOff}
                  aria-pressed={title.monitored}
                  unavailable={busy}
                  onClick={() => void toggleMonitored()}
                >
                  {title.monitored
                    ? t("title.monitored")
                    : t("title.unmonitored")}
                </TvButton>
              </>
            ) : null}
          </div>
        </div>

        {facet.hasEpisodes && seasons.length > 0 ? (
          <section>
            <div className="tva-row-head">
              <h2>{t("monitorSelection.seasons")}</h2>
              {title.episodesExpected ? (
                <span>
                  {t("tvApp.episodesHave", {
                    have: title.episodesOnDisk ?? 0,
                    expected: title.episodesExpected,
                  })}
                </span>
              ) : null}
            </div>
            <div className="tva-strip" data-tvf-scroll="">
              {seasons.map((season) => {
                const number = tvSeasonNumber(season);
                const have = season.episodesOnDisk ?? 0;
                const expected = season.episodesExpected ?? 0;
                const full = expected > 0 && have >= expected;
                return (
                  <Choice
                    key={season.id}
                    className={`tva-season${full ? " is-full" : ""}`}
                    first={
                      backTo
                        ? season === backTo
                        : !canManage &&
                          watch.length === 0 &&
                          season === seasons[0]
                    }
                    onClick={() => {
                      keptSeason = { titleId: title.id, seasonId: season.id };
                      navigate(location.pathname, {
                        state: { tvSeason: season.id },
                      });
                    }}
                  >
                    <SeasonArt
                      url={season.posterUrl}
                      fallback={title.posterUrl}
                    />
                    <span className="tva-season-body">
                      <span className="tva-season-name">
                        {number != null
                          ? t("title.seasonNumber", { number })
                          : season.label?.trim() || t("tvApp.specials")}
                        {season.monitored ? null : (
                          <EyeOff size={26} aria-hidden="true" />
                        )}
                      </span>
                      <span className="tva-bar">
                        <i>
                          <b
                            style={{
                              width: `${expected > 0 ? Math.min(100, (have / expected) * 100) : 0}%`,
                            }}
                          />
                        </i>
                        {expected > 0 ? `${have} / ${expected}` : null}
                      </span>
                    </span>
                  </Choice>
                );
              })}
            </div>
          </section>
        ) : null}

        <div className="tva-panels">
          {facet.hasEpisodes ? null : hasFile ? (
            <FilePanel file={files[0]} />
          ) : (
            <div className="tva-panel is-file">
              <h2>{t("tvApp.noFile")}</h2>
              <p className="tvs-p" style={{ marginTop: 12 }}>
                {title.monitored
                  ? t("tvApp.noFileWatching")
                  : t("tvApp.noFileNotWatching")}
              </p>
            </div>
          )}
          <div className="tva-panel is-facts">
            <Fact name={t("nav.library")} value={title.libraryName} />
            <Fact name={t("title.contextAdded")} value={addedOn} />
            <Fact
              name={t("title.table.size")}
              value={
                Number(title.sizeBytes) > 0
                  ? formatBytes(title.sizeBytes)
                  : null
              }
            />
          </div>
        </div>
      </div>
    </>
  );
}

/**
 * A season card's poster: the season's own, the show's when the season has
 * none or its image fails, and nothing when neither loads.
 */
function SeasonArt({
  url,
  fallback,
}: {
  url: string | null | undefined;
  fallback: string | null | undefined;
}) {
  const [failed, setFailed] = React.useState<readonly string[]>([]);
  const src = [url, fallback]
    .map((each) => selectPosterVariantUrl(each, "w250"))
    .find((each) => each && !failed.includes(each));
  if (!src) return null;
  return (
    <img
      key={src}
      className="tva-season-art"
      src={src}
      alt=""
      loading="lazy"
      decoding="async"
      onError={() => setFailed((seen) => [...seen, src])}
    />
  );
}
