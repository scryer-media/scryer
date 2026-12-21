/**
 * A title can keep files under more than one quality profile: its main one,
 * and each one its library adds. The server names every one of them by an
 * opaque key (empty for the main one). The key is never shown; people see the
 * quality profile's name.
 */

export type QualityProfilePlacement = "SAME_FOLDER" | "SECOND_ROOT";

export type TitleQualityProfileOrigin = "MAIN" | "LIBRARY" | "TITLE";

/** The quality profile a file, wanted item or decision belongs to. */
export type QualityProfileAssignment = {
  key: string;
  isMain: boolean;
  qualityProfileName: string | null;
  titleHasMultipleQualityProfiles: boolean;
};

/** One quality profile a title keeps files under. */
export type TitleQualityProfile = {
  key: string;
  isMain: boolean;
  qualityProfileId: string | null;
  qualityProfileName: string | null;
  origin: TitleQualityProfileOrigin;
  enabled: boolean;
  hasTitleChoice: boolean;
};

/** A quality profile a library adds to every title it holds. */
export type LibraryQualityProfile = {
  key: string;
  qualityProfileId: string;
  qualityProfileName: string | null;
  placement: QualityProfilePlacement;
  position: number;
};

type Translate = (key: string, values?: Record<string, string>) => string;

/**
 * The name to show for a quality profile. A profile whose name the server
 * could not give reads as the main or an added quality profile.
 */
export function qualityProfileDisplayName(
  profile: Pick<QualityProfileAssignment, "isMain" | "qualityProfileName">,
  t: Translate,
): string {
  const name = profile.qualityProfileName?.trim();
  if (name) {
    return name;
  }
  return profile.isMain
    ? t("qualityProfiles.mainFallback")
    : t("qualityProfiles.addedFallback");
}

/**
 * The label a row of a multi-profile title carries, or null for a title that
 * keeps files under its main quality profile only, which looks as before.
 */
export function qualityProfileRowLabel(
  profile: QualityProfileAssignment | null | undefined,
  t: Translate,
): string | null {
  if (!profile?.titleHasMultipleQualityProfiles) {
    return null;
  }
  return qualityProfileDisplayName(profile, t);
}

/** Whether a title keeps files under more than its main quality profile. */
export function hasAddedQualityProfiles(
  profiles: readonly TitleQualityProfile[] | null | undefined,
): boolean {
  return (profiles ?? []).some((profile) => !profile.isMain && profile.enabled);
}

/**
 * The quality profiles a search, an import or a move may name: the main one
 * first, then each added one the title has switched on.
 */
export function selectableQualityProfiles(
  profiles: readonly TitleQualityProfile[] | null | undefined,
): TitleQualityProfile[] {
  const all = profiles ?? [];
  return [
    ...all.filter((profile) => profile.isMain),
    ...all.filter((profile) => !profile.isMain && profile.enabled),
  ];
}

/**
 * Files grouped by the quality profile they are kept under: the main one
 * first, then the title's added profiles in its order, then any key the
 * title no longer has. Every profile the title keeps files under has a group,
 * even an empty one, so a profile still waiting for a file shows as such.
 */
export function groupFilesByQualityProfile<
  TFile extends { qualityProfile?: QualityProfileAssignment | null },
>(
  files: readonly TFile[],
  profiles: readonly TitleQualityProfile[] | null | undefined,
): {
  key: string;
  profile: Pick<QualityProfileAssignment, "isMain" | "qualityProfileName">;
  files: TFile[];
}[] {
  const groups = new Map<
    string,
    {
      key: string;
      profile: Pick<QualityProfileAssignment, "isMain" | "qualityProfileName">;
      files: TFile[];
    }
  >();
  for (const profile of selectableQualityProfiles(profiles)) {
    groups.set(profile.key, { key: profile.key, profile, files: [] });
  }
  for (const file of files) {
    const assignment = file.qualityProfile;
    const key = assignment?.key ?? "";
    let group = groups.get(key);
    if (!group) {
      group = {
        key,
        profile: assignment ?? { isMain: true, qualityProfileName: null },
        files: [],
      };
      groups.set(key, group);
    }
    group.files.push(file);
  }
  const ordered = [...groups.values()];
  const main = ordered.filter((group) => group.key === "");
  return [...main, ...ordered.filter((group) => group.key !== "")];
}

/**
 * A select's value for a quality profile key. A select cannot hold an empty
 * value, so the main profile's empty key travels as `main`, which no added
 * key can be.
 */
export function qualityProfileSelectValue(key: string): string {
  return key === "" ? "main" : key;
}

/** The key behind a select value from [`qualityProfileSelectValue`]. */
export function qualityProfileKeyFromSelectValue(value: string): string {
  return value === "main" ? "" : value;
}

/** One added quality profile a bulk edit switches on or off. */
export type BulkQualityProfileSwitch = {
  qualityProfileId: string;
  enabled: boolean;
  /** The libraries of the selection that add the quality profile. */
  libraryIds: string[];
};

/** One library's added quality profile, as the library lists it. */
export type BulkAddedQualityProfileRow = {
  qualityProfileId: string;
  qualityProfileName: string | null;
};

/** An added quality profile a bulk edit can switch, once per profile. */
export type BulkAddedQualityProfileOption = BulkAddedQualityProfileRow & {
  /** The libraries of the selection that add it, sorted. */
  libraryIds: string[];
};

/**
 * The added quality profiles across the libraries of a selection, each
 * quality profile once, by name, with the libraries that add it. Libraries
 * add the same quality profile under their own keys, so a bulk switch names
 * the quality profile.
 */
export function mergeBulkAddedQualityProfiles(
  perLibrary: readonly {
    libraryId: string;
    rows: readonly BulkAddedQualityProfileRow[];
  }[],
): BulkAddedQualityProfileOption[] {
  const byId = new Map<string, BulkAddedQualityProfileOption>();
  for (const { libraryId, rows } of perLibrary) {
    for (const row of rows) {
      const seen = byId.get(row.qualityProfileId);
      const libraryIds = [...(seen?.libraryIds ?? []), libraryId].sort();
      const named =
        !seen || (!seen.qualityProfileName && row.qualityProfileName)
          ? row
          : seen;
      byId.set(row.qualityProfileId, {
        qualityProfileId: named.qualityProfileId,
        qualityProfileName: named.qualityProfileName,
        libraryIds,
      });
    }
  }
  return [...byId.values()].sort((left, right) =>
    (left.qualityProfileName ?? "").localeCompare(
      right.qualityProfileName ?? "",
    ),
  );
}

/**
 * The selected titles a bulk quality profile switch sends: only those in a
 * library that adds the quality profile, so titles of other libraries, which
 * the user may not manage, are never part of the call.
 */
export function bulkQualityProfileSwitchTitleIds(
  titles: readonly { id: string; libraryId: string }[],
  libraryIds: readonly string[],
): string[] {
  const libraries = new Set(libraryIds);
  return titles
    .filter((title) => libraries.has(title.libraryId))
    .map((title) => title.id);
}
