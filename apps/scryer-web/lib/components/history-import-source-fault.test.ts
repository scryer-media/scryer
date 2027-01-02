import assert from "node:assert/strict";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { createElement, type ComponentType, type Context } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { createServer } from "vite";

import type { Translate } from "@/components/root/types";
import type { TitleHistoryEvent } from "@/lib/types";

const WEB_ROOT = fileURLToPath(new URL("../..", import.meta.url));
const translate: Translate = (key) => key;

test("an import failure shows its source fault, and the server's sentence for an unknown one", async () => {
  const server = await createServer({
    root: WEB_ROOT,
    server: { middlewareMode: true },
    appType: "custom",
    logLevel: "silent",
  });

  try {
    const [detailModule, contextModule] = await Promise.all([
      server.ssrLoadModule("/components/common/history-event-detail.tsx"),
      server.ssrLoadModule("/lib/context/translate-context.tsx"),
    ]);
    const Detail = detailModule.HistoryEventDetailContent as ComponentType<{
      event: TitleHistoryEvent;
    }>;
    const TranslateContext =
      contextModule.TranslateContext as Context<Translate | null>;
    const render = (importSourceFault: string | null) =>
      renderToStaticMarkup(
        createElement(
          TranslateContext.Provider,
          { value: translate },
          createElement(Detail, {
            event: {
              id: "event-1",
              eventType: "import_failed",
              failureReason: "server sentence",
              failureReasonCode: null,
              importSourceFault,
              dataJson: null,
            } as unknown as TitleHistoryEvent,
          }),
        ),
      );

    const known = render("IMPORT_SOURCE_HOST_UNREACHABLE");
    assert.ok(
      known.includes(
        "importHistory.sourceFault.IMPORT_SOURCE_HOST_UNREACHABLE",
      ),
      known,
    );
    assert.ok(!known.includes("server sentence"), known);
    for (const fault of ["IMPORT_SOURCE_FUTURE", null])
      assert.ok(render(fault).includes("server sentence"));
  } finally {
    await server.close();
  }
});

test("an expanded grab names its episodes and shows no id, code or JSON", async () => {
  const server = await createServer({
    root: WEB_ROOT,
    server: { middlewareMode: true },
    appType: "custom",
    logLevel: "silent",
  });

  try {
    const [detailModule, contextModule] = await Promise.all([
      server.ssrLoadModule("/components/common/history-event-detail.tsx"),
      server.ssrLoadModule("/lib/context/translate-context.tsx"),
    ]);
    const Detail = detailModule.HistoryEventDetailContent as ComponentType<{
      event: TitleHistoryEvent;
      episodesById: ReadonlyMap<string, object>;
    }>;
    const TranslateContext =
      contextModule.TranslateContext as Context<Translate | null>;
    const episode = (id: string, episodeNumber: number, title: string) => ({
      id,
      seasonNumber: "1",
      episodeNumber: String(episodeNumber),
      episodeLabel: null,
      title,
    });
    const comparison = (fileId: string, episodeIds: string[]) => ({
      fileId,
      episodeIds,
      previousScore: 245,
      delta: 15,
    });
    const html = renderToStaticMarkup(
      createElement(
        TranslateContext.Provider,
        { value: translate },
        createElement(Detail, {
          event: {
            id: "event-1",
            eventType: "grabbed",
            episodeIds: ["raw-ep-1", "raw-ep-2"],
            scoring: {
              candidateScore: 260,
              previousScore: 245,
              delta: 15,
              decisionCode: "upgrade",
              decidedBy: null,
              entries: [],
              comparisons: [
                comparison("raw-file-1", ["raw-ep-1"]),
                comparison("raw-file-2", ["raw-ep-2"]),
              ],
            },
            dataJson: {
              type: "release_grabbed",
              data: {
                title: { title_name: "Example Show", facet: "anime" },
                episode_ids: ["raw-ep-1", "raw-ep-2"],
                release_facts: { quality: "1080P" },
              },
            },
          } as unknown as TitleHistoryEvent,
          episodesById: new Map([
            ["raw-ep-1", episode("raw-ep-1", 1, "First")],
            ["raw-ep-2", episode("raw-ep-2", 2, "Second")],
          ]),
        }),
      ),
    );

    for (const text of ["S01E01 · First", "S01E02 · Second", "1080P"]) {
      assert.ok(html.includes(text), html);
    }
    for (const raw of ["raw-ep", "raw-file", "release_grabbed", "title_name"]) {
      assert.ok(!html.includes(raw), html);
    }
  } finally {
    await server.close();
  }
});
