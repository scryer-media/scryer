import type { Client } from "urql";

import { saveQualityProfileSettingsMutation } from "@/lib/graphql/mutations";
import { qualityProfilesInitQuery } from "@/lib/graphql/queries";
import type {
  FacetQualityPrefs,
  QualityTargetId,
  ViewCategoryId,
} from "@/lib/types/quality-profiles";
import {
  qualityProfileEntryToMutationInput,
  qualityProfileSettingsToEntries,
} from "@/lib/utils/quality-profiles";

function formatQualityTarget(target: QualityTargetId): string {
  switch (target) {
    case "8k":
      return "8K";
    case "4k":
      return "4K";
    case "1080p":
      return "1080P";
  }
  return target;
}

// Settings data, not display: setup writes one profile per media type,
// whichever of them are shown.
const SETUP_FACETS: { facet: ViewCategoryId; name: string }[] = [
  { facet: "MOVIE", name: "Movies" },
  { facet: "SERIES", name: "Series" },
  { facet: "ANIME", name: "Anime" },
];

/**
 * Save the quality setup chose for each media type: one profile per type,
 * built from the built-in template of that quality, and that type's scoring
 * persona. Profiles the operator made themselves are kept.
 */
export async function saveSetupQualityPrefs(
  client: Client,
  facetPrefs: Record<ViewCategoryId, FacetQualityPrefs>,
): Promise<void> {
  const { data } = await client.query(qualityProfilesInitQuery, {}).toPromise();
  const existingProfiles = qualityProfileSettingsToEntries(
    data?.qualityProfileSettings,
  );

  const wizardProfileIds = SETUP_FACETS.map((f) => `wizard-${f.facet}`);
  const builtinProfileIds = ["8k", "4k", "1080p"];
  const keptProfiles = existingProfiles.filter(
    (p) =>
      !wizardProfileIds.includes(p.id) && !builtinProfileIds.includes(p.id),
  );

  for (const { facet, name } of SETUP_FACETS) {
    const prefs = facetPrefs[facet];
    const template = existingProfiles.find((p) => p.id === prefs.quality);
    if (template) {
      keptProfiles.push({
        id: `wizard-${facet}`,
        name: `${name} (${formatQualityTarget(prefs.quality)})`,
        criteria: { ...template.criteria },
      });
    }
  }

  await client
    .mutation(saveQualityProfileSettingsMutation, {
      input: {
        profiles: keptProfiles.map(qualityProfileEntryToMutationInput),
        globalProfileId: null,
        globalScoringPersona: null,
        categorySelections: SETUP_FACETS.map(({ facet }) => ({
          scope: facet,
          profileId: `wizard-${facet}`,
          inheritGlobal: false,
        })),
        categoryPersonaSelections: SETUP_FACETS.map(({ facet }) => ({
          scope: facet,
          persona: facetPrefs[facet].persona,
          inheritGlobal: false,
        })),
        replaceExisting: true,
      },
    })
    .toPromise();
}
