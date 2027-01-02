import { useCallback, useEffect, useRef, useState } from "react";
import { useClient } from "urql";

import { useTranslate } from "@/lib/context/translate-context";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import { lifecycleCandidatesQuery } from "@/lib/graphql/queries";
import type { LifecycleCandidate } from "@/lib/types/lifecycle-rule-sets";
import {
  LIFECYCLE_CANDIDATE_PAGE_SIZE,
  NO_LIFECYCLE_CANDIDATES,
  withLifecycleCandidatePage,
  type LifecycleCandidatePages,
} from "@/lib/utils/lifecycle-candidate-pages";
import { lifecycleFilterArgument } from "@/lib/utils/lifecycle-rule-sets";

type LifecycleCandidatesData = {
  lifecycleCandidates?: LifecycleCandidate[] | null;
  lifecycleCandidateCount?: number | null;
};

/**
 * The Leaving Soon list for the chosen filters, page by page.
 * `refreshCandidates` reads the first page again; `loadMoreCandidates`
 * appends the next one.
 */
export function useLifecycleCandidates({
  ruleFilter,
  stateFilter,
  libraryFilter,
}: {
  ruleFilter: string;
  stateFilter: string;
  libraryFilter: string;
}) {
  const client = useClient();
  const t = useTranslate();
  const [pages, setPages] = useState<
    LifecycleCandidatePages<LifecycleCandidate>
  >(NO_LIFECYCLE_CANDIDATES);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  // Only the newest read may answer: a page asked for under earlier filters
  // must not join the list those filters no longer describe.
  const newestReadRef = useRef(0);
  useEffect(
    () => () => {
      newestReadRef.current += 1;
    },
    [],
  );

  const loadPage = useCallback(
    async (offset: number) => {
      const read = ++newestReadRef.current;
      setLoading(true);
      setError(null);
      const { data, error: queryError } = await client
        .query<LifecycleCandidatesData>(
          lifecycleCandidatesQuery,
          {
            ruleSetId: lifecycleFilterArgument(ruleFilter),
            states: lifecycleFilterArgument(stateFilter)
              ? [stateFilter]
              : undefined,
            libraryId: lifecycleFilterArgument(libraryFilter),
            limit: LIFECYCLE_CANDIDATE_PAGE_SIZE,
            offset,
          },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (newestReadRef.current !== read) return;
      setLoading(false);
      if (queryError) {
        // A failed later page keeps the candidates already on screen.
        if (offset === 0) setPages(NO_LIFECYCLE_CANDIDATES);
        setError(
          userFacingGraphQlErrorMessage(
            queryError,
            t("status.failedToLoad"),
            t,
          ),
        );
        return;
      }
      setPages((loaded) =>
        withLifecycleCandidatePage(loaded, {
          rows: data?.lifecycleCandidates ?? [],
          total: data?.lifecycleCandidateCount ?? 0,
          offset,
        }),
      );
    },
    [client, libraryFilter, ruleFilter, stateFilter, t],
  );

  const refreshCandidates = useCallback(() => loadPage(0), [loadPage]);
  const { nextOffset } = pages;
  const loadMoreCandidates = useCallback(async () => {
    if (nextOffset !== null) await loadPage(nextOffset);
  }, [loadPage, nextOffset]);

  return {
    candidates: pages.rows,
    candidatesTotal: pages.total,
    hasMoreCandidates: nextOffset !== null,
    candidatesLoading: loading,
    candidatesError: error,
    refreshCandidates,
    loadMoreCandidates,
  };
}
