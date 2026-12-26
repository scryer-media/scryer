import { userFacingGraphQlErrorMessage } from "./graphql/error-message.ts";
import type { Translate } from "@/components/root/types";
import type { Facet } from "@/lib/types/titles";
import type { SetGlobalStatus } from "@/lib/context/global-status-context";
import { resolveFacetId } from "./facets/visibility.ts";

type FixMatchCompletionArgs = {
  warnings: string[];
  refreshTitleDetail: () => Promise<void>;
  setGlobalStatus: SetGlobalStatus;
  t: Translate;
  titleName?: string | null;
};

type FixMatchTitleIdentity = {
  id: string;
  facet: string;
};

export function fixTitleMatchDialogIdentity(
  title: FixMatchTitleIdentity | null | undefined,
): string | null {
  return title
    ? JSON.stringify([resolveFacetId(title.facet) ?? title.facet, title.id])
    : null;
}

/**
 * The metadata search that finds a replacement match for a title of `facet`.
 * Anime is searched as a series, as the library scan does: the anime search
 * returns only series already classified as anime, which hides the rest. The
 * title keeps its own facet whichever search the match came from. A facet this
 * build does not know has no search.
 */
function fixTitleMatchSearchType(
  facet: string | null | undefined,
): Facet | null {
  const titleFacet = resolveFacetId(facet);
  switch (titleFacet) {
    case null:
      return null;
    case "MOVIE":
      return "MOVIE";
    case "SERIES":
    case "ANIME":
      return "SERIES";
  }
}

/** The search variables, or null when there is nothing to search by. */
export function buildFixTitleMatchSearchVariables(
  query: string,
  facet: string | null | undefined,
): { query: string; type: Facet; limit: number } | null {
  const type = fixTitleMatchSearchType(facet);
  return type ? { query, type, limit: 8 } : null;
}

export type FixTitleMatchTarget = { smgId?: number; tvdbId?: string };

/**
 * The identity a chosen search result rematches to, for every facet: its SMG
 * title id and/or its TVDB id. The server takes either one alone (for series
 * and anime a TVDB id wins when both are sent). Null when the result carries
 * neither, which is when Apply stays disabled.
 */
export function fixTitleMatchTarget(
  result: { smgId?: number | null; tvdbId?: string | null } | null | undefined,
): FixTitleMatchTarget | null {
  if (!result) return null;
  const target: FixTitleMatchTarget = {};
  if (result.smgId != null && result.smgId > 0) target.smgId = result.smgId;
  const tvdbId = result.tvdbId?.trim();
  if (tvdbId) target.tvdbId = tvdbId;
  return target.smgId === undefined && target.tvdbId === undefined
    ? null
    : target;
}

export async function handleFixTitleMatchComplete({
  warnings,
  refreshTitleDetail,
  setGlobalStatus,
  t,
  titleName,
}: FixMatchCompletionArgs) {
  try {
    await refreshTitleDetail();
  } catch (error) {
    setGlobalStatus(
      userFacingGraphQlErrorMessage(error, t("status.apiError"), t),
      { level: "ERROR" },
    );
    return;
  }

  if (warnings.length > 0) {
    setGlobalStatus(warnings.join(" "), { level: "WARNING" });
    return;
  }

  setGlobalStatus(
    t("status.titleMatchUpdated", {
      name: titleName?.trim() || t("title.fixMatchUnnamed"),
    }),
    { level: "SUCCESS" },
  );
}
