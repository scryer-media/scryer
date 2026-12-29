import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { createRequire } from "node:module";
import path from "node:path";
import test from "node:test";
import ts from "typescript";
import type { fetchTitleSidePanelOverviewSnapshot as FetchOverview } from "./title-overview-loader.ts";

const require = createRequire(import.meta.url);
const webRoot = path.resolve(import.meta.dirname, "..");
const cache = new Map<string, Record<string, unknown>>();

// The loader imports through the "@/" alias, which node does not resolve.
function load(file: string): Record<string, unknown> {
  const cached = cache.get(file);
  if (cached) return cached;
  const module = { exports: {} as Record<string, unknown> };
  cache.set(file, module.exports);
  const code = ts.transpileModule(readFileSync(file, "utf8"), {
    compilerOptions: {
      module: ts.ModuleKind.CommonJS,
      target: ts.ScriptTarget.ES2022,
    },
  }).outputText;
  const localRequire = (id: string): unknown => {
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
}

const fetchOverview = load(path.join(webRoot, "lib/title-overview-loader.ts"))
  .fetchTitleSidePanelOverviewSnapshot as typeof FetchOverview;

type Reply = { data?: unknown; error?: unknown };
type Sent = { includePrivileged: boolean };

function fakeClient(answer: (variables: Sent) => Reply) {
  const sent: Sent[] = [];
  const client = {
    query: (_document: string, variables: Sent) => {
      sent.push(variables);
      return { toPromise: async () => answer(variables) };
    },
  } as unknown as Parameters<typeof FetchOverview>[0];
  return { client, sent };
}

const viewerReply: Reply = {
  data: { title: { id: "title-1" }, externalSubtitles: [] },
};

function refusal(alias: string, reason: string): Reply {
  return {
    data: null,
    error: { graphQLErrors: [{ path: [alias], extensions: { reason } }] },
  };
}

test("a viewer's overview asks once, without the privileged fields", async () => {
  const { client, sent } = fakeClient(() => viewerReply);

  const snapshot = await fetchOverview(client, "title-1", 300, "query", false);

  assert.deepEqual(
    sent.map((variables) => variables.includePrivileged),
    [false],
  );
  assert.deepEqual(snapshot.title, { id: "title-1" });
  assert.deepEqual(snapshot.titleReleaseBlocklist, []);
});

test("a caller privileged only in another library is asked again as a viewer", async () => {
  const { client, sent } = fakeClient(({ includePrivileged }) =>
    includePrivileged
      ? refusal("titleReleaseBlocklist", "AUTHORIZATION_LIBRARY_ACCESS_DENIED")
      : viewerReply,
  );

  const snapshot = await fetchOverview(client, "title-1", 300, "query", true);

  assert.deepEqual(
    sent.map((variables) => variables.includePrivileged),
    [true, false],
  );
  assert.deepEqual(snapshot.title, { id: "title-1" });
});

test("a refusal of the title itself is reported, not retried", async () => {
  const reply = refusal("title", "AUTHORIZATION_LIBRARY_ACCESS_DENIED");
  const { client, sent } = fakeClient(() => reply);

  await assert.rejects(
    fetchOverview(client, "title-1", 300, "query", true),
    (error) => error === reply.error,
  );
  assert.equal(sent.length, 1);
});
