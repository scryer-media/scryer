import assert from "node:assert/strict";
import test, { after, before } from "node:test";
import { fileURLToPath } from "node:url";
import { createElement, type ComponentType, type Context } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { createServer, type ViteDevServer } from "vite";
import type { Translate } from "@/components/root/types";
import en from "../i18n/locales/en.ts";
import { interpolate } from "../i18n/types.ts";
import type {
  OpticalChapterCut,
  OpticalSplitStatus,
} from "../utils/optical-piece-types.ts";
import type { DiscMenu } from "../utils/optical-menu.ts";
import {
  type TitleSplit,
  WHOLE_TITLE,
  discTitleName,
  parseDiscTitleId,
  splitTitleIds,
} from "../utils/optical-pieces.ts";

const t: Translate = (key, values) =>
  interpolate(en[key as keyof typeof en] ?? key, values ?? {});

let server: ViteDevServer;
let render: (module: "split" | "mapping", props: object) => string;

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
  const split = await server.ssrLoadModule(
    "/components/views/optical/optical-title-split.tsx",
  );
  const mapping = await server.ssrLoadModule(
    "/components/views/optical/optical-series-mapping.tsx",
  );
  const components = {
    split: split.OpticalTitleSplit,
    mapping: mapping.OpticalSeriesMapping,
  };
  render = (module, props) =>
    renderToStaticMarkup(
      createElement(
        TranslateContext.Provider,
        { value: t },
        createElement(components[module] as ComponentType<object>, props),
      ),
    );
});
after(async () => {
  await server.close();
});

/** The element of `id`, with what is in it. */
const element = (html: string, id: string, tag: string) => {
  const at = html.indexOf(`id="${id}"`);
  assert.notEqual(at, -1, id);
  const from = html.lastIndexOf(`<${tag}`, at);
  return html.slice(from, html.indexOf(`</${tag}>`, from));
};

const chapters = Array.from({ length: 12 }, (_, index) => ({
  number: index + 1,
  start: index * 300,
  cut: (index === 3
    ? "INSIDE_VIDEO_OBJECT"
    : index === 4
      ? "NOT_POSSIBLE"
      : "CLEAN") as OpticalChapterCut,
}));
const TWO: TitleSplit = { firstChapters: [1, 6], lastChapter: 10 };
const whole = (splitStatus: OpticalSplitStatus) => ({
  id: "1",
  label: discTitleName("1", t),
  durationSeconds: 3600,
  chapters,
  splitStatus,
  unusedChapters:
    splitStatus === "SPLIT" ? [{ first: 11, last: 12 }] : undefined,
});
const runs = splitTitleIds("1", TWO, chapters.length).map((id) => {
  const parsed = parseDiscTitleId(id);
  assert.equal(parsed.kind, "CHAPTERS");
  const { first, last } = parsed as { first: number; last: number };
  return {
    id,
    label: discTitleName(id, t),
    durationSeconds: 1500,
    partOf: { titleId: "1", item: null, chapters: { first, last } },
  };
});
const splitting = {
  splits: new Map(),
  refusal: null,
  menuAvailable: true,
  cleared: [],
  onSplit: () => {},
  onFollowMenu: () => {},
};
/** One button at the third chapter of the second run. */
const menu: DiscMenu = {
  status: "AVAILABLE",
  pages: [
    {
      number: 1,
      passesOn: false,
      width: 720,
      height: 480,
      background: "INCLUDED",
      still: null,
      buttons: [
        {
          number: 1,
          autoAction: false,
          rect: { x: 100, y: 100, width: 200, height: 40 },
          wordsArea: null,
          pictures: [],
          targets: [
            {
              kind: "CHAPTER",
              number: 1,
              chapter: 8,
              audio: null,
              subtitle: null,
              angle: null,
              computed: false,
              resolved: {
                kind: "TITLES",
                titleIds: ["1"],
                chapter: 8,
                page: null,
                playAll: false,
              },
            },
          ],
        },
      ],
    },
  ],
};
const renderMapping = (over: object = {}) =>
  render("mapping", {
    id: "map",
    menu: null,
    previews: {
      previews: [],
      refusal: null,
      request: () => {},
      ticket: async () => ({ reason: null }),
    },
    previewsUnavailable: null,
    titles: [whole("SPLIT"), ...runs],
    episodes: [
      { id: "e1", tag: "S01E01", seasonNumber: "1", episodeNumber: "1" },
      { id: "e2", tag: "S01E02", seasonNumber: "1", episodeNumber: "2" },
    ].map((episode) => ({
      ...episode,
      title: null,
      label: `Episode ${episode.tag}`,
      season: Number(episode.seasonNumber),
    })),
    assignments: new Map(),
    onChoose: () => {},
    splitting,
    ...over,
  });

test("a split title's parts are listed under it and take the episodes", () => {
  const html = renderMapping();
  const rows = [0, 1, 2].map((row) =>
    element(html, `map-titles-title-${row}`, "tr"),
  );
  assert.ok(rows[0].includes("Title 1"));
  assert.ok(rows[1].includes("Title 1, chapters 1–5"));
  assert.ok(rows[2].includes("Title 1, chapters 6–10"));
  // The title itself takes none, and says which chapters no part plays.
  assert.ok(rows[0].includes('id="map-titles-title-0-split-into"'));
  assert.ok(rows[0].includes("Chapters not used: 11–12"));
  for (const row of [1, 2]) {
    assert.ok(!rows[row].includes("-split-into"));
    assert.ok(!rows[row].includes(`id="map-titles-title-${row}-split"`));
  }
});

test("a title can be split by hand only where it is offered", () => {
  const button = "map-titles-title-0-split";
  // The details of a disc's only title start open.
  const only = { titles: [whole("NO_MENU")] };
  const html = renderMapping(only);
  assert.match(element(html, button, "button"), /aria-expanded="false"/);
  assert.match(
    element(html, button, "button"),
    /aria-label="Split Title 1 by chapters"/,
  );
  for (const over of [
    { ...only, splitting: null },
    { ...only, locked: true },
    { titles: [whole("NOT_SPLITTABLE")] },
  ]) {
    assert.ok(!renderMapping(over).includes(`id="${button}"`));
  }
});

test("the only title left whole says why it was not split", () => {
  const line = (status: OpticalSplitStatus) =>
    element(
      renderMapping({ titles: [whole(status)] }),
      "map-titles-title-0-details",
      "tr",
    );
  const lines = (
    [
      "NO_MENU",
      "MENU_NOT_READ",
      "NO_CHAPTER_BUTTONS",
      "STARTS_UNCLEAR",
      "SEPARATE_TITLES",
      "NOT_SPLITTABLE",
    ] as const
  ).map(line);
  assert.equal(new Set(lines).size, lines.length);
  assert.ok(!lines.some((each) => each.includes("optical.")));
  // With several titles their details start closed.
  assert.ok(!renderMapping().includes('id="map-titles-title-0-details"'));
});

test("episodes a changed split gave up are named", () => {
  const html = renderMapping({ splitting: { ...splitting, cleared: ["e2"] } });
  const notice = element(html, "map-split-cleared", "p");
  assert.match(notice, /role="status"/);
  assert.ok(notice.includes("S01E02"));
  // The status is there before it has anything to say.
  assert.ok(renderMapping().includes('id="map-split-cleared"'));
});

test("a menu button at a chapter stands for the part that holds it", () => {
  const html = renderMapping({
    menu,
    assignments: new Map([["1.6-10", ["e2"]]]),
  });
  const button = element(html, "map-menu-page-button-0", "button");
  const label = /aria-label="([^"]*)"/.exec(button)?.[1] ?? "";
  assert.ok(label.includes("chapters 6–10"), label);
  assert.ok(label.includes("S01E02"), label);
});

const renderSplit = (over: object = {}) =>
  render("split", {
    id: "split",
    title: whole("SPLIT"),
    split: TWO,
    refusal: null,
    onSplit: () => {},
    onFollowMenu: () => {},
    ...over,
  });
const box = (html: string, chapter: number) =>
  element(html, `split-chapter-${chapter}`, "button");

test("each chapter shows its start time, its tick and how it can be cut", () => {
  const html = renderSplit();
  for (const { number } of chapters) {
    assert.equal(
      /aria-checked="true"/.test(box(html, number)),
      TWO.firstChapters.includes(number),
      `chapter ${number}`,
    );
  }
  assert.ok(html.includes("Chapter 6 · 0:25:00"));
  assert.ok(html.includes("the cut is less clean"));
  assert.ok(html.includes("the disc has no safe cut at this chapter"));
  // Less clean can be chosen, impossible cannot.
  assert.doesNotMatch(box(html, 4), / disabled=""/);
  assert.match(box(html, 5), / disabled=""/);
});

test("a title kept whole has nothing to undo", () => {
  const useWhole = (html: string) => element(html, "split-whole", "button");
  assert.doesNotMatch(useWhole(renderSplit()), / disabled=""/);
  assert.match(useWhole(renderSplit({ split: WHOLE_TITLE })), / disabled=""/);
  assert.ok(renderSplit().includes('id="split-menu"'));
  assert.ok(
    !renderSplit({ onFollowMenu: undefined }).includes('id="split-menu"'),
  );
});

test("a refused split is said beside the chapters", () => {
  const html = renderSplit({ refusal: "No safe cut" });
  const alert = element(html, "split-refused", "p");
  assert.match(alert, /role="alert"/);
  assert.ok(alert.includes("No safe cut"));
  assert.ok(!renderSplit().includes('id="split-refused"'));
});
