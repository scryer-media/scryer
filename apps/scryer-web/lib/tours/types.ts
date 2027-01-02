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
  /** Transcoding is offered on this instance (see `useTranscodingAvailable`). */
  transcodingAvailable: boolean;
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

/** A menu entry on the way to a step's page. `:catalog` stands for the viewer's first catalog. */
export type TourHop = {
  /** Translation key of the entry's own label. */
  labelKey: string;
  /** The entry's label in a request-only viewer's menu, when it differs. */
  requesterLabelKey?: string;
  /** The entry, named as it appears once the hop before it has opened. */
  target: TourTarget;
  /** The page the entry opens; the last hop's is the step's page. */
  route: string;
};

export type TourPath = {
  /**
   * The id of the menu section that holds the first entry, e.g. `catalogs`.
   * Left out for a viewer whose menu has no sections.
   */
  section?: string;
  hops: readonly TourHop[];
};

/** A panel a tour can show as a demonstration. */
export type TourPanel = "notifications" | "runningJobs";

export type TourStep = {
  /** Unique within its tour; used for keys and diagnostics. */
  id: string;
  /** Translation key of the card's heading. */
  titleKey: string;
  /** Translation key of the card's text. */
  bodyKey: string;
  /** Text for a request-only viewer, when `bodyKey` speaks of what they lack. */
  requesterBodyKey?: string;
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
   * The way to the page the step is about. The step lights each menu entry in
   * turn and opens its page, as the viewer would by clicking, then points at
   * `target`. The card names the whole way for as long as the step shows.
   */
  path?: TourPath;
  /**
   * A panel the step shows on the page it is on, with sample content, then
   * points at `target` in it. With an `opener`, the control that opens the
   * panel, the step lights that first.
   */
  panel?: { id: TourPanel; opener?: TourTarget };
  /**
   * Loads the code of the pages `path` opens. The tour calls it one step
   * ahead, so they open without a wait. Every step with a `path` has one.
   */
  load?: () => Promise<unknown>;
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
  /**
   * Where the tour leaves the viewer once its last step is done. `search`
   * opens the app's search and invites them to use it.
   */
  finish?: "search";
  /** The tour is not offered when this returns false. */
  when?: TourGate;
  steps: readonly TourStep[];
};
