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
  useOpticalPreviewAvailability,
  useOpticalPreviews,
} from "@/components/containers/optical-disc-menu";
import { useOpticalCopyChoice } from "@/components/containers/optical-copy-choice";
import {
  useOpticalStartCheck,
  type OpticalStartArguments,
} from "@/components/containers/optical-start-check";
import { DiscMenuPanel } from "@/components/views/optical/disc-menu-panel";
import {
  OpticalCopyModeChoice,
  OpticalTitleScanStep,
  OpticalTitlesNotOffered,
} from "@/components/views/optical/optical-copy-mode";
import { OpticalImportTitles } from "@/components/views/optical/optical-import-titles";
import {
  OpticalReadAgain,
  OpticalReadFailure,
} from "@/components/views/optical/optical-read-failure";
import {
  OPTICAL_MAPPING_COLUMNS_CLASS,
  OpticalSeriesMapping,
  type OpticalMappingEpisode,
  type OpticalSuggestionsView,
} from "@/components/views/optical/optical-series-mapping";
import {
  OpticalAnswersActions,
  OpticalAnswersSummary,
  OpticalStartAnswers,
  type OpticalProfileOption,
} from "@/components/views/optical/optical-start-answers";
import { OpticalTitlePicker } from "@/components/views/optical/optical-title-picker";
import {
  OpticalPreviewsUnavailable,
  OpticalTitlePreviews,
} from "@/components/views/optical/optical-title-previews";
import type { TitleRecord } from "@/lib/types";
import {
  OpticalFilmTitleList,
  OpticalReadBanner,
  OpticalStandingLines,
  OpticalTargetSummary,
} from "@/components/views/optical/optical-film-import";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import {
  acceptOpticalReadMutation,
  answerOpticalImportMutation,
  confirmOpticalImportMutation,
  opticalDiscTitlesQuery,
  opticalEpisodeSuggestionsQuery,
  opticalImportChangedSubscription,
  opticalImportQuery,
  opticalImportTitlesQuery,
  retryOpticalTitlesMutation,
  selectOpticalReaderMutation,
  startOpticalImportMutation,
  type OpticalCopyMode,
  type OpticalImport,
  type OpticalImportAnswersInput,
  type OpticalImportTitle,
  type OpticalReaderKind,
  type OpticalSelectedTitleInput,
} from "@/lib/graphql/optical";
import {
  qualityProfileOptionsQuery,
  titleEpisodeTargetsQuery,
} from "@/lib/graphql/queries";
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
import { formatUiTime } from "@/lib/utils/date-format";
import { PANEL_INSET_CLASS } from "@/lib/utils/panel-styles";
import {
  type EpisodeTargetEpisode,
  episodeTargetLabel,
  episodeTargetTag,
  groupEpisodesBySeason,
  seasonGroupNumber,
} from "@/lib/utils/episode-target";
import {
  opticalErrorMessage,
  opticalImportLoadFailure,
  opticalRefusalFacts,
  opticalRefusalReason,
} from "@/lib/utils/optical-error-message";
import {
  opticalDiscPlaceKey,
  opticalTitlesOffered,
} from "@/lib/utils/optical-copy-mode";
import {
  opticalCanConfirm,
  opticalTitleStagesLine,
} from "@/lib/utils/optical-import-titles";
import {
  opticalAssignmentsFrom,
  opticalMappingConfirmable,
  opticalMappingRefusal,
  opticalMappingSelection,
  type OpticalEpisodeAssignments,
  type OpticalMappingRefusal,
} from "@/lib/utils/optical-mapping";
import { menuDrawing } from "@/lib/utils/optical-menu";
import {
  type SplitTitle,
  type TitleSplit,
  assignmentsAfterListing,
  discTitleName,
  parseDiscTitleId,
  splitAwaitsMenu,
  splitsInput,
  splitsOfIds,
  splitsToList,
} from "@/lib/utils/optical-pieces";
import type { OpticalTitlePiecesInput } from "@/lib/utils/optical-piece-types";
import type { TitleListing } from "@/lib/utils/optical-menu-assign";
import {
  type OpticalEpisodeSuggestion,
  type OpticalEpisodeSuggestionStatus,
  type OpticalMenuTextStatus,
  menuTextPending,
  suggestionOrigins,
  suggestedEpisodes,
} from "@/lib/utils/optical-episode-suggestions";
import { opticalReadAttemptLines } from "@/lib/utils/optical-read-attempts";
import {
  opticalCanReadAgain,
  opticalReadFailed,
  opticalReaderChoosable,
} from "@/lib/utils/optical-read-failure";
import {
  opticalImportAwaitsStart,
  opticalImportMapsEpisodes,
  opticalImportTargetId,
  opticalImportCanCancel,
  opticalImportChangeConcerns,
  opticalImportFacts,
  opticalImportPresentation,
  opticalDiscReleaseMessage,
  opticalReadProgress,
} from "@/lib/utils/optical-import-status";
import {
  opticalAnswersOf,
  opticalAnswersToSend,
} from "@/lib/utils/optical-start";
import {
  previewsUnavailable,
  titlePreviewsUnavailable,
} from "@/lib/utils/optical-previews";

type ImportResult = { opticalImport?: OpticalImport | null };
type TitlesResult = {
  opticalDiscTitles?:
    | (ManualDiscFolder & { endCursor: string | null; hasNextPage: boolean })
    | null;
};
type TitlesStateResult = { opticalImportTitles?: OpticalImportTitle[] | null };
/** The disc titles one read of `opticalDiscTitles` asks for. */
const DISC_TITLES_PAGE = 50;
/** The most titles the server lists in one read. */
const DISC_TITLES_MAX_PAGE = 200;
type DiscTitlesPage = NonNullable<TitlesResult["opticalDiscTitles"]>;
/** The disc titles chosen for the import, with their episodes. */
type ChosenTitles = readonly OpticalSelectedTitleInput[];
/** What a start is asked with beside the import and its library title. */
type ReadStart = {
  copyMode: OpticalCopyMode;
  qualityProfileId?: string | null;
  titles?: ChosenTitles | null;
  /** Null leaves the answers the import has. */
  answers?: OpticalImportAnswersInput | null;
};

/**
 * The disc's first `want` titles, read a page at a time, as one page: its
 * cursor and whether more follow are those of the last page read.
 */
async function readDiscTitles(
  client: ReturnType<typeof useClient>,
  importId: string,
  titleId: string | null,
  want: number,
  pieces: readonly OpticalTitlePiecesInput[] | null,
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
          titleId,
          first: Math.min(Math.max(remaining, 1), DISC_TITLES_MAX_PAGE),
          after,
          pieces,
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

/** The splits chosen for one list of titles, by title id. */
type SplitChoice = {
  /** The import and library title listed; it holds for no other list. */
  key: string;
  splits: ReadonlyMap<string, TitleSplit>;
  /**
   * The title whose split the operator changed last, and the splits before,
   * to return to when the server refuses the change.
   */
  changed: {
    titleId: string;
    before: ReadonlyMap<string, TitleSplit>;
  } | null;
};
const NO_SPLITS: ReadonlyMap<string, TitleSplit> = new Map();
const NO_SPLIT_CHOICE: SplitChoice = {
  key: "",
  splits: NO_SPLITS,
  changed: null,
};

type SuggestionsResult = {
  opticalEpisodeSuggestions?: {
    status: OpticalEpisodeSuggestionStatus;
    menuText: OpticalMenuTextStatus;
    suggestions: OpticalEpisodeSuggestion[];
    endCursor: string | null;
    hasNextPage: boolean;
  } | null;
};

/** Waits between asks while the menu's text is still read; the last repeats. */
const MENU_TEXT_POLL_DELAYS_MS = [2_000, 4_000, 8_000, 15_000] as const;

/** Asks after which an opened import stops waiting for the menu's text. */
const MENU_TEXT_MAX_POLLS = 40;

type SuggestionsAnswer = {
  status: OpticalEpisodeSuggestionStatus;
  menuText: OpticalMenuTextStatus | null;
  suggestions: OpticalEpisodeSuggestion[];
};

/**
 * Every episode suggestion for the import's disc, read a page at a time,
 * with where TheDiscDB's lookup and the menu's text stand.
 */
async function readEpisodeSuggestions(
  client: ReturnType<typeof useClient>,
  importId: string,
  titleId: string | null,
): Promise<SuggestionsAnswer> {
  const suggestions: OpticalEpisodeSuggestion[] = [];
  let after: string | null = null;
  for (;;) {
    const { data, error } = await client
      .query<SuggestionsResult>(
        opticalEpisodeSuggestionsQuery,
        { importId, titleId, first: DISC_TITLES_MAX_PAGE, after },
        // Never served from the page's cache: an outage is asked about
        // again. The server keeps what TheDiscDB answered.
        { requestPolicy: "network-only" },
      )
      .toPromise();
    if (error) throw error;
    const page: NonNullable<
      SuggestionsResult["opticalEpisodeSuggestions"]
    > | null = data?.opticalEpisodeSuggestions ?? null;
    if (!page) {
      return { status: "UNAVAILABLE", menuText: null, suggestions: [] };
    }
    suggestions.push(...page.suggestions);
    if (!page.hasNextPage || page.suggestions.length === 0) {
      return { status: page.status, menuText: page.menuText, suggestions };
    }
    after = page.endCursor;
  }
}

type ProfilesResult = {
  qualityProfileSettings?: { profiles: OpticalProfileOption[] } | null;
};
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
 * episodes for a series. Before the read the titles are chosen and what the
 * import will need is answered, then one start does the rest. With
 * `startForTitleId` that is the library title, else it is picked here, with
 * `suggestedTitleId` chosen until the operator clears it or picks another.
 */
export function OpticalImportDialog({
  importId,
  startForTitleId = null,
  suggestedTitleId = null,
  cancelling,
  onCancel,
  onClose,
}: {
  importId: string | null;
  startForTitleId?: string | null;
  suggestedTitleId?: string | null;
  cancelling: boolean;
  onCancel: (row: OpticalImport) => void;
  onClose: () => void;
}) {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const dateTimeFormat = useUiDateTimeFormat();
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
  // Why the start asked for here was refused, in the viewer's language.
  const [startRefusal, setStartRefusal] = useState<{
    message: string;
    /** The titles it was refused with; others are a start not tried yet. */
    titles: string;
  } | null>(null);
  // The start under way: with the chosen titles, or of the read alone.
  const [starting, setStarting] = useState<"IMPORT" | "READ" | null>(null);
  // The answers as changed here and not sent yet; null shows the import's.
  const [draftAnswers, setDraftAnswers] =
    useState<OpticalImportAnswersInput | null>(null);
  const [changingAnswers, setChangingAnswers] = useState(false);
  const [savingAnswers, setSavingAnswers] = useState(false);
  // The quality profile chosen for the start; null is the title's own.
  const [chosenProfileId, setChosenProfileId] = useState<string | null>(null);
  const [profiles, setProfiles] = useState<OpticalProfileOption[] | null>(null);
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
    menuText: OpticalMenuTextStatus | null;
    suggestions: OpticalEpisodeSuggestion[];
  } | null>(null);
  const [assignments, setAssignmentsState] =
    useState<OpticalEpisodeAssignments>(() => new Map());
  // Titles split by their chapters: what was chosen here, what the titles on
  // screen were listed with, and what the last change came to.
  const [splitChoice, setSplitChoice] = useState<SplitChoice>(NO_SPLIT_CHOICE);
  const [listedSplits, setListedSplits] =
    useState<ReadonlyMap<string, TitleSplit>>(NO_SPLITS);
  const [splitListing, setSplitListing] = useState(false);
  const [splitRefusal, setSplitRefusal] = useState<{
    titleId: string;
    message: string;
  } | null>(null);
  const [splitCleared, setSplitCleared] = useState<readonly string[]>([]);
  // The list whose confirmed chapter runs were asked for already.
  const runsRestoredFor = useRef<string | null>(null);
  // A title to split as the menu does, whatever it holds, in the next list.
  const followsMenu = useRef<string | null>(null);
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
      setSplitCleared([]);
      setAssignmentsState(next);
    },
    [],
  );
  // How far each copying title has come, as a percentage by disc title.
  // Whether more of the disc's titles are listed than were read.
  const [titlesPage, setTitlesPage] = useState<{
    endCursor: string | null;
    hasNextPage: boolean;
  }>({ endCursor: null, hasNextPage: false });
  const [loadingMoreTitles, setLoadingMoreTitles] = useState(false);
  // The library title chosen here for an import opened without one.
  // The library title picked here; null until the operator picks or clears.
  const [picked, setPicked] = useState<{ title: TitleRecord | null } | null>(
    null,
  );
  // A confirmed series mapping is opened for a change on request.
  const [changingMapping, setChangingMapping] = useState(false);

  // Each read below is numbered, and only the latest one's answer is kept:
  // the ring, a mutation's follow-up and a slow earlier read can overlap,
  // and a stale answer must not replace a newer one.
  const loadSeq = useRef(0);
  const titlesSeq = useRef(0);

  // Why the import could not be shown at all, and the import on screen: a
  // later read of it that fails leaves it there.
  const [loadFailure, setLoadFailure] = useState<{
    importId: string;
    message: string;
    canRetry: boolean;
  } | null>(null);
  const shownImport = useRef<string | null>(null);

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
        if (!data?.opticalImport) {
          throw new Error(t("status.failedToLoad"));
        }
        setRow(data.opticalImport);
        shownImport.current = id;
        setLoadFailure(null);
      } catch (error) {
        if (seq !== loadSeq.current) return;
        const failure = opticalImportLoadFailure(error, t);
        if (shownImport.current === id) {
          setGlobalStatus(failure.message, { level: "ERROR" });
          return;
        }
        setRow(null);
        shownImport.current = null;
        setLoadFailure({ importId: id, ...failure });
      }
    },
    [client, setGlobalStatus, t],
  );

  // Start the read for a library title. Without a quality profile the
  // server uses the one the import was started with before, else the one
  // the title resolves to. A read that failed starts again the same way.
  // Returns whether it was asked for; `onRefused` says whether it showed a
  // refusal.
  const startRead = useCallback(
    async (
      id: string,
      forTitleId: string,
      start: ReadStart,
      onRefused: (error: unknown) => boolean = () => false,
    ): Promise<boolean> => {
      setStartRefusal(null);
      const { error } = await client
        .mutation(startOpticalImportMutation, {
          importId: id,
          titleId: forTitleId,
          qualityProfileId: start.qualityProfileId ?? null,
          copyMode: start.copyMode,
          titles: start.titles ?? null,
          answers: start.answers ?? null,
        })
        .toPromise();
      if (error && !onRefused(error)) {
        setGlobalStatus(
          opticalErrorMessage(error, t, t("status.failedToUpdate")),
          { level: "ERROR" },
        );
      }
      await load(id);
      return !error;
    },
    [client, load, setGlobalStatus, t],
  );

  const copy = useOpticalCopyChoice(row, load);
  const titlesMode = copy.mode === "SELECTED_TITLES";
  // The disc is inspected and nothing is read yet, or MakeMKV lists its
  // titles, and reading only chosen titles can be picked.
  const choosesCopy =
    row !== null &&
    row.state === "OPEN" &&
    row.titleId === null &&
    copy.offered &&
    (row.readPhase === "NONE" || row.titleScan === "SCANNING");
  // The disc is inspected and its read waits for what is decided here.
  const awaitsStart = row !== null && opticalImportAwaitsStart(row);

  // Who may not read the quality profiles starts with the title's own.
  const profilesWanted = awaitsStart;
  useEffect(() => {
    if (!profilesWanted) return;
    let current = true;
    void client
      .query<ProfilesResult>(qualityProfileOptionsQuery, {})
      .toPromise()
      .then(({ data }) => {
        if (current)
          setProfiles(data?.qualityProfileSettings?.profiles ?? null);
      });
    return () => {
      current = false;
    };
  }, [client, profilesWanted]);

  useEffect(() => {
    if (importId === null) {
      // A read still under way answers for a dialog that closed.
      loadSeq.current += 1;
      shownImport.current = null;
      setLoadFailure(null);
      setRow(null);
      setFolder(null);
      setTarget(null);
      setOwnSelection(null);
      setImportTitles([]);
      setStartRefusal(null);
      setEpisodes([]);
      setSuggestionAnswer(null);
      setAssignments(new Map());
      setPicked(null);
      setDraftAnswers(null);
      setChangingAnswers(false);
      setChosenProfileId(null);
      setChangingMapping(false);
      setTitlesPage({ endCursor: null, hasNextPage: false });
      setSplitChoice(NO_SPLIT_CHOICE);
      setListedSplits(NO_SPLITS);
      setSplitRefusal(null);
      followsMenu.current = null;
      runsRestoredFor.current = null;
    }
  }, [importId, setAssignments]);

  // The confirmed titles, read with the import and again whenever
  // `opticalImportChanged` rings for it: a title's start and end ring it.
  // A copy that moves to another stage or comes further rings it too, at a
  // bounded rate.
  const titlesTarget = row?.titleId ? row.id : null;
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
    setImportTitles(data?.opticalImportTitles ?? []);
  }, [client, titlesTarget]);
  useEffect(() => {
    if (!titlesTarget) {
      setImportTitles([]);
      return;
    }
    void readImportTitles();
  }, [titlesTarget, readImportTitles]);
  // Counts the import's changes: while its disc is copied each may be a file
  // that arrived.
  const [importChanges, setImportChanges] = useState(0);
  const refreshImport = useCallback(async () => {
    if (!importId) return;
    setImportChanges((count) => count + 1);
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
  // While the disc is copied, titles and the menu can be looked at one by
  // one, as their files arrive.
  const copying = row?.readPhase === "READING" && !titlesMode;
  const arrivals = copying ? importChanges : 0;
  // Stills, clips and the menu come from a copy of the whole disc.
  const noPreviews = row
    ? previewsUnavailable(row.readPhase, titlesMode, row.discPlace)
    : "NOT_READ_YET";
  const titleId = row?.titleId ?? null;
  // The library title the import is for: its own once linked, else the one
  // the dialog was opened for or the operator picked.
  const targetId = opticalImportTargetId({
    titleId,
    startForTitleId,
    suggestedTitleId,
    picked,
  });
  // The server lists a film's titles or a series' by the library title, so
  // the list is read again when that changes.
  const listedFor = targetId ?? "";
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
  // What a new listing goes by, as it stands when it is asked for.
  const listingBasis = useRef<{
    titles: readonly SplitTitle[];
    assignments: OpticalEpisodeAssignments;
    importTitles: readonly OpticalImportTitle[];
  }>({ titles: [], assignments: new Map(), importTitles: [] });
  useEffect(() => {
    listingBasis.current = {
      titles: folder?.titles ?? [],
      assignments,
      importTitles,
    };
  }, [folder, assignments, importTitles]);
  // What was known of the menu when the titles were listed last.
  const menuKnown = useRef("");
  const listedWithMenu = useRef("");
  useEffect(() => {
    if (!titlesImportId) return;
    const generation = ++titlesGeneration.current;
    // A film's list is never shown for a series, nor the other way round:
    // the old one goes at once, not when the new one arrives.
    const key = `${titlesImportId}:${listedFor}`;
    const sameList = shownFor.current === key;
    if (shownFor.current !== null && !sameList) setFolder(null);
    shownFor.current = key;
    const basis = listingBasis.current;
    const splits = splitsToList(
      splitChoice.key === key ? splitChoice.splits : NO_SPLITS,
      sameList ? basis.titles : [],
      sameList ? basis.assignments : new Map(),
      followsMenu.current,
    );
    followsMenu.current = null;
    listedWithMenu.current = menuKnown.current;
    setSplitListing(true);
    const want =
      listedTitles.current.importId === titlesImportId
        ? Math.max(DISC_TITLES_PAGE, listedTitles.current.count)
        : DISC_TITLES_PAGE;
    void readDiscTitles(
      client,
      titlesImportId,
      targetId,
      want,
      splitsInput(splits),
    )
      .then((page) => {
        if (generation !== titlesGeneration.current) return;
        setFolder(page);
        setListedSplits(splits);
        setSplitListing(false);
        // With every title listed, episodes held by a title the disc no
        // longer lists are dropped; otherwise they hold the confirmation
        // until their title is listed again. Confirmed chapter runs stay
        // until they were asked for.
        if (page) {
          const listing = {
            titles: page.titles,
            hasNextPage: page.hasNextPage,
            splits,
          };
          const kept = new Set(
            runsRestoredFor.current === key
              ? []
              : listingBasis.current.importTitles
                  .map((title) => title.discTitleId)
                  .filter((id) => parseDiscTitleId(id).kind === "CHAPTERS"),
          );
          setSplitCleared(
            assignmentsAfterListing(
              listingBasis.current.assignments,
              listing,
              kept,
            ).cleared,
          );
          setAssignmentsState(
            (current) => assignmentsAfterListing(current, listing, kept).next,
          );
        }
        setTitlesPage({
          endCursor: page?.endCursor ?? null,
          hasNextPage: page?.hasNextPage ?? false,
        });
      })
      .catch((error: unknown) => {
        if (generation !== titlesGeneration.current) return;
        setSplitListing(false);
        const message = opticalErrorMessage(error, t, t("status.failedToLoad"));
        const changed = splitChoice.key === key ? splitChoice.changed : null;
        if (changed) {
          // Said beside the chapters, which return to the split before.
          setSplitRefusal({ titleId: changed.titleId, message });
          setSplitChoice({ key, splits: changed.before, changed: null });
          return;
        }
        setGlobalStatus(message, { level: "ERROR" });
      });
  }, [
    client,
    titlesImportId,
    titlesFromRead,
    targetId,
    listedFor,
    splitChoice,
    setGlobalStatus,
    t,
  ]);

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
            titleId: targetId,
            first: DISC_TITLES_PAGE,
            after: titlesPage.endCursor,
            pieces: splitsInput(listedSplits),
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
          {
            importId: titlesImportId,
            titleId: targetId,
            ids: [discTitleId],
            pieces: splitsInput(listedSplits),
          },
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
  const episodesFor = mapsEpisodes ? targetId : null;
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
          [...groupEpisodesBySeason(all)].flatMap(([key, group]) => {
            const number = seasonGroupNumber(key);
            const season = t("episodeAssign.seasonGroup", { season: number });
            return group.map((episode) => ({
              id: episode.id,
              label: episodeTargetLabel(episode, t),
              tag: episodeTargetTag(episode),
              season,
              seasonNumber: Number(number),
            }));
          }),
        );
      });
    return () => {
      current = false;
    };
  }, [client, episodesFor, setGlobalStatus, t]);

  // The suggestions are asked for once per opening of a series import for a
  // title, once its titles are known, and again while the text of the
  // disc's menu is still read. Every page is read before anything is marked.
  const suggestionsImportId = mapsEpisodes ? titlesImportId : null;
  const suggestionsFor =
    suggestionsImportId && targetId
      ? `${suggestionsImportId}:${targetId}`
      : null;
  const suggestionsAsked = useRef<string | null>(null);
  useEffect(() => {
    if (importId === null) suggestionsAsked.current = null;
  }, [importId]);
  useEffect(() => {
    if (
      !suggestionsImportId ||
      !suggestionsFor ||
      suggestionsAsked.current === suggestionsFor
    ) {
      return;
    }
    suggestionsAsked.current = suggestionsFor;
    setSuggestionAnswer({
      importId: suggestionsFor,
      status: "LOADING",
      menuText: null,
      suggestions: [],
    });
    void readEpisodeSuggestions(client, suggestionsImportId, targetId)
      .then((answer) => {
        if (suggestionsAsked.current !== suggestionsFor) return;
        setSuggestionAnswer({ importId: suggestionsFor, ...answer });
      })
      .catch(() => {
        if (suggestionsAsked.current !== suggestionsFor) return;
        setSuggestionAnswer({
          importId: suggestionsFor,
          status: "UNAVAILABLE",
          menuText: null,
          suggestions: [],
        });
      });
  }, [client, suggestionsImportId, suggestionsFor, targetId]);
  const menuTextRead =
    suggestionAnswer !== null &&
    suggestionAnswer.importId === suggestionsFor &&
    suggestionAnswer.menuText === "READ";
  const {
    menu,
    drawing: menuBeingDrawn,
    stopped: menuStopped,
  } = useOpticalDiscMenu(
    titlesMode ? null : titlesImportId,
    titlesFromRead,
    // Before a read it may be fetched ahead of it.
    row?.readPhase === "NONE" ? importChanges : arrivals,
    menuTextRead,
    importChanges,
  );
  // The disc's menu, and the text of its buttons, may say where a title is
  // split: titles listed before either was read are listed again.
  const menuNow =
    mapsEpisodes && menu && menu.status !== "NOT_READY"
      ? `${menu.status}:${menu.origin ?? ""}:${menuTextRead}`
      : "";
  useEffect(() => {
    menuKnown.current = menuNow;
    if (
      menuNow !== "" &&
      menuNow !== listedWithMenu.current &&
      folder?.titles.some(
        (title) => title.splitStatus && splitAwaitsMenu(title.splitStatus),
      )
    ) {
      setSplitChoice((current) => ({ ...current, changed: null }));
    }
  }, [menuNow, folder]);
  // A menu is only drawn, and its text read, for a whole disc; it may be
  // here before the disc is read.
  const menuTextAwaited =
    suggestionAnswer !== null &&
    suggestionAnswer.importId === suggestionsFor &&
    menuTextPending(
      suggestionAnswer.menuText,
      !titlesMode && (titlesFromRead || menu?.status === "AVAILABLE"),
    );
  const menuTextPolls = useRef(0);
  const askMenuTextAgain = useCallback(async (): Promise<boolean> => {
    if (!suggestionsImportId || !suggestionsFor) return false;
    menuTextPolls.current += 1;
    const more = menuTextPolls.current < MENU_TEXT_MAX_POLLS;
    let answer: SuggestionsAnswer;
    try {
      answer = await readEpisodeSuggestions(
        client,
        suggestionsImportId,
        targetId,
      );
    } catch {
      // What was answered before stays shown.
      return more;
    }
    if (suggestionsAsked.current !== suggestionsFor) return false;
    setSuggestionAnswer({ importId: suggestionsFor, ...answer });
    return more && menuTextPending(answer.menuText, true);
  }, [client, suggestionsImportId, suggestionsFor, targetId]);
  const menuTextPoller = useBackoffPoller(
    MENU_TEXT_POLL_DELAYS_MS,
    askMenuTextAgain,
  );
  useEffect(() => {
    if (!menuTextAwaited) return;
    menuTextPolls.current = 0;
    menuTextPoller.restart();
    return () => menuTextPoller.stop();
  }, [menuTextAwaited, suggestionsFor, menuTextPoller]);

  // The disc's titles as this read can give them: every one of a whole
  // disc; before a read of chosen titles, those MakeMKV delivers alone, once
  // it has listed them; after its start, the chosen ones.
  const { notOffered } = copy;
  const chosenKey = importTitles.map((title) => title.discTitleId).join(";");
  const { shown, refused } = useMemo<{
    shown: ManualDiscFolder | null;
    refused: ReturnType<typeof opticalTitlesOffered>["refused"];
  }>(() => {
    if (!folder || !titlesMode) return { shown: folder, refused: [] };
    if (titleId !== null) {
      const chosen = new Set(chosenKey.split(";"));
      const titles = folder.titles.filter((title) => chosen.has(title.id));
      return {
        shown: { ...folder, titles, titleCount: titles.length },
        refused: [],
      };
    }
    if (!notOffered || targetId === null) return { shown: null, refused: [] };
    const offered = opticalTitlesOffered(folder, notOffered);
    return { shown: offered.folder, refused: offered.refused };
  }, [folder, titlesMode, titleId, targetId, notOffered, chosenKey]);
  const refusedTitles = useMemo(
    () =>
      folder
        ? refused.map(({ title, reason }) => ({
            id: title.id,
            label: discFolderTitleLabel(title, folder, t),
            reason,
          }))
        : [],
    [refused, folder, t],
  );
  // Episodes given to a title before it was known not to come alone are
  // not kept for it.
  const mapped = useMemo<OpticalEpisodeAssignments>(() => {
    if (refused.length === 0) return assignments;
    const gone = new Set(refused.map(({ title }) => title.id));
    return new Map([...assignments].filter(([id]) => !gone.has(id)));
  }, [assignments, refused]);
  // A play-all and a title that cannot come alone are not offered, so
  // nothing is suggested for them.
  const unsuggestedIds = useMemo(
    () =>
      new Set([
        ...(folder?.titles ?? [])
          .filter((title) => title.playAll)
          .map((title) => title.id),
        ...refused.map(({ title }) => title.id),
      ]),
    [folder, refused],
  );
  const suggestions = useMemo<OpticalSuggestionsView | null>(() => {
    if (!suggestionAnswer || suggestionAnswer.importId !== suggestionsFor) {
      return null;
    }
    const byTitle = suggestedEpisodes(
      suggestionAnswer.suggestions,
      new Set(episodes.map((episode) => episode.id)),
    );
    const offered = new Map(
      [...byTitle].filter(([titleId]) => !unsuggestedIds.has(titleId)),
    );
    return {
      status: suggestionAnswer.status,
      menuText: suggestionAnswer.menuText,
      byTitle: offered,
      origins: suggestionOrigins(suggestionAnswer.suggestions, offered),
    };
  }, [suggestionAnswer, suggestionsFor, episodes, unsuggestedIds]);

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
  // A confirmed run of chapters the menu does not give is asked for by its
  // id, once: its title was split here.
  const listKey = `${titlesImportId ?? ""}:${listedFor}`;
  useEffect(() => {
    if (!mapsEpisodes || confirmedKey === "" || !folder) return;
    if (runsRestoredFor.current === listKey) return;
    runsRestoredFor.current = listKey;
    const listed = new Set(folder.titles.map((title) => title.id));
    const splits = splitsOfIds(importTitles.map((title) => title.discTitleId));
    for (const titleId of splits.keys()) {
      const whole = importTitles.every(({ discTitleId }) => {
        const parsed = parseDiscTitleId(discTitleId);
        return (
          parsed.kind !== "CHAPTERS" ||
          parsed.titleId !== titleId ||
          listed.has(discTitleId)
        );
      });
      if (whole) splits.delete(titleId);
    }
    if (splits.size === 0) return;
    setSplitChoice((current) => ({
      key: listKey,
      splits: new Map([
        ...(current.key === listKey ? current.splits : NO_SPLITS),
        ...splits,
      ]),
      changed: null,
    }));
  }, [mapsEpisodes, confirmedKey, folder, listKey, importTitles]);

  const changeSplit = (titleId: string, split: TitleSplit | null) => {
    const before =
      splitChoice.key === listKey && splitListing
        ? splitChoice.splits
        : listedSplits;
    const splits = new Map(before);
    if (split) splits.set(titleId, split);
    else splits.delete(titleId);
    followsMenu.current = split ? null : titleId;
    setSplitRefusal(null);
    setSplitCleared([]);
    setSplitChoice({
      key: listKey,
      splits,
      changed: { titleId, before: listedSplits },
    });
  };

  // The title confirmed earlier is the one shown chosen, else the title the
  // application marks as its automatic pick. The web never guesses one.
  const confirmedTitleId = importTitles[0]?.discTitleId ?? null;
  const defaultTitleId = confirmedTitleId ?? shown?.automaticTitleId ?? null;
  const selection = useMemo<ManualDiscSelection | null>(
    () =>
      ownSelection
        ? ownSelection.value
        : defaultTitleId
          ? { titleId: defaultTitleId, episodeMappings: [] }
          : null,
    [ownSelection, defaultTitleId],
  );

  const previews = useOpticalPreviews(
    row?.id ?? null,
    noPreviews === null || menu?.status === "AVAILABLE",
    menuDrawing(menu),
  );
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
    () => shown?.titles.map((title) => title.id) ?? [],
    [shown],
  );
  const mapping = useMemo(
    () => opticalMappingSelection(discTitleIds, mapped),
    [discTitleIds, mapped],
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
    row !== null && !titlesMode && opticalCanConfirm(row, 1, importTitles);
  const mappingLocked = mappingConfirmed && !changingMapping;
  // Previews help to choose: a confirmed choice offers none until it is
  // opened again, with Change for a series or another title for a film.
  const choosing = mapsEpisodes
    ? !mappingLocked
    : confirmedTitleId === null || confirmedTitleId !== chosenTitleId;
  const listedTitleIds = useMemo(
    () => folder?.titles.map((title) => title.id) ?? [],
    [folder],
  );
  const previewAvailability = useOpticalPreviewAvailability(
    copying && choosing ? row.id : null,
    listedTitleIds,
    arrivals,
  );
  const filmPreviewsUnavailable = titlePreviewsUnavailable(
    noPreviews,
    previewAvailability,
    chosenTitleId ?? "",
  );
  const mappingWhole = opticalMappingConfirmable(
    discTitleIds,
    mapped,
    seasonOf,
  );
  // Which titles a film and a series offer differ, so nothing starts before
  // the library title is known.
  const targetKnown =
    targetId !== null && target !== null && target?.id === targetId;
  // Everything the import needs is chosen. Titles read alone are always
  // chosen before the read, which delivers no other.
  const startable =
    awaitsStart &&
    copy.known &&
    targetKnown &&
    shown !== null &&
    (mapsEpisodes
      ? mappingWhole
      : chosenTitleId !== null && discTitleIds.includes(chosenTitleId));
  const confirmable =
    row !== null &&
    !titlesMode &&
    !mappingLocked &&
    (mapsEpisodes
      ? mappingWhole &&
        opticalCanConfirm(row, mapping.length, importTitles) &&
        mappingKey !== confirmedKey
      : opticalCanConfirm(row, chosenTitleId ? 1 : 0, importTitles) &&
        !(importTitles.length === 1 && confirmedTitleId === chosenTitleId));
  const labelOf = useCallback(
    (discTitleId: string) => {
      const title = folder?.titles.find((each) => each.id === discTitleId);
      if (title && folder) return discFolderTitleLabel(title, folder, t);
      // A run of chapters is named by its id, listed or not.
      return parseDiscTitleId(discTitleId).kind === "CHAPTERS"
        ? discTitleName(discTitleId, t)
        : null;
    },
    [folder, t],
  );

  const chosenTitles = (): ChosenTitles =>
    mapsEpisodes
      ? mapping
      : chosenTitleId
        ? [{ discTitleId: chosenTitleId }]
        : [];

  const answers = draftAnswers ?? opticalAnswersOf(row);
  // A choice made during the read is confirmed with its answers.
  const confirmingTitles =
    row !== null &&
    !titlesMode &&
    choosing &&
    opticalCanConfirm(row, 1, importTitles);
  const answering =
    row !== null &&
    row.state === "OPEN" &&
    (awaitsStart || confirmingTitles || changingAnswers);
  // What the start, or the titles chosen since, would meet.
  const startArguments = (): OpticalStartArguments | null => {
    if (!answering || !targetId || !targetKnown) return null;
    const titles = awaitsStart
      ? startable
        ? chosenTitles()
        : null
      : confirmingTitles
        ? confirmable
          ? chosenTitles()
          : null
        : importTitles.map(({ discTitleId, episodeIds }) => ({
            discTitleId,
            episodeIds,
          }));
    // A read of chosen titles has nothing to check without them, and after
    // the start only the chosen titles' files are asked about.
    if ((titlesMode || !awaitsStart) && titles === null) return null;
    if (!copy.known && awaitsStart) return null;
    return {
      importId: row.id,
      titleId: targetId,
      qualityProfileId: chosenProfileId,
      copyMode: copy.mode,
      titles,
      answers,
    };
  };
  const [startsRefused, setStartsRefused] = useState(0);
  const startCheck = useOpticalStartCheck(
    startArguments(),
    importChanges + startsRefused,
  );

  // A series refusal that names its titles or episodes is shown on those
  // rows; any other goes to the status line.
  const refusedOnRows = (error: unknown): boolean => {
    const onRows = mapsEpisodes
      ? opticalMappingRefusal(
          opticalErrorMessage(error, t, t("status.failedToUpdate")),
          opticalRefusalFacts(error),
          mapped,
        )
      : null;
    if (onRows) setMappingRefusal(onRows);
    return onRows !== null;
  };

  // Start the read, with the chosen titles so they import on their own once
  // it ends, or alone, to choose them during it.
  const start = async (what: "IMPORT" | "READ") => {
    if (!row || !targetId) return;
    setStarting(what);
    try {
      const ok = await startRead(
        row.id,
        targetId,
        {
          copyMode: copy.mode,
          qualityProfileId: chosenProfileId,
          titles: what === "IMPORT" ? chosenTitles() : null,
          answers: opticalAnswersToSend(row, draftAnswers),
        },
        (error) => {
          // Beside the start, so what to change is read where it is changed.
          if (!refusedOnRows(error)) {
            setStartRefusal({
              message: opticalErrorMessage(
                error,
                t,
                t("status.failedToUpdate"),
              ),
              titles: JSON.stringify(chosenTitles()),
            });
          }
          setStartsRefused((count) => count + 1);
          return true;
        },
      );
      if (ok) setDraftAnswers(null);
    } finally {
      setStarting(null);
    }
  };

  const changeAnswers = (next: OpticalImportAnswersInput) => {
    setStartRefusal(null);
    setDraftAnswers(next);
  };

  const saveAnswers = async () => {
    if (!row) return;
    setSavingAnswers(true);
    try {
      const { error } = await client
        .mutation(answerOpticalImportMutation, {
          importId: row.id,
          answers,
        })
        .toPromise();
      if (error) throw error;
      setDraftAnswers(null);
      setChangingAnswers(false);
      await load(row.id);
      await readImportTitles();
    } catch (error) {
      setGlobalStatus(
        opticalErrorMessage(error, t, t("status.failedToUpdate")),
        { level: "ERROR" },
      );
    } finally {
      setSavingAnswers(false);
    }
  };

  const confirm = async () => {
    if (!row) return;
    const titles = chosenTitles();
    if (titles.length === 0) return;
    setConfirming(true);
    try {
      const { error } = await client
        .mutation(confirmOpticalImportMutation, {
          importId: row.id,
          titles,
          answers: opticalAnswersToSend(row, draftAnswers),
        })
        .toPromise();
      if (error) throw error;
      setChangingMapping(false);
      setDraftAnswers(null);
      setChangingAnswers(false);
      await load(row.id);
      await readImportTitles();
    } catch (error) {
      if (!refusedOnRows(error)) {
        setGlobalStatus(
          opticalErrorMessage(error, t, t("status.failedToUpdate")),
          { level: "ERROR" },
        );
      }
    } finally {
      setConfirming(false);
    }
  };

  // A failed read shows what happened and how to read again in place of
  // the read banner.
  const readFailed = row !== null && opticalReadFailed(row, importTitles);
  const canReadAgain = row !== null && opticalCanReadAgain(row, importTitles);
  const discRelease = row ? opticalDiscReleaseMessage(row, t) : null;
  const discPlaceKey = row ? opticalDiscPlaceKey(row) : null;
  // Which attempt the read is on, or that it is paused, beside how many
  // titles stand at each stage.
  const titleStages = row
    ? opticalTitleStagesLine(row.progress.stageCounts, t)
    : null;
  const standing = row
    ? [
        ...opticalReadAttemptLines(row, t, (at) =>
          formatUiTime(at, dateTimeFormat),
        ),
        ...(titleStages ? [titleStages] : []),
      ]
    : [];
  // An import opened without a library title asks for one here.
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
      await startRead(
        row.id,
        row.titleId,
        { copyMode: row.copyMode },
        (error) => {
          // A file came to a chosen episode since: ask what to do with it.
          if (
            opticalRefusalReason(error) === "OPTICAL_EXISTING_FILES_UNANSWERED"
          ) {
            setChangingAnswers(true);
          }
          return false;
        },
      );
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
      shown
        ? shown.titles.map((title) => ({
            id: title.id,
            // The table shows the duration in its own column.
            label: discFolderTitleName(title, shown, t),
            durationSeconds: title.durationSeconds,
            partOf: title.partOf ?? null,
            chapters: title.chapters ?? [],
            unusedChapters: title.unusedChapters ?? [],
            splitStatus: title.splitStatus ?? null,
            partCount: title.partCount ?? 0,
            playAll: title.playAll ?? false,
            possiblePlayAll: title.possiblePlayAll ?? false,
          }))
        : [],
    [shown, t],
  );
  const noneOffered =
    shown !== null &&
    !shown.titles.some((title) => !(mapsEpisodes && title.playAll));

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
          // It grows and shrinks at its foot, so the menu stays where the
          // operator is clicking.
          mapsEpisodes &&
            "top-4 translate-y-0 lg:max-w-[min(80rem,calc(100%-2rem))]",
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
          className="-mx-6 min-h-0 flex-1 overflow-y-auto px-6 py-1 [scrollbar-gutter:stable]"
        >
          {loadFailure !== null && loadFailure.importId === importId ? (
            <div
              id="optical-import-load-failed"
              className="flex flex-col items-center gap-3 py-10 text-center text-sm"
            >
              <p role="alert" className="text-[var(--scry-danger-text-soft)]">
                {loadFailure.message}
              </p>
              {loadFailure.canRetry ? (
                <Button
                  id="optical-import-load-retry"
                  type="button"
                  variant="outline"
                  size="sm"
                  onClick={() => {
                    setLoadFailure(null);
                    void refreshImport();
                  }}
                >
                  {t("label.retry")}
                </Button>
              ) : null}
            </div>
          ) : row === null || presentation === null ? (
            <div
              role="status"
              className="flex items-center justify-center gap-2 py-12 text-sm text-muted-foreground"
            >
              <LoadingMark className="h-4 w-4" />
              {t("label.loading")}
            </div>
          ) : (
            <div className="space-y-4 text-sm">
              {/* What the disc is for beside where it stands, so the titles
                  below start as high as they can. */}
              <div
                className={cn(
                  "grid gap-3 lg:gap-x-4",
                  target !== null &&
                    !readFailed &&
                    (mapsEpisodes
                      ? OPTICAL_MAPPING_COLUMNS_CLASS
                      : "sm:grid-cols-2"),
                )}
              >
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
                    overall={row.progress.state}
                    progress={progress}
                    lines={standing}
                    needsTitle={choosesTitle && targetId === null}
                    message={
                      titlesMode && titleId !== null
                        ? t("optical.copy.chosenBanner")
                        : awaitsStart && targetId !== null
                          ? t("optical.start.intro")
                          : titleId !== null &&
                              row.selectionPhase === "CONFIRMED"
                            ? t("optical.start.underWay")
                            : null
                    }
                  />
                )}
              </div>
              {choosesTitle ? (
                <section id="optical-import-choose-title" className="space-y-2">
                  <OpticalTitlePicker
                    id="optical-import-title-search"
                    value={picked?.title ?? null}
                    valueId={targetId}
                    onChange={(title) => {
                      setPicked({ title });
                      setStartRefusal(null);
                      // Another title's episodes and pick are not its own.
                      setAssignments(new Map());
                      setOwnSelection(null);
                      setChosenProfileId(null);
                    }}
                    disabled={starting !== null}
                  />
                </section>
              ) : null}
              {choosesCopy ? (
                <OpticalCopyModeChoice
                  id="optical-import-copy-mode"
                  value={copy.mode}
                  disabled={
                    starting !== null ||
                    copy.scanning ||
                    row.titleScan === "SCANNING"
                  }
                  onChange={copy.choose}
                />
              ) : null}
              {choosesCopy && titlesMode ? (
                <OpticalTitleScanStep
                  id="optical-import-title-scan"
                  row={row}
                  starting={copy.scanning}
                  onScan={() => void copy.scan()}
                />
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
              {readFailed ? (
                <OpticalStandingLines
                  id="optical-import-standing"
                  lines={standing}
                />
              ) : null}
              {discPlaceKey ? (
                <p
                  id="optical-import-disc-place"
                  className="text-xs text-muted-foreground"
                >
                  {t(discPlaceKey)}
                </p>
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
              <OpticalImportTitles
                id="optical-import-chosen"
                titles={importTitles}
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
                  className={cn(PANEL_INSET_CLASS, "space-y-3 p-3 text-sm")}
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
              <OpticalTitlesNotOffered
                id="optical-import-not-offered"
                titles={refusedTitles}
                noneOffered={noneOffered}
              />
              {shown && mapsEpisodes && row.state === "OPEN" ? (
                <OpticalSeriesMapping
                  id="optical-import-mapping"
                  showMenu={!titlesMode}
                  menu={menu}
                  menuDrawing={menuBeingDrawn}
                  menuStopped={menuStopped}
                  previews={previews}
                  previewsUnavailable={noPreviews}
                  previewAvailability={previewAvailability}
                  titles={mappingTitles}
                  episodes={episodes}
                  assignments={mapped}
                  locked={mappingLocked || (titlesMode && titleId !== null)}
                  refusal={mappingRefusal}
                  onChangeConfirmed={
                    mappingChangeable
                      ? () => setChangingMapping(true)
                      : undefined
                  }
                  onTitleWanted={listTitle}
                  suggestions={suggestions}
                  splitting={
                    // MakeMKV reads whole titles only.
                    titlesMode
                      ? null
                      : {
                          splits:
                            splitListing && splitChoice.key === listKey
                              ? new Map([
                                  ...listedSplits,
                                  ...splitChoice.splits,
                                ])
                              : listedSplits,
                          listing: splitListing,
                          refusal: splitRefusal,
                          menuAvailable: menu?.status === "AVAILABLE",
                          cleared: splitCleared,
                          onSplit: changeSplit,
                          onFollowMenu: (titleId) => changeSplit(titleId, null),
                        }
                  }
                  onAssignmentsChange={setAssignments}
                />
              ) : null}
              {shown &&
              mapsEpisodes &&
              row.state === "OPEN" &&
              !(titlesMode && titleId !== null) &&
              titlesPage.hasNextPage ? (
                <MoreDiscTitles
                  loading={loadingMoreTitles}
                  onLoad={() => void loadMoreTitles()}
                />
              ) : null}
              {!mapsEpisodes &&
              row.state === "OPEN" &&
              !(titlesMode && titleId !== null) ? (
                <>
                  {shown ? (
                    <OpticalFilmTitleList
                      id="optical-import-titles"
                      folder={shown}
                      value={selection}
                      onChange={setSelection}
                    />
                  ) : null}
                  {shown && titlesPage.hasNextPage ? (
                    <MoreDiscTitles
                      loading={loadingMoreTitles}
                      onLoad={() => void loadMoreTitles()}
                    />
                  ) : null}
                  {folder && !titlesMode ? (
                    <section id="optical-import-menu" className="space-y-2">
                      <h3 className="font-semibold text-[var(--scry-ink2)]">
                        {t("optical.menu.heading")}
                      </h3>
                      <DiscMenuPanel
                        idPrefix="optical-import-menu-panel"
                        menu={menu}
                        drawing={menuBeingDrawn}
                        stopped={menuStopped}
                        titles={menuTitles}
                        listsJavaItems
                        selected={selectedTitles}
                        backgroundPath={previews.backgroundPath}
                        onPageShown={
                          choosing ? previews.requestBackground : undefined
                        }
                        onBackgroundGone={
                          choosing ? previews.backgroundGone : undefined
                        }
                        onChooseTitle={(titleId) =>
                          setSelection({ titleId, episodeMappings: [] })
                        }
                      />
                    </section>
                  ) : null}
                </>
              ) : null}
              {!mapsEpisodes &&
              selectedTitle &&
              choosing &&
              row.state === "OPEN" &&
              filmPreviewsUnavailable === null ? (
                <OpticalTitlePreviews
                  id="optical-import-title-previews"
                  titleId={selectedTitle.id}
                  durationSeconds={selectedTitle.durationSeconds}
                  previews={previews}
                />
              ) : null}
              {!mapsEpisodes &&
              selectedTitle &&
              choosing &&
              filmPreviewsUnavailable !== null &&
              row.state === "OPEN" ? (
                <OpticalPreviewsUnavailable
                  id="optical-import-previews-unavailable"
                  reason={filmPreviewsUnavailable}
                />
              ) : null}
              {answering && targetKnown ? (
                <>
                  <OpticalStartAnswers
                    id="optical-import-answers"
                    profiles={awaitsStart ? profiles : null}
                    profileId={chosenProfileId}
                    onProfileChange={(profileId) => {
                      setStartRefusal(null);
                      setChosenProfileId(profileId);
                    }}
                    answers={answers}
                    onAnswersChange={changeAnswers}
                    check={startCheck}
                    beforeStart={awaitsStart}
                    labelOf={labelOf}
                    disabled={starting !== null || confirming || savingAnswers}
                  />
                  {changingAnswers && !awaitsStart && !confirmingTitles ? (
                    <OpticalAnswersActions
                      id="optical-import-answers"
                      saving={savingAnswers}
                      onSave={() => void saveAnswers()}
                      onDiscard={() => {
                        setDraftAnswers(null);
                        setChangingAnswers(false);
                      }}
                    />
                  ) : null}
                </>
              ) : row.titleId !== null ? (
                <OpticalAnswersSummary
                  id="optical-import-answered"
                  answers={row.answers}
                  onChange={
                    row.state === "OPEN"
                      ? () => setChangingAnswers(true)
                      : undefined
                  }
                />
              ) : null}
              {/* The check says it already, once it answers the same. */}
              {startRefusal &&
              startRefusal.titles === JSON.stringify(chosenTitles()) &&
              !startCheck?.refusalCode ? (
                <p
                  id="optical-import-start-refused"
                  role="alert"
                  className="text-xs text-[var(--scry-warning-text)]"
                >
                  {startRefusal.message}
                </p>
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
          {awaitsStart && copy.known && targetKnown && !titlesMode ? (
            <Button
              id="optical-import-read-only"
              type="button"
              variant="outline"
              disabled={starting !== null}
              onClick={() => void start("READ")}
            >
              {starting === "READ" ? (
                <LoadingMark className="h-3.5 w-3.5" />
              ) : null}
              {t("optical.start.readOnly")}
            </Button>
          ) : null}
          {awaitsStart ? (
            <Button
              id="optical-import-start"
              type="button"
              variant="primary"
              disabled={!startable || starting !== null}
              onClick={() => void start("IMPORT")}
            >
              {starting === "IMPORT" ? (
                <LoadingMark className="h-3.5 w-3.5" />
              ) : null}
              {!mapsEpisodes
                ? t("optical.start.film")
                : titlesMode
                  ? t("optical.start.chosenTitles", { count: mapping.length })
                  : t("optical.start.series", { count: mapping.length })}
            </Button>
          ) : null}
          <Button
            id="optical-import-close"
            type="button"
            // Only one button leads: the start, while that is offered.
            variant={
              confirmable ||
              awaitsStart ||
              choosesTitle ||
              choosesCopy ||
              (readFailed && canReadAgain)
                ? "outline"
                : "primary"
            }
            onClick={onClose}
          >
            {t("label.close")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
