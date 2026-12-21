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

const SESSION_EVENT = "test-auth-session-changed";

type Deferred<T> = { promise: Promise<T>; resolve: (value: T) => void };

function deferred<T>(): Deferred<T> {
  let resolve!: (value: T) => void;
  const promise = new Promise<T>((done) => {
    resolve = done;
  });
  return { promise, resolve };
}

/** Ids of `items`, as an array of this realm. */
function ids(items: ReadonlyArray<{ id: string }>): string[] {
  return Array.from(items, (item) => item.id);
}

function record(id: string, defaultFor: string[] = []) {
  return {
    id,
    scope: "SERIES",
    name: `Filter ${id}`,
    conditions: {},
    view: null,
    defaultFor,
  };
}

/** The hook module with a window that can announce a session change. */
async function loadHooks() {
  const file = new URL("./use-saved-filters.ts", import.meta.url);
  const { outputText } = ts.transpileModule(
    await import("node:fs/promises").then((fs) =>
      fs.readFile(fileURLToPath(file), "utf8"),
    ),
    {
      compilerOptions: {
        target: ts.ScriptTarget.ESNext,
        module: ts.ModuleKind.CommonJS,
      },
    },
  );
  const window = Object.assign(new EventTarget(), {
    localStorage: new Map<string, string>() as unknown as Storage,
  });
  const storage = new Map<string, string>();
  window.localStorage = {
    getItem: (key: string) => storage.get(key) ?? null,
    setItem: (key: string, value: string) => void storage.set(key, value),
    removeItem: (key: string) => void storage.delete(key),
  } as unknown as Storage;
  const modules: Record<string, unknown> = {
    react: {
      useSyncExternalStore: (
        subscribe: (listener: () => void) => void,
        read: () => unknown,
      ) => {
        subscribe(() => {});
        return read();
      },
      useEffect: () => {},
    },
    urql: { useClient: () => null },
    "@/lib/hooks/use-auth": { AUTH_SESSION_CHANGED_EVENT: SESSION_EVENT },
  };
  const hooks = {} as typeof import("./use-saved-filters.ts");
  runInNewContext(outputText, {
    exports: hooks,
    window,
    require: (id: string) => modules[id] ?? {},
  });
  // Rendering subscribes, which installs the session listener.
  hooks.useSavedFilters("SERIES");
  return {
    hooks,
    changeSession: () => window.dispatchEvent(new Event(SESSION_EVENT)),
  };
}

/** A client whose queries answer `lists` in turn and whose mutations wait. */
function scriptedClient(lists: Array<Deferred<unknown> | unknown>) {
  const mutations: Array<Deferred<unknown>> = [];
  let queries = 0;
  const client = {
    query: () => {
      const answer = lists[queries++];
      return {
        toPromise: () =>
          answer && typeof answer === "object" && "promise" in answer
            ? (answer as Deferred<unknown>).promise
            : Promise.resolve(answer),
      };
    },
    mutation: () => {
      const pending = deferred<unknown>();
      mutations.push(pending);
      return { toPromise: () => pending.promise };
    },
  };
  return {
    client: client as unknown as Parameters<
      typeof import("./use-saved-filters.ts").loadSavedFilters
    >[0],
    mutations,
    queries: () => queries,
  };
}

test("a mutation that finishes after the session changed leaves the new session's filters alone", async () => {
  const { hooks, changeSession } = await loadHooks();
  const { client, mutations } = scriptedClient([
    { data: { mySavedFilters: [record("first-user-filter")] } },
    { data: { mySavedFilters: [record("second-user-filter")] } },
  ]);
  await hooks.loadSavedFilters(client);

  const created = hooks.createSavedFilter(client, {
    scope: "SERIES",
    name: "Late",
    conditions: {},
    view: null,
    isDefault: false,
  });
  const defaulted = hooks.setDefaultSavedFilter(
    client,
    "SERIES",
    "first-user-filter",
  );
  const deleted = hooks.deleteSavedFilter(
    client,
    record("second-user-filter") as never,
  );

  changeSession();
  await hooks.loadSavedFilters(client);
  hooks.setActiveSavedFilterId("SERIES", "second-user-filter");

  mutations[0].resolve({
    data: { createMySavedFilter: record("first-user-late") },
  });
  mutations[1].resolve({
    data: {
      setMyDefaultSavedFilter: [record("first-user-filter", ["SERIES"])],
    },
  });
  mutations[2].resolve({ data: { deleteMySavedFilter: true } });

  for (const result of await Promise.all([created, defaulted, deleted])) {
    assert.deepEqual({ ...result }, { ok: false, superseded: true });
  }
  const snapshot = hooks.useSavedFilters("SERIES");
  assert.equal(snapshot.status, "loaded");
  assert.deepEqual(ids(snapshot.items), ["second-user-filter"]);
  assert.equal(snapshot.activeId, "second-user-filter");
});

test("a mutation in the same session is applied", async () => {
  const { hooks } = await loadHooks();
  const { client, mutations } = scriptedClient([
    { data: { mySavedFilters: [] } },
  ]);
  await hooks.loadSavedFilters(client);
  const created = hooks.createSavedFilter(client, {
    scope: "SERIES",
    name: "Kept",
    conditions: {},
    view: null,
    isDefault: false,
  });
  mutations[0].resolve({ data: { createMySavedFilter: record("kept") } });
  const result = await created;
  assert.equal(result.ok, true);
  assert.deepEqual(ids(hooks.useSavedFilters("SERIES").items), ["kept"]);
});

test("a load in flight when the session changes does not hold up the new session's load", async () => {
  const { hooks, changeSession } = await loadHooks();
  const firstLoad = deferred<unknown>();
  const { client, queries } = scriptedClient([
    firstLoad,
    { data: { mySavedFilters: [record("second-user-filter")] } },
  ]);
  const stale = hooks.loadSavedFilters(client);
  changeSession();
  await hooks.loadSavedFilters(client);
  assert.equal(queries(), 2);
  firstLoad.resolve({
    data: { mySavedFilters: [record("first-user-filter")] },
  });
  await stale;
  assert.deepEqual(ids(hooks.useSavedFilters("SERIES").items), [
    "second-user-filter",
  ]);
});
