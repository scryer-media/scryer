/**
 * A disc title split by chapters, as the server lists it. A run of chapters
 * is a disc title of its own, with an id such as `1.6-10`.
 */

/** Chapters of a title, from 1, both ends included. */
export type OpticalChapterRange = { first: number; last: number };

/** What a listed title is a part of. */
export type OpticalTitlePart = {
  titleId: string;
  /** The play item, from 0; null for a run of chapters. */
  item: number | null;
  /** The chapters of the title; null for a play item. */
  chapters?: OpticalChapterRange | null;
};

/** Who said where a title's runs of chapters start. */
export type OpticalPieceOrigin = "MENU" | "OPERATOR";

/** How cleanly a title can be cut where a chapter starts. */
export type OpticalChapterCut =
  "CLEAN" | "INSIDE_VIDEO_OBJECT" | "NOT_POSSIBLE";

export type OpticalTitleChapter = {
  /** From 1. */
  number: number;
  /** Seconds from the title's start. */
  start: number;
  cut: OpticalChapterCut;
};

/** What the disc's menu says about splitting a title into episodes. */
export type OpticalSplitStatus =
  | "SPLIT"
  | "NO_MENU"
  | "MENU_NOT_READ"
  | "NO_CHAPTER_BUTTONS"
  | "STARTS_UNCLEAR"
  | "SEPARATE_TITLES"
  | "NOT_SPLITTABLE";

/**
 * How one title is listed: split where `firstChapters` says, up to
 * `lastChapter` or its end; whole when `firstChapters` is empty.
 */
export type OpticalTitlePiecesInput = {
  titleId: string;
  firstChapters: number[];
  lastChapter: number | null;
};

/** The fields above as `opticalDiscTitles` is asked for them. */
export const OPTICAL_TITLE_PIECE_FIELDS = `
      partOf { titleId item chapters { first last } }
      pieceOrigin
      unusedChapters { first last }
      chapters { number start cut }
      splitStatus`;
