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
import type { OpticalDrive } from "../graphql/optical.ts";

const t: Translate = (key) => key;

const drive: OpticalDrive = {
  id: "drive-1",
  workerId: "worker-1",
  workerName: "Sample worker",
  state: "READY",
  formats: ["DVD"],
  label: "SAMPLE_DISC",
  discKind: "DVD_VIDEO",
  finishedImportId: null,
};
const openImport = {
  id: "import-1",
  state: "OPEN",
  readPhase: "READY",
  viewerCanCancel: true,
};

let server: ViteDevServer;
let render: (
  openByDrive: ReadonlyMap<string, object>,
  over?: Partial<OpticalDrive>,
) => string;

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
  const entry = await server.ssrLoadModule(
    "/components/views/optical/optical-disc-entry.tsx",
  );
  const Groups = entry.OpticalDiscGroups as ComponentType<
    Record<string, unknown>
  >;
  const nothing = () => {};
  render = (openByDrive, over = {}) =>
    renderToStaticMarkup(
      createElement(
        TranslateContext.Provider,
        { value: t },
        createElement(Groups, {
          id: "discs",
          drives: [{ ...drive, ...over }],
          openByDrive,
          actions: {
            inspecting: null,
            ejecting: null,
            cancelling: null,
            onImport: nothing,
            onContinue: nothing,
            onCancel: nothing,
            onEject: nothing,
          },
        }) as ReactNode,
      ),
    );
});

after(async () => {
  await server?.close();
});

const offered = (html: string) =>
  ["import", "eject", "continue", "cancel"].filter((action) =>
    html.includes(`id="discs-worker-0-drive-0-${action}"`),
  );

test("a disc with no import can be imported or ejected", () => {
  assert.deepEqual(offered(render(new Map())), ["import", "eject"]);
});

test("a disc already imported, or without video, can only be ejected", () => {
  for (const over of [
    { finishedImportId: "import-1" },
    { discKind: "AUDIO_CD" },
    { discKind: "OTHER" },
  ] as const) {
    assert.deepEqual(offered(render(new Map(), over)), ["eject"]);
  }
});

test("a disc with an open import goes on with it or cancels it", () => {
  assert.deepEqual(offered(render(new Map([["drive-1", openImport]]))), [
    "continue",
    "cancel",
  ]);
});

test("an import is not offered to be cancelled to a viewer who may not", () => {
  const others = { ...openImport, viewerCanCancel: false };
  assert.deepEqual(offered(render(new Map([["drive-1", others]]))), [
    "continue",
  ]);
});
