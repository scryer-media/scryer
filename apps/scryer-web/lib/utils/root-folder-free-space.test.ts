import assert from "node:assert/strict";
import test, { after, before } from "node:test";
import { fileURLToPath } from "node:url";
import { createServer, type ViteDevServer } from "vite";

const WEB_ROOT = fileURLToPath(new URL("../..", import.meta.url));

type RootFolderFreeSpaceLabel = (
  root: { availableBytes?: number | string | null },
  t: (key: string, params?: Record<string, string>) => string,
) => string | null;

let server: ViteDevServer;
let rootFolderFreeSpaceLabel: RootFolderFreeSpaceLabel;

before(async () => {
  server = await createServer({
    root: WEB_ROOT,
    server: { middlewareMode: true },
    appType: "custom",
    logLevel: "silent",
  });
  const module = await server.ssrLoadModule(
    "/lib/utils/root-folder-free-space.ts",
  );
  rootFolderFreeSpaceLabel =
    module.rootFolderFreeSpaceLabel as RootFolderFreeSpaceLabel;
});

after(async () => {
  await server.close();
});

const t = (key: string, params?: Record<string, string>) =>
  `${key}:${params?.size ?? ""}`;

test("a root with a current figure shows it as free space", () => {
  assert.equal(
    rootFolderFreeSpaceLabel({ availableBytes: 1_649_267_441_664 }, t),
    "dashboard.storageFree:1.5 TiB",
  );
  assert.equal(
    rootFolderFreeSpaceLabel({ availableBytes: "2147483648" }, t),
    "dashboard.storageFree:2.0 GiB",
  );
});

test("a root without a figure shows nothing", () => {
  assert.equal(rootFolderFreeSpaceLabel({ availableBytes: null }, t), null);
  assert.equal(rootFolderFreeSpaceLabel({}, t), null);
  assert.equal(
    rootFolderFreeSpaceLabel({ availableBytes: "not-a-number" }, t),
    null,
  );
});
