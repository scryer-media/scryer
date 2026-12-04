import * as React from "react";
import { useClient } from "urql";

import { facetById } from "@/lib/facets/registry";
import {
  titleSettingsDefaultRootFolderQuery,
  titleSettingsLibraryQualityProfilesQuery,
  titleSettingsQualityProfilesQuery,
} from "@/lib/graphql/queries";

export type TitleSettingsQualityProfileOption = { id: string; name: string };

type QualityProfilesResult = {
  qualityProfileSettings?: {
    profiles?: Array<{ id: string; name: string }> | null;
  } | null;
};

type LibraryQualityProfilesResult = {
  libraries?: Array<{ id: string; qualityProfileId: string }> | null;
};

type DefaultRootFolderResult = {
  mediaSettings?: { libraryPath?: string | null } | null;
};

function settingsScopeForFacet(facet: string): "MOVIE" | "SERIES" | "ANIME" {
  if (facet === "MOVIE" || facet === "ANIME") {
    return facet;
  }
  return "SERIES";
}

/**
 * The choices a title's settings panel offers. The quality profiles and the
 * facet's default folder are read separately and each is best effort: someone
 * who manages titles but cannot read media settings still gets the quality
 * profile list, and only the default folder label falls back.
 */
export function useTitleSettingsOptions(
  facet: string,
  libraryId: string,
): {
  qualityProfiles: TitleSettingsQualityProfileOption[];
  defaultRootFolder: string;
  /** The profile the title uses without one of its own, when known. */
  inheritedQualityProfileId: string | null;
} {
  const client = useClient();
  const scope = settingsScopeForFacet(facet);
  const fallbackRootFolder = facetById(scope)?.defaultLibraryPath ?? "";
  const [qualityProfiles, setQualityProfiles] = React.useState<
    TitleSettingsQualityProfileOption[]
  >([]);
  const [configuredRootFolder, setConfiguredRootFolder] = React.useState<{
    scope: string;
    path: string;
  } | null>(null);

  React.useEffect(() => {
    let cancelled = false;
    void client
      .query<QualityProfilesResult>(
        titleSettingsQualityProfilesQuery,
        {},
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then(({ data, error }) => {
        if (cancelled || error) {
          return;
        }
        setQualityProfiles(
          (data?.qualityProfileSettings?.profiles ?? []).map((profile) => ({
            id: profile.id.trim(),
            name: profile.name.trim() || profile.id.trim(),
          })),
        );
      })
      .catch(() => {
        // Best effort: the rest of the title's settings stay usable.
      });
    return () => {
      cancelled = true;
    };
  }, [client]);

  // Read separately: it needs title management in the library, and a
  // refusal must not cost the profile list.
  const [libraryProfiles, setLibraryProfiles] = React.useState<{
    scope: string;
    byLibrary: Map<string, string>;
  } | null>(null);
  React.useEffect(() => {
    let cancelled = false;
    void client
      .query<LibraryQualityProfilesResult>(
        titleSettingsLibraryQualityProfilesQuery,
        { facet: scope },
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then(({ data, error }) => {
        if (cancelled || error) {
          return;
        }
        setLibraryProfiles({
          scope,
          byLibrary: new Map(
            (data?.libraries ?? []).map((library) => [
              library.id,
              library.qualityProfileId,
            ]),
          ),
        });
      })
      .catch(() => {
        // Best effort: the inherited profile is then shown unnamed.
      });
    return () => {
      cancelled = true;
    };
  }, [client, scope]);

  React.useEffect(() => {
    let cancelled = false;
    void client
      .query<DefaultRootFolderResult>(
        titleSettingsDefaultRootFolderQuery,
        { scope },
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then(({ data, error }) => {
        if (cancelled || error) {
          return;
        }
        const path = (data?.mediaSettings?.libraryPath ?? "").trim();
        if (path) {
          setConfiguredRootFolder({ scope, path });
        }
      })
      .catch(() => {
        // Best effort: the facet's built-in default folder is shown instead.
      });
    return () => {
      cancelled = true;
    };
  }, [client, scope]);

  return {
    qualityProfiles,
    inheritedQualityProfileId:
      libraryProfiles?.scope === scope
        ? (libraryProfiles.byLibrary.get(libraryId) ?? null)
        : null,
    defaultRootFolder:
      configuredRootFolder?.scope === scope
        ? configuredRootFolder.path
        : fallbackRootFolder,
  };
}
