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
  useOpticalEarlyPreviews,
  useOpticalPreviewAvailability,
  useOpticalPreviews,
} from "@/components/containers/optical-disc-menu";
import { useOpticalImportDraft } from "@/components/containers/optical-import-draft";
import {
  useOpticalStartCheck,
  type OpticalStartArguments,
} from "@/components/containers/optical-start-check";
import { OpticalTitleChooser } from "@/components/containers/optical-title-chooser";
import { useOpticalTitlesWithheld } from "@/components/containers/optical-titles-withheld";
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
import {
  OpticalAnswersActions,
  OpticalAnswersSummary,
  OpticalStartAnswers,
  type OpticalProfileOption,
} from "@/components/views/optical/optical-start-answers";
import { OpticalTitlesWithheld } from "@/components/views/optical/optical-titles-withheld";
import {
  OpticalEarlyStills,
  OpticalPreviewsUnavailable,
  OpticalTitlePreviews,
} from "@/components/views/optical/optical-title-previews";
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
  confirmOpticalImportMutation,
  opticalDiscTitlesQuery,
  opticalEpisodeSuggestionsQuery,
  opticalImportChangedSubscription,
  opticalImportQuery,
  opticalImportTitlesQuery,
  retryOpticalTitlesMutation,
  selectOpticalReaderMutation,
  startOpticalImportMutation,
  type OpticalImport,
  type OpticalDraftTitleInput,
  type OpticalImportAnswersInput,
  type OpticalImportDetail,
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
} from "@/lib/utils/episode-target";
import {
  opticalErrorMessage,
  opticalImportLoadFailure,
  opticalRefusalFacts,
  opticalRefusalReason,
} from "@/lib/utils/optical-error-message";
import { opticalDiscPlaceKey } from "@/lib/utils/optical-copy-mode";
import {
  askForEdit,
  chosenTitlesKey,
  draftAskedFor,
  draftAssignments,
  draftDecisions,
  draftFilled,
  draftFilm,
  draftRemoved,
  draftSplits,
  draftTargetHidden,
  episodesEdit,
  filmEdits,
  removeEdits,
  restoreEdits,
  suggestionEdits,
  undecideEdits,
} from "@/lib/utils/optical-import-draft";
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
import {
  type SplitTitle,
  type TitleSplit,
  WHOLE_TITLE,
  assignmentsAfterListing,
  discTitleName,
  listedPieces,
  parseDiscTitleId,
  splitAwaitsMenu,
  splitsInput,
  splitsOfIds,
  splitsToList,
} from "@/lib/utils/optical-pieces";
import type { OpticalTitlePiecesInput } from "@/lib/utils/optical-piece-types";
import type { TitleListing } from "@/lib/utils/optical-menu-assign";
import type { MenuNavState } from "@/lib/utils/optical-menu";
import {
  type OpticalEpisodeSuggestion,
  type OpticalEpisodeSuggestionStatus,
  type OpticalMenuTextStatus,
  fillSuggestions,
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
  opticalAttentionMessage,
  opticalImportAwaitsStart,
  opticalImportRunsUnattended,
  opticalImportMapsEpisodes,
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
  earlyStills,
  previewsPending,
  previewsUnavailable,
  titlePreviewsNoticeKey,
  titlePreviewsUnavailable,
} from "@/lib/utils/optical-previews";

type ImportResult = { opticalImport?: OpticalImportDetail | null };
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
  qualityProfileId?: string | null;
  titles?: ChosenTitles | null;
  /** Null leaves the answers the import has. */
  answers?: OpticalImportAnswersInput | null;
};

/**
 * The disc's first `want` titles, read a page at a time, as one page: its
 * cursor and whether more follow are those of the last page read. The titles
 * in `added` follow, where the list leaves them out.
 */
async function readDiscTitles(
  client: ReturnType<typeof useClient>,
  importId: string,
  titleId: string | null,
  want: number,
  pieces: readonly OpticalTitlePiecesInput[] | null,
  added: readonly string[],
): Promise<DiscTitlesPage | null> {
  const withAdded = async (page: DiscTitlesPage): Promise<DiscTitlesPage> => {
    const listed = new Set(page.titles.map((title) => title.id));
    const ids = added.filter((id) => !listed.has(id));
    if (ids.length === 0) return page;
    const { data, error } = await client
      .query<TitlesResult>(
        opticalDiscTitlesQuery,
        { importId, titleId, ids, pieces },
        { requestPolicy: "network-only" },
      )
      .toPromise();
    if (error) throw error;
    const found = data?.opticalDiscTitles?.titles ?? [];
    return {
      ...page,
      titles: [...page.titles, ...found.filter(({ id }) => !listed.has(id))],
    };
  };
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
      return withAdded(merged);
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
const NO_TITLES: ReadonlySet<string> = new Set();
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
        {t("label.loadMore")}
      </Button>
    </div>
  );
}

/** Cancelling as an outlined button in the colour of what it ends. */
const CANCEL_BUTTON_CLASS =
  "mr-auto border-[var(--scry-danger-border)] text-[var(--scry-danger-text)] hover:bg-[var(--scry-danger-bg)] hover:text-[var(--scry-danger-text)]";

type OpticalImportDialogProps = {
  /** The library title the dialog is opened from; another can be chosen. */
  suggestedTitleId?: string | null;
  cancelling: boolean;
  onCancel: (row: OpticalImport) => void;
  /** The import on screen was cancelled, here or elsewhere. */
  onCancelled: () => void;
  /** Another import already has this one's disc: that one is to be shown. */
  onOtherImport: (importId: string) => void;
  onClose: () => void;
};

/**
 * One optical import: the library title it is for, then where its read stands
 * and the disc's titles, one chosen for a film or each mapped to its episodes
 * for a series. The titles are chosen and what the import will need is
 * answered before the read, then one start does the rest. The server keeps
 * what was picked, so it opens again as it was left.
 */
export function OpticalImportDialog({
  importId,
  ...props
}: OpticalImportDialogProps & { importId: string | null }) {
  return (
    <Dialog
      open={importId !== null}
      onOpenChange={(open) => {
        if (!open) props.onClose();
      }}
    >
      {importId !== null ? (
        <OpticalImportDialogContent
          key={importId}
          importId={importId}
          {...props}
        />
      ) : null}
    </Dialog>
  );
}

function OpticalImportDialogContent({
  importId,
  suggestedTitleId = null,
  cancelling,
  onCancel,
  onCancelled,
  onOtherImport,
  onClose,
}: OpticalImportDialogProps & { importId: string }) {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const dateTimeFormat = useUiDateTimeFormat();
  const [row, setRow] = useState<OpticalImportDetail | null>(null);
  const [folder, setFolder] = useState<ManualDiscFolder | null>(null);
  const [target, setTarget] = useState<TargetResult["title"]>(null);
  const [importTitles, setImportTitles] = useState<OpticalImportTitle[]>([]);
  // Whether the confirmed titles of a started import were read.
  const [importTitlesRead, setImportTitlesRead] = useState(false);
  // Why the start asked for here was refused, in the viewer's language.
  const [startRefusal, setStartRefusal] = useState<{
    message: string;
    /** The titles it was refused with; others are a start not tried yet. */
    titles: string;
  } | null>(null);
  const [starting, setStarting] = useState(false);
  // A start waits on the server for the list of the disc's titles.
  const startPending = starting || (row?.startWaiting ?? false);
  // The answers as changed here and not saved yet; null shows the import's.
  const [draftAnswers, setDraftAnswers] =
    useState<OpticalImportAnswersInput | null>(null);
  const [changingAnswers, setChangingAnswers] = useState(false);
  const [savingAnswers, setSavingAnswers] = useState(false);
  const [profiles, setProfiles] = useState<OpticalProfileOption[] | null>(null);
  const [confirming, setConfirming] = useState(false);
  const [retrying, setRetrying] = useState<string | null>(null);
  const [accepting, setAccepting] = useState<string | null>(null);
  const [readingAgain, setReadingAgain] = useState(false);
  const [choosingReader, setChoosingReader] = useState(false);
  const [episodes, setEpisodes] = useState<OpticalMappingEpisode[]>([]);
  const [episodesLoading, setEpisodesLoading] = useState(false);
  // TheDiscDB's answer for the disc, asked once each time the dialog opens
  // a series import; null until asked.
  const [suggestionAnswer, setSuggestionAnswer] = useState<{
    importId: string;
    status: OpticalEpisodeSuggestionStatus | "LOADING";
    menuText: OpticalMenuTextStatus | null;
    suggestions: OpticalEpisodeSuggestion[];
  } | null>(null);
  const [menuNav, setMenuNav] = useState<MenuNavState | null>(null);
  const [menuEnlarged, setMenuEnlarged] = useState(false);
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
  // The list whose chosen titles were asked for as they were chosen, and
  // whether the confirmed ones were among them.
  const chosenRestored = useRef<{ key: string; confirmed: boolean } | null>(
    null,
  );
  // The automatic pick of the film last saved.
  const automaticPickSaved = useRef<string | null>(null);
  // A title to split as the menu does, whatever it holds, in the next list.
  const followsMenu = useRef<string | null>(null);
  // The last confirmation's refusal, on the rows it concerns until the
  // mapping changes.
  const [mappingRefusal, setMappingRefusal] =
    useState<OpticalMappingRefusal | null>(null);
  // Whether more of the disc's titles are listed than were read.
  const [titlesPage, setTitlesPage] = useState<{
    endCursor: string | null;
    hasNextPage: boolean;
  }>({ endCursor: null, hasNextPage: false });
  const [loadingMoreTitles, setLoadingMoreTitles] = useState(false);
  // The chosen title is being changed for another.
  const [changingTitle, setChangingTitle] = useState(false);
  const [chooserLoading, setChooserLoading] = useState(false);
  // A confirmed series mapping is opened for a change on request.
  const [mappingOpened, setMappingOpened] = useState(false);

  // Each read below is numbered, and only the latest one's answer is kept:
  // the ring, a mutation's follow-up and a slow earlier read can overlap,
  // and a stale answer must not replace a newer one.
  const loadSeq = useRef(0);
  const titlesSeq = useRef(0);

  // Why the import could not be shown at all, and the import on screen: a
  // later read of it that fails leaves it there.
  const [loadFailure, setLoadFailure] = useState<{
    message: string;
    canRetry: boolean;
  } | null>(null);
  const isShown = useRef(false);

  // What an edit, a start or an answer came to replaces every read of the
  // import that began before it.
  const showSaved = useCallback((detail: OpticalImportDetail) => {
    loadSeq.current += 1;
    setRow(detail);
  }, []);
  const {
    draft,
    adopt,
    stamp,
    editTitles,
    setTarget: saveTarget,
    setPieces,
    answer,
    settled,
  } = useOpticalImportDraft({
    importId,
    onSaved: showSaved,
    onRefused: (error, save) => {
      // A suggestion that came late was for the library title before.
      const late =
        save.kind === "titles" &&
        save.origin === "SUGGESTED" &&
        opticalRefusalReason(error) === "OPTICAL_EPISODE_NOT_IN_TITLE";
      if (!late) {
        setGlobalStatus(
          opticalErrorMessage(error, t, t("status.failedToUpdate")),
          { level: "ERROR" },
        );
      }
      void load(importId);
    },
  });

  const load = useCallback(
    async (id: string) => {
      const seq = ++loadSeq.current;
      const since = stamp();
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
        adopt(data.opticalImport, since);
        isShown.current = true;
        setLoadFailure(null);
      } catch (error) {
        if (seq !== loadSeq.current) return;
        const failure = opticalImportLoadFailure(error, t);
        if (isShown.current) {
          setGlobalStatus(failure.message, { level: "ERROR" });
          return;
        }
        setLoadFailure(failure);
      }
    },
    [adopt, client, setGlobalStatus, stamp, t],
  );

  // Start the read for a library title. Without a quality profile the
  // server uses the one the import was started with before, else the one
  // the title resolves to, and it decides from the titles whether only they
  // are read. A read that failed starts again the same way.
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
      await settled();
      const { data, error } = await client
        .mutation<{
          startOpticalImport?: OpticalImportDetail | null;
        }>(startOpticalImportMutation, {
          importId: id,
          titleId: forTitleId,
          qualityProfileId: start.qualityProfileId ?? null,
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
      const started = data?.startOpticalImport ?? null;
      if (started) {
        showSaved(started);
        adopt(started, stamp());
      } else {
        await load(id);
      }
      return !error;
    },
    [adopt, client, load, setGlobalStatus, settled, showSaved, stamp, t],
  );

  const titleId = row?.titleId ?? null;
  // The library title the import is for: its own once linked, else the one
  // picked for it, else the one the dialog was opened from. One picked that
  // the viewer may not see is left alone, not taken for none.
  const targetHidden = titleId === null && draftTargetHidden(draft);
  const targetId =
    titleId ?? draft.titleId ?? (targetHidden ? null : suggestedTitleId);
  // Whether the server has the library title that episodes are picked for.
  const targetSaved = titleId !== null || draft.titleId !== null;
  const withheld = useOpticalTitlesWithheld(row, targetId);
  // Only the chosen titles are read, so no other is ever here.
  const titlesMode = titleId !== null && row?.copyMode === "SELECTED_TITLES";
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
    setImportTitlesRead(true);
  }, [client, titlesTarget]);
  useEffect(() => {
    if (!titlesTarget) {
      setImportTitles([]);
      setImportTitlesRead(false);
      return;
    }
    void readImportTitles();
  }, [titlesTarget, readImportTitles]);
  // Counts the import's changes: while its disc is copied each may be a file
  // that arrived.
  const [importChanges, setImportChanges] = useState(0);
  const refreshImport = useCallback(async () => {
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
  // Titles of the disc no longer listed let go of their episodes, each as
  // whoever chose it.
  const letGo = useCallback(
    (from: typeof draft, kept: OpticalEpisodeAssignments) => {
      const gone = new Set(
        [...draftAssignments(from).keys()].filter((id) => !kept.has(id)),
      );
      for (const [origin, titles] of undecideEdits(from, gone)) {
        editTitles(origin, titles);
      }
    },
    [editTitles],
  );
  // The draft as a new listing starts from it, set before that asks for it.
  const draftNow = useRef(draft);
  useEffect(() => {
    draftNow.current = draft;
  }, [draft]);
  // What a new listing goes by, as it stands when it is asked for.
  const listingBasis = useRef<{
    titles: readonly SplitTitle[];
    /** What each title holds on screen. */
    assignments: OpticalEpisodeAssignments;
    draft: typeof draft;
    /** Whether what is picked may still change with the list. */
    open: boolean;
  }>({ titles: [], assignments: new Map(), draft, open: false });
  // What was known of the menu when the titles were listed last.
  const menuKnown = useRef("");
  const listedWithMenu = useRef("");
  useEffect(() => {
    if (!titlesImportId) return;
    const generation = ++titlesGeneration.current;
    // A film's list is never shown for a series, nor the other way round:
    // the old one goes at once, not when the new one arrives.
    const key = `${titlesImportId}:${listedFor}`;
    const shownBefore = shownFor.current;
    const sameList = shownBefore === key;
    if (shownBefore !== null && !sameList) setFolder(null);
    shownFor.current = key;
    const basis = listingBasis.current;
    const splits = splitsToList(
      splitChoice.key === key
        ? splitChoice.splits
        : draftSplits(draftNow.current),
      sameList ? basis.titles : [],
      sameList || shownBefore === null ? basis.assignments : new Map(),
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
      draftAskedFor(draftNow.current),
    )
      .then((page) => {
        if (generation !== titlesGeneration.current) return;
        setFolder(page);
        setListedSplits(splits);
        setSplitListing(false);
        // A split changed here is kept once the server lists the disc so.
        if (splitChoice.key === key && splitChoice.changed) {
          setPieces(splitsInput(splits) ?? []);
        }
        // With every title listed, episodes held by a title the disc no
        // longer lists are dropped; otherwise they hold the confirmation
        // until their title is listed again. Nothing is dropped before the
        // titles were asked for as they were chosen.
        const now = listingBasis.current;
        if (page && now.open && chosenRestored.current?.key === key) {
          const listed = assignmentsAfterListing(draftAssignments(now.draft), {
            titles: page.titles,
            hasNextPage: page.hasNextPage,
            splits,
          });
          setSplitCleared(listed.cleared);
          letGo(now.draft, listed.next);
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
    setPieces,
    letGo,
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
  // one: listed once asked for, whatever its length. One taken off the list
  // comes back. Says how asking ended, so the title's episodes are picked
  // only once it is listed.
  const listTitle = async (discTitleId: string): Promise<TitleListing> => {
    if (!titlesImportId) return "FAILED";
    const putBack = () =>
      editTitles(
        "OPERATOR",
        restoreEdits(draft, discTitleId, parseDiscTitleId(discTitleId).titleId),
      );
    if (folder?.titles.some((title) => title.id === discTitleId)) {
      putBack();
      return "LISTED";
    }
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
      // One edit: asked for from now on, and back with what it is a part of.
      editTitles("OPERATOR", [
        ...restoreEdits(
          draft,
          discTitleId,
          parseDiscTitleId(discTitleId).titleId,
        ).filter((edit) => edit.discTitleId !== discTitleId),
        askForEdit(draft, discTitleId),
      ]);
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
    setTarget((shown) => (shown?.id === targetId ? shown : null));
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
    setEpisodesLoading(true);
    void client
      .query<EpisodesResult>(
        titleEpisodeTargetsQuery,
        { id: episodesFor },
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then(({ data, error }) => {
        if (!current) return;
        setEpisodesLoading(false);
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
              ...episode,
              label: episodeTargetLabel(episode, t),
              tag: episodeTargetTag(episode),
              season,
            })),
          ),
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
  const suggestionsSaved = useRef<string | null>(null);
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
  const { menu, stopped: menuStopped } = useOpticalDiscMenu(
    titlesMode ? null : titlesImportId,
    titlesFromRead,
    // Before a read it may be fetched ahead of it.
    row?.readPhase === "NONE" ? importChanges : arrivals,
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

  // The disc's titles as they are listed: after the start of a read of chosen
  // titles, those; else every one that was not taken off the list, with the
  // parts of one that was.
  const removed = useMemo(() => draftRemoved(draft), [draft]);
  const chosenKey = importTitles.map((title) => title.discTitleId).join(";");
  const shown = useMemo<ManualDiscFolder | null>(() => {
    if (!folder) return null;
    if (titlesMode) {
      const chosen = new Set(chosenKey.split(";"));
      const titles = folder.titles.filter((title) => chosen.has(title.id));
      return { ...folder, titles, titleCount: titles.length };
    }
    if (removed.size === 0) return folder;
    return {
      ...folder,
      titles: folder.titles.filter(
        (title) =>
          !removed.has(title.id) &&
          !(title.partOf && removed.has(title.partOf.titleId)),
      ),
    };
  }, [folder, titlesMode, chosenKey, removed]);
  // The titles a suggestion can fill: neither a play-all nor one split into
  // the parts listed for it. A confirmed mapping is the operator's own.
  const confirmed = importTitles.length > 0;
  const undecided = awaitsStart || (importTitlesRead && !confirmed);
  const fillable = useMemo(() => {
    if (!shown || !undecided || titlesMode) return NO_TITLES;
    const split = listedPieces(shown.titles);
    return new Set(
      shown.titles
        .filter((title) => !title.playAll && !split.has(title.id))
        .map((title) => title.id),
    );
  }, [shown, undecided, titlesMode]);
  const suggestions = useMemo<OpticalSuggestionsView | null>(() => {
    if (!suggestionAnswer || suggestionAnswer.importId !== suggestionsFor) {
      return null;
    }
    const byTitle = suggestedEpisodes(
      suggestionAnswer.suggestions,
      new Set(episodes.map((episode) => episode.id)),
    );
    return {
      byTitle,
      origins: suggestionOrigins(suggestionAnswer.suggestions, byTitle),
    };
  }, [suggestionAnswer, suggestionsFor, episodes]);
  // What Scryer fills in is saved as its own, never over the operator's.
  useEffect(() => {
    if (!suggestions || !targetSaved || fillable.size === 0) return;
    const { assignments, filled } = fillSuggestions(
      draftDecisions(draft),
      suggestions.byTitle,
      fillable,
    );
    const edits = suggestionEdits(
      draft,
      new Map([...assignments].filter(([id]) => filled.has(id))),
    );
    // What the server did not take is not asked of it again.
    const asked = JSON.stringify([draft.titles, edits]);
    if (edits.length === 0 || suggestionsSaved.current === asked) return;
    suggestionsSaved.current = asked;
    editTitles("SUGGESTED", edits);
  }, [draft, suggestions, targetSaved, fillable, editTitles]);

  const confirmedKey = importTitles
    .map((title) => `${title.discTitleId}:${title.episodeIds.join(",")}`)
    .join(";");
  const chosen = useMemo(() => draftAssignments(draft), [draft]);
  const filled = useMemo(() => draftFilled(draft), [draft]);
  // A confirmed mapping is locked and shown as the server holds it; it may
  // change only while the application takes a new confirmation. One that was
  // left changed and not confirmed is open still.
  const mappingChangeable =
    row !== null && !titlesMode && opticalCanConfirm(row, 1, importTitles);
  const mappingLeftChanged =
    chosen.size > 0 &&
    chosenTitlesKey(
      [...chosen].map(([discTitleId, episodeIds]) => ({
        discTitleId,
        episodeIds,
      })),
    ) !== chosenTitlesKey(importTitles);
  const mappingLocked =
    mapsEpisodes &&
    confirmedKey !== "" &&
    !(mappingChangeable && (mappingOpened || mappingLeftChanged));
  const mapped = useMemo<OpticalEpisodeAssignments>(
    () => (mappingLocked ? opticalAssignmentsFrom(importTitles) : chosen),
    [mappingLocked, importTitles, chosen],
  );
  // Every refusal on the rows is of the mapping it was said of.
  const editMapping = (titles: readonly OpticalDraftTitleInput[]) => {
    setMappingRefusal(null);
    setSplitCleared([]);
    editTitles("OPERATOR", titles);
  };
  const mappingOpen =
    mapsEpisodes &&
    (awaitsStart || (importTitlesRead && !titlesMode && !mappingLocked));
  useEffect(() => {
    listingBasis.current = {
      titles: folder?.titles ?? [],
      assignments: mapped,
      draft,
      open: mappingOpen,
    };
  }, [folder, mapped, draft, mappingOpen]);
  // The titles chosen earlier are asked for once as they were chosen: a run
  // of chapters by its id, since its title was split here, and a whole title
  // whole, though the menu splits it. What is on the disc no more is dropped.
  const listKey = `${titlesImportId ?? ""}:${listedFor}`;
  useEffect(() => {
    if (!mapsEpisodes || !folder || splitListing) return;
    const restored = chosenRestored.current;
    if (
      restored?.key === listKey &&
      (restored.confirmed || confirmedKey === "")
    ) {
      return;
    }
    chosenRestored.current = { key: listKey, confirmed: confirmedKey !== "" };
    const listed = new Set(folder.titles.map((title) => title.id));
    const held = [
      ...new Set([
        ...importTitles.map((title) => title.discTitleId),
        ...chosen.keys(),
      ]),
    ];
    const splits = splitsOfIds(held);
    for (const titleId of splits.keys()) {
      const whole = held.every((id) => {
        const parsed = parseDiscTitleId(id);
        return (
          parsed.kind !== "CHAPTERS" ||
          parsed.titleId !== titleId ||
          listed.has(id)
        );
      });
      if (whole) splits.delete(titleId);
    }
    const pieces = listedPieces(folder.titles);
    for (const id of held) {
      if (pieces.has(id) && !splits.has(id)) splits.set(id, WHOLE_TITLE);
    }
    if (splits.size > 0) {
      setSplitChoice((current) => ({
        key: listKey,
        splits: new Map([
          ...(current.key === listKey ? current.splits : draftSplits(draft)),
          ...splits,
        ]),
        changed: null,
      }));
      return;
    }
    if (mappingOpen) {
      const { next, cleared } = assignmentsAfterListing(chosen, {
        titles: folder.titles,
        hasNextPage: titlesPage.hasNextPage,
        splits: listedSplits,
      });
      if (cleared.length > 0) setSplitCleared(cleared);
      letGo(draft, next);
    }
  }, [
    mapsEpisodes,
    confirmedKey,
    folder,
    splitListing,
    listKey,
    importTitles,
    chosen,
    draft,
    mappingOpen,
    titlesPage.hasNextPage,
    listedSplits,
    letGo,
  ]);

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
  const film = useMemo(() => draftFilm(draft), [draft]);
  const selection = useMemo<ManualDiscSelection | null>(() => {
    const picked = film ? film.titleId : defaultTitleId;
    return picked ? { titleId: picked, episodeMappings: [] } : null;
  }, [film, defaultTitleId]);
  const pickFilm = (discTitleId: string | null) =>
    editTitles("OPERATOR", filmEdits(draft, discTitleId));
  // The application's own pick is saved as such while nobody chose.
  const automaticTitleId =
    undecided && !titlesMode && targetSaved && target?.id === targetId
      ? mapsEpisodes
        ? null
        : (shown?.automaticTitleId ?? null)
      : null;
  useEffect(() => {
    if (automaticTitleId === null || film?.origin === "OPERATOR") return;
    if (film?.titleId === automaticTitleId) return;
    if (automaticPickSaved.current === automaticTitleId) return;
    automaticPickSaved.current = automaticTitleId;
    editTitles("SUGGESTED", filmEdits(draft, automaticTitleId));
  }, [automaticTitleId, film, draft, editTitles]);

  const previews = useOpticalPreviews(row?.id ?? null, noPreviews === null);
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
  const earlyPreviews = useOpticalEarlyPreviews(
    choosing && row?.state === "OPEN" ? titlesImportId : null,
    row?.readPhase ?? null,
    importChanges,
  );
  const filmStills = selectedTitle
    ? earlyStills(earlyPreviews, selectedTitle)
    : [];
  const filmPreviewsNotice = selectedTitle
    ? titlePreviewsNoticeKey(
        filmPreviewsUnavailable,
        earlyPreviews,
        selectedTitle,
      )
    : null;
  const mappingWhole = opticalMappingConfirmable(
    discTitleIds,
    mapped,
    seasonOf,
  );
  // Which titles a film and a series offer differ, so nothing starts before
  // the library title is known.
  const targetKnown =
    targetId !== null && target !== null && target?.id === targetId;
  // Everything the import needs is chosen, which comes before its read.
  const startable =
    awaitsStart &&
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
    if (titles === null) return null;
    return {
      importId: row.id,
      titleId: targetId,
      qualityProfileId: draft.qualityProfileId,
      titles,
      answers,
    };
  };
  const [startsRefused, setStartsRefused] = useState(0);
  const startCheck = useOpticalStartCheck(
    startArguments(),
    importChanges + startsRefused,
  );

  // What the read copies: decided once it started, else as the check says.
  const readCopies =
    row !== null && !awaitsStart
      ? row.copyMode
      : (startCheck?.copyMode ?? null);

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

  // Start the read with the chosen titles, so they import on their own once
  // it ends.
  const start = async () => {
    if (!row || !targetId) return;
    const titles = chosenTitles();
    if (titles.length === 0) return;
    setStarting(true);
    try {
      const ok = await startRead(
        row.id,
        targetId,
        {
          qualityProfileId: draft.qualityProfileId,
          titles,
          answers: opticalAnswersToSend(row, draftAnswers, readCopies),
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
              titles: JSON.stringify(titles),
            });
          }
          setStartsRefused((count) => count + 1);
          return true;
        },
      );
      if (ok) setDraftAnswers(null);
    } finally {
      setStarting(false);
    }
  };

  // Answers given before the start, or with a new choice of titles, are
  // saved as they are given; those of an import under way with "Save".
  const changeAnswers = (next: OpticalImportAnswersInput) => {
    setStartRefusal(null);
    setDraftAnswers(next);
    if (!row || (!awaitsStart && !confirmingTitles)) return;
    const save = opticalAnswersToSend(row, next, readCopies);
    if (!save) return;
    void answer(save).then(() =>
      setDraftAnswers((current) => (current === next ? null : current)),
    );
  };

  const saveAnswers = async () => {
    if (!row) return;
    setSavingAnswers(true);
    try {
      // A refusal is said where every other edit's is.
      if (!(await answer(answers))) return;
      setDraftAnswers(null);
      setChangingAnswers(false);
      await readImportTitles();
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
      await settled();
      const { error } = await client
        .mutation(confirmOpticalImportMutation, {
          importId: row.id,
          titles,
          answers: opticalAnswersToSend(row, draftAnswers, readCopies),
        })
        .toPromise();
      if (error) throw error;
      setDraftAnswers(null);
      setChangingAnswers(false);
      await load(row.id);
      await readImportTitles();
      setMappingOpened(false);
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
  // Why the whole disc is read though single titles were chosen.
  const scanFailure =
    row !== null &&
    row.state === "OPEN" &&
    row.titleId !== null &&
    row.readPhase !== "READY" &&
    row.titleScan === "FAILED"
      ? opticalAttentionMessage(row.titleScanCode, t)
      : null;
  // A start asked for before that ended without a read.
  const startFailure = awaitsStart
    ? opticalAttentionMessage(row.attentionCode, t)
    : null;
  const standing = row
    ? [
        ...opticalReadAttemptLines(row, t, (at) =>
          formatUiTime(at, dateTimeFormat),
        ),
        ...(titleStages ? [titleStages] : []),
        ...(scanFailure ? [scanFailure] : []),
      ]
    : [];
  // The library title comes first, and can change until the read starts.
  const titleChangeable =
    row !== null &&
    row.titleId === null &&
    !startPending &&
    (presentation?.status === "inspecting" ||
      presentation?.status === "inspected");
  const choosesTitle =
    titleChangeable && (changingTitle || (targetId === null && !targetHidden));
  const chooseLibraryTitle = (chosen: string) => {
    setChangingTitle(false);
    if (chosen === targetId) return;
    // Another title's episodes, profile and pick are not its own: the draft
    // lets go of them with the title.
    setStartRefusal(null);
    setMappingRefusal(null);
    setSplitCleared([]);
    automaticPickSaved.current = null;
    saveTarget(chosen, null);
  };

  // The title the dialog was opened from, where none was picked before. Saved
  // once: a refusal of it leaves none picked again.
  const takesSuggested =
    titleChangeable && draft.titleId === null && !targetHidden
      ? suggestedTitleId
      : null;
  const suggestedSaved = useRef<string | null>(null);
  useEffect(() => {
    if (takesSuggested === null || suggestedSaved.current === takesSuggested) {
      return;
    }
    suggestedSaved.current = takesSuggested;
    saveTarget(takesSuggested, null);
  }, [takesSuggested, saveTarget]);

  const readAgain = async () => {
    if (!row?.titleId) return;
    setReadingAgain(true);
    try {
      await startRead(row.id, row.titleId, {}, (error) => {
        // A file came to a chosen episode since: ask what to do with it.
        if (
          opticalRefusalReason(error) === "OPTICAL_EXISTING_FILES_UNANSWERED"
        ) {
          setChangingAnswers(true);
        }
        return false;
      });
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
  const removedTitles = useMemo(
    () =>
      [...removed]
        .filter((id) => {
          const parent = parseDiscTitleId(id).titleId;
          return parent === id || !removed.has(parent);
        })
        .map((id) => {
          const title = folder?.titles.find((each) => each.id === id);
          return {
            id,
            label:
              title && folder
                ? discFolderTitleLabel(title, folder, t)
                : discTitleName(id, t),
          };
        }),
    [removed, folder, t],
  );
  // Its listed parts go with it, and what they held.
  const removeTitle = (discTitleId: string) =>
    editMapping(
      removeEdits(
        draft,
        discTitleId,
        (folder?.titles ?? [])
          .filter((title) => title.partOf?.titleId === discTitleId)
          .map((title) => title.id),
      ),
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

  // An import that ended because another already has its disc gives way to
  // that one; nobody cancelled it.
  const otherImportId = row?.sameDiscImportId ?? null;
  const cancelledHere = row?.state === "CANCELLED" && otherImportId === null;
  const endings = useRef({ onCancelled, onOtherImport });
  useEffect(() => {
    endings.current = { onCancelled, onOtherImport };
  });
  useEffect(() => {
    if (otherImportId !== null) endings.current.onOtherImport(otherImportId);
    else if (cancelledHere) endings.current.onCancelled();
  }, [cancelledHere, otherImportId]);

  // One mark for the whole dialog while anything in it is read or sent.
  const busy =
    (row === null && loadFailure === null) ||
    row?.readPhase === "NAVIGATING" ||
    chooserLoading ||
    splitListing ||
    loadingMoreTitles ||
    episodesLoading ||
    suggestionAnswer?.status === "LOADING" ||
    menuTextAwaited ||
    (!choosesTitle &&
      !titlesMode &&
      titlesImportId !== null &&
      ((menu === null && menuStopped === null) ||
        (menu !== null &&
          menu.fetchingAhead &&
          menu.status !== "AVAILABLE"))) ||
    previewsPending(previews.previews) ||
    startPending ||
    confirming ||
    savingAnswers ||
    readingAgain ||
    choosingReader ||
    retrying !== null ||
    accepting !== null ||
    cancelling;
  const leads = confirmable || awaitsStart;

  return (
    <DialogContent
      id="optical-import-dialog"
      className={cn(
        // The header and footer stay in view; only the body scrolls.
        "flex max-h-[calc(100dvh-2rem)] flex-col overflow-hidden sm:max-w-3xl",
        // A series maps titles under the disc's menu, which needs the room.
        // It grows and shrinks at its foot, so the menu stays where the
        // operator is clicking.
        mapsEpisodes &&
          !choosesTitle &&
          (menuEnlarged
            ? "top-4 translate-y-0 lg:max-w-[calc(100%-2rem)]"
            : "top-4 translate-y-0 lg:max-w-[min(80rem,calc(100%-2rem))]"),
      )}
      aria-describedby={undefined}
    >
      <DialogHeader>
        <DialogTitle className="flex items-center gap-2">
          {row?.discLabel ?? t("optical.importView.title")}
          <span role="status" className="flex h-4 w-4 shrink-0">
            {busy ? (
              <>
                <LoadingMark className="h-4 w-4" />
                <span className="sr-only">{t("label.loading")}</span>
              </>
            ) : null}
          </span>
        </DialogTitle>
      </DialogHeader>
      <div
        id="optical-import-body"
        className="-mx-6 min-h-0 flex-1 overflow-y-auto px-6 py-1 [scrollbar-gutter:stable]"
      >
        {loadFailure !== null ? (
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
        ) : row === null || presentation === null ? null : choosesTitle ? (
          <OpticalTitleChooser
            id="optical-import-choose-title"
            discLabel={row.discLabel}
            currentTitleId={targetId}
            onLoadingChange={setChooserLoading}
            onChoose={chooseLibraryTitle}
          />
        ) : targetHidden && row.state === "OPEN" ? (
          <section
            id="optical-import-target-hidden"
            className={cn(
              PANEL_INSET_CLASS,
              "flex flex-wrap items-center gap-3 p-3 text-sm",
            )}
          >
            <p className="min-w-0 text-muted-foreground">
              {t("optical.film.targetHidden")}
            </p>
            {titleChangeable ? (
              <Button
                id="optical-import-target-hidden-change"
                type="button"
                variant="outline"
                size="sm"
                className="ml-auto shrink-0"
                onClick={() => setChangingTitle(true)}
              >
                {t("optical.mapping.change")}
              </Button>
            ) : null}
            <OpticalStandingLines
              id="optical-import-target-hidden-standing"
              lines={standing}
            />
          </section>
        ) : (
          <div className="space-y-4 text-sm">
            <div
              className={cn(
                "grid gap-3",
                target !== null &&
                  !readFailed &&
                  !awaitsStart &&
                  "sm:grid-cols-2",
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
                  onChange={
                    titleChangeable ? () => setChangingTitle(true) : undefined
                  }
                />
              ) : null}
              {readFailed || awaitsStart ? null : (
                <OpticalReadBanner
                  id="optical-import-read"
                  presentation={presentation}
                  overall={row.progress.state}
                  progress={progress}
                  lines={standing}
                />
              )}
            </div>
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
            {titleId !== null && discPlaceKey ? (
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
            <OpticalTitlesWithheld
              id="optical-import-withheld"
              titles={withheld}
            />
            {suggestionAnswer?.status === "OTHER_TITLE" &&
            suggestionAnswer.importId === suggestionsFor ? (
              <p
                id="optical-import-other-title"
                className="text-xs text-[var(--scry-warning-text)]"
              >
                {t("optical.suggestions.otherTitle")}
              </p>
            ) : null}
            {shown && mapsEpisodes && row.state === "OPEN" ? (
              <OpticalSeriesMapping
                id="optical-import-mapping"
                showMenu={!titlesMode}
                menu={menu}
                menuStopped={menuStopped}
                menuNav={menuNav}
                onMenuNavChange={setMenuNav}
                menuEnlarged={menuEnlarged}
                onMenuEnlargedChange={setMenuEnlarged}
                previews={previews}
                previewsUnavailable={noPreviews}
                previewAvailability={previewAvailability}
                earlyPreviews={earlyPreviews}
                titles={mappingTitles}
                removed={titlesMode ? [] : removedTitles}
                episodes={episodes}
                assignments={mapped}
                filled={mappingLocked ? undefined : filled}
                locked={
                  mappingLocked ||
                  startPending ||
                  (titlesMode && titleId !== null)
                }
                refusal={mappingRefusal}
                onChangeConfirmed={
                  mappingChangeable
                    ? () => {
                        // An import confirmed without a draft gives it one.
                        if (chosen.size === 0) {
                          editMapping(
                            importTitles.map((title) =>
                              episodesEdit(title.discTitleId, title.episodeIds),
                            ),
                          );
                        }
                        setMappingOpened(true);
                      }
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
                            ? new Map([...listedSplits, ...splitChoice.splits])
                            : listedSplits,
                        refusal: splitRefusal,
                        menuAvailable: menu?.status === "AVAILABLE",
                        cleared: splitCleared,
                        onSplit: changeSplit,
                        onFollowMenu: (titleId) => changeSplit(titleId, null),
                      }
                }
                onChoose={(discTitleId, episodeIds) =>
                  editMapping([episodesEdit(discTitleId, episodeIds)])
                }
                onRemove={removeTitle}
                onRestore={(discTitleId) => void listTitle(discTitleId)}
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
                    onChange={(value) => pickFilm(value?.titleId ?? null)}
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
                      stopped={menuStopped}
                      titles={menuTitles}
                      selected={selectedTitles}
                      onChooseTitle={pickFilm}
                    />
                  </section>
                ) : null}
              </>
            ) : null}
            {!mapsEpisodes &&
            choosing &&
            row.state === "OPEN" &&
            filmStills.length > 0 ? (
              <OpticalEarlyStills
                id="optical-import-title-stills"
                stills={filmStills}
              />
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
            choosing &&
            filmPreviewsNotice !== null &&
            row.state === "OPEN" ? (
              <OpticalPreviewsUnavailable
                id="optical-import-previews-unavailable"
                messageKey={filmPreviewsNotice}
              />
            ) : null}
            {answering && targetKnown ? (
              <>
                <OpticalStartAnswers
                  id="optical-import-answers"
                  profiles={awaitsStart ? profiles : null}
                  profileId={draft.qualityProfileId}
                  onProfileChange={(profileId) => {
                    setStartRefusal(null);
                    if (targetId !== null) saveTarget(targetId, profileId);
                  }}
                  answers={answers}
                  onAnswersChange={changeAnswers}
                  check={startCheck}
                  copyMode={readCopies}
                  beforeStart={awaitsStart && !startPending}
                  chosen={mapsEpisodes ? mapping.length : 1}
                  labelOf={labelOf}
                  disabled={startPending || confirming || savingAnswers}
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
                copyMode={row.copyMode}
                onChange={
                  row.state === "OPEN"
                    ? () => setChangingAnswers(true)
                    : undefined
                }
              />
            ) : null}
            {startFailure && !startRefusal && !startCheck?.refusalCode ? (
              <p
                id="optical-import-start-failed"
                role="alert"
                className="text-xs text-[var(--scry-warning-text)]"
              >
                {startFailure}
              </p>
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
      <OpticalImportWatcher importId={importId} refresh={refreshImport} />
      <DialogFooter className="flex-row flex-wrap items-center justify-end">
        {row && opticalImportCanCancel(row) ? (
          <Button
            id="optical-import-cancel"
            type="button"
            variant="outline"
            className={CANCEL_BUTTON_CLASS}
            disabled={cancelling}
            onClick={() => onCancel(row)}
          >
            {t("uiAttr.Cancel_import")}
          </Button>
        ) : null}
        {choosesTitle ? (
          targetId !== null || targetHidden ? (
            <Button
              id="optical-import-keep-title"
              type="button"
              variant="outline"
              onClick={() => setChangingTitle(false)}
            >
              {t("label.back")}
            </Button>
          ) : null
        ) : (
          <>
            {confirmable ? (
              <Button
                id="optical-import-confirm"
                type="button"
                variant="primary"
                disabled={confirming}
                onClick={() => void confirm()}
              >
                {t("optical.import.confirm")}
              </Button>
            ) : null}
            {awaitsStart && !targetHidden ? (
              <Button
                id="optical-import-start"
                type="button"
                variant="primary"
                disabled={!startable || startPending}
                onClick={() => void start()}
              >
                {mapsEpisodes
                  ? t("optical.start.series", { count: mapping.length })
                  : t("optical.start.film")}
              </Button>
            ) : null}
            {leads ? null : (
              <Button
                id="optical-import-close"
                type="button"
                variant={readFailed && canReadAgain ? "outline" : "primary"}
                onClick={onClose}
              >
                {presentation !== null &&
                opticalImportRunsUnattended(presentation.status)
                  ? t("optical.import.runInBackground")
                  : t("label.close")}
              </Button>
            )}
          </>
        )}
      </DialogFooter>
    </DialogContent>
  );
}
