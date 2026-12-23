import * as React from "react";
import { Search } from "lucide-react";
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
  TV_GRID_PAGE,
  tvLibrarySortInput,
  tvTitlePath,
} from "@/lib/utils/tv-app";
import { TV_SEARCH_PATH } from "@/lib/utils/tv-search";

import "./tv-browse.css";
import {
  Poster,
  PosterGhosts,
  ScreenState,
  type TvPosterTitle,
  type TvTitlesPage,
} from "./tv-parts";

type Shelf = {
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

const EMPTY_SHELF: Shelf = {
  titles: [],
  hasMore: true,
  total: null,
  bytes: null,
  focusId: null,
};

type Load =
  | { state: "idle" }
  | { state: "loading" }
  | { state: "failed"; message: string };

/** A library: every title it holds, A to Z, as one wall of posters. */
export function TvLibrary({ facet }: { facet: FacetDefinition }) {
  const t = useTranslate();
  const navigate = useNavigate();
  const client = useClient();
  const [shelf, setShelf] = React.useState<Shelf>(
    () => shelves.get(facet.id) ?? EMPTY_SHELF,
  );
  const [load, setLoad] = React.useState<Load>({ state: "idle" });
  const [focused, setFocused] = React.useState<TvPosterTitle | null>(null);
  // One read at a time; a newer one makes older answers stale.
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
            sort: tvLibrarySortInput("title"),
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
    // Only another library starts a shelf over.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [started, facet.id]);

  const onPosterFocus = (title: TvPosterTitle) => {
    setFocused(title);
    setShelf((current) =>
      current.focusId === title.id
        ? current
        : { ...current, focusId: title.id },
    );
    const at = shelf.titles.findIndex((item) => item.id === title.id);
    // A page that failed is asked for again as the remote moves on.
    if (
      shelf.hasMore &&
      load.state !== "loading" &&
      needsNextPage(at, shelf.titles.length)
    ) {
      readPage(shelf);
    }
  };

  // Land once the shelf first has something to land on.
  const failed = load.state === "failed" && shelf.titles.length === 0;
  useLanding(`${facet.id}:${started}:${failed}`);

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
          title={t("tvApp.emptyLibrary")}
          note={t("tvApp.emptyLibraryNote")}
        >
          <TvButton
            className="tva-focus"
            icon={Search}
            first
            onClick={() => navigate(TV_SEARCH_PATH)}
          >
            {t("label.search")}
          </TvButton>
        </ScreenState>
      ) : (
        <div className="tva-grid tva-wall" data-tvf-scroll="">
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
