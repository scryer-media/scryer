import * as React from "react";
import {
  ArrowLeft,
  Check,
  EyeOff,
  Heart,
  Layers,
  Play,
  Plus,
  Send,
  Tv,
} from "lucide-react";

import {
  AnidbExternalLink,
  AnilistExternalLink,
  ImdbExternalLink,
  MalExternalLink,
  TmdbExternalLink,
  TvdbMovieExternalLink,
  TvdbSeriesExternalLink,
} from "@/components/common/external-media-links";
import { OwnRequestBadge } from "@/components/common/own-request-badge";
import { HorizontalRailScrollGroup } from "@/components/common/horizontal-scroll-fade";
import { TitlePosterSlot } from "@/components/title-poster-slot";
import { Button } from "@/components/ui/button";
import { ActionTooltip } from "@/components/ui/tooltip";
import {
  TitleWorkspaceHero,
  TitleWorkspacePosterFrame,
  TitleWorkspaceSectionCard,
  TitleWorkspaceSectionHeader,
} from "@/components/views/media-content/title-workspace-primitives";
import { localizedTitleStatus } from "@/components/views/overview-localization";
import { TitleCastStrip } from "@/components/views/title-cast-strip";
import { TitleDubCastStrip } from "@/components/views/title-dub-cast-strip";
import { TitleMoreLikeThisStrip } from "@/components/views/title-more-like-this-strip";
import { TitleRatingsStrip } from "@/components/views/title-ratings-strip";
import { useTranslate } from "@/lib/context/translate-context";
import {
  useDiscoveryTitlePanel,
  type DiscoveryPanelSubject,
  type TitleWatchAccess,
} from "@/lib/hooks/use-discovery-title-panel";
import type { CatalogDiscoveryItem } from "@/lib/types/discovery";
import {
  externalIdsFromDiscoverySignals,
  normalizedDiscoveryItemFacet,
} from "@/lib/utils/discovery-actions";
import {
  discoveryItemDisplayTitle,
  discoveryTopReasonKey,
} from "@/lib/utils/discovery-display";
import { cn } from "@/lib/utils";
import type { OwnRequestState } from "@/lib/utils/own-request-state";
import { selectPosterVariantUrl } from "@/lib/utils/poster-images";
import { formatRuntimeLabel } from "@/lib/utils/runtime-label";
import { titleCastOriginalCredits } from "@/lib/utils/title-cast";

/** The order offers are listed in: what a subscription covers comes first. */
const WATCH_ACCESS_ORDER: readonly TitleWatchAccess[] = [
  "STREAM",
  "RENT",
  "BUY",
];

const WATCH_ACCESS_LABEL_KEY: Record<TitleWatchAccess, string> = {
  STREAM: "discovery.panel.watchStream",
  RENT: "discovery.panel.watchRent",
  BUY: "discovery.panel.watchBuy",
};

type Props = {
  /** The card the panel is open on. */
  subject: DiscoveryPanelSubject;
  /** The subject's type, as its card words it. */
  typeLabel: string | null;
  /** How the request for the title stands, when there is one to tell of. */
  requestState: OwnRequestState | null;
  canAdd: boolean;
  canRequest: boolean;
  onAction: () => void;
  /** Hides the title from discovery; omitted where it cannot be hidden. */
  onDismiss?: () => void;
  onClose: () => void;
  /** Steps back to the title this one was opened from, when there is one. */
  onBack?: () => void;
  /** Opens a related title in this panel. */
  onOpenRelated: (item: CatalogDiscoveryItem) => void;
  canAddRelated: (item: CatalogDiscoveryItem) => boolean;
  canRequestRelated: (item: CatalogDiscoveryItem) => boolean;
  onRelatedAction: (item: CatalogDiscoveryItem) => void;
  className?: string;
};

/** Stands in for a strip of cards while they load. */
function LoadingStrip({ title }: { title: string }) {
  return (
    <TitleWorkspaceSectionCard className="rounded-[14px] bg-[var(--scry-surf)]">
      <TitleWorkspaceSectionHeader icon={Layers} title={title} />
      <div
        aria-busy="true"
        aria-label={title}
        className="flex h-36 gap-[11px] overflow-hidden"
      >
        {[0, 1, 2, 3].map((index) => (
          <div
            key={index}
            className="h-36 w-24 shrink-0 animate-pulse rounded-[10px] bg-white/[0.06]"
          />
        ))}
      </div>
    </TitleWorkspaceSectionCard>
  );
}

/**
 * The title panel in its discovery form: what a title is and why it is being
 * suggested, for a title that need not be in the library. It is built from the
 * same parts as the library's title panel and leaves out what only an owned
 * title has (files, monitoring, release search, history, settings).
 */
export function DiscoveryTitlePanel({
  subject,
  typeLabel,
  requestState,
  canAdd,
  canRequest,
  onAction,
  onDismiss,
  onClose,
  onBack,
  onOpenRelated,
  canAddRelated,
  canRequestRelated,
  onRelatedAction,
  className,
}: Props) {
  const t = useTranslate();
  const {
    detail,
    detailLoading,
    detailFailed,
    facts,
    trailer,
    watchProviders,
    related,
    collection,
    retry,
    retryCollection,
  } = useDiscoveryTitlePanel(subject);
  const scrollRef = React.useRef<HTMLDivElement | null>(null);
  React.useEffect(() => {
    scrollRef.current?.scrollTo({ top: 0 });
  }, [subject.targetKey]);

  const name = discoveryItemDisplayTitle(subject);
  const yearLabel =
    typeof subject.year === "number" && Number.isFinite(subject.year)
      ? String(subject.year)
      : null;
  const movie = normalizedDiscoveryItemFacet(subject.targetKind) === "MOVIE";
  const owned = subject.ownedInInput;

  const externalIds = detail ? externalIdsFromDiscoverySignals(detail) : [];
  const externalId = (source: string) =>
    externalIds.find((id) => id.source === source)?.value ?? null;
  const hasExternalLinks = externalIds.some((id) =>
    ["imdb", "tmdb", "tvdb", "mal", "anilist", "anidb"].includes(id.source),
  );

  const genreLabels = [
    ...new Set(
      (detail?.canonicalTags ?? [])
        .filter((tag) => tag.category.toLowerCase() === "genre")
        .map((tag) => tag.name.trim())
        .filter(Boolean),
    ),
  ].slice(0, 4);
  const statusLabel = localizedTitleStatus(t, facts?.status);
  const studio = facts?.studioOrNetwork?.trim() || null;
  const mutedFacts = [
    formatRuntimeLabel(facts?.runtimeMinutes),
    facts?.seasonCount
      ? t("discovery.panel.seasonCount", { count: facts.seasonCount })
      : null,
  ].filter((value): value is string => Boolean(value));

  const reasonKey = discoveryTopReasonKey(subject.topReason ?? null);
  const matchedTitles = (detail?.matchedSubjectTitles ?? []).slice(0, 3);
  const collectionName = detail?.tmdbCollectionName?.trim() || null;
  const collectionTitle = t("discovery.panel.collectionFilms", {
    collection: collectionName ?? "",
  });
  const credits = facts?.credits ?? [];

  return (
    <aside
      id="discovery-title-panel"
      data-ui="discovery-title-panel"
      aria-label={t("title.contextPanelTitle")}
      className={cn(
        "flex min-h-0 w-full min-w-0 flex-col overflow-hidden border-l border-[var(--scry-border2)] bg-[var(--scry-surfD)]",
        className,
      )}
    >
      <div
        ref={scrollRef}
        className="min-h-0 flex-1 overflow-y-auto p-4 pb-[max(2rem,calc(1rem+env(safe-area-inset-bottom)))] max-sm:px-2"
      >
        <div className="-mx-4 -mt-4 max-sm:-mx-2">
          <TitleWorkspaceHero
            backgroundUrl={detail?.backgroundUrl ?? null}
            closeLabel={t("label.close")}
            onClose={onClose}
            leadingAction={
              onBack ? (
                <ActionTooltip content={t("label.back")}>
                  <button
                    type="button"
                    aria-label={t("label.back")}
                    onClick={onBack}
                    className="touch-target flex size-8 items-center justify-center rounded-[9px] border border-[var(--scry-border2)] bg-background/90 text-foreground backdrop-blur-md transition hover:bg-[var(--scry-soft)]"
                  >
                    <ArrowLeft className="h-4 w-4" />
                  </button>
                </ActionTooltip>
              ) : undefined
            }
          >
            <TitleWorkspacePosterFrame belowLeadingAction={Boolean(onBack)}>
              <TitlePosterSlot
                src={selectPosterVariantUrl(subject.posterUrl, "w250")}
                alt={t("media.posterAlt", { name })}
                className="h-full w-full object-cover"
                placeholderClassName="flex h-full w-full items-center justify-center px-2 text-center text-[11px] text-[var(--scry-muted3)]"
                emptyLabel={t("label.noArt")}
                fallbackTitle={name}
                loading="lazy"
                decoding="async"
              />
            </TitleWorkspacePosterFrame>
            <div className="flex w-full min-w-0 flex-1 flex-col sm:w-auto">
              <h2 className="text-[21px] font-bold leading-[1.1] tracking-normal text-foreground dark:text-white sm:pr-12">
                {name}
                {yearLabel ? (
                  <span className="font-medium text-[var(--scry-muted3)]">
                    {" "}
                    ({yearLabel})
                  </span>
                ) : null}
              </h2>
              <div className="mt-2 flex flex-wrap items-center gap-2">
                {owned ? (
                  <span className="inline-flex h-6 items-center gap-1 rounded-[7px] bg-[var(--scry-success-bg)] px-2.5 text-[11px] font-semibold text-[var(--scry-success-text)]">
                    <Check className="h-3.5 w-3.5" />
                    {t("discovery.panel.inLibrary")}
                  </span>
                ) : requestState ? (
                  <OwnRequestBadge
                    state={requestState}
                    className="h-6 rounded-[7px] px-2.5 text-[11px]"
                  />
                ) : null}
                {typeLabel ? (
                  <span className="inline-flex h-6 items-center rounded-[7px] bg-[rgba(var(--scry-accent-rgb),0.15)] px-2.5 text-[11px] font-semibold text-[var(--scry-accent-text)]">
                    {typeLabel}
                  </span>
                ) : null}
                {statusLabel ? (
                  <span className="inline-flex h-6 items-center rounded-[5px] border border-[var(--scry-border2)] px-1.5 text-[11px] font-semibold text-[var(--scry-muted2)]">
                    {statusLabel}
                  </span>
                ) : null}
                {studio ? (
                  <ActionTooltip content={studio}>
                    <span
                      tabIndex={0}
                      className="block h-6 max-w-[12rem] truncate rounded-[5px] text-[12px] font-medium leading-6 text-[var(--scry-muted2)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--scry-accent-ring)]"
                    >
                      {studio}
                    </span>
                  </ActionTooltip>
                ) : null}
                {mutedFacts.map((fact, index) => (
                  <span
                    key={`${index}-${fact}`}
                    className="inline-flex h-6 items-center text-[12px] font-medium text-[var(--scry-muted2)]"
                  >
                    {fact}
                  </span>
                ))}
              </div>
              {genreLabels.length > 0 ? (
                <div className="mt-3 flex flex-wrap gap-1.5">
                  {genreLabels.map((genre) => (
                    <span
                      key={genre}
                      className="inline-flex h-6 max-w-[9.5rem] items-center rounded-[7px] border border-[var(--scry-border2)] bg-[var(--scry-soft)] px-2.5 text-[11px] font-medium text-[var(--scry-muted)]"
                    >
                      <span className="min-w-0 truncate">{genre}</span>
                    </span>
                  ))}
                </div>
              ) : null}
              {detail ? (
                <div className="mt-3">
                  <TitleRatingsStrip
                    ratings={{
                      rating: detail.rating,
                      ratingSources: detail.ratingSources ?? [],
                      externalRatings: detail.externalRatings ?? [],
                    }}
                    variant="hero"
                  />
                </div>
              ) : null}
              {reasonKey || matchedTitles.length > 0 ? (
                <p
                  data-ui="discovery-title-panel-reason"
                  className="mt-3 inline-flex max-w-full items-start gap-1.5 self-start rounded-[7px] bg-[var(--scry-success-bg)] px-2.5 py-1 text-[11.5px] font-medium leading-4 text-[var(--scry-success-text)]"
                >
                  <Heart className="mt-px h-3.5 w-3.5 shrink-0" />
                  <span className="min-w-0 break-words">
                    {matchedTitles.length > 0
                      ? t("discovery.panel.becauseOf", {
                          titles: matchedTitles.join(", "),
                        })
                      : reasonKey
                        ? t(reasonKey)
                        : null}
                  </span>
                </p>
              ) : null}
              {collectionName ? (
                <p className="mt-2 inline-flex items-center gap-1.5 text-[12px] text-[var(--scry-muted2)]">
                  <Layers className="h-3.5 w-3.5 shrink-0" />
                  {t("discovery.panel.partOfCollection", {
                    collection: collectionName,
                  })}
                </p>
              ) : null}
              {detailLoading ? (
                <div
                  aria-busy="true"
                  className="mt-3 h-[6.25rem] animate-pulse rounded-[8px] bg-white/[0.06]"
                />
              ) : detail?.overview ? (
                <p className="mt-3 whitespace-pre-line text-[12.5px] leading-5 text-[var(--scry-muted)] dark:text-[#b7c0dd]">
                  {detail.overview}
                </p>
              ) : detailFailed ? (
                <div className="mt-3 flex flex-wrap items-center gap-2 text-[12.5px] text-[var(--scry-muted2)]">
                  <span>{t("discovery.panel.detailFailed")}</span>
                  <Button
                    type="button"
                    size="sm"
                    variant="outline"
                    onClick={retry}
                  >
                    {t("label.retry")}
                  </Button>
                </div>
              ) : null}
              {hasExternalLinks ? (
                <div className="mt-3 flex flex-wrap items-center gap-2 [&_a]:h-8 [&_a]:rounded-[8px] [&_a]:border-[var(--scry-border2)]">
                  <ImdbExternalLink imdbId={externalId("imdb")} />
                  {movie ? (
                    <TvdbMovieExternalLink
                      tvdbId={externalId("tvdb")}
                      slug={facts?.slug}
                    />
                  ) : (
                    <TvdbSeriesExternalLink
                      tvdbId={externalId("tvdb")}
                      slug={facts?.slug}
                    />
                  )}
                  <TmdbExternalLink
                    mediaType={movie ? "movie" : "tv"}
                    tmdbId={externalId("tmdb")}
                  />
                  <MalExternalLink malId={externalId("mal")} />
                  <AnilistExternalLink anilistId={externalId("anilist")} />
                  <AnidbExternalLink anidbId={externalId("anidb")} />
                </div>
              ) : null}
            </div>
          </TitleWorkspaceHero>
        </div>

        <div
          data-ui="discovery-title-panel-actions"
          className="flex flex-wrap items-center gap-2"
        >
          {!owned && (canAdd || canRequest) ? (
            <Button type="button" onClick={onAction} className="gap-2">
              {canAdd ? (
                <Plus className="h-4 w-4" />
              ) : (
                <Send className="h-4 w-4" />
              )}
              {t(canAdd ? "discovery.add" : "discovery.request")}
            </Button>
          ) : null}
          {trailer ? (
            <Button asChild variant="outline" className="gap-2">
              <a href={trailer.url} target="_blank" rel="noreferrer noopener">
                <Play className="h-4 w-4" />
                {t("discovery.panel.watchTrailer")}
              </a>
            </Button>
          ) : null}
          {onDismiss && !owned ? (
            <Button
              type="button"
              variant="ghost"
              onClick={onDismiss}
              className="ml-auto gap-2 text-[var(--scry-muted2)]"
            >
              <EyeOff className="h-4 w-4" />
              {t("discovery.notInterested")}
            </Button>
          ) : null}
        </div>

        <div className="mt-3 space-y-3">
          {watchProviders.length > 0 ? (
            <TitleWorkspaceSectionCard className="rounded-[14px] bg-[var(--scry-surf)]">
              <TitleWorkspaceSectionHeader
                icon={Tv}
                title={t("discovery.panel.whereToWatch")}
              />
              <dl className="m-0 space-y-2.5">
                {WATCH_ACCESS_ORDER.map((access) => {
                  const offered = watchProviders.filter(
                    (provider) => provider.access === access,
                  );
                  if (offered.length === 0) return null;
                  return (
                    <div key={access} className="flex items-start gap-3">
                      <dt className="w-16 shrink-0 pt-1 text-[11px] font-bold uppercase tracking-[0.04em] text-[var(--scry-muted2)]">
                        {t(WATCH_ACCESS_LABEL_KEY[access])}
                      </dt>
                      <dd className="m-0 flex min-w-0 flex-wrap gap-1.5">
                        {offered.map((provider) => (
                          <span
                            key={provider.providerId}
                            className="rounded-[8px] border border-[var(--scry-border2)] bg-white/[0.04] px-2.5 py-1 text-xs text-[var(--scry-text2)]"
                          >
                            {provider.name}
                          </span>
                        ))}
                      </dd>
                    </div>
                  );
                })}
              </dl>
              <p className="m-0 mt-3 text-[11px] text-[var(--scry-faint2)]">
                {t("discovery.panel.watchAttribution")}
              </p>
            </TitleWorkspaceSectionCard>
          ) : null}
          {!collectionName ? null : collection.state === "loading" ? (
            <LoadingStrip title={collectionTitle} />
          ) : collection.state === "failed" ? (
            <TitleWorkspaceSectionCard className="rounded-[14px] bg-[var(--scry-surf)]">
              <TitleWorkspaceSectionHeader
                icon={Layers}
                title={collectionTitle}
              />
              <div className="flex flex-wrap items-center gap-2 text-[12.5px] text-[var(--scry-muted2)]">
                <span>{t("discovery.panel.collectionFilmsFailed")}</span>
                <Button
                  type="button"
                  size="sm"
                  variant="outline"
                  onClick={retryCollection}
                >
                  {t("label.retry")}
                </Button>
              </div>
            </TitleWorkspaceSectionCard>
          ) : collection.state === "ready" ? (
            <TitleMoreLikeThisStrip
              title={collectionTitle}
              icon={Layers}
              items={collection.items}
              fallbackYearLabel=""
              canAddItem={canAddRelated}
              canRequestItem={canRequestRelated}
              onAction={onRelatedAction}
              onOpenItem={onOpenRelated}
            />
          ) : null}
          {related === null ? (
            <LoadingStrip title={t("title.contextMoreLikeThis")} />
          ) : (
            <TitleMoreLikeThisStrip
              items={related}
              fallbackYearLabel=""
              canAddItem={canAddRelated}
              canRequestItem={canRequestRelated}
              onAction={onRelatedAction}
              onOpenItem={onOpenRelated}
            />
          )}

          <HorizontalRailScrollGroup>
            <TitleCastStrip credits={titleCastOriginalCredits(credits)} />
            <TitleDubCastStrip credits={credits} />
          </HorizontalRailScrollGroup>
        </div>
      </div>
    </aside>
  );
}
