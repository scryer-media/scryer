import assert from "node:assert/strict";
import test from "node:test";

import {
  type DiscMenu,
  type MenuButton,
  type MenuPage,
  type MenuResolvedTarget,
  choicePageOf,
  choicePages,
  menuButtonChoice,
  menuButtonSelection,
  menuChoiceActive,
  menuChoiceActs,
  menuMayChange,
  menuMissingKey,
  menuNavBack,
  menuNavOpen,
  menuNavReconcile,
  menuNavStart,
  menuNothingKey,
  menuPageByNumber,
  menuPageRatio,
  menuPicture,
  menuRectPercent,
  menuRectRatio,
  menuTagSide,
  menuWaitKey,
  protectedMenuRead,
  titleButtons,
} from "./optical-menu.ts";
import { formatByteCount } from "./byte-size.ts";

const RECT = { x: 100, y: 100, width: 200, height: 50 };

function resolved(
  kind: MenuResolvedTarget["kind"],
  extra: Partial<MenuResolvedTarget> = {},
): MenuResolvedTarget {
  return {
    kind,
    titleIds: [],
    chapter: null,
    page: null,
    playAll: false,
    ...extra,
  };
}

function button(
  number: number,
  targets: MenuResolvedTarget[],
  autoAction = false,
): MenuButton {
  return {
    number,
    autoAction,
    rect: RECT,
    wordsArea: null,
    pictures: [
      { state: "NORMAL", rect: RECT, url: `/b${number}/normal` },
      { state: "SELECTED", rect: RECT, url: `/b${number}/selected` },
    ],
    targets: targets.map((target) => ({
      kind: "PLAYLIST",
      number: null,
      chapter: null,
      audio: null,
      subtitle: null,
      angle: null,
      computed: target.kind === "UNRESOLVED",
      resolved: target,
    })),
  };
}

function page(
  number: number,
  buttons: MenuButton[],
  passesOn = false,
): MenuPage {
  return {
    number,
    passesOn,
    width: 1920,
    height: 1080,
    background: "INCLUDED",
    still: null,
    buttons,
  };
}

/**
 * A synthetic episodic Blu-ray menu as such discs are drawn: page 0 is a
 * single invisible auto-action button that passes on to page 1; page 1 has
 * a play-all button, two episodes and a button to page 2; page 2 has a
 * third episode at a chapter, a button the disc computes, a menu that is
 * not a page, and one back to page 1.
 */
const MENU: DiscMenu = {
  status: "AVAILABLE",
  pages: [
    page(0, [button(0, [resolved("PAGE", { page: 1 })], true)], true),
    page(1, [
      button(0, [
        resolved("TITLES", { titleIds: ["00801", "00802", "00803"] }),
      ]),
      button(1, [resolved("TITLES", { titleIds: ["00801"] })]),
      button(2, [resolved("TITLES", { titleIds: ["00802"] })]),
      button(3, [resolved("PAGE", { page: 2 })]),
    ]),
    page(2, [
      button(0, [resolved("TITLES", { titleIds: ["00803"], chapter: 3 })]),
      button(1, [resolved("UNRESOLVED")]),
      button(2, [resolved("MENU")]),
      button(3, [resolved("PAGE", { page: 0 })]),
    ]),
  ],
};

test("a button's selection is what all of its targets that play say", () => {
  const played = resolved("TITLES", { titleIds: ["00801"] });
  const one = button(0, [played]);
  const [target] = one.targets;
  const selects = (...targets: object[]) =>
    menuButtonSelection({
      targets: targets.map((over) => ({ ...target, ...over })),
    });
  const none = { audio: null, subtitle: null, angle: null };
  assert.deepEqual(menuButtonSelection(one), none);
  assert.deepEqual(selects({ audio: 2, subtitle: 3, angle: 4 }), {
    audio: 2,
    subtitle: 3,
    angle: 4,
  });
  assert.deepEqual(
    selects(
      { audio: 2, angle: 1 },
      { audio: 2, angle: 2 },
      { audio: 9, resolved: resolved("UNRESOLVED") },
    ),
    { ...none, audio: 2 },
  );
  assert.deepEqual(selects({ audio: 2 }, {}), none);
  assert.deepEqual(selects({ kind: "PAGE", audio: 2 }), none);
  assert.deepEqual(selects(), none);
});

test("pages that only pass on are never offered", () => {
  assert.deepEqual(
    choicePages(MENU).map((candidate) => candidate.number),
    [1, 2],
  );
  assert.equal(menuNavStart(MENU).page, 1);
  assert.equal(menuPageByNumber(MENU, 0), null);
});

test("a page that passes on leads to the page it passes on to", () => {
  assert.equal(choicePageOf(MENU, 0), 1);
  assert.equal(choicePageOf(MENU, 2), 2);
  assert.equal(choicePageOf(MENU, 9), null);
  const loop: DiscMenu = {
    status: "AVAILABLE",
    pages: [
      page(0, [button(0, [resolved("PAGE", { page: 1 })], true)], true),
      page(1, [button(0, [resolved("PAGE", { page: 0 })], true)], true),
    ],
  };
  assert.equal(
    choicePageOf(loop, 0),
    null,
    "a loop of pass-on pages ends nowhere",
  );
  assert.equal(menuNavStart(loop).page, null);
});

test("a run the server marks as a play-all selects nothing", () => {
  const run = button(0, [
    resolved("TITLES", { titleIds: ["00801", "00802"], playAll: true }),
  ]);
  assert.deepEqual(menuButtonChoice(run, MENU), {
    kind: "PLAY_ALL",
    titleIds: ["00801", "00802"],
  });
  // A play-all whose other titles the disc does not offer still stands
  // for none of them alone.
  const lone = button(1, [
    resolved("TITLES", { titleIds: ["00801"], playAll: true }),
  ]);
  assert.deepEqual(menuButtonChoice(lone, MENU), {
    kind: "PLAY_ALL",
    titleIds: ["00801"],
  });
});

test("a button selects one title, is a play-all, opens a page, or selects nothing", () => {
  const [, choices, more] = MENU.pages;
  assert.deepEqual(menuButtonChoice(choices.buttons[0], MENU), {
    kind: "PLAY_ALL",
    titleIds: ["00801", "00802", "00803"],
  });
  assert.deepEqual(menuButtonChoice(choices.buttons[1], MENU), {
    kind: "TITLE",
    titleId: "00801",
    chapter: null,
  });
  assert.deepEqual(menuButtonChoice(choices.buttons[3], MENU), {
    kind: "PAGE",
    page: 2,
  });
  assert.deepEqual(menuButtonChoice(more.buttons[0], MENU), {
    kind: "TITLE",
    titleId: "00803",
    chapter: 3,
  });
  assert.deepEqual(menuButtonChoice(more.buttons[1], MENU), { kind: "NONE" });
  assert.deepEqual(menuButtonChoice(more.buttons[2], MENU), { kind: "NONE" });
  // Back to the pass-on page lands on the page it passes on to.
  assert.deepEqual(menuButtonChoice(more.buttons[3], MENU), {
    kind: "PAGE",
    page: 1,
  });
});

test("a page is shown in the shape the disc gives it, its areas with it", () => {
  const dvd = { width: 720, height: 480 };
  assert.equal(menuPageRatio({ ...dvd, aspect: "WIDE" }), 16 / 9);
  assert.equal(menuPageRatio({ ...dvd, aspect: "STANDARD" }), 4 / 3);
  assert.equal(menuPageRatio(dvd), 1.5);
  assert.equal(menuPageRatio({ ...dvd, aspect: null }), 1.5);
  const whole = { x: 0, y: 0, width: 720, height: 480 };
  const half = { x: 0, y: 0, width: 360, height: 480 };
  const wide = { ...dvd, aspect: "WIDE" as const };
  assert.equal(menuRectRatio(whole, wide), 16 / 9);
  assert.equal(menuRectRatio(half, wide), 8 / 9);
  assert.equal(menuRectRatio(half, dvd), 0.75);
  assert.equal(menuRectPercent(half, wide).width, 50);
});

test("a button that selects nothing says why where the disc's menu does", () => {
  const nothing = "optical.menu.selectsNothing";
  assert.equal(menuNothingKey({}), nothing);
  assert.equal(menuNothingKey({ dependsOn: null }), nothing);
  const reasons = [
    "RESUME",
    "BEFORE",
    "RANDOM",
    "TIMER",
    "SELECTION",
    "POSITION",
    "UNREAD",
    "NOWHERE",
    "LIMIT",
    "UNKNOWN",
  ] as const;
  const keys = reasons.map((dependsOn) => menuNothingKey({ dependsOn }));
  assert.equal(new Set([...keys, nothing]).size, reasons.length + 1);
  assert.equal(
    menuNothingKey({ dependsOn: "A_LATER_REASON" as "UNKNOWN" }),
    "optical.menu.dependsOn.unknown",
  );
});

test("the same title named twice is one title, not a play-all", () => {
  const twice = button(0, [
    resolved("TITLES", { titleIds: ["00801"] }),
    resolved("TITLES", { titleIds: ["00801"], chapter: 2 }),
  ]);
  assert.deepEqual(menuButtonChoice(twice, MENU), {
    kind: "TITLE",
    titleId: "00801",
    chapter: 2,
  });
});

test("only title and page choices act, and a title's button is active while it is selected", () => {
  const title = { kind: "TITLE", titleId: "00801", chapter: null } as const;
  assert.equal(menuChoiceActs(title), true);
  assert.equal(menuChoiceActs({ kind: "PAGE", page: 2 }), true);
  assert.equal(
    menuChoiceActs({ kind: "PLAY_ALL", titleIds: ["a", "b"] }),
    false,
  );
  assert.equal(menuChoiceActs({ kind: "NONE" }), false);
  assert.equal(menuChoiceActive(title, new Set(["00801"])), true);
  assert.equal(menuChoiceActive(title, new Set(["00802"])), false);
  assert.equal(
    menuChoiceActive(
      { kind: "PLAY_ALL", titleIds: ["00801"] },
      new Set(["00801"]),
    ),
    false,
  );
});

test("a button's picture is found by state", () => {
  const pictures = MENU.pages[1].buttons[1].pictures;
  assert.equal(menuPicture(pictures, "SELECTED")?.url, "/b1/selected");
  assert.equal(menuPicture([], "SELECTED"), null);
});

test("menu navigation moves between offered pages and back", () => {
  let nav = menuNavStart(MENU);
  nav = menuNavOpen(nav, MENU, 2);
  assert.deepEqual(nav, { page: 2, history: [1] });
  assert.deepEqual(
    menuNavOpen(nav, MENU, 0),
    nav,
    "a pass-on page is not opened",
  );
  assert.deepEqual(menuNavBack(nav), { page: 1, history: [] });
  const shorter: DiscMenu = { status: "AVAILABLE", pages: [MENU.pages[1]] };
  assert.deepEqual(menuNavReconcile(nav, shorter), { page: 1, history: [] });
  assert.deepEqual(menuNavReconcile({ page: 2, history: [1, 7] }, MENU), {
    page: 2,
    history: [1],
  });
});

test("a rectangle is placed as percentages of its page and clipped to it", () => {
  const where = menuRectPercent(
    { x: 960, y: 540, width: 1920, height: 54 },
    {
      width: 1920,
      height: 1080,
    },
  );
  assert.deepEqual(where, { left: 50, top: 50, width: 50, height: 5 });
  assert.deepEqual(menuRectPercent(RECT, { width: 0, height: 0 }), {
    left: 0,
    top: 0,
    width: 0,
    height: 0,
  });
});

test("each title is led to by the first button in menu order that selects it", () => {
  const menu: DiscMenu = {
    status: "AVAILABLE",
    pages: [
      page(0, [button(0, [resolved("PAGE", { page: 1 })], true)], true),
      page(1, [
        button(0, [resolved("TITLES", { titleIds: ["00001"], playAll: true })]),
        button(1, [resolved("TITLES", { titleIds: ["00001.1"] })]),
        button(2, [resolved("TITLES", { titleIds: ["00001.2"] })]),
      ]),
      page(2, [
        button(0, [resolved("TITLES", { titleIds: ["00001.1"], chapter: 3 })]),
      ]),
    ],
  };
  const found = titleButtons(menu);
  assert.deepEqual([...found.keys()], ["00001.1", "00001.2"]);
  assert.equal(found.get("00001.1")?.page.number, 1);
  assert.equal(found.get("00001.1")?.button.number, 1);
});

test("a form without a menu says when it comes", () => {
  assert.equal(menuWaitKey(null), "label.loading");
  assert.equal(menuWaitKey({}), "optical.menu.pending");
  assert.equal(
    menuWaitKey({ fetchingAhead: true, aheadFetch: "NO_REGISTRATION" }),
    "optical.menu.fetchingAhead",
  );
  assert.equal(
    menuWaitKey({ aheadFetch: "NO_REGISTRATION" }),
    "optical.menu.aheadNoRegistration",
  );
  assert.equal(
    menuWaitKey({ aheadFetch: "LIBRARY_MISSING" }),
    "optical.menu.aheadLibraryMissing",
  );
  assert.equal(
    menuWaitKey({ aheadFetch: "LIBRARY_NOT_LOADED" }),
    "optical.menu.aheadLibraryNotLoaded",
  );
  assert.equal(
    menuWaitKey({ aheadFetch: "NO_ROOM" }),
    "optical.menu.aheadNoRoom",
  );
  assert.equal(
    menuWaitKey({ aheadFetch: "SCRAMBLED" }),
    "optical.menu.aheadCopyProtected",
  );
  assert.equal(
    menuWaitKey({ aheadFetch: "STALLED" }),
    "optical.menu.aheadStalled",
  );
  assert.equal(
    menuWaitKey({ aheadFetch: "WORKER_FFMPEG_UNSUPPORTED" }),
    "optical.refusal.workerFfmpegUnsupported",
  );
  assert.equal(
    menuWaitKey({ aheadFetch: "TIMED_OUT" }),
    "optical.menu.pending",
  );
});

test("a form says how much of a protected menu was read while it is", () => {
  const at = (readBytes: number | string, fetchingAhead = true) => ({
    fetchingAhead,
    aheadFetchProgress: {
      phase: "READING_PROTECTED_MENU" as const,
      readBytes,
      totalBytes: "2097152",
    },
  });
  assert.equal(menuWaitKey(at(1048576)), "optical.menu.fetchingProtected");
  assert.deepEqual(protectedMenuRead(at("1048576")), {
    read: formatByteCount(1048576),
    total: formatByteCount(2097152),
  });
  // All of it is here: it is being drawn.
  assert.equal(protectedMenuRead(at(2097152)), null);
  assert.equal(menuWaitKey(at(2097152)), "optical.menu.fetchingAhead");
  assert.equal(protectedMenuRead(at(0, false)), null);
  assert.equal(protectedMenuRead({ fetchingAhead: true }), null);
  assert.equal(protectedMenuRead(null), null);
});

test("a menu fetched ahead of the read is read again until the read brings it", () => {
  assert.equal(menuMayChange(null), true);
  assert.equal(menuMayChange({ status: "NOT_READY" }), true);
  assert.equal(
    menuMayChange({ status: "AVAILABLE", origin: "LIBRARY_FETCH" }),
    true,
  );
  assert.equal(
    menuMayChange({ status: "AVAILABLE", origin: "PARTIAL_READ" }),
    false,
  );
  assert.equal(menuMayChange({ status: "JAVA", origin: null }), false);
  // A worker is making it.
  assert.equal(
    menuMayChange({ status: "JAVA", origin: null, fetchingAhead: true }),
    true,
  );
});

test("what is said of a menu without pages follows how its making went", () => {
  assert.equal(menuMissingKey({ status: "NONE" }), "optical.menu.none");
  assert.equal(menuMissingKey({ status: "AVAILABLE" }), "optical.menu.nothing");
  for (const [status, unknown] of [
    ["JAVA", "optical.menu.java"],
    ["UNREADABLE", "optical.menu.unreadable"],
  ] as const) {
    const found = (over: object) =>
      menuMissingKey({
        status,
        pagesOutcome: { state: "COMPLETE", failure: null, ...over },
      });
    assert.equal(menuMissingKey({ status }), unknown);
    assert.equal(found({}), "optical.menu.nothing");
    // Cut short before a page was made: not that there is none.
    assert.equal(found({ state: "PARTIAL" }), "optical.menu.cutShort");
    assert.equal(found({ state: "UNKNOWN" }), unknown);
    assert.equal(found({ state: "A_LATER_STATE" }), unknown);
    for (const [failure, key] of [
      ["NO_MENU", "optical.menu.none"],
      ["FILE_MISSING", "optical.menu.damaged"],
      ["MENU_MALFORMED", "optical.menu.damaged"],
      ["SCRAMBLED", "optical.menu.scrambled"],
      ["LIMIT_REACHED", "optical.menu.limit"],
      ["CODE_UNSUPPORTED", "optical.menu.unreadable"],
      ["NO_PAGE", "optical.menu.nothing"],
      ["A_LATER_REASON", "optical.menu.unreadable"],
    ]) {
      assert.equal(found({ state: "FAILED", failure }), key);
    }
  }
});

test("a menu tag goes where it covers neither a button nor the page's edge", () => {
  const button = (left: number, top: number) => ({
    left,
    top,
    width: 20,
    height: 10,
  });
  const alone = [button(40, 45)];
  const side = menuTagSide(alone, 0);
  assert.notEqual(side, "INSIDE");
  // A button that fills the page has no room beside it.
  assert.equal(
    menuTagSide([{ left: 0, top: 0, width: 100, height: 100 }], 0),
    "INSIDE",
  );
  // Neighbours on every side leave none either.
  const crowded = [button(40, 45)];
  for (const left of [0, 20, 40, 60, 80]) {
    for (const top of [25, 35, 45, 55, 65]) {
      if (left !== 40 || top !== 45) crowded.push(button(left, top));
    }
  }
  assert.equal(menuTagSide(crowded, 0), "INSIDE");
  assert.equal(menuTagSide([], 0), "INSIDE");
});
