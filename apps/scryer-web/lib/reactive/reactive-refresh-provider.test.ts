import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { createRequire } from "node:module";
import path from "node:path";
import test from "node:test";
import { createElement, type FunctionComponent } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import ts from "typescript";
import type {
  QueueTitleSidePanelOverviewRefreshOptions,
  ReactiveRefreshContextValue,
} from "@/lib/context/reactive-refresh-context";

const require = createRequire(import.meta.url);
const webRoot = path.resolve(import.meta.dirname, "../..");

function loader(overrides: Record<string, unknown>) {
  const cache = new Map<string, Record<string, unknown>>();
  return function load(file: string): Record<string, unknown> {
    const cached = cache.get(file);
    if (cached) return cached;
    const module = { exports: {} as Record<string, unknown> };
    cache.set(file, module.exports);
    const code = ts.transpileModule(readFileSync(file, "utf8"), {
      compilerOptions: {
        module: ts.ModuleKind.CommonJS,
        target: ts.ScriptTarget.ES2022,
        jsx: ts.JsxEmit.ReactJSX,
      },
    }).outputText;
    const localRequire = (id: string): unknown => {
      if (id in overrides) return overrides[id];
      if (!id.startsWith("@/") && !id.startsWith(".")) return require(id);
      const base = id.startsWith("@/")
        ? path.join(webRoot, id.slice(2))
        : path.resolve(path.dirname(file), id);
      const resolved = [base, `${base}.ts`, `${base}.tsx`].find(existsSync);
      assert.ok(resolved, id);
      return load(resolved);
    };
    new Function("require", "module", "exports", code)(
      localRequire,
      module,
      module.exports,
    );
    return module.exports;
  };
}

/** The document the provider sends for one queued overview refresh. */
async function overviewRefreshDocument(
  runTimers: () => void,
  includePrivileged: boolean,
) {
  const documents: string[] = [];
  const client = {
    query: (document: string) => {
      documents.push(document);
      return {
        toPromise: async () => ({
          data: {
            titleSidePanelOverviewTitleAction0: { id: "title-1" },
            titleSidePanelOverviewSetupStatusAction0: {
              hasDownloadClients: false,
            },
          },
        }),
      };
    },
  };
  const load = loader({
    urql: { ...require("urql"), useClient: () => client },
    "@/lib/graphql/ws-client": { wsClient: {} },
  });
  const { ReactiveRefreshProvider } = load(
    path.join(webRoot, "components/root/reactive-refresh-provider.tsx"),
  ) as { ReactiveRefreshProvider: FunctionComponent };
  const { useReactiveRefresh } = load(
    path.join(webRoot, "lib/context/reactive-refresh-context.tsx"),
  ) as { useReactiveRefresh: () => ReactiveRefreshContextValue };

  type Snapshot = Parameters<
    QueueTitleSidePanelOverviewRefreshOptions["apply"]
  >[0];
  const applied = new Promise<Snapshot>((resolve, reject) => {
    const Page = () => {
      useReactiveRefresh().queueTitleSidePanelOverviewRefresh({
        titleId: "title-1",
        blocklistLimit: 300,
        projection: "SERIES",
        includePrivileged,
        apply: resolve,
        onError: reject,
      });
      return null;
    };
    renderToStaticMarkup(
      createElement(ReactiveRefreshProvider, null, createElement(Page)),
    );
  });
  runTimers();
  const snapshot = await applied;
  assert.equal(documents.length, 1);
  return { document: documents[0], snapshot };
}

test("a viewer's overview refresh asks for no privileged field", async (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });

  const { document, snapshot } = await overviewRefreshDocument(
    () => t.mock.timers.runAll(),
    false,
  );

  assert.equal(document.includes("titleReleaseBlocklist("), false);
  assert.equal(document.includes("setupStatus"), false);
  assert.deepEqual(snapshot.title, { id: "title-1" });
  // Not asked, so nothing claims that no download client is configured.
  assert.equal(snapshot.hasDownloadClients, true);
});

test("a manager's overview refresh keeps the privileged fields", async (t) => {
  t.mock.timers.enable({ apis: ["setTimeout"] });

  const { document, snapshot } = await overviewRefreshDocument(
    () => t.mock.timers.runAll(),
    true,
  );

  assert.equal(document.includes("titleReleaseBlocklist("), true);
  assert.equal(document.includes("setupStatus"), true);
  assert.equal(snapshot.hasDownloadClients, false);
});
