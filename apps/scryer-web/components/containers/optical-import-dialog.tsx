import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { useClient } from "urql";
import { cn } from "@/lib/utils";
import { LoadingMark } from "@/components/common/loading-mark";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import {
  useOpticalDiscMenu,
  useOpticalPreviews,
} from "@/components/containers/optical-disc-menu";
import { DiscMenuPanel } from "@/components/views/optical/disc-menu-panel";
import { OpticalImportTitles } from "@/components/views/optical/optical-import-titles";
import {
  OpticalReadAgain,
  OpticalReadFailure,
} from "@/components/views/optical/optical-read-failure";
import {
  OpticalSeriesMapping,
  type OpticalMappingEpisode,
  type OpticalSuggestionsView,
} from "@/components/views/optical/optical-series-mapping";
import { OpticalTitlePicker } from "@/components/views/optical/optical-title-picker";
import { OpticalTitlePreviews } from "@/components/views/optical/optical-title-previews";
import type { TitleRecord } from "@/lib/types";
import {
  OpticalFilmTitleList,
  OpticalReadBanner,
  OpticalTargetSummary,
} from "@/components/views/optical/optical-film-import";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  acceptOpticalReadMutation,
  confirmOpticalImportMutation,
  opticalDiscTitlesQuery,
  opticalEpisodeSuggestionsQuery,
  opticalImportChangedSubscription,
  opticalImportQuery,
  opticalImportTitleProgressQuery,
  opticalImportTitlesQuery,
  retryOpticalTitlesMutation,
  selectOpticalReaderMutation,
  startOpticalImportMutation,
  type OpticalImport,
  type OpticalImportTitle,
  type OpticalImportTitleProgress,
  type OpticalReaderKind,
} from "@/lib/graphql/optical";
import { titleEpisodeTargetsQuery } from "@/lib/graphql/queries";
import type {
  ManualDiscFolder,
  ManualDiscSelection,
} from "@/lib/utils/manual-import-video-facts";
import { useBackoffPoller } from "@/lib/hooks/use-backoff-poller";
import { useRefreshOnChange } from "@/lib/hooks/use-refresh-on-change";
import {
  discFolderTitleLabel,
  discFolderTitleName,
} from "@/lib/utils/disc-review";
import {
  type EpisodeTargetEpisode,
  episodeTargetLabel,
  episodeTargetTag,
  groupEpisodesBySeason,
  seasonGroupNumber,
} from "@/lib/utils/episode-target";
import {
  opticalErrorMessage,
  opticalReasonMessage,
  opticalRefusalFacts,
  opticalRefusalReason,
} from "@/lib/utils/optical-error-message";
import {
  OPTICAL_TITLE_PROGRESS_DELAY_MS,
  opticalCanConfirm,
  opticalTitlePercents,
  opticalTitlesCopying,
} from "@/lib/utils/optical-import-titles";
import {
  opticalAssignmentsFrom,
  opticalMappingConfirmable,
  opticalMappingRefusal,
  opticalMappingSelection,
  type OpticalEpisodeAssignments,
  type OpticalMappingRefusal,
} from "@/lib/utils/optical-mapping";
import type { TitleListing } from "@/lib/utils/optical-menu-assign";
import {
  type OpticalEpisodeSuggestion,
  type OpticalEpisodeSuggestionStatus,
  suggestedEpisodes,
} from "@/lib/utils/optical-episode-suggestions";
import {
  opticalCanReadAgain,
  opticalReaderChoosable,
} from "@/lib/utils/optical-read-failure";
import {
  opticalImportAwaitsStart,
  opticalImportMapsEpisodes,
  opticalImportCanCancel,
  opticalImportChangeConcerns,
  opticalImportFacts,
  opticalImportPresentation,
  opticalDiscReleaseMessage,
  opticalReadProgress,
} from "@/lib/utils/optical-import-status";

type ImportResult = { opticalImport?: OpticalImport | null };
type TitlesResult = {
  opticalDiscTitles?:
    | (ManualDiscFolder & { endCursor: string | null; hasNextPage: boolean })
    | null;
};
type TitlesStateResult = { opticalImportTitles?: OpticalImportTitle[] | null };
type TitleProgressResult = {
  opticalImportTitleProgress?: OpticalImportTitleProgress[] | null;
};

/** The disc titles one read of `opticalDiscTitles` asks for. */
const DISC_TITLES_PAGE = 50;
/** The most titles the server lists in one read. */
const DISC_TITLES_MAX_PAGE = 200;
type DiscTitlesPage = NonNullable<TitlesResult["opticalDiscTitles"]>;

/**
 * The disc's first `want` titles, read a page at a time, as one page: its
 * cursor and whether more follow are those of the last page read.
 */
async function readDiscTitles(
  client: ReturnType<typeof useClient>,
  importId: string,
  want: number,
): Promise<DiscTitlesPage | null> {
  let merged: DiscTitlesPage | null = null;
  let after: string | null = null;
  for (;;) {
    const remaining: number = want - (merged?.titles.length ?? 0);
    const { data, error } = await client
      .query<TitlesResult>(
        opticalDiscTitlesQuery,
        {
          importId,
          first: Math.min(Math.max(remaining, 1), DISC_TITLES_MAX_PAGE),
          after,
        },
        { requestPolicy: "network-only" },
      )
      .toPromise();
    if (error) throw error;
    const page: DiscTitlesPage | null = data?.opticalDiscTitles ?? null;
    if (!page) return merged;
    merged = merged
      ? { ...page, titles: [...merged.titles, ...page.titles] }
      : page;
    if (
      !page.hasNextPage ||
      page.titles.length === 0 ||
      merged.titles.length >= want
    ) {
      return merged;
    }
    after = page.endCursor;
  }
}

type SuggestionsResult = {
  opticalEpisodeSuggestions?: {
    status: OpticalEpisodeSuggestionStatus;
    suggestions: OpticalEpisodeSuggestion[];
    endCursor: string | null;
    hasNextPage: boolean;
  } | null;
};

/**
 * Every episode suggestion for the import's disc, read a page at a time.
 * Stops at the first page that is not `AVAILABLE`, whose status it gives.
 */
async function readEpisodeSuggestions(
  client: ReturnType<typeof useClient>,
  importId: string,
): Promise<{
  status: OpticalEpisodeSuggestionStatus;
  suggestions: OpticalEpisodeSuggestion[];
}> {
  const suggestions: OpticalEpisodeSuggestion[] = [];
  let after: string | null = null;
  for (;;) {
    const { data, error } = await client
      .query<SuggestionsResult>(
        opticalEpisodeSuggestionsQuery,
        { importId, first: DISC_TITLES_MAX_PAGE, after },
        // Never served from the page's cache: an outage is asked about
        // again. The server keeps what TheDiscDB answered.
        { requestPolicy: "network-only" },
      )
      .toPromise();
    if (error) throw error;
    const page: NonNullable<
      SuggestionsResult["opticalEpisodeSuggestions"]
    > | null = data?.opticalEpisodeSuggestions ?? null;
    if (!page) return { status: "UNAVAILABLE", suggestions: [] };
    if (page.status !== "AVAILABLE") {
      return { status: page.status, suggestions: [] };
    }
    suggestions.push(...page.suggestions);
    if (!page.hasNextPage || page.suggestions.length === 0) {
      return { status: "AVAILABLE", suggestions };
    }
    after = page.endCursor;
  }
}

type EpisodesResult = {
  title?: {
    collections: { episodes: EpisodeTargetEpisode[] | null }[];
  } | null;
};
type TargetResult = {
  title?: {
    id: string;
    name: string;
    year: number | null;
    posterUrl: string | null;
    facet: "MOVIE" | "SERIES" | "ANIME";
  } | null;
};

const targetTitleQuery = `query OpticalImportTarget($id: ID!) {
  title(id: $id) {
    id
    name
    year
    posterUrl
    facet
  }
}`;

/** Reads the import again whenever `opticalImportChanged` rings for it. */
function OpticalImportWatcher({
  importId,
  refresh,
}: {
  importId: string;
  refresh: () => Promise<void>;
}) {
  const concerns = useCallback(
    (result: unknown) => opticalImportChangeConcerns(result, importId),
    [importId],
  );
  useRefreshOnChange({
    subscription: opticalImportChangedSubscription,
    requestKey: "opticalImportChanged.opticalImport",
    refresh,
    concerns,
  });
  return null;
}

/** Reads the disc's next page of titles into the list. */
function MoreDiscTitles({
  loading,
  onLoad,
}: {
  loading: boolean;
  onLoad: () => void;
}) {
  const t = useTranslate();
  return (
    <div className="flex justify-center">
      <Button
        id="optical-import-more-titles"
        type="button"
        variant="outline"
        size="sm"
        disabled={loading}
        onClick={onLoad}
      >
        {loading ? <LoadingMark className="h-3.5 w-3.5" /> : null}
        {t("label.loadMore")}
      </Button>
    </div>
  );
}

/**
 * One optical import: where its read stands, the library title it is read
 * for, and the disc's titles: one chosen for a film, or each mapped to its
 * episodes for a series. With `startForTitleId` the read starts for that
 * title as soon as the disc is inspected.
 */
export function OpticalImportDialog({
  importId,
  startForTitleId = null,
  cancelling,
  onCancel,
  onClose,
}: {
  importId: string | null;
  startForTitleId?: string | null;
  cancelling: boolean;
  onCancel: (row: OpticalImport) => void;
  onClose: () => void;
}) {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const [row, setRow] = useState<OpticalImport | null>(null);
  const [folder, setFolder] = useState<ManualDiscFolder | null>(null);
  const [target, setTarget] = useState<TargetResult["title"]>(null);
  // The film title chosen here, once the operator has chosen; until then
  // the confirmed title, else the one the application would pick, is shown.
  const [ownSelection, setOwnSelection] = useState<{
    value: ManualDiscSelection | null;
  } | null>(null);
  const setSelection = useCallback(
    (value: ManualDiscSelection | null) => setOwnSelection({ value }),
    [],
  );
  const [importTitles, setImportTitles] = useState<OpticalImportTitle[]>([]);
  // Why the read could not be started from here, as a reason code.
  const [startRefusal, setStartRefusal] = useState<string | null>(null);
  const [confirming, setConfirming] = useState(false);
  const [retrying, setRetrying] = useState<string | null>(null);
  const [accepting, setAccepting] = useState<string | null>(null);
  const [readingAgain, setReadingAgain] = useState(false);
  const [choosingReader, setChoosingReader] = useState(false);
  const [episodes, setEpisodes] = useState<OpticalMappingEpisode[]>([]);
  // TheDiscDB's answer for the disc, asked once each time the dialog opens
  // a series import; null until asked.
  const [suggestionAnswer, setSuggestionAnswer] = useState<{
    importId: string;
    status: OpticalEpisodeSuggestionStatus | "LOADING";
    suggestions: OpticalEpisodeSuggestion[];
  } | null>(null);
  const [assignments, setAssignmentsState] =
    useState<OpticalEpisodeAssignments>(() => new Map());
  // The last confirmation's refusal, on the rows it concerns until the
  // mapping changes.
  const [mappingRefusal, setMappingRefusal] =
    useState<OpticalMappingRefusal | null>(null);
  const setAssignments = useCallback(
    (
      next:
        | OpticalEpisodeAssignments
        | ((current: OpticalEpisodeAssignments) => OpticalEpisodeAssignments),
    ) => {
      setMappingRefusal(null);
      setAssignmentsState(next);
    },
    [],
  );
  // How far each copying title has come, as a percentage by disc title.
  const [titlePercents, setTitlePercents] = useState<
    ReadonlyMap<string, number>
  >(() => new Map());
  // Whether more of the disc's titles are listed than were read.
  const [titlesPage, setTitlesPage] = useState<{
    endCursor: string | null;
    hasNextPage: boolean;
  }>({ endCursor: null, hasNextPage: false });
  const [loadingMoreTitles, setLoadingMoreTitles] = useState(false);
  // The library title chosen here for an import opened without one.
  const [pickedTitle, setPickedTitle] = useState<TitleRecord | null>(null);
  // A confirmed series mapping is opened for a change on request.
  const [changingMapping, setChangingMapping] = useState(false);
  // The picked title the operator asked to read the disc for, with "Read
  // disc"; picking a title alone starts nothing.
  const [readRequested, setReadRequested] = useState<string | null>(null);
  const startTitleId = startForTitleId ?? readRequested;

  // Each read below is numbered, and only the latest one's answer is kept:
  // the ring, a mutation's follow-up and a slow earlier read can overlap,
  // and a stale answer must not replace a newer one.
  const loadSeq = useRef(0);
  const titlesSeq = useRef(0);
  const progressSeq = useRef(0);

  const load = useCallback(
    async (id: string) => {
      const seq = ++loadSeq.current;
      try {
        const { data, error } = await client
          .query<ImportResult>(
            opticalImportQuery,
            { id },
            { requestPolicy: "network-only" },
          )
          .toPromise();
        if (seq !== loadSeq.current) return;
        if (error) throw error;
        setRow(data?.opticalImport ?? null);
      } catch (error) {
        if (seq !== loadSeq.current) return;
        setGlobalStatus(
          opticalErrorMessage(error, t, t("status.failedToLoad")),
          { level: "ERROR" },
        );
      }
    },
    [client, setGlobalStatus, t],
  );

  // Start the read for a library title. The server copies its titles
  // with the quality profile the title resolves to, its own or the one it
  // inherits. A read that failed starts again the same way. Returns
  // whether it was asked for.
  const startRead = useCallback(
    async (id: string, forTitleId: string): Promise<boolean> => {
      setStartRefusal(null);
      const { error } = await client
        .mutation(startOpticalImportMutation, {
          importId: id,
          titleId: forTitleId,
        })
        .toPromise();
      if (error) {
        // A profile that copies no disc title is said beside the start, so
        // the operator sees what to change before asking again.
        if (opticalRefusalReason(error) === "OPTICAL_NO_TRANSCODE_POLICY") {
          setStartRefusal("OPTICAL_NO_TRANSCODE_POLICY");
        } else {
          setGlobalStatus(
            opticalErrorMessage(error, t, t("status.failedToUpdate")),
            { level: "ERROR" },
          );
        }
      }
      await load(id);
      return !error;
    },
    [client, load, setGlobalStatus, t],
  );

  // Each import is started at most once from here for each title. A start
  // the operator asked for that is refused can be asked for again; one
  // the dialog was opened with is not retried on its own.
  const started = useRef(new Set<string>());
  useEffect(() => {
    if (!row || !startTitleId || !opticalImportAwaitsStart(row)) return;
    const key = `${row.id}:${startTitleId}`;
    if (started.current.has(key)) return;
    started.current.add(key);
    const asked = startForTitleId === null;
    void startRead(row.id, startTitleId).then((ok) => {
      if (ok || !asked) return;
      started.current.delete(key);
      setReadRequested(null);
    });
  }, [row, startTitleId, startForTitleId, startRead]);

  useEffect(() => {
    if (importId === null) {
      setRow(null);
      setFolder(null);
      setTarget(null);
      setOwnSelection(null);
      setImportTitles([]);
      setStartRefusal(null);
      setEpisodes([]);
      setSuggestionAnswer(null);
      setAssignments(new Map());
      setPickedTitle(null);
      setReadRequested(null);
      setChangingMapping(false);
      setTitlePercents(new Map());
      setTitlesPage({ endCursor: null, hasNextPage: false });
    }
  }, [importId, setAssignments]);

  // The confirmed titles, read with the import and again whenever
  // `opticalImportChanged` rings for it: a title's start and end ring it.
  // Their progress, kept in memory, is read on the ring too, and on a slow
  // interval only while a title copies and the tab is shown.
  const titlesTarget = row?.titleId ? row.id : null;
  const readTitleProgress = useCallback(async () => {
    if (!titlesTarget) return false;
    const seq = ++progressSeq.current;
    const { data, error } = await client
      .query<TitleProgressResult>(
        opticalImportTitleProgressQuery,
        { importId: titlesTarget },
        { requestPolicy: "network-only" },
      )
      .toPromise();
    // A later read answers for the bars.
    if (seq !== progressSeq.current) return true;
    // A failed read keeps the bars as they are until the next one.
    if (error) return true;
    const progress = data?.opticalImportTitleProgress ?? [];
    setTitlePercents(opticalTitlePercents(progress));
    return progress.length > 0;
  }, [client, titlesTarget]);
  const progressPoller = useBackoffPoller(
    OPTICAL_TITLE_PROGRESS_DELAY_MS,
    readTitleProgress,
  );
  const readImportTitles = useCallback(async () => {
    if (!titlesTarget) return;
    const seq = ++titlesSeq.current;
    const { data, error } = await client
      .query<TitlesStateResult>(
        opticalImportTitlesQuery,
        { importId: titlesTarget },
        { requestPolicy: "network-only" },
      )
      .toPromise();
    if (seq !== titlesSeq.current || error) return;
    const next = data?.opticalImportTitles ?? [];
    setImportTitles(next);
    if (opticalTitlesCopying(next)) {
      await readTitleProgress();
      progressPoller.restart();
    } else {
      progressPoller.stop();
      setTitlePercents(new Map());
    }
  }, [client, titlesTarget, readTitleProgress, progressPoller]);
  useEffect(() => {
    if (!titlesTarget) {
      setImportTitles([]);
      setTitlePercents(new Map());
      progressPoller.stop();
      return;
    }
    void readImportTitles();
  }, [titlesTarget, readImportTitles, progressPoller]);
  const refreshImport = useCallback(async () => {
    if (!importId) return;
    await load(importId);
    await readImportTitles();
  }, [importId, load, readImportTitles]);

  // The disc's titles come from its navigation files, which an inspection
  // reads once; the read replaces them once it is ready.
  const titlesKnown =
    row !== null &&
    row.readPhase !== "NAVIGATING" &&
    row.readPhase !== "NAVIGATION_FAILED";
  const titlesImportId = titlesKnown ? row.id : null;
  const titlesFromRead = row?.readPhase === "READY";
  // The server lists a film's titles or a series' by the import's library
  // title, so the list is read again when the import is linked to one.
  const listedFor = `${row?.titleId ?? ""}:${row?.titleFacet ?? ""}`;
  // Each listing of the disc's titles is a generation: when the read
  // replaces the inspection's titles the list starts again, and a page
  // asked for in the old one is dropped instead of appended.
  const titlesGeneration = useRef(0);
  // What the titles on screen were listed for.
  const shownFor = useRef<string | null>(null);
  // How many titles were listed, so a new listing reads as many again and
  // titles loaded with "Load more" stay listed.
  const listedTitles = useRef<{ importId: string | null; count: number }>({
    importId: null,
    count: 0,
  });
  useEffect(() => {
    if (folder && titlesImportId) {
      listedTitles.current = {
        importId: titlesImportId,
        count: folder.titles.length,
      };
    }
  }, [folder, titlesImportId]);
  useEffect(() => {
    if (!titlesImportId) return;
    const generation = ++titlesGeneration.current;
    // A film's list is never shown for a series, nor the other way round:
    // the old one goes at once, not when the new one arrives.
    const key = `${titlesImportId}:${listedFor}`;
    if (shownFor.current !== null && shownFor.current !== key) setFolder(null);
    shownFor.current = key;
    const want =
      listedTitles.current.importId === titlesImportId
        ? Math.max(DISC_TITLES_PAGE, listedTitles.current.count)
        : DISC_TITLES_PAGE;
    void readDiscTitles(client, titlesImportId, want)
      .then((page) => {
        if (generation !== titlesGeneration.current) return;
        setFolder(page);
        // With every title listed, episodes held by a title the disc no
        // longer lists are dropped; otherwise they hold the confirmation
        // until their title is listed again.
        if (page && !page.hasNextPage) {
          const listed = new Set(page.titles.map((title) => title.id));
          setAssignmentsState((current) =>
            [...current.keys()].every((id) => listed.has(id))
              ? current
              : new Map([...current].filter(([id]) => listed.has(id))),
          );
        }
        setTitlesPage({
          endCursor: page?.endCursor ?? null,
          hasNextPage: page?.hasNextPage ?? false,
        });
      })
      .catch((error: unknown) => {
        if (generation !== titlesGeneration.current) return;
        setGlobalStatus(
          opticalErrorMessage(error, t, t("status.failedToLoad")),
          { level: "ERROR" },
        );
      });
    // listedFor names what the listing is for; a change reads it again.
  }, [client, titlesImportId, titlesFromRead, listedFor, setGlobalStatus, t]);

  // The disc's next titles, after those already listed.
  const loadMoreTitles = async () => {
    if (!titlesImportId || !titlesPage.hasNextPage) return;
    const generation = titlesGeneration.current;
    setLoadingMoreTitles(true);
    try {
      const { data, error } = await client
        .query<TitlesResult>(
          opticalDiscTitlesQuery,
          {
            importId: titlesImportId,
            first: DISC_TITLES_PAGE,
            after: titlesPage.endCursor,
          },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      // The list started again meanwhile: this page belongs to the old one.
      if (generation !== titlesGeneration.current) return;
      if (error) throw error;
      const page = data?.opticalDiscTitles ?? null;
      if (!page) return;
      setFolder((current) =>
        current
          ? {
              ...current,
              titles: [
                ...current.titles,
                ...page.titles.filter(
                  (title) =>
                    !current.titles.some((each) => each.id === title.id),
                ),
              ],
            }
          : page,
      );
      setTitlesPage({
        endCursor: page.endCursor ?? null,
        hasNextPage: page.hasNextPage ?? false,
      });
    } catch (error) {
      setGlobalStatus(opticalErrorMessage(error, t, t("status.failedToLoad")), {
        level: "ERROR",
      });
    } finally {
      setLoadingMoreTitles(false);
    }
  };

  // A title a menu button leads to that the list leaves out, as a short
  // one: listed once asked for, whatever its length. Says how asking ended,
  // so a menu click links the title only once it is listed.
  const listTitle = async (discTitleId: string): Promise<TitleListing> => {
    if (!titlesImportId) return "FAILED";
    const generation = titlesGeneration.current;
    try {
      const { data, error } = await client
        .query<TitlesResult>(
          opticalDiscTitlesQuery,
          { importId: titlesImportId, ids: [discTitleId] },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (generation !== titlesGeneration.current) return "STALE";
      if (error) throw error;
      const found = data?.opticalDiscTitles?.titles ?? [];
      if (!found.some((title) => title.id === discTitleId)) {
        return "NOT_ON_DISC";
      }
      setFolder((current) =>
        current
          ? {
              ...current,
              titles: [
                ...current.titles,
                ...found.filter(
                  (title) =>
                    !current.titles.some((each) => each.id === title.id),
                ),
              ],
            }
          : current,
      );
      return "LISTED";
    } catch (error) {
      if (generation !== titlesGeneration.current) return "STALE";
      setGlobalStatus(opticalErrorMessage(error, t, t("status.failedToLoad")), {
        level: "ERROR",
      });
      return "FAILED";
    }
  };

  const titleId = row?.titleId ?? null;
  // The library title the import is for: its own once linked, else the one
  // the dialog was opened for or the operator asked to read the disc for.
  const targetId = titleId ?? startTitleId;
  useEffect(() => {
    if (!targetId) {
      setTarget(null);
      return;
    }
    let current = true;
    void client
      .query<TargetResult>(targetTitleQuery, { id: targetId })
      .toPromise()
      .then(({ data }) => {
        if (current) setTarget(data?.title ?? null);
      });
    return () => {
      current = false;
    };
  }, [client, targetId]);

  // A series' episodes, to map the disc's titles to; never matched by
  // runtime, only chosen by the operator. Before the import is linked, or
  // when its start was refused, the title it is for says which flow shows.
  const mapsEpisodes = opticalImportMapsEpisodes(
    row?.titleFacet ?? (target && target.id === targetId ? target.facet : null),
  );
  const episodesFor = mapsEpisodes ? titleId : null;
  useEffect(() => {
    if (!episodesFor) {
      setEpisodes([]);
      return;
    }
    let current = true;
    void client
      .query<EpisodesResult>(
        titleEpisodeTargetsQuery,
        { id: episodesFor },
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then(({ data, error }) => {
        if (!current) return;
        if (error) {
          setGlobalStatus(
            opticalErrorMessage(error, t, t("status.failedToLoad")),
            { level: "ERROR" },
          );
          return;
        }
        const all = (data?.title?.collections ?? []).flatMap(
          (collection) => collection.episodes ?? [],
        );
        setEpisodes(
          [...groupEpisodesBySeason(all)].flatMap(([season, group]) =>
            group.map((episode) => ({
              id: episode.id,
              label: episodeTargetLabel(episode, t),
              tag: episodeTargetTag(episode),
              season: t("episodeAssign.seasonGroup", {
                season: seasonGroupNumber(season),
              }),
            })),
          ),
        );
      });
    return () => {
      current = false;
    };
  }, [client, episodesFor, setGlobalStatus, t]);

  // TheDiscDB is asked once per opening of a series import, once its titles
  // are known; the server answers OFF, sending nothing, while the lookup
  // is off. Every page is read before anything is marked.
  const suggestionsFor = mapsEpisodes && titlesImportId ? titlesImportId : null;
  const suggestionsAsked = useRef<string | null>(null);
  useEffect(() => {
    if (importId === null) suggestionsAsked.current = null;
  }, [importId]);
  useEffect(() => {
    if (!suggestionsFor || suggestionsAsked.current === suggestionsFor) return;
    suggestionsAsked.current = suggestionsFor;
    setSuggestionAnswer({
      importId: suggestionsFor,
      status: "LOADING",
      suggestions: [],
    });
    void readEpisodeSuggestions(client, suggestionsFor)
      .then((answer) => {
        if (suggestionsAsked.current !== suggestionsFor) return;
        setSuggestionAnswer({ importId: suggestionsFor, ...answer });
      })
      .catch(() => {
        if (suggestionsAsked.current !== suggestionsFor) return;
        setSuggestionAnswer({
          importId: suggestionsFor,
          status: "UNAVAILABLE",
          suggestions: [],
        });
      });
  }, [client, suggestionsFor]);
  // A play-all is not offered, so nothing is suggested for it.
  const playAllIds = useMemo(
    () =>
      new Set(
        (folder?.titles ?? [])
          .filter((title) => title.playAll)
          .map((title) => title.id),
      ),
    [folder],
  );
  const suggestions = useMemo<OpticalSuggestionsView | null>(() => {
    if (!suggestionAnswer || suggestionAnswer.importId !== suggestionsFor) {
      return null;
    }
    const byTitle = suggestedEpisodes(
      suggestionAnswer.suggestions,
      new Set(episodes.map((episode) => episode.id)),
    );
    return {
      status: suggestionAnswer.status,
      byTitle: new Map(
        [...byTitle].filter(([titleId]) => !playAllIds.has(titleId)),
      ),
    };
  }, [suggestionAnswer, suggestionsFor, episodes, playAllIds]);

  // A confirmed series selection shows again as its assignments.
  const confirmedKey = importTitles
    .map((title) => `${title.discTitleId}:${title.episodeIds.join(",")}`)
    .join(";");
  useEffect(() => {
    if (!mapsEpisodes || confirmedKey === "") return;
    setAssignmentsState((current) =>
      current.size > 0 ? current : opticalAssignmentsFrom(importTitles),
    );
    // importTitles is read through confirmedKey.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [mapsEpisodes, confirmedKey]);

  // The title confirmed earlier is the one shown chosen, else the title the
  // application marks as its automatic pick. The web never guesses one.
  const confirmedTitleId = importTitles[0]?.discTitleId ?? null;
  const defaultTitleId = confirmedTitleId ?? folder?.automaticTitleId ?? null;
  const selection = useMemo<ManualDiscSelection | null>(
    () =>
      ownSelection
        ? ownSelection.value
        : defaultTitleId
          ? { titleId: defaultTitleId, episodeMappings: [] }
          : null,
    [ownSelection, defaultTitleId],
  );

  const {
    menu,
    drawing: menuDrawing,
    stopped: menuStopped,
  } = useOpticalDiscMenu(titlesImportId, titlesFromRead);
  const previews = useOpticalPreviews(row?.id ?? null, titlesFromRead);
  const menuTitles = useMemo(
    () =>
      folder
        ? folder.titles.map((title) => ({
            id: title.id,
            label: discFolderTitleLabel(title, folder, t),
          }))
        : [],
    [folder, t],
  );
  const selectedTitles = useMemo(
    () => new Set(selection?.titleId ? [selection.titleId] : []),
    [selection],
  );
  const selectedTitle =
    folder?.titles.find((title) => title.id === selection?.titleId) ?? null;

  const facts = useMemo(() => (row ? opticalImportFacts(row) : null), [row]);
  const presentation = facts ? opticalImportPresentation(facts) : null;
  const progress = facts ? opticalReadProgress(facts) : null;

  const chosenTitleId = selection?.titleId ?? null;
  const discTitleIds = useMemo(
    () => folder?.titles.map((title) => title.id) ?? [],
    [folder],
  );
  const mapping = useMemo(
    () => opticalMappingSelection(discTitleIds, assignments),
    [discTitleIds, assignments],
  );
  const seasonOf = useMemo(
    () => new Map(episodes.map((episode) => [episode.id, episode.season])),
    [episodes],
  );
  const mappingKey = mapping
    .map((title) => `${title.discTitleId}:${title.episodeIds.join(",")}`)
    .join(";");
  // A confirmed mapping is locked; it may change only while the application
  // takes a new confirmation.
  const mappingConfirmed = mapsEpisodes && confirmedKey !== "";
  const mappingChangeable =
    row !== null && opticalCanConfirm(row, 1, importTitles);
  const mappingLocked = mappingConfirmed && !changingMapping;
  const confirmable =
    row !== null &&
    !mappingLocked &&
    (mapsEpisodes
      ? opticalMappingConfirmable(discTitleIds, assignments, seasonOf) &&
        opticalCanConfirm(row, mapping.length, importTitles) &&
        mappingKey !== confirmedKey
      : opticalCanConfirm(row, chosenTitleId ? 1 : 0, importTitles) &&
        !(importTitles.length === 1 && confirmedTitleId === chosenTitleId));
  const labelOf = useCallback(
    (discTitleId: string) => {
      const title = folder?.titles.find((each) => each.id === discTitleId);
      return title && folder ? discFolderTitleLabel(title, folder, t) : null;
    },
    [folder, t],
  );

  const confirm = async () => {
    if (!row) return;
    const titles = mapsEpisodes
      ? mapping
      : chosenTitleId
        ? [{ discTitleId: chosenTitleId }]
        : [];
    if (titles.length === 0) return;
    setConfirming(true);
    try {
      const { error } = await client
        .mutation(confirmOpticalImportMutation, {
          importId: row.id,
          titles,
        })
        .toPromise();
      if (error) throw error;
      setChangingMapping(false);
      await load(row.id);
      await readImportTitles();
    } catch (error) {
      const message = opticalErrorMessage(error, t, t("status.failedToUpdate"));
      // A series refusal that names its titles or episodes is shown on
      // those rows; any other goes to the status line.
      const onRows = mapsEpisodes
        ? opticalMappingRefusal(
            message,
            opticalRefusalFacts(error),
            assignments,
          )
        : null;
      if (onRows) setMappingRefusal(onRows);
      else setGlobalStatus(message, { level: "ERROR" });
    } finally {
      setConfirming(false);
    }
  };

  // A failed read shows what happened and how to read again in place of
  // the read banner.
  const readFailed = row?.readPhase === "FAILED" && row.state === "OPEN";
  const canReadAgain = row !== null && opticalCanReadAgain(row, importTitles);
  const discRelease = row ? opticalDiscReleaseMessage(row, t) : null;
  // An import opened without a library title asks for one here; its read
  // starts for that title once the disc is inspected.
  const choosesTitle =
    row !== null &&
    startForTitleId === null &&
    row.titleId === null &&
    (presentation?.status === "inspecting" ||
      presentation?.status === "inspected");

  const readAgain = async () => {
    if (!row?.titleId) return;
    setReadingAgain(true);
    try {
      await startRead(row.id, row.titleId);
      // The titles held for the read before wait for the new one.
      await readImportTitles();
    } finally {
      setReadingAgain(false);
    }
  };

  const chooseReader = async (reader: OpticalReaderKind | null) => {
    if (!row) return;
    setChoosingReader(true);
    try {
      const { error } = await client
        .mutation(selectOpticalReaderMutation, { importId: row.id, reader })
        .toPromise();
      if (error) throw error;
      await load(row.id);
    } catch (error) {
      setGlobalStatus(
        opticalErrorMessage(error, t, t("status.failedToUpdate")),
        { level: "ERROR" },
      );
    } finally {
      setChoosingReader(false);
    }
  };

  const mappingTitles = useMemo(
    () =>
      folder
        ? folder.titles.map((title) => ({
            id: title.id,
            // The table shows the duration in its own column.
            label: discFolderTitleName(title, folder, t),
            durationSeconds: title.durationSeconds,
            partOf: title.partOf ?? null,
            partCount: title.partCount ?? 0,
            playAll: title.playAll ?? false,
            possiblePlayAll: title.possiblePlayAll ?? false,
          }))
        : [],
    [folder, t],
  );

  const retry = async (discTitleId: string | null) => {
    if (!row) return;
    setRetrying(discTitleId ?? "");
    try {
      const { error } = await client
        .mutation(retryOpticalTitlesMutation, {
          importId: row.id,
          discTitleId,
        })
        .toPromise();
      if (error) throw error;
      await load(row.id);
      await readImportTitles();
    } catch (error) {
      setGlobalStatus(
        opticalErrorMessage(error, t, t("status.failedToUpdate")),
        { level: "ERROR" },
      );
    } finally {
      setRetrying(null);
    }
  };

  const acceptRead = async (discTitleId: string | null) => {
    if (!row) return;
    setAccepting(discTitleId ?? "");
    try {
      const { error } = await client
        .mutation(acceptOpticalReadMutation, {
          importId: row.id,
          discTitleId,
        })
        .toPromise();
      if (error) throw error;
      await load(row.id);
      await readImportTitles();
    } catch (error) {
      setGlobalStatus(
        opticalErrorMessage(error, t, t("status.failedToUpdate")),
        { level: "ERROR" },
      );
    } finally {
      setAccepting(null);
    }
  };

  return (
    <Dialog
      open={importId !== null}
      onOpenChange={(open) => {
        if (!open) onClose();
      }}
    >
      <DialogContent
        id="optical-import-dialog"
        className={cn(
          // The header and footer stay in view; only the body scrolls.
          "flex max-h-[calc(100dvh-2rem)] flex-col overflow-hidden sm:max-w-3xl",
          // A series maps titles beside the disc menu, which needs the room.
          mapsEpisodes && "lg:max-w-6xl",
        )}
        aria-describedby={undefined}
      >
        <DialogHeader>
          <DialogTitle>
            {row?.discLabel ?? t("optical.importView.title")}
          </DialogTitle>
        </DialogHeader>
        <div
          id="optical-import-body"
          className="-mx-6 min-h-0 flex-1 overflow-y-auto px-6 py-1"
        >
          {row === null || presentation === null ? (
            <div className="flex items-center gap-2 text-sm text-muted-foreground">
              <LoadingMark className="h-4 w-4" />
              {t("label.loading")}
            </div>
          ) : (
            <div className="space-y-4 text-sm">
              {target ? (
                <OpticalTargetSummary
                  id="optical-import-target"
                  title={target.name}
                  year={target.year}
                  posterUrl={target.posterUrl}
                  qualityProfile={row.qualityProfileName}
                  episodic={mapsEpisodes}
                />
              ) : null}
              {readFailed ? null : (
                <OpticalReadBanner
                  id="optical-import-read"
                  presentation={presentation}
                  progress={progress}
                  needsTitle={choosesTitle}
                />
              )}
              {choosesTitle ? (
                <section id="optical-import-choose-title" className="space-y-2">
                  <OpticalTitlePicker
                    id="optical-import-title-search"
                    value={pickedTitle}
                    onChange={(title) => {
                      setPickedTitle(title);
                      setStartRefusal(null);
                    }}
                    disabled={readRequested !== null}
                  />
                  <div className="flex justify-end">
                    <Button
                      id="optical-import-read-disc"
                      type="button"
                      variant="primary"
                      size="sm"
                      disabled={pickedTitle === null || readRequested !== null}
                      onClick={() => setReadRequested(pickedTitle?.id ?? null)}
                    >
                      {readRequested !== null ? (
                        <LoadingMark className="h-3.5 w-3.5" />
                      ) : null}
                      {t("optical.discImport.readDisc")}
                    </Button>
                  </div>
                </section>
              ) : null}
              {readFailed ? (
                <OpticalReadFailure
                  id="optical-import-read-failure"
                  row={row}
                  canReadAgain={canReadAgain}
                  canChooseReader={opticalReaderChoosable(row, importTitles)}
                  reading={readingAgain}
                  choosing={choosingReader}
                  onReadAgain={() => void readAgain()}
                  onChooseReader={(reader) => void chooseReader(reader)}
                />
              ) : null}
              {discRelease ? (
                <p
                  id="optical-import-disc-release"
                  className="text-xs text-muted-foreground"
                >
                  {discRelease}
                </p>
              ) : null}
              {row.hashesUnverified && row.readPhase === "READY" ? (
                <p
                  id="optical-import-hashes-unverified"
                  className="text-xs text-muted-foreground"
                >
                  {t("optical.read.hashesUnverified")}
                </p>
              ) : null}
              {startRefusal ? (
                <p
                  id="optical-import-start-refused"
                  role="alert"
                  className="text-xs text-[var(--scry-warning-text)]"
                >
                  {opticalReasonMessage(startRefusal, t)}
                </p>
              ) : null}
              <OpticalImportTitles
                id="optical-import-chosen"
                titles={importTitles}
                percents={titlePercents}
                labelOf={labelOf}
                canRetry={row.state === "OPEN"}
                retrying={retrying}
                onRetry={(discTitleId) => void retry(discTitleId)}
                accepting={accepting}
                onAccept={(discTitleId) => void acceptRead(discTitleId)}
              />
              {/* A finished read whose titles wait for files it could not
                  read whole: read again, or accept it above. */}
              {canReadAgain && !readFailed ? (
                <section
                  id="optical-import-read-again"
                  className="space-y-3 rounded-md border border-[var(--scry-border3)] p-3 text-sm"
                >
                  <OpticalReadAgain
                    id="optical-import-read-again"
                    row={row}
                    canReadAgain={canReadAgain}
                    canChooseReader={opticalReaderChoosable(row, importTitles)}
                    reading={readingAgain}
                    choosing={choosingReader}
                    onReadAgain={() => void readAgain()}
                    onChooseReader={(reader) => void chooseReader(reader)}
                  />
                </section>
              ) : null}
              {folder && mapsEpisodes && row.state === "OPEN" ? (
                <OpticalSeriesMapping
                  id="optical-import-mapping"
                  menu={menu}
                  menuDrawing={menuDrawing}
                  menuStopped={menuStopped}
                  previews={titlesFromRead ? previews : null}
                  titles={mappingTitles}
                  episodes={episodes}
                  assignments={assignments}
                  locked={mappingLocked}
                  refusal={mappingRefusal}
                  onChangeConfirmed={
                    mappingChangeable
                      ? () => setChangingMapping(true)
                      : undefined
                  }
                  onTitleWanted={listTitle}
                  suggestions={suggestions}
                  onAssignmentsChange={setAssignments}
                />
              ) : null}
              {folder &&
              mapsEpisodes &&
              row.state === "OPEN" &&
              titlesPage.hasNextPage ? (
                <MoreDiscTitles
                  loading={loadingMoreTitles}
                  onLoad={() => void loadMoreTitles()}
                />
              ) : null}
              {!mapsEpisodes && row.state === "OPEN" ? (
                <>
                  {folder ? (
                    <OpticalFilmTitleList
                      id="optical-import-titles"
                      folder={folder}
                      value={selection}
                      onChange={setSelection}
                    />
                  ) : null}
                  {folder && titlesPage.hasNextPage ? (
                    <MoreDiscTitles
                      loading={loadingMoreTitles}
                      onLoad={() => void loadMoreTitles()}
                    />
                  ) : null}
                  {folder ? (
                    <section id="optical-import-menu" className="space-y-2">
                      <h3 className="text-xs font-medium text-muted-foreground">
                        {t("optical.menu.heading")}
                      </h3>
                      <DiscMenuPanel
                        idPrefix="optical-import-menu-panel"
                        menu={menu}
                        drawing={menuDrawing}
                        stopped={menuStopped}
                        titles={menuTitles}
                        selected={selectedTitles}
                        backgroundPath={previews.backgroundPath}
                        onPageShown={previews.requestBackground}
                        onBackgroundGone={previews.backgroundGone}
                        onChooseTitle={(titleId) =>
                          setSelection({ titleId, episodeMappings: [] })
                        }
                      />
                    </section>
                  ) : null}
                </>
              ) : null}
              {!mapsEpisodes && selectedTitle && titlesFromRead ? (
                <OpticalTitlePreviews
                  id="optical-import-title-previews"
                  titleId={selectedTitle.id}
                  durationSeconds={selectedTitle.durationSeconds}
                  previews={previews}
                />
              ) : null}
            </div>
          )}
        </div>
        {importId ? (
          <OpticalImportWatcher importId={importId} refresh={refreshImport} />
        ) : null}
        {/* The cancel is a text button, so a phone keeps the dialog's body
            for the disc: Confirm and Close share one row, the cancel sits
            under them. */}
        <DialogFooter className="flex-row flex-wrap items-center justify-end">
          {row && opticalImportCanCancel(row) ? (
            <Button
              id="optical-import-cancel"
              type="button"
              variant="ghost"
              className="px-2 text-[var(--scry-danger-text)] hover:bg-[var(--scry-danger-bg)] hover:text-[var(--scry-danger-text)] max-sm:order-last max-sm:h-8 max-sm:w-full sm:mr-auto"
              disabled={cancelling}
              onClick={() => onCancel(row)}
            >
              {cancelling ? <LoadingMark className="h-3.5 w-3.5" /> : null}
              {t("uiAttr.Cancel_import")}
            </Button>
          ) : null}
          {confirmable ? (
            <Button
              id="optical-import-confirm"
              type="button"
              variant="primary"
              disabled={confirming}
              onClick={() => void confirm()}
            >
              {confirming ? <LoadingMark className="h-3.5 w-3.5" /> : null}
              {t("optical.import.confirm")}
            </Button>
          ) : null}
          <Button
            id="optical-import-close"
            type="button"
            variant={confirmable ? "outline" : "primary"}
            onClick={onClose}
          >
            {t("label.close")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
