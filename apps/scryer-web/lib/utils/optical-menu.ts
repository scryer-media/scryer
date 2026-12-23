/**
 * A disc's menu as the import form uses it: an aid to choosing the disc's
 * titles, never a player. Pages that only pass on to another are skipped,
 * and a button stands for what it would select: one disc title, another
 * page of the menu, or nothing the form can take (a play-all button, a
 * menu Scryer did not read as a page, a target the disc works out while it
 * plays). The server resolves every target to disc title ids.
 */

import type { OpticalRefusalReason } from "./optical-error-message.ts";

/** What Scryer knows of an import's menu. */
export type DiscMenuStatus =
  "AVAILABLE" | "JAVA" | "NONE" | "UNREADABLE" | "NOT_READY";

export type MenuButtonState = "NORMAL" | "SELECTED" | "ACTIVATED";

/** A rectangle in the page's pixels. */
export type MenuRect = { x: number; y: number; width: number; height: number };

/** One PNG of the menu, drawn at `rect` on its page. */
export type MenuPicture = {
  state: MenuButtonState;
  rect: MenuRect;
  url: string;
};

export type MenuResolvedTarget = {
  kind: "TITLES" | "PAGE" | "MENU" | "UNRESOLVED";
  titleIds: readonly string[];
  chapter: number | null;
  page: number | null;
  /** The titles play one after another as a play-all: none alone. */
  playAll: boolean;
};

export type MenuTarget = {
  kind: "PLAYLIST" | "TITLE" | "PAGE" | "OBJECT" | "CHAPTER" | "MENU";
  number: number | null;
  chapter: number | null;
  computed: boolean;
  resolved: MenuResolvedTarget;
};

export type MenuButton = {
  number: number;
  autoAction: boolean;
  rect: MenuRect;
  /**
   * The part of the page's background that shows the button, when its own
   * pictures show no words; null when they do.
   */
  backgroundArea: MenuRect | null;
  pictures: readonly MenuPicture[];
  targets: readonly MenuTarget[];
};

export type MenuPage = {
  number: number;
  passesOn: boolean;
  width: number;
  height: number;
  hasBackground: boolean;
  composites: readonly MenuPicture[];
  buttons: readonly MenuButton[];
};

/** The menu's last read was refused: why, and what to say. */
export type DiscMenuStop = {
  /** The server's reason; null when it named none this client knows. */
  reason: OpticalRefusalReason | null;
  message: string;
};

/** The menu's draw stopped at its deadline; pages drawn before are kept. */
export const MENU_TIMED_OUT =
  "OPTICAL_MENU_TIMED_OUT" satisfies OpticalRefusalReason;

/** What the menu shown was drawn from. */
export type DiscMenuOrigin = "LIBRARY_FETCH" | "PARTIAL_READ" | "FULL_READ";

/** How fetching the menu ahead of the disc's read ended. */
export type DiscMenuFetch =
  | "FETCHED"
  | "NO_REGISTRATION"
  | "NOT_SUPPORTED"
  | "LIBRARY_MISSING"
  | "OPEN_FAILED"
  | "TIMED_OUT"
  | "CLIP_NOT_FOUND"
  | "DECRYPT_FAILED"
  | "SCRAMBLED"
  | "DISC_UNREADABLE"
  | "TOO_LARGE"
  | "NO_MENU"
  | "DRIVE_BUSY"
  | "HELPER_FAILED"
  | "DRIVE_NEEDED"
  | "UNDRAWABLE"
  | "FAILED";

export type DiscMenu = {
  status: DiscMenuStatus;
  pages: readonly MenuPage[];
  /** The menu language it was drawn in, a two-letter code; null if none. */
  language?: string | null;
  /** Null before it is drawn. */
  origin?: DiscMenuOrigin | null;
  /** It is being fetched from the disc ahead of the read now. */
  fetchingAhead?: boolean;
  /** Null when no such fetch ended. */
  aheadFetch?: DiscMenuFetch | null;
};

/** What a form without a menu yet says of when it comes. */
export function menuWaitKey(
  menu: Pick<DiscMenu, "fetchingAhead" | "aheadFetch"> | null,
): string {
  if (menu?.fetchingAhead) return "optical.menu.fetchingAhead";
  switch (menu?.aheadFetch) {
    case "NO_REGISTRATION":
      return "optical.menu.aheadNoRegistration";
    case "LIBRARY_MISSING":
      return "optical.menu.aheadLibraryMissing";
    default:
      return "optical.menu.pending";
  }
}

/**
 * Whether the menu can still change before the read ends: it is not here,
 * or it was fetched ahead and the read's own files draw it again.
 */
export function menuMayChange(
  menu: Pick<DiscMenu, "status" | "origin"> | null,
): boolean {
  return (
    menu === null ||
    menu.status === "NOT_READY" ||
    menu.origin === "LIBRARY_FETCH"
  );
}

/**
 * Tells one drawing of a menu from another: the address of its first
 * picture, which changes when it is drawn from other clips. Null without a
 * picture.
 */
export function menuDrawing(menu: DiscMenu | null): string | null {
  for (const page of menu?.pages ?? []) {
    const picture =
      page.composites[0] ??
      page.buttons.find((button) => button.pictures.length > 0)?.pictures[0];
    if (picture) return picture.url;
  }
  return null;
}

/** What choosing a button does in the import form. */
export type MenuButtonChoice =
  /** Selects one disc title; `chapter` is shown as information only. */
  | { kind: "TITLE"; titleId: string; chapter: number | null }
  /** Plays several disc titles in turn; selects nothing. */
  | { kind: "PLAY_ALL"; titleIds: readonly string[] }
  /** Opens another page that offers a choice. */
  | { kind: "PAGE"; page: number }
  /** Leads to nothing the form can take. */
  | { kind: "NONE" };

/** A rectangle as percentages of the page, clipped to the page. */
export type MenuRectPercent = {
  left: number;
  top: number;
  width: number;
  height: number;
};

function clamp(value: number, low: number, high: number): number {
  return Math.min(Math.max(value, low), high);
}

/**
 * Where a rectangle sits on its page as percentages, so the page scales to
 * any width with its aspect kept. A rectangle reaching past the page is
 * clipped to it; a page without a size gives an empty rectangle.
 */
export function menuRectPercent(
  rect: MenuRect,
  page: Pick<MenuPage, "width" | "height">,
): MenuRectPercent {
  if (page.width <= 0 || page.height <= 0) {
    return { left: 0, top: 0, width: 0, height: 0 };
  }
  const x0 = clamp(rect.x, 0, page.width);
  const y0 = clamp(rect.y, 0, page.height);
  const x1 = clamp(rect.x + Math.max(rect.width, 0), 0, page.width);
  const y1 = clamp(rect.y + Math.max(rect.height, 0), 0, page.height);
  return {
    left: (x0 / page.width) * 100,
    top: (y0 / page.height) * 100,
    width: ((x1 - x0) / page.width) * 100,
    height: ((y1 - y0) / page.height) * 100,
  };
}

/** The picture of `state` among `pictures`, if there is one. */
export function menuPicture(
  pictures: readonly MenuPicture[],
  state: MenuButtonState,
): MenuPicture | null {
  return pictures.find((picture) => picture.state === state) ?? null;
}

/** The pages that offer a choice, in menu order. */
export function choicePages(menu: Pick<DiscMenu, "pages">): MenuPage[] {
  return menu.pages.filter((page) => !page.passesOn);
}

/**
 * The page that offers a choice a page leads to: itself, or for a page
 * that only passes on, the page its buttons pass on to, followed as far as
 * the menu goes. Null when the chain ends nowhere or comes back on itself.
 */
export function choicePageOf(
  menu: Pick<DiscMenu, "pages">,
  pageNumber: number,
): number | null {
  const byNumber = new Map(menu.pages.map((page) => [page.number, page]));
  const seen = new Set<number>();
  let current: number | null = pageNumber;
  while (current !== null && !seen.has(current)) {
    seen.add(current);
    const page = byNumber.get(current);
    if (!page) return null;
    if (!page.passesOn) return page.number;
    current = null;
    for (const button of page.buttons) {
      const next = button.targets.find(
        (target) =>
          target.resolved.kind === "PAGE" && target.resolved.page !== null,
      );
      if (next) {
        current = next.resolved.page;
        break;
      }
    }
  }
  return null;
}

/**
 * What a button would select. The disc titles of every target count
 * together: one title selects it, several are a play-all button. Without a
 * title, a page target opens the page that offers a choice it leads to.
 */
export function menuButtonChoice(
  button: Pick<MenuButton, "targets">,
  menu: Pick<DiscMenu, "pages">,
): MenuButtonChoice {
  const titleIds: string[] = [];
  let chapter: number | null = null;
  let playAll = false;
  for (const target of button.targets) {
    if (target.resolved.kind !== "TITLES") continue;
    if (target.resolved.playAll) playAll = true;
    for (const id of target.resolved.titleIds) {
      if (!titleIds.includes(id)) titleIds.push(id);
    }
    if (chapter === null && target.resolved.chapter !== null) {
      chapter = target.resolved.chapter;
    }
  }
  if (titleIds.length === 1 && !playAll) {
    return { kind: "TITLE", titleId: titleIds[0], chapter };
  }
  if (titleIds.length > 0) return { kind: "PLAY_ALL", titleIds };
  for (const target of button.targets) {
    if (target.resolved.kind !== "PAGE" || target.resolved.page === null)
      continue;
    const page = choicePageOf(menu, target.resolved.page);
    if (page !== null) return { kind: "PAGE", page };
  }
  return { kind: "NONE" };
}

/** Whether choosing the button does something in the form. */
export function menuChoiceActs(choice: MenuButtonChoice): boolean {
  return choice.kind === "TITLE" || choice.kind === "PAGE";
}

/**
 * Whether a button is drawn in its selected look: its title is among those
 * the form has selected or highlighted.
 */
export function menuChoiceActive(
  choice: MenuButtonChoice,
  selected: ReadonlySet<string>,
): boolean {
  return choice.kind === "TITLE" && selected.has(choice.titleId);
}

/** Which page the panel shows, and the pages to go back through. */
export type MenuNavState = { page: number | null; history: number[] };

/** The first page that offers a choice, or none. */
export function menuNavStart(menu: Pick<DiscMenu, "pages">): MenuNavState {
  return { page: choicePages(menu)[0]?.number ?? null, history: [] };
}

/** Open a page that offers a choice, remembering the one left. */
export function menuNavOpen(
  state: MenuNavState,
  menu: Pick<DiscMenu, "pages">,
  page: number,
): MenuNavState {
  if (page === state.page) return state;
  if (!choicePages(menu).some((candidate) => candidate.number === page)) {
    return state;
  }
  return {
    page,
    history:
      state.page === null ? state.history : [...state.history, state.page],
  };
}

/** Go back to the page shown before this one. */
export function menuNavBack(state: MenuNavState): MenuNavState {
  if (state.history.length === 0) return state;
  return {
    page: state.history[state.history.length - 1],
    history: state.history.slice(0, -1),
  };
}

/**
 * Keep the panel's place when the menu is read again: pages it no longer
 * offers leave the history, and a missing current page returns to the
 * first.
 */
export function menuNavReconcile(
  state: MenuNavState,
  menu: Pick<DiscMenu, "pages">,
): MenuNavState {
  const known = new Set(choicePages(menu).map((page) => page.number));
  if (state.page === null || !known.has(state.page)) {
    return menuNavStart(menu);
  }
  const history = state.history.filter((page) => known.has(page));
  return history.length === state.history.length
    ? state
    : { page: state.page, history };
}

/** The page the panel shows, if the menu offers it. */
export function menuPageByNumber(
  menu: Pick<DiscMenu, "pages">,
  page: number | null,
): MenuPage | null {
  if (page === null) return null;
  return (
    choicePages(menu).find((candidate) => candidate.number === page) ?? null
  );
}

/** A button of a page that offers a choice, as it is drawn there. */
export type MenuButtonPlace = { page: MenuPage; button: MenuButton };

/**
 * The first button, in menu order, that selects each disc title: the
 * picture the mapping table shows beside the title it leads to.
 */
export function titleButtons(
  menu: Pick<DiscMenu, "pages">,
): ReadonlyMap<string, MenuButtonPlace> {
  const found = new Map<string, MenuButtonPlace>();
  for (const page of choicePages(menu)) {
    for (const button of page.buttons) {
      const choice = menuButtonChoice(button, menu);
      if (choice.kind === "TITLE" && !found.has(choice.titleId)) {
        found.set(choice.titleId, { page, button });
      }
    }
  }
  return found;
}
