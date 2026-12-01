import * as React from "react";
import type { ComponentProps } from "react";

import { ArtworkFallback } from "@/components/artwork-fallback";
import { TitlePoster } from "@/components/title-poster";
import { useTranslate } from "@/lib/context/translate-context";
import type { ArtworkFallbackTone } from "@/lib/utils/artwork-fallback";
import {
  nextPosterCountdownRollover,
  type PosterCountdown,
  posterCountdownClock,
  posterCountdownDaysLeft,
  watchPosterCountdownRollover,
} from "@/lib/utils/poster-countdown";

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
};

const COUNTDOWN_KEYS = {
  label: "media.posterCountdown.label",
  today: "media.posterCountdown.today",
  tomorrow: "media.posterCountdown.tomorrow",
  inDays: "media.posterCountdown.inDays",
} as const;

// The default countdown asset's geometry on its 1000x1500 canvas: a band
// from y=930 to y=1180, a 60-unit label over a 130-unit main line fitted to
// 920 units of width.
const BAND_TOP = "62%";
const BAND_HEIGHT = "16.667%";
const LABEL_FONT = "4cqh";
const MAIN_FONT_CQH = 8.667;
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

/**
 * The default countdown band, drawn by the browser so Scryer's own poster
 * copies never change with the day count. Below roughly 100px of width only
 * the main line shows.
 */
export function PosterCountdownBand({
  countdown,
}: {
  countdown: PosterCountdown;
}) {
  const t = useTranslate();
  const days = useCountdownDaysLeft(countdown);
  if (days === null) {
    return null;
  }
  const label = t(COUNTDOWN_KEYS.label);
  const main =
    days === 0
      ? t(COUNTDOWN_KEYS.today)
      : days === 1
        ? t(COUNTDOWN_KEYS.tomorrow)
        : t(COUNTDOWN_KEYS.inDays, { count: days });
  const fitCqw = 92 / lineAdvance(main);
  return (
    <div
      className="pointer-events-none absolute inset-0 [container-type:size]"
      data-poster-countdown-days={days}
      role="note"
      aria-label={`${label} ${main}`}
    >
      <div
        className="absolute inset-x-0 flex flex-col items-center justify-center gap-[0.6cqh] bg-[#b3261e]/92 font-bold uppercase leading-none text-white @max-[100px]:top-[58%]! @max-[100px]:h-[24%]!"
        style={{ top: BAND_TOP, height: BAND_HEIGHT }}
        aria-hidden="true"
      >
        <span
          className="tracking-[0.17em] @max-[100px]:hidden"
          style={{ fontSize: LABEL_FONT }}
        >
          {label}
        </span>
        <span
          className="whitespace-nowrap @max-[100px]:text-[length:min(12cqh,var(--countdown-fit))]!"
          style={
            {
              "--countdown-fit": `${fitCqw.toFixed(2)}cqw`,
              fontSize: `min(${MAIN_FONT_CQH}cqh, ${fitCqw.toFixed(2)}cqw)`,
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
  countdown,
  ...props
}: TitlePosterSlotProps) {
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
