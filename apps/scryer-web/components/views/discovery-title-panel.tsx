import * as React from "react";
import {
  ArrowLeft,
  Check,
  EyeOff,
  Film,
  Heart,
  Layers,
  Plus,
  Send,
  Sparkles,
  Tv,
  Users,
  type LucideIcon,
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
import { Skeleton } from "@/components/ui/skeleton";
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
import { TitleTrailerPlayer } from "@/components/views/title-trailer-player";
import { useTranslate } from "@/lib/context/translate-context";
import {
  useDiscoveryTitlePanel,
  type DiscoveryPanelSubject,
  type TitleWatchAccess,
  type TitleWatchProvider,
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
import { pickDiscoveryTrailer } from "@/lib/utils/discovery-trailer";
import { cn } from "@/lib/utils";
import type { OwnRequestState } from "@/lib/utils/own-request-state";
import { selectPosterVariantUrl } from "@/lib/utils/poster-images";
import { formatRuntimeLabel } from "@/lib/utils/runtime-label";
import {
  titleCastDubLanguages,
  titleCastOriginalCredits,
} from "@/lib/utils/title-cast";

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

/** A section of the panel under its heading, in the panel's own surface. */
function PanelSection({
  icon,
  title,
  children,
}: {
  icon: LucideIcon;
  title: string;
  children: React.ReactNode;
}) {
  return (
    <TitleWorkspaceSectionCard className="rounded-[14px] bg-[var(--scry-surf)]">
      <TitleWorkspaceSectionHeader icon={icon} title={title} />
      {children}
    </TitleWorkspaceSectionCard>
  );
}

/** A section with nothing in it, and why. */
function PanelNote({ children }: { children: React.ReactNode }) {
  return (
    <p className="m-0 text-[12.5px] leading-5 text-[var(--scry-muted2)]">
      {children}
    </p>
  );
}

/** A part that could not be read, with a way to ask again. */
function PanelFailure({
  message,
  onRetry,
}: {
  message: string;
  onRetry: () => void;
}) {
  const t = useTranslate();
  return (
    <div
      role="alert"
      className="flex flex-wrap items-center gap-2 text-[12.5px] text-[var(--scry-muted2)]"
    >
      <span>{message}</span>
      <Button type="button" size="sm" variant="outline" onClick={onRetry}>
        {t("label.retry")}
      </Button>
    </div>
  );
}

/** Stands in for a strip of cards while they load. */
function LoadingStrip({ icon, title }: { icon: LucideIcon; title: string }) {
  return (
    <PanelSection icon={icon} title={title}>
      <div
        aria-busy="true"
        aria-label={title}
        className="flex h-40 gap-[11px] overflow-hidden"
      >
        {[0, 1, 2, 3, 4, 5].map((index) => (
          <Skeleton
            key={index}
            className="h-40 w-28 shrink-0 rounded-[10px] bg-white/[0.06]"
          />
        ))}
      </div>
    </PanelSection>
  );
}

/** The services offering the title, by how they offer it. */
function WatchOffers({ providers }: { providers: TitleWatchProvider[] }) {
  const t = useTranslate();
  return (
    <>
      <dl className="m-0 space-y-2.5">
        {WATCH_ACCESS_ORDER.map((access) => {
          const offered = providers.filter(
            (provider) => provider.access === access,
          );
          if (offered.length === 0) return null;
          return (
            <div key={access}>
              <dt className="text-[11px] font-bold uppercase tracking-[0.04em] text-[var(--scry-muted2)]">
                {t(WATCH_ACCESS_LABEL_KEY[access])}
              </dt>
              <dd className="m-0 mt-1 flex min-w-0 flex-wrap gap-1.5">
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
    </>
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
    detail: detailPart,
    media: mediaPart,
    related,
    collection,
    retryDetail,
    retryMedia,
    retryRelated,
    retryCollection,
  } = useDiscoveryTitlePanel(subject);
  const detail = detailPart.state === "ready" ? detailPart.value : null;
  const media = mediaPart.state === "ready" ? mediaPart.value : null;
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
  const statusLabel = localizedTitleStatus(t, media?.status);
  const certification = media?.certificationLabel?.trim() || null;
  const mutedFacts = [
    formatRuntimeLabel(media?.runtimeMinutes),
    media?.seasonCount
      ? t("discovery.panel.seasonCount", { count: media.seasonCount })
      : null,
    media?.studio?.trim() || null,
  ].filter((value): value is string => Boolean(value));

  const reasonKey = discoveryTopReasonKey(subject.topReason ?? null);
  const matchedTitles = (detail?.matchedSubjectTitles ?? []).slice(0, 3);
  const collectionName = detail?.tmdbCollectionName?.trim() || null;
  const collectionTitle = t("discovery.panel.collectionFilms", {
    collection: collectionName ?? "",
  });
  const credits = media?.credits ?? [];
  const originalCast = titleCastOriginalCredits(credits);
  const hasCast =
    originalCast.length > 0 || titleCastDubLanguages(credits).length > 0;
  const trailer = pickDiscoveryTrailer(media?.trailers ?? []);
  const watchProviders = media?.watchProviders ?? [];
  const posterUrl = selectPosterVariantUrl(subject.posterUrl, "w250");
  const relatedTitle = t("title.contextMoreLikeThis");
  const trailerTitle = t("discovery.panel.trailer");
  const watchTitle = t("discovery.panel.whereToWatch");
  const castTitle = t("title.topBilledCast");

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
        className="min-h-0 flex-1 overflow-y-auto p-4 pb-[max(2rem,calc(1rem+env(safe-area-inset-bottom)))] max-sm:px-2 sm:p-5 sm:pb-5"
      >
        <div className="-mx-4 -mt-4 max-sm:-mx-2 sm:-mx-5 sm:-mt-5">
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
                src={posterUrl}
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
                  <span className="inline-flex h-6 items-center rounded-[7px] bg-[rgba(var(--scry-accent-rgb),0.15)] px-2.5 text-[11px] font-semibold text-[var(--scry-accent-text)]">
                    {statusLabel}
                  </span>
                ) : null}
                {certification ? (
                  <span className="inline-flex h-6 max-w-[8rem] items-center truncate rounded-[5px] border border-[var(--scry-border2)] px-1.5 text-[11px] font-bold tracking-wide text-[var(--scry-ink2)] dark:border-white/25 dark:text-[#e6ebf7]">
                    {certification}
                  </span>
                ) : null}
                {mutedFacts.map((fact, index) => (
                  <span
                    key={`${index}-${fact}`}
                    className="text-[12px] font-medium leading-6 text-[var(--scry-muted2)]"
                  >
                    {fact}
                  </span>
                ))}
                {mediaPart.state === "loading" ? (
                  <Skeleton
                    aria-hidden="true"
                    className="h-6 w-36 rounded-[7px] bg-white/[0.06]"
                  />
                ) : null}
              </div>
              {genreLabels.length > 0 ? (
                <div className="mt-3 flex flex-wrap gap-1.5">
                  {genreLabels.map((genre) => (
                    <span
                      key={genre}
                      className="inline-flex h-6 max-w-[9.5rem] items-center rounded-[7px] border border-[var(--scry-border2)] bg-[var(--scry-soft)] px-2.5 text-[11px] font-semibold text-[var(--scry-ink2)] dark:border-white/10 dark:bg-white/[0.06] dark:text-[#cfd7ee]"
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
              {detailPart.state === "loading" ? (
                <Skeleton
                  aria-busy="true"
                  aria-label={t("label.loading")}
                  className="mt-3 h-[6.25rem] rounded-[8px] bg-white/[0.06]"
                />
              ) : detailPart.state === "failed" ? (
                <div className="mt-3">
                  <PanelFailure
                    message={t("discovery.panel.detailFailed")}
                    onRetry={retryDetail}
                  />
                </div>
              ) : (
                <p className="mt-3 whitespace-pre-line text-[12.5px] leading-5 text-[var(--scry-muted)] dark:text-[#b7c0dd]">
                  {detail?.overview?.trim() ||
                    t("title.descriptionUnavailable")}
                </p>
              )}
              {hasExternalLinks ? (
                <div className="mt-auto flex flex-wrap items-center gap-2 pt-3 [&_a]:h-8 [&_a]:rounded-[8px] [&_a]:border-[var(--scry-border2)] [&_a]:bg-[var(--scry-soft)] [&_a]:px-2.5 [&_a]:py-1 [&_a]:text-[11px] [&_a]:text-[var(--scry-ink2)] [&_a:hover]:bg-[var(--scry-hover)] [&_img]:h-4 [&_img]:w-4 [&_span]:text-[var(--scry-ink2)] dark:[&_a]:border-white/10 dark:[&_a]:bg-white/[0.07] dark:[&_a]:text-[#dbe4fb] dark:[&_a:hover]:bg-white/[0.12] dark:[&_span]:text-[#dbe4fb]">
                  <ImdbExternalLink imdbId={externalId("imdb")} />
                  {movie ? (
                    <TvdbMovieExternalLink
                      tvdbId={externalId("tvdb")}
                      slug={media?.slug}
                    />
                  ) : (
                    <TvdbSeriesExternalLink
                      tvdbId={externalId("tvdb")}
                      slug={media?.slug}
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
          {mediaPart.state === "failed" ? (
            <PanelSection icon={Film} title={trailerTitle}>
              <PanelFailure
                message={t("discovery.panel.mediaFailed")}
                onRetry={retryMedia}
              />
            </PanelSection>
          ) : (
            <>
              {/* Side by side where the panel has room, whatever the page's
                  own width is. */}
              <div className="@container">
                <div className="grid gap-3 @[34rem]:grid-cols-[minmax(0,1.6fr)_minmax(0,1fr)] [&>*]:min-w-0">
                  {trailer ? (
                    <TitleTrailerPlayer
                      key={`${subject.targetKey} ${trailer.site} ${trailer.key} ${trailer.url}`}
                      trailer={trailer}
                      titleName={name}
                      imageUrl={detail?.backgroundUrl ?? posterUrl ?? null}
                    />
                  ) : (
                    <PanelSection icon={Film} title={trailerTitle}>
                      {mediaPart.state === "loading" ? (
                        <Skeleton
                          aria-busy="true"
                          aria-label={trailerTitle}
                          className="aspect-video w-full rounded-[10px] bg-white/[0.06]"
                        />
                      ) : (
                        <PanelNote>{t("discovery.panel.noTrailer")}</PanelNote>
                      )}
                    </PanelSection>
                  )}
                  <PanelSection icon={Tv} title={watchTitle}>
                    {mediaPart.state === "loading" ? (
                      <div
                        aria-busy="true"
                        aria-label={watchTitle}
                        className="space-y-2"
                      >
                        <Skeleton className="h-7 w-4/5 rounded-[8px] bg-white/[0.06]" />
                        <Skeleton className="h-7 w-3/5 rounded-[8px] bg-white/[0.06]" />
                      </div>
                    ) : watchProviders.length > 0 ? (
                      <WatchOffers providers={watchProviders} />
                    ) : (
                      <PanelNote>
                        {t("discovery.panel.noWatchOffers")}
                      </PanelNote>
                    )}
                  </PanelSection>
                </div>
              </div>
              {mediaPart.state === "loading" ? (
                <LoadingStrip icon={Users} title={castTitle} />
              ) : hasCast ? (
                <HorizontalRailScrollGroup>
                  <TitleCastStrip credits={originalCast} />
                  <TitleDubCastStrip credits={credits} />
                </HorizontalRailScrollGroup>
              ) : (
                <PanelSection icon={Users} title={castTitle}>
                  <PanelNote>{t("discovery.panel.noCast")}</PanelNote>
                </PanelSection>
              )}
            </>
          )}
          {!collectionName ? null : collection.state === "loading" ? (
            <LoadingStrip icon={Layers} title={collectionTitle} />
          ) : collection.state === "failed" ? (
            <PanelSection icon={Layers} title={collectionTitle}>
              <PanelFailure
                message={t("discovery.panel.collectionFilmsFailed")}
                onRetry={retryCollection}
              />
            </PanelSection>
          ) : collection.state === "ready" ? (
            <TitleMoreLikeThisStrip
              title={collectionTitle}
              icon={Layers}
              items={collection.value}
              fallbackYearLabel=""
              canAddItem={canAddRelated}
              canRequestItem={canRequestRelated}
              onAction={onRelatedAction}
              onOpenItem={onOpenRelated}
            />
          ) : null}
          {related.state === "loading" ? (
            <LoadingStrip icon={Sparkles} title={relatedTitle} />
          ) : related.state === "failed" ? (
            <PanelSection icon={Sparkles} title={relatedTitle}>
              <PanelFailure
                message={t("discovery.panel.relatedFailed")}
                onRetry={retryRelated}
              />
            </PanelSection>
          ) : related.value.length === 0 ? (
            <PanelSection icon={Sparkles} title={relatedTitle}>
              <PanelNote>{t("discovery.panel.noRelated")}</PanelNote>
            </PanelSection>
          ) : (
            <TitleMoreLikeThisStrip
              items={related.value}
              fallbackYearLabel=""
              canAddItem={canAddRelated}
              canRequestItem={canRequestRelated}
              onAction={onRelatedAction}
              onOpenItem={onOpenRelated}
            />
          )}
        </div>
      </div>
    </aside>
  );
}
