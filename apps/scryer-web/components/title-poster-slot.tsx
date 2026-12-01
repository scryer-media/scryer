import * as React from "react";
import type { ComponentProps } from "react";

import { ArtworkFallback } from "@/components/artwork-fallback";
import type { Translate } from "@/components/root/types";
import { TitlePoster } from "@/components/title-poster";
import { useTranslate } from "@/lib/context/translate-context";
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
   * The title's lifecycle deletion countdown. When set, a band is drawn over
   * the lower part of the poster, so the parent must be positioned and sized
   * to the poster.
   */
  countdown?: PosterCountdown | null;
  /**
   * The title's key among countdowns read again since the page loaded (see
   * `usePosterCountdownRefresh`). A countdown read again replaces
   * `countdown`, and can draw a band on a title the page loaded undated.
   */
  countdownKey?: string;
};

const COUNTDOWN_KEYS = {
  label: "media.posterCountdown.label",
  today: "media.posterCountdown.today",
  tomorrow: "media.posterCountdown.tomorrow",
  inDays: "media.posterCountdown.inDays",
} as const;

// Episode title cards read as one line, as the pushed card does.
const ONE_LINE_COUNTDOWN_KEYS = {
  today: "media.posterCountdown.leavingToday",
  tomorrow: "media.posterCountdown.leavingTomorrow",
  inDays: "media.posterCountdown.leavingInDays",
} as const;

// The default countdown assets' geometry. Posters, on a 1000x1500 canvas: a
// band from y=930 to y=1180, a 60-unit label over a 130-unit main line
// fitted to 920 units of width. Episode title cards, on 1920x1080: a band
// from y=850 to the bottom edge holding one 130-unit line and no label.
const BAND_GEOMETRY = {
  portrait: {
    top: "62%",
    height: "16.667%",
    labelCqh: 4,
    mainCqh: 8.667,
    oneLine: false,
  },
  landscape: {
    top: "78.704%",
    height: "21.296%",
    labelCqh: 0,
    mainCqh: 12,
    oneLine: true,
  },
} as const;

/** The band's text: a label over the main line, or one line alone. */
export function posterCountdownBandText(
  t: Translate,
  days: number,
  oneLine: boolean,
): { label: string | null; main: string } {
  const keys = oneLine ? ONE_LINE_COUNTDOWN_KEYS : COUNTDOWN_KEYS;
  const main =
    days === 0
      ? t(keys.today)
      : days === 1
        ? t(keys.tomorrow)
        : t(keys.inDays, { count: days });
  return { label: oneLine ? null : t(COUNTDOWN_KEYS.label), main };
}
// Roughly the advance of a bold glyph, as a share of the font size: Latin
// and Cyrillic, then the full-width CJK scripts.
const GLYPH_ADVANCE = 0.62;
const WIDE_GLYPH_ADVANCE = 1;

/** The main line's width in font sizes, near enough to fit it. */
function lineAdvance(text: string): number {
  let advance = 0;
  for (const character of text) {
    advance +=
      (character.codePointAt(0) ?? 0) >= 0x2e80
        ? WIDE_GLYPH_ADVANCE
        : GLYPH_ADVANCE;
  }
  return Math.max(advance, GLYPH_ADVANCE);
}

function useCountdownDaysLeft(countdown: PosterCountdown): number | null {
  const clockMs = React.useSyncExternalStore(
    React.useCallback(
      (listener: () => void) => {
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
  return posterCountdownDaysLeft(countdown, clockMs);
}

const noRefreshedCountdowns = () => () => {};

/**
 * The countdown to draw: `fromPage`, or the one read again for `key` since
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

/**
 * The default countdown band, drawn by the browser so Scryer's own poster
 * copies never change with the day count. It covers its positioned parent,
 * which is sized to the poster (`portrait`) or to an episode's 16:9 title
 * card (`landscape`). Below roughly 100px of width only the main line shows.
 */
export function PosterCountdownBand({
  countdown,
  shape = "portrait",
}: {
  countdown: PosterCountdown;
  shape?: keyof typeof BAND_GEOMETRY;
}) {
  const t = useTranslate();
  const days = useCountdownDaysLeft(countdown);
  if (days === null) {
    return null;
  }
  const geometry = BAND_GEOMETRY[shape];
  const { label, main } = posterCountdownBandText(t, days, geometry.oneLine);
  const fitCqw = 92 / lineAdvance(main);
  return (
    <div
      className="pointer-events-none absolute inset-0 [container-type:size]"
      data-poster-countdown-days={days}
      role="note"
      aria-label={label === null ? main : `${label} ${main}`}
    >
      <div
        className="absolute inset-x-0 flex flex-col items-center justify-center gap-[0.6cqh] bg-[#b3261e]/92 font-bold uppercase leading-none text-white @max-[100px]:top-[58%]! @max-[100px]:h-[24%]!"
        style={{ top: geometry.top, height: geometry.height }}
        aria-hidden="true"
      >
        {label === null ? null : (
          <span
            className="tracking-[0.17em] @max-[100px]:hidden"
            style={{ fontSize: `${geometry.labelCqh}cqh` }}
          >
            {label}
          </span>
        )}
        <span
          className="whitespace-nowrap @max-[100px]:text-[length:min(12cqh,var(--countdown-fit))]!"
          style={
            {
              "--countdown-fit": `${fitCqw.toFixed(2)}cqw`,
              fontSize: `min(${geometry.mainCqh}cqh, ${fitCqw.toFixed(2)}cqw)`,
            } as React.CSSProperties
          }
        >
          {main}
        </span>
      </div>
    </div>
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
  const hasPoster = Boolean(src);
  const posterRenderKey = React.useMemo(
    () => [src ?? "", metadataFetchedAt ?? ""].join("|"),
    [metadataFetchedAt, src],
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

  const band = countdown ? <PosterCountdownBand countdown={countdown} /> : null;

  if (hasPoster && !posterFailed) {
    return (
      <>
        <TitlePoster
          key={posterRenderKey}
          src={src}
          alt={alt}
          className={className}
          onError={(event) => {
            setPosterFailed(true);
            onError?.(event);
          }}
          {...props}
        />
        {band}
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
      {band}
    </>
  );
}
