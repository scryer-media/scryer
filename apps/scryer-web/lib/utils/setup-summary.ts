import { QUALITY_TIER_CHOICES } from "../constants/quality-profiles.ts";
import type { LibraryRecord } from "../types/titles.ts";
import type {
  ScoringPersonaId,
  ViewCategoryId,
} from "../types/quality-profiles.ts";
import {
  setupMediaLibraries,
  setupMediaRootsFromLibraries,
} from "./setup-media-paths.ts";

/** What the server holds of the steps a fresh setup walks through. */
export type SetupSummaryData = {
  qualityProfileSettings: {
    profiles: {
      id: string;
      name: string;
      criteria: { qualityTiers: string[] };
    }[];
    categorySelections: {
      scope: ViewCategoryId;
      effectiveProfileId: string;
      inheritsGlobal: boolean;
    }[];
    categoryPersonaSelections: {
      scope: ViewCategoryId;
      effectivePersona: ScoringPersonaId;
      inheritsGlobal: boolean;
    }[];
  };
  libraries: Pick<LibraryRecord, "id" | "facet" | "isDefault" | "roots">[];
  downloadClientConfigs: { name: string }[];
  indexers: { name: string }[];
};

export type SetupSummary = {
  /** One entry per media type that has a choice of its own; none if skipped. */
  quality: {
    facet: ViewCategoryId;
    quality: string;
    persona: ScoringPersonaId;
  }[];
  mediaPaths: string[];
  downloadClients: string[];
  indexers: string[];
};

/**
 * The summary of a fresh setup, read from what is saved rather than from what
 * the wizard's forms hold, so a skipped step never shows an unsaved choice and
 * a reload changes nothing. Media types that are not shown are left out.
 */
export function setupSummary(
  data: SetupSummaryData,
  isVisible: (facet: string) => boolean,
): SetupSummary {
  const { profiles, categorySelections, categoryPersonaSelections } =
    data.qualityProfileSettings;
  const roots = setupMediaRootsFromLibraries(
    setupMediaLibraries(data.libraries.filter(({ facet }) => isVisible(facet))),
  );
  return {
    quality: categorySelections.flatMap((selection) => {
      const persona = categoryPersonaSelections.find(
        ({ scope }) => scope === selection.scope,
      );
      if (
        !persona ||
        !isVisible(selection.scope) ||
        (selection.inheritsGlobal && persona.inheritsGlobal)
      ) {
        return [];
      }
      const profile = profiles.find(
        ({ id }) => id === selection.effectiveProfileId,
      );
      const tier = profile?.criteria.qualityTiers[0];
      return [
        {
          facet: selection.scope,
          quality:
            QUALITY_TIER_CHOICES.find(({ value }) => value === tier)?.label ??
            tier ??
            profile?.name ??
            selection.effectiveProfileId,
          persona: persona.effectivePersona,
        },
      ];
    }),
    mediaPaths: [...roots.movies, ...roots.series, ...roots.anime].map(
      ({ path }) => path,
    ),
    downloadClients: data.downloadClientConfigs.map(({ name }) => name),
    indexers: data.indexers.map(({ name }) => name),
  };
}
