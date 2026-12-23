import * as React from "react";
import { RotateCw, Star } from "lucide-react";

import { Choice, TvButton } from "@/components/setup/tv/tv-kit";
import { useTranslate } from "@/lib/context/translate-context";
import {
  selectBackdropVariantUrl,
  selectPosterVariantUrl,
} from "@/lib/utils/poster-images";

/** A poster in a row or a grid, as the TV reads it. */
export type TvPosterTitle = {
  id: string;
  name: string;
  year: number | null;
  posterUrl: string | null;
  backgroundUrl: string | null;
  createdAt: string;
  runtimeMinutes: number | null;
  mediaResolution: string | null;
  mediaHdr: string | null;
  sizeBytes: number | string | null;
};

export type TvTitlesPage = {
  titles?: {
    items: TvPosterTitle[];
    hasMore: boolean;
    totalCount?: number;
    managedBytes?: number | string;
  } | null;
};

/** The artwork behind a screen; it fades in once it has loaded. */
export function Backdrop({ url }: { url: string | null | undefined }) {
  const src = selectBackdropVariantUrl(url, "w1280") ?? null;
  const [shown, setShown] = React.useState<string | null>(null);
  return (
    <div className="tva-backdrop" aria-hidden="true">
      {src ? (
        <img
          key={src}
          src={src}
          alt=""
          className={shown === src ? "is-shown" : undefined}
          onLoad={() => setShown(src)}
        />
      ) : null}
    </div>
  );
}

export function Poster({
  title,
  first,
  onOpen,
  onFocus,
}: {
  title: TvPosterTitle;
  first?: boolean;
  onOpen: (title: TvPosterTitle) => void;
  onFocus?: (title: TvPosterTitle) => void;
}) {
  const src = selectPosterVariantUrl(title.posterUrl, "w250") ?? null;
  const [failed, setFailed] = React.useState(false);
  return (
    <Choice
      className="tva-poster"
      first={first}
      aria-label={title.year ? `${title.name} (${title.year})` : title.name}
      onClick={() => onOpen(title)}
      onFocus={onFocus ? () => onFocus(title) : undefined}
    >
      {src && !failed ? (
        <img
          src={src}
          alt=""
          loading="lazy"
          decoding="async"
          onError={() => setFailed(true)}
        />
      ) : (
        <span className="tva-poster-name">{title.name}</span>
      )}
    </Choice>
  );
}

export function PosterGhosts({ count }: { count: number }) {
  return (
    <>
      {Array.from({ length: count }, (_, index) => (
        <div key={index} className="tva-ghost" aria-hidden="true" />
      ))}
    </>
  );
}

/** The line of facts under a title's name: plain facts, a rating, badges. */
export function Meta({
  facts,
  rating,
  badges,
}: {
  facts: ReadonlyArray<string | null | undefined>;
  rating?: number | null;
  badges?: readonly string[];
}) {
  const parts: React.ReactNode[] = facts
    .filter((fact): fact is string => Boolean(fact))
    .map((fact) => <span key={fact}>{fact}</span>);
  if (rating != null && rating > 0) {
    parts.push(
      <span key="rating" className="tva-rating">
        <Star size={24} aria-hidden="true" />
        {rating.toFixed(1)}
      </span>,
    );
  }
  return (
    <div className="tva-meta">
      {parts.map((part, index) => (
        <React.Fragment key={index}>
          {index > 0 ? <span className="tva-sep" aria-hidden="true" /> : null}
          {part}
        </React.Fragment>
      ))}
      {badges?.map((badge) => (
        <span key={badge} className="tva-badge">
          {badge}
        </span>
      ))}
    </div>
  );
}

/** What a screen shows in place of its content: nothing yet, or a failure. */
export function ScreenState({
  title,
  note,
  onRetry,
  centred,
  children,
}: {
  title: string;
  note?: string;
  onRetry?: () => void;
  centred?: boolean;
  children?: React.ReactNode;
}) {
  const t = useTranslate();
  return (
    <div className={`tva-state${centred ? " is-centred" : ""}`}>
      <h1 className="tvs-h">{title}</h1>
      {note ? <p className="tvs-p">{note}</p> : null}
      {onRetry ? (
        <TvButton kind="solid" icon={RotateCw} first onClick={onRetry}>
          {t("lists.action.retry")}
        </TvButton>
      ) : null}
      {children}
    </div>
  );
}

export type TvToast = { text: string; bad?: boolean };

const ToastContext = React.createContext<(toast: TvToast) => void>(() => {});
export const TvToastProvider = ToastContext.Provider;

/** Say one line at the bottom of the screen for a few seconds. */
export function useTvToast() {
  return React.useContext(ToastContext);
}
