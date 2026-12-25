import { useState } from "react";
import { publicAssetUrl } from "@/lib/runtime-config";
import { cn } from "@/lib/utils";

const loadingMarks = [
  new URL("../../assets/loaders/blink-white-160.webp", import.meta.url).href,
  new URL("../../assets/loaders/echo-white-160.webp", import.meta.url).href,
  new URL("../../assets/loaders/radar-white-160.webp", import.meta.url).href,
  new URL("../../assets/loaders/trace-white-160.webp", import.meta.url).href,
];
const LOADING_MARK_STILL_SRC = publicAssetUrl("scryer-loading-still.webp");

function pickLoadingMark() {
  const [value] = crypto.getRandomValues(new Uint8Array(1));
  return loadingMarks[value % loadingMarks.length];
}

// Choose the restart overlay's mark while the server can still serve it.
const restartMark =
  typeof Image === "undefined"
    ? null
    : Object.assign(new Image(), {
        src: window.matchMedia("(prefers-reduced-motion: reduce)").matches
          ? LOADING_MARK_STILL_SRC
          : pickLoadingMark(),
      });

/**
 * Scryer's loading indicator picks one animation per mount.
 *
 * It stands wherever a spinner would. Size it like the icon it replaces
 * (`h-4 w-4`, `size-3.5`); the artwork is square and scales to fit. The
 * artwork is white, so outside the dark theme it is darkened to read against a
 * light background. The mark is decoration: callers say "loading" in text, a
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
}: {
  className?: string;
  label?: string;
  preloaded?: boolean;
  reveal?: boolean;
}) {
  const [src] = useState(() =>
    preloaded && restartMark ? restartMark.src : pickLoadingMark(),
  );

  return (
    <picture className="contents">
      {/* The picture's box is dropped, so an unhidden source would sit in a
          flex row as an empty item and push the mark's neighbours a gap away. */}
      <source
        media="(prefers-reduced-motion: reduce)"
        srcSet={LOADING_MARK_STILL_SRC}
        className="hidden"
      />
      <img
        src={src}
        width={160}
        height={160}
        alt={label ?? ""}
        aria-hidden={label ? undefined : true}
        draggable={false}
        className={cn(
          "inline-block size-4 flex-none select-none object-contain brightness-[0.3] dark:brightness-100",
          reveal && "animate-loading-reveal",
          className,
        )}
      />
    </picture>
  );
}
