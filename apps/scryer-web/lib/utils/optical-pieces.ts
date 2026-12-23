/**
 * One disc title taken as several episodes: a run of whole chapters of a
 * title is listed, linked and imported as a disc title of its own. The disc's
 * menu gives the runs, or the operator ticks the chapters the episodes start
 * at. This module holds the ids of such runs, the split the operator sees and
 * changes, and what a change leaves of the episodes linked before it. Nothing
 * here looks at how long a title or chapter plays.
 */

import type {
  OpticalChapterCut,
  OpticalChapterRange,
  OpticalSplitStatus,
  OpticalTitleChapter,
  OpticalTitlePart,
  OpticalTitlePiecesInput,
} from "./optical-piece-types.ts";
import type { OpticalEpisodeAssignments } from "./optical-mapping.ts";
import type { DiscMenu, MenuResolvedTarget } from "./optical-menu.ts";

type Translate = (
  key: string,
  values?: Record<string, string | number>,
) => string;

/** What a disc title's id names. */
export type DiscTitleId =
  | { kind: "WHOLE"; titleId: string }
  /** One play item of a playlist, by its place from 1: `00001.2`. */
  | { kind: "PLAY_ITEM"; titleId: string; place: number }
  /** A run of chapters, from 1, both ends included: `1.6-10`. */
  | { kind: "CHAPTERS"; titleId: string; first: number; last: number };

const CHAPTERS_ID = /^(.+)\.([1-9]\d*)-([1-9]\d*)$/;
const PLAY_ITEM_ID = /^(.+)\.([1-9]\d*)$/;

/** Read a disc title's id; one in no form of a part names a whole title. */
export function parseDiscTitleId(id: string): DiscTitleId {
  const run = CHAPTERS_ID.exec(id);
  if (run) {
    return {
      kind: "CHAPTERS",
      titleId: run[1],
      first: Number(run[2]),
      last: Number(run[3]),
    };
  }
  const item = PLAY_ITEM_ID.exec(id);
  if (item) {
    return { kind: "PLAY_ITEM", titleId: item[1], place: Number(item[2]) };
  }
  return { kind: "WHOLE", titleId: id };
}

/** Write a disc title's id. */
export function formatDiscTitleId(id: DiscTitleId): string {
  switch (id.kind) {
    case "WHOLE":
      return id.titleId;
    case "PLAY_ITEM":
      return `${id.titleId}.${id.place}`;
    case "CHAPTERS":
      return `${id.titleId}.${id.first}-${id.last}`;
  }
}

/** "31–32, 40": chapter runs as numbers. */
export function chapterRanges(ranges: readonly OpticalChapterRange[]): string {
  return ranges
    .map(({ first, last }) =>
      first === last ? `${first}` : `${first}–${last}`,
    )
    .join(", ");
}

/** A disc title's name: "Title 1", or "Title 1, chapters 6–10" for a run. */
export function discTitleName(id: string, t: Translate): string {
  const parsed = parseDiscTitleId(id);
  return parsed.kind === "CHAPTERS"
    ? t(
        parsed.first === parsed.last
          ? "optical.split.chapterOf"
          : "optical.split.chaptersOf",
        {
          title: t("mediaFile.discTitleIdentity", { id: parsed.titleId }),
          chapters: chapterRanges([parsed]),
        },
      )
    : t("mediaFile.discTitleIdentity", { id });
}

/** A chapter's start on the title's timeline: "0:23:08". */
export function chapterStartTime(seconds: number): string {
  const whole = Math.max(0, Math.floor(seconds));
  const two = (value: number) => String(value).padStart(2, "0");
  return `${Math.floor(whole / 3600)}:${two(Math.floor((whole % 3600) / 60))}:${two(whole % 60)}`;
}

/**
 * How a title is split: the chapters its parts start at, in order, and the
 * last chapter the last part plays, null for the title's own last. Without a
 * start the title is kept whole.
 */
export type TitleSplit = {
  firstChapters: readonly number[];
  lastChapter: number | null;
};

export const WHOLE_TITLE: TitleSplit = { firstChapters: [], lastChapter: null };

/** A title of the list, as far as its split is concerned. */
export type SplitTitle = {
  id: string;
  partOf?: OpticalTitlePart | null;
  chapters?: readonly OpticalTitleChapter[];
  splitStatus?: OpticalSplitStatus | null;
};

/** A listed run of chapters, with its own id. */
export type ListedPiece = OpticalChapterRange & { id: string };

/** The ids of the parts a split makes, or the title's own when it is whole. */
export function splitTitleIds(
  titleId: string,
  split: TitleSplit,
  chapterCount: number,
): string[] {
  if (split.firstChapters.length === 0) return [titleId];
  const end = split.lastChapter ?? chapterCount;
  return split.firstChapters.map((first, index) =>
    formatDiscTitleId({
      kind: "CHAPTERS",
      titleId,
      first,
      last: (split.firstChapters[index + 1] ?? end + 1) - 1,
    }),
  );
}

/** Each split title's chapter runs among `titles`, by title id, in order. */
export function listedPieces(
  titles: readonly SplitTitle[],
): Map<string, ListedPiece[]> {
  const pieces = new Map<string, ListedPiece[]>();
  for (const { id, partOf } of titles) {
    if (!partOf?.chapters) continue;
    const { first, last } = partOf.chapters;
    const list = pieces.get(partOf.titleId);
    if (list) list.push({ id, first, last });
    else pieces.set(partOf.titleId, [{ id, first, last }]);
  }
  for (const list of pieces.values()) list.sort((a, b) => a.first - b.first);
  return pieces;
}

/**
 * Whether a change of splits took `titleId` away as a title to give episodes
 * to: a run of chapters no longer listed, or a title now listed as its runs.
 */
export function splitAway(
  titleId: string,
  titles: readonly SplitTitle[],
): boolean {
  return parseDiscTitleId(titleId).kind === "CHAPTERS"
    ? !titles.some((title) => title.id === titleId)
    : listedPieces(titles).has(titleId);
}

/**
 * The split that gives every run in `runs`. Chapters between two of them,
 * which nothing named, are a part of their own.
 */
function splitOfRuns(runs: readonly OpticalChapterRange[]): TitleSplit {
  if (runs.length === 0) return WHOLE_TITLE;
  const last = runs.reduce((most, run) => Math.max(most, run.last), 0);
  const starts = new Set<number>();
  for (const run of runs) {
    starts.add(run.first);
    if (run.last < last) starts.add(run.last + 1);
  }
  return {
    firstChapters: [...starts].sort((a, b) => a - b),
    lastChapter: last,
  };
}

/** The split shown for a title: that of its listed parts. */
export function shownSplit(
  title: SplitTitle,
  pieces: ReadonlyMap<string, readonly OpticalChapterRange[]>,
): TitleSplit {
  const split = splitOfRuns(pieces.get(title.id) ?? []);
  return split.lastChapter === title.chapters?.length
    ? { ...split, lastChapter: null }
    : split;
}

/**
 * The splits that list every chapter run among `ids`, by title id: a
 * confirmed selection is shown again from its ids alone.
 */
export function splitsOfIds(ids: readonly string[]): Map<string, TitleSplit> {
  const runs = new Map<string, OpticalChapterRange[]>();
  for (const id of ids) {
    const parsed = parseDiscTitleId(id);
    if (parsed.kind !== "CHAPTERS") continue;
    const own = runs.get(parsed.titleId);
    if (own) own.push(parsed);
    else runs.set(parsed.titleId, [parsed]);
  }
  return new Map(
    [...runs].map(([titleId, own]) => [titleId, splitOfRuns(own)] as const),
  );
}

/** Whether a part can start at a chapter that cuts this way. */
export function cutPossible(cut: OpticalChapterCut): boolean {
  switch (cut) {
    case "CLEAN":
    case "INSIDE_VIDEO_OBJECT":
      return true;
    case "NOT_POSSIBLE":
      return false;
  }
}

/** Whether the title can be split at one of its chapters at all. */
export function titleCanBeSplit(title: SplitTitle): boolean {
  return (
    !title.partOf &&
    title.splitStatus !== "NOT_SPLITTABLE" &&
    (title.chapters ?? []).some(
      (chapter) => chapter.number > 1 && cutPossible(chapter.cut),
    )
  );
}

/** The chapters ticked as starts: a whole title starts at its first. */
export function splitStarts(split: TitleSplit): readonly number[] {
  return split.firstChapters.length > 0 ? split.firstChapters : [1];
}

/** A split that takes the title from start to end is the whole title. */
function normalSplit(split: TitleSplit): TitleSplit {
  return split.firstChapters.length === 1 &&
    split.firstChapters[0] === 1 &&
    split.lastChapter === null
    ? WHOLE_TITLE
    : split;
}

/**
 * Tick or untick a chapter as a start. The last start stays: a title without
 * one is the whole title, which has its own control. A start after the last
 * chapter used takes the title to its end again.
 */
export function toggleSplitStart(
  split: TitleSplit,
  chapter: number,
): TitleSplit {
  const starts = splitStarts(split);
  if (starts.includes(chapter)) {
    if (starts.length === 1) return split;
    return normalSplit({
      ...split,
      firstChapters: starts.filter((each) => each !== chapter),
    });
  }
  return normalSplit({
    firstChapters: [...starts, chapter].sort((a, b) => a - b),
    lastChapter:
      split.lastChapter !== null && split.lastChapter < chapter
        ? null
        : split.lastChapter,
  });
}

/** End the last part at `chapter`; the title's own last leaves none out. */
export function endSplitAt(
  split: TitleSplit,
  chapter: number,
  chapterCount: number,
): TitleSplit {
  return normalSplit({
    firstChapters: splitStarts(split),
    lastChapter: chapter >= chapterCount ? null : chapter,
  });
}

/**
 * The chapters the last part can end at: from its own start on, where the
 * chapter after can be cut from it.
 */
export function splitEnds(
  split: TitleSplit,
  chapters: readonly OpticalTitleChapter[],
): number[] {
  const lastStart = splitStarts(split).at(-1) ?? 1;
  return chapters.flatMap(({ number }, index) => {
    if (number < lastStart) return [];
    const next = chapters[index + 1];
    return next === undefined || cutPossible(next.cut) ? [number] : [];
  });
}

/** What the listing is asked for; null leaves every title to the menu. */
export function splitsInput(
  splits: ReadonlyMap<string, TitleSplit>,
): OpticalTitlePiecesInput[] | null {
  if (splits.size === 0) return null;
  return [...splits].map(([titleId, split]) => ({
    titleId,
    firstChapters: [...split.firstChapters],
    lastChapter: split.lastChapter,
  }));
}

/**
 * The splits a new listing asks for: those chosen here, and what is shown now
 * for a title that holds episodes, itself or on its parts. A menu that
 * arrives later so never takes a title from under the operator's episodes.
 * `except` follows the menu again whatever it holds.
 */
export function splitsToList(
  chosen: ReadonlyMap<string, TitleSplit>,
  titles: readonly SplitTitle[],
  assignments: OpticalEpisodeAssignments,
  except: string | null = null,
): Map<string, TitleSplit> {
  const splits = new Map(chosen);
  if (except !== null) splits.delete(except);
  const held = new Set<string>();
  for (const [id, episodeIds] of assignments) {
    const parsed = parseDiscTitleId(id);
    if (episodeIds.length > 0 && parsed.kind !== "PLAY_ITEM") {
      held.add(parsed.titleId);
    }
  }
  const pieces = listedPieces(titles);
  for (const title of titles) {
    if (splits.has(title.id) || title.id === except || !held.has(title.id)) {
      continue;
    }
    if (titleCanBeSplit(title)) splits.set(title.id, shownSplit(title, pieces));
  }
  return splits;
}

/**
 * What a new listing leaves of the assignments: an episode stays unless its
 * disc title is gone, or was split into parts that take the episodes now.
 * With more titles to list, only a title the asked splits replace is known
 * to be gone. `kept` stay whatever the listing says.
 */
export function assignmentsAfterListing(
  assignments: OpticalEpisodeAssignments,
  listing: {
    titles: readonly SplitTitle[];
    hasNextPage: boolean;
    splits: ReadonlyMap<string, TitleSplit>;
  },
  kept: ReadonlySet<string> = new Set(),
): { next: OpticalEpisodeAssignments; cleared: string[] } {
  const listed = new Map(listing.titles.map((title) => [title.id, title]));
  const pieces = listedPieces(listing.titles);
  const stays = (id: string): boolean => {
    if (pieces.has(id)) return false;
    if (listed.has(id) || kept.has(id)) return true;
    if (!listing.hasNextPage) return false;
    const { titleId } = parseDiscTitleId(id);
    const split = listing.splits.get(titleId);
    const chapters = listed.get(titleId)?.chapters;
    return (
      split === undefined ||
      chapters === undefined ||
      splitTitleIds(titleId, split, chapters.length).includes(id)
    );
  };
  const cleared: string[] = [];
  const next = new Map<string, readonly string[]>();
  for (const [id, episodeIds] of assignments) {
    if (stays(id)) next.set(id, episodeIds);
    else cleared.push(...episodeIds);
  }
  return next.size === assignments.size
    ? { next: assignments, cleared: [] }
    : { next, cleared };
}

/**
 * Whether a title's split may change once the menu, or its text, is read, so
 * the titles are worth listing again then: the text of the buttons can tell
 * apart what the chapters they lead to do not.
 */
export function splitAwaitsMenu(status: OpticalSplitStatus): boolean {
  switch (status) {
    case "MENU_NOT_READ":
    case "STARTS_UNCLEAR":
      return true;
    case "SPLIT":
    case "NO_MENU":
    case "NO_CHAPTER_BUTTONS":
    case "SEPARATE_TITLES":
    case "NOT_SPLITTABLE":
      return false;
  }
}

/** What to say of a title that is not split; null when it is. */
export function splitStatusKey(status: OpticalSplitStatus): string | null {
  switch (status) {
    case "SPLIT":
      return null;
    case "NO_MENU":
      return "optical.split.noMenu";
    case "MENU_NOT_READ":
      return "optical.split.menuNotRead";
    case "NO_CHAPTER_BUTTONS":
      return "optical.split.noChapterButtons";
    case "STARTS_UNCLEAR":
      return "optical.split.startsUnclear";
    case "SEPARATE_TITLES":
      return "optical.split.separateTitles";
    case "NOT_SPLITTABLE":
      return "optical.split.notSplittable";
  }
}

/**
 * The title whose missing split is said in the list itself: the only one the
 * episodes could be on. Among several titles it is said where one is split.
 */
export function onlyWholeTitle(titles: readonly SplitTitle[]): string | null {
  return titles.length === 1 && !titles[0].partOf ? titles[0].id : null;
}

/** The listed run that holds `chapter`, a chapter of the whole title. */
function pieceAt(
  runs: readonly ListedPiece[],
  chapter: number,
): ListedPiece | undefined {
  return runs.find((run) => run.first <= chapter && chapter <= run.last);
}

type PlayableTitle = SplitTitle & { playAll?: boolean };

/** Where a menu target leads once its title is split as listed. */
function targetOnPieces(
  resolved: MenuResolvedTarget,
  titles: ReadonlyMap<string, PlayableTitle>,
  pieces: ReadonlyMap<string, readonly ListedPiece[]>,
): MenuResolvedTarget {
  if (resolved.kind !== "TITLES" || resolved.titleIds.length !== 1) {
    return resolved;
  }
  const id = parseDiscTitleId(resolved.titleIds[0]);
  const title = titles.get(id.titleId);
  if (id.kind === "PLAY_ITEM" || !title) return resolved;
  // The chapter of the whole title: the server counts from the run's start.
  const chapter =
    id.kind === "CHAPTERS"
      ? id.first + (resolved.chapter ?? 1) - 1
      : resolved.chapter;
  const runs = pieces.get(id.titleId);
  if (!runs) {
    // The menu's own runs are not listed: the title is kept whole.
    return id.kind === "WHOLE"
      ? resolved
      : {
          ...resolved,
          titleIds: [id.titleId],
          chapter,
          playAll: title.playAll ?? false,
        };
  }
  // The title from its start plays every run in turn.
  if (chapter === null) return { ...resolved, playAll: true };
  const run = pieceAt(runs, chapter);
  return run
    ? {
        ...resolved,
        titleIds: [run.id],
        chapter: chapter - run.first + 1,
        playAll: false,
      }
    : // No run plays this chapter.
      { ...resolved, kind: "UNRESOLVED", titleIds: [], chapter: null };
}

/**
 * The menu with every button leading to the listed run that holds its
 * chapter. The server resolves a button to the runs it takes from the menu;
 * the operator may have split the title elsewhere.
 */
export function menuOnPieces(
  menu: DiscMenu,
  titles: readonly PlayableTitle[],
): DiscMenu {
  const byId = new Map(titles.map((title) => [title.id, title]));
  const pieces = listedPieces(titles);
  const namesRun = (button: DiscMenu["pages"][number]["buttons"][number]) =>
    button.targets.some(({ resolved }) =>
      resolved.titleIds.some((id) => parseDiscTitleId(id).kind === "CHAPTERS"),
    );
  if (
    pieces.size === 0 &&
    !menu.pages.some((page) => page.buttons.some(namesRun))
  ) {
    return menu;
  }
  return {
    ...menu,
    pages: menu.pages.map((page) => ({
      ...page,
      buttons: page.buttons.map((button) => ({
        ...button,
        targets: button.targets.map((target) => ({
          ...target,
          resolved: targetOnPieces(target.resolved, byId, pieces),
        })),
      })),
    })),
  };
}
