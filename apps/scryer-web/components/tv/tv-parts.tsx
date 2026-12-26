import * as React from "react";
import {
  Check,
  Image,
  RotateCw,
  Star,
  TriangleAlert,
  type LucideIcon,
} from "lucide-react";

import { Choice, TvButton } from "@/components/setup/tv/tv-kit";
import { useTranslate } from "@/lib/context/translate-context";
import {
  selectBackdropVariantUrl,
  selectMediaImageVariantUrl,
  selectPosterVariantUrl,
} from "@/lib/utils/poster-images";
import {
  isLongArtName,
  TV_TOAST_BOTTOM,
  tvToastBottom,
} from "@/lib/utils/tv-app";
import { TV_STAGE_HEIGHT, TV_STAGE_WIDTH } from "@/lib/utils/tv-setup";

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

const ArtIconContext = React.createContext<LucideIcon>(Image);
/** The icon drawn where artwork is missing, for everything on a screen. */
export const TvArtIconProvider = ArtIconContext.Provider;

/** What a poster shows when the title has no artwork: its name, set large. */
export function PosterBlank({
  name,
  icon,
}: {
  name: string;
  /** The title's facet icon; the screen's own when left out. */
  icon?: LucideIcon;
}) {
  const screenIcon = React.useContext(ArtIconContext);
  const Icon = icon ?? screenIcon;
  return (
    <span className="tva-poster-name">
      <Icon size={44} strokeWidth={1.6} aria-hidden="true" />
      <span className={isLongArtName(name) ? "is-long" : undefined}>
        {name}
      </span>
    </span>
  );
}

/** An episode's own picture in a row of a list. */
export function Still({
  url,
  icon,
}: {
  url: string | null | undefined;
  icon?: LucideIcon;
}) {
  return (
    <TvStill
      className="tva-cal-art"
      sources={[selectMediaImageVariantUrl(url, "w300")]}
      icon={icon}
    />
  );
}

/** The first of `sources` that loads; an icon stands in when none does. */
export function TvStill({
  sources,
  icon,
  className,
}: {
  sources: ReadonlyArray<string | null | undefined>;
  /** The title's facet icon; the screen's own when left out. */
  icon?: LucideIcon;
  /** Sets the picture's size and place. */
  className: string;
}) {
  const screenIcon = React.useContext(ArtIconContext);
  const Icon = icon ?? screenIcon;
  const [failed, setFailed] = React.useState<readonly string[]>([]);
  const src = sources.find(
    (source): source is string => !!source && !failed.includes(source),
  );
  return (
    <span className={className} aria-hidden="true">
      {src ? (
        <img
          src={src}
          alt=""
          loading="lazy"
          decoding="async"
          onError={() => setFailed((held) => [...held, src])}
        />
      ) : (
        <span className="tva-art-blank">
          <Icon size={40} strokeWidth={1.6} />
        </span>
      )}
    </span>
  );
}

export function Poster({
  title,
  icon,
  first,
  onOpen,
  onFocus,
}: {
  title: TvPosterTitle;
  /** The title's facet icon, for a poster without artwork. */
  icon?: LucideIcon;
  first?: boolean;
  onOpen: (title: TvPosterTitle) => void;
  onFocus?: (title: TvPosterTitle) => void;
}) {
  const src = selectPosterVariantUrl(title.posterUrl, "w250") ?? null;
  const [failed, setFailed] = React.useState(false);
  return (
    <Choice
      className="tva-poster tva-focus"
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
        <PosterBlank name={title.name} icon={icon} />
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

/** How long a message stays; a failure is given longer to be read. */
const TOAST_MS = 5000;
const TOAST_BAD_MS = 9000;

/** The message in hand. It stands clear of what the remote is on. */
export function TvToastView({
  toast,
  stage,
  onDone,
}: {
  toast: TvToast;
  stage: React.RefObject<HTMLElement | null>;
  onDone: () => void;
}) {
  const box = React.useRef<HTMLDivElement | null>(null);
  const [bottom, setBottom] = React.useState(TV_TOAST_BOTTOM);
  React.useEffect(() => {
    const timer = window.setTimeout(
      onDone,
      toast.bad ? TOAST_BAD_MS : TOAST_MS,
    );
    return () => window.clearTimeout(timer);
  }, [toast, onDone]);
  React.useLayoutEffect(() => {
    const root = stage.current;
    if (!root) return;
    let frame = 0;
    const place = () => {
      frame = 0;
      const own = box.current;
      if (!own) return;
      // Boxes are measured as drawn; divide the stage's scale back out.
      const drawn = root.getBoundingClientRect();
      const scale = drawn.width / TV_STAGE_WIDTH;
      const active = document.activeElement;
      const on =
        scale > 0 && active instanceof HTMLElement && root.contains(active)
          ? active.getBoundingClientRect()
          : null;
      setBottom(
        tvToastBottom(
          { width: TV_STAGE_WIDTH, height: TV_STAGE_HEIGHT },
          { width: own.offsetWidth, height: own.offsetHeight },
          on && {
            left: (on.left - drawn.left) / scale,
            top: (on.top - drawn.top) / scale,
            right: (on.right - drawn.left) / scale,
            bottom: (on.bottom - drawn.top) / scale,
          },
        ),
      );
    };
    const again = () => {
      if (!frame) frame = window.requestAnimationFrame(place);
    };
    place();
    root.addEventListener("focusin", again);
    root.addEventListener("scroll", again, true);
    return () => {
      window.cancelAnimationFrame(frame);
      root.removeEventListener("focusin", again);
      root.removeEventListener("scroll", again, true);
    };
  }, [toast, stage]);
  const Icon = toast.bad ? TriangleAlert : Check;
  return (
    <div
      ref={box}
      className={`tva-toast${toast.bad ? " is-bad" : ""}`}
      role={toast.bad ? "alert" : "status"}
      style={{ bottom }}
    >
      <Icon size={36} strokeWidth={2.4} aria-hidden="true" />
      <span>{toast.text}</span>
    </div>
  );
}
