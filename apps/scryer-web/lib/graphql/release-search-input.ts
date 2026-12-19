/**
 * The job accepts exactly one subject: a catalog title (`titleId`, optionally
 * narrowed to a season, or to a season and episode) or a raw operator query
 * (`query`, sent as is with `categories`; `limit` is then a per-indexer page
 * size). `indexerIds` restricts either subject.
 */
export type InteractiveReleaseSearchInput = {
  titleId?: string;
  seriesMovieLinkId?: string;
  season?: string;
  episode?: string;
  query?: string;
  indexerIds?: string[];
  categories?: string[];
  limit?: number;
  aggregatePageSize?: number;
  /** Key of the title's quality profile to search for; omitted for the main one. */
  qualityProfileKey?: string;
};

/** What part of a catalog title an interactive search covers. */
export type TitleReleaseSearchScope =
  | { kind: "title" }
  /** The whole season: searched as a season pack. */
  | { kind: "season"; season: string }
  | { kind: "episode"; season: string; episode: string };

/**
 * The start input for a title-subject search. A season scope names the season
 * and no episode, which the server reads as "search the whole season".
 */
export function titleReleaseSearchInput(
  titleId: string,
  scope: TitleReleaseSearchScope,
  qualityProfileKey?: string,
): InteractiveReleaseSearchInput {
  const profile = qualityProfileKey ? { qualityProfileKey } : {};
  switch (scope.kind) {
    case "title":
      return { titleId, ...profile };
    case "season":
      return { titleId, season: scope.season, ...profile };
    case "episode":
      return {
        titleId,
        season: scope.season,
        episode: scope.episode,
        ...profile,
      };
  }
}
