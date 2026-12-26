import assert from "node:assert/strict";
import { readFileSync, existsSync, statSync } from "node:fs";
import { createRequire } from "node:module";
import path from "node:path";
import test from "node:test";
import ts from "typescript";
import type { MetadataTvdbSearchItem } from "@/lib/graphql/smg-queries";
import type * as GlobalSearch from "./use-global-search.ts";

const require = createRequire(import.meta.url);
const webRoot = path.resolve(import.meta.dirname, "../..");

// Load the real module without a browser: transpile each local file on demand
// and stub the React-context and UI modules the pure input builder never uses.
function loadGlobalSearch(
  extraOverrides: Record<string, unknown> = {},
): typeof GlobalSearch {
  const overrides: Record<string, unknown> = {
    "@/lib/context/translate-context": {
      useTranslate: () => (key: string) => key,
    },
    "@/lib/context/global-status-context": { useGlobalStatus: () => () => {} },
    "@/lib/hooks/use-settings-subscription": {
      useSettingsSubscription: () => {},
    },
    "@/components/root/catalog-add-toast": { showCatalogAddToast: () => {} },
    "@/lib/graphql/urql-client": {
      isAbortError: () => false,
      makeAbortableFetch: () => fetch,
    },
    ...extraOverrides,
  };
  const cache = new Map<string, { exports: Record<string, unknown> }>();
  function load(file: string): Record<string, unknown> {
    const cached = cache.get(file);
    if (cached) return cached.exports;
    const module = { exports: {} };
    cache.set(file, module);
    const code = ts.transpileModule(readFileSync(file, "utf8"), {
      compilerOptions: {
        module: ts.ModuleKind.CommonJS,
        target: ts.ScriptTarget.ES2022,
        jsx: ts.JsxEmit.ReactJSX,
      },
      fileName: file,
    }).outputText;
    const localRequire = (id: string): unknown => {
      if (id in overrides) return overrides[id];
      if (!id.startsWith("@/") && !id.startsWith(".")) return require(id);
      const base = id.startsWith("@/")
        ? path.join(webRoot, id.slice(2))
        : path.resolve(path.dirname(file), id);
      const resolved = [
        base,
        base + ".ts",
        base + ".tsx",
        path.join(base, "index.ts"),
      ].find(
        (candidate) => existsSync(candidate) && statSync(candidate).isFile(),
      );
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
  return load(
    path.join(webRoot, "lib/hooks/use-global-search.ts"),
  ) as unknown as typeof GlobalSearch;
}

test("search hook only requests media settings for catalog-settings administrators", async () => {
  for (const canManageSettings of [false, true]) {
    const calls: Array<{ query: string; variables: Record<string, unknown> }> =
      [];
    const { useGlobalSearch: renderSearch } = loadGlobalSearch({
      react: {
        useState: (initial: unknown) => [
          typeof initial === "function" ? initial() : initial,
          () => {},
        ],
        useRef: (current: unknown) => ({ current }),
        useEffect: () => {},
        useMemo: (compute: () => unknown) => compute(),
        useCallback: (callback: unknown) => callback,
      },
      urql: {
        useClient: () => ({
          query: (query: string, variables: Record<string, unknown>) => {
            calls.push({ query, variables });
            return { toPromise: async () => ({ data: {} }) };
          },
        }),
      },
    });
    const search = renderSearch({
      authenticatedUser: {
        id: "manager",
        username: "manager",
        appPermissions: canManageSettings ? ["MANAGE_CATALOG_SETTINGS"] : [],
        libraryPermissions: [
          { libraryId: "library-a", permissions: ["VIEW", "MANAGE_TITLES"] },
        ],
      },
      queueFacet: "SERIES",
      uiLanguage: "eng",
    });
    await search.ensureCatalogConfigReady("SERIES");
    assert.equal(calls.length, 1);
    assert.ok(calls[0].query.includes("manageableLibraries:"));
    assert.equal(calls[0].variables.includeMediaSettings, canManageSettings);
  }
});

test("a viewer who may not read quality profiles is not refused them", async () => {
  for (const [permissions, expected] of [
    [["VIEW"], 0],
    [["VIEW", "REQUEST"], 1],
  ] as const) {
    let queries = 0;
    const { useGlobalSearch: renderSearch } = loadGlobalSearch({
      react: {
        useState: (initial: unknown) => [
          typeof initial === "function" ? initial() : initial,
          () => {},
        ],
        useRef: (current: unknown) => ({ current }),
        useEffect: () => {},
        useMemo: (compute: () => unknown) => compute(),
        useCallback: (callback: unknown) => callback,
      },
      urql: {
        useClient: () => ({
          query: () => {
            queries += 1;
            return { toPromise: async () => ({ data: {} }) };
          },
        }),
      },
    });
    const search = renderSearch({
      authenticatedUser: {
        id: "viewer",
        username: "viewer",
        appPermissions: [],
        libraryPermissions: [
          { libraryId: "library-a", permissions: [...permissions] },
        ],
      },
      queueFacet: "SERIES",
      uiLanguage: "eng",
    });
    await search.ensureCatalogConfigReady("SERIES");
    assert.equal(queries, expected, permissions.join());
  }
});

const RATING_KEYS = ["normalized", "score", "source", "url", "value", "votes"];

test("interactive search preserves gateway relevance over popularity in every facet", async () => {
  const results = [
    searchItem({
      tvdbId: "1",
      name: "Lantern? Harbor? No, I'm a Quiet Clerk!",
      popularity: 1,
    }),
    searchItem({ tvdbId: "2", name: "TO BE LANTERN", popularity: 100 }),
    searchItem({ tvdbId: "3", name: "Lanterns Cross the Bay", popularity: 90 }),
  ];
  for (const facet of ["MOVIE", "SERIES", "ANIME"] as const) {
    const { useGlobalSearch: renderSearch } = loadGlobalSearch({
      react: {
        useState: (initial: unknown) => [
          typeof initial === "function" ? initial() : initial,
          () => {},
        ],
        useRef: (current: unknown) => ({ current }),
        useEffect: () => {},
        useMemo: (compute: () => unknown) => compute(),
        useCallback: (callback: unknown) => callback,
      },
      urql: {
        useClient: () => ({
          query: () => ({
            toPromise: async () => ({ data: { searchMetadata: results } }),
          }),
        }),
      },
    });
    const search = renderSearch({
      authenticatedUser: {
        id: "requester",
        username: "requester",
        appPermissions: [],
        libraryPermissions: [],
      },
      queueFacet: facet,
      uiLanguage: "eng",
    });
    const actual = await search.runTvdbSearch("lantern? harbor?");
    assert.deepEqual(
      actual.map((item) => item.tvdbId),
      ["1", "2", "3"],
      facet,
    );
  }
});

test("a title search with no known facet asks for nothing", async () => {
  let queries = 0;
  const statuses: string[] = [];
  const { useGlobalSearch: renderSearch } = loadGlobalSearch({
    "@/lib/context/global-status-context": {
      useGlobalStatus: () => (status: string) => statuses.push(status),
    },
    react: {
      useState: (initial: unknown) => [
        typeof initial === "function" ? initial() : initial,
        () => {},
      ],
      useRef: (current: unknown) => ({ current }),
      useEffect: () => {},
      useMemo: (compute: () => unknown) => compute(),
      useCallback: (callback: unknown) => callback,
    },
    urql: {
      useClient: () => ({
        query: () => {
          queries += 1;
          return { toPromise: async () => ({ data: {} }) };
        },
      }),
    },
  });
  const search = renderSearch({
    authenticatedUser: {
      id: "requester",
      username: "requester",
      appPermissions: [],
      libraryPermissions: [],
    },
    queueFacet: null,
    uiLanguage: "eng",
  });
  assert.deepEqual(await search.runTvdbSearch("Quiet Meridian"), []);
  assert.equal(queries, 0);
  assert.deepEqual(statuses, ["status.facetRequired"]);
});

function searchItem(
  overrides: Partial<MetadataTvdbSearchItem>,
): MetadataTvdbSearchItem {
  return {
    tvdbId: "1001",
    name: "Synthetic Title",
    imdbId: null,
    slug: null,
    type: "series",
    year: 2020,
    status: null,
    overview: null,
    popularity: null,
    posterUrl: null,
    language: null,
    runtimeMinutes: null,
    sortTitle: null,
    ...overrides,
  };
}

test("media request input drops urql __typename from external ratings", () => {
  const { submitMediaRequestInput } = loadGlobalSearch();
  const externalRatings = [
    {
      __typename: "TitleExternalRating",
      source: "imdb",
      value: 7.5,
      score: null,
      normalized: 75,
      votes: 1200,
      url: "https://ratings.example/a",
    },
    {
      __typename: "TitleExternalRating",
      source: "tmdb",
      value: null,
      score: 81,
      normalized: 81,
      votes: null,
      url: "https://ratings.example/b",
    },
  ] as unknown as MetadataTvdbSearchItem["externalRatings"];
  const input = submitMediaRequestInput(
    searchItem({
      externalRatings,
      ratingSources: ["imdb", "tmdb"],
      externalIds: [
        { __typename: "ExternalId", source: "anidb", value: "42" },
      ] as unknown as MetadataTvdbSearchItem["externalIds"],
    }),
    "ANIME",
    {
      libraryId: "library-1",
      requestedMonitorType: "ADVANCED",
      requestedMonitorSelection: {
        seasonNumbers: [1],
        seriesMovies: [
          {
            name: "Synthetic Movie",
            externalIds: [
              { __typename: "ExternalId", source: "tmdb", value: "7" },
            ],
          },
        ],
      } as unknown as GlobalSearch.MetadataCatalogRequestOptions["requestedMonitorSelection"],
    },
  );

  assert.ok(
    !JSON.stringify(input).includes("__typename"),
    JSON.stringify(input),
  );
  assert.equal(input.externalRatings?.length, 2);
  for (const rating of input.externalRatings ?? []) {
    assert.deepEqual(Object.keys(rating).sort(), RATING_KEYS);
  }
  assert.deepEqual(input.externalRatings?.[1], {
    source: "tmdb",
    value: null,
    score: 81,
    normalized: 81,
    votes: null,
    url: "https://ratings.example/b",
  });
  assert.deepEqual(input.ratingSources, ["imdb", "tmdb"]);
});

test("media request input leaves external ratings undefined when the result has none", () => {
  const { submitMediaRequestInput } = loadGlobalSearch();
  const input = submitMediaRequestInput(searchItem({}), "SERIES", {
    libraryId: "library-1",
  });
  assert.equal(input.externalRatings, undefined);
  assert.ok(!("externalRatings" in JSON.parse(JSON.stringify(input))));
});

test("a monitoring-only settings event refreshes catalog defaults without unrelated refetches", () => {
  let onSettingsChanged: ((keys: string[]) => void) | undefined;
  let configQueries = 0;
  const { useGlobalSearch } = loadGlobalSearch({
    react: {
      useCallback: (callback: unknown) => callback,
      useEffect: () => {},
      useMemo: (factory: () => unknown) => factory(),
      useRef: (value: unknown) => ({ current: value }),
      useState: (initial: unknown) => [
        typeof initial === "function" ? initial() : initial,
        () => {},
      ],
    },
    urql: {
      useClient: () => ({
        query: () => {
          configQueries += 1;
          // Keep the request pending: this test observes whether the real
          // subscription dispatches a refresh, not how its results render.
          return { toPromise: () => new Promise(() => {}) };
        },
      }),
    },
    "@/lib/hooks/use-settings-subscription": {
      useSettingsSubscription: (callback: (keys: string[]) => void) => {
        onSettingsChanged = callback;
      },
    },
  });

  useGlobalSearch({
    authenticatedUser: {
      id: "review-user",
      username: "review-user",
      appPermissions: [],
      libraryPermissions: [
        {
          libraryId: "library-1",
          permissions: ["VIEW", "MANAGE_TITLES", "REQUEST"],
        },
      ],
    },
    queueFacet: "SERIES",
    uiLanguage: "eng",
  });

  assert.ok(onSettingsChanged, "the hook must subscribe to settings changes");
  onSettingsChanged(["appearance.theme"]);
  assert.equal(
    configQueries,
    0,
    "unrelated settings must not refetch search configuration",
  );

  onSettingsChanged(["catalog.default_monitor_type"]);
  assert.equal(
    configQueries,
    1,
    "a monitoring-only change must reload the selected library defaults",
  );
});

test("an audio-language settings event refreshes catalog defaults", () => {
  for (const key of ["audio.required_languages", "audio.preferred_languages"]) {
    let onSettingsChanged: ((keys: string[]) => void) | undefined;
    let configQueries = 0;
    const { useGlobalSearch: renderSearch } = loadGlobalSearch({
      react: {
        useState: (initial: unknown) => [
          typeof initial === "function" ? initial() : initial,
          () => {},
        ],
        useRef: (current: unknown) => ({ current }),
        useEffect: () => {},
        useMemo: (compute: () => unknown) => compute(),
        useCallback: (callback: unknown) => callback,
      },
      urql: {
        useClient: () => ({
          query: () => {
            configQueries += 1;
            return { toPromise: () => new Promise(() => {}) };
          },
        }),
      },
      "@/lib/hooks/use-settings-subscription": {
        useSettingsSubscription: (callback: (keys: string[]) => void) => {
          onSettingsChanged = callback;
        },
      },
    });
    renderSearch({
      authenticatedUser: {
        id: "audio-user",
        username: "audio-user",
        appPermissions: [],
        libraryPermissions: [
          { libraryId: "library-1", permissions: ["VIEW", "MANAGE_TITLES"] },
        ],
      },
      queueFacet: "SERIES",
      uiLanguage: "eng",
    });
    assert.ok(onSettingsChanged);
    onSettingsChanged([key]);
    assert.equal(configQueries, 1, `${key} must reload library defaults`);
  }
});

test("a library whose inherited audio languages changed is not treated as unchanged", () => {
  const { sameLibrariesByFacet } = loadGlobalSearch();
  const library = {
    id: "library-1",
    facet: "SERIES",
    name: "Series",
    slug: "series",
    isDefault: true,
    defaultMonitorType: "FUTURE_EPISODES",
    roots: [],
    inheritedRequiredAudioLanguages: [] as string[],
    inheritedPreferredAudioLanguages: [] as string[],
  };
  const byFacet = (entry: typeof library) =>
    ({ MOVIE: [], SERIES: [entry], ANIME: [] }) as unknown as Parameters<
      typeof sameLibrariesByFacet
    >[0];

  assert.equal(
    sameLibrariesByFacet(byFacet(library), byFacet({ ...library })),
    true,
  );
  assert.equal(
    sameLibrariesByFacet(
      byFacet(library),
      byFacet({ ...library, inheritedPreferredAudioLanguages: ["eng"] }),
    ),
    false,
  );
  assert.equal(
    sameLibrariesByFacet(
      byFacet(library),
      byFacet({ ...library, inheritedRequiredAudioLanguages: ["jpn"] }),
    ),
    false,
  );
});
