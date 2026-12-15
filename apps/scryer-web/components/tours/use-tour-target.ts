import * as React from "react";
import { MAX_COVERED_SHARE, type TourRect } from "@/lib/tours/placement";
import type { TourTarget } from "@/lib/tours/types";
import { selectorId } from "@/lib/utils/dom-ids";

export type TourTargetState = {
  /** The target's viewport rectangle, or null while it is not showing. */
  rect: TourRect | null;
  /** The id of the element `rect` belongs to. */
  elementId: string | null;
};

const NOT_SHOWING: TourTargetState = { rect: null, elementId: null };

function visibleRect(element: Element): TourRect | null {
  const box = element.getBoundingClientRect();
  if (box.width <= 0 || box.height <= 0) return null;
  return { top: box.top, left: box.left, width: box.width, height: box.height };
}

/** Rendered and not hidden away, e.g. a closed panel slid off with `visibility: hidden`. */
function isShown(element: HTMLElement): boolean {
  return typeof element.checkVisibility === "function"
    ? element.checkVisibility({
        visibilityProperty: true,
        opacityProperty: true,
      })
    : true;
}

/**
 * The step's target when it is showing, otherwise its fallback when that is
 * showing (e.g. the button that opens a closed panel), otherwise the target.
 */
function pickElement(
  id: string,
  fallbackId: string | null,
): HTMLElement | null {
  const primary = document.getElementById(id);
  if (primary && isShown(primary)) return primary;
  const fallback = fallbackId ? document.getElementById(fallbackId) : null;
  if (fallback && isShown(fallback)) return fallback;
  return primary;
}

function sameRect(a: TourRect | null, b: TourRect | null): boolean {
  if (a === b) return true;
  if (!a || !b) return false;
  return (
    Math.abs(a.top - b.top) < 0.5 &&
    Math.abs(a.left - b.left) < 0.5 &&
    Math.abs(a.width - b.width) < 0.5 &&
    Math.abs(a.height - b.height) < 0.5
  );
}

/** Space left between the top bar and an element scrolled up to it. */
const TOP_BAR_GAP = 12;

/**
 * Scrolls an element so it can be read and returns where it ended up. Instant:
 * a scroll the viewer has to sit through is only a delay. A long element is
 * not scrolled to fit, which would push its page's heading out of view.
 */
function bringIntoView(
  element: HTMLElement,
  from: TourRect,
  coveredShareOf: ((rect: TourRect) => number) | undefined,
): TourRect | null {
  // Pages scroll underneath the app's top bar, so the element stops below it.
  const topBar = document.querySelector<HTMLElement>(
    '[data-slot="root-header"]',
  );
  const clearance = (topBar?.offsetHeight ?? 0) + TOP_BAR_GAP;
  const scrollTo = (block: ScrollLogicalPosition) => {
    const margin = element.style.scrollMarginTop;
    element.style.scrollMarginTop = `${clearance}px`;
    element.scrollIntoView({ block, inline: "nearest", behavior: "instant" });
    element.style.scrollMarginTop = margin;
    return visibleRect(element);
  };
  const share = (at: TourRect | null) =>
    at && coveredShareOf ? coveredShareOf(at) : 0;
  const isLong = from.height > window.innerHeight / 2;
  let rect: TourRect | null = from;
  if (!isLong) rect = scrollTo("nearest");
  else if (from.top < 0) rect = scrollTo("start");
  // On a phone the top bar slides away as the page scrolls down, and only
  // scrolling up brings it back.
  if (rect && rect.top + rect.height <= 0 && topBar?.contains(element)) {
    window.scrollTo({ top: 0, behavior: "instant" });
    return visibleRect(element);
  }
  if (share(rect) <= MAX_COVERED_SHARE) return rect;
  const atStart = scrollTo("start");
  if (isLong || share(atStart) <= MAX_COVERED_SHARE) return atStart;
  const atEnd = scrollTo("end");
  return share(atEnd) < share(atStart) ? atEnd : scrollTo("start");
}

/**
 * Finds a target by its durable id and follows it: the spotlight moves with
 * scrolling, resizing and layout shifts, and appears once a target on a page
 * that is still loading renders. Nothing waits for it: until then, or if it
 * never shows, the rectangle is null. A `fallback` is spotlighted while the
 * target is hidden.
 *
 * The target is brought into view when it first shows and again whenever the
 * page moves it, as content above it loads in. `coveredShareOf` says how much
 * of a rectangle something lies over; a target too much covered is moved to
 * the top of the screen, or to the bottom when that leaves more of it clear.
 */
export function useTourTarget(
  target: TourTarget | undefined,
  fallback?: TourTarget,
  coveredShareOf?: (rect: TourRect) => number,
): TourTargetState {
  const id = target && target.length > 0 ? selectorId(...target) : null;
  const fallbackId =
    id !== null && fallback && fallback.length > 0
      ? selectorId(...fallback)
      : null;
  const key = `${id ?? ""}|${fallbackId ?? ""}`;
  const [found, setFound] = React.useState({ key, state: NOT_SHOWING });
  const coveredRef = React.useRef(coveredShareOf);
  React.useLayoutEffect(() => {
    coveredRef.current = coveredShareOf;
  }, [coveredShareOf]);

  // Measured before paint, so a target already on the page is lit in the same
  // frame as the step that points at it.
  React.useLayoutEffect(() => {
    if (id === null) return;
    let element: HTMLElement | null = null;
    let settled: { element: HTMLElement; rect: TourRect } | null = null;
    let frame = 0;

    const publish = (state: TourTargetState) =>
      setFound((current) =>
        current.key === key &&
        current.state.elementId === state.elementId &&
        sameRect(current.state.rect, state.rect)
          ? current
          : { key, state },
      );

    const measure = () => {
      frame = 0;
      const next = pickElement(id, fallbackId);
      if (next !== element) {
        resizeObserver.disconnect();
        element = next;
        // Its ancestors too: content opening or closing beside the element
        // moves it without resizing it, but resizes what holds them both.
        for (let node = element; node; node = node.parentElement) {
          resizeObserver.observe(node);
        }
      }
      let rect = element ? visibleRect(element) : null;
      if (
        element &&
        rect &&
        !(settled?.element === element && sameRect(settled.rect, rect))
      ) {
        rect = bringIntoView(element, rect, coveredRef.current);
        settled = rect ? { element, rect } : null;
      }
      publish(element && rect ? { rect, elementId: element.id } : NOT_SHOWING);
    };
    const schedule = () => {
      if (frame === 0) frame = window.requestAnimationFrame(measure);
    };

    const resizeObserver = new ResizeObserver(schedule);
    const mutationObserver = new MutationObserver(schedule);
    // Attributes too: a closed panel opening is a class change, not a new node.
    mutationObserver.observe(document.body, {
      childList: true,
      subtree: true,
      attributes: true,
      attributeFilter: ["class", "style", "hidden"],
    });
    window.addEventListener("resize", schedule);
    window.addEventListener("scroll", schedule, true);
    window.addEventListener("transitionend", schedule, true);
    window.addEventListener("animationend", schedule, true);
    measure();

    return () => {
      if (frame !== 0) window.cancelAnimationFrame(frame);
      resizeObserver.disconnect();
      mutationObserver.disconnect();
      window.removeEventListener("resize", schedule);
      window.removeEventListener("scroll", schedule, true);
      window.removeEventListener("transitionend", schedule, true);
      window.removeEventListener("animationend", schedule, true);
    };
  }, [id, fallbackId, key]);

  // What was found for the step before is not this step's target.
  return id !== null && found.key === key ? found.state : NOT_SHOWING;
}
