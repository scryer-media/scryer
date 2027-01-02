/**
 * A disc's menu as the import form uses it: an aid to choosing the disc's
 * titles, never a player. Pages that only pass on to another are skipped,
 * and a button stands for what it would select: one disc title, another
 * page of the menu, or nothing the form can take (a play-all button, a
 * menu Scryer did not read as a page, a target the disc works out while it
 * plays). The server resolves every target to disc title ids.
 */

import type { OpticalReadCause } from "../graphql/optical.ts";
import { formatByteCount } from "./byte-size.ts";
import type { OpticalRefusalReason } from "./optical-error-message.ts";

/** What Scryer knows of an import's menu. */
export type DiscMenuStatus =
  "AVAILABLE" | "JAVA" | "NONE" | "UNREADABLE" | "NOT_READY";

export type MenuButtonState = "NORMAL" | "SELECTED";

/** Whether a page's still has the video frame the page is drawn over. */
export type MenuBackground = "INCLUDED" | "MISSING" | "NONE";

/** A rectangle in the page's pixels. */
export type MenuRect = { x: number; y: number; width: number; height: number };

/** One picture of the menu, drawn at `rect` on its page. */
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
  /**
   * The numbers, from 1, of the streams and the angle the button newly
   * selects on the way; null where it selects none, which is neither "none"
   * nor the disc's default. A subtitle's number does not say it is shown.
   */
  audio: number | null;
  subtitle: number | null;
  angle: number | null;
  computed: boolean;
  resolved: MenuResolvedTarget;
};

/** What the outcome of a DVD's button hangs on, so that it selects nothing. */
export type MenuDependsOn =
  | "RESUME"
  | "BEFORE"
  | "RANDOM"
  | "TIMER"
  | "SELECTION"
  | "POSITION"
  | "UNREAD"
  | "NOWHERE"
  | "LIMIT"
  | "UNKNOWN";

export type MenuButton = {
  number: number;
  autoAction: boolean;
  rect: MenuRect;
  /**
   * The part of the page's still that shows the button's words, when they
   * stand beside it; null when its own place shows them.
   */
  wordsArea: MenuRect | null;
  pictures: readonly MenuPicture[];
  targets: readonly MenuTarget[];
  /** The words a Java menu's program wrote on it, which no picture shows. */
  written?: string | null;
  /**
   * The edge of the page a Java menu moves on to another page over: the
   * button stands for that and is none of the disc's own.
   */
  edge?: "LEFT" | "RIGHT" | "TOP" | "BOTTOM" | null;
  /** Why what a DVD's button leads to is not settled. */
  dependsOn?: MenuDependsOn | null;
};

export type MenuPage = {
  number: number;
  passesOn: boolean;
  width: number;
  height: number;
  /** The shape a DVD's page is shown in; null when its size gives it. */
  aspect?: "STANDARD" | "WIDE" | null;
  background: MenuBackground;
  /** The whole page with nothing chosen; null when none could be made. */
  still: MenuPicture | null;
  buttons: readonly MenuButton[];
};

/** The menu's last read was refused: why, and what to say. */
export type DiscMenuStop = {
  /** The server's reason; null when it named none this client knows. */
  reason: OpticalRefusalReason | null;
  message: string;
};

/** What the menu shown was drawn from, on its worker. */
export type DiscMenuOrigin = "LIBRARY_FETCH" | "PARTIAL_READ" | "FULL_READ";

/** How fetching the menu ahead of the disc's read ended. */
export type DiscMenuFetch =
  | "FETCHED"
  | "NO_REGISTRATION"
  | "NOT_SUPPORTED"
  | "LIBRARY_MISSING"
  | "LIBRARY_NOT_LOADED"
  | "WORKER_FFMPEG_UNSUPPORTED"
  | "OPEN_FAILED"
  | "TIMED_OUT"
  | "STALLED"
  | "CLIP_NOT_FOUND"
  | "DECRYPT_FAILED"
  | "SCRAMBLED"
  | "DISC_UNREADABLE"
  | "TOO_LARGE"
  | "NO_ROOM"
  | "NO_MENU"
  | "DRIVE_BUSY"
  | "HELPER_FAILED"
  | "DRIVE_NEEDED"
  | "UNDRAWABLE"
  | "FAILED";

/** Why a disc's menu gave no pages. */
export type MenuPagesFault =
  | "NO_MENU"
  | "FILE_MISSING"
  | "FILE_UNREADABLE"
  | "SCRAMBLED"
  | "FILE_MALFORMED"
  | "MENU_MALFORMED"
  | "CODE_MALFORMED"
  | "CODE_UNSUPPORTED"
  | "LIMIT_REACHED"
  | "NO_JAVA_TITLE"
  | "PROGRAM_ENDED"
  | "NO_PAGE"
  | "FAILED";

/** How a worker's work on a disc's menu went; its pages are the menu's. */
export type MenuPagesOutcome = {
  state: "COMPLETE" | "PARTIAL" | "FAILED" | "UNKNOWN";
  failure: MenuPagesFault | null;
  /** For a failure, the file at fault, where the worker told. */
  cause?: OpticalReadCause | null;
};

/** How far the long part of a running fetch of the menu has come. */
export type MenuFetchProgress = {
  phase: "READING_PROTECTED_MENU";
  /** Long scalars, as the API sends them. */
  readBytes: number | string;
  totalBytes: number | string;
};

export type DiscMenu = {
  status: DiscMenuStatus;
  pages: readonly MenuPage[];
  /** The menu language it was drawn in, a two-letter code; null if none. */
  language?: string | null;
  /** Null before it is drawn. */
  origin?: DiscMenuOrigin | null;
  /** A worker is fetching and drawing it ahead of the read now. */
  fetchingAhead?: boolean;
  /** How far that has come; null while its worker tells nothing of it. */
  aheadFetchProgress?: MenuFetchProgress | null;
  /** Null when no such fetch ended. */
  aheadFetch?: DiscMenuFetch | null;
  /** Why it ended so, where its worker told. */
  aheadFetchCause?: OpticalReadCause | null;
  /** How a worker's work on the menu went; null before one told. */
  pagesOutcome?: MenuPagesOutcome | null;
};

/**
 * How much of a protected menu its worker has read from the disc, of how
 * much; null unless it is reading it now.
 */
export function protectedMenuRead(
  menu: Pick<DiscMenu, "fetchingAhead" | "aheadFetchProgress"> | null,
): { read: string; total: string } | null {
  const progress = menu?.fetchingAhead ? menu.aheadFetchProgress : null;
  if (progress?.phase !== "READING_PROTECTED_MENU") return null;
  const [read, total] = [
    Number(progress.readBytes),
    Number(progress.totalBytes),
  ];
  return read < total
    ? { read: formatByteCount(read), total: formatByteCount(total) }
    : null;
}

/**
 * What a form without a menu yet says of when it comes, with the values of
 * `protectedMenuRead`; null before the menu was first read.
 */
export function menuWaitKey(
  menu: Pick<
    DiscMenu,
    "fetchingAhead" | "aheadFetchProgress" | "aheadFetch"
  > | null,
): string {
  if (menu === null) return "label.loading";
  if (protectedMenuRead(menu)) return "optical.menu.fetchingProtected";
  if (menu.fetchingAhead) return "optical.menu.fetchingAhead";
  switch (menu.aheadFetch) {
    case "NO_REGISTRATION":
      return "optical.menu.aheadNoRegistration";
    case "LIBRARY_MISSING":
      return "optical.menu.aheadLibraryMissing";
    case "LIBRARY_NOT_LOADED":
      return "optical.menu.aheadLibraryNotLoaded";
    case "NO_ROOM":
      return "optical.menu.aheadNoRoom";
    case "SCRAMBLED":
      return "optical.menu.aheadCopyProtected";
    case "STALLED":
      return "optical.menu.aheadStalled";
    case "WORKER_FFMPEG_UNSUPPORTED":
      return "optical.refusal.workerFfmpegUnsupported";
    default:
      return "optical.menu.pending";
  }
}

/**
 * What a form says of a disc's menu none of whose pages can be shown, once
 * nothing more is on its way.
 */
export function menuMissingKey(
  menu: Pick<DiscMenu, "status" | "pagesOutcome">,
): string {
  if (menu.status === "NONE") return "optical.menu.none";
  // It has pages, and none offers a choice.
  if (menu.status === "AVAILABLE") return "optical.menu.nothing";
  const unknown =
    menu.status === "JAVA" ? "optical.menu.java" : "optical.menu.unreadable";
  const outcome = menu.pagesOutcome;
  if (!outcome) return unknown;
  switch (outcome.state) {
    case "COMPLETE":
      return "optical.menu.nothing";
    case "PARTIAL":
      return "optical.menu.cutShort";
    case "FAILED":
      return menuFaultKey(outcome.failure);
    case "UNKNOWN":
      return unknown;
    default:
      // A state this build does not know.
      return unknown;
  }
}

function menuFaultKey(fault: MenuPagesFault | null): string {
  switch (fault) {
    case "NO_MENU":
      return "optical.menu.none";
    case "FILE_MISSING":
    case "FILE_UNREADABLE":
    case "FILE_MALFORMED":
    case "MENU_MALFORMED":
    case "CODE_MALFORMED":
    case "NO_JAVA_TITLE":
      return "optical.menu.damaged";
    case "SCRAMBLED":
      return "optical.menu.scrambled";
    case "LIMIT_REACHED":
      return "optical.menu.limit";
    case "NO_PAGE":
      return "optical.menu.nothing";
    case "CODE_UNSUPPORTED":
    case "PROGRAM_ENDED":
    case "FAILED":
    case null:
      return "optical.menu.unreadable";
    default:
      // A reason this build does not know.
      return "optical.menu.unreadable";
  }
}

/**
 * Whether the menu can still change before the read ends: it is not here,
 * a worker is making it now, or it was fetched ahead and the read may bring
 * it again.
 */
export function menuMayChange(
  menu: Pick<DiscMenu, "status" | "origin" | "fetchingAhead"> | null,
): boolean {
  return (
    menu === null ||
    menu.status === "NOT_READY" ||
    menu.fetchingAhead === true ||
    menu.origin === "LIBRARY_FETCH"
  );
}

/** What is said of a button that selects nothing: why, where that is known. */
export function menuNothingKey(button: Pick<MenuButton, "dependsOn">): string {
  switch (button.dependsOn) {
    case undefined:
    case null:
      return "optical.menu.selectsNothing";
    case "RESUME":
      return "optical.menu.dependsOn.resume";
    case "BEFORE":
      return "optical.menu.dependsOn.before";
    case "RANDOM":
      return "optical.menu.dependsOn.random";
    case "TIMER":
      return "optical.menu.dependsOn.timer";
    case "SELECTION":
      return "optical.menu.dependsOn.selection";
    case "POSITION":
      return "optical.menu.dependsOn.position";
    case "UNREAD":
      return "optical.menu.dependsOn.unread";
    case "NOWHERE":
      return "optical.menu.dependsOn.nowhere";
    case "LIMIT":
      return "optical.menu.dependsOn.limit";
    case "UNKNOWN":
      return "optical.menu.dependsOn.unknown";
    default:
      // A reason this build does not know.
      return "optical.menu.dependsOn.unknown";
  }
}

/**
 * How wide the page is shown for its height: the shape the disc gives it, or
 * else its size's own. A DVD's pixels are not square.
 */
export function menuPageRatio(
  page: Pick<MenuPage, "width" | "height" | "aspect">,
): number {
  switch (page.aspect) {
    case "WIDE":
      return 16 / 9;
    case "STANDARD":
      return 4 / 3;
    default:
      return page.height > 0 ? page.width / page.height : 1;
  }
}

/** How wide `rect` of the page is shown for its height. */
export function menuRectRatio(
  rect: Pick<MenuRect, "width" | "height">,
  page: Pick<MenuPage, "width" | "height" | "aspect">,
): number {
  if (page.width <= 0 || page.height <= 0 || rect.height <= 0) return 1;
  return (
    (rect.width / page.width / (rect.height / page.height)) *
    menuPageRatio(page)
  );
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

/** What a button selects on the way to the title it plays. */
export type MenuSelection = Pick<MenuTarget, "audio" | "subtitle" | "angle">;

/**
 * The streams and the angle a button selects for the titles it plays: each
 * one only where all of its targets that play titles say the same. A target
 * that names a page passes on to its title, and says nothing of what plays.
 */
export function menuButtonSelection(
  button: Pick<MenuButton, "targets">,
): MenuSelection {
  const plays = button.targets.filter(
    (target) => target.resolved.kind === "TITLES",
  );
  const agreed = (of: keyof MenuSelection) => {
    const [first, ...others] = plays.map((target) =>
      target.kind === "PAGE" ? null : target[of],
    );
    return first !== undefined && others.every((other) => other === first)
      ? first
      : null;
  };
  return {
    audio: agreed("audio"),
    subtitle: agreed("subtitle"),
    angle: agreed("angle"),
  };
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

/** Where a button's tag is drawn: beside it, or in its corner. */
export type MenuTagSide = "RIGHT" | "LEFT" | "BELOW" | "ABOVE" | "INSIDE";

/** The room a tag needs beside a button, as a share of the page. */
const TAG_ROOM = { width: 10, height: 6 } as const;

const TAG_SIDES = ["RIGHT", "LEFT", "BELOW", "ABOVE"] as const;

/** Where a tag beside `place` would sit. */
function tagBox(
  place: MenuRectPercent,
  side: (typeof TAG_SIDES)[number],
): MenuRectPercent {
  const middle = place.top + (place.height - TAG_ROOM.height) / 2;
  const centre = place.left + (place.width - TAG_ROOM.width) / 2;
  switch (side) {
    case "RIGHT":
      return { ...TAG_ROOM, left: place.left + place.width, top: middle };
    case "LEFT":
      return { ...TAG_ROOM, left: place.left - TAG_ROOM.width, top: middle };
    case "BELOW":
      return { ...TAG_ROOM, left: centre, top: place.top + place.height };
    case "ABOVE":
      return { ...TAG_ROOM, left: centre, top: place.top - TAG_ROOM.height };
  }
}

function overlaps(a: MenuRectPercent, b: MenuRectPercent): boolean {
  return (
    a.left < b.left + b.width &&
    b.left < a.left + a.width &&
    a.top < b.top + b.height &&
    b.top < a.top + a.height
  );
}

/**
 * Which side of the button at `index` its tag goes on, so that the tag
 * covers neither the button's own words nor another button. Only a button
 * without room on any side takes its tag in its corner.
 */
export function menuTagSide(
  places: readonly MenuRectPercent[],
  index: number,
): MenuTagSide {
  const place = places[index];
  if (!place) return "INSIDE";
  return (
    TAG_SIDES.find((side) => {
      const box = tagBox(place, side);
      return (
        box.left >= 0 &&
        box.top >= 0 &&
        box.left + box.width <= 100 &&
        box.top + box.height <= 100 &&
        !places.some((other, at) => at !== index && overlaps(box, other))
      );
    }) ?? "INSIDE"
  );
}
