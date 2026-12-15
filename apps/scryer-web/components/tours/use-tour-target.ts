import * as React from "react";
import type { TourRect } from "@/lib/tours/placement";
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

/**
 * Finds a target by its durable id and follows it: the spotlight moves with
 * scrolling, resizing and layout shifts, and appears once a target on a page
 * that is still loading renders. Nothing waits for it: until then, or if it
 * never shows, the rectangle is null. A `fallback` is spotlighted while the
 * target is hidden.
 *
 * Each element is brought into view once, when it first shows. `isHidden`
 * says whether something lies over a rectangle that is otherwise in view; the
 * element is then moved to the top of its page.
 */
export function useTourTarget(
  target: TourTarget | undefined,
  fallback?: TourTarget,
  isHidden?: (rect: TourRect) => boolean,
): TourTargetState {
  const id = target && target.length > 0 ? selectorId(...target) : null;
  const fallbackId =
    id !== null && fallback && fallback.length > 0
      ? selectorId(...fallback)
      : null;
  const key = `${id ?? ""}|${fallbackId ?? ""}`;
  const [found, setFound] = React.useState({ key, state: NOT_SHOWING });
  const hiddenRef = React.useRef(isHidden);
  React.useLayoutEffect(() => {
    hiddenRef.current = isHidden;
  }, [isHidden]);

  // Measured before paint, so a target already on the page is lit in the same
  // frame as the step that points at it.
  React.useLayoutEffect(() => {
    if (id === null) return;
    let element: HTMLElement | null = null;
    let scrolledTo: HTMLElement | null = null;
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
        if (element) resizeObserver.observe(element);
      }
      let rect = element ? visibleRect(element) : null;
      if (element && rect && scrolledTo !== element) {
        scrolledTo = element;
        // Instant: a scroll the viewer has to sit through is only a delay. A
        // long target is not scrolled to fit, which would push its page's
        // heading out of view.
        const bringIntoView = (block: ScrollLogicalPosition) => {
          element?.scrollIntoView({
            block,
            inline: "nearest",
            behavior: "instant",
          });
          rect = element ? visibleRect(element) : null;
        };
        if (rect.height <= window.innerHeight / 2) bringIntoView("nearest");
        if (rect.top < 0 || hiddenRef.current?.(rect)) bringIntoView("start");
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
    measure();

    return () => {
      if (frame !== 0) window.cancelAnimationFrame(frame);
      resizeObserver.disconnect();
      mutationObserver.disconnect();
      window.removeEventListener("resize", schedule);
      window.removeEventListener("scroll", schedule, true);
    };
  }, [id, fallbackId, key]);

  // What was found for the step before is not this step's target.
  return id !== null && found.key === key ? found.state : NOT_SHOWING;
}
