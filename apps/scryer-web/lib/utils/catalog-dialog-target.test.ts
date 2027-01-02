import assert from "node:assert/strict";
import test from "node:test";

import type { MetadataTvdbSearchItem } from "@/lib/graphql/smg-queries";
import type { Facet, LibraryRecord } from "@/lib/types";
import {
  addDialogLookups,
  dialogTargetToRender,
  requestDialogLookups,
  type CatalogDialogTarget,
} from "./catalog-dialog-target.ts";

const library = (id: string) => ({ id }) as LibraryRecord;
const target = (facet: Facet): CatalogDialogTarget => ({
  result: { name: "Quiet Meridian" } as MetadataTvdbSearchItem,
  facet,
});

function catalog() {
  const looked: string[] = [];
  return {
    looked,
    librariesByFacet: {
      MOVIE: [library("movies")],
      SERIES: [library("series")],
      ANIME: [library("anime")],
    },
    requestableLibrariesByFacet: {
      MOVIE: [],
      SERIES: [library("series-requests")],
      ANIME: [],
    },
    rootFoldersByFacet: { MOVIE: [], SERIES: [], ANIME: [] },
    resolveDefaultQualityProfileIdForFacet: (facet: Facet) => {
      looked.push(facet);
      return `${facet}-profile`;
    },
  };
}

test("dialog lookups read the target's own facet and no other", () => {
  const source = catalog();
  const lookups = addDialogLookups(target("ANIME"), source);
  assert.deepEqual(source.looked, ["ANIME"]);
  assert.equal(lookups.defaultQualityProfileId, "ANIME-profile");
  assert.deepEqual(
    lookups.manageableLibraries.map((entry) => entry.id),
    ["anime"],
  );
  assert.deepEqual(
    requestDialogLookups(target("SERIES"), source).requestableLibraries.map(
      (entry) => entry.id,
    ),
    ["series-requests"],
  );
});

test("libraries carried by the target replace the facet's own", () => {
  const narrowed = { ...target("MOVIE"), libraries: [library("narrowed")] };
  assert.deepEqual(
    addDialogLookups(narrowed, catalog()).manageableLibraries,
    narrowed.libraries,
  );
  assert.deepEqual(
    requestDialogLookups(narrowed, catalog()).requestableLibraries,
    narrowed.libraries,
  );
});

test("a dialog has nothing to render until it has had a target", () => {
  const open = target("SERIES");
  assert.equal(dialogTargetToRender(null, null), null);
  assert.equal(dialogTargetToRender(open, null), open);
  // Closing keeps the last target so its content stays while it animates out.
  assert.equal(dialogTargetToRender(null, open), open);
});
