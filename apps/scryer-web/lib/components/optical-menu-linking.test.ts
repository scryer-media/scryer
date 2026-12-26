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
  wordsArea: null,
  pictures: [],
  targets: [
    {
      kind: "TITLE",
      number: null,
      chapter: null,
      audio: null,
      subtitle: null,
      angle: null,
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
  background: "INCLUDED",
  still: null,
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
    onChooseTitle: () => {},
    ...over,
  });
/** Previews can be asked for, and none was. */
const noneAsked = {
  previews: [],
  refusal: null,
  request: () => {},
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

test("buttons of one title say the streams and the angle they select", () => {
  const plays = (number: number, selection: object): MenuButton => {
    const plain = button(
      number,
      number * 200,
      resolved({ kind: "TITLES", titleIds: ["t1"] }),
    );
    return { ...plain, targets: [{ ...plain.targets[0], ...selection }] };
  };
  const html = renderPanel({
    menu: {
      ...menu,
      pages: [
        {
          ...page,
          buttons: [
            plays(1, {}),
            plays(2, { audio: 2 }),
            plays(3, { audio: 2, subtitle: 3, angle: 4 }),
          ],
        },
      ],
    },
  });
  const labels = [0, 1, 2].map(
    (index) =>
      /title="([^"]*)"/.exec(
        element(html, `menu-page-button-${index}`, "button"),
      )?.[1],
  );
  assert.deepEqual(labels, [
    "Selects Title t1",
    "Selects Title t1 · audio track 2",
    "Selects Title t1 · audio track 2 · subtitle track 3 · angle 4",
  ]);
});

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

test("assigned episodes stay with their titles when another menu comes", () => {
  const assignments: [string, string[]][] = [
    ["t1", ["e1"]],
    ["t3", ["e2"]],
  ];
  const changes: unknown[] = [];
  /** The tags on the menu's buttons, by the button's place on the page. */
  const tagged = (shown: DiscMenu) => {
    const html = renderMapping(assignments, {
      menu: shown,
      onAssignmentsChange: (next: unknown) => changes.push(next),
    });
    return [0, 1, 2].map(
      (index) =>
        /S\d\dE\d\d/.exec(
          element(html, `map-menu-page-button-${index}`, "button"),
        )?.[0] ?? null,
    );
  };
  // The same menu, brought by a later source.
  const ahead: DiscMenu = { ...menu, origin: "LIBRARY_FETCH" };
  assert.deepEqual(tagged(ahead), ["S01E01", null, "S01E02"]);
  assert.deepEqual(tagged({ ...menu, origin: "FULL_READ" }), tagged(ahead));
  // Another one in its place: its pages and buttons are numbered anew.
  const other: DiscMenu = {
    ...menu,
    origin: "FULL_READ",
    pages: [
      {
        ...page,
        number: 7,
        buttons: ["t3", "t2", "t1"].map((id, index) =>
          button(
            index + 11,
            200 + index * 200,
            resolved({ kind: "TITLES", titleIds: [id] }),
          ),
        ),
      },
    ],
  };
  assert.deepEqual(tagged(other), ["S01E02", null, "S01E01"]);
  assert.deepEqual(changes, []);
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

test("a button is shown beside its title by its picture, or by the still where its words are", () => {
  const box = {
    state: "NORMAL",
    rect: { x: 0, y: 0, width: 200, height: 40 },
    url: "/box.webp",
  };
  const area = { x: 0, y: 900, width: 1000, height: 40 };
  const shown = (still: object | null) => {
    const html = renderMapping([], {
      menu: {
        ...menu,
        pages: [
          {
            ...page,
            still,
            buttons: page.buttons.map((button, index) => ({
              ...button,
              pictures: index === 1 ? [box] : [],
              wordsArea: index === 0 ? area : null,
            })),
          },
        ],
      },
    });
    return [0, 1, 2].map((index) =>
      html.includes(`id="map-titles-title-${index}-button"`)
        ? element(html, `map-titles-title-${index}-button`, "div")
        : null,
    );
  };
  const ratio = (html: string | null | undefined) =>
    Number(Number(/aspect-ratio:([\d.]+)/.exec(html ?? "")?.[1]).toFixed(3));
  const whole = { x: 0, y: 0, width: 1920, height: 1080 };
  const [words, own, bare] = shown({
    state: "NORMAL",
    rect: whole,
    url: "/still.webp",
  });
  assert.equal(ratio(words), 25);
  assert.equal(ratio(own), 5);
  assert.equal(ratio(bare), 5);
  // Without a still only a button's own picture is left.
  const [noWords, ownStill, nothing] = shown(null);
  assert.equal(noWords, null);
  assert.equal(ratio(ownStill), 5);
  assert.equal(nothing, null);
});

test("the panel says that a worker is making the menu, whatever its kind", () => {
  for (const status of ["JAVA", "NOT_READY"]) {
    const html = renderPanel({
      menu: { status, pages: [], fetchingAhead: true },
    });
    assert.match(html, /role="status"/);
    assert.ok(
      html.includes(en["optical.menu.fetchingAhead"].replaceAll("'", "&#x27;")),
    );
  }
});

test("a menu without pages names the file at fault", () => {
  const shown = (file: string | null) =>
    renderPanel({
      menu: {
        status: "JAVA",
        pages: [],
        pagesOutcome: {
          state: "FAILED",
          failure: "FILE_MALFORMED",
          cause: {
            kind: "READ_MENU_CLIPS_FAILED",
            file,
            count: null,
            of: null,
            expectedBytes: null,
            actualBytes: null,
            message: null,
            error: null,
            exitStatus: null,
            ioFault: null,
            uploadFault: null,
            uploadStatus: null,
            uploadRefusal: null,
          },
        },
      },
    });
  const html = shown("BDMV/JAR/00000.jar");
  assert.ok(html.includes('id="menu-pages-cause"'));
  assert.ok(html.includes("BDMV/JAR/00000.jar"));
  assert.ok(!shown(null).includes('id="menu-pages-cause"'));
});

test("a menu that came in part says so under its page", () => {
  const under = (state: string) =>
    renderPanel({ menu: { ...menu, pagesOutcome: { state, failure: null } } });
  assert.ok(under("PARTIAL").includes('id="menu-partial"'));
  assert.ok(!under("COMPLETE").includes('id="menu-partial"'));
});
