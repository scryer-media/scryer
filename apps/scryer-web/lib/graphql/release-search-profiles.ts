import type { Release, SearchQualityProfileTag } from "@/lib/types/releases";

/**
 * A title search judges one indexer answer for every quality profile the
 * title keeps: `results` for the main one, and one list per added profile
 * it has switched on. Each row's candidate token grabs for the profile its
 * list was judged for.
 */
export type InteractiveSearchProfileResultsPayload = {
  qualityProfileKey: string;
  qualityProfileName: string | null;
  results: Release[] | null;
};

export type InteractiveSearchProfilesPayload = {
  results: Release[] | null;
  qualityProfileResults?: InteractiveSearchProfileResultsPayload[] | null;
  mainQualityProfileName?: string | null;
};

const MAIN_KEY = "";

/**
 * The releases a search snapshot holds.
 *
 * With `qualityProfileKey` set (empty for the main profile), only that
 * profile's list, untagged; a profile the search did not judge has none.
 * Without it, a title with added profiles gets every profile's list, main
 * first, each row tagged with the profile it was judged for; a main-only
 * title or a query search gets its results untagged.
 */
export function releasesFromSearchSnapshot(
  job: InteractiveSearchProfilesPayload,
  qualityProfileKey?: string,
): Release[] {
  const main = job.results ?? [];
  const added = job.qualityProfileResults ?? [];
  if (qualityProfileKey !== undefined) {
    if (qualityProfileKey === MAIN_KEY) {
      return main;
    }
    return (
      added.find((profile) => profile.qualityProfileKey === qualityProfileKey)
        ?.results ?? []
    );
  }
  if (added.length === 0) {
    return main;
  }
  const tag = (
    releases: Release[],
    searchQualityProfile: SearchQualityProfileTag,
  ) => releases.map((release) => ({ ...release, searchQualityProfile }));
  return [
    ...tag(main, {
      key: MAIN_KEY,
      isMain: true,
      qualityProfileName: job.mainQualityProfileName ?? null,
    }),
    ...added.flatMap((profile) =>
      tag(profile.results ?? [], {
        key: profile.qualityProfileKey,
        isMain: false,
        qualityProfileName: profile.qualityProfileName,
      }),
    ),
  ];
}

/**
 * The quality profiles tagged rows were judged for, in the order they first
 * appear. Empty when no row is tagged, so a main-only title shows no filter.
 */
export function searchQualityProfileOptions(
  releases: Release[],
): SearchQualityProfileTag[] {
  const seen = new Map<string, SearchQualityProfileTag>();
  for (const release of releases) {
    const tag = release.searchQualityProfile;
    if (tag && !seen.has(tag.key)) {
      seen.set(tag.key, tag);
    }
  }
  return [...seen.values()];
}

/** The rows judged for `key`; untagged rows belong to the main profile. */
export function releasesForSearchQualityProfile(
  releases: Release[],
  key: string,
): Release[] {
  return releases.filter(
    (release) => (release.searchQualityProfile?.key ?? MAIN_KEY) === key,
  );
}

/**
 * How many distinct releases the rows hold: a release judged for several
 * profiles is one release.
 */
export function distinctReleaseCount(releases: Release[]): number {
  return releasesForSearchQualityProfile(releases, MAIN_KEY).length;
}
