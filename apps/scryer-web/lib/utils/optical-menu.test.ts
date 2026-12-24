import assert from "node:assert/strict";
import test from "node:test";

import {
  type DiscMenu,
  type MenuButton,
  type MenuPage,
  type MenuResolvedTarget,
  choicePageOf,
  choicePages,
  javaMenuItems,
  javaMenuKey,
  keySteps,
  menuButtonChoice,
  menuChoiceActive,
  menuChoiceActs,
  menuDrawing,
  menuMayChange,
  menuNavBack,
  menuNavOpen,
  menuNavReconcile,
  menuNavStart,
  menuPageByNumber,
  menuPicture,
  menuRectPercent,
  menuWaitKey,
  titleButtons,
} from "./optical-menu.ts";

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
    backgroundArea: null,
    pictures: [
      { state: "NORMAL", rect: RECT, url: `/b${number}/normal` },
      { state: "SELECTED", rect: RECT, url: `/b${number}/selected` },
    ],
    targets: targets.map((target) => ({
      kind: "PLAYLIST",
      number: null,
      chapter: null,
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
    hasBackground: true,
    composites: [],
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
  assert.equal(menuPicture(pictures, "ACTIVATED"), null);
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
  assert.equal(menuWaitKey(null), "optical.menu.pending");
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
    menuWaitKey({ aheadFetch: "TIMED_OUT" }),
    "optical.menu.pending",
  );
});

test("a menu fetched ahead of the read is read again until the read draws it", () => {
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
  // A Java menu is run after its files came.
  assert.equal(
    menuMayChange({ status: "JAVA", origin: null, fetchingAhead: true }),
    true,
  );
});

test("a Java menu's items are found by the title they play", () => {
  const item = (titleId: string | null) => ({
    titleId,
    keys: ["DOWN", "ENTER"] as const,
    texts: [],
    picture: null,
  });
  const first = item("4");
  const items = javaMenuItems({
    javaMenu: {
      state: "COMPLETE",
      failure: null,
      items: [first, item(null), item("9")],
    },
  });
  assert.deepEqual([...items.keys()], ["4", "9"]);
  assert.equal(items.get("4"), first);
  assert.equal(javaMenuItems(null).size, 0);
  assert.equal(javaMenuItems({ javaMenu: null }).size, 0);
});

test("a run of one key is one step of a key path", () => {
  assert.deepEqual(keySteps(["DOWN", "DOWN", "RIGHT", "DOWN", "ENTER"]), [
    { key: "DOWN", times: 2 },
    { key: "RIGHT", times: 1 },
    { key: "DOWN", times: 1 },
    { key: "ENTER", times: 1 },
  ]);
  assert.deepEqual(keySteps([]), []);
});

test("what is said of a Java menu follows its state", () => {
  const items = [{ titleId: "4", keys: [], texts: [], picture: null }];
  const found = (over: object) =>
    javaMenuKey({
      javaMenu: { state: "COMPLETE", failure: null, items, ...over },
    });
  assert.equal(
    javaMenuKey({ fetchingAhead: true }),
    "optical.menu.javaRunning",
  );
  assert.equal(
    javaMenuKey({ aheadFetch: "JAVA_TOO_LARGE" }),
    "optical.menu.javaTooLarge",
  );
  assert.equal(
    javaMenuKey({ aheadFetch: "JAVA_UNREADABLE" }),
    "optical.menu.javaUnreadable",
  );
  assert.equal(javaMenuKey({}), "optical.menu.java");
  assert.equal(found({}), "optical.menu.javaFound");
  assert.equal(found({ state: "PARTIAL" }), "optical.menu.javaPartial");
  assert.equal(found({ items: [] }), "optical.menu.javaNothing");
  for (const [failure, key] of [
    ["FILE_MISSING", "optical.menu.javaDamaged"],
    ["LIMIT_REACHED", "optical.menu.javaLimit"],
    ["CODE_UNSUPPORTED", "optical.menu.javaFailed"],
    ["A_LATER_REASON", "optical.menu.javaFailed"],
  ]) {
    assert.equal(found({ state: "FAILED", failure, items: [] }), key);
  }
});

test("one drawing of a menu is told from another by its pictures", () => {
  const drawn = (url: string): DiscMenu => ({
    status: "AVAILABLE",
    pages: [
      { ...page(0, []), composites: [] },
      {
        ...page(1, []),
        composites: [{ state: "NORMAL", rect: RECT, url }],
      },
    ],
  });
  assert.equal(menuDrawing(null), null);
  assert.equal(menuDrawing({ status: "NOT_READY", pages: [] }), null);
  assert.notEqual(menuDrawing(drawn("/a?v=1")), menuDrawing(drawn("/a?v=2")));
});
