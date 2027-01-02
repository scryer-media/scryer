import * as React from "react";

import { ArtworkFallback } from "@/components/artwork-fallback";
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
  onMoveFileToQualityProfile,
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
  onMakePrimaryFile?: (
    fileId: string,
    episodeId?: string,
  ) => Promise<void> | void;
  onAssignFileToEpisode?: (fileId: string) => void;
  onMoveFileToQualityProfile?: (fileId: string) => void;
  primaryMovieFileUpdatingId?: string | null;
}) {
  const t = useTranslate();
  // A file holding several episodes takes its role per episode.
  const makePrimaryForEpisode = React.useCallback(
    (fileId: string) => onMakePrimaryFile?.(fileId, episode.id),
    [episode.id, onMakePrimaryFile],
  );
  const episodeImageUrl = selectMediaImageVariantUrl(episode.imageUrl, "w300");
  const episodeImageAlt = episodeDisplayTitle(episode, t);
  const [imageFailed, setImageFailed] = React.useState(false);
  React.useEffect(() => {
    setImageFailed(false);
  }, [episodeImageUrl]);
  const fallbackTone =
    facet.trim().toUpperCase() === "ANIME" ? "ANIME" : "SERIES";
  return (
    <div
      id={selectorId("series-overview-episode-details", episode.id)}
      className="space-y-3"
    >
      <div className="flex items-start gap-4 max-sm:flex-col max-sm:gap-3">
        <div className="flex w-40 shrink-0 flex-col items-start gap-2 max-sm:w-full sm:w-48">
          {episodeImageUrl && !imageFailed ? (
            <img
              id={selectorId("series-overview-episode-still", episode.id)}
              src={episodeImageUrl}
              alt={episodeImageAlt}
              loading="lazy"
              decoding="async"
              className="w-full rounded border border-border/70 bg-muted [image-rendering:smooth]"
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
          onMakePrimaryFile={
            onMakePrimaryFile ? makePrimaryForEpisode : undefined
          }
          onAssignFileToEpisode={onAssignFileToEpisode}
          onMoveFileToQualityProfile={onMoveFileToQualityProfile}
          primaryFileUpdatingId={primaryMovieFileUpdatingId}
          showPrimaryRoleBadge
          fileRowIdPrefix="series-overview-episode-media-file"
          filePathIdPrefix="series-overview-episode-media-file-path"
          roleIdPrefix="series-overview-episode-media-file-role"
          subtitleSearchIdPrefix="series-overview-episode-search-subtitles"
          deleteFileIdPrefix="series-overview-episode-delete-file"
          makePrimaryFileIdPrefix="series-overview-episode-make-primary-file"
          assignFileIdPrefix="series-overview-episode-assign-file"
          moveQualityProfileIdPrefix="series-overview-episode-move-quality-profile"
          mediaInfoIdPrefix="series-overview-episode-media-file-info"
        />
      </TitleFilesOnDiskRail>
    </div>
  );
}
