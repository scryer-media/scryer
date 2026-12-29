import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test, { after, before } from "node:test";
import { fileURLToPath } from "node:url";
import { buildSchema, isEnumType } from "graphql";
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
import { opticalRefusalMessage } from "../utils/optical-error-message.ts";
import { interpolate } from "../i18n/types.ts";
import type { OpticalTitleNotOffered } from "../graphql/optical.ts";
import type { MediaUnsupportedTitleCause } from "../types/media-analysis.ts";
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
  { id: "s1", tag: "S00E01", seasonNumber: "0", episodeNumber: "1" },
  { id: "e1", tag: "S01E01", seasonNumber: "1", episodeNumber: "1" },
  { id: "e2", tag: "S01E02", seasonNumber: "1", episodeNumber: "2" },
].map((episode) => ({
  ...episode,
  title: null,
  label: `Episode ${episode.tag}`,
  season: Number(episode.seasonNumber),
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
  const film = await server.ssrLoadModule(
    "/components/views/optical/optical-film-import.tsx",
  );
  const modules: Record<string, Record<string, unknown>> = {
    panel,
    mapping,
    film,
  };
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
const splitting = {
  splits: new Map(),
  refusal: null,
  menuAvailable: true,
  cleared: [],
  onSplit: () => {},
  onFollowMenu: () => {},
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
    onChoose: () => {},
    ...over,
  });

/** `text` as markup spells it. */
const renderText = (text: string) =>
  renderToStaticMarkup(createElement("i", null, text)).slice(3, -4);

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

test("a menu button that plays a title says it opens a picker", () => {
  const opens = (html: string) =>
    / aria-haspopup="dialog"/.test(
      element(html, "map-menu-page-button-0", "button"),
    );
  assert.ok(opens(renderMapping([])));
  assert.ok(opens(renderMapping([["t1", ["e1"]]])));
  // A confirmed mapping, and a series without episodes, have none to open.
  assert.ok(!opens(renderMapping([], { locked: true })));
  assert.ok(!opens(renderMapping([], { episodes: [] })));
});

test("what a menu button came to is said below the menu", () => {
  const plain = above(renderMapping([]), "map-menu-page");
  assert.ok(!plain.includes('id="map-menu-notice"'));
  // Assigning episodes moves nothing above the menu.
  const assigned = renderMapping([["t1", ["e1"]]]);
  assert.equal(above(assigned, "map-menu-page"), plain);
  // The line is there before it has anything to say.
  assert.match(element(assigned, "map-menu-notice", "p"), /role="status"/);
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
      onChoose: (...choice: unknown[]) => changes.push(choice),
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

test("an episode Scryer filled in is marked on the menu, and a chosen one is not", () => {
  const html = renderMapping(
    [
      ["t1", ["e1"]],
      ["t2", ["e2"]],
    ],
    {
      filled: new Set(["t1"]),
      suggestions: {
        byTitle: new Map([
          ["t1", "e1"],
          ["t2", "e1"],
        ]),
      },
    },
  );
  // The menu's tags tell the two apart; the rows carry no mark.
  assert.ok(!html.includes('id="map-titles-title-0-filled"'));
  const tag = (index: number) =>
    html
      .slice(html.indexOf(`id="map-menu-page-badge-${index}"`))
      .split("</span>")[0];
  assert.match(tag(0), /data-filled="true"/);
  assert.doesNotMatch(tag(1), /data-filled/);
});

test("a button's tag is beside it, takes no clicks and is read out with it", () => {
  const html = renderPanel({
    tags: new Map([
      ["t1", ["S01E01"]],
      ["t2", ["S01E02", "S01E03"]],
    ]),
  });
  for (const [index, held] of [
    [0, ["S01E01"]],
    [1, ["S01E02", "S01E03"]],
  ] as const) {
    const own = element(html, `menu-page-button-${index}`, "button");
    // It would hide the button's own words, and be clipped by it.
    assert.ok(!own.includes("badge"));
    assert.match(
      element(html, `menu-page-badge-${index}`, "span"),
      /^<span[^>]*aria-hidden="true"[^>]*class="[^"]*\bpointer-events-none\b/,
    );
    const label = /aria-label="([^"]*)"/.exec(own)?.[1] ?? "";
    for (const tag of held) assert.ok(label.includes(tag), label);
  }
  assert.ok(!html.includes('id="menu-page-badge-2"'));
});

test("a preview button without previews works and is tied to the reason", () => {
  const sentences = new Set<string>();
  for (const reason of [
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
  assert.equal(sentences.size, 3);

  // Before the read stills may still come, so nothing is ruled out.
  for (const previewsUnavailable of [null, "NOT_READ_YET"]) {
    const html = renderMapping([], { previewsUnavailable });
    assert.ok(!html.includes("previews-unavailable"));
  }
});

test("before the read a preview button waits for stills only while they come", () => {
  const early = (over: object) => ({
    previewsUnavailable: "NOT_READ_YET",
    earlyPreviews: {
      running: false,
      state: null,
      cause: null,
      titles: [],
      ...over,
    },
  });
  const failed = renderMapping(
    [],
    early({ state: "FAILED", cause: "SCRAMBLED" }),
  );
  assert.ok(
    element(failed, "map-titles-previews-unavailable", "p").includes(
      en["optical.earlyPreview.scrambled"],
    ),
  );
  const running = renderMapping([], early({ running: true }));
  assert.ok(!running.includes("previews-unavailable"));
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
    const shownMenu = {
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
    };
    // The details of a disc's only title start open.
    return titles.map((title) => {
      const html = renderMapping([], {
        menu: shownMenu,
        titles: [{ ...title, chapters: [], splitStatus: "NO_MENU" }],
        splitting,
      });
      return html.includes('id="map-titles-title-0-button"')
        ? element(html, "map-titles-title-0-button", "div")
        : null;
    });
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

const withheldTitles: OpticalTitleNotOffered[] = [
  {
    discTitleId: "t2.5",
    reason: "OPTICAL_TITLE_NAVIGATION_UNSUPPORTED",
    navigation: ["PROGRAM_CHAIN_LOOP"],
    unsupportedCauses: [],
    durationSeconds: 1500,
  },
  {
    discTitleId: "t4",
    reason: "OPTICAL_TITLE_STILL",
    navigation: [],
    unsupportedCauses: [],
    durationSeconds: null,
  },
];
const LOOP = t("mediaInfo.dvdNavigation.PROGRAM_CHAIN_LOOP");
const STILL = opticalRefusalMessage("OPTICAL_TITLE_STILL", t);
/** The ids drawn, in the order they are drawn, of `wanted`. */
const drawn = (html: string, wanted: RegExp) =>
  [...html.matchAll(/ id="([^"]*)"/g)]
    .map((match) => match[1]!)
    .filter((id) => wanted.test(id));

test("a title that is not offered is a row of the listing with its reason", () => {
  for (const locked of [false, true]) {
    const html = renderMapping([["t1", ["e1"]]], {
      withheld: withheldTitles,
      locked,
    });
    assert.deepEqual(
      drawn(html, /^map-titles-(title-\d+|withheld-[a-z0-9-]+)$/),
      [
        "map-titles-title-0",
        "map-titles-title-1",
        "map-titles-withheld-t2-5",
        "map-titles-title-2",
        "map-titles-withheld-t4",
      ],
    );
    const loop = element(html, "map-titles-withheld-t2-5", "tr");
    assert.ok(loop.includes(renderText(LOOP)));
    assert.ok(loop.includes("Title t2.5"));
    const still = element(html, "map-titles-withheld-t4", "tr");
    assert.ok(still.includes(renderText(STILL)));
    // Neither can be mapped, previewed or removed.
    for (const row of [loop, still]) {
      assert.doesNotMatch(row, /<(button|input|select)|role="(alert|status)"/);
    }
  }
});

test("a title that cannot be read says why where the server names it", () => {
  const reason = renderText(
    opticalRefusalMessage("OPTICAL_TITLE_UNSUPPORTED", t),
  );
  const row = (...unsupportedCauses: MediaUnsupportedTitleCause[]) => {
    const html = renderMapping([], {
      withheld: [
        {
          discTitleId: "t9",
          reason: "OPTICAL_TITLE_UNSUPPORTED",
          navigation: [],
          unsupportedCauses,
          durationSeconds: 750,
        },
      ],
    });
    return element(html, "map-titles-withheld-t9", "tr");
  };
  const schema = buildSchema(
    readFileSync(
      new URL("../../../../api/graphql/schema.graphql", import.meta.url),
      "utf8",
    ),
  );
  const type = schema.getType("MediaUnsupportedTitleCauseValue");
  assert.ok(isEnumType(type));
  const generic = row();
  assert.ok(generic.includes(reason));
  const known = type
    .getValues()
    .map((value) => value.name as MediaUnsupportedTitleCause)
    .filter((cause) => cause !== "UNKNOWN");
  assert.equal(known.length, 5);
  for (const cause of known) {
    const sentence = en[
      `optical.unsupportedCause.${cause}` as keyof typeof en
    ] as string | undefined;
    assert.ok(sentence, cause);
    assert.ok(row(cause).includes(`${reason} ${renderText(sentence)}`), cause);
  }
  // Nothing but the reason for a cause without a name, or a later one.
  for (const cause of ["UNKNOWN", "SOMETHING_LATER"]) {
    assert.equal(row(cause as MediaUnsupportedTitleCause), generic, cause);
  }
});

test("a listing without withheld titles is drawn as before", () => {
  assert.equal(renderMapping([], { withheld: [] }), renderMapping([]));
});

test("a film's list says why a title is not offered, at its place", () => {
  const title = (id: string, durationSeconds: number) => ({
    id,
    durationSeconds,
    chapterCount: 1,
    clipCount: 1,
    angleCount: 1,
    audioTracks: [],
    subtitleTracks: [],
    dolbyVision: false,
    sameClipsAs: [],
    sameClipsCopiedTitleId: null,
  });
  const html = render("film", "OpticalFilmTitleList", {
    id: "film",
    folder: {
      holdReasonCode: null,
      automaticTitleId: null,
      titleCount: 2,
      titles: [title("t1", 7200), title("t3", 1400)],
    },
    withheld: withheldTitles,
    value: null,
    onChange: () => {},
  });
  assert.deepEqual(drawn(html, /^film-withheld/), [
    "film-withheld-t2-5",
    "film-withheld-t4",
  ]);
  const row = element(html, "film-withheld-t2-5", "li");
  assert.ok(row.includes(renderText(LOOP)));
  assert.doesNotMatch(row, /<(button|input|select)/);
  // By length: after the film, before the shorter title.
  const at = (text: string) => html.lastIndexOf(text);
  assert.ok(at("Title t1") < at("Title t2.5"));
  assert.ok(at("Title t2.5") < at("Title t3"));
});
