import * as React from "react";
import { ArrowDownUp } from "lucide-react";
import { useNavigate } from "react-router";
import { useClient } from "urql";

import { TvButton, useLanding } from "@/components/setup/tv/tv-kit";
import { formatRuntimeFromMinutes } from "@/components/views/series-overview/helpers";
import { useTranslate } from "@/lib/context/translate-context";
import type { FacetDefinition } from "@/lib/facets/registry";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import { tvTitlesQuery } from "@/lib/graphql/queries";
import { formatBytes } from "@/lib/utils/activity-utils";
import {
  needsNextPage,
  nextTvLibrarySort,
  TV_GRID_PAGE,
  TV_LIBRARY_FILTER_KEYS,
  TV_LIBRARY_FILTERS,
  TV_LIBRARY_SORT_KEYS,
  tvLibraryFilterInput,
  tvLibrarySortInput,
  tvTitlePath,
  type TvLibraryFilter,
  type TvLibrarySort,
} from "@/lib/utils/tv-app";

import {
  Poster,
  PosterGhosts,
  ScreenState,
  type TvPosterTitle,
  type TvTitlesPage,
} from "./tv-parts";

type Shelf = {
  filter: TvLibraryFilter;
  sort: TvLibrarySort;
  titles: TvPosterTitle[];
  hasMore: boolean;
  total: number | null;
  bytes: number | string | null;
  /** The poster the remote was last on, so coming back lands there. */
  focusId: string | null;
};

/**
 * What each library showed when it was left, so BACK from a title returns to
 * the same poster without reading the pages again. It lasts as long as the
 * page does and holds only what was already read.
 */
const shelves = new Map<string, Shelf>();

function emptyShelf(filter: TvLibraryFilter, sort: TvLibrarySort): Shelf {
  return {
    filter,
    sort,
    titles: [],
    hasMore: true,
    total: null,
    bytes: null,
    focusId: null,
  };
}

type Load =
  | { state: "idle" }
  | { state: "loading" }
  | { state: "failed"; message: string };

export function TvLibrary({ facet }: { facet: FacetDefinition }) {
  const t = useTranslate();
  const navigate = useNavigate();
  const client = useClient();
  const [shelf, setShelf] = React.useState<Shelf>(
    () => shelves.get(facet.id) ?? emptyShelf("all", "title"),
  );
  const [load, setLoad] = React.useState<Load>({ state: "idle" });
  const [focused, setFocused] = React.useState<TvPosterTitle | null>(null);
  // One read at a time; a filter or sort change makes older answers stale.
  const reading = React.useRef(0);

  React.useEffect(() => {
    shelves.set(facet.id, shelf);
  }, [facet.id, shelf]);

  const readPage = React.useCallback(
    (from: Shelf) => {
      const ticket = ++reading.current;
      setLoad({ state: "loading" });
      const first = from.titles.length === 0;
      client
        .query<TvTitlesPage>(
          tvTitlesQuery,
          {
            facet: facet.id,
            filter: tvLibraryFilterInput(from.filter),
            sort: tvLibrarySortInput(from.sort),
            limit: TV_GRID_PAGE,
            offset: from.titles.length,
            withTotals: first,
          },
          { requestPolicy: "network-only" },
        )
        .toPromise()
        .then((result) => {
          if (ticket !== reading.current) return;
          const page = result.data?.titles;
          if (result.error || !page) {
            setLoad({
              state: "failed",
              message: userFacingGraphQlErrorMessage(
                result.error,
                t("tvApp.loadFailed"),
                t,
              ),
            });
            return;
          }
          setLoad({ state: "idle" });
          setShelf((current) => {
            if (current.filter !== from.filter || current.sort !== from.sort) {
              return current;
            }
            const known = new Set(current.titles.map((title) => title.id));
            return {
              ...current,
              titles: current.titles.concat(
                page.items.filter((title) => !known.has(title.id)),
              ),
              hasMore: page.hasMore,
              total: first ? (page.totalCount ?? null) : current.total,
              bytes: first ? (page.managedBytes ?? null) : current.bytes,
            };
          });
        });
    },
    [client, facet.id, t],
  );

  // The first page of a shelf that has nothing yet.
  const started = shelf.titles.length > 0 || !shelf.hasMore;
  React.useEffect(() => {
    if (!started) readPage(shelf);
    // Only a new filter, sort or library starts a shelf over.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [started, shelf.filter, shelf.sort, facet.id]);

  const choose = (filter: TvLibraryFilter, sort: TvLibrarySort) => {
    if (filter === shelf.filter && sort === shelf.sort) return;
    setFocused(null);
    setShelf(emptyShelf(filter, sort));
  };

  const onPosterFocus = (title: TvPosterTitle) => {
    setFocused(title);
    setShelf((current) =>
      current.focusId === title.id
        ? current
        : { ...current, focusId: title.id },
    );
    const at = shelf.titles.findIndex((item) => item.id === title.id);
    if (
      shelf.hasMore &&
      load.state === "idle" &&
      needsNextPage(at, shelf.titles.length)
    ) {
      readPage(shelf);
    }
  };

  // Land once the shelf first has something to land on.
  useLanding(`${facet.id}:${shelf.filter}:${started}`);

  const empty = started && shelf.titles.length === 0;
  const landOn = shelf.focusId ?? shelf.titles[0]?.id ?? null;
  return (
    <div className="tva-lib">
      <div className="tva-lib-head">
        <h1>{t(facet.navLabelKey)}</h1>
        {shelf.total != null ? (
          <span>
            {t("tvApp.titlesCount", {
              count: shelf.total.toLocaleString(),
            })}
          </span>
        ) : null}
        {shelf.bytes != null && Number(shelf.bytes) > 0 ? (
          <span>{t("tvApp.onDisk", { size: formatBytes(shelf.bytes) })}</span>
        ) : null}
      </div>
      <div className="tva-chips">
        {TV_LIBRARY_FILTERS.map((filter) => (
          <TvButton
            key={filter}
            className={`tva-chip${filter === shelf.filter ? " is-on" : ""}`}
            aria-pressed={filter === shelf.filter}
            first={shelf.titles.length === 0 && filter === shelf.filter}
            onClick={() => choose(filter, shelf.sort)}
          >
            {t(TV_LIBRARY_FILTER_KEYS[filter])}
          </TvButton>
        ))}
        <TvButton
          className="tva-chip tva-chip-end"
          icon={ArrowDownUp}
          onClick={() => choose(shelf.filter, nextTvLibrarySort(shelf.sort))}
        >
          {t(TV_LIBRARY_SORT_KEYS[shelf.sort])}
        </TvButton>
      </div>
      <div className="tva-focused" aria-live="polite">
        {focused ? (
          <>
            <strong>{focused.name}</strong>
            {[
              focused.year ? String(focused.year) : null,
              formatRuntimeFromMinutes(focused.runtimeMinutes),
              focused.mediaResolution,
              focused.mediaHdr,
              Number(focused.sizeBytes) > 0
                ? formatBytes(focused.sizeBytes)
                : t("tvApp.noFile"),
            ]
              .filter(Boolean)
              .join("  ·  ")}
          </>
        ) : null}
      </div>
      {load.state === "failed" && shelf.titles.length === 0 ? (
        <ScreenState
          title={t("tvApp.loadFailed")}
          note={load.message}
          onRetry={() => readPage(shelf)}
        />
      ) : empty ? (
        <ScreenState
          title={
            shelf.filter === "all"
              ? t("tvApp.emptyLibrary")
              : t("tvApp.emptyFilter")
          }
          note={
            shelf.filter === "all" ? t("tvApp.emptyLibraryNote") : undefined
          }
        />
      ) : (
        <div className="tva-grid" data-tvf-scroll="">
          {shelf.titles.map((title) => (
            <Poster
              key={title.id}
              title={title}
              first={title.id === landOn}
              onFocus={onPosterFocus}
              onOpen={(opened) =>
                navigate(tvTitlePath(facet.viewId, opened.id))
              }
            />
          ))}
          {load.state === "loading" ? (
            <PosterGhosts count={shelf.titles.length === 0 ? 14 : 7} />
          ) : null}
        </div>
      )}
    </div>
  );
}
