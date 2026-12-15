import type { usePermissions } from "@/lib/hooks/use-permissions";

/**
 * What a step or tour may be gated on. Gates read this and nothing else, so a
 * tour never shows a stop the viewer cannot use.
 */
export type TourGateContext = {
  permissions: ReturnType<typeof usePermissions>;
  /** The viewport is phone-sized and the sidebar is folded away. */
  isMobile: boolean;
  /**
   * The first catalog this account sees (`movies`, `series` or `anime`), or
   * null when it sees none.
   */
  catalogView: string | null;
};

export type TourGate = (context: TourGateContext) => boolean;

/**
 * An element a step points at, named by the parts of its `selectorId`, e.g.
 * `["root-sidebar-nav", "requests"]`. Only durable ids are targeted, never
 * text, roles or CSS paths, so a copy or layout change cannot silently move a
 * spotlight.
 */
export type TourTarget = readonly string[];

/** Illustrations a step may show in its card. */
export type TourIcon =
  | "sparkles"
  | "search"
  | "library"
  | "requests"
  | "activity"
  | "calendar"
  | "settings"
  | "rules"
  | "maintenance"
  | "lists"
  | "discover"
  | "system"
  | "users"
  | "notifications"
  | "plugins";

export type TourStep = {
  /** Unique within its tour; used for keys and diagnostics. */
  id: string;
  /** Translation key of the card's heading. */
  titleKey: string;
  /** Translation key of the card's text. */
  bodyKey: string;
  icon?: TourIcon;
  /**
   * Element to spotlight. Until it shows, or when it never does, the page is
   * only dimmed; the step still reads correctly.
   */
  target?: TourTarget;
  /**
   * What to spotlight instead on a phone, where the same control is often a
   * different element (e.g. the search button that stands in for the bar).
   */
  mobileTarget?: TourTarget;
  /**
   * What to spotlight while `target` is hidden, e.g. the button that opens a
   * panel which is closed on a narrower screen.
   */
  fallbackTarget?: TourTarget;
  /**
   * The page the step is about, opened as the step starts. `:catalog` stands
   * for the first catalog the viewer sees; a step that names it is left out
   * for a viewer with none.
   */
  route?: string;
  /**
   * Loads the code of `route`'s page. The tour calls it one step ahead, so the
   * page opens without a wait. Every step with a `route` has one.
   */
  load?: () => Promise<unknown>;
  /**
   * The navigation entry that opens `route`. It stays lit beside the target,
   * so the viewer can find the page again. Left out on a phone, where the
   * sidebar is folded away.
   */
  via?: TourTarget;
  /** The step is left out when this returns false. */
  when?: TourGate;
};

export type TourKind = "onboarding" | "highlights";

export type TourDefinition = {
  /**
   * Stored with the viewer once the tour is finished or skipped: 1 to 64
   * lowercase letters, digits, dots or hyphens. Never reuse or rename a
   * shipped id; a materially new tour gets a new one.
   */
  id: string;
  kind: TourKind;
  /**
   * For a highlights tour, the release it introduces, e.g. `0.23.0`. The
   * newest unseen highlights tour is the one offered.
   */
  release?: string;
  /** The tour is not offered when this returns false. */
  when?: TourGate;
  steps: readonly TourStep[];
};
