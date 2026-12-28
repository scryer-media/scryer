import { useState } from "react";
import { cn } from "@/lib/utils";

/** The loaders: one animation is picked per mount, the still under reduced motion. */
const LOADING_MARKS = {
  // Drawn at 24 pixels, for a mark that stands where an icon would.
  small: {
    pixels: 24,
    animated: [
      new URL("../../assets/loaders/blink-24.webp", import.meta.url).href,
      new URL("../../assets/loaders/echo-24.webp", import.meta.url).href,
      new URL("../../assets/loaders/radar-24.webp", import.meta.url).href,
      new URL("../../assets/loaders/trace-24.webp", import.meta.url).href,
    ],
    still: new URL("../../assets/loaders/still-24.webp", import.meta.url).href,
  },
  // Drawn at 160 pixels, for a mark that is the subject of its screen.
  full: {
    pixels: 160,
    animated: [
      new URL("../../assets/loaders/blink-160.webp", import.meta.url).href,
      new URL("../../assets/loaders/echo-160.webp", import.meta.url).href,
      new URL("../../assets/loaders/radar-160.webp", import.meta.url).href,
      new URL("../../assets/loaders/trace-160.webp", import.meta.url).href,
    ],
    still: new URL("../../assets/loaders/still-160.webp", import.meta.url).href,
  },
} as const;

export type LoadingMarkSize = keyof typeof LOADING_MARKS;

function pickLoadingMark(size: LoadingMarkSize) {
  const { animated } = LOADING_MARKS[size];
  const [value] = crypto.getRandomValues(new Uint8Array(1));
  return animated[value % animated.length];
}

// Choose the restart overlay's mark while the server can still serve it.
const restartMark =
  typeof Image === "undefined"
    ? null
    : Object.assign(new Image(), {
        src: window.matchMedia("(prefers-reduced-motion: reduce)").matches
          ? LOADING_MARKS.full.still
          : pickLoadingMark("full"),
      });

/**
 * Scryer's loading indicator picks one animation per mount.
 *
 * It stands wherever a spinner would. Size it like the icon it replaces
 * (`h-4 w-4`, `size-3.5`); the default artwork suits anything up to 24 pixels.
 * A mark drawn larger than that takes `size="full"`. Callers indicate loading with text, a
 * disabled control or a `role="status"` region, so it is hidden from assistive
 * technology unless `label` names it. Under reduced motion it shows a
 * static mark.
 *
 * `reveal` holds it back briefly before fading in, for a placeholder that most
 * loads replace before anyone would notice it.
 */
export function LoadingMark({
  className,
  label,
  preloaded = false,
  reveal = false,
  size = "small",
}: {
  className?: string;
  label?: string;
  preloaded?: boolean;
  reveal?: boolean;
  size?: LoadingMarkSize;
}) {
  const [src] = useState(() =>
    preloaded && restartMark ? restartMark.src : pickLoadingMark(size),
  );
  const { pixels, still } = LOADING_MARKS[preloaded ? "full" : size];

  return (
    <picture className="contents">
      {/* The picture's box is dropped, so an unhidden source would sit in a
          flex row as an empty item and push the mark's neighbours a gap away. */}
      <source
        media="(prefers-reduced-motion: reduce)"
        srcSet={still}
        className="hidden"
      />
      <img
        src={src}
        width={pixels}
        height={pixels}
        alt={label ?? ""}
        aria-hidden={label ? undefined : true}
        draggable={false}
        className={cn(
          "inline-block size-4 flex-none select-none object-contain",
          reveal && "animate-loading-reveal",
          className,
        )}
      />
    </picture>
  );
}
