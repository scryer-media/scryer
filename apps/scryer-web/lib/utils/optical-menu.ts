/**
 * A disc's menu as the mapping screen draws it: pages in the disc's own
 * coordinates, each with a background still and buttons drawn over it, and
 * what each button leads to. Menus are read from the disc, never run, so a
 * target the disc only works out while it plays stays unresolved.
 */

/** Whether a disc's menu could be read, and why not. */
export type DiscMenuStatus = "AVAILABLE" | "JAVA" | "NONE" | "UNREADABLE";

/**
 * What a button's target names: a Blu-ray playlist, a disc title, a chapter
 * of a title, a DVD menu that was not read as a page, a menu page, or a
 * movie object the reader did not follow further.
 */
export type MenuTargetKind =
  "PLAYLIST" | "TITLE" | "CHAPTER" | "MENU" | "PAGE" | "OBJECT";

/** The title number of a disc's top menu. */
export const MENU_TITLE_TOP_MENU = 0;
/** The title number of a disc's first play. */
export const MENU_TITLE_FIRST_PLAY = 0xffff;

/** One thing a button leads to. */
export type MenuTarget = {
  kind: MenuTargetKind;
  /**
   * The playlist, title, page or object number. A chapter's title, and for
   * a title 0 is the top menu and 0xffff the first play.
   */
  number: number;
  /** The chapter a CHAPTER target starts at. */
  chapter: number | null;
  /** The title set whose menu a MENU target opens; 0 for the disc's own. */
  titleSet: number | null;
  /** The audio stream the button selects, if it selects one. */
  audio: number | null;
  /** The subtitle stream the button selects, if it selects one. */
  subtitle: number | null;
  /** The disc works the target out while it plays; it is not resolved. */
  computed: boolean;
};

/** A rectangle in page coordinates. */
export type MenuRect = { x: number; y: number; width: number; height: number };

/** A button's pictures: as drawn, while highlighted, and while pressed. */
export type MenuButton = {
  id: number;
  rect: MenuRect;
  imageUrl: string | null;
  selectedImageUrl: string | null;
  activatedImageUrl: string | null;
  targets: readonly MenuTarget[];
};

/** The whole page with every button drawn in one state. */
export type MenuPageComposites = {
  normal: string | null;
  selected: string | null;
  activated: string | null;
};

export type MenuPage = {
  id: number;
  width: number;
  height: number;
  backgroundUrl: string | null;
  composites: MenuPageComposites;
  /** The program chain the page belongs to (DVD). */
  programChain: number | null;
  buttons: readonly MenuButton[];
};

export type DiscMenu = {
  status: DiscMenuStatus;
  pages: readonly MenuPage[];
};

/** A disc title a button can start, as the mapping table names it. */
export type MenuDiscTitle = {
  id: string;
  /** The playlist the title plays (Blu-ray). */
  playlist: number | null;
  /** The title's number on the disc (DVD, or a Blu-ray index title). */
  titleNumber: number | null;
};

/** A menu a button opens that was not read as a page. */
export type MenuLink =
  | { kind: "TOP_MENU" }
  | { kind: "FIRST_PLAY" }
  | { kind: "MENU"; titleSet: number | null };

/** A button's targets, sorted into what the panel and the table act on. */
export type MenuButtonResolution = {
  /** The disc titles the button starts, in target order, without repeats. */
  titleIds: string[];
  /** The chapter a title starts at, by title id, when a chapter target names it. */
  chapters: Record<string, number>;
  /** The menu pages the button opens, that the menu has. */
  pageIds: number[];
  /** The menus it opens that were not read as pages, in target order. */
  menus: MenuLink[];
  /**
   * Targets that lead to no known title or page: computed ones, movie
   * objects the reader did not follow further, and numbers the disc does
   * not have.
   */
  unresolved: MenuTarget[];
};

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
 * Where a button sits on its page as percentages, so the page scales to any
 * width with its aspect kept. A rectangle reaching past the page is clipped
 * to it; a page without a size gives an empty rectangle.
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

/** A rectangle in pixels for a page drawn `containerWidth` pixels wide. */
export function scaleMenuRect(
  rect: MenuRect,
  page: Pick<MenuPage, "width" | "height">,
  containerWidth: number,
): MenuRect {
  const percent = menuRectPercent(rect, page);
  const containerHeight =
    page.width > 0 ? (containerWidth * page.height) / page.width : 0;
  return {
    x: (percent.left / 100) * containerWidth,
    y: (percent.top / 100) * containerHeight,
    width: (percent.width / 100) * containerWidth,
    height: (percent.height / 100) * containerHeight,
  };
}

/**
 * Sort a button's targets into the titles it starts, the pages and menus it
 * opens and what stays unresolved. A computed target is never matched to a
 * title. A chapter resolves to its title, with the chapter kept beside it.
 */
export function resolveMenuButton(
  button: Pick<MenuButton, "targets">,
  titles: readonly MenuDiscTitle[],
  pages: readonly Pick<MenuPage, "id">[],
): MenuButtonResolution {
  const byPlaylist = new Map<number, string[]>();
  const byNumber = new Map<number, string[]>();
  for (const title of titles) {
    if (title.playlist !== null) {
      const list = byPlaylist.get(title.playlist) ?? [];
      list.push(title.id);
      byPlaylist.set(title.playlist, list);
    }
    if (title.titleNumber !== null) {
      const list = byNumber.get(title.titleNumber) ?? [];
      list.push(title.id);
      byNumber.set(title.titleNumber, list);
    }
  }
  const pageIds = new Set(pages.map((page) => page.id));

  const titleIds: string[] = [];
  const chapters: Record<string, number> = {};
  const seenTitles = new Set<string>();
  const openedPages: number[] = [];
  const menus: MenuLink[] = [];
  const unresolved: MenuTarget[] = [];
  for (const target of button.targets) {
    if (target.computed) {
      unresolved.push(target);
      continue;
    }
    if (target.kind === "MENU") {
      menus.push({ kind: "MENU", titleSet: target.titleSet });
      continue;
    }
    if (target.kind === "TITLE" && target.number === MENU_TITLE_TOP_MENU) {
      menus.push({ kind: "TOP_MENU" });
      continue;
    }
    if (target.kind === "TITLE" && target.number === MENU_TITLE_FIRST_PLAY) {
      menus.push({ kind: "FIRST_PLAY" });
      continue;
    }
    if (target.kind === "PAGE") {
      if (pageIds.has(target.number)) {
        if (!openedPages.includes(target.number)) {
          openedPages.push(target.number);
        }
      } else {
        unresolved.push(target);
      }
      continue;
    }
    const matches =
      target.kind === "PLAYLIST"
        ? byPlaylist.get(target.number)
        : target.kind === "TITLE" || target.kind === "CHAPTER"
          ? byNumber.get(target.number)
          : undefined;
    if (!matches || matches.length === 0) {
      unresolved.push(target);
      continue;
    }
    for (const id of matches) {
      if (
        target.kind === "CHAPTER" &&
        target.chapter !== null &&
        !(id in chapters)
      ) {
        chapters[id] = target.chapter;
      }
      if (seenTitles.has(id)) continue;
      seenTitles.add(id);
      titleIds.push(id);
    }
  }
  return { titleIds, chapters, pageIds: openedPages, menus, unresolved };
}

/** Which menu page the panel shows, and the pages to go back through. */
export type MenuNavState = { pageId: number | null; history: number[] };

/** The first page of a menu, or none when it has no pages. */
export function menuNavStart(menu: Pick<DiscMenu, "pages">): MenuNavState {
  return { pageId: menu.pages[0]?.id ?? null, history: [] };
}

/** Open a page of the menu, remembering the one left. */
export function menuNavOpen(
  state: MenuNavState,
  menu: Pick<DiscMenu, "pages">,
  pageId: number,
): MenuNavState {
  if (pageId === state.pageId) return state;
  if (!menu.pages.some((page) => page.id === pageId)) return state;
  return {
    pageId,
    history:
      state.pageId === null ? state.history : [...state.history, state.pageId],
  };
}

/** Go back to the page shown before this one. */
export function menuNavBack(state: MenuNavState): MenuNavState {
  if (state.history.length === 0) return state;
  return {
    pageId: state.history[state.history.length - 1],
    history: state.history.slice(0, -1),
  };
}

/**
 * Keep the panel's place when the menu is read again: pages it no longer has
 * leave the history, and a missing current page returns to the first page.
 */
export function menuNavReconcile(
  state: MenuNavState,
  menu: Pick<DiscMenu, "pages">,
): MenuNavState {
  const known = new Set(menu.pages.map((page) => page.id));
  if (state.pageId === null || !known.has(state.pageId)) {
    return menuNavStart(menu);
  }
  const history = state.history.filter((id) => known.has(id));
  return history.length === state.history.length
    ? state
    : { pageId: state.pageId, history };
}

/** The page the panel shows, if the menu has it. */
export function menuPageById(
  menu: Pick<DiscMenu, "pages">,
  pageId: number | null,
): MenuPage | null {
  if (pageId === null) return null;
  return menu.pages.find((page) => page.id === pageId) ?? null;
}
