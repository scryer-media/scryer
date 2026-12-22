/** A place in viewport (client) coordinates. */
export interface MenuPoint {
  x: number;
  y: number;
}

/** The box of an element in viewport coordinates. */
export interface MenuRect {
  left: number;
  top: number;
  width: number;
  height: number;
}

/**
 * Where a menu opens: at the pointer, or hanging from a control such as a
 * "more" button.
 */
export type MenuAnchor =
  { kind: "point"; at: MenuPoint } | { kind: "rect"; rect: MenuRect };

/** How long a finger rests on an item before its menu opens. */
export const LONG_PRESS_MS = 500;

/** How far a finger may drift during that rest and still count as a hold. */
export const LONG_PRESS_SLOP_PX = 10;

/** A finger that moved this far is scrolling or dragging, not holding. */
export function movedPastSlop(
  start: MenuPoint,
  now: MenuPoint,
  slop = LONG_PRESS_SLOP_PX,
): boolean {
  return Math.hypot(now.x - start.x, now.y - start.y) > slop;
}

/** What is known about a right click when deciding whose menu it gets. */
export interface NativeMenuFacts {
  /** Shift is held: the conventional way to ask for the browser's menu. */
  shiftKey: boolean;
  /** The click is in a field the browser offers paste and spelling for. */
  onEditable: boolean;
  /** The click is on a link, and the item menu does not stand in for it. */
  onLink: boolean;
  /** Text is selected under the click, so the browser's Copy is wanted. */
  onSelectedText: boolean;
}

/** Whether the browser's own menu should open instead of the item's. */
export function wantsNativeMenu(facts: NativeMenuFacts): boolean {
  return (
    facts.shiftKey || facts.onEditable || facts.onLink || facts.onSelectedText
  );
}

/**
 * The point a menu opens at. A menu asked for from the keyboard reports no
 * pointer position, or one outside the item; it then opens just inside the
 * item's top left corner.
 */
export function menuPointFor(point: MenuPoint, item: MenuRect): MenuPoint {
  const inside =
    point.x >= item.left &&
    point.x <= item.left + item.width &&
    point.y >= item.top &&
    point.y <= item.top + item.height;
  if (inside) return point;
  return {
    x: item.left + Math.min(24, item.width / 2),
    y: item.top + Math.min(24, item.height / 2),
  };
}

/** Whether a point lies outside an item, as a keyboard request's does. */
export function pointOutside(point: MenuPoint, item: MenuRect): boolean {
  const at = menuPointFor(point, item);
  return at.x !== point.x || at.y !== point.y;
}
