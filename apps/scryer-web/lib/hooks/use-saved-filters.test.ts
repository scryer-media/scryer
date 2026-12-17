import assert from "node:assert/strict";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { runInNewContext } from "node:vm";
import { transformFileAsync } from "@babel/core";
import reactCompiler from "babel-plugin-react-compiler";
import ts from "typescript";

// A cold mount used to keep returning the first snapshot in production, even
// when the store notified React. Preserve the compiler cache across renders.
test("compiled saved filters follow a load and scope changes without remounting", async () => {
  const file = new URL("./use-saved-filters.ts", import.meta.url);
  const compiled = await transformFileAsync(fileURLToPath(file), {
    babelrc: false,
    configFile: false,
    parserOpts: { plugins: ["typescript"] },
    plugins: [reactCompiler],
  });
  assert.ok(compiled?.code);
  const { outputText } = ts.transpileModule(compiled.code, {
    compilerOptions: {
      target: ts.ScriptTarget.ESNext,
      module: ts.ModuleKind.CommonJS,
    },
  });
  const cache: unknown[][] = [];
  let cursor = 0;
  const client = {
    query: () => ({
      toPromise: async () => ({ data: { mySavedFilters: [] } }),
    }),
  };
  const effects: Array<() => void> = [];
  const modules: Record<string, unknown> = {
    "react/compiler-runtime": {
      c: (size: number) =>
        (cache[cursor++] ??= Array(size).fill(
          Symbol.for("react.memo_cache_sentinel"),
        )),
    },
    react: {
      useSyncExternalStore: (_subscribe: unknown, read: () => unknown) =>
        read(),
      useEffect: (effect: () => void) => effects.push(effect),
    },
    urql: { useClient: () => client },
  };
  const hooks = {} as typeof import("./use-saved-filters.ts");
  runInNewContext(outputText, {
    exports: hooks,
    require: (id: string) => modules[id] ?? {},
  });
  function render(scope: "SERIES" | "MOVIES") {
    cursor = 0;
    return hooks.useSavedFilters(scope);
  }

  assert.equal(render("SERIES").status, "idle");
  effects[0]();
  assert.equal(render("SERIES").status, "loading");
  // Join the request started by the mount effect.
  const pending = hooks.loadSavedFilters(
    client as unknown as Parameters<typeof hooks.loadSavedFilters>[0],
  );
  await pending;
  assert.equal(render("SERIES").status, "loaded");
  hooks.setActiveSavedFilterId("SERIES", "pilot");
  assert.equal(render("SERIES").activeId, "pilot");
  assert.equal(render("MOVIES").activeId, null);
  hooks.setActiveSavedFilterId("SERIES", null);
  assert.equal(render("SERIES").activeId, null);
});
