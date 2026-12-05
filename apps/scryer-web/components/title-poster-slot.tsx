import * as React from "react";
import type { ComponentProps } from "react";

import { ArtworkFallback } from "@/components/artwork-fallback";
import type { Translate } from "@/components/root/types";
import { TitlePoster } from "@/components/title-poster";
import { useTranslate } from "@/lib/context/translate-context";
import { buildAppUrl } from "@/lib/runtime-config";
import type { ArtworkFallbackTone } from "@/lib/utils/artwork-fallback";
import {
  nextPosterCountdownRollover,
  type PosterCountdown,
  posterCountdownClock,
  posterCountdownDaysLeft,
  shownPosterCountdown,
  watchPosterCountdownRollover,
} from "@/lib/utils/poster-countdown";
import {
  refreshedPosterCountdown,
  subscribeRefreshedPosterCountdowns,
} from "@/lib/utils/poster-countdown-refresh";

const HYDRATION_POSTER_GRACE_MS = 5 * 60 * 1000;

type TitlePosterSlotProps = Omit<ComponentProps<"img">, "src"> & {
  src?: string | null;
  metadataFetchedAt?: string | null;
  createdAt?: string | null;
  emptyLabel: string;
  placeholderClassName?: string;
  fallbackTitle?: string | null;
  fallbackSubtitle?: string | number | null;
  fallbackTone?: ArtworkFallbackTone | null;
  fallbackShowText?: boolean;
  /**
   * The title's lifecycle deletion countdown. When set, the poster is the
   * dated copy a media server is sent, countdown and all.
   */
  countdown?: PosterCountdown | null;
  /**
   * The title's key among countdowns read again since the page loaded (see
   * `usePosterCountdownRefresh`). A countdown read again replaces
   * `countdown`, and can date a title the page loaded undated.
   */
  countdownKey?: string;
};

// Read out for the countdown the poster image itself shows.
const COUNTDOWN_KEYS = {
  today: "media.posterCountdown.leavingToday",
  tomorrow: "media.posterCountdown.leavingTomorrow",
  inDays: "media.posterCountdown.leavingInDays",
} as const;

/** The countdown in words, for those who cannot see the image. */
export function posterCountdownText(t: Translate, days: number): string {
  return days === 0
    ? t(COUNTDOWN_KEYS.today)
    : days === 1
      ? t(COUNTDOWN_KEYS.tomorrow)
      : t(COUNTDOWN_KEYS.inDays, { count: days });
}

/**
 * The image route's dated poster: the copy a media server is sent, drawn by
 * the overlay renderer. The day count in the URL makes a new day a new image.
 */
export function datedPosterUrl(
  src: string,
  countdown: PosterCountdown,
  days: number,
): string {
  const separator = src.includes("?") ? "&" : "?";
  return `${src}${separator}countdown=${encodeURIComponent(
    `${countdown.dueDate}.${days}`,
  )}`;
}

/**
 * The countdown badge a media server is sent with an image of `width` x
 * `height`, alone on a transparent image of the same shape, to lay over it.
 */
export function countdownLayerUrl(
  shape: "portrait" | "landscape",
  countdown: PosterCountdown,
  days: number,
  width: number,
  height: number,
): string {
  const query = new URLSearchParams({
    due: countdown.dueDate,
    days: String(days),
    w: String(Math.max(1, Math.round(width))),
    h: String(Math.max(1, Math.round(height))),
  });
  return buildAppUrl(`/images/countdowns/${shape}?${query.toString()}`);
}

/** Days left on `countdown` now, moving on at the server's midnight. */
export function usePosterCountdownDaysLeft(
  countdown: PosterCountdown | null,
): number | null {
  const clockMs = React.useSyncExternalStore(
    React.useCallback(
      (listener: () => void) => {
        if (!countdown) {
          return () => {};
        }
        const deadline = nextPosterCountdownRollover(
          countdown,
          posterCountdownClock(),
        );
        return deadline === null
          ? () => {}
          : watchPosterCountdownRollover(deadline, listener);
      },
      [countdown],
    ),
    posterCountdownClock,
    posterCountdownClock,
  );
  return countdown ? posterCountdownDaysLeft(countdown, clockMs) : null;
}

const noRefreshedCountdowns = () => () => {};

/**
 * The countdown to show: `fromPage`, or the one read again for `key` since
 * the page loaded.
 */
export function useShownPosterCountdown(
  key: string | undefined,
  fromPage: PosterCountdown | null | undefined,
): PosterCountdown | null {
  const getRefreshed = React.useCallback(
    () => (key === undefined ? undefined : refreshedPosterCountdown(key)),
    [key],
  );
  const refreshed = React.useSyncExternalStore(
    key === undefined
      ? noRefreshedCountdowns
      : subscribeRefreshedPosterCountdowns,
    getRefreshed,
    getRefreshed,
  );
  return shownPosterCountdown(fromPage, refreshed);
}

/** The countdown for screen readers; the image draws it for everyone else. */
export function PosterCountdownNote({ days }: { days: number }) {
  const t = useTranslate();
  return (
    <span className="sr-only" role="note" data-poster-countdown-days={days}>
      {posterCountdownText(t, days)}
    </span>
  );
}

function useHydrationPosterGrace(
  hasPoster: boolean,
  metadataFetchedAt: string | null | undefined,
  createdAt: string | null | undefined,
) {
  const createdAtMs = React.useMemo(() => {
    const parsed = createdAt ? Date.parse(createdAt) : Number.NaN;
    return Number.isFinite(parsed) ? parsed : null;
  }, [createdAt]);
  const [firstSeenUnhydratedMs, setFirstSeenUnhydratedMs] = React.useState<
    number | null
  >(null);

  React.useEffect(() => {
    if (hasPoster || metadataFetchedAt != null) {
      setFirstSeenUnhydratedMs(null);
      return;
    }
    setFirstSeenUnhydratedMs((current) => current ?? Date.now());
  }, [hasPoster, metadataFetchedAt]);
  const [nowMs, setNowMs] = React.useState(() => Date.now());

  const deadlineMs = React.useMemo(() => {
    if (hasPoster || metadataFetchedAt != null) {
      return null;
    }
    if (createdAtMs !== null) {
      const createdAtDeadlineMs = createdAtMs + HYDRATION_POSTER_GRACE_MS;
      if (createdAtDeadlineMs > nowMs) {
        return createdAtDeadlineMs;
      }
    }
    if (firstSeenUnhydratedMs === null) {
      return null;
    }
    return firstSeenUnhydratedMs + HYDRATION_POSTER_GRACE_MS;
  }, [createdAtMs, firstSeenUnhydratedMs, hasPoster, metadataFetchedAt, nowMs]);

  React.useEffect(() => {
    setNowMs(Date.now());
  }, [deadlineMs, hasPoster, metadataFetchedAt]);

  React.useEffect(() => {
    if (deadlineMs === null) {
      return;
    }
    const remainingMs = deadlineMs - Date.now();
    if (remainingMs <= 0) {
      return;
    }
    const timeoutId = window.setTimeout(() => {
      setNowMs(Date.now());
    }, remainingMs);
    return () => window.clearTimeout(timeoutId);
  }, [deadlineMs]);

  return deadlineMs !== null && nowMs < deadlineMs;
}

export function TitlePosterSlot({
  src,
  metadataFetchedAt,
  createdAt,
  emptyLabel,
  fallbackTitle,
  fallbackSubtitle,
  fallbackTone,
  fallbackShowText = true,
  className,
  placeholderClassName,
  alt,
  onError,
  countdown: countdownFromPage,
  countdownKey,
  ...props
}: TitlePosterSlotProps) {
  const countdown = useShownPosterCountdown(countdownKey, countdownFromPage);
  const days = usePosterCountdownDaysLeft(countdown);
  const shownSrc =
    src && countdown && days !== null
      ? datedPosterUrl(src, countdown, days)
      : src;
  const hasPoster = Boolean(src);
  const posterRenderKey = React.useMemo(
    () => [shownSrc ?? "", metadataFetchedAt ?? ""].join("|"),
    [metadataFetchedAt, shownSrc],
  );
  const [posterFailed, setPosterFailed] = React.useState(false);
  const showHydrationSpinner = useHydrationPosterGrace(
    hasPoster,
    metadataFetchedAt,
    createdAt,
  );

  React.useEffect(() => {
    setPosterFailed(false);
  }, [posterRenderKey]);

  const note = days === null ? null : <PosterCountdownNote days={days} />;

  if (hasPoster && !posterFailed) {
    return (
      <>
        <TitlePoster
          key={posterRenderKey}
          src={shownSrc}
          alt={alt}
          className={className}
          onError={(event) => {
            setPosterFailed(true);
            onError?.(event);
          }}
          {...props}
        />
        {note}
      </>
    );
  }

  return (
    <>
      <ArtworkFallback
        className={placeholderClassName ?? className}
        ariaLabel={alt}
        emptyLabel={emptyLabel}
        showSpinner={fallbackShowText && showHydrationSpinner}
        title={fallbackTitle}
        subtitle={fallbackSubtitle}
        tone={fallbackTone}
        showText={fallbackShowText}
      />
      {note}
    </>
  );
}
