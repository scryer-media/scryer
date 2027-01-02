import * as React from "react";
import {
  ChevronDown,
  ChevronRight,
  Copy,
  Eye,
  EyeOff,
  Film,
  Search,
  Zap,
} from "lucide-react";
import { SearchResultBuckets } from "@/components/common/release-search-results";
import { InteractiveSearchDialog } from "@/components/common/interactive-search-dialog";
import { TitleSearchDownloadClientNotice } from "@/components/common/title-search-download-client-notice";
import { ITEM_MENU_HOLD_CLASS } from "@/components/ui/item-menu";
import { useTranslate } from "@/lib/context/translate-context";
import type { Release } from "@/lib/types";
import { cn } from "@/lib/utils";
import { releaseSupportsAdditionalFileQueue } from "@/lib/utils/release-queue-scope";
import {
  seriesOverviewSeriesMovieAutoSearchId,
  seriesOverviewSeriesMovieInteractiveSearchId,
  seriesOverviewSeriesMovieRowId,
  selectorId,
} from "@/lib/utils/dom-ids";
import type {
  EpisodeMediaFile,
  SeriesMovieLink,
} from "@/components/containers/series-overview-container";
import type { ExternalSubtitleRecord } from "@/lib/types/subtitles";
import { formatFileSize } from "./helpers";
import { MediaFilesOnDiskPanel } from "@/components/common/media-files-on-disk-panel";
import { TitleFilesOnDiskRail } from "@/components/common/title-files-on-disk-rail";
import { SeriesMoviePanel } from "./series-movie-panel";
import {
  EpisodeTableActionButton,
  EMPTY_EPISODE_FILES,
} from "./season-section-utils";
import { LoadingMark } from "@/components/common/loading-mark";
import {
  SAME_FILM_TITLES_SLOT,
  SameFilmNotice,
} from "@/components/common/same-film-notice";
import type { SameFilmPlace } from "@/lib/utils/same-film";
import { FilmFileLinkControl } from "@/components/common/film-file-link-control";
import type { SameFilmPairing } from "@/lib/types/titles";
import {
  joinMenuGroups,
  openMenuEntries,
  seriesMenuItemKey,
  useRegisterSeriesItemMenu,
  type RegisterSeriesItemMenu,
} from "./series-item-menu";

export type SeriesMovieTimelineContentProps = {
  link: SeriesMovieLink;
  expanded: boolean;
  onToggle: () => void;
  mediaFilesByEpisode: Record<string, EpisodeMediaFile[]>;
  mediaFilesBySeriesMovieLink: Record<string, EpisodeMediaFile[]>;
  subtitleDownloads?: ExternalSubtitleRecord[];
  /** Library the series' media files belong to; gates subtitle controls. */
  libraryId: string | null;
  onRefreshSubtitles?: () => Promise<void> | void;
  onLoadSeriesMovieDetail?: (link: SeriesMovieLink) => Promise<void> | void;
  seriesMovieSearchResultsByLink: Record<string, Release[]>;
  seriesMovieSearchLoadingByLink: Record<string, boolean>;
  seriesMovieSearchAttemptedByLink: Record<string, boolean>;
  searchBlockedBySeriesMovie: Record<string, boolean>;
  onRunSeriesMovieSearch?: (link: SeriesMovieLink) => void;
  onQueueFromSeriesMovieSearch?: (
    link: SeriesMovieLink,
    release: Release,
  ) => Promise<void> | void;
  onQueueAdditionalFromSeriesMovieSearch?: (
    link: SeriesMovieLink,
    release: Release,
  ) => Promise<void> | void;
  onAutoSearchSeriesMovie?: (link: SeriesMovieLink) => void;
  onSetSeriesMovieMonitored?: (
    seriesMovieLinkId: string,
    monitored: boolean,
  ) => Promise<void>;
  /// Reloads the series detail after a series-movie tag save. Present only when
  /// the viewer may manage this series' titles, which is what gates the picker.
  onSeriesMovieTagsChanged?: () => Promise<void> | void;
  onDeleteFile?: (fileId: string) => void;
  onMakePrimaryFile?: (fileId: string) => Promise<void> | void;
  primaryMovieFileUpdatingId?: string | null;
  autoSearchSeriesMovieLoadingByLink: Record<string, boolean>;
  /** Movie titles that track the same film as this series movie. */
  sameFilmPlaces?: readonly SameFilmPlace[];
  /** Movie titles of the same film, with whether each shares this file. */
  sameFilmPairings?: readonly SameFilmPairing[];
  /** Reloads the series after a file is shared or stops being shared; present when the viewer manages it. */
  onFilmLinkChanged?: () => Promise<void> | void;
  /** Hands this row's menu to the screen, whose gesture opens it. */
  registerItemMenu?: RegisterSeriesItemMenu;
};

function SeriesMovieTimelineContent({
  link,
  mediaFilesByEpisode,
  mediaFilesBySeriesMovieLink,
  subtitleDownloads,
  libraryId,
  onRefreshSubtitles,
  onDeleteFile,
  onMakePrimaryFile,
  primaryMovieFileUpdatingId = null,
  onSeriesMovieTagsChanged,
  sameFilmPlaces = [],
  sameFilmPairings = [],
  onFilmLinkChanged,
}: SeriesMovieTimelineContentProps) {
  const t = useTranslate();
  const mediaFiles = getSeriesMovieMediaFiles(
    link,
    mediaFilesByEpisode,
    mediaFilesBySeriesMovieLink,
  );

  return (
    <div className="space-y-3">
      <SameFilmNotice
        places={sameFilmPlaces}
        sentence={t("title.sameFilmAsMovieTitle", {
          titles: SAME_FILM_TITLES_SLOT,
        })}
      />
      {sameFilmPairings.map((pairing) => (
        <FilmFileLinkControl
          key={`${pairing.seriesMovieLinkId}:${pairing.movieTitleId ?? ""}`}
          pairing={pairing}
          onChanged={onFilmLinkChanged}
        />
      ))}
      <SeriesMoviePanel
        link={link}
        hasFile={mediaFiles.length > 0}
        canManageTags={Boolean(onSeriesMovieTagsChanged)}
        onTagsChanged={onSeriesMovieTagsChanged}
        filesOnDisk={
          <TitleFilesOnDiskRail>
            <MediaFilesOnDiskPanel
              emptyMessage={t("title.noFilesTracked")}
              mediaFiles={mediaFiles}
              subtitleDownloads={subtitleDownloads}
              libraryId={libraryId}
              onRefreshSubtitles={onRefreshSubtitles}
              onDeleteFile={onDeleteFile}
              onMakePrimaryFile={onMakePrimaryFile}
              primaryFileUpdatingId={primaryMovieFileUpdatingId}
              showPrimaryRoleBadge
              fileRowIdPrefix="series-overview-series-movie-file"
              subtitleSearchIdPrefix="series-overview-series-movie-search-subtitles"
              deleteFileIdPrefix="series-overview-series-movie-delete-file"
              makePrimaryFileIdPrefix="series-overview-series-movie-make-primary-file"
              mediaInfoIdPrefix="series-overview-series-movie-file-info"
            />
          </TitleFilesOnDiskRail>
        }
      />
    </div>
  );
}

function SeriesMovieSearchResults({
  link,
  seriesMovieSearchResultsByLink,
  seriesMovieSearchLoadingByLink,
  seriesMovieSearchAttemptedByLink,
  searchBlockedBySeriesMovie,
  onQueueFromSeriesMovieSearch,
  onQueueAdditionalFromSeriesMovieSearch,
}: SeriesMovieTimelineContentProps) {
  const t = useTranslate();
  const searchBlockedForMovie = searchBlockedBySeriesMovie[link.id] === true;
  const searchLoading = seriesMovieSearchLoadingByLink[link.id] === true;
  const searchAttempted = seriesMovieSearchAttemptedByLink[link.id] === true;
  const searchResults = seriesMovieSearchResultsByLink[link.id];

  return (
    <>
      {searchBlockedForMovie ? <TitleSearchDownloadClientNotice /> : null}
      {!searchBlockedForMovie && searchLoading ? (
        <div className="flex flex-col items-center justify-center gap-4 py-16">
          <LoadingMark
            size="full"
            className="h-10 w-10 text-[var(--scry-accent-text)]"
          />
          <p className="text-lg text-muted-foreground">
            {t("label.searching")}
          </p>
        </div>
      ) : null}
      {!searchBlockedForMovie &&
      !searchLoading &&
      searchResults &&
      searchResults.length > 0 &&
      onQueueFromSeriesMovieSearch ? (
        <SearchResultBuckets
          titleId={link.seriesTitleId}
          ownedScope={{ seriesMovieLinkId: link.id }}
          results={searchResults}
          onQueue={(release) => onQueueFromSeriesMovieSearch(link, release)}
          onQueueAdditional={
            onQueueAdditionalFromSeriesMovieSearch
              ? (release) =>
                  onQueueAdditionalFromSeriesMovieSearch(link, release)
              : undefined
          }
          canQueueAdditional={(release) =>
            releaseSupportsAdditionalFileQueue(release, null)
          }
          requireCandidateToken
        />
      ) : null}
      {!searchBlockedForMovie &&
      !searchLoading &&
      searchAttempted &&
      (!searchResults || searchResults.length === 0) ? (
        <p className="text-xs text-muted-foreground">
          {t("title.noReleasesFound", { name: link.movie.title })}
        </p>
      ) : null}
    </>
  );
}

function mergeSeriesMovieMediaFiles(
  seriesMovieFiles: EpisodeMediaFile[],
  linkedEpisodeFiles: EpisodeMediaFile[],
) {
  const byId = new Map<string, EpisodeMediaFile>();
  for (const file of [...seriesMovieFiles, ...linkedEpisodeFiles]) {
    if (!byId.has(file.id)) {
      byId.set(file.id, file);
    }
  }
  return Array.from(byId.values());
}

function getSeriesMovieMediaFiles(
  link: SeriesMovieLink,
  mediaFilesByEpisode: Record<string, EpisodeMediaFile[]>,
  mediaFilesBySeriesMovieLink: Record<string, EpisodeMediaFile[]>,
) {
  const linkedEpisodeFiles = link.linkedEpisodeId
    ? (mediaFilesByEpisode[link.linkedEpisodeId] ?? EMPTY_EPISODE_FILES)
    : EMPTY_EPISODE_FILES;
  const seriesMovieFiles =
    mediaFilesBySeriesMovieLink[link.id] ?? EMPTY_EPISODE_FILES;
  return mergeSeriesMovieMediaFiles(seriesMovieFiles, linkedEpisodeFiles);
}

function getMediaFilesSizeLabel(mediaFiles: EpisodeMediaFile[]) {
  let matchedSizeBytes = 0;
  for (const file of mediaFiles) {
    const sizeBytes = file.sizeBytes;
    if (Number.isFinite(sizeBytes) && sizeBytes > 0) {
      matchedSizeBytes += sizeBytes;
    }
  }

  return matchedSizeBytes > 0 ? formatFileSize(matchedSizeBytes) : null;
}

export function SeriesMovieTimelineSection(
  props: SeriesMovieTimelineContentProps,
) {
  const {
    expanded,
    link,
    mediaFilesByEpisode,
    mediaFilesBySeriesMovieLink,
    onToggle,
    onLoadSeriesMovieDetail,
    onAutoSearchSeriesMovie,
    onRunSeriesMovieSearch,
    onSetSeriesMovieMonitored,
    registerItemMenu,
  } = props;
  const t = useTranslate();
  const Chevron = expanded ? ChevronDown : ChevronRight;
  const [seriesMovieToggling, setSeriesMovieToggling] = React.useState(false);
  const [searchOpen, setSearchOpen] = React.useState(false);
  const mediaFiles = getSeriesMovieMediaFiles(
    link,
    mediaFilesByEpisode,
    mediaFilesBySeriesMovieLink,
  );
  const sizeLabel = getMediaFilesSizeLabel(mediaFiles);
  const autoSearchLoading =
    props.autoSearchSeriesMovieLoadingByLink[link.id] === true;
  const searchLoading = props.seriesMovieSearchLoadingByLink[link.id] === true;

  const loadSeriesMovieDetail = React.useCallback(() => {
    void onLoadSeriesMovieDetail?.(link);
  }, [link, onLoadSeriesMovieDetail]);

  React.useEffect(() => {
    if (expanded) {
      loadSeriesMovieDetail();
    }
  }, [expanded, loadSeriesMovieDetail]);

  const handleToggleSeriesMovieMonitored = React.useCallback(() => {
    if (!onSetSeriesMovieMonitored) {
      return;
    }

    setSeriesMovieToggling(true);
    onSetSeriesMovieMonitored(link.id, !link.monitored).finally(() =>
      setSeriesMovieToggling(false),
    );
  }, [link.id, link.monitored, onSetSeriesMovieMonitored]);

  const handleAutoSearch = React.useCallback(() => {
    onAutoSearchSeriesMovie?.(link);
  }, [link, onAutoSearchSeriesMovie]);

  const handleInteractiveSearch = React.useCallback(() => {
    setSearchOpen(true);
    onRunSeriesMovieSearch?.(link);
  }, [link, onRunSeriesMovieSearch]);

  const headerId = selectorId("series-overview-series-movie-toggle", link.id);
  const menuItemKey = seriesMenuItemKey("series-movie", link.id);
  useRegisterSeriesItemMenu(registerItemMenu, menuItemKey, {
    name: link.movie.title,
    openerId: headerId,
    contents: () => ({
      heading: link.movie.title,
      entries: joinMenuGroups([
        openMenuEntries(t, expanded, onToggle),
        [
          {
            kind: "action",
            id: "monitor",
            label: t("title.seriesMovieMonitored"),
            icon: link.monitored ? Eye : EyeOff,
            disabled: !onSetSeriesMovieMonitored || seriesMovieToggling,
            onSelect: handleToggleSeriesMovieMonitored,
          },
          ...(onAutoSearchSeriesMovie
            ? [
                {
                  kind: "action",
                  id: "auto-search",
                  label: t("title.queueLatest"),
                  icon: Zap,
                  disabled: autoSearchLoading,
                  onSelect: handleAutoSearch,
                } as const,
              ]
            : []),
          ...(onRunSeriesMovieSearch
            ? [
                {
                  kind: "action",
                  id: "interactive-search",
                  label: t("title.searchReleasesAction"),
                  icon: Search,
                  disabled: searchLoading,
                  onSelect: handleInteractiveSearch,
                } as const,
              ]
            : []),
        ],
      ]),
    }),
  });

  return (
    <div
      id={seriesOverviewSeriesMovieRowId(link.id)}
      data-timeline-kind="series-movie"
      data-series-movie-link-id={link.id}
      data-expanded={expanded ? "true" : "false"}
      className="overflow-hidden rounded-lg border border-border bg-background/40"
    >
      <div
        id={headerId}
        data-series-menu-item={registerItemMenu ? menuItemKey : undefined}
        role="button"
        tabIndex={0}
        aria-expanded={expanded}
        onClick={onToggle}
        onKeyDown={(event) => {
          if (event.key === "Enter" || event.key === " ") {
            event.preventDefault();
            onToggle();
          }
        }}
        // The section clips to its rounded border, so the focus ring is drawn
        // inset and the header takes the section's corner radius, keeping the
        // ring whole at the corners.
        className={cn(
          "flex w-full cursor-pointer flex-wrap items-center justify-between gap-3 bg-card/60 px-4 py-2 text-left transition hover:bg-accent/80 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-[var(--scry-focus)]",
          expanded ? "rounded-t-[inherit]" : "rounded-[inherit]",
          registerItemMenu && ITEM_MENU_HOLD_CLASS,
        )}
      >
        <div className="flex min-w-0 items-center gap-2">
          <button
            type="button"
            disabled={!onSetSeriesMovieMonitored || seriesMovieToggling}
            aria-label={t("title.seriesMovieMonitored")}
            className={cn(
              "touch-target inline-flex size-6 shrink-0 items-center justify-center rounded transition-colors",
              seriesMovieToggling && "opacity-50",
              link.monitored
                ? "text-[var(--scry-success-text-soft)]"
                : "text-muted-foreground/60",
            )}
            onClick={(event) => {
              event.stopPropagation();
              handleToggleSeriesMovieMonitored();
            }}
          >
            {link.monitored ? (
              <Eye className="size-5" />
            ) : (
              <EyeOff className="size-5" />
            )}
          </button>
          <Chevron className="h-4 w-4 shrink-0 text-muted-foreground" />
          <Film className="h-4 w-4 shrink-0 text-muted-foreground" />
          <div className="flex min-w-0 items-center gap-1.5">
            <p className="truncate text-sm font-semibold text-foreground max-sm:whitespace-normal max-sm:[overflow-wrap:anywhere]">
              {link.movie.title}
            </p>
            {(props.sameFilmPlaces?.length ?? 0) > 0 ? (
              <span
                data-ui="same-film-marker"
                className="inline-flex shrink-0 text-muted-foreground"
                title={t("title.sameFilmMarker")}
              >
                <Copy className="h-3.5 w-3.5" aria-hidden="true" />
                <span className="sr-only">{t("title.sameFilmMarker")}</span>
              </span>
            ) : null}
          </div>
        </div>
        <div className="flex items-center gap-2">
          {sizeLabel ? (
            <span className="text-xs tabular-nums text-muted-foreground">
              {sizeLabel}
            </span>
          ) : null}
          <div className="flex items-center justify-end gap-2">
            {onAutoSearchSeriesMovie ? (
              <EpisodeTableActionButton
                id={seriesOverviewSeriesMovieAutoSearchId(link.id)}
                tone="auto"
                onClick={(event) => {
                  event.stopPropagation();
                  handleAutoSearch();
                }}
                disabled={autoSearchLoading}
                label={t("title.queueLatest")}
                tooltip={t("help.autoSearchTooltip")}
                showTitleAttribute={false}
              >
                {autoSearchLoading ? (
                  <LoadingMark className="h-4 w-4" />
                ) : (
                  <Zap className="h-4 w-4" />
                )}
              </EpisodeTableActionButton>
            ) : null}
            {onRunSeriesMovieSearch ? (
              <EpisodeTableActionButton
                id={seriesOverviewSeriesMovieInteractiveSearchId(link.id)}
                tone="search"
                onClick={(event) => {
                  event.stopPropagation();
                  handleInteractiveSearch();
                }}
                disabled={searchLoading}
                label={t("title.searchReleasesAction")}
                tooltip={t("help.interactiveSearchTooltip")}
                showTitleAttribute={false}
              >
                <Search className="h-4 w-4" />
              </EpisodeTableActionButton>
            ) : null}
          </div>
        </div>
      </div>
      {expanded ? (
        <div className="border-t border-border px-4 py-3">
          <SeriesMovieTimelineContent {...props} />
        </div>
      ) : null}
      <InteractiveSearchDialog
        id={selectorId("series-overview-series-movie-search-dialog", link.id)}
        open={searchOpen}
        onOpenChange={setSearchOpen}
        title={link.movie.title}
        description={t("label.interactiveSearch")}
      >
        <SeriesMovieSearchResults {...props} />
      </InteractiveSearchDialog>
    </div>
  );
}
