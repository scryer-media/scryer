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
