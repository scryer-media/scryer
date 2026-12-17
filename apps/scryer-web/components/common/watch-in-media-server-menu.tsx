import { publicAssetUrl } from "@/lib/runtime-config";
import type { SyntheticEvent } from "react";

import { IconButton } from "@/components/ui/icon-button";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { useTranslate } from "@/lib/context/translate-context";
import { cn } from "@/lib/utils";
import { selectorId } from "@/lib/utils/dom-ids";

export type MediaServerPlaybackLink = {
  connectionId: string;
  displayName: string;
  provider: "JELLYFIN" | "PLEX" | "EMBY";
  href: string;
};

const providerIconSrc: Record<MediaServerPlaybackLink["provider"], string> = {
  JELLYFIN: publicAssetUrl("/auth-providers/jellyfin.svg"),
  PLEX: publicAssetUrl("/auth-providers/plex.svg"),
  EMBY: publicAssetUrl("/auth-providers/emby.svg"),
};

const providerLabel: Record<MediaServerPlaybackLink["provider"], string> = {
  JELLYFIN: "Jellyfin / Silo",
  PLEX: "Plex",
  EMBY: "Emby",
};

/** Direct provider links for a title or episode that passed playback authorization. */
export function WatchInMediaServerMenu({
  links,
  className,
  compact = false,
  showLabel = false,
  idScope,
}: {
  links?: MediaServerPlaybackLink[] | null;
  className?: string;
  compact?: boolean;
  showLabel?: boolean;
  /** Names the title or episode the links belong to, so each link gets an element id. */
  idScope?: string;
}) {
  const t = useTranslate();
  if (!links || links.length === 0) return null;

  const linkId = (connectionId: string) =>
    idScope
      ? selectorId("watch-in-media-server", idScope, connectionId)
      : undefined;
  const stopParentNavigation = (event: SyntheticEvent) => {
    event.stopPropagation();
  };
  const openPlaybackLink = (connectionId: string) => {
    const link = links.find(
      (candidate) => candidate.connectionId === connectionId,
    );
    if (!link) return;
    window.open(link.href, "_blank", "noopener,noreferrer");
  };

  if (links.length > 1) {
    return (
      <div
        role="group"
        aria-label={t("label.watchIn")}
        className={cn("flex items-center", className)}
      >
        <Select value="" onValueChange={openPlaybackLink}>
          <SelectTrigger
            size="sm"
            chrome="toolbar"
            aria-label={t("label.watchIn")}
            className="h-8 shrink-0 gap-1.5 border-[var(--scry-border2)] bg-[var(--scry-inset)] px-2.5 text-[11px] font-semibold text-[var(--scry-ink2)]"
            onClick={stopParentNavigation}
            onPointerDown={stopParentNavigation}
          >
            <SelectValue placeholder={`${t("label.watchIn")}…`} />
          </SelectTrigger>
          <SelectContent
            position="popper"
            align="end"
            className="min-w-[12rem]"
          >
            {links.map((link) => {
              const provider = providerLabel[link.provider];
              return (
                <SelectItem
                  key={link.connectionId}
                  id={linkId(link.connectionId)}
                  value={link.connectionId}
                >
                  <span className="flex min-w-0 items-center gap-2">
                    <img
                      src={providerIconSrc[link.provider]}
                      alt=""
                      aria-hidden="true"
                      className="h-4 w-4 shrink-0 object-contain"
                    />
                    <span className="truncate">
                      {provider} — {link.displayName}
                    </span>
                  </span>
                </SelectItem>
              );
            })}
          </SelectContent>
        </Select>
      </div>
    );
  }

  return (
    <div
      role="group"
      aria-label={t("label.watchIn")}
      className={cn("flex flex-wrap items-center gap-1.5", className)}
    >
      {links.map((link) => {
        const provider = providerLabel[link.provider];
        const label = `${t("label.watchIn")} ${provider} — ${link.displayName}`;

        return (
          <IconButton
            key={link.connectionId}
            asChild
            label={label}
            tooltipSide="top"
            appearance={compact ? "ghost" : "boxed"}
            className={cn(
              "shrink-0 rounded-[9px] [&_img]:transition-transform [&:hover_img]:scale-105",
              showLabel
                ? "h-8 w-auto gap-2 px-2.5 text-[11px] font-semibold text-[var(--scry-ink2)]"
                : compact
                  ? "h-7 w-7"
                  : "h-9 w-9",
            )}
          >
            <a
              id={linkId(link.connectionId)}
              href={link.href}
              target="_blank"
              rel="noopener noreferrer"
              onClick={stopParentNavigation}
              onPointerDown={stopParentNavigation}
            >
              <img
                src={providerIconSrc[link.provider]}
                alt=""
                aria-hidden="true"
                className={cn(
                  "object-contain",
                  compact ? "h-4 w-4" : "h-[19px] w-[19px]",
                )}
              />
              {showLabel ? (
                <span className="max-w-[9rem] truncate">
                  {t("label.watchIn")} {link.displayName}
                </span>
              ) : null}
            </a>
          </IconButton>
        );
      })}
    </div>
  );
}
