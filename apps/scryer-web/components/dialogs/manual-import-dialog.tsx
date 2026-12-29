import * as React from "react";
import {
  ManualDiscFolderSelectionControl,
  ManualDiscSelectionControl,
} from "./manual-disc-selection";
import type {
  ManualDiscFolder,
  ManualDiscSelection,
} from "@/lib/utils/manual-import-video-facts";
import { FileVideo } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Badge } from "@/components/ui/badge";
import {
  MediaInfoBadges,
  type MediaInfoFile,
} from "@/components/common/media-info-badges";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import {
  Table,
  TableBody,
  TableCell,
  TableCheckboxCell,
  TableCheckboxHead,
  TableCodeCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { TABLE_FRAME_CLASS } from "@/lib/utils/panel-styles";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  graphQlErrorExtension,
  hasGraphQlErrorCode,
} from "@/lib/graphql/error-message";
import {
  beginManualImportSelectionMutation,
  queueManualImportMutation,
} from "@/lib/graphql/mutations";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  hasAddedQualityProfiles,
  qualityProfileDisplayName,
  qualityProfileKeyFromSelectValue,
  qualityProfileSelectValue,
  selectableQualityProfiles,
  type TitleQualityProfile,
} from "@/lib/types/title-quality-profiles";
import { qualityProfileRefusalMessage } from "@/lib/utils/quality-profile-refusal";
import {
  TRANSCODE_DISABLED_BY_ENVIRONMENT,
  TRANSCODE_REFUSAL_KEYS,
} from "@/lib/utils/transcode-error-message";
import { type ManualImportVideoFacts } from "@/lib/utils/manual-import-video-facts";
import {
  EpisodeTargetSelect,
  type EpisodeTargetPickerLabels,
} from "@/components/common/episode-target-picker";
import {
  episodeTargetLabel,
  episodeTargetValue,
  groupEpisodesBySeason,
  seriesMovieTargetLabel,
  seriesMovieTargetValue,
} from "@/lib/utils/episode-target";
import { manualImportTargetLabels } from "@/lib/utils/episode-target-labels";
import {
  DISC_IMPORT_TARGET,
  MOVIE_IMPORT_TARGET,
  UNASSIGNED_IMPORT_TARGET,
  episodesImportTarget,
  manualImportTargetFromValue,
  manualImportTargetValue,
  sameManualImportTarget,
  type ManualImportTarget,
} from "@/lib/utils/manual-import-target";
import { manualImportVerdictsQuery } from "@/lib/graphql/queries";
import {
  MANUAL_IMPORT_VERDICT_TONES,
  chunkManualImportVerdictRequests,
  currentManualImportVerdict,
  manualImportVerdictKey,
  pendingManualImportVerdictRequests,
  type ManualImportVerdict,
  type ManualImportVerdictEstimate,
} from "@/lib/utils/manual-import-verdict";
import { isDiscImageFileName } from "@/lib/utils/manual-import-actions";
import { buildViewPath } from "@/lib/utils/routing";
import { formatByteCount } from "@/lib/utils/byte-size";
import { useNavigate } from "react-router";
import { useClient } from "urql";
import { LoadingMark } from "@/components/common/loading-mark";
import { Checkbox } from "@/components/ui/checkbox";
import { Input } from "@/components/ui/input";
import {
  afterSkippingRows,
  allRowsSelected,
  invertedRowSelection,
  mappingsToQueue,
  rowsForBulkAction,
  toggledRowSelection,
  withRowTargets,
  withRowsMatching,
} from "@/lib/utils/manual-import-row-selection";

const ARCHIVE_EXTRACTION_PLUGIN_REQUIRED_CODE =
  "ARCHIVE_EXTRACTION_PLUGIN_REQUIRED";

type FilePreview = {
  candidateId: string;
  fileName: string;
  sizeBytes: number;
  videoFacts: ManualImportVideoFacts | null;
  discFolder?: ManualDiscFolder | null;
  quality: string | null;
  parsedSeason: number | null;
  parsedEpisodes: number[];
  suggestedEpisodeId: string | null;
  suggestedEpisodeIds: string[];
  suggestedEpisodeLabel: string | null;
  suggestedSeriesMovieLinkId: string | null;
};

function mediaInfoFileForManualImport(
  facts: ManualImportVideoFacts,
): MediaInfoFile {
  return {
    scanStatus: "scanned",
    videoCodec: facts.videoCodec,
    videoWidth: facts.videoWidth,
    videoHeight: facts.videoHeight,
    videoBitrateKbps: null,
    videoBitDepth: null,
    videoHdrFormat: null,
    videoFrameRate: null,
    videoProfile: null,
    audioCodec: facts.audioCodec,
    audioChannels: null,
    audioBitrateKbps: null,
    audioLanguages: [],
    audioStreams: facts.audioCodec
      ? [
          {
            codec: facts.audioCodec,
            channels: null,
            language: null,
            bitrateKbps: null,
          },
        ]
      : [],
    subtitleLanguages: [],
    subtitleCodecs: [],
    subtitleStreams: [],
    hasMultiaudio: false,
    durationSeconds: facts.durationSeconds,
    numChapters: null,
    containerFormat: facts.containerFormat,
  };
}

type AvailableEpisode = {
  id: string;
  titleId: string;
  collectionId: string | null;
  episodeType: string;
  episodeNumber: string | null;
  seasonNumber: string | null;
  absoluteNumber: string | null;
  title: string | null;
  monitored: boolean;
};

type AvailableSeriesMovie = {
  seriesMovieLinkId: string;
  movieTitle: string;
  year: number | null;
  runtimeMinutes: number | null;
};

type ManualImportFileMapping = {
  candidateId: string;
  qualityProfileKey?: string;
  episodeIds?: string[];
  seriesMovieLinkId?: string;
  discSelection?: import("@/lib/utils/manual-import-video-facts").ManualDiscSelection;
};

// A disc image, or the clip that stands for a Blu-ray folder: its target is
// a disc selection, never the shared movie or episode target.
function isDiscRow(file: FilePreview): boolean {
  return isDiscImageFileName(file.fileName) || file.discFolder != null;
}

// The target a file's preview suggests, or "unassigned" when it suggests none.
function suggestedTarget(file: FilePreview): ManualImportTarget {
  if (isDiscRow(file)) return UNASSIGNED;
  const suggestedEpisodeIds =
    file.suggestedEpisodeIds.length > 0
      ? file.suggestedEpisodeIds
      : file.suggestedEpisodeId
        ? [file.suggestedEpisodeId]
        : [];
  if (suggestedEpisodeIds.length > 0)
    return episodesImportTarget(suggestedEpisodeIds);
  if (file.suggestedSeriesMovieLinkId) {
    return {
      kind: "seriesMovie",
      seriesMovieLinkId: file.suggestedSeriesMovieLinkId,
    };
  }
  return UNASSIGNED;
}

// Below `sm` the four fixed columns are wider than the screen, so each file
// stacks beside its checkbox: name, then size and quality on one line, then
// the target picker.
const MOBILE_ROW_CLASS =
  "data-[state=selected]:bg-[var(--scry-rowHover)] max-sm:grid max-sm:grid-cols-[1.25rem_auto_minmax(0,1fr)] max-sm:items-center max-sm:gap-x-2.5 max-sm:gap-y-2 max-sm:py-3";
const MOBILE_BAR_BUTTON_CLASS = "max-sm:grow max-sm:px-2 max-sm:text-xs";

const UNASSIGNED = UNASSIGNED_IMPORT_TARGET;

type ManualImportTargetSelectProps = {
  candidateId: string;
  value: string;
  groupedEpisodes: ReadonlyMap<number, AvailableEpisode[]>;
  seriesMovies: readonly AvailableSeriesMovie[];
  targetLabels: ReadonlyMap<string, string>;
  labels: EpisodeTargetPickerLabels;
  onChange: (candidateId: string, value: string) => void;
};

const ManualImportTargetSelect = React.memo(function ManualImportTargetSelect({
  candidateId,
  onChange,
  ...rest
}: ManualImportTargetSelectProps) {
  const handleChange = React.useCallback(
    (value: string) => onChange(candidateId, value),
    [candidateId, onChange],
  );
  return (
    <EpisodeTargetSelect
      triggerId={selectorId("activity-manual-import-assign", candidateId)}
      idPrefix="activity-manual-import"
      onChange={handleChange}
      {...rest}
    />
  );
});

type Props = {
  facet: string | null;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  titleId: string;
  titleName: string;
  clientId: string;
  clientType: string;
  downloadClientItemId: string;
  /** The title's quality profiles; a choice per file appears when it has added ones. */
  qualityProfiles?: readonly TitleQualityProfile[] | null;
  onImportQueued?: () => void;
};

export function ManualImportDialog({
  facet,
  open,
  onOpenChange,
  titleId,
  titleName,
  clientId,
  clientType,
  downloadClientItemId,
  qualityProfiles,
  onImportQueued,
}: Props) {
  const client = useClient();
  const navigate = useNavigate();
  const setGlobalStatus = useGlobalStatus();
  const t = useTranslate();
  const [loading, setLoading] = React.useState(false);
  const [extractingArchives, setExtractingArchives] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);
  const [archivePluginRequired, setArchivePluginRequired] =
    React.useState(false);
  const [archiveExtractionNeeded, setArchiveExtractionNeeded] =
    React.useState(false);
  const [files, setFiles] = React.useState<FilePreview[]>([]);
  const [episodes, setEpisodes] = React.useState<AvailableEpisode[]>([]);
  const [seriesMovies, setSeriesMovies] = React.useState<
    AvailableSeriesMovie[]
  >([]);
  const [mappings, setMappings] = React.useState<
    Record<string, ManualImportTarget>
  >({});
  // A file's quality profile, as a select value; absent keeps the download's.
  const [profileChoices, setProfileChoices] = React.useState<
    Record<string, string>
  >({});
  // The same choices as the keys the server takes, for the verdict requests.
  const profileKeys = React.useMemo(
    () =>
      Object.fromEntries(
        Object.entries(profileChoices).map(([candidateId, choice]) => [
          candidateId,
          qualityProfileKeyFromSelectValue(choice),
        ]),
      ),
    [profileChoices],
  );
  const profileOptions = hasAddedQualityProfiles(qualityProfiles)
    ? selectableQualityProfiles(qualityProfiles)
    : [];
  const [discSelections, setDiscSelections] = React.useState<
    Record<string, ManualDiscSelection>
  >({});
  const [selectionId, setSelectionId] = React.useState<string | null>(null);
  const [importing, setImporting] = React.useState(false);
  const [verdicts, setVerdicts] = React.useState<
    Record<string, ManualImportVerdictEstimate>
  >({});
  // The mapping each file's estimate was last asked for, so a change asks
  // only about the files it touched.
  const requestedVerdicts = React.useRef<Record<string, string>>({});

  React.useEffect(() => {
    // A new selection starts a new record. An answer for the selection it
    // replaced still holds the old record and is dropped.
    requestedVerdicts.current = {};
    setVerdicts({});
  }, [selectionId]);

  // Estimated upgrade verdicts follow the target each file is mapped to.
  // Display only: the import decides again on the landed file.
  React.useEffect(() => {
    if (!selectionId || facet === "MOVIE") return;
    const requested = requestedVerdicts.current;
    const requests = pendingManualImportVerdictRequests(
      mappings,
      requested,
      profileKeys,
    );
    if (requests.length === 0) return;
    const keys = new Map(
      requests.map((request) => [
        request.candidateId,
        manualImportVerdictKey(request.episodeIds, request.qualityProfileKey),
      ]),
    );
    for (const [candidateId, key] of keys) {
      requested[candidateId] = key;
    }
    for (const chunk of chunkManualImportVerdictRequests(requests)) {
      void client
        .query(
          manualImportVerdictsQuery,
          { selectionId, files: chunk },
          { requestPolicy: "network-only" },
        )
        .toPromise()
        .then(({ data, error: queryError }) => {
          if (requestedVerdicts.current !== requested) return;
          if (queryError || !data) {
            // Let the next change ask again about this batch's files.
            for (const { candidateId } of chunk) {
              if (requested[candidateId] === keys.get(candidateId)) {
                delete requested[candidateId];
              }
            }
            return;
          }
          setVerdicts((previous) => {
            const next = { ...previous };
            for (const row of data.manualImportVerdicts as {
              candidateId: string;
              episodeIds: string[];
              verdict: ManualImportVerdict | null;
            }[]) {
              const key = keys.get(row.candidateId);
              if (key === undefined) continue;
              // The file was remapped while this was in flight; the answer
              // for its current mapping must not be replaced by this one.
              if (requested[row.candidateId] !== key) continue;
              next[row.candidateId] = {
                key,
                verdict: row.verdict,
                episodeCount: row.episodeIds.length,
              };
            }
            return next;
          });
        });
    }
  }, [client, facet, mappings, profileKeys, selectionId]);
  // Rows a bulk action works on. Queueing still follows each row's target.
  const [selectedRows, setSelectedRows] = React.useState<Set<string>>(
    () => new Set(),
  );
  const [rowFilterText, setRowFilterText] = React.useState("");

  const setImportError = React.useCallback(
    (err: unknown, fallback: string) => {
      if (hasGraphQlErrorCode(err, ARCHIVE_EXTRACTION_PLUGIN_REQUIRED_CODE)) {
        setArchivePluginRequired(true);
        setError(t("manualImport.archivePluginRequired"));
        return;
      }

      setArchivePluginRequired(false);
      // A disc pick on a server whose host turned transcoding off.
      if (
        graphQlErrorExtension(err, "VALIDATION_ERROR", "reason") ===
        TRANSCODE_DISABLED_BY_ENVIRONMENT
      ) {
        setError(t(TRANSCODE_REFUSAL_KEYS[TRANSCODE_DISABLED_BY_ENVIRONMENT]));
        return;
      }
      setError(qualityProfileRefusalMessage(err, qualityProfiles, fallback, t));
    },
    [qualityProfiles, t],
  );

  const openArchivePluginSettings = React.useCallback(() => {
    onOpenChange(false);
    navigate(buildViewPath("settings", "downloadClients"));
  }, [navigate, onOpenChange]);

  const loadPreview = React.useCallback(
    (extractArchives = false) => {
      setLoading(true);
      setExtractingArchives(extractArchives);
      setError(null);
      setArchivePluginRequired(false);
      return client
        .mutation(beginManualImportSelectionMutation, {
          input: {
            clientId,
            clientType,
            downloadClientItemId,
            titleId,
            extractArchives,
          },
        })
        .toPromise()
        .then(({ data, error: queryError }) => {
          if (queryError) throw queryError;
          const preview = data.beginManualImportSelection;
          setSelectionId(preview.selectionId);
          setFiles(preview.files);
          setEpisodes(preview.availableEpisodes);
          setSeriesMovies(preview.availableSeriesMovies ?? []);
          setArchiveExtractionNeeded(Boolean(preview.archiveExtractionNeeded));
          // Initialize mappings from suggested matches
          const initial: Record<string, ManualImportTarget> = {};
          for (const file of preview.files) {
            initial[file.candidateId] = suggestedTarget(file);
          }
          setMappings(initial);
          setDiscSelections({});
          setSelectedRows(new Set());
        })
        .catch((err: unknown) => {
          setArchiveExtractionNeeded(false);
          setImportError(err, t("error.fallback.failedToLoadPreview"));
        })
        .finally(() => {
          setLoading(false);
          setExtractingArchives(false);
        });
    },
    [
      client,
      clientId,
      clientType,
      downloadClientItemId,
      setImportError,
      t,
      titleId,
    ],
  );

  // Load preview when dialog opens.
  React.useEffect(() => {
    if (!open) {
      setFiles([]);
      setEpisodes([]);
      setSeriesMovies([]);
      setMappings({});
      setProfileChoices({});
      setDiscSelections({});
      setSelectedRows(new Set());
      setRowFilterText("");
      setSelectionId(null);
      setError(null);
      setArchivePluginRequired(false);
      setArchiveExtractionNeeded(false);
      setExtractingArchives(false);
      return;
    }

    void loadPreview();
  }, [loadPreview, open]);

  const pickerLabels = React.useMemo(() => manualImportTargetLabels(t), [t]);
  const bulkPickerLabels = React.useMemo(
    () => ({
      ...pickerLabels,
      selectPlaceholder: t("queue.manualImportAssignSelected"),
    }),
    [pickerLabels, t],
  );
  const groupedEpisodes = React.useMemo(
    () => groupEpisodesBySeason(episodes),
    [episodes],
  );
  const targetLabels = React.useMemo(() => {
    const labels = new Map<string, string>([
      [manualImportTargetValue(UNASSIGNED), t("mediaInfo.discSkip")],
    ]);
    seriesMovies.forEach((movie) => {
      labels.set(
        seriesMovieTargetValue(movie.seriesMovieLinkId),
        seriesMovieTargetLabel(movie, t),
      );
    });
    episodes.forEach((episode) => {
      labels.set(
        episodeTargetValue([episode.id]),
        episodeTargetLabel(episode, t),
      );
    });
    return labels;
  }, [episodes, seriesMovies, t]);
  const handleMappingChange = React.useCallback(
    (candidateId: string, target: ManualImportTarget) => {
      setMappings((previous) => {
        if (sameManualImportTarget(previous[candidateId], target)) {
          return previous;
        }
        return { ...previous, [candidateId]: target };
      });
    },
    [],
  );
  const handleTargetValueChange = React.useCallback(
    (candidateId: string, value: string) =>
      handleMappingChange(candidateId, manualImportTargetFromValue(value)),
    [handleMappingChange],
  );
  const handleDiscSelectionChange = React.useCallback(
    (candidateId: string, selection: ManualDiscSelection | null) => {
      setDiscSelections((previous) => {
        const next = { ...previous };
        if (selection) next[candidateId] = selection;
        else delete next[candidateId];
        return next;
      });
      handleMappingChange(
        candidateId,
        selection ? DISC_IMPORT_TARGET : UNASSIGNED,
      );
    },
    [handleMappingChange],
  );

  // One click fills the selected files, or every file when none is selected,
  // with what the preview resolved for it — the whole set for a file that
  // holds several episodes. A disc the user already mapped keeps its own
  // selection.
  const applySuggestions = React.useCallback(() => {
    setMappings((previous) =>
      withRowTargets(
        previous,
        rowsForBulkAction(files, selectedRows),
        (file) =>
          discSelections[file.candidateId] ? null : suggestedTarget(file),
        sameManualImportTarget,
      ),
    );
  }, [discSelections, files, selectedRows]);

  const skipSelectedRows = React.useCallback(() => {
    const rows = rowsForBulkAction(files, selectedRows);
    const skipped = afterSkippingRows(
      mappings,
      rows,
      UNASSIGNED,
      sameManualImportTarget,
    );
    setMappings(skipped.mappings);
    setDiscSelections((previous) => {
      if (!rows.some((row) => previous[row.candidateId])) return previous;
      const next = { ...previous };
      for (const row of rows) delete next[row.candidateId];
      return next;
    });
    setSelectedRows(skipped.selected);
  }, [files, mappings, selectedRows]);

  // A disc's target comes from its own disc selection, so the shared target
  // leaves disc rows as they are.
  const assignTargetToSelectedRows = React.useCallback(
    (value: string) => {
      const target = manualImportTargetFromValue(value);
      setMappings((previous) =>
        withRowTargets(
          previous,
          rowsForBulkAction(files, selectedRows),
          (file) => (isDiscRow(file) ? null : target),
          sameManualImportTarget,
        ),
      );
    },
    [files, selectedRows],
  );

  const toggleRow = React.useCallback((candidateId: string) => {
    setSelectedRows((previous) => toggledRowSelection(previous, candidateId));
  }, []);

  // With rows selected, only the selected rows that have a target are queued;
  // with none selected, every row that has a target is.
  const queuedMappings = React.useMemo(
    () =>
      mappingsToQueue(
        mappings,
        selectedRows,
        UNASSIGNED,
        sameManualImportTarget,
      ),
    [mappings, selectedRows],
  );
  const assignedCount = queuedMappings.length;

  const handleImport = React.useCallback(async () => {
    const fileMappings = queuedMappings.flatMap<ManualImportFileMapping>(
      ([candidateId, target]) => {
        const choice = profileChoices[candidateId];
        // No choice keeps the profile the download was grabbed for.
        const profile = choice
          ? { qualityProfileKey: qualityProfileKeyFromSelectValue(choice) }
          : {};
        switch (target.kind) {
          case "unassigned":
            return [];
          case "movie":
            return [{ candidateId, ...profile }];
          case "disc":
            return discSelections[candidateId]
              ? [
                  {
                    candidateId,
                    discSelection: discSelections[candidateId],
                    ...profile,
                  },
                ]
              : [];
          case "episodes":
            return target.episodeIds.length > 0
              ? [{ candidateId, episodeIds: target.episodeIds, ...profile }]
              : [];
          case "seriesMovie":
            return [
              {
                candidateId,
                seriesMovieLinkId: target.seriesMovieLinkId,
                ...profile,
              },
            ];
        }
      },
    );

    if (fileMappings.length === 0 || !selectionId) return;

    setImporting(true);
    setArchivePluginRequired(false);
    try {
      const { error: mutationError } = await client
        .mutation(queueManualImportMutation, {
          input: {
            selectionId,
            files: fileMappings,
          },
        })
        .toPromise();
      if (mutationError) throw mutationError;
      setGlobalStatus(t("queue.manualImportQueued"), { level: "SUCCESS" });
      onImportQueued?.();
      onOpenChange(false);
    } catch (err: unknown) {
      setImportError(err, t("error.fallback.importFailed"));
    } finally {
      setImporting(false);
    }
  }, [
    client,
    queuedMappings,
    profileChoices,
    discSelections,
    onImportQueued,
    onOpenChange,
    setImportError,
    setGlobalStatus,
    t,
    selectionId,
  ]);

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent
        id="activity-manual-import-dialog"
        // The header and footer stay in view; only the body scrolls.
        className="flex flex-col sm:max-h-[85dvh] sm:max-w-[67.2rem] max-sm:gap-3 max-sm:p-4"
      >
        <DialogHeader className="shrink-0">
          <DialogTitle>{t("queue.manualImport")}</DialogTitle>
          <DialogDescription className="max-sm:line-clamp-2 max-sm:text-xs">
            {t("uiText.matchFilesToEpisodesOrSeriesMoviesFor")} {titleName}
          </DialogDescription>
        </DialogHeader>

        <div
          id="activity-manual-import-body"
          className="relative -mx-[var(--dialog-padding)] min-h-0 space-y-4 overflow-y-auto overscroll-contain px-[var(--dialog-padding)] py-1 max-sm:space-y-3"
        >
          {loading ? (
            <div
              id="activity-manual-import-loading"
              className="flex items-center justify-center gap-3 py-12"
            >
              <LoadingMark className="h-5 w-5 text-[var(--scry-accent-text)]" />
              <span className="text-sm text-muted-foreground">
                {extractingArchives
                  ? t("queue.manualImportExtractingArchives")
                  : t("queue.manualImportScanningFiles")}
              </span>
            </div>
          ) : error && files.length === 0 ? (
            <div
              id="activity-manual-import-error"
              className="py-8 text-center text-sm text-[var(--scry-danger-text-soft)]"
            >
              <p>{error}</p>
              {archivePluginRequired && (
                <Button
                  id="activity-manual-import-open-archive-plugin-settings"
                  variant="outline"
                  className="mt-4"
                  onClick={openArchivePluginSettings}
                >
                  {t("uiText.openDownloadClientsSettings")}
                </Button>
              )}
            </div>
          ) : (
            <>
              {files.length === 0 ? (
                archiveExtractionNeeded ? (
                  <div
                    id="activity-manual-import-archive-extraction-needed"
                    className="flex flex-col items-center gap-3 py-8 text-center"
                  >
                    <p className="text-sm text-muted-foreground">
                      {t(
                        "uiText.thisDownloadContainsArchivesExtractThemBeforeMappingMediaFiles",
                      )}
                    </p>
                    <Button
                      id="activity-manual-import-extract-archives"
                      onClick={() => void loadPreview(true)}
                    >
                      {t("uiText.extractArchivesPreview")}
                    </Button>
                  </div>
                ) : (
                  <p
                    id="activity-manual-import-empty"
                    className="py-8 text-center text-sm text-muted-foreground"
                  >
                    {t(
                      "uiText.theVideoFilesInThisDownloadDoNotHaveARecognizedExtension",
                    )}
                  </p>
                )
              ) : (
                <>
                  <div
                    id="activity-manual-import-selection-bar"
                    className="flex flex-wrap items-center gap-2 max-sm:gap-1.5"
                  >
                    <Button
                      id="activity-manual-import-select-all"
                      variant="outline"
                      size="sm"
                      className={MOBILE_BAR_BUTTON_CLASS}
                      onClick={() => setSelectedRows(allRowsSelected(files))}
                    >
                      {t("queue.manualImportSelectAll")}
                    </Button>
                    <Button
                      id="activity-manual-import-select-none"
                      variant="outline"
                      size="sm"
                      className={MOBILE_BAR_BUTTON_CLASS}
                      onClick={() => setSelectedRows(new Set())}
                      disabled={selectedRows.size === 0}
                    >
                      {t("queue.manualImportSelectNone")}
                    </Button>
                    <Button
                      id="activity-manual-import-select-invert"
                      variant="outline"
                      size="sm"
                      className={MOBILE_BAR_BUTTON_CLASS}
                      onClick={() =>
                        setSelectedRows((previous) =>
                          invertedRowSelection(files, previous),
                        )
                      }
                    >
                      {t("queue.manualImportSelectInvert")}
                    </Button>
                    <form
                      className="flex items-center gap-2 max-sm:w-full"
                      onSubmit={(event) => {
                        event.preventDefault();
                        setSelectedRows((previous) =>
                          withRowsMatching(files, previous, rowFilterText),
                        );
                      }}
                    >
                      <Input
                        id="activity-manual-import-select-matching-text"
                        enterKeyHint="done"
                        autoCapitalize="none"
                        autoCorrect="off"
                        spellCheck={false}
                        aria-label={t("queue.manualImportSelectMatchingLabel")}
                        placeholder={t("queue.manualImportSelectMatchingLabel")}
                        className="h-8 pointer-coarse:h-10 min-w-0 max-sm:flex-1 sm:w-56"
                        value={rowFilterText}
                        onChange={(event) =>
                          setRowFilterText(event.target.value)
                        }
                      />
                      <Button
                        id="activity-manual-import-select-matching"
                        type="submit"
                        variant="outline"
                        size="sm"
                        disabled={!rowFilterText.trim()}
                      >
                        {t("queue.manualImportSelectMatching")}
                      </Button>
                    </form>
                    {selectedRows.size > 0 ? (
                      <>
                        <span className="text-xs text-muted-foreground max-sm:w-full">
                          {t("queue.manualImportSelectedCount", {
                            count: selectedRows.size,
                          })}
                          {" · "}
                          {t("queue.manualImportSelectedOnlyHint")}
                        </span>
                        <Button
                          id="activity-manual-import-skip-selected"
                          variant="outline"
                          size="sm"
                          className={MOBILE_BAR_BUTTON_CLASS}
                          onClick={skipSelectedRows}
                        >
                          {t("queue.manualImportSkipSelected")}
                        </Button>
                        <div className="w-full sm:w-[280px]">
                          {facet === "MOVIE" ? (
                            <select
                              id="activity-manual-import-assign-selected"
                              aria-label={t("queue.manualImportAssignSelected")}
                              className="w-full rounded border bg-background p-2 text-sm"
                              value=""
                              onChange={(event) =>
                                assignTargetToSelectedRows(event.target.value)
                              }
                            >
                              <option value="" disabled>
                                {t("queue.manualImportAssignSelected")}
                              </option>
                              <option
                                value={manualImportTargetValue(
                                  MOVIE_IMPORT_TARGET,
                                )}
                              >
                                {t("mediaInfo.discImportMovie")}
                              </option>
                            </select>
                          ) : (
                            <EpisodeTargetSelect
                              triggerId="activity-manual-import-assign-selected"
                              idPrefix="activity-manual-import-bulk"
                              labels={bulkPickerLabels}
                              value=""
                              groupedEpisodes={groupedEpisodes}
                              seriesMovies={seriesMovies}
                              targetLabels={targetLabels}
                              onChange={assignTargetToSelectedRows}
                            />
                          )}
                        </div>
                      </>
                    ) : null}
                  </div>
                  <Table
                    id="activity-manual-import-table"
                    layout="fixed"
                    density="dense"
                    overflow="clip"
                    wrapperClassName={`overflow-hidden ${TABLE_FRAME_CLASS} max-sm:rounded-none max-sm:border-0 max-sm:bg-transparent`}
                    className="max-sm:block"
                  >
                    <TableHeader className="max-sm:hidden">
                      <TableRow>
                        <TableCheckboxHead scope="col">
                          <Checkbox
                            id="activity-manual-import-select-all-rows"
                            size="table"
                            aria-label={t("queue.manualImportSelectAll")}
                            checked={
                              selectedRows.size === 0
                                ? false
                                : selectedRows.size === files.length
                                  ? true
                                  : "indeterminate"
                            }
                            onCheckedChange={() =>
                              setSelectedRows(
                                selectedRows.size === files.length
                                  ? new Set()
                                  : allRowsSelected(files),
                              )
                            }
                          />
                        </TableCheckboxHead>
                        <TableHead scope="col">
                          {t("move.transferFilePath")}
                        </TableHead>
                        <TableHead scope="col" className="w-24 text-right">
                          {t("title.table.size")}
                        </TableHead>
                        <TableHead scope="col" className="w-24 text-center">
                          {t("facetSettings.quality")}
                        </TableHead>
                        <TableHead scope="col" className="w-[280px]">
                          {t("system.auditTarget")}
                        </TableHead>
                      </TableRow>
                    </TableHeader>
                    <TableBody className="max-sm:block">
                      {files.map((file) => (
                        <TableRow
                          key={file.candidateId}
                          data-state={
                            selectedRows.has(file.candidateId)
                              ? "selected"
                              : undefined
                          }
                          className={MOBILE_ROW_CLASS}
                          id={selectorId(
                            "activity-manual-import-file-row",
                            file.candidateId,
                          )}
                        >
                          <TableCheckboxCell className="max-sm:w-auto max-sm:self-start max-sm:p-0 max-sm:pt-0.5 max-sm:text-left">
                            <Checkbox
                              id={selectorId(
                                "activity-manual-import-row-select",
                                file.candidateId,
                              )}
                              size="table"
                              aria-label={file.fileName}
                              checked={selectedRows.has(file.candidateId)}
                              onCheckedChange={() =>
                                toggleRow(file.candidateId)
                              }
                            />
                          </TableCheckboxCell>
                          <TableCell className="max-sm:col-span-2 max-sm:p-0">
                            <div className="flex items-start gap-2">
                              <FileVideo className="mt-0.5 h-4 w-4 shrink-0 text-muted-foreground/60 max-sm:hidden" />
                              <div className="min-w-0">
                                <span className="block font-[family-name:var(--font-code)] text-xs text-card-foreground max-sm:[overflow-wrap:anywhere] sm:break-all">
                                  {file.fileName}
                                </span>
                                {file.videoFacts ? (
                                  <div className="mt-1">
                                    <MediaInfoBadges
                                      file={mediaInfoFileForManualImport(
                                        file.videoFacts,
                                      )}
                                      includeContainer
                                    />
                                  </div>
                                ) : null}
                              </div>
                            </div>
                          </TableCell>
                          <TableCodeCell className="text-right text-xs text-muted-foreground max-sm:col-start-2 max-sm:p-0 max-sm:text-left">
                            {file.sizeBytes > 0
                              ? formatByteCount(file.sizeBytes, {
                                  fractionDigits: 1,
                                })
                              : "—"}
                          </TableCodeCell>
                          <TableCell className="text-center max-sm:p-0 max-sm:text-left">
                            {file.quality ? (
                              <Badge tone="info" className="px-1.5 text-[10px]">
                                {file.quality}
                              </Badge>
                            ) : (
                              <span className="text-xs text-muted-foreground/60">
                                —
                              </span>
                            )}
                          </TableCell>
                          <TableCell className="max-sm:col-span-2 max-sm:col-start-2 max-sm:p-0">
                            {file.discFolder ? (
                              <ManualDiscFolderSelectionControl
                                folder={file.discFolder}
                                value={discSelections[file.candidateId] ?? null}
                                onChange={(selection) =>
                                  handleDiscSelectionChange(
                                    file.candidateId,
                                    selection,
                                  )
                                }
                              />
                            ) : isDiscImageFileName(file.fileName) ? (
                              <ManualDiscSelectionControl
                                disc={file.videoFacts?.disc ?? null}
                                report={file.videoFacts?.report}
                                isMovie={facet === "MOVIE"}
                                episodes={episodes.map((episode) => ({
                                  id: episode.id,
                                  label: episodeTargetLabel(episode, t),
                                }))}
                                value={discSelections[file.candidateId] ?? null}
                                onChange={(selection) =>
                                  handleDiscSelectionChange(
                                    file.candidateId,
                                    selection,
                                  )
                                }
                              />
                            ) : facet === "MOVIE" ? (
                              <select
                                aria-label={file.fileName}
                                className="rounded border bg-background p-2 text-sm max-sm:w-full"
                                value={manualImportTargetValue(
                                  mappings[file.candidateId] ?? UNASSIGNED,
                                )}
                                onChange={(event) =>
                                  handleTargetValueChange(
                                    file.candidateId,
                                    event.target.value,
                                  )
                                }
                              >
                                <option
                                  value={manualImportTargetValue(UNASSIGNED)}
                                >
                                  {t("mediaInfo.discSkip")}
                                </option>
                                <option
                                  value={manualImportTargetValue(
                                    MOVIE_IMPORT_TARGET,
                                  )}
                                >
                                  {t("mediaInfo.discImportMovie")}
                                </option>
                              </select>
                            ) : (
                              <ManualImportTargetSelect
                                candidateId={file.candidateId}
                                value={manualImportTargetValue(
                                  mappings[file.candidateId] ?? UNASSIGNED,
                                )}
                                groupedEpisodes={groupedEpisodes}
                                seriesMovies={seriesMovies}
                                targetLabels={targetLabels}
                                labels={pickerLabels}
                                onChange={handleTargetValueChange}
                              />
                            )}
                            {profileOptions.length > 0 ? (
                              <select
                                id={selectorId(
                                  "activity-manual-import-quality-profile",
                                  file.candidateId,
                                )}
                                aria-label={t(
                                  "qualityProfiles.import.fileLabel",
                                  { file: file.fileName },
                                )}
                                className="mt-1 w-full rounded border bg-background p-2 text-sm"
                                value={profileChoices[file.candidateId] ?? ""}
                                onChange={(event) => {
                                  const value = event.target.value;
                                  setProfileChoices((previous) => {
                                    const next = { ...previous };
                                    if (value) next[file.candidateId] = value;
                                    else delete next[file.candidateId];
                                    return next;
                                  });
                                }}
                              >
                                <option value="">
                                  {t("qualityProfiles.import.asDownloaded")}
                                </option>
                                {profileOptions.map((profile) => (
                                  <option
                                    key={profile.key}
                                    value={qualityProfileSelectValue(
                                      profile.key,
                                    )}
                                  >
                                    {qualityProfileDisplayName(profile, t)}
                                  </option>
                                ))}
                              </select>
                            ) : null}
                            {(() => {
                              const estimate = currentManualImportVerdict(
                                verdicts[file.candidateId],
                                mappings[file.candidateId],
                                profileKeys[file.candidateId],
                              );
                              if (!estimate?.verdict) return null;
                              return (
                                <div
                                  id={selectorId(
                                    "activity-manual-import-verdict",
                                    file.candidateId,
                                  )}
                                  data-verdict={estimate.verdict}
                                  className="mt-1 flex items-center gap-1.5"
                                >
                                  <Badge
                                    tone={
                                      MANUAL_IMPORT_VERDICT_TONES[
                                        estimate.verdict
                                      ]
                                    }
                                    className="px-1.5 text-[10px]"
                                  >
                                    {t(
                                      `queue.manualImportVerdict.${estimate.verdict}`,
                                    )}
                                  </Badge>
                                  {estimate.episodeCount > 1 ? (
                                    <span className="text-[10px] text-muted-foreground">
                                      {t("title.episodeCountOther", {
                                        count: estimate.episodeCount,
                                      })}
                                    </span>
                                  ) : null}
                                  <span className="text-[10px] italic text-muted-foreground">
                                    {t("queue.manualImportVerdictEstimated")}
                                  </span>
                                </div>
                              );
                            })()}
                          </TableCell>
                        </TableRow>
                      ))}
                    </TableBody>
                  </Table>
                </>
              )}
              {error && (
                <div
                  id="activity-manual-import-error"
                  className="text-sm text-[var(--scry-danger-text-soft)]"
                >
                  <p>{error}</p>
                  {archivePluginRequired && (
                    <Button
                      id="activity-manual-import-open-archive-plugin-settings"
                      variant="outline"
                      className="mt-3"
                      onClick={openArchivePluginSettings}
                    >
                      {t("uiText.openDownloadClientsSettings")}
                    </Button>
                  )}
                </div>
              )}
            </>
          )}
        </div>

        <DialogFooter className="shrink-0">
          {files.length > 0 ? (
            <Button
              id="activity-manual-import-apply-suggestions"
              variant="outline"
              className="sm:mr-auto"
              onClick={applySuggestions}
              disabled={importing || loading}
            >
              {selectedRows.size > 0
                ? t("queue.manualImportApplySuggestionsSelected")
                : t("queue.manualImportApplySuggestions")}
            </Button>
          ) : null}
          <Button
            id="activity-manual-import-cancel"
            variant="outline"
            onClick={() => onOpenChange(false)}
            disabled={importing}
          >
            {t("label.cancel")}
          </Button>
          <Button
            id="activity-manual-import-queue"
            onClick={() => void handleImport()}
            disabled={importing || assignedCount === 0 || loading}
          >
            {importing ? (
              <>
                <LoadingMark className="mr-2 h-4 w-4" />
                {t("uiText.queueing")}
              </>
            ) : (
              t(
                selectedRows.size > 0
                  ? "queue.manualImportQueueSelectedFiles"
                  : "queue.manualImportQueueFiles",
                { count: assignedCount },
              )
            )}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
