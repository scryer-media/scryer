import type { ComponentPropsWithoutRef, ReactNode } from "react";
import { Check, Clock, ShieldX, X, type LucideIcon } from "lucide-react";

import { TitlePosterSlot } from "@/components/title-poster-slot";
import { useTranslate } from "@/lib/context/translate-context";
import type { MediaRequestRecord } from "@/lib/types/titles";
import { cn } from "@/lib/utils";
import {
  selectBackdropVariantUrl,
  selectPosterVariantUrl,
} from "@/lib/utils/poster-images";
import { PANEL_CLASS } from "@/lib/utils/panel-styles";

type QueueCardProps = ComponentPropsWithoutRef<"article"> & {
  title: string;
  poster?: string | null;
  background?: string | null;
};

export function RequestQueueCard({
  title,
  poster,
  background,
  className,
  children,
  ...article
}: QueueCardProps) {
  const t = useTranslate();
  const posterUrl = selectPosterVariantUrl(poster, "w250");
  const backgroundArtUrl =
    selectBackdropVariantUrl(background, "w1280") ?? posterUrl;

  return (
    <article {...article} className={cn(PANEL_CLASS, "relative", className)}>
      {backgroundArtUrl ? (
        <div
          aria-hidden="true"
          className="absolute inset-0 bg-cover bg-center opacity-60"
          style={{ backgroundImage: `url(${backgroundArtUrl})` }}
        />
      ) : null}
      <div
        aria-hidden="true"
        className="absolute inset-0 bg-[linear-gradient(90deg,var(--scry-surf)_0%,rgba(7,11,24,0.84)_38%,rgba(7,11,24,0.52)_100%)]"
      />
      <div
        aria-hidden="true"
        className="absolute inset-0 bg-[linear-gradient(0deg,rgba(4,7,16,0.76)_0%,rgba(4,7,16,0.22)_58%,rgba(255,255,255,0.04)_100%)]"
      />
      <div className="relative z-10 flex flex-col sm:flex-row">
        {/* On phones the poster is a thumbnail beside the heading block. */}
        <div className="flex w-full shrink-0 items-center justify-center p-4 max-sm:absolute max-sm:start-3 max-sm:top-3 max-sm:w-auto max-sm:p-0 sm:w-[236px] sm:pr-0">
          <div className="aspect-[2/3] w-[200px] shrink-0 max-sm:w-20 overflow-hidden rounded-[9px] border border-[#2a3556] bg-[var(--scry-inset)] shadow-[0_8px_22px_rgba(0,0,0,0.5)]">
            <TitlePosterSlot
              src={posterUrl}
              // A row's artwork is settled: none is on its way to wait for.
              metadataFetchedAt=""
              alt={t("media.posterAlt", { name: title })}
              className="h-full w-full object-cover"
              placeholderClassName="flex h-full w-full items-center justify-center text-xs text-[var(--scry-muted3)]"
              emptyLabel={t("label.noArt")}
              fallbackTitle={title}
              loading="lazy"
            />
          </div>
        </div>
        <div className="flex min-w-0 flex-1 flex-col gap-4 p-4 max-sm:gap-3 max-sm:p-3 max-sm:[&>:first-child]:min-h-[120px] max-sm:[&>:first-child]:ps-[92px] sm:p-5">
          {children}
        </div>
      </div>
    </article>
  );
}

const statusPresentation = {
  PENDING: {
    label: "requests.status.pending",
    Icon: Clock,
    tone: "border-[var(--scry-warning-border)] bg-[var(--scry-warning-bg)] text-[var(--scry-warning-text)]",
  },
  APPROVED: {
    label: "requests.status.approved",
    Icon: Check,
    tone: "border-[var(--scry-success-border)] bg-[var(--scry-success-bg)] text-[var(--scry-success-text)]",
  },
  REJECTED: {
    label: "requests.status.dismissed",
    Icon: X,
    tone: "border-[var(--scry-danger-border)] bg-[var(--scry-danger-bg)] text-[var(--scry-danger-text)]",
  },
  CANCELED: {
    label: "requests.status.canceled",
    Icon: ShieldX,
    tone: "border-border bg-background text-muted-foreground",
  },
} satisfies Record<
  MediaRequestRecord["status"],
  { label: string; Icon: LucideIcon; tone: string }
>;

export function RequestQueueStatus({
  status,
  id,
  labelKey,
}: {
  status: MediaRequestRecord["status"];
  id?: string;
  /** Replaces the status's own label. */
  labelKey?: string;
}) {
  const t = useTranslate();
  // A newer server can send a status this build lacks: it shows as sent.
  const presentation = Object.hasOwn(statusPresentation, status)
    ? statusPresentation[status]
    : null;
  const { Icon, tone } = presentation ?? statusPresentation.CANCELED;
  return (
    <span
      id={id}
      data-request-status={status}
      className={cn(
        "inline-flex items-center gap-1.5 rounded-[7px] border px-2 py-1 text-[11px] font-bold uppercase",
        tone,
      )}
    >
      <Icon className="h-3 w-3" aria-hidden="true" />
      {labelKey ? t(labelKey) : presentation ? t(presentation.label) : status}
    </span>
  );
}

export function RequestQueueFacts({ children }: { children: ReactNode }) {
  return (
    <div className="grid grid-cols-2 gap-2 text-xs text-[var(--scry-muted3)] xl:grid-cols-4">
      {children}
    </div>
  );
}

export function RequestQueueFact({
  icon: Icon,
  label,
  children,
}: {
  icon: LucideIcon;
  label: string;
  children: ReactNode;
}) {
  return (
    <div className="min-w-0 rounded-[10px] border border-[var(--scry-border3)] bg-[var(--scry-inset)] px-3 py-2">
      <div className="mb-1 flex items-center gap-1.5 text-[var(--scry-faint)]">
        <Icon className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />
        {label}
      </div>
      <div className="break-words text-[var(--scry-ink2)] max-sm:[overflow-wrap:anywhere]">
        {children}
      </div>
    </div>
  );
}
