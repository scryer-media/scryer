import assert from "node:assert/strict";
import test from "node:test";

import {
  MENU_TITLE_FIRST_PLAY,
  MENU_TITLE_TOP_MENU,
  type DiscMenu,
  type MenuDiscTitle,
  type MenuTarget,
  menuNavBack,
  menuNavOpen,
  menuNavReconcile,
  menuNavStart,
  menuRectPercent,
  resolveMenuButton,
  scaleMenuRect,
} from "./optical-menu.ts";

function target(
  kind: MenuTarget["kind"],
  number: number,
  computed = false,
  extra: Partial<Pick<MenuTarget, "chapter" | "titleSet">> = {},
): MenuTarget {
  return {
    kind,
    number,
    chapter: null,
    titleSet: null,
    audio: null,
    subtitle: null,
    computed,
    ...extra,
  };
}

const NO_COMPOSITES = { normal: null, selected: null, activated: null };

/**
 * A synthetic two-page episode menu: page 10 has two episode buttons and a
 * "more" button to page 11; page 11 has a third episode, a button whose
 * target is computed while the disc plays, and one back to page 10.
 */
const MENU: DiscMenu = {
  status: "AVAILABLE",
  pages: [
    {
      id: 10,
      width: 1920,
      height: 1080,
      backgroundUrl: "bg-10.jpg",
      composites: {
        normal: "page-10.png",
        selected: "page-10-selected.png",
        activated: "page-10-activated.png",
      },
      programChain: null,
      buttons: [
        {
          id: 1,
          rect: { x: 192, y: 108, width: 384, height: 108 },
          imageUrl: "b1.png",
          selectedImageUrl: "b1s.png",
          activatedImageUrl: "b1a.png",
          targets: [target("PLAYLIST", 801)],
        },
        {
          id: 2,
          rect: { x: 192, y: 324, width: 384, height: 108 },
          imageUrl: "b2.png",
          selectedImageUrl: "b2s.png",
          activatedImageUrl: "b2a.png",
          targets: [target("PLAYLIST", 802)],
        },
        {
          id: 3,
          rect: { x: 1700, y: 1000, width: 400, height: 200 },
          imageUrl: "b3.png",
          selectedImageUrl: null,
          activatedImageUrl: null,
          targets: [target("PAGE", 11)],
        },
      ],
    },
    {
      id: 11,
      width: 1920,
      height: 1080,
      backgroundUrl: "bg-11.jpg",
      composites: NO_COMPOSITES,
      programChain: 2,
      buttons: [
        {
          id: 1,
          rect: { x: 192, y: 108, width: 384, height: 108 },
          imageUrl: "c1.png",
          selectedImageUrl: "c1s.png",
          activatedImageUrl: "c1a.png",
          targets: [target("TITLE", 3)],
        },
        {
          id: 2,
          rect: { x: 192, y: 324, width: 384, height: 108 },
          imageUrl: "c2.png",
          selectedImageUrl: "c2s.png",
          activatedImageUrl: null,
          targets: [target("PLAYLIST", 803, true)],
        },
        {
          id: 3,
          rect: { x: 0, y: 0, width: 100, height: 50 },
          imageUrl: null,
          selectedImageUrl: null,
          activatedImageUrl: null,
          targets: [target("PAGE", 10)],
        },
      ],
    },
  ],
};

const TITLES: MenuDiscTitle[] = [
  { id: "ep1", playlist: 801, titleNumber: 1 },
  { id: "ep2", playlist: 802, titleNumber: 2 },
  { id: "ep3", playlist: 803, titleNumber: 3 },
  // The same playlist offered with another stream table.
  { id: "ep2-alt", playlist: 802, titleNumber: null },
];

const page10 = MENU.pages[0];
const page11 = MENU.pages[1];

test("a button keeps its place and aspect at any width", () => {
  const rect = page10.buttons[0].rect;
  assert.deepEqual(menuRectPercent(rect, page10), {
    left: 10,
    top: 10,
    width: 20,
    height: 10,
  });
  assert.deepEqual(scaleMenuRect(rect, page10, 960), {
    x: 96,
    y: 54,
    width: 192,
    height: 54,
  });
  assert.deepEqual(scaleMenuRect(rect, page10, 480), {
    x: 48,
    y: 27,
    width: 96,
    height: 27,
  });
});

test("a button reaching past the page is clipped to it", () => {
  const place = menuRectPercent(page10.buttons[2].rect, page10);
  assert.ok(Math.abs(place.left + place.width - 100) < 1e-9);
  assert.ok(Math.abs(place.top + place.height - 100) < 1e-9);
  assert.ok(place.width < (400 / 1920) * 100);
  assert.deepEqual(
    menuRectPercent(
      { x: 0, y: 0, width: 10, height: 10 },
      { width: 0, height: 0 },
    ),
    { left: 0, top: 0, width: 0, height: 0 },
  );
});

test("a playlist target finds every title that plays it, once", () => {
  const resolution = resolveMenuButton(
    {
      targets: [
        target("PLAYLIST", 802),
        target("TITLE", 2),
        target("PLAYLIST", 802),
      ],
    },
    TITLES,
    MENU.pages,
  );
  assert.deepEqual(resolution.titleIds, ["ep2", "ep2-alt"]);
  assert.deepEqual(resolution.unresolved, []);
});

test("a title-number target finds its title", () => {
  const resolution = resolveMenuButton(page11.buttons[0], TITLES, MENU.pages);
  assert.deepEqual(resolution.titleIds, ["ep3"]);
});

test("a computed target stays unresolved even when its number matches", () => {
  const resolution = resolveMenuButton(page11.buttons[1], TITLES, MENU.pages);
  assert.deepEqual(resolution.titleIds, []);
  assert.equal(resolution.unresolved.length, 1);
  assert.equal(resolution.unresolved[0].computed, true);
});

test("objects, unknown numbers and missing pages are unresolved", () => {
  const resolution = resolveMenuButton(
    {
      targets: [
        target("OBJECT", 4),
        target("PLAYLIST", 999),
        target("PAGE", 99),
        target("PAGE", 11),
      ],
    },
    TITLES,
    MENU.pages,
  );
  assert.deepEqual(resolution.titleIds, []);
  assert.deepEqual(resolution.pageIds, [11]);
  assert.deepEqual(
    resolution.unresolved.map((item) => item.kind),
    ["OBJECT", "PLAYLIST", "PAGE"],
  );
});

test("pages open forward and come back in order", () => {
  let nav = menuNavStart(MENU);
  assert.deepEqual(nav, { pageId: 10, history: [] });
  nav = menuNavOpen(nav, MENU, 11);
  assert.deepEqual(nav, { pageId: 11, history: [10] });
  nav = menuNavOpen(nav, MENU, 10);
  assert.deepEqual(nav, { pageId: 10, history: [10, 11] });
  nav = menuNavBack(nav);
  assert.deepEqual(nav, { pageId: 11, history: [10] });
  nav = menuNavBack(nav);
  nav = menuNavBack(nav);
  assert.deepEqual(nav, { pageId: 10, history: [] });
});

test("opening the shown page or a page the menu lacks changes nothing", () => {
  const nav = menuNavOpen(menuNavStart(MENU), MENU, 11);
  assert.equal(menuNavOpen(nav, MENU, 11), nav);
  assert.equal(menuNavOpen(nav, MENU, 42), nav);
});

test("a menu read again keeps the place it still has", () => {
  const nav = { pageId: 11, history: [10, 12] };
  assert.deepEqual(menuNavReconcile(nav, MENU), {
    pageId: 11,
    history: [10],
  });
  assert.deepEqual(menuNavReconcile(nav, { pages: [page10] }), {
    pageId: 10,
    history: [],
  });
  assert.deepEqual(menuNavStart({ pages: [] }), { pageId: null, history: [] });
});

test("a chapter resolves to its title, with the chapter beside it", () => {
  const resolution = resolveMenuButton(
    {
      targets: [
        target("CHAPTER", 2, false, { chapter: 5 }),
        target("TITLE", 2),
        target("CHAPTER", 2, false, { chapter: 9 }),
        target("CHAPTER", 9, false, { chapter: 1 }),
      ],
    },
    TITLES,
    MENU.pages,
  );
  assert.deepEqual(resolution.titleIds, ["ep2"]);
  assert.deepEqual(resolution.chapters, { ep2: 5 });
  assert.deepEqual(
    resolution.unresolved.map((item) => [item.kind, item.number]),
    [["CHAPTER", 9]],
  );
});

test("the top menu, first play and unread menus are menus, not titles", () => {
  const resolution = resolveMenuButton(
    {
      targets: [
        target("TITLE", MENU_TITLE_TOP_MENU),
        target("TITLE", MENU_TITLE_FIRST_PLAY),
        target("MENU", 0, false, { titleSet: 3 }),
        target("MENU", 0, true, { titleSet: 4 }),
      ],
    },
    // A title numbered 0 would be the top menu, never this title.
    [...TITLES, { id: "zero", playlist: null, titleNumber: 0 }],
    MENU.pages,
  );
  assert.deepEqual(resolution.titleIds, []);
  assert.deepEqual(resolution.menus, [
    { kind: "TOP_MENU" },
    { kind: "FIRST_PLAY" },
    { kind: "MENU", titleSet: 3 },
  ]);
  assert.deepEqual(
    resolution.unresolved.map((item) => item.kind),
    ["MENU"],
  );
});
