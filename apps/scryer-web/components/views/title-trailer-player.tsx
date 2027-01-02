import * as React from "react";
import { ExternalLink, Film, Play } from "lucide-react";

import { Button } from "@/components/ui/button";
import {
  TitleWorkspaceSectionCard,
  TitleWorkspaceSectionHeader,
} from "@/components/views/media-content/title-workspace-primitives";
import { useTranslate } from "@/lib/context/translate-context";
import {
  TRAILER_PLAYER_SANDBOX,
  trailerEmbedUrl,
  trailerLinkUrl,
  type TitleTrailer,
} from "@/lib/utils/discovery-trailer";

type Props = {
  trailer: TitleTrailer;
  /** The title the trailer is for. */
  titleName: string;
  /** The title's own artwork, shown until the trailer is played. */
  imageUrl: string | null;
};

/** Takes the focus the play button had, so the keyboard stays in the player. */
function focusPlayer(player: HTMLIFrameElement | null) {
  player?.focus();
}

/**
 * A title's trailer. Nothing is asked of the video's site until play is
 * pressed: the picture is the title's own. A video whose site has no player
 * here is a link instead. Give it a `key` of the title and the trailer, so that
 * moving to another title takes the player away and stops it.
 */
export function TitleTrailerPlayer({ trailer, titleName, imageUrl }: Props) {
  const t = useTranslate();
  const [playing, setPlaying] = React.useState(false);
  const embedUrl = trailerEmbedUrl(trailer);
  const linkUrl = trailerLinkUrl(trailer);
  const heading = t("discovery.panel.trailer");

  return (
    <TitleWorkspaceSectionCard className="rounded-[14px] bg-[var(--scry-surf)]">
      <TitleWorkspaceSectionHeader
        icon={Film}
        title={heading}
        action={
          embedUrl && linkUrl ? (
            <Button asChild size="xs" variant="ghost">
              <a href={linkUrl} target="_blank" rel="noreferrer noopener">
                <ExternalLink />
                {t("discovery.panel.openTrailer")}
              </a>
            </Button>
          ) : undefined
        }
      />
      {embedUrl ? (
        <div className="relative aspect-video w-full overflow-hidden rounded-[10px] bg-black">
          {playing ? (
            <iframe
              ref={focusPlayer}
              src={embedUrl}
              title={`${heading}: ${trailer.name ?? titleName}`}
              className="absolute inset-0 h-full w-full border-0"
              sandbox={TRAILER_PLAYER_SANDBOX}
              allow="autoplay; encrypted-media; fullscreen; picture-in-picture"
              allowFullScreen
              // Pages are served with no referrer at all, and a player that is
              // not told which site it is on refuses to play. The origin alone
              // is enough for it.
              referrerPolicy="strict-origin-when-cross-origin"
            />
          ) : (
            <button
              type="button"
              aria-label={t("discovery.panel.playTrailer", {
                title: titleName,
              })}
              onClick={() => setPlaying(true)}
              className="group absolute inset-0 flex items-center justify-center focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-[var(--scry-focus)]"
            >
              {imageUrl ? (
                <img
                  src={imageUrl}
                  alt=""
                  className="absolute inset-0 h-full w-full object-cover opacity-70 transition group-hover:opacity-85"
                  loading="lazy"
                  decoding="async"
                />
              ) : null}
              <span className="relative flex size-14 items-center justify-center rounded-full bg-[var(--scry-accent)] text-primary-foreground shadow-[0_4px_18px_rgba(0,0,0,0.5)] transition group-hover:scale-105">
                <Play className="ml-0.5 size-6 fill-current" />
              </span>
            </button>
          )}
        </div>
      ) : linkUrl ? (
        <Button asChild variant="outline">
          <a href={linkUrl} target="_blank" rel="noreferrer noopener">
            <ExternalLink />
            {t("discovery.panel.watchTrailer")}
          </a>
        </Button>
      ) : null}
    </TitleWorkspaceSectionCard>
  );
}
