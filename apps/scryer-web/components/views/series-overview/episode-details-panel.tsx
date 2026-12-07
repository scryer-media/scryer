import * as React from "react";

import { ArtworkFallback } from "@/components/artwork-fallback";
import {
  PosterCountdownNote,
  countdownLayerUrl,
  usePosterCountdownDaysLeft,
  useShownPosterCountdown,
} from "@/components/title-poster-slot";
import { posterCountdownKey } from "@/lib/utils/poster-countdown-refresh";
import { useTranslate } from "@/lib/context/translate-context";
import type {
  CollectionEpisode,
  EpisodeMediaFile,
} from "@/components/containers/series-overview-container";
import { MediaFilesOnDiskPanel } from "@/components/common/media-files-on-disk-panel";
import { TitleFilesOnDiskRail } from "@/components/common/title-files-on-disk-rail";
import { WatchInMediaServerMenu } from "@/components/common/watch-in-media-server-menu";
import type { ExternalSubtitleRecord } from "@/lib/types/subtitles";
import { selectorId } from "@/lib/utils/dom-ids";
import { selectMediaImageVariantUrl } from "@/lib/utils/poster-images";
import { episodeDisplayTitle } from "./helpers";

export function EpisodeDetailsPanel({
  episode,
  facet,
  mediaFiles,
  subtitleDownloads = [],
  libraryId,
  onRefreshSubtitles,
  onDeleteFile,
  onMakePrimaryFile,
  onAssignFileToEpisode,
  primaryMovieFileUpdatingId = null,
}: {
  episode: CollectionEpisode;
  facet: string;
  mediaFiles: EpisodeMediaFile[];
  subtitleDownloads?: ExternalSubtitleRecord[];
  /** Library the episode's media files belong to; gates subtitle controls. */
  libraryId: string | null;
  onRefreshSubtitles?: () => Promise<void> | void;
  onDeleteFile?: (fileId: string) => void;
  onMakePrimaryFile?: (fileId: string) => Promise<void> | void;
  onAssignFileToEpisode?: (fileId: string) => void;
  primaryMovieFileUpdatingId?: string | null;
}) {
  const t = useTranslate();
  const episodeImageUrl = selectMediaImageVariantUrl(episode.imageUrl, "w300");
  const episodeImageAlt = episodeDisplayTitle(episode, t);
  const [imageFailed, setImageFailed] = React.useState(false);
  // The still's own shape: the countdown is drawn for it as it is pushed.
  const [imageSize, setImageSize] = React.useState<{
    width: number;
    height: number;
  } | null>(null);
  React.useEffect(() => {
    setImageFailed(false);
    setImageSize(null);
  }, [episodeImageUrl]);
  const fallbackTone =
    facet.trim().toUpperCase() === "ANIME" ? "ANIME" : "SERIES";
  const countdown = useShownPosterCountdown(
    posterCountdownKey("episode", episode.id),
    episode.posterCountdown,
  );
  const days = usePosterCountdownDaysLeft(countdown);
  const showsStill = Boolean(episodeImageUrl) && !imageFailed;
  // A card without a still is drawn 16:9, as the fallback is.
  const layerSize = showsStill ? imageSize : { width: 1920, height: 1080 };
  const layerUrl =
    countdown && days !== null && layerSize
      ? countdownLayerUrl(
          "landscape",
          countdown,
          days,
          layerSize.width,
          layerSize.height,
        )
      : null;
  const [layerFailed, setLayerFailed] = React.useState(false);
  React.useEffect(() => {
    setLayerFailed(false);
  }, [layerUrl]);
  return (
    <div
      id={selectorId("series-overview-episode-details", episode.id)}
      className="space-y-3"
    >
      <div className="flex items-start gap-4">
        <div className="flex w-40 shrink-0 flex-col items-start gap-2 sm:w-48">
          <div className="relative w-full overflow-hidden rounded">
            {showsStill && episodeImageUrl ? (
              <img
                id={selectorId("series-overview-episode-still", episode.id)}
                src={episodeImageUrl}
                alt={episodeImageAlt}
                loading="lazy"
                decoding="async"
                className="block w-full rounded border border-border/70 bg-muted [image-rendering:smooth]"
                onLoad={(event) => {
                  const { naturalWidth, naturalHeight } = event.currentTarget;
                  if (naturalWidth > 0 && naturalHeight > 0) {
                    setImageSize({
                      width: naturalWidth,
                      height: naturalHeight,
                    });
                  }
                }}
                onError={() => setImageFailed(true)}
              />
            ) : (
              <ArtworkFallback
                className="aspect-video w-full rounded border border-border/70"
                ariaLabel={episodeImageAlt}
                emptyLabel={t("label.noArt")}
                title={episodeImageAlt}
                tone={fallbackTone}
                showText={false}
              />
            )}
            {layerUrl && !layerFailed ? (
              <img
                src={layerUrl}
                alt=""
                aria-hidden="true"
                decoding="async"
                // Inside the still's 1px border, over the image itself.
                className="pointer-events-none absolute top-px left-px h-[calc(100%-2px)] w-[calc(100%-2px)] rounded"
                onError={() => setLayerFailed(true)}
              />
            ) : null}
            {days === null ? null : <PosterCountdownNote days={days} />}
          </div>
          <WatchInMediaServerMenu
            links={episode.playbackLinks}
            idScope={episode.id}
            showLabel
            className="w-full justify-start"
          />
        </div>
        {episode.overview ? (
          <div className="min-w-0 flex-1">
            <p className="mb-1 text-xs font-medium text-muted-foreground">
              {t("episode.overview")}
            </p>
            <p className="text-sm leading-relaxed text-muted-foreground">
              {episode.overview}
            </p>
          </div>
        ) : null}
      </div>
      <TitleFilesOnDiskRail>
        <MediaFilesOnDiskPanel<EpisodeMediaFile>
          emptyMessage={t("title.noFilesTracked")}
          emptyHint={t("title.noFilesTrackedHint")}
          mediaFiles={mediaFiles}
          subtitleDownloads={subtitleDownloads}
          libraryId={libraryId}
          onRefreshSubtitles={onRefreshSubtitles}
          onDeleteFile={onDeleteFile}
          onMakePrimaryFile={onMakePrimaryFile}
          onAssignFileToEpisode={onAssignFileToEpisode}
          primaryFileUpdatingId={primaryMovieFileUpdatingId}
          showPrimaryRoleBadge
          fileRowIdPrefix="series-overview-episode-media-file"
          filePathIdPrefix="series-overview-episode-media-file-path"
          roleIdPrefix="series-overview-episode-media-file-role"
          subtitleSearchIdPrefix="series-overview-episode-search-subtitles"
          deleteFileIdPrefix="series-overview-episode-delete-file"
          makePrimaryFileIdPrefix="series-overview-episode-make-primary-file"
          assignFileIdPrefix="series-overview-episode-assign-file"
          mediaInfoIdPrefix="series-overview-episode-media-file-info"
        />
      </TitleFilesOnDiskRail>
    </div>
  );
}
