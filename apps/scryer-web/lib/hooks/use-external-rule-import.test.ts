import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import path from "node:path";
import test from "node:test";
import ts from "typescript";

const require = createRequire(import.meta.url);

type StartInput = {
  source: "SONARR" | "RADARR" | "MAINTAINERR";
  baseUrl: string;
  apiKey: string | null;
};
type StartVariables = { requestKey: string; input: StartInput };

// Run the real hook with React's hooks replaced and every import stubbed, so
// `start` runs as a plain function against a recording client.
function loadRuleImport() {
  const starts: StartVariables[] = [];
  const stateWrites: unknown[] = [];
  const client = {
    mutation: (_mutation: unknown, variables: StartVariables) => {
      starts.push(variables);
      return {
        toPromise: async () => ({
          data: {
            startExternalRuleImport: {
              id: "import-1",
              jobKey: "EXTERNAL_RULE_IMPORT",
              status: "RUNNING",
            },
          },
        }),
      };
    },
    query: () => ({ toPromise: async () => ({ data: {} }) }),
  };
  const stubs: Record<string, unknown> = {
    react: {
      ...require("react"),
      useCallback: (callback: unknown) => callback,
      useEffect: () => {},
      useRef: <T>(value: T) => ({ current: value }),
      useState: <T>(initial: T | (() => T)) => [
        typeof initial === "function" ? (initial as () => T)() : initial,
        (value: unknown) => {
          stateWrites.push(value);
        },
      ],
    },
    urql: { useClient: () => client },
    "@/lib/context/translate-context": {
      useTranslate: () => (key: string) => key,
    },
    "@/lib/graphql/error-message": {
      userFacingGraphQlErrorMessage: (error: unknown) =>
        `error:${error instanceof Error ? error.name : String(error)}`,
    },
    "@/lib/graphql/mutations": {
      startExternalRuleImportMutation: "mutation StartExternalRuleImport",
    },
    "@/lib/graphql/queries": {
      externalRuleImportStatusQuery: "query ExternalRuleImportStatus",
    },
    "@/lib/hooks/use-tracked-job-runs": {
      useTrackedJobRuns: () => () => {},
    },
    "@/lib/utils/external-rule-import": {
      normalizeExternalRuleImportStatus: (value: unknown) => value ?? null,
    },
    "@/lib/utils/job-runs": {
      normalizeJobRun: (value: unknown) => value ?? null,
      isTerminalJobRunStatus: (status: string) => status !== "RUNNING",
    },
  };
  const file = path.resolve(import.meta.dirname, "use-external-rule-import.ts");
  const code = ts.transpileModule(readFileSync(file, "utf8"), {
    compilerOptions: {
      module: ts.ModuleKind.CommonJS,
      target: ts.ScriptTarget.ES2022,
    },
    fileName: file,
  }).outputText;
  const module = { exports: {} as Record<string, unknown> };
  new Function("require", "module", "exports", code)(
    (id: string) => {
      if (!(id in stubs)) throw new Error(`unexpected import ${id}`);
      return stubs[id];
    },
    module,
    module.exports,
  );
  const hook = module.exports.useExternalRuleImport as () => {
    start: (input: StartInput) => Promise<{ id: string } | null>;
  };
  return { controller: hook(), starts, stateWrites };
}

// A browser with no Web Crypto at all cannot mint a request key.
async function withoutCrypto<T>(body: () => Promise<T>): Promise<T> {
  const original = Object.getOwnPropertyDescriptor(globalThis, "crypto");
  assert.ok(original, "node defines globalThis.crypto");
  Object.defineProperty(globalThis, "crypto", {
    configurable: true,
    value: undefined,
  });
  try {
    return await body();
  } finally {
    Object.defineProperty(globalThis, "crypto", original);
  }
}

// Browsers expose `crypto.randomUUID` only on secure origins; an instance
// opened over plain HTTP on a LAN has `crypto` without it.
async function withoutRandomUuid<T>(body: () => Promise<T>): Promise<T> {
  const original = Object.getOwnPropertyDescriptor(globalThis, "crypto");
  assert.ok(original, "node defines globalThis.crypto");
  Object.defineProperty(globalThis, "crypto", {
    configurable: true,
    value: {
      getRandomValues: globalThis.crypto.getRandomValues.bind(
        globalThis.crypto,
      ),
    },
  });
  try {
    return await body();
  } finally {
    Object.defineProperty(globalThis, "crypto", original);
  }
}

const input: StartInput = {
  source: "MAINTAINERR",
  baseUrl: "http://maintainerr.test:6246",
  apiKey: null,
};

test("an import starts where the browser offers no crypto.randomUUID", async () => {
  await withoutRandomUuid(async () => {
    const { controller, starts } = loadRuleImport();

    const accepted = await controller.start(input);

    assert.equal(accepted?.id, "import-1");
    assert.equal(starts.length, 1);
    const key = starts[0].requestKey;
    assert.equal(typeof key, "string");
    assert.ok(key.trim().length > 0 && key.length <= 128, key);
  });
});

test("each import gets its own request key", async () => {
  await withoutRandomUuid(async () => {
    const { controller, starts } = loadRuleImport();

    await controller.start(input);
    await controller.start(input);

    assert.equal(starts.length, 2);
    assert.notEqual(starts[0].requestKey, starts[1].requestKey);
  });
});

test("an import keeps using the browser's own UUIDs where it has them", async () => {
  const { controller, starts } = loadRuleImport();

  await controller.start(input);

  assert.match(
    starts[0].requestKey,
    /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/,
  );
});

test("a browser without any crypto gets an error instead of a rejected start", async () => {
  await withoutCrypto(async () => {
    const { controller, starts, stateWrites } = loadRuleImport();

    const accepted = await controller.start(input);

    assert.equal(accepted, null);
    assert.equal(starts.length, 0);
    assert.ok(
      stateWrites.includes("error:TypeError"),
      `no error reported: ${JSON.stringify(stateWrites)}`,
    );
  });
});
