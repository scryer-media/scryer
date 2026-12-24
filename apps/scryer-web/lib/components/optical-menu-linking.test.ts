import assert from "node:assert/strict";
import test, { after, before } from "node:test";
import { fileURLToPath } from "node:url";
import {
  createElement,
  type ComponentType,
  type Context,
  type ReactNode,
} from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { createServer, type ViteDevServer } from "vite";
import type { Translate } from "@/components/root/types";
import en from "../i18n/locales/en.ts";
import { interpolate } from "../i18n/types.ts";
import type {
  DiscMenu,
  MenuButton,
  MenuPage,
  MenuResolvedTarget,
} from "../utils/optical-menu.ts";

const t: Translate = (key, values) =>
  interpolate(en[key as keyof typeof en] ?? key, values ?? {});

const resolved = (
  over: Partial<MenuResolvedTarget> & Pick<MenuResolvedTarget, "kind">,
): MenuResolvedTarget => ({
  titleIds: [],
  chapter: null,
  page: null,
  playAll: false,
  ...over,
});

const button = (
  number: number,
  x: number,
  target: MenuResolvedTarget,
): MenuButton => ({
  number,
  autoAction: false,
  rect: { x, y: 900, width: 200, height: 40 },
  backgroundArea: null,
  pictures: [],
  targets: [
    {
      kind: "TITLE",
      number: null,
      chapter: null,
      computed: false,
      resolved: target,
    },
  ],
});

/** Three buttons side by side, each of its own title. */
const page: MenuPage = {
  number: 1,
  passesOn: false,
  width: 1920,
  height: 1080,
  hasBackground: true,
  composites: [],
  buttons: ["t1", "t2", "t3"].map((id, index) =>
    button(
      index + 1,
      200 + index * 200,
      resolved({ kind: "TITLES", titleIds: [id] }),
    ),
  ),
};
const menu: DiscMenu = { status: "AVAILABLE", pages: [page], language: "en" };
const titles = ["t1", "t2", "t3"].map((id) => ({
  id,
  label: `Title ${id}`,
  durationSeconds: 1400,
}));
const episodes = [
  { id: "s1", tag: "S00E01", seasonNumber: 0 },
  { id: "e1", tag: "S01E01", seasonNumber: 1 },
  { id: "e2", tag: "S01E02", seasonNumber: 1 },
].map((episode) => ({
  ...episode,
  label: `Episode ${episode.tag}`,
  season: `Season ${episode.seasonNumber}`,
}));

let server: ViteDevServer;
let render: (path: string, name: string, props: object) => string;

before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL("../..", import.meta.url)),
    server: { middlewareMode: true },
    appType: "custom",
    logLevel: "silent",
  });
  const context = await server.ssrLoadModule(
    "/lib/context/translate-context.tsx",
  );
  const TranslateContext = context.TranslateContext as Context<Translate>;
  const panel = await server.ssrLoadModule(
    "/components/views/optical/disc-menu-panel.tsx",
  );
  const mapping = await server.ssrLoadModule(
    "/components/views/optical/optical-series-mapping.tsx",
  );
  const modules: Record<string, Record<string, unknown>> = { panel, mapping };
  render = (module, name, props) =>
    renderToStaticMarkup(
      createElement(
        TranslateContext.Provider,
        { value: t },
        createElement(modules[module]![name] as ComponentType<object>, props),
      ),
    );
});
after(async () => {
  await server.close();
});

const renderPanel = (over: object = {}) =>
  render("panel", "DiscMenuPanel", {
    idPrefix: "menu",
    menu,
    titles,
    selected: new Set<string>(),
    backgroundPath: () => null,
    onChooseTitle: () => {},
    ...over,
  });
/** Previews can be asked for, and none was. */
const noneAsked = {
  previews: [],
  refusal: null,
  request: () => {},
  backgroundPath: () => null,
  requestBackground: () => {},
  backgroundGone: () => {},
  ticket: async () => ({ reason: null }),
};
const renderMapping = (assignments: [string, string[]][], over: object = {}) =>
  render("mapping", "OpticalSeriesMapping", {
    id: "map",
    menu,
    previews: noneAsked,
    previewsUnavailable: null,
    titles,
    episodes,
    assignments: new Map(assignments),
    onAssignmentsChange: () => {},
    ...over,
  });

/** Everything drawn before the menu page. */
const above = (html: string, pageId: string) => {
  const at = html.indexOf(`id="${pageId}"`);
  assert.notEqual(at, -1);
  return html.slice(0, at);
};
/** The element of `id`, with what is in it. */
const element = (html: string, id: string, tag: string) => {
  const from = html.lastIndexOf(`<${tag}`, html.indexOf(`id="${id}"`));
  return html.slice(from, html.indexOf(`</${tag}>`, from));
};

test("nothing that comes and goes is drawn above the menu page", () => {
  const plain = above(renderPanel(), "menu-page");
  const status = (text: string): ReactNode =>
    createElement("div", { id: "status" }, text);
  for (const over of [
    { status: status("Linked") },
    { status: status("Linked to a title with a long name. ".repeat(9)) },
    { stopped: { reason: null, message: "Its pages may be incomplete" } },
  ]) {
    const html = renderPanel(over);
    assert.equal(above(html, "menu-page"), plain);
  }
  assert.ok(renderPanel({ status: status("Linked") }).includes('id="status"'));
});

test("linking keeps the same controls above the menu and its status below", () => {
  for (const assignments of [
    [],
    [["t1", ["e1"]]],
    // Every episode is linked.
    [
      ["t1", ["e1", "e2"]],
      ["t2", ["s1"]],
    ],
  ] as [string, string[]][][]) {
    const html = renderMapping(assignments);
    const before = above(html, "map-menu-page");
    assert.ok(before.includes('id="map-linking-episode"'));
    assert.ok(before.includes('id="map-linking-unlink"'));
    assert.ok(!before.includes('id="map-linking-status"'));
    assert.ok(html.includes('id="map-linking-status"'));
  }
  // Nothing is linked: the button keeps its place and does nothing.
  assert.match(
    element(renderMapping([]), "map-linking-unlink", "button"),
    / disabled=""/,
  );
});

test("a followed suggestion's line takes no room", () => {
  const over = {
    suggestions: {
      status: "AVAILABLE",
      menuText: null,
      byTitle: new Map([["t1", "e1"]]),
      origins: new Map([["t1", "THE_DISC_DB"]]),
    },
  };
  const line = (html: string) =>
    element(html, "map-titles-title-0-suggestion", "div");
  // The line's own class list, not its children's.
  const takesNoRoom = /^<div[^>]*\sclass="(?:[^"]* )?hidden(?: [^"]*)?"/;
  assert.doesNotMatch(line(renderMapping([], over)), takesNoRoom);
  assert.match(line(renderMapping([["t1", ["e1"]]], over)), takesNoRoom);
});

test("a button's tag stays inside its own button and takes no clicks", () => {
  const html = renderPanel({
    tags: new Map([
      ["t1", ["S01E01"]],
      ["t2", ["S01E02", "S01E03"]],
    ]),
    suggestedTags: new Map([["t3", "S01E04"]]),
  });
  for (const [index, held] of [
    [0, ["S01E01"]],
    [1, ["S01E02", "S01E03"]],
    [2, ["S01E04"]],
  ] as const) {
    const own = element(html, `menu-page-button-${index}`, "button");
    assert.ok(own.includes(`id="menu-page-badge-${index}"`));
    // The button clips what is in it, and the tag is its positioned child.
    assert.match(own, /^<button[^>]*class="[^"]*\boverflow-hidden\b/);
    assert.match(
      element(html, `menu-page-badge-${index}`, "span"),
      /^<span[^>]*class="[^"]*\bpointer-events-none\b[^"]*\binset-0\b/,
    );
    const label = /aria-label="([^"]*)"/.exec(own)?.[1] ?? "";
    for (const tag of held) assert.ok(label.includes(tag), label);
  }
  // No tag is drawn outside a button.
  assert.ok(!html.replace(/<button.*?<\/button>/gs, "").includes("badge"));
});

test("a preview button without previews works and is tied to the reason", () => {
  const sentences = new Set<string>();
  for (const reason of [
    "NOT_READ_YET",
    "READ_FAILED",
    "SELECTED_TITLES_ONLY",
    "DISC_ON_WORKER",
  ]) {
    const html = renderMapping([], { previewsUnavailable: reason });
    const line = element(html, "map-titles-previews-unavailable", "p");
    sentences.add(line);
    const button = element(html, "map-titles-title-0-clip", "button");
    assert.ok(
      button.includes('aria-describedby="map-titles-previews-unavailable"'),
    );
    assert.ok(!/\sdisabled(=|>|\s)/.test(button));
  }
  assert.equal(sentences.size, 4);

  const ready = renderMapping([]);
  assert.ok(!ready.includes("previews-unavailable"));
});

test("a title not copied yet says so in its own row, and the others do not", () => {
  const html = renderMapping([], {
    previewAvailability: new Map([
      ["t1", "AVAILABLE"],
      ["t2", "NOT_COPIED_YET"],
    ]),
  });
  assert.ok(!html.includes('id="map-titles-previews-unavailable"'));
  assert.ok(!html.includes('id="map-titles-title-0-preview-not-yet"'));
  assert.ok(html.includes('id="map-titles-title-1-preview-not-yet"'));
  assert.ok(
    !element(html, "map-titles-title-0-clip", "button").includes(
      "aria-describedby",
    ),
  );
  assert.ok(
    element(html, "map-titles-title-1-clip", "button").includes(
      'aria-describedby="map-titles-title-1-preview-not-yet"',
    ),
  );
});

test("a confirmed mapping offers no previews until it is opened again", () => {
  const assignments: [string, string[]][] = [["t1", ["e1"]]];
  const over = { previewAvailability: new Map([["t1", "NOT_COPIED_YET"]]) };
  assert.ok(renderMapping(assignments, over).includes("title-0-clip"));
  for (const previewsUnavailable of [null, "NOT_READ_YET"]) {
    const html = renderMapping(assignments, {
      ...over,
      previewsUnavailable,
      locked: true,
    });
    assert.ok(html.includes('id="map-titles-title-0"'));
    assert.ok(!html.includes("title-0-clip"));
    assert.ok(!html.includes("previews-unavailable"));
    assert.ok(!html.includes("preview-not-yet"));
  }
});

test("a button painted into its page is shown by that part of the background", () => {
  const box = {
    state: "NORMAL",
    rect: { x: 0, y: 0, width: 200, height: 40 },
    url: "/box.png",
  };
  const area = { x: 0, y: 900, width: 1000, height: 40 };
  const painted = {
    ...menu,
    pages: [
      {
        ...page,
        buttons: page.buttons.map((button, index) => ({
          ...button,
          pictures: [box],
          backgroundArea: index === 0 ? area : null,
        })),
      },
    ],
  };
  const shown = (backgroundPath: () => string | null) => {
    const html = renderMapping([], {
      menu: painted,
      previews: { ...noneAsked, backgroundPath },
    });
    return [0, 1].map((index) =>
      html.includes(`id="map-titles-title-${index}-button"`)
        ? element(html, `map-titles-title-${index}-button`, "div")
        : null,
    );
  };
  // Its own picture is a plain box, so nothing shows it until the page's
  // background is made; the other's picture does.
  const [waiting, own] = shown(() => null);
  assert.equal(waiting, null);
  assert.match(own ?? "", /aspect-ratio:200 \/ 40/);
  const [cut] = shown(() => "/background.png");
  assert.match(cut ?? "", /aspect-ratio:1000 \/ 40/);
});

/** A Java menu that was run: one item with a picture, one with its text. */
const javaMenu: DiscMenu = {
  status: "JAVA",
  pages: [],
  javaMenu: {
    state: "COMPLETE",
    failure: null,
    items: [
      {
        titleId: "t1",
        keys: ["DOWN", "DOWN", "ENTER"],
        texts: ["Not said beside a picture"],
        picture: {
          url: "/api/v1/optical/item.png",
          rect: { width: 300, height: 40 },
        },
      },
      { titleId: "t2", keys: ["ENTER"], texts: ["Second part"], picture: null },
      { titleId: null, keys: ["UP"], texts: ["Nowhere"], picture: null },
    ],
  },
};

test("a Java menu's item is shown beside the title it plays", () => {
  const html = renderMapping([], { menu: javaMenu });
  assert.equal(html.match(/aria-label="Menu button for Title t1"/g)?.length, 1);
  assert.ok(html.includes('aria-label="Keys: Down ×2, Enter"'));
  assert.ok(html.includes("Second part"));
  assert.ok(!html.includes("Menu button for Title t2"));
  assert.ok(!html.includes("Menu button for Title t3"));
  assert.ok(!html.includes("Nowhere"));
  assert.ok(!html.includes("Not said beside a picture"));
  assert.ok(html.includes(t("optical.menu.javaFound")));
});

test("a form without title rows lists a Java menu's items in the panel", () => {
  const listed = renderPanel({
    menu: javaMenu,
    listsJavaItems: true,
    selected: new Set(["t2"]),
  });
  assert.match(
    listed,
    /aria-pressed="false"[^>]*>(?:(?!<\/button>).)*Title t1/,
  );
  assert.match(listed, /aria-pressed="true"[^>]*>(?:(?!<\/button>).)*Title t2/);
  assert.ok(!listed.includes("Title t3"));
  assert.ok(!renderPanel({ menu: javaMenu }).includes("aria-pressed"));
});

test("the panel says when a Java menu is being run", () => {
  const html = renderPanel({
    menu: { status: "JAVA", pages: [], fetchingAhead: true },
  });
  assert.match(html, /role="status"/);
  assert.ok(html.includes("running this disc"));
});
