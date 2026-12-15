export type TourRect = {
  top: number;
  left: number;
  width: number;
  height: number;
};

export type TourSize = { width: number; height: number };

/** How far the spotlight extends past its target. */
export const TOUR_SPOTLIGHT_PADDING = 6;
/** Space kept between a spotlight and the viewport's edges. */
const SPOTLIGHT_INSET = 3;

/** Space kept between a docked card and the bottom of the viewport. */
export const TOUR_DOCK_MARGIN = 16;

/**
 * Where the card is: the same place on every step, so its buttons stay under
 * the viewer's pointer. That is the middle of the viewport, or its bottom when
 * `docked`: on a phone the card is as wide as the screen, and in the middle it
 * would cover what it describes.
 */
export function tourCardRect(
  viewport: TourSize,
  card: TourSize,
  docked: boolean,
): TourRect {
  return {
    top: docked
      ? viewport.height - TOUR_DOCK_MARGIN - card.height
      : (viewport.height - card.height) / 2,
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

/** Space an entry needs above and below it in the menu to be left in place. */
const MENU_MARGIN = 48;

/**
 * Where to scroll the menu to show an entry. A menu that shows the entry clear
 * of its edges stays where it is; otherwise the entry goes to the middle, so
 * its neighbours show on both sides. `offset` is the entry's distance from the
 * top of the menu's content, and `scrollTop` where the menu is now.
 */
export function menuScrollTop(
  entry: { offset: number; height: number },
  menu: { height: number; contentHeight: number; scrollTop: number },
): number {
  const clamp = (top: number) =>
    Math.round(Math.min(Math.max(top, 0), menu.contentHeight - menu.height));
  if (menu.contentHeight <= menu.height) return 0;
  const current = clamp(menu.scrollTop);
  const above = entry.offset - current;
  const below = menu.height - above - entry.height;
  if (above >= MENU_MARGIN && below >= MENU_MARGIN) return current;
  return clamp(entry.offset - (menu.height - entry.height) / 2);
}

/** How much of a target the card may lie over before the target is moved. */
export const MAX_COVERED_SHARE = 1 / 3;

/**
 * The share of what shows of the target that the card lies over, from 0 to 1;
 * 1 when none of it is on screen.
 */
export function coveredShare(
  card: TourRect,
  target: TourRect,
  viewport: TourSize,
): number {
  const overlap = (a: TourRect, b: TourRect) =>
    Math.max(
      0,
      Math.min(a.left + a.width, b.left + b.width) - Math.max(a.left, b.left),
    ) *
    Math.max(
      0,
      Math.min(a.top + a.height, b.top + b.height) - Math.max(a.top, b.top),
    );
  const shown = overlap(target, { top: 0, left: 0, ...viewport });
  return shown === 0 ? 1 : overlap(card, target) / shown;
}
