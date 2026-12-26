import { userFacingGraphQlErrorMessage } from "../../lib/graphql/error-message.ts";
import {
  lazy,
  memo,
  Suspense,
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { PageFilterBuilder } from "@/components/common/page-filter-builder";
import { CalendarFilterSections } from "@/components/common/page-filter-sections";
import { useFacets } from "@/lib/facets/use-facets";
import {
  CALENDAR_FILTERS,
  useFilterDraft,
  usePageFilters,
} from "@/lib/hooks/use-page-filters";
import type { CatalogSavedFiltersBinding } from "@/components/views/media-content/catalog-saved-filters-bar";
import {
  calendarFilterSignature,
  pageOptionLibraryIds,
  type CalendarFilterState,
} from "@/lib/utils/page-filter-state";
import { useClient } from "urql";
import { calendarEpisodesQuery, librariesQuery } from "@/lib/graphql/queries";
import { facetById } from "@/lib/facets/registry";
import type { OverviewTitleTarget, ViewId } from "@/components/root/types";
import { useTranslate } from "@/lib/context/translate-context";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import type { CalendarEpisodeItem } from "@/components/views/calendar-view";
import type { LibraryRecord } from "@/lib/types";
import {
  normalizeLibraryFilterSelection,
  selectedLibraryIdsToQueryValue,
} from "@/lib/utils/library-filter";
import { PAGE_GUTTER_CLASS } from "@/lib/utils/panel-styles";

const CalendarView = lazy(() =>
  import("@/components/views/calendar-view").then((m) => ({
    default: m.CalendarView,
  })),
);

type CalendarContainerProps = {
  onOpenOverview?: (
    targetView: ViewId,
    overviewTarget: OverviewTitleTarget,
    episodeId?: string,
  ) => void;
};

/** The calendar's Filters button, holding its own working copy of the rows. */
function CalendarFilterControl({
  count,
  clear,
  savedFilters,
  state,
  setState,
  libraryIds,
}: {
  count: number;
  clear: () => void;
  savedFilters: CatalogSavedFiltersBinding;
  state: CalendarFilterState;
  setState: (next: CalendarFilterState) => void;
  libraryIds: string[];
}) {
  const [draft, change] = useFilterDraft(
    state,
    setState,
    calendarFilterSignature,
  );
  return (
    <PageFilterBuilder
      compact
      className="h-8 px-2.5 text-[12.5px]"
      count={count}
      onClear={clear}
      binding={savedFilters}
    >
      <CalendarFilterSections
        state={draft}
        onChange={change}
        libraryIds={libraryIds}
      />
    </PageFilterBuilder>
  );
}

function sameStringArray(left: string[], right: string[]) {
  return (
    left.length === right.length &&
    left.every((value, index) => value === right[index])
  );
}

export const CalendarContainer = memo(function CalendarContainer({
  onOpenOverview,
}: CalendarContainerProps) {
  const t = useTranslate();
  const setGlobalStatus = useGlobalStatus();
  const client = useClient();
  const [calendarEpisodes, setCalendarEpisodes] = useState<
    CalendarEpisodeItem[]
  >([]);
  const [calendarLoading, setCalendarLoading] = useState(false);
  const [libraries, setLibraries] = useState<LibraryRecord[]>([]);
  const [librariesLoading, setLibrariesLoading] = useState(false);
  const [selectedLibraryIds, setSelectedLibraryIds] = useState<string[]>([]);
  const lastCalendarRangeRef = useRef<{ start: string; end: string } | null>(
    null,
  );
  // The signature is the filter as JSON, so a row still being typed reloads
  // nothing.
  const calendarFilters = usePageFilters(CALENDAR_FILTERS);
  const filterSignature = calendarFilters.signature;
  const filter = useMemo(
    () => JSON.parse(filterSignature) as Record<string, unknown> | null,
    [filterSignature],
  );
  const { isVisible } = useFacets();
  const optionLibraryIds = useMemo(
    () => pageOptionLibraryIds(libraries, selectedLibraryIds, isVisible),
    [isVisible, libraries, selectedLibraryIds],
  );

  useEffect(() => {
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
        setSelectedLibraryIds((current) => {
          const normalized = normalizeLibraryFilterSelection(
            current,
            nextLibraries,
          );
          return sameStringArray(current, normalized) ? current : normalized;
        });
      })
      .catch((error) => {
        if (!cancelled) {
          const message = userFacingGraphQlErrorMessage(
            error,
            t("status.failedToLoad"),
            t,
          );
          setGlobalStatus(message, { level: "ERROR" });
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

  // The range is kept from the first call, but nothing loads until the
  // opening restore is decided; the effect below then loads it once.
  const filtersSettled = calendarFilters.settled;
  const refreshCalendar = useCallback(
    async (start: string, end: string) => {
      lastCalendarRangeRef.current = { start, end };
      if (!filtersSettled) return;
      setCalendarLoading(true);
      try {
        const { data, error } = await client
          .query(calendarEpisodesQuery, {
            startDate: start,
            endDate: end,
            libraryIds: selectedLibraryIdsToQueryValue(selectedLibraryIds),
            filter,
          })
          .toPromise();
        if (error) throw error;
        setCalendarEpisodes(data?.calendarEpisodes ?? []);
      } catch (error) {
        const message = userFacingGraphQlErrorMessage(
          error,
          t("status.failedToLoad"),
          t,
        );
        setGlobalStatus(message, { level: "ERROR" });
      } finally {
        setCalendarLoading(false);
      }
    },
    [client, filter, filtersSettled, selectedLibraryIds, setGlobalStatus, t],
  );

  useEffect(() => {
    const range = lastCalendarRangeRef.current;
    if (range) {
      void refreshCalendar(range.start, range.end);
    }
  }, [refreshCalendar, selectedLibraryIds]);

  const handleCalendarEpisodeClick = useCallback(
    (episode: CalendarEpisodeItem) => {
      const facet = facetById(episode.titleFacet.toUpperCase());
      if (!facet || !onOpenOverview) return;
      onOpenOverview(
        facet.viewId as ViewId,
        {
          id: episode.titleId,
          slug: episode.titleSlug ?? null,
          libraryId: episode.libraryId,
          librarySlug: episode.librarySlug ?? null,
        },
        facet.id === "MOVIE" ? undefined : episode.id,
      );
    },
    [onOpenOverview],
  );

  // Memoized: FullCalendar rebuilds its toolbar whenever this changes. The
  // control keeps rows still being typed to itself, so this changes only
  // when the rows the calendar asks for change, or the libraries do.
  const { count, clear, savedFilters, state, setState } = calendarFilters;
  const filterControl = useMemo(
    () => (
      <CalendarFilterControl
        count={count}
        clear={clear}
        savedFilters={savedFilters}
        state={state}
        setState={setState}
        libraryIds={optionLibraryIds}
      />
    ),
    [clear, count, optionLibraryIds, savedFilters, setState, state],
  );

  return (
    <div className="flex min-h-0 flex-1 flex-col overflow-y-auto overscroll-contain bg-transparent">
      <div
        className={`mx-auto flex min-h-0 w-full max-w-none flex-1 flex-col ${PAGE_GUTTER_CLASS} pb-[calc(env(safe-area-inset-bottom)+5rem)] md:pb-[60px]`}
      >
        <Suspense
          fallback={
            <div className="py-6 text-sm text-[var(--scry-muted3)]">
              {t("label.loading")}
            </div>
          }
        >
          <CalendarView
            episodes={calendarEpisodes}
            loading={calendarLoading}
            libraries={libraries}
            librariesLoading={librariesLoading}
            selectedLibraryIds={selectedLibraryIds}
            onSelectedLibraryIdsChange={setSelectedLibraryIds}
            onDateRangeChange={refreshCalendar}
            onEpisodeClick={handleCalendarEpisodeClick}
            filterControl={filterControl}
          />
        </Suspense>
      </div>
    </div>
  );
});
