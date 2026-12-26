import assert from "node:assert/strict";
import test from "node:test";
import en from "../i18n/locales/en.ts";
import { interpolate } from "../i18n/types.ts";
import { OPTICAL_REFUSAL_KEYS } from "./optical-error-message.ts";
import type { DiscMenu, MenuResolvedTarget } from "./optical-menu.ts";
import { menuButtonChoice, titleButtons } from "./optical-menu.ts";
import { opticalTitlesGrouped } from "./optical-mapping.ts";
import type { OpticalChapterCut } from "./optical-piece-types.ts";
import {
  type SplitTitle,
  type TitleSplit,
  WHOLE_TITLE,
  assignmentsAfterListing,
  chapterRanges,
  chapterStartTime,
  discTitleName,
  endSplitAt,
  formatDiscTitleId,
  listedPieces,
  menuOnPieces,
  onlyWholeTitle,
  parseDiscTitleId,
  shownSplit,
  splitAwaitsMenu,
  splitAway,
  splitEnds,
  splitStarts,
  splitTitleIds,
  splitsInput,
  splitsOfIds,
  splitsToList,
  titleCanBeSplit,
  toggleSplitStart,
} from "./optical-pieces.ts";

const t = (key: string, values?: Record<string, string | number>) =>
  interpolate(en[key as keyof typeof en] ?? key, values ?? {});

/** One title of 32 chapters: six episodes and two chapters of filler. */
const chapters = Array.from({ length: 32 }, (_, index) => ({
  number: index + 1,
  start: index * 270,
  cut: "CLEAN" as OpticalChapterCut,
}));
const SIX: TitleSplit = {
  firstChapters: [1, 6, 11, 16, 21, 26],
  lastChapter: 30,
};
const parent: SplitTitle = {
  id: "1",
  chapters,
  splitStatus: "SPLIT",
};
const pieces = (split: TitleSplit): SplitTitle[] =>
  splitTitleIds("1", split, chapters.length).map((id) => {
    const parsed = parseDiscTitleId(id);
    assert.equal(parsed.kind, "CHAPTERS");
    const { first, last } = parsed as { first: number; last: number };
    return {
      id,
      partOf: { titleId: "1", item: null, chapters: { first, last } },
    };
  });
const listed = (split: TitleSplit) => [parent, ...pieces(split)];

test("a disc title's id reads back as it was written", () => {
  for (const [id, kind] of [
    ["1", "WHOLE"],
    ["00800", "WHOLE"],
    ["00001.2", "PLAY_ITEM"],
    ["1.6-10", "CHAPTERS"],
    ["1.10-6", "CHAPTERS"],
    ["1.2.6-10", "CHAPTERS"],
    ["1.0-3", "WHOLE"],
    ["1.02", "WHOLE"],
    ["1.1-2-3", "WHOLE"],
    ["1.", "WHOLE"],
    ["", "WHOLE"],
  ] as const) {
    const parsed = parseDiscTitleId(id);
    assert.equal(parsed.kind, kind, id);
    assert.equal(formatDiscTitleId(parsed), id);
  }
  assert.deepEqual(parseDiscTitleId("1.6-10"), {
    kind: "CHAPTERS",
    titleId: "1",
    first: 6,
    last: 10,
  });
});

test("a run of chapters is named by its title and chapters", () => {
  assert.equal(discTitleName("1.6-10", t), "Title 1, chapters 6–10");
  assert.equal(discTitleName("1.6-6", t), "Title 1, chapter 6");
  assert.equal(discTitleName("00001.2", t), "Title 00001.2");
  assert.equal(
    chapterRanges([
      { first: 1, last: 2 },
      { first: 31, last: 31 },
    ]),
    "1–2, 31",
  );
  assert.equal(chapterStartTime(0), "0:00:00");
  assert.equal(chapterStartTime(8461.9), "2:21:01");
});

test("runs of chapters follow their title in chapter order", () => {
  const ids = opticalTitlesGrouped([
    ...pieces(SIX).reverse(),
    { id: "2" },
    parent,
  ]).map((title) => title.id);
  assert.deepEqual(ids, [
    "2",
    "1",
    "1.1-5",
    "1.6-10",
    "1.11-15",
    "1.16-20",
    "1.21-25",
    "1.26-30",
  ]);
});

test("the split shown is that of the listed runs", () => {
  assert.deepEqual(shownSplit(parent, listedPieces(listed(SIX))), SIX);
  assert.deepEqual(shownSplit(parent, listedPieces([parent])), WHOLE_TITLE);
  // Up to the title's own end nothing is left out.
  const toEnd = { firstChapters: [1, 17], lastChapter: null };
  assert.deepEqual(shownSplit(parent, listedPieces(listed(toEnd))), toEnd);
});

test("ticking a chapter splits there and unticking joins again", () => {
  const two = toggleSplitStart(WHOLE_TITLE, 6);
  assert.deepEqual(two, { firstChapters: [1, 6], lastChapter: null });
  assert.deepEqual(splitTitleIds("1", two, 32), ["1.1-5", "1.6-32"]);
  assert.deepEqual(toggleSplitStart(two, 6), WHOLE_TITLE);
  assert.deepEqual(toggleSplitStart(SIX, 11).firstChapters, [1, 6, 16, 21, 26]);
  // The chapters before a first start left out are in no part.
  assert.deepEqual(toggleSplitStart(two, 1), {
    firstChapters: [6],
    lastChapter: null,
  });
  // The last start stays: the whole title has its own control.
  const one = { firstChapters: [6], lastChapter: null };
  assert.equal(toggleSplitStart(one, 6), one);
  // A start past the last chapter used takes the title to its end.
  assert.deepEqual(toggleSplitStart(SIX, 31), {
    firstChapters: [1, 6, 11, 16, 21, 26, 31],
    lastChapter: null,
  });
  assert.deepEqual(splitStarts(WHOLE_TITLE), [1]);
});

test("the last part ends where the chapter after can be cut", () => {
  const some = chapters.slice(0, 6).map((chapter) => ({
    ...chapter,
    cut: chapter.number === 5 ? ("NOT_POSSIBLE" as const) : chapter.cut,
  }));
  const split = { firstChapters: [1, 3], lastChapter: null };
  assert.deepEqual(splitEnds(split, some), [3, 5, 6]);
  assert.equal(endSplitAt(split, 5, 6).lastChapter, 5);
  assert.equal(endSplitAt(split, 6, 6).lastChapter, null);
  // A whole title can leave its last chapters out too.
  assert.deepEqual(endSplitAt(WHOLE_TITLE, 5, 6), {
    firstChapters: [1],
    lastChapter: 5,
  });
});

test("the listing is asked for the chosen splits only", () => {
  assert.equal(splitsInput(new Map()), null);
  assert.deepEqual(
    splitsInput(
      new Map([
        ["1", SIX],
        ["2", WHOLE_TITLE],
      ]),
    ),
    [
      { titleId: "1", firstChapters: [1, 6, 11, 16, 21, 26], lastChapter: 30 },
      { titleId: "2", firstChapters: [], lastChapter: null },
    ],
  );
});

test("a title holding episodes keeps its split when listed again", () => {
  const held = new Map([["1.6-10", ["e2"]]]);
  assert.deepEqual(splitsToList(new Map(), listed(SIX), held).get("1"), SIX);
  assert.equal(splitsToList(new Map(), listed(SIX), new Map()).size, 0);
  // Kept whole, as it is shown, whatever a menu read later says.
  assert.deepEqual(
    splitsToList(new Map(), [parent], new Map([["1", ["e1"]]])).get("1"),
    WHOLE_TITLE,
  );
  // Asked to follow the menu, it does.
  assert.equal(
    splitsToList(new Map([["1", SIX]]), listed(SIX), held, "1").size,
    0,
  );
  // A playlist's items are not runs of its chapters.
  assert.equal(
    splitsToList(
      new Map(),
      [{ id: "00001", chapters }],
      new Map([["00001.2", ["e1"]]]),
    ).size,
    0,
  );
});

test("changing the cuts clears only episodes whose part is gone", () => {
  const assignments = new Map([
    ["1.1-5", ["e1"]],
    ["1.6-10", ["e2"]],
    ["1.11-15", ["e3"]],
    ["2", ["e4"]],
  ]);
  const joined = toggleSplitStart(SIX, 11);
  const result = assignmentsAfterListing(assignments, {
    titles: [...listed(joined), { id: "2" }],
    hasNextPage: false,
    splits: new Map([["1", joined]]),
  });
  assert.deepEqual([...result.next.keys()], ["1.1-5", "2"]);
  assert.deepEqual(result.cleared, ["e2", "e3"]);
});

test("a title split into parts gives up its own episodes", () => {
  const listing = {
    titles: listed(SIX),
    hasNextPage: false,
    splits: new Map([["1", SIX]]),
  };
  const result = assignmentsAfterListing(new Map([["1", ["e1"]]]), listing);
  assert.equal(result.next.size, 0);
  assert.deepEqual(result.cleared, ["e1"]);
});

test("with more titles to list only replaced parts are given up", () => {
  const assignments = new Map([
    ["1.1-5", ["e1"]],
    ["9", ["e9"]],
  ]);
  const result = assignmentsAfterListing(assignments, {
    titles: [parent],
    hasNextPage: true,
    splits: new Map([["1", WHOLE_TITLE]]),
  });
  assert.deepEqual([...result.next.keys()], ["9"]);
  assert.deepEqual(result.cleared, ["e1"]);
  // A part asked for that is on a later page stays.
  const later = assignmentsAfterListing(assignments, {
    titles: [parent],
    hasNextPage: true,
    splits: new Map([["1", SIX]]),
  });
  assert.equal(later.next, assignments);
});

test("a link is only told of while its title still takes episodes", () => {
  const titles = [...listed(SIX), { id: "2" }];
  assert.equal(splitAway("1.6-10", titles), false);
  assert.equal(splitAway("1.6-15", titles), true);
  assert.equal(splitAway("1", titles), true);
  assert.equal(splitAway("1", [parent]), false);
  // A title not listed for another reason was not split away.
  assert.equal(splitAway("9", titles), false);
});

test("a confirmed run stays until it was asked for", () => {
  const assignments = new Map([["1.3-7", ["e1"]]]);
  const listing = {
    titles: listed(SIX),
    hasNextPage: false,
    splits: new Map<string, TitleSplit>(),
  };
  assert.equal(
    assignmentsAfterListing(assignments, listing, new Set(["1.3-7"])).next,
    assignments,
  );
  assert.equal(assignmentsAfterListing(assignments, listing).next.size, 0);
});

test("a confirmed selection gives its splits back", () => {
  const ids = ["1.1-5", "1.11-15", "2", "00001.2"];
  const splits = splitsOfIds(ids);
  assert.deepEqual(
    [...splits],
    [["1", { firstChapters: [1, 6, 11], lastChapter: 15 }]],
  );
  const again = splitTitleIds("1", splits.get("1")!, 32);
  assert.ok(again.includes("1.1-5") && again.includes("1.11-15"));
});

test("only a title with a chapter to cut at can be split", () => {
  assert.equal(titleCanBeSplit(parent), true);
  assert.equal(
    titleCanBeSplit({ ...parent, splitStatus: "NOT_SPLITTABLE" }),
    false,
  );
  assert.equal(titleCanBeSplit({ id: "1" }), false);
  assert.equal(
    titleCanBeSplit({
      ...parent,
      chapters: chapters.map((chapter) => ({
        ...chapter,
        cut: chapter.number === 1 ? "CLEAN" : "NOT_POSSIBLE",
      })),
    }),
    false,
  );
  assert.equal(titleCanBeSplit(pieces(SIX)[0]), false);
  assert.equal(onlyWholeTitle([parent]), "1");
  assert.equal(onlyWholeTitle(listed(SIX)), null);
  assert.equal(onlyWholeTitle([parent, { id: "2" }]), null);
  assert.equal(splitAwaitsMenu("MENU_NOT_READ"), true);
  assert.equal(splitAwaitsMenu("NO_MENU"), false);
});

/** A chapter page: two buttons for each episode, as the server resolves it. */
const target = (over: Partial<MenuResolvedTarget>): MenuResolvedTarget => ({
  kind: "TITLES",
  titleIds: ["1"],
  chapter: null,
  page: null,
  playAll: false,
  ...over,
});
const menuOf = (targets: MenuResolvedTarget[]): DiscMenu => ({
  status: "AVAILABLE",
  pages: [
    {
      number: 1,
      passesOn: false,
      width: 720,
      height: 480,
      background: "NONE",
      still: null,
      buttons: targets.map((resolved, index) => ({
        number: index + 1,
        autoAction: false,
        rect: { x: index * 50, y: 0, width: 40, height: 20 },
        wordsArea: null,
        pictures: [],
        targets: [
          {
            kind: "CHAPTER",
            number: 1,
            chapter: null,
            audio: null,
            subtitle: null,
            angle: null,
            computed: false,
            resolved,
          },
        ],
      })),
    },
  ],
});
const choicesOf = (menu: DiscMenu) =>
  menu.pages[0].buttons.map((button) => menuButtonChoice(button, menu));
const BUTTON_CHAPTERS = [1, 3, 6, 8, 11, 13, 16, 18, 21, 23, 26, 28];

test("each chapter button leads to the part that holds its chapter", () => {
  const menu = menuOnPieces(
    menuOf(BUTTON_CHAPTERS.map((chapter) => target({ chapter }))),
    listed(SIX),
  );
  assert.deepEqual(
    choicesOf(menu).map((choice) =>
      choice.kind === "TITLE" ? [choice.titleId, choice.chapter] : choice.kind,
    ),
    splitTitleIds("1", SIX, 32).flatMap((id) => [
      [id, 1],
      [id, 3],
    ]),
  );
  assert.equal(titleButtons(menu).get("1.6-10")?.button.number, 3);
});

test("a button follows the operator's cuts, not the menu's", () => {
  // The server counts chapters from the start of the menu's own run.
  const menu = menuOf([
    target({ titleIds: ["1.6-10"], chapter: 3 }),
    target({ titleIds: ["1.26-30"], chapter: 1 }),
    target({}),
  ]);
  const moved = { firstChapters: [1, 8], lastChapter: 20 };
  assert.deepEqual(choicesOf(menuOnPieces(menu, listed(moved))), [
    { kind: "TITLE", titleId: "1.8-20", chapter: 1 },
    // No part plays chapter 26.
    { kind: "NONE" },
    // The title from its start plays every part in turn.
    { kind: "PLAY_ALL", titleIds: ["1"] },
  ]);
  assert.deepEqual(choicesOf(menuOnPieces(menu, [parent]))[0], {
    kind: "TITLE",
    titleId: "1",
    chapter: 8,
  });
});

test("a menu without runs of chapters is left as it is", () => {
  const menu = menuOf([target({ chapter: 3 })]);
  assert.equal(menuOnPieces(menu, [parent]), menu);
});

test("each refused split has its own words", () => {
  const reasons = [
    "OPTICAL_PIECE_RANGE_INVALID",
    "OPTICAL_PIECES_OVERLAP",
    "OPTICAL_PIECE_MULTI_ANGLE",
    "OPTICAL_PIECE_CUT_INSIDE_CLIP",
    "OPTICAL_PIECE_START_UNCLEAR",
  ] as const;
  const words = reasons.map((reason) => t(OPTICAL_REFUSAL_KEYS[reason]));
  assert.equal(new Set(words).size, reasons.length);
});
