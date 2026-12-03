import { userFacingGraphQlErrorMessage } from "../../lib/graphql/error-message.ts";
import * as React from "react";
import { useSearchParams } from "react-router";
import { useClient } from "urql";
import {
  librariesQuery,
  titleAutocompleteSelectionQuery,
  titleHistoryQuery,
} from "@/lib/graphql/queries";
import { retryImportMutation } from "@/lib/graphql/mutations";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import type {
  LibraryRecord,
  TitleHistoryEvent,
  TitleHistoryPage,
  TitleRecord,
} from "@/lib/types";
import {
  domainEventTypesForHistoryEvents,
  WANTED_HISTORY_FILTERS,
} from "@/components/common/title-history-event-meta";
import { useReactiveRefresh } from "@/lib/context/reactive-refresh-context";
import { forEventTypes } from "@/lib/reactive/domain-event-feed";
import { TitleHistoryView } from "@/components/views/title-history-view";
import { PageFilterBuilder } from "@/components/common/page-filter-builder";
import { HistoryFilterSections } from "@/components/common/page-filter-sections";
import { HISTORY_FILTERS, usePageFilters } from "@/lib/hooks/use-page-filters";
import { useFacets } from "@/lib/facets/use-facets";
import { pageOptionLibraryIds } from "@/lib/utils/page-filter-state";
import {
  normalizeLibraryFilterSelection,
  selectedLibraryIdsToQueryValue,
} from "@/lib/utils/library-filter";
import {
  HISTORY_ROW_EVENT_PARAM,
  HISTORY_ROW_TITLE_PARAM,
} from "@/lib/utils/routing";

const PAGE_SIZE = 50;
export function TitleHistoryContainer({
  showRetryActions = true,
}: {
  showRetryActions?: boolean;
}) {
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const t = useTranslate();
  const [events, setEvents] = React.useState<TitleHistoryEvent[]>([]);
  const [hasMore, setHasMore] = React.useState(false);
  const [loading, setLoading] = React.useState(true);
  const [error, setError] = React.useState<string | null>(null);
  const [activeFilters, setActiveFilters] = React.useState<string[]>([]);
  const [page, setPage] = React.useState(0);
  const [selectedTitle, setSelectedTitle] = React.useState<TitleRecord | null>(
    null,
  );
  const [libraries, setLibraries] = React.useState<LibraryRecord[]>([]);
  const [librariesLoading, setLibrariesLoading] = React.useState(false);
  const [selectedLibraryIds, setSelectedLibraryIds] = React.useState<string[]>(
    [],
  );
  const [focusEventId, setFocusEventId] = React.useState<string | null>(null);

  // A link to one row (from a grab notification) names its title and event.
  // The page filters to that title with every event type, opens the row, and
  // drops the parameters so a reload or a later filter change is the page's
  // own again.
  const [searchParams, setSearchParams] = useSearchParams();
  const linkedTitleId =
    searchParams.get(HISTORY_ROW_TITLE_PARAM)?.trim() || null;
  const linkedEventId =
    searchParams.get(HISTORY_ROW_EVENT_PARAM)?.trim() || null;
  React.useEffect(() => {
    if (!linkedTitleId && !linkedEventId) return;
    setFocusEventId(linkedEventId);
    setActiveFilters([]);
    setPage(0);
    const next = new URLSearchParams(searchParams.toString());
    next.delete(HISTORY_ROW_TITLE_PARAM);
    next.delete(HISTORY_ROW_EVENT_PARAM);
    setSearchParams(next, { replace: true });
    if (!linkedTitleId) return;
    void client
      .query<{ title?: TitleRecord | null }>(titleAutocompleteSelectionQuery, {
        id: linkedTitleId,
      })
      .toPromise()
      .then(({ data }) => {
        if (data?.title) {
          setSelectedTitle(data.title);
        }
      });
  }, [client, linkedEventId, linkedTitleId, searchParams, setSearchParams]);

  // The signature is the filter as JSON, so a row still being typed reloads
  // nothing; a new filter starts again from the first page.
  const historyFilters = usePageFilters(HISTORY_FILTERS);
  const filterSignature = historyFilters.signature;
  // The signature carries the title conditions beside the event fields;
  // they travel as their own argument.
  const { filterFields, titleFilter } = React.useMemo(() => {
    const { titleFilter: title, ...fields } = JSON.parse(
      filterSignature,
    ) as Record<string, unknown>;
    return { filterFields: fields, titleFilter: title ?? null };
  }, [filterSignature]);
  const [pagedSignature, setPagedSignature] = React.useState(filterSignature);
  if (pagedSignature !== filterSignature) {
    setPagedSignature(filterSignature);
    setPage(0);
  }

  const selectedEventTypes = React.useMemo(
    () =>
      activeFilters.length > 0 ? activeFilters : [...WANTED_HISTORY_FILTERS],
    [activeFilters],
  );
  const offset = page * PAGE_SIZE;
  // Only the newest request may write the page: a slower answer for earlier
  // filters, or for a live-event refetch that was overtaken, is dropped.
  const requestSequenceRef = React.useRef(0);

  // A background load (a live-event refetch) keeps the current rows on screen
  // instead of flashing the loading state; loads the user caused show it.
  // Nothing loads until the opening restore is decided, so the page never
  // loads a list for filters it is about to replace.
  const filtersSettled = historyFilters.settled;
  const fetchHistory = React.useCallback(
    async (options?: { background?: boolean }) => {
      if (!filtersSettled) return;
      const requestId = requestSequenceRef.current + 1;
      requestSequenceRef.current = requestId;
      if (!options?.background) {
        setLoading(true);
        setError(null);
      }
      try {
        const result = await client
          .query<{ titleHistory: TitleHistoryPage }>(titleHistoryQuery, {
            filter: {
              ...filterFields,
              // Chips use the lowercase display keys; TitleHistoryEventTypeValue
              // members are their exact uppercase.
              eventTypes: selectedEventTypes.map((value) =>
                value.toUpperCase(),
              ),
              titleIds: selectedTitle ? [selectedTitle.id] : null,
              libraryIds: selectedLibraryIdsToQueryValue(selectedLibraryIds),
              groupByEvent: true,
              limit: PAGE_SIZE,
              offset,
            },
            titleFilter,
          })
          .toPromise();

        if (requestSequenceRef.current !== requestId) return;
        if (result.error) {
          throw result.error;
        }

        setEvents(result.data?.titleHistory.items ?? []);
        setHasMore(result.data?.titleHistory.hasMore ?? false);
        setError(null);
      } catch (fetchError) {
        if (requestSequenceRef.current !== requestId) return;
        setError(
          userFacingGraphQlErrorMessage(
            fetchError,
            t("status.failedToLoad"),
            t,
          ),
        );
        setEvents([]);
        setHasMore(false);
      } finally {
        if (requestSequenceRef.current === requestId) {
          setLoading(false);
        }
      }
    },
    [
      client,
      filterFields,
      filtersSettled,
      offset,
      titleFilter,
      selectedEventTypes,
      selectedLibraryIds,
      selectedTitle,
      t,
    ],
  );

  React.useEffect(() => {
    let cancelled = false;
    setLibrariesLoading(true);
    void client
      .query(
        librariesQuery,
        { facet: null, permission: "VIEW" },
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then(({ data, error }) => {
        if (cancelled) {
          return;
        }
        if (error) {
          throw error;
        }
        const nextLibraries = (data?.libraries ?? []) as LibraryRecord[];
        setLibraries(nextLibraries);
        setSelectedLibraryIds((current) =>
          normalizeLibraryFilterSelection(current, nextLibraries),
        );
      })
      .catch((fetchError) => {
        if (!cancelled) {
          setGlobalStatus(
            userFacingGraphQlErrorMessage(
              fetchError,
              t("status.failedToLoad"),
              t,
            ),
            { level: "ERROR" },
          );
        }
      })
      .finally(() => {
        if (!cancelled) {
          setLibrariesLoading(false);
        }
      });

    return () => {
      cancelled = true;
    };
  }, [client, setGlobalStatus, t]);

  React.useEffect(() => {
    void fetchHistory();
  }, [fetchHistory]);

  React.useEffect(
    () => () => {
      requestSequenceRef.current += 1;
    },
    [],
  );

  // The page only reloads on its own inputs, so a new event would otherwise
  // stay hidden until a manual refresh. Refetch the page as it is currently
  // filtered whenever an event that could add one of its rows arrives.
  const { registerReactiveRefresh } = useReactiveRefresh();
  const fetchHistoryRef = React.useRef(fetchHistory);
  React.useEffect(() => {
    fetchHistoryRef.current = fetchHistory;
  });
  const refreshAliasId = React.useId();
  const refreshDomainEventTypes = React.useMemo(
    () => domainEventTypesForHistoryEvents(selectedEventTypes),
    [selectedEventTypes],
  );
  React.useEffect(
    () =>
      registerReactiveRefresh({
        aliasKey: `title-history:${refreshAliasId}`,
        predicate: forEventTypes(...refreshDomainEventTypes),
        run: () => {
          void fetchHistoryRef.current({ background: true });
        },
      }),
    [refreshAliasId, refreshDomainEventTypes, registerReactiveRefresh],
  );

  const changeFilters = React.useCallback((eventTypes: string[]) => {
    setPage(0);
    setActiveFilters(eventTypes);
  }, []);

  const handleSelectedTitleChange = React.useCallback(
    (title: TitleRecord | null) => {
      setPage(0);
      setSelectedTitle(title);
    },
    [],
  );

  const handleSelectedLibraryIdsChange = React.useCallback(
    (libraryIds: string[]) => {
      setPage(0);
      setSelectedLibraryIds(libraryIds);
    },
    [],
  );

  const handlePreviousPage = React.useCallback(() => {
    setPage((current) => Math.max(0, current - 1));
  }, []);

  const handleNextPage = React.useCallback(() => {
    setPage((current) => current + 1);
  }, []);

  const handleRetry = React.useCallback(
    async (importId: string, password?: string) => {
      try {
        const { error: retryError } = await client
          .mutation(retryImportMutation, {
            input: { importId, password: password || null },
          })
          .toPromise();

        if (retryError) {
          throw retryError;
        }

        setGlobalStatus(t("importHistory.retrySuccess"));
        await fetchHistory();
      } catch (retryError) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(retryError, t("status.apiError"), t),
          { level: "ERROR" },
        );
      }
    },
    [client, fetchHistory, setGlobalStatus, t],
  );

  const { isVisible } = useFacets();
  const optionLibraryIds = React.useMemo(
    () => pageOptionLibraryIds(libraries, selectedLibraryIds, isVisible),
    [isVisible, libraries, selectedLibraryIds],
  );

  const filterControl = (
    <PageFilterBuilder
      count={historyFilters.count}
      onClear={historyFilters.clear}
      binding={historyFilters.savedFilters}
    >
      <HistoryFilterSections
        state={historyFilters.state}
        onChange={historyFilters.setState}
        libraryIds={optionLibraryIds}
      />
    </PageFilterBuilder>
  );

  return (
    <TitleHistoryView
      events={events}
      loading={loading}
      error={error}
      activeFilters={activeFilters}
      availableFilters={[...WANTED_HISTORY_FILTERS]}
      selectedTitle={selectedTitle}
      libraries={libraries}
      librariesLoading={librariesLoading}
      selectedLibraryIds={selectedLibraryIds}
      currentPage={page}
      pageSize={PAGE_SIZE}
      onSelectedTitleChange={handleSelectedTitleChange}
      onSelectedLibraryIdsChange={handleSelectedLibraryIdsChange}
      onActiveFiltersChange={changeFilters}
      onPreviousPage={handlePreviousPage}
      onNextPage={handleNextPage}
      onRetry={showRetryActions ? handleRetry : undefined}
      hasPreviousPage={page > 0}
      hasNextPage={hasMore}
      filterControl={filterControl}
      focusEventId={focusEventId}
    />
  );
}
