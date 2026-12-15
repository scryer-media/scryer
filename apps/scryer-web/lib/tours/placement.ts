export type TourRect = {
  top: number;
  left: number;
  width: number;
  height: number;
};

export type TourSize = { width: number; height: number };

/** Space kept between the card and the viewport's edges. */
export const TOUR_VIEWPORT_MARGIN = 16;
/** How far the spotlight extends past its target. */
export const TOUR_SPOTLIGHT_PADDING = 6;
/** Space kept between a spotlight and the viewport's edges. */
const SPOTLIGHT_INSET = 3;

/**
 * Where the card is: the bottom middle of the viewport on every step, so its
 * buttons stay under the viewer's pointer and the page shows above it.
 */
export function tourCardRect(viewport: TourSize, card: TourSize): TourRect {
  return {
    top: viewport.height - TOUR_VIEWPORT_MARGIN - card.height,
    left: (viewport.width - card.width) / 2,
    ...card,
  };
}

/**
 * The spotlight's rectangle: the target grown by the padding and cut to the
 * viewport, so the ring around a target longer than the screen still closes.
 * Null when none of the target is on screen.
 */
export function spotlightRect(
  target: TourRect,
  viewport: TourSize,
): TourRect | null {
  const left = Math.max(target.left - TOUR_SPOTLIGHT_PADDING, SPOTLIGHT_INSET);
  const top = Math.max(target.top - TOUR_SPOTLIGHT_PADDING, SPOTLIGHT_INSET);
  const right = Math.min(
    target.left + target.width + TOUR_SPOTLIGHT_PADDING,
    viewport.width - SPOTLIGHT_INSET,
  );
  const bottom = Math.min(
    target.top + target.height + TOUR_SPOTLIGHT_PADDING,
    viewport.height - SPOTLIGHT_INSET,
  );
  if (right <= left || bottom <= top) return null;
  return { top, left, width: right - left, height: bottom - top };
}

/**
 * Whether the card hides most of what the viewer could see of the target. A
 * long target that starts well above the card is left where it is, so its
 * page's heading stays in view.
 */
export function cardHides(card: TourRect, target: TourRect): boolean {
  const beside =
    target.left >= card.left + card.width ||
    card.left >= target.left + target.width;
  if (beside) return false;
  const clear = card.top - Math.max(target.top, 0);
  return clear < Math.min(target.height, card.top) / 2;
}
