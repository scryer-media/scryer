import * as React from "react";
import { ChevronDown, TriangleAlertIcon } from "lucide-react";
import { useClient } from "urql";
import { useSearchParams } from "react-router";

import { ConfirmDialog } from "@/components/common/confirm-dialog";
import {
  AssignEpisodeFileDialog,
  type AssignEpisodeFileOutcome,
} from "@/components/dialogs/assign-episode-file-dialog";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import type { EpisodeTargetEpisode } from "@/lib/utils/episode-target";
import { LibraryMultiSelect } from "@/components/common/library-multi-select";
import {
  PendingImportConflictDialog,
  PendingImportConflictProgress,
} from "@/components/dialogs/pending-import-conflict-dialog";
import {
  canFixConflictMatch,
  type ConflictPolicy,
  type ConflictTask,
} from "@/lib/pending-import-conflicts";
import {
  ignorePendingImportBatch,
  resolvablePendingImportSelection,
  togglePendingImportSelection,
} from "@/lib/pending-import-selection";
import { Checkbox } from "@/components/ui/checkbox";
import {
  PendingImportCard,
  type PendingImportMenu,
  type RegisterPendingImportMenu,
} from "@/components/containers/pending-import-card";
import {
  useItemMenu,
  useItemMenuGesture,
  type ItemMenuAsk,
  type ItemMenuEntry,
} from "@/components/ui/item-menu";
import { joinMenuGroups } from "@/components/views/series-overview/series-item-menu";
import { Card, CardContent } from "@/components/ui/card";
import { Button } from "@/components/ui/button";
import {
  Collapsible,
  CollapsibleContent,
  CollapsibleTrigger,
} from "@/components/ui/collapsible";
import type { Translate, ViewId } from "@/components/root/types";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useLibraryScanProgress } from "@/lib/context/library-scan-progress-context";
import { useTranslate } from "@/lib/context/translate-context";
import { facetForView } from "@/lib/facets/registry";
import {
  bindPendingImportMutation,
  choosePendingImportLibraryNumberingMutation,
  ignorePendingImportsMutation,
  resolvePendingImportMutation,
} from "@/lib/graphql/mutations";
import {
  pendingImportBindingPreviewQuery,
  pendingImportsQuery,
  librariesQuery,
  pendingImportTitleSearchQuery,
} from "@/lib/graphql/queries";
import { isAbortError, makeAbortableFetch } from "@/lib/graphql/urql-client";
import type {
  PendingImportBindingEpisode,
  PendingImportBindingPreview,
  PendingImportConnection,
  PendingImportItem,
  PendingImportStatus,
  LibraryRecord,
  ResolvePendingImportResult,
} from "@/lib/types";
import { pendingImportFacetValueForView } from "@/lib/types";
import { dispatchNavigationBadgesRefresh } from "@/lib/events/navigation-badges";
import {
  normalizeLibraryFilterSelection,
  selectedLibraryIdsToQueryValue,
} from "@/lib/utils/library-filter";
import { buildOverviewDetailPath } from "@/lib/utils/routing";
import { episodeTitleOrTba } from "@/lib/utils/episode-title";
import {
  metadataResultExternalIds,
  type KindedExternalIdInput,
} from "@/lib/utils/metadata-result-external-ids";
import { PAGE_GUTTER_CLASS } from "@/lib/utils/panel-styles";
import { LoadingMark } from "@/components/common/loading-mark";

type PendingImportsContainerProps = {
  view: ViewId;
  onNavigateBackToOverview: () => void;
};

const PAGE_SIZE = 50;
const PENDING_IMPORT_SELECTOR = "[data-pending-import-id]";
const PENDING_IMPORT_MENU_ITEMS = { items: PENDING_IMPORT_SELECTOR };
/** The server's largest pending-imports page, used when selecting every import. */
const SELECT_ALL_PAGE_SIZE = 200;

type MetadataSearchResult = {
  tvdbId: string;
  smgId?: number | null;
  tmdbId?: number | null;
  externalIds?: ExternalIdInput[];
  name: string;
  imdbId: string | null;
  slug: string | null;
  type: string | null;
  year: number | null;
  status: string | null;
  overview: string | null;
  popularity: number | null;
  posterUrl: string | null;
  language: string | null;
  runtimeMinutes: number | null;
  sortTitle: string | null;
  existingTitleId?: string | null;
};

type ExternalIdInput = KindedExternalIdInput;

type PendingImportResolveTitleInput = {
  name: string;
  facet: PendingImportItem["facet"];
  libraryId: string;
  monitored: false;
  tags: string[];
  externalIds: ExternalIdInput[];
  smgId?: number;
  tvdbId?: string;
  tmdbId?: number;
  imdbId?: string;
  year?: number;
  overview?: string;
  sortTitle?: string;
  slug?: string;
  runtimeMinutes?: number;
  language?: string;
  contentStatus?: string;
};

const GENERIC_PENDING_IMPORT_QUERY_SEEDS = new Set([
  "download",
  "file",
  "movie",
  "unknown",
  "video",
]);

function basenameFromPath(path: string | null | undefined): string {
  if (!path) {
    return "";
  }

  const segments = path.split(/[\\/]/).filter(Boolean);
  return segments.at(-1)?.trim() ?? "";
}

function folderSearchSeedFromPath(path: string | null | undefined): string {
  return basenameFromPath(path)
    .replace(/[._]+/g, " ")
    .replace(/\s+/g, " ")
    .trim();
}

function isObfuscatedPendingImportSeed(value: string): boolean {
  return value
    .split(/[^A-Za-z0-9]+/)
    .filter((token) => token.length >= 8)
    .some((token) => {
      const hasAlpha = /[A-Za-z]/.test(token);
      const hasDigit = /\d/.test(token);
      const isHexLike = /^[A-Fa-f0-9]+$/.test(token);
      return (hasAlpha && hasDigit) || isHexLike;
    });
}

function isUsablePendingImportSearchSeed(
  value: string | null | undefined,
): boolean {
  const trimmed = value?.trim() ?? "";
  if (!trimmed) {
    return false;
  }

  if (GENERIC_PENDING_IMPORT_QUERY_SEEDS.has(trimmed.toLowerCase())) {
    return false;
  }

  return !isObfuscatedPendingImportSeed(trimmed);
}

function summarizePendingImport(item: PendingImportItem, t: Translate): string {
  const reasonKey = `pendingImports.reason.${item.reason}` as const;
  const reasonLabel = t(reasonKey);
  // Unknown reason codes fall through the dictionary unchanged; keep showing
  // the raw code for those rather than the lookup key.
  const parts = [reasonLabel === reasonKey ? item.reason : reasonLabel];

  if (item.query.trim()) {
    parts.push(item.query.trim());
  }

  if (typeof item.yearHint === "number") {
    parts.push(String(item.yearHint));
  }

  return parts.join(" • ");
}

function buildPendingImportResolveTitleInput(
  item: PendingImportItem,
  result: MetadataSearchResult,
): PendingImportResolveTitleInput {
  const title: PendingImportResolveTitleInput = {
    name: result.name.trim() || item.displayName.trim(),
    facet: item.facet,
    libraryId: item.libraryId,
    monitored: false,
    tags: [],
    externalIds: metadataResultExternalIds(result, item.facet),
    smgId: result.smgId ?? undefined,
    tvdbId: result.tvdbId.trim() || undefined,
    tmdbId: result.tmdbId ?? undefined,
    imdbId: result.imdbId?.trim() || undefined,
  };

  if (typeof result.year === "number") title.year = result.year;
  if (result.overview) title.overview = result.overview;
  if (result.sortTitle) title.sortTitle = result.sortTitle;
  if (result.slug) title.slug = result.slug;
  if (typeof result.runtimeMinutes === "number")
    title.runtimeMinutes = result.runtimeMinutes;
  if (result.language) title.language = result.language;
  if (result.status) title.contentStatus = result.status;

  return title;
}

function viewForPendingImportFacet(
  facet: PendingImportItem["facet"],
): Extract<ViewId, "movies" | "series" | "anime"> {
  switch (facet) {
    case "MOVIE":
      return "movies";
    case "SERIES":
      return "series";
    case "ANIME":
      return "anime";
  }
}

function pendingImportKnownTitleHref(item: PendingImportItem): string | null {
  const titleId = item.titleId?.trim();
  if (!titleId) {
    return null;
  }

  const titleSlug = item.titleSlug?.trim() || null;
  const librarySlug = item.librarySlug?.trim() || null;
  const path = buildOverviewDetailPath(
    viewForPendingImportFacet(item.facet),
    librarySlug,
    titleSlug,
  );
  if (titleSlug && librarySlug) {
    return path;
  }

  const params = new URLSearchParams({ id: titleId });
  return `${path}?${params.toString()}`;
}

function pendingImportKnownTitleLabel(item: PendingImportItem): string {
  return item.titleName?.trim() || item.titleId?.trim() || "";
}

function formatBindingEpisodeKey(
  episode: PendingImportBindingEpisode,
  t: Translate,
): string | null {
  const season = episode.seasonNumber?.trim();
  const episodeNumber = episode.episodeNumber?.trim();
  if (season && episodeNumber) {
    return `S${season.padStart(2, "0")}E${episodeNumber.padStart(2, "0")}`;
  }
  if (episodeNumber) {
    return t("pendingImports.episodeNumberLabel", { number: episodeNumber });
  }
  return null;
}

function formatBindingEpisodeLabel(
  episode: PendingImportBindingEpisode,
  t: Translate,
): string {
  return episode.episodeLabel?.trim() || episodeTitleOrTba(episode.title, t);
}

function formatBindingEpisodeDisplay(
  episode: PendingImportBindingEpisode,
  t: Translate,
) {
  const key = formatBindingEpisodeKey(episode, t);
  const label = formatBindingEpisodeLabel(episode, t);
  return {
    key,
    label,
    showSeparateLabel: Boolean(key && label !== key),
  };
}

function bindingSeasonKeyForEpisode(
  episode: PendingImportBindingEpisode,
): string {
  return episode.seasonNumber?.trim() || "specials";
}

function bindingSeasonKeysForSelection(
  episodes: PendingImportBindingEpisode[],
  selectedEpisodeIds: string[],
): string[] {
  if (selectedEpisodeIds.length === 0) {
    return [];
  }

  const selectedIds = new Set(selectedEpisodeIds);
  const expandedKeys = new Set<string>();
  for (const episode of episodes) {
    if (selectedIds.has(episode.id)) {
      expandedKeys.add(bindingSeasonKeyForEpisode(episode));
    }
  }
  return Array.from(expandedKeys);
}

function groupBindingEpisodes(episodes: PendingImportBindingEpisode[]) {
  const groups = new Map<string, PendingImportBindingEpisode[]>();
  for (const episode of episodes) {
    const key = bindingSeasonKeyForEpisode(episode);
    const group = groups.get(key);
    if (group) {
      group.push(episode);
    } else {
      groups.set(key, [episode]);
    }
  }

  for (const group of groups.values()) {
    group.sort((left, right) => {
      const leftNumber = Number.parseInt(
        left.episodeNumber?.replace(/\D/g, "") || "0",
        10,
      );
      const rightNumber = Number.parseInt(
        right.episodeNumber?.replace(/\D/g, "") || "0",
        10,
      );
      return leftNumber - rightNumber;
    });
  }

  return Array.from(groups.entries()).sort(([left], [right]) => {
    if (left === "specials") return 1;
    if (right === "specials") return -1;
    return Number.parseInt(left, 10) - Number.parseInt(right, 10);
  });
}

export const PendingImportsContainer = React.memo(
  function PendingImportsContainer({
    view,
    onNavigateBackToOverview,
  }: PendingImportsContainerProps) {
    const client = useClient();
    const [searchParams, setSearchParams] = useSearchParams();
    const setGlobalStatus = useGlobalStatus();
    const t = useTranslate();
    const facet = facetForView(view);
    const { dismissFacetReviewToasts } = useLibraryScanProgress();
    const facetId = facet?.id;

    React.useEffect(() => {
      if (facetId) {
        dismissFacetReviewToasts(facetId);
      }
    }, [dismissFacetReviewToasts, facetId]);

    const [pendingConnection, setPendingConnection] =
      React.useState<PendingImportConnection>({
        totalCount: 0,
        items: [],
      });
    const [ignoredConnection, setIgnoredConnection] =
      React.useState<PendingImportConnection>({
        totalCount: 0,
        items: [],
      });
    const [pendingOffset, setPendingOffset] = React.useState(0);
    const [ignoredOffset, setIgnoredOffset] = React.useState(0);
    const [pendingLoading, setPendingLoading] = React.useState(false);
    const [ignoredLoading, setIgnoredLoading] = React.useState(false);
    const [pendingLoaded, setPendingLoaded] = React.useState(false);
    const [ignoredLoaded, setIgnoredLoaded] = React.useState(false);
    const [libraries, setLibraries] = React.useState<LibraryRecord[]>([]);
    const [librariesLoading, setLibrariesLoading] = React.useState(false);
    const [selectedLibraryIds, setSelectedLibraryIds] = React.useState<
      string[]
    >([]);
    const [pendingError, setPendingError] = React.useState<string | null>(null);
    const [ignoredError, setIgnoredError] = React.useState<string | null>(null);
    const [ignoredOpen, setIgnoredOpen] = React.useState(false);
    const [activeItemRef, setActiveItemRef] = React.useState<{
      id: string;
      status: PendingImportStatus;
    } | null>(null);
    const [searchQuery, setSearchQuery] = React.useState("");
    const [searchYear, setSearchYear] = React.useState<number | null>(null);
    const [searchResults, setSearchResults] = React.useState<
      MetadataSearchResult[]
    >([]);
    const [searchError, setSearchError] = React.useState<string | null>(null);
    const [searching, setSearching] = React.useState(false);
    const [bindingPreview, setBindingPreview] =
      React.useState<PendingImportBindingPreview | null>(null);
    const [bindingLoading, setBindingLoading] = React.useState(false);
    const [bindingError, setBindingError] = React.useState<string | null>(null);
    const [selectedEpisodeIds, setSelectedEpisodeIds] = React.useState<
      string[]
    >([]);
    const [expandedBindingSeasonKeys, setExpandedBindingSeasonKeys] =
      React.useState<string[]>([]);
    const [resolvingItemId, setResolvingItemId] = React.useState<string | null>(
      null,
    );
    const [ignoringItemId, setIgnoringItemId] = React.useState<string | null>(
      null,
    );
    const [ignoreTargetItems, setIgnoreTargetItems] = React.useState<
      PendingImportItem[]
    >([]);
    const [selectedImports, setSelectedImports] = React.useState<
      PendingImportItem[]
    >([]);
    const selectedImportIds = selectedImports.map((item) => item.id);
    const selectedConflicts = React.useMemo(
      () => resolvablePendingImportSelection(selectedImports),
      [selectedImports],
    );
    const selectedConflictIds = selectedConflicts.map((item) => item.id);
    const [conflictDialog, setConflictDialog] = React.useState<{
      ids: string[];
      policy: ConflictPolicy;
    } | null>(null);
    const [conflictTask, setConflictTask] = React.useState<ConflictTask | null>(
      () => {
        const jobRunId = searchParams.get("conflictTask");
        return jobRunId
          ? {
              jobRunId,
              totalCount: 0,
              settledCount: 0,
              failedCount: 0,
              operationIds: [],
              completed: false,
            }
          : null;
      },
    );
    const selectionBusy =
      pendingLoading ||
      Boolean(ignoringItemId || resolvingItemId) ||
      bindingLoading ||
      (conflictTask !== null && !conflictTask.completed);
    const toggleSelection = React.useCallback(
      (item: PendingImportItem, checked: boolean) => {
        setSelectedImports((current) =>
          togglePendingImportSelection(current, [item], checked),
        );
      },
      [],
    );
    const openConflict = React.useCallback(
      (item: PendingImportItem, policy: ConflictPolicy) => {
        setConflictDialog({ ids: [item.id], policy });
      },
      [],
    );
    const [assignItem, setAssignItem] =
      React.useState<PendingImportItem | null>(null);
    const [assignEpisodes, setAssignEpisodes] = React.useState<
      EpisodeTargetEpisode[] | null
    >(null);
    const [assignSuggestedEpisodeIds, setAssignSuggestedEpisodeIds] =
      React.useState<string[]>([]);
    const [assignLoadError, setAssignLoadError] = React.useState<string | null>(
      null,
    );
    const assignRequestRef = React.useRef(0);
    const inFlightPendingImportActionsRef = React.useRef<Set<string>>(
      new Set(),
    );
    const libraryNameById = React.useMemo(
      () => new Map(libraries.map((library) => [library.id, library.name])),
      [libraries],
    );
    const librarySlugById = React.useMemo(
      () => new Map(libraries.map((library) => [library.id, library.slug])),
      [libraries],
    );

    React.useEffect(() => {
      let cancelled = false;
      setLibrariesLoading(true);
      void client
        .query(
          librariesQuery,
          {
            facet: pendingImportFacetValueForView(view),
            permission: "RESOLVE_IMPORTS",
          },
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
        .catch((error) => {
          if (!cancelled) {
            setGlobalStatus(
              userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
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
    }, [client, setGlobalStatus, t, view]);

    const clearActiveItem = React.useCallback(() => {
      setActiveItemRef(null);
      setSearchQuery("");
      setSearchYear(null);
      setSearchResults([]);
      setSearchError(null);
      setSearching(false);
      setBindingPreview(null);
      setBindingLoading(false);
      setBindingError(null);
      setSelectedEpisodeIds([]);
      setExpandedBindingSeasonKeys([]);
      setIgnoreTargetItems([]);
    }, []);

    const activeItem = React.useMemo(() => {
      if (!activeItemRef) {
        return null;
      }

      const items =
        activeItemRef.status === "IGNORED"
          ? ignoredConnection.items
          : pendingConnection.items;
      return items.find((item) => item.id === activeItemRef.id) ?? null;
    }, [activeItemRef, ignoredConnection.items, pendingConnection.items]);
    const pendingHasPrevPage = pendingOffset > 0;
    const pendingHasNextPage =
      pendingOffset + PAGE_SIZE < pendingConnection.totalCount;
    const pendingPageStart =
      pendingConnection.totalCount === 0 ? 0 : pendingOffset + 1;
    const pendingPageEnd = Math.min(
      pendingOffset + PAGE_SIZE,
      pendingConnection.totalCount,
    );
    const ignoredHasPrevPage = ignoredOffset > 0;
    const ignoredHasNextPage =
      ignoredOffset + PAGE_SIZE < ignoredConnection.totalCount;
    const ignoredPageStart =
      ignoredConnection.totalCount === 0 ? 0 : ignoredOffset + 1;
    const ignoredPageEnd = Math.min(
      ignoredOffset + PAGE_SIZE,
      ignoredConnection.totalCount,
    );

    const fetchPendingImportsPage = React.useCallback(
      async (
        status: PendingImportStatus,
        pageOffset: number,
        pageSize: number = PAGE_SIZE,
      ): Promise<PendingImportConnection> => {
        const { data, error: queryError } = await client
          .query(pendingImportsQuery, {
            facet: pendingImportFacetValueForView(view),
            libraryIds: selectedLibraryIdsToQueryValue(selectedLibraryIds),
            status,
            limit: pageSize,
            offset: pageOffset,
          })
          .toPromise();
        if (queryError) {
          throw queryError;
        }

        const connection = (data?.pendingImports ?? {
          totalCount: 0,
          items: [],
        }) as PendingImportConnection;
        return {
          ...connection,
          items: connection.items.map((item) => ({
            ...item,
            librarySlug:
              item.librarySlug ?? librarySlugById.get(item.libraryId) ?? null,
          })),
        };
      },
      [client, librarySlugById, selectedLibraryIds, view],
    );

    const refresh = React.useCallback(
      async (
        status: PendingImportStatus,
        pageOffset: number,
      ): Promise<PendingImportConnection | null> => {
        const setLoading =
          status === "IGNORED" ? setIgnoredLoading : setPendingLoading;
        const setLoaded =
          status === "IGNORED" ? setIgnoredLoaded : setPendingLoaded;
        const setError =
          status === "IGNORED" ? setIgnoredError : setPendingError;
        const setOffset =
          status === "IGNORED" ? setIgnoredOffset : setPendingOffset;
        const setConnection =
          status === "IGNORED" ? setIgnoredConnection : setPendingConnection;

        setLoading(true);
        setError(null);

        try {
          let nextOffset = Math.max(0, pageOffset);
          let nextConnection = await fetchPendingImportsPage(
            status,
            nextOffset,
          );

          if (
            nextConnection.totalCount > 0 &&
            nextOffset >= nextConnection.totalCount
          ) {
            nextOffset = Math.max(
              0,
              Math.floor((nextConnection.totalCount - 1) / PAGE_SIZE) *
                PAGE_SIZE,
            );
            nextConnection = await fetchPendingImportsPage(status, nextOffset);
          }

          setOffset(nextOffset);
          setConnection(nextConnection);
          const refreshedItems = new Map(
            nextConnection.items.map((item) => [item.id, item]),
          );
          setSelectedImports((current) =>
            status === "IGNORED"
              ? current.filter((item) => !refreshedItems.has(item.id))
              : current.map((item) => refreshedItems.get(item.id) ?? item),
          );
          return nextConnection;
        } catch (err) {
          setError(
            userFacingGraphQlErrorMessage(
              err,
              t("pendingImports.loadFailed"),
              t,
            ),
          );
          return null;
        } finally {
          setLoading(false);
          setLoaded(true);
        }
      },
      [fetchPendingImportsPage, t],
    );

    const refreshAll = React.useCallback(async () => {
      await Promise.all([
        refresh("PENDING", pendingOffset),
        refresh("IGNORED", ignoredOffset),
      ]);
    }, [ignoredOffset, pendingOffset, refresh]);

    const [selectingAll, setSelectingAll] = React.useState(false);
    // Bumped whenever the library filter or view changes. A select-all that
    // started under an older filter drops its results instead of selecting
    // items the operator no longer sees.
    const filterGenerationRef = React.useRef(0);
    const selectAllPending = React.useCallback(async () => {
      const generation = filterGenerationRef.current;
      setSelectingAll(true);
      setPendingError(null);
      try {
        const everything = new Map<string, PendingImportItem>();
        let offset = 0;
        for (;;) {
          const page = await fetchPendingImportsPage(
            "PENDING",
            offset,
            SELECT_ALL_PAGE_SIZE,
          );
          if (filterGenerationRef.current !== generation) return;
          for (const item of page.items) everything.set(item.id, item);
          offset += page.items.length;
          if (page.items.length === 0 || offset >= page.totalCount) break;
        }
        if (filterGenerationRef.current !== generation) return;
        setSelectedImports([...everything.values()]);
      } catch (err) {
        if (filterGenerationRef.current !== generation) return;
        setPendingError(
          userFacingGraphQlErrorMessage(err, t("pendingImports.loadFailed"), t),
        );
      } finally {
        setSelectingAll(false);
      }
    }, [fetchPendingImportsPage, t]);

    React.useEffect(() => {
      void refresh("PENDING", pendingOffset);
    }, [pendingOffset, refresh]);

    React.useEffect(() => {
      void refresh("IGNORED", ignoredOffset);
    }, [ignoredOffset, refresh]);

    React.useEffect(() => {
      filterGenerationRef.current += 1;
      setPendingOffset(0);
      setIgnoredOffset(0);
      setPendingLoaded(false);
      setIgnoredLoaded(false);
      setIgnoredOpen(false);
      setSelectedImports([]);
      setConflictDialog(null);
      clearActiveItem();
    }, [clearActiveItem, selectedLibraryIds, view]);

    React.useEffect(() => {
      if (
        !pendingLoaded ||
        !ignoredLoaded ||
        pendingLoading ||
        ignoredLoading ||
        pendingError ||
        ignoredError
      ) {
        return;
      }

      if (
        pendingConnection.totalCount > 0 ||
        ignoredConnection.totalCount > 0
      ) {
        return;
      }

      onNavigateBackToOverview();
    }, [
      ignoredConnection.totalCount,
      ignoredError,
      ignoredLoaded,
      ignoredLoading,
      onNavigateBackToOverview,
      pendingConnection.totalCount,
      pendingError,
      pendingLoaded,
      pendingLoading,
    ]);

    React.useEffect(() => {
      if (!activeItemRef) {
        setSearchResults([]);
        setSearchError(null);
        setSearching(false);
        return;
      }

      if (!searchQuery.trim()) {
        setSearchResults([]);
        setSearchError(null);
        setSearching(false);
        return;
      }

      const abortController = new AbortController();
      const abortableFetch = makeAbortableFetch(abortController.signal);
      let active = true;
      const timeoutId = window.setTimeout(() => {
        setSearching(true);
        client
          .query(
            pendingImportTitleSearchQuery,
            {
              pendingImportId: activeItemRef.id,
              query: searchQuery.trim(),
              limit: 8,
              year: searchYear,
            },
            { fetch: abortableFetch },
          )
          .toPromise()
          .then(({ data, error: queryError }) => {
            if (queryError) {
              throw queryError;
            }
            if (!active) {
              return;
            }
            const items = (data?.pendingImportTitleSearch ??
              []) as MetadataSearchResult[];
            setSearchResults(items);
            setSearchError(null);
          })
          .catch((err: unknown) => {
            if (!active || isAbortError(err)) {
              return;
            }
            const message = userFacingGraphQlErrorMessage(
              err,
              t("pendingImports.searchFailed"),
              t,
            );
            setSearchResults([]);
            // Surfaced inline on the card too: a failed request must not read as
            // "no metadata matches found".
            setSearchError(message);
            setGlobalStatus(message, { level: "ERROR" });
          })
          .finally(() => {
            if (active) {
              setSearching(false);
            }
          });
      }, 220);

      return () => {
        active = false;
        window.clearTimeout(timeoutId);
        abortController.abort();
      };
    }, [activeItemRef, client, searchQuery, searchYear, setGlobalStatus, t]);

    React.useEffect(() => {
      if (!activeItemRef) {
        return;
      }

      const items =
        activeItemRef.status === "IGNORED"
          ? ignoredConnection.items
          : pendingConnection.items;

      if (items.some((item) => item.id === activeItemRef.id)) {
        return;
      }

      clearActiveItem();
    }, [
      activeItemRef,
      clearActiveItem,
      ignoredConnection.items,
      pendingConnection.items,
    ]);

    const handleOpenSearch = React.useCallback(
      (item: PendingImportItem) => {
        setActiveItemRef({ id: item.id, status: item.status });
        setSearchResults([]);
        setSearchError(null);
        // Seed the visible year filter from the scan's hint; the user can widen the
        // search by clearing it.
        setSearchYear(typeof item.yearHint === "number" ? item.yearHint : null);
        setBindingPreview(null);
        setBindingError(null);
        setSelectedEpisodeIds([]);
        setExpandedBindingSeasonKeys([]);

        if (item.titleId && !canFixConflictMatch(item)) {
          setSearchQuery("");
          setBindingLoading(true);
          void client
            .query(pendingImportBindingPreviewQuery, {
              pendingImportId: item.id,
            })
            .toPromise()
            .then(({ data, error }) => {
              if (error) throw error;
              const preview = data?.pendingImportBindingPreview as
                PendingImportBindingPreview | undefined;
              const bindingPreview = preview ?? null;
              const suggestedEpisodeIds =
                bindingPreview?.file.suggestedEpisodeIds ?? [];
              setBindingPreview(bindingPreview);
              setSelectedEpisodeIds(suggestedEpisodeIds);
              setExpandedBindingSeasonKeys(
                bindingSeasonKeysForSelection(
                  bindingPreview?.availableEpisodes ?? [],
                  suggestedEpisodeIds,
                ),
              );
            })
            .catch((err: unknown) => {
              const message = userFacingGraphQlErrorMessage(
                err,
                t("pendingImports.bindPreviewLoadFailed"),
                t,
              );
              setBindingError(message);
              setGlobalStatus(message, { level: "ERROR" });
            })
            .finally(() => setBindingLoading(false));
          return;
        }

        const seedQuery = isUsablePendingImportSearchSeed(item.query)
          ? item.query.trim()
          : folderSearchSeedFromPath(item.folderPath) ||
            item.displayName.trim();
        setSearchQuery(seedQuery);
      },
      [client, setGlobalStatus, t],
    );

    const handleRequestIgnore = React.useCallback((item: PendingImportItem) => {
      if (item.status !== "PENDING") {
        return;
      }
      if (inFlightPendingImportActionsRef.current.has(item.id)) {
        return;
      }

      setIgnoreTargetItems([item]);
    }, []);

    const applyMatchedTitle = React.useCallback(
      (item: PendingImportItem, title: ResolvePendingImportResult["title"]) => {
        setSelectedImports((current) =>
          current.filter((selected) => selected.id !== item.id),
        );
        if (item.facet === "MOVIE") {
          const removeMatchedItem = (
            current: PendingImportConnection,
          ): PendingImportConnection => {
            if (!current.items.some((candidate) => candidate.id === item.id)) {
              return current;
            }
            return {
              totalCount: Math.max(0, current.totalCount - 1),
              items: current.items.filter(
                (candidate) => candidate.id !== item.id,
              ),
            };
          };
          setPendingConnection(removeMatchedItem);
          setIgnoredConnection(removeMatchedItem);
          return;
        }

        const resolvedItem: PendingImportItem = {
          ...item,
          status: "PENDING",
          titleId: title.id,
          titleName: title.name,
          titleSlug: title.slug ?? item.titleSlug ?? null,
          librarySlug:
            item.librarySlug ?? librarySlugById.get(item.libraryId) ?? null,
        };

        setPendingConnection((current) => {
          const existingIndex = current.items.findIndex(
            (candidate) => candidate.id === item.id,
          );
          if (existingIndex >= 0) {
            return {
              ...current,
              items: current.items.map((candidate, index) =>
                index === existingIndex ? resolvedItem : candidate,
              ),
            };
          }

          if (item.status !== "IGNORED") {
            return current;
          }

          return {
            totalCount: current.totalCount + 1,
            items: [resolvedItem, ...current.items].slice(0, PAGE_SIZE),
          };
        });

        if (item.status === "IGNORED") {
          setIgnoredConnection((current) => ({
            totalCount: Math.max(0, current.totalCount - 1),
            items: current.items.filter(
              (candidate) => candidate.id !== item.id,
            ),
          }));
        }
      },
      [librarySlugById],
    );

    const handleResolve = React.useCallback(
      async (
        selectedResult: MetadataSearchResult,
        options?: { attachToExistingTitle?: boolean },
      ) => {
        if (!activeItem) {
          return;
        }

        const attachToExistingTitle = options?.attachToExistingTitle ?? false;

        const itemId = activeItem.id;
        if (inFlightPendingImportActionsRef.current.has(itemId)) {
          return;
        }
        inFlightPendingImportActionsRef.current.add(itemId);

        setResolvingItemId(itemId);
        try {
          const { data, error: mutationError } = await client
            .mutation(resolvePendingImportMutation, {
              input: {
                pendingImportId: itemId,
                title: buildPendingImportResolveTitleInput(
                  activeItem,
                  selectedResult,
                ),
                attachToExistingTitle,
              },
            })
            .toPromise();
          if (mutationError) {
            throw mutationError;
          }

          const mutationResult = data?.resolvePendingImport as
            ResolvePendingImportResult | undefined;
          dispatchNavigationBadgesRefresh();
          if (mutationResult?.title) {
            applyMatchedTitle(activeItem, mutationResult.title);
          }

          setGlobalStatus(
            t(
              attachToExistingTitle
                ? "pendingImports.attachSuccess"
                : "pendingImports.resolveSuccess",
              {
                name:
                  mutationResult?.title?.name?.trim() || activeItem.displayName,
              },
            ),
          );
          clearActiveItem();
        } catch (err) {
          setGlobalStatus(
            userFacingGraphQlErrorMessage(
              err,
              t("pendingImports.resolveFailed"),
              t,
            ),
            { level: "ERROR" },
          );
        } finally {
          inFlightPendingImportActionsRef.current.delete(itemId);
          setResolvingItemId((current) =>
            current === itemId ? null : current,
          );
        }
      },
      [
        activeItem,
        applyMatchedTitle,
        clearActiveItem,
        client,
        setGlobalStatus,
        t,
      ],
    );

    const handleBind = React.useCallback(async () => {
      if (!activeItem) {
        return;
      }
      if (selectedEpisodeIds.length === 0) {
        setGlobalStatus(t("pendingImports.selectAtLeastOneEpisode"));
        return;
      }

      const itemId = activeItem.id;
      if (inFlightPendingImportActionsRef.current.has(itemId)) {
        return;
      }
      inFlightPendingImportActionsRef.current.add(itemId);

      setResolvingItemId(itemId);
      try {
        const { data, error: mutationError } = await client
          .mutation(bindPendingImportMutation, {
            input: {
              pendingImportId: itemId,
              episodeIds: selectedEpisodeIds,
            },
          })
          .toPromise();
        if (mutationError) {
          throw mutationError;
        }

        const result = data?.bindPendingImport as
          ResolvePendingImportResult | undefined;
        dispatchNavigationBadgesRefresh();
        await refreshAll();
        setGlobalStatus(
          t("pendingImports.resolveSuccess", {
            name: result?.title?.name?.trim() || activeItem.displayName,
          }),
        );
        clearActiveItem();
      } catch (err) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(err, t("pendingImports.bindFailed"), t),
          { level: "ERROR" },
        );
      } finally {
        inFlightPendingImportActionsRef.current.delete(itemId);
        setResolvingItemId((current) => (current === itemId ? null : current));
      }
    }, [
      activeItem,
      clearActiveItem,
      client,
      refreshAll,
      selectedEpisodeIds,
      setGlobalStatus,
      t,
    ]);

    // An import held because its anime numbering was ambiguous gets the same
    // episode picker as a library file, and completes through the ordinary bind.
    const handleOpenAssignEpisode = React.useCallback(
      (item: PendingImportItem) => {
        const request = ++assignRequestRef.current;
        setAssignItem(item);
        setAssignEpisodes(null);
        setAssignSuggestedEpisodeIds([]);
        setAssignLoadError(null);
        void client
          .query(
            pendingImportBindingPreviewQuery,
            { pendingImportId: item.id },
            { requestPolicy: "network-only" },
          )
          .toPromise()
          .then(({ data, error }) => {
            if (error) throw error;
            if (assignRequestRef.current !== request) return;
            const preview = data?.pendingImportBindingPreview as
              PendingImportBindingPreview | undefined;
            setAssignSuggestedEpisodeIds(
              preview?.file.suggestedEpisodeIds ?? [],
            );
            setAssignEpisodes(
              (preview?.availableEpisodes ?? []).map((episode) => ({
                id: episode.id,
                seasonNumber: episode.seasonNumber ?? null,
                episodeNumber: episode.episodeNumber ?? null,
                absoluteNumber: episode.absoluteNumber ?? null,
                title: episode.title ?? null,
              })),
            );
          })
          .catch((err: unknown) => {
            if (assignRequestRef.current !== request) return;
            setAssignLoadError(
              userFacingGraphQlErrorMessage(
                err,
                t("pendingImports.bindPreviewLoadFailed"),
                t,
              ),
            );
          });
      },
      [client, t],
    );

    const handleAssignEpisodeOpenChange = React.useCallback((open: boolean) => {
      if (open) return;
      assignRequestRef.current += 1;
      setAssignItem(null);
    }, []);

    const handleConfirmAssignEpisode = React.useCallback(
      async (episodeIds: string[]): Promise<AssignEpisodeFileOutcome> => {
        const item = assignItem;
        if (!item)
          return { kind: "error", message: t("pendingImports.bindFailed") };
        if (inFlightPendingImportActionsRef.current.has(item.id)) {
          return { kind: "error", message: t("pendingImports.bindFailed") };
        }
        inFlightPendingImportActionsRef.current.add(item.id);
        setResolvingItemId(item.id);
        try {
          const { data, error: mutationError } = await client
            .mutation(bindPendingImportMutation, {
              input: { pendingImportId: item.id, episodeIds },
            })
            .toPromise();
          if (mutationError) {
            return {
              kind: "error",
              message: userFacingGraphQlErrorMessage(
                mutationError,
                t("pendingImports.bindFailed"),
                t,
              ),
            };
          }
          const result = data?.bindPendingImport as
            ResolvePendingImportResult | undefined;
          dispatchNavigationBadgesRefresh();
          await refreshAll();
          setGlobalStatus(
            t("pendingImports.resolveSuccess", {
              name: result?.title?.name?.trim() || item.displayName,
            }),
          );
          return { kind: "assigned" };
        } finally {
          inFlightPendingImportActionsRef.current.delete(item.id);
          setResolvingItemId((current) =>
            current === item.id ? null : current,
          );
        }
      },
      [assignItem, client, refreshAll, setGlobalStatus, t],
    );

    const handleChooseLibraryNumbering = React.useCallback(
      async (item: PendingImportItem, numbering: "OFFICIAL" | "COMMUNITY") => {
        if (inFlightPendingImportActionsRef.current.has(item.id)) return;
        inFlightPendingImportActionsRef.current.add(item.id);
        setResolvingItemId(item.id);
        try {
          const { data, error: mutationError } = await client
            .mutation(choosePendingImportLibraryNumberingMutation, {
              input: { pendingImportId: item.id, libraryNumbering: numbering },
            })
            .toPromise();
          if (mutationError) {
            throw mutationError;
          }
          const result = data?.choosePendingImportLibraryNumbering as
            { title?: { name?: string | null } | null } | undefined;
          dispatchNavigationBadgesRefresh();
          await refreshAll();
          setGlobalStatus(
            t("pendingImports.resolveSuccess", {
              name: result?.title?.name?.trim() || item.displayName,
            }),
          );
        } catch (err) {
          setGlobalStatus(
            userFacingGraphQlErrorMessage(
              err,
              t("pendingImports.layoutChoice.failed"),
              t,
            ),
            { level: "ERROR" },
          );
        } finally {
          inFlightPendingImportActionsRef.current.delete(item.id);
          setResolvingItemId((current) =>
            current === item.id ? null : current,
          );
        }
      },
      [client, refreshAll, setGlobalStatus, t],
    );

    const handleIgnore = React.useCallback(async () => {
      const targets = ignoreTargetItems.filter(
        (item) => item.status === "PENDING",
      );
      if (
        !targets.length ||
        targets.some((item) =>
          inFlightPendingImportActionsRef.current.has(item.id),
        )
      )
        return;
      for (const item of targets)
        inFlightPendingImportActionsRef.current.add(item.id);
      setIgnoringItemId(targets[0]!.id);
      try {
        const { ignored, failed } = await ignorePendingImportBatch(
          targets,
          async (pendingImportIds) => {
            const { data, error: mutationError } = await client
              .mutation(ignorePendingImportsMutation, { pendingImportIds })
              .toPromise();
            if (mutationError) throw mutationError;
            const payload = data?.ignorePendingImports;
            return {
              ignoredIds: (payload?.ignored ?? []).map(
                (entry: { id: string }) => entry.id,
              ),
              // Shaped like a GraphQL error so the same message helper
              // translates its reason exactly as for a single ignore.
              failed: (payload?.failed ?? []).map(
                (entry: {
                  id: string;
                  message: string;
                  code?: string | null;
                  reason?: string | null;
                }) => ({
                  id: entry.id,
                  error: {
                    graphQLErrors: [
                      {
                        message: entry.message,
                        extensions: {
                          ...(entry.code ? { code: entry.code } : {}),
                          ...(entry.reason ? { reason: entry.reason } : {}),
                        },
                      },
                    ],
                  },
                }),
              ),
            };
          },
        );
        const ignoredIds = new Set(ignored.map((item) => item.id));
        setSelectedImports((current) =>
          current.filter((item) => !ignoredIds.has(item.id)),
        );
        if (
          activeItemRef?.status === "PENDING" &&
          ignoredIds.has(activeItemRef.id)
        )
          clearActiveItem();
        setIgnoreTargetItems(failed.map(({ item }) => item));
        dispatchNavigationBadgesRefresh();
        await refreshAll();
        const summary =
          targets.length === 1 && ignored.length === 1
            ? t("pendingImports.ignoreSuccess", {
                name: targets[0]!.displayName,
              })
            : t("pendingImports.bulkIgnoreResult", {
                ignored: ignored.length,
                failed: failed.length,
              });
        const detail = failed.length
          ? userFacingGraphQlErrorMessage(
              failed[0]!.error,
              t("pendingImports.ignoreFailed"),
              t,
            )
          : "";
        setGlobalStatus(
          detail ? `${summary} ${detail}` : summary,
          failed.length ? { level: "ERROR" } : undefined,
        );
      } finally {
        for (const item of targets)
          inFlightPendingImportActionsRef.current.delete(item.id);
        setIgnoringItemId(null);
      }
    }, [
      activeItemRef,
      clearActiveItem,
      client,
      ignoreTargetItems,
      refreshAll,
      setGlobalStatus,
      t,
    ]);

    const toggleEpisodeSelection = React.useCallback(
      (episodeId: string, checked: boolean) => {
        setSelectedEpisodeIds((current) => {
          if (checked) {
            return current.includes(episodeId)
              ? current
              : [...current, episodeId];
          }
          return current.filter((value) => value !== episodeId);
        });
      },
      [],
    );

    const bindingGroups = React.useMemo(
      () => groupBindingEpisodes(bindingPreview?.availableEpisodes ?? []),
      [bindingPreview],
    );

    const renderPagination = React.useCallback(
      (
        status: PendingImportStatus,
        total: number,
        hasPrevPage: boolean,
        hasNextPage: boolean,
        pageStart: number,
        pageEnd: number,
      ) => {
        if (total <= PAGE_SIZE) {
          return null;
        }

        const setOffset =
          status === "IGNORED" ? setIgnoredOffset : setPendingOffset;
        const currentOffset =
          status === "IGNORED" ? ignoredOffset : pendingOffset;

        return (
          <div className="flex flex-col gap-2 sm:flex-row sm:items-center sm:justify-between">
            <Button
              className="w-full sm:w-auto"
              size="sm"
              variant="outline"
              disabled={!hasPrevPage}
              onClick={() => setOffset(Math.max(0, currentOffset - PAGE_SIZE))}
            >
              {t("pendingImports.prev")}
            </Button>
            <span className="text-sm text-muted-foreground">
              {t("pendingImports.pageRange", {
                start: pageStart,
                end: pageEnd,
                total,
              })}
            </span>
            <Button
              className="w-full sm:w-auto"
              size="sm"
              variant="outline"
              disabled={!hasNextPage}
              onClick={() => setOffset(currentOffset + PAGE_SIZE)}
            >
              {t("pendingImports.next")}
            </Button>
          </div>
        );
      },
      [ignoredOffset, pendingOffset, t],
    );

    const itemMenu = useItemMenu();
    const cardMenus = React.useRef(new Map<string, PendingImportMenu>());
    const registerCardMenu = React.useCallback<RegisterPendingImportMenu>(
      (pendingImportId, menu) => {
        const menus = cardMenus.current;
        menus.set(pendingImportId, menu);
        return () => {
          menus.delete(pendingImportId);
        };
      },
      [],
    );
    // What the selection bar offers, for every selected import.
    const selectionMenuEntries = (): ItemMenuEntry[] =>
      joinMenuGroups([
        selectedConflicts.length > 0
          ? [
              {
                kind: "action",
                id: "adopt-all-selected",
                label: t("pendingImports.conflict.adoptAll"),
                disabled: selectionBusy,
                onSelect: () =>
                  setConflictDialog({
                    ids: selectedConflictIds,
                    policy: "ADOPT_ALL",
                  }),
              },
              {
                kind: "action",
                id: "keep-one-selected",
                label: t("pendingImports.conflict.keepOne"),
                disabled: selectionBusy,
                onSelect: () =>
                  setConflictDialog({
                    ids: selectedConflictIds,
                    policy: "KEEP_ONE",
                  }),
              },
            ]
          : [],
        [
          {
            kind: "action",
            id: "ignore-selected",
            label: t("pendingImports.ignore"),
            tone: "danger",
            disabled: selectionBusy,
            onSelect: () => setIgnoreTargetItems([...selectedImports]),
          },
        ],
      ]);
    const menuGesture = useItemMenuGesture((ask: ItemMenuAsk) => {
      const card = ask.target.closest<HTMLElement>(PENDING_IMPORT_SELECTOR);
      const menu = cardMenus.current.get(card?.dataset.pendingImportId ?? "");
      if (!card || !menu) return;
      itemMenu.open({
        anchor: ask.anchor,
        byKeyboard: ask.byKeyboard,
        label: t("title.menuActionsFor", { name: menu.name }),
        ...menu.contents({
          selecting: selectedImports.length > 0,
          count: selectedImports.length,
          entries: selectionMenuEntries(),
        }),
        opener: card.querySelector<HTMLElement>("button"),
      });
    }, PENDING_IMPORT_MENU_ITEMS);

    const renderItems = React.useCallback(
      (items: PendingImportItem[]) => (
        <div className="space-y-4">
          {items.map((item) => {
            const isActive = activeItemRef
              ? item.id === activeItemRef.id &&
                item.status === activeItemRef.status
              : false;
            const isResolving = resolvingItemId === item.id;
            const isIgnoring = ignoringItemId !== null;
            const isBusy =
              isResolving || isIgnoring || (isActive && bindingLoading);
            const knownTitleHref = pendingImportKnownTitleHref(item);
            const knownTitleLabel = pendingImportKnownTitleLabel(item);
            const libraryLabel =
              item.libraryName ??
              libraryNameById.get(item.libraryId) ??
              item.libraryId;

            return (
              <PendingImportCard
                key={item.id}
                item={item}
                isActive={isActive}
                isResolving={isResolving}
                isBusy={isBusy}
                conflictBusy={selectionBusy}
                selected={selectedImportIds.includes(item.id)}
                onSelectedChange={toggleSelection}
                onResolveConflict={
                  facetId === "MOVIE" ? openConflict : undefined
                }
                libraryLabel={libraryLabel}
                knownTitleHref={knownTitleHref}
                knownTitleLabel={knownTitleLabel}
                summary={summarizePendingImport(item, t)}
                bindingLoading={bindingLoading}
                bindingError={bindingError}
                bindingPreview={bindingPreview}
                bindingGroups={bindingGroups}
                expandedBindingSeasonKeys={expandedBindingSeasonKeys}
                selectedEpisodeIds={selectedEpisodeIds}
                searchQuery={searchQuery}
                searchYear={searchYear}
                searchResults={searchResults}
                searchError={searchError}
                searching={searching}
                formatBindingEpisodeDisplay={(episode) =>
                  formatBindingEpisodeDisplay(episode, t)
                }
                onOpenSearch={handleOpenSearch}
                onRequestIgnore={handleRequestIgnore}
                onBind={handleBind}
                onAssignEpisode={handleOpenAssignEpisode}
                onChooseLibraryNumbering={handleChooseLibraryNumbering}
                onResolve={handleResolve}
                onToggleEpisodeSelection={toggleEpisodeSelection}
                onSetSelectedEpisodeIds={setSelectedEpisodeIds}
                onSetExpandedBindingSeasonKeys={setExpandedBindingSeasonKeys}
                onSearchQueryChange={setSearchQuery}
                onSearchYearChange={setSearchYear}
                onClearActiveItem={clearActiveItem}
                registerMenu={registerCardMenu}
              />
            );
          })}
        </div>
      ),
      [
        activeItemRef,
        facetId,
        selectedImportIds,
        toggleSelection,
        openConflict,
        selectionBusy,
        bindingError,
        bindingGroups,
        bindingLoading,
        bindingPreview,
        clearActiveItem,
        expandedBindingSeasonKeys,
        handleBind,
        handleChooseLibraryNumbering,
        handleOpenAssignEpisode,
        handleOpenSearch,
        handleRequestIgnore,
        handleResolve,
        ignoringItemId,
        libraryNameById,
        registerCardMenu,
        resolvingItemId,
        searchError,
        searchQuery,
        searchResults,
        searchYear,
        searching,
        selectedEpisodeIds,
        t,
        toggleEpisodeSelection,
      ],
    );

    return (
      <>
        {itemMenu.element}
        {conflictDialog && (
          <PendingImportConflictDialog
            pendingImportIds={conflictDialog.ids}
            initialPolicy={conflictDialog.policy}
            onClose={() => setConflictDialog(null)}
            onStarted={(task) => {
              setConflictTask(task);
              setSelectedImports([]);
              setSearchParams(
                (current) => {
                  const next = new URLSearchParams(current);
                  next.set("conflictTask", task.jobRunId);
                  return next;
                },
                { replace: true },
              );
              void refreshAll();
            }}
          />
        )}
        <div className="min-h-0 flex-1 bg-transparent">
          <div
            {...menuGesture}
            className={`mx-auto w-full max-w-[1180px] space-y-5 md:pb-12 ${PAGE_GUTTER_CLASS}`}
          >
            <div className="flex flex-wrap items-end gap-4">
              <div className="min-w-0 flex-1">
                <h1 className="text-[25px] font-bold tracking-normal text-[var(--scry-ink2)]">
                  {t("pendingImports.title")}
                </h1>
                <p className="mt-1.5 max-w-[640px] text-[13px] leading-5 text-[var(--scry-muted)]">
                  {t("pendingImports.description", {
                    facet: facet ? t(facet.navLabelKey) : view,
                  })}
                </p>
              </div>
              {!pendingLoading &&
              !pendingError &&
              pendingConnection.totalCount > 0 ? (
                <span className="inline-flex h-[30px] items-center gap-2 rounded-[9px] border border-[var(--scry-warning-border)] bg-[var(--scry-warning-bg)] px-3 text-xs font-semibold tabular-nums text-[var(--scry-warning-text)]">
                  <TriangleAlertIcon className="h-3.5 w-3.5" />
                  {pendingConnection.totalCount === 1
                    ? t("pendingImports.unresolvedCountOne")
                    : t("pendingImports.unresolvedCountOther", {
                        count: String(pendingConnection.totalCount),
                      })}
                </span>
              ) : null}
            </div>

            <div className="flex flex-wrap items-center gap-3">
              <LibraryMultiSelect
                libraries={libraries}
                selectedLibraryIds={selectedLibraryIds}
                onSelectedLibraryIdsChange={(libraryIds) => {
                  setSelectedLibraryIds(libraryIds);
                  setPendingOffset(0);
                  setIgnoredOffset(0);
                }}
                disabled={librariesLoading || libraries.length === 0}
                triggerClassName="w-full sm:w-[220px]"
              />
            </div>

            {pendingLoading || ignoredLoading ? (
              <Card>
                <CardContent className="flex items-center gap-2 py-6 text-sm text-muted-foreground">
                  <LoadingMark className="h-4 w-4" />
                  {t("pendingImports.loading")}
                </CardContent>
              </Card>
            ) : null}

            {pendingError ? (
              <Card className="border-[var(--scry-danger-border)] bg-[var(--scry-danger-bg)]">
                <CardContent className="py-4 text-sm text-[var(--scry-danger-text)]">
                  {pendingError}
                </CardContent>
              </Card>
            ) : null}

            {!pendingLoading &&
            !pendingError &&
            pendingConnection.totalCount === 0 ? (
              <Card>
                <CardContent className="py-6 text-sm text-muted-foreground">
                  {t("pendingImports.empty")}
                </CardContent>
              </Card>
            ) : null}

            {(selectedImports.length > 0 ||
              pendingConnection.items.length > 0) && (
              <div className="flex flex-wrap items-center gap-3 rounded-lg border border-border p-3 text-sm">
                <label className="flex items-center gap-2">
                  <Checkbox
                    id="pending-import-conflict-select-page"
                    size="large"
                    // Match the bar's small buttons (h-8) exactly.
                    className="size-8"
                    checked={
                      pendingConnection.totalCount > 0 &&
                      selectedImports.length >= pendingConnection.totalCount
                        ? true
                        : selectedImports.length > 0
                          ? "indeterminate"
                          : false
                    }
                    disabled={
                      selectionBusy ||
                      selectingAll ||
                      pendingConnection.totalCount === 0
                    }
                    onCheckedChange={(checked) => {
                      if (checked === true) {
                        void selectAllPending();
                      } else {
                        setSelectedImports([]);
                      }
                    }}
                  />
                  {t("pendingImports.selectAll")}
                </label>
                {selectedImports.length > 0 && (
                  <>
                    <span>
                      {t("pendingImports.conflict.selected", {
                        count: selectedImports.length,
                      })}
                    </span>
                    {selectedConflicts.length > 0 && (
                      <>
                        {selectedConflicts.length < selectedImports.length && (
                          <span className="text-muted-foreground">
                            {t("pendingImports.conflict.selectedConflicts", {
                              count: selectedConflicts.length,
                            })}
                          </span>
                        )}
                        <Button
                          id="pending-import-conflict-bulk"
                          size="sm"
                          variant="outline"
                          disabled={selectionBusy}
                          onClick={() =>
                            setConflictDialog({
                              ids: selectedConflictIds,
                              policy: "ADOPT_ALL",
                            })
                          }
                        >
                          {t("pendingImports.conflict.adoptAll")}
                        </Button>
                        <Button
                          id="pending-import-conflict-keep-one-bulk"
                          size="sm"
                          variant="outline"
                          disabled={selectionBusy}
                          onClick={() =>
                            setConflictDialog({
                              ids: selectedConflictIds,
                              policy: "KEEP_ONE",
                            })
                          }
                        >
                          {t("pendingImports.conflict.keepOne")}
                        </Button>
                      </>
                    )}
                    <Button
                      id="pending-import-ignore-selected"
                      size="sm"
                      variant="destructive"
                      disabled={selectionBusy}
                      onClick={() => setIgnoreTargetItems([...selectedImports])}
                    >
                      {t("pendingImports.ignore")}
                    </Button>
                  </>
                )}
              </div>
            )}
            {conflictTask && (
              <PendingImportConflictProgress
                key={conflictTask.jobRunId}
                initialTask={conflictTask}
                onDismiss={() => {
                  setConflictTask(null);
                  setSearchParams(
                    (current) => {
                      const next = new URLSearchParams(current);
                      next.delete("conflictTask");
                      return next;
                    },
                    { replace: true },
                  );
                }}
                onChanged={(task) => {
                  setConflictTask(task);
                  void refreshAll();
                }}
              />
            )}
            {renderItems(pendingConnection.items)}

            {renderPagination(
              "PENDING",
              pendingConnection.totalCount,
              pendingHasPrevPage,
              pendingHasNextPage,
              pendingPageStart,
              pendingPageEnd,
            )}

            {ignoredConnection.totalCount > 0 ? (
              <Card className="border-border/80 bg-card/50">
                <Collapsible open={ignoredOpen} onOpenChange={setIgnoredOpen}>
                  <CollapsibleTrigger asChild>
                    <button
                      type="button"
                      className="flex w-full items-center justify-between gap-3 px-4 py-4 text-left"
                    >
                      <div className="text-base font-semibold text-foreground">
                        {t("pendingImports.ignoredSection")}
                      </div>
                      <ChevronDown
                        className={`h-4 w-4 text-muted-foreground transition-transform ${ignoredOpen ? "rotate-180" : ""}`}
                      />
                    </button>
                  </CollapsibleTrigger>
                  <CollapsibleContent className="space-y-4 px-4 pb-4">
                    {ignoredError ? (
                      <Card className="border-[var(--scry-danger-border)] bg-[var(--scry-danger-bg)]">
                        <CardContent className="py-4 text-sm text-[var(--scry-danger-text)]">
                          {ignoredError}
                        </CardContent>
                      </Card>
                    ) : null}

                    {renderItems(ignoredConnection.items)}

                    {renderPagination(
                      "IGNORED",
                      ignoredConnection.totalCount,
                      ignoredHasPrevPage,
                      ignoredHasNextPage,
                      ignoredPageStart,
                      ignoredPageEnd,
                    )}
                  </CollapsibleContent>
                </Collapsible>
              </Card>
            ) : null}
          </div>
        </div>
        <ConfirmDialog
          open={ignoreTargetItems.length > 0}
          title={t(
            ignoreTargetItems.length === 1
              ? "pendingImports.ignoreConfirmTitle"
              : "pendingImports.bulkIgnoreConfirmTitle",
          )}
          description={t("pendingImports.bulkIgnoreConfirmDescription", {
            count: ignoreTargetItems.length,
          })}
          confirmLabel={t("pendingImports.ignore")}
          cancelLabel={t("label.cancel")}
          isBusy={ignoringItemId !== null}
          onConfirm={() => void handleIgnore()}
          onCancel={() => {
            if (!ignoringItemId) setIgnoreTargetItems([]);
          }}
        />
        <AssignEpisodeFileDialog
          open={assignItem !== null}
          onOpenChange={handleAssignEpisodeOpenChange}
          idPrefix="pending-import-assign-episode"
          fileName={assignItem?.path ?? null}
          description={t("episodeAssign.pendingDescription", {
            name: assignItem?.displayName ?? t("episodeAssign.unnamed"),
          })}
          episodes={assignEpisodes}
          loadError={assignLoadError}
          initialEpisodeIds={assignSuggestedEpisodeIds}
          requireChange={false}
          replaceSupported={false}
          onConfirm={handleConfirmAssignEpisode}
        />
      </>
    );
  },
);
