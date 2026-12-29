import assert from "node:assert/strict";
import test from "node:test";

import { setupSummary, type SetupSummaryData } from "./setup-summary.ts";

const showAll = () => true;

/** What a new instance holds when every step was skipped. */
const nothingSaved: SetupSummaryData = {
  qualityProfileSettings: {
    profiles: [
      { id: "1080p", name: "1080P", criteria: { qualityTiers: ["1080P"] } },
    ],
    categorySelections: [
      { scope: "MOVIE", effectiveProfileId: "1080p", inheritsGlobal: true },
      { scope: "ANIME", effectiveProfileId: "1080p", inheritsGlobal: true },
    ],
    categoryPersonaSelections: [
      { scope: "MOVIE", effectivePersona: "BALANCED", inheritsGlobal: true },
      { scope: "ANIME", effectivePersona: "BALANCED", inheritsGlobal: true },
    ],
  },
  libraries: [{ id: "lib-movie", facet: "MOVIE", isDefault: true, roots: [] }],
  downloadClientConfigs: [],
  indexers: [],
};

const saved: SetupSummaryData = {
  qualityProfileSettings: {
    profiles: [
      {
        id: "wizard-MOVIE",
        name: "Movies (4K)",
        criteria: { qualityTiers: ["2160P", "1080P"] },
      },
      {
        id: "wizard-ANIME",
        name: "Anime (1080P)",
        criteria: { qualityTiers: ["1080P", "720P"] },
      },
    ],
    categorySelections: [
      {
        scope: "MOVIE",
        effectiveProfileId: "wizard-MOVIE",
        inheritsGlobal: false,
      },
      {
        scope: "ANIME",
        effectiveProfileId: "wizard-ANIME",
        inheritsGlobal: false,
      },
    ],
    categoryPersonaSelections: [
      { scope: "MOVIE", effectivePersona: "AUDIOPHILE", inheritsGlobal: false },
      { scope: "ANIME", effectivePersona: "BALANCED", inheritsGlobal: false },
    ],
  },
  libraries: [
    {
      id: "lib-movie",
      facet: "MOVIE",
      isDefault: true,
      roots: [{ id: "root-1", path: "/media/films", isDefault: true }],
    },
    {
      id: "lib-anime",
      facet: "ANIME",
      isDefault: true,
      roots: [{ id: "root-2", path: "/media/anime", isDefault: true }],
    },
  ],
  downloadClientConfigs: [{ name: "Client A" }, { name: "Client B" }],
  indexers: [{ name: "Indexer A" }],
};

test("steps that saved nothing are empty, with no form default in their place", () => {
  assert.deepEqual(setupSummary(nothingSaved, showAll), {
    quality: [],
    mediaPaths: [],
    downloadClients: [],
    indexers: [],
  });
});

test("saved steps show what was saved", () => {
  assert.deepEqual(setupSummary(saved, showAll), {
    quality: [
      { facet: "MOVIE", quality: "4K (2160P)", persona: "AUDIOPHILE" },
      { facet: "ANIME", quality: "1080P", persona: "BALANCED" },
    ],
    mediaPaths: ["/media/films", "/media/anime"],
    downloadClients: ["Client A", "Client B"],
    indexers: ["Indexer A"],
  });
});

test("a hidden media type is left out", () => {
  const summary = setupSummary(saved, (facet) => facet !== "ANIME");
  assert.deepEqual(
    summary.quality.map(({ facet }) => facet),
    ["MOVIE"],
  );
  assert.deepEqual(summary.mediaPaths, ["/media/films"]);
});

test("a choice whose profile is gone is left out rather than shown by its id", () => {
  const summary = setupSummary(
    {
      ...saved,
      qualityProfileSettings: { ...saved.qualityProfileSettings, profiles: [] },
    },
    showAll,
  );
  assert.deepEqual(summary.quality, []);
});
