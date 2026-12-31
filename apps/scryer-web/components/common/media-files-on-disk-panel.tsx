import * as React from "react";
import { FileScoreSummary } from "@/components/common/score-breakdown";
import {
  RefreshScoresButton,
  useScoreRefresh,
  type ScoreRefresh,
} from "@/components/common/refresh-scores-button";
import { ReportMediaIssueDialog } from "@/components/common/report-media-issue-dialog";
import {
  Calculator,
  Captions,
  Disc3,
  File as FileIcon,
  HardDrive,
  Info,
  Layers,
  ListOrdered,
  Repeat2,
  ScanText,
  Sparkles,
  Star,
  Trash2,
  Upload,
  FileWarning,
} from "lucide-react";
import { IconButton } from "@/components/ui/icon-button";
import {
  ITEM_MENU_HOLD_CLASS,
  useItemMenu,
  useItemMenuGesture,
  type ItemMenuAsk,
  type ItemMenuEntry,
} from "@/components/ui/item-menu";
import { useQuery } from "urql";
import { subtitleGenerationAvailableQuery } from "@/lib/graphql/queries";
import { ExternalSubtitleSection } from "@/components/common/external-subtitle-section";
import {
  SubtitleGenerateDialog,
  SubtitleUploadDialog,
} from "@/components/common/subtitle-tools-dialog";
import {
  DiscTitleButton,
  DiscTitleDialog,
} from "@/components/common/disc-title-dialog";
import {
  discNeedsReview,
  discOutcome,
  hasDiscInventory,
} from "@/lib/utils/disc-review";
import {
  AudioTracksPopover,
  MediaInfoBadges,
  SubtitleTracksPopover,
  type MediaInfoFile,
} from "@/components/common/media-info-badges";
import {
  MediaInfoButton,
  MediaInfoDialog,
} from "@/components/common/media-info-dialog";
import {
  TranscodeInfoButton,
  TranscodeInfoDialog,
} from "@/components/common/transcode-info-dialog";
import {
  OriginalReplacedBadge,
  TranscodeFileButton,
  TranscodeFileDialog,
} from "@/components/common/transcode-file-dialog";
import { useTranscodingAvailable } from "@/lib/hooks/use-transcoding-available";
import {
  audioStreamsForFile,
  formatMediaFileSize,
  hasNoSubtitles,
  mediaFileBaseName,
} from "@/lib/utils/media-info-format";
import { SubtitleSearchModal } from "@/components/views/subtitle-search-modal";
import { useSubsystemOffered } from "@/lib/subsystems/use-subsystems";
import { useAuth } from "@/lib/hooks/use-auth";
import {
  APP_PERMISSIONS,
  canManageLibrarySubtitles,
  hasAppPermission,
  canReportMediaIssue,
  hasLibraryPermission,
  hasPrivilegedLibraryAccess,
  LIBRARY_PERMISSIONS,
} from "@/lib/utils/permissions";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import type { ExternalSubtitleRecord } from "@/lib/types/subtitles";
import type { UiDateTimeFormat } from "@/lib/types/settings";
import { formatUiDate } from "@/lib/utils/date-format";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  audioFormatPills,
  hdrFormatPills,
} from "@/lib/utils/media-format-pills";
import { cn } from "@/lib/utils";
import { LoadingMark } from "@/components/common/loading-mark";
import {
  groupFilesByQualityProfile,
  hasAddedQualityProfiles,
  qualityProfileDisplayName,
  type QualityProfileAssignment,
  type TitleQualityProfile,
} from "@/lib/types/title-quality-profiles";

export type MediaFileOnDisk = MediaInfoFile & {
  id: string;
  filePath: string;
  sizeBytes: number | null | undefined;
  role?: string | null;
  createdAt?: string | null;
  /** The title's quality profile the file is kept under. */
  qualityProfile?: QualityProfileAssignment | null;
};

function compactMediaValue(value: string | null | undefined): string | null {
  const trimmed = value?.trim();
  return trimmed ? trimmed : null;
}

function selectedTitleResolutionLabel(file: MediaInfoFile): string | null {
  if (compactMediaValue(file.resolution)) {
    return compactMediaValue(file.resolution);
  }
  if (file.videoHeight && file.videoHeight > 0) {
    return `${file.videoHeight}p`;
  }
  return null;
}

function selectedTitleCodecLabel(file: MediaInfoFile): string | null {
  return (
    compactMediaValue(file.videoCodecParsed) ??
    compactMediaValue(file.videoCodec)
  );
}

function selectedTitleAudioLabel(file: MediaInfoFile): string | null {
  return (
    compactMediaValue(file.audioCodecParsed) ??
    compactMediaValue(file.audioCodec)
  );
}

/** The menu is a file row's; around the rows the browser's stays. */
const FILE_ROW_SELECTOR = '[data-ui="media-file-row"]';
const FILE_MENU_ITEMS = { items: FILE_ROW_SELECTOR };

/** A file's disc inventory, for a file that is an inspected disc image. */
function discAnalysisOf(file: MediaFileOnDisk) {
  return file.analysis &&
    hasDiscInventory(file.analysis.disc, file.analysisAttempt)
    ? file.analysis
    : null;
}

/** Holds a file's score refresh until the returned function is called. */
type RegisterScoreRefresh = (
  fileId: string,
  refresh: ScoreRefresh,
) => () => void;

/** A file's score refresh button, sharing its state with the file's menu. */
function FileScoreRefreshButton({
  id,
  fileId,
  register,
}: {
  id: string;
  fileId: string;
  register: RegisterScoreRefresh;
}) {
  const refresh = useScoreRefresh();
  React.useEffect(() => register(fileId, refresh), [fileId, refresh, register]);
  return (
    <RefreshScoresButton
      single
      appearance="icon"
      id={id}
      selection={{ fileIds: [fileId] }}
      refresh={refresh}
    />
  );
}

type MediaFilesOnDiskPanelProps<TFile extends MediaFileOnDisk> = {
  title?: string;
  emptyMessage: string;
  emptyHint?: string;
  emptyAction?: React.ReactNode;
  mediaFiles: TFile[];
  /** Library the media files belong to; gates the subtitle controls. */
  libraryId: string | null;
  subtitleDownloads?: ExternalSubtitleRecord[];
  onRefreshSubtitles?: () => Promise<void> | void;
  onDeleteFile?: (fileId: string) => void;
  deletingFileIds?: ReadonlySet<string>;
  onMakePrimaryFile?: (fileId: string) => Promise<void> | void;
  primaryFileUpdatingId?: string | null;
  /** Opens the episode picker that moves a file to other episodes. */
  onAssignFileToEpisode?: (fileId: string) => void;
  /**
   * The title's quality profiles, when the caller has them: every profile the
   * title keeps files under gets a group, even before it has a file.
   */
  qualityProfiles?: readonly TitleQualityProfile[] | null;
  /** Keys of the quality profiles the title still wants a file for. */
  qualityProfileWantedKeys?: ReadonlySet<string>;
  /** Opens the dialog that moves a file to another quality profile. */
  onMoveFileToQualityProfile?: (fileId: string) => void;
  showPrimaryRoleBadge?: boolean;
  showSubtitleSearch?: boolean;
  presentation?: "default" | "selected-title";
  fileRowIdPrefix?: string;
  filePathIdPrefix?: string;
  roleIdPrefix?: string;
  subtitleSearchIdPrefix?: string;
  deleteFileIdPrefix?: string;
  makePrimaryFileIdPrefix?: string;
  assignFileIdPrefix?: string;
  moveQualityProfileIdPrefix?: string;
  discTitleIdPrefix?: string;
  mediaInfoIdPrefix?: string;
};

export function MediaFilesOnDiskPanel<TFile extends MediaFileOnDisk>({
  title,
  emptyMessage,
  emptyHint,
  emptyAction,
  mediaFiles,
  libraryId,
  subtitleDownloads = [],
  onRefreshSubtitles,
  onDeleteFile,
  deletingFileIds,
  onMakePrimaryFile,
  primaryFileUpdatingId,
  onAssignFileToEpisode,
  qualityProfiles,
  qualityProfileWantedKeys,
  onMoveFileToQualityProfile,
  showPrimaryRoleBadge = false,
  showSubtitleSearch = Boolean(onRefreshSubtitles),
  presentation = "default",
  fileRowIdPrefix = "media-file",
  filePathIdPrefix,
  roleIdPrefix,
  subtitleSearchIdPrefix = "media-file-search-subtitles",
  deleteFileIdPrefix = "media-file-delete",
  makePrimaryFileIdPrefix = "media-file-make-primary",
  assignFileIdPrefix = "media-file-assign-episode",
  moveQualityProfileIdPrefix = "media-file-move-quality-profile",
  discTitleIdPrefix = "media-file-disc-title",
  mediaInfoIdPrefix = "media-file-info",
}: MediaFilesOnDiskPanelProps<TFile>) {
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const { user } = useAuth();
  const canReport = canReportMediaIssue(user, libraryId);
  const canViewPaths = hasPrivilegedLibraryAccess(user, libraryId);
  // Queueing a transcode needs the server's system-settings permission.
  const canManageSystemSettings = hasAppPermission(
    user,
    APP_PERMISSIONS.manageSystemSettings,
  );
  const canTranscode = useTranscodingAvailable() && canManageSystemSettings;
  const [reportedFile, setReportedFile] = React.useState<{
    id: string;
    label: string;
  } | null>(null);
  const canRefreshScores = hasLibraryPermission(
    user,
    libraryId,
    LIBRARY_PERMISSIONS.manageTitles,
  );
  const [subtitleSearchTarget, setSubtitleSearchTarget] = React.useState<{
    mediaFileId: string;
    filePath: string;
  } | null>(null);
  const subtitleDownloadsByMediaFile = React.useMemo(
    () =>
      subtitleDownloads.reduce<Record<string, ExternalSubtitleRecord[]>>(
        (grouped, download) => {
          (grouped[download.mediaFileId] ??= []).push(download);
          return grouped;
        },
        {},
      ),
    [subtitleDownloads],
  );
  // Searching for a subtitle writes to the library, so the button only exists
  // for a holder of Manage Subtitles (which Manage Titles shadows, and which
  // the catalog-settings app permission overrides), matching the server guard
  // on `searchSubtitles`.
  const subtitlesOffered = useSubsystemOffered("SUBTITLES");
  const canSearchSubtitles =
    subtitlesOffered &&
    showSubtitleSearch &&
    Boolean(onRefreshSubtitles) &&
    canManageLibrarySubtitles(user, libraryId);
  // Upload and Make subtitles write a subtitle beside the file: the same
  // permission, whether or not this panel offers the search.
  const canAddSubtitles =
    subtitlesOffered && canManageLibrarySubtitles(user, libraryId);
  // One answer for every file on the page: the query is cached.
  const [{ data: generationData }] = useQuery<{
    subtitleGenerationAvailable: boolean;
  }>({ query: subtitleGenerationAvailableQuery, pause: !canAddSubtitles });
  const canGenerateSubtitles =
    canAddSubtitles && generationData?.subtitleGenerationAvailable === true;
  const selectedTitlePresentation = presentation === "selected-title";
  const orderedMediaFiles = React.useMemo(
    () =>
      mediaFiles
        .map((file, index) => ({ file, index }))
        .sort((left, right) => {
          const roleDelta =
            mediaFileRoleSortRank(left.file.role) -
            mediaFileRoleSortRank(right.file.role);
          return roleDelta !== 0 ? roleDelta : left.index - right.index;
        })
        .map(({ file }) => file),
    [mediaFiles],
  );

  // A title that keeps files under more than its main quality profile shows
  // them per profile, main first; any other title looks as it always has.
  const qualityProfileGroups = React.useMemo(
    () =>
      orderedMediaFiles.some(
        (file) => file.qualityProfile?.titleHasMultipleQualityProfiles,
      ) || hasAddedQualityProfiles(qualityProfiles)
        ? groupFilesByQualityProfile(orderedMediaFiles, qualityProfiles)
        : null,
    [orderedMediaFiles, qualityProfiles],
  );
  // Files are numbered across every quality profile group, so two files of
  // different groups never share a number.
  const groupNumberOffsets = React.useMemo(() => {
    let offset = 0;
    return (qualityProfileGroups ?? []).map((group) => {
      const start = offset;
      offset += group.files.length;
      return start;
    });
  }, [qualityProfileGroups]);
  const presentFile = (entry: TFile, ordinal: number) => {
    const reportLabel =
      mediaFileBaseName(entry.filePath) ??
      t("mediaFile.numberedVersion", { number: ordinal + 1 });
    const file: TFile = canViewPaths
      ? entry
      : { ...entry, filePath: reportLabel };
    return { reportLabel, file };
  };
  const canMoveQualityProfile =
    Boolean(onMoveFileToQualityProfile) && qualityProfileGroups !== null;

  const itemMenu = useItemMenu();
  // The dialogs a row's own buttons open for themselves, opened by its menu.
  const [menuDialog, setMenuDialog] = React.useState<{
    kind:
      | "info"
      | "transcode-info"
      | "disc"
      | "transcode"
      | "subtitle-upload"
      | "subtitle-generate";
    fileId: string;
  } | null>(null);
  const filesById = React.useMemo(() => {
    const numbered = qualityProfileGroups
      ? qualityProfileGroups.flatMap((group) => group.files)
      : orderedMediaFiles;
    return new Map(
      numbered.map((entry, ordinal) => [entry.id, { entry, ordinal }]),
    );
  }, [orderedMediaFiles, qualityProfileGroups]);
  const scoreRefreshes = React.useRef(new Map<string, ScoreRefresh>());
  const registerScoreRefresh = React.useCallback<RegisterScoreRefresh>(
    (fileId, refresh) => {
      const refreshes = scoreRefreshes.current;
      refreshes.set(fileId, refresh);
      return () => {
        refreshes.delete(fileId);
      };
    },
    [],
  );
  const fileMenuEntries = (
    file: TFile,
    reportLabel: string,
    scoreRefresh: ScoreRefresh | undefined,
  ): ItemMenuEntry[] => {
    const entries: ItemMenuEntry[] = [
      {
        kind: "action",
        id: "info",
        label: t("mediaFile.allInfo"),
        icon: Info,
        onSelect: () => setMenuDialog({ kind: "info", fileId: file.id }),
      },
    ];
    if (file.source?.kind === "TRANSCODE" && canManageSystemSettings) {
      entries.push({
        kind: "action",
        id: "transcode-info",
        label: t("transcoding.record.button"),
        icon: Sparkles,
        onSelect: () =>
          setMenuDialog({ kind: "transcode-info", fileId: file.id }),
      });
    }
    if (canSearchSubtitles) {
      entries.push({
        kind: "action",
        id: "search-subtitles",
        label: t("subtitle.search"),
        icon: Captions,
        onSelect: () =>
          setSubtitleSearchTarget({
            mediaFileId: file.id,
            filePath: file.filePath,
          }),
      });
    }
    if (canAddSubtitles) {
      entries.push({
        kind: "action",
        id: "upload-subtitle",
        label: t("subtitle.tools.upload"),
        icon: Upload,
        onSelect: () =>
          setMenuDialog({ kind: "subtitle-upload", fileId: file.id }),
      });
    }
    if (canGenerateSubtitles) {
      entries.push({
        kind: "action",
        id: "generate-subtitles",
        label: t("subtitle.generate.title"),
        icon: ScanText,
        onSelect: () =>
          setMenuDialog({ kind: "subtitle-generate", fileId: file.id }),
      });
    }
    if (canRefreshScores && scoreRefresh) {
      entries.push({
        kind: "action",
        id: "refresh-score",
        label: t("scoring.refreshOne"),
        icon: Calculator,
        disabled: scoreRefresh.pending || scoreRefresh.active,
        onSelect: () => void scoreRefresh.start({ fileIds: [file.id] }),
      });
      if (scoreRefresh.active) {
        entries.push({
          kind: "action",
          id: "refresh-score-cancel",
          label: t("label.cancel"),
          onSelect: scoreRefresh.cancel,
        });
      }
    }
    if (file.role?.toLowerCase() === "additional" && onMakePrimaryFile) {
      entries.push({
        kind: "action",
        id: "make-primary",
        label: t("mediaFile.makePrimary"),
        icon: Star,
        disabled: primaryFileUpdatingId === file.id,
        onSelect: () => void onMakePrimaryFile(file.id),
      });
    }
    if (onAssignFileToEpisode) {
      entries.push({
        kind: "action",
        id: "assign-episode",
        label: t("episodeAssign.action"),
        icon: ListOrdered,
        onSelect: () => onAssignFileToEpisode(file.id),
      });
    }
    if (canMoveQualityProfile) {
      entries.push({
        kind: "action",
        id: "move-quality-profile",
        label: t("qualityProfiles.moveAction"),
        icon: Layers,
        onSelect: () => onMoveFileToQualityProfile?.(file.id),
      });
    }
    const disc = discOutcome(discAnalysisOf(file), file.analysisAttempt);
    if (disc) {
      entries.push({
        kind: "action",
        id: "disc-title",
        label: t(
          discNeedsReview(disc)
            ? "mediaFile.discReviewAction"
            : "mediaFile.discTitle",
        ),
        icon: Disc3,
        onSelect: () => setMenuDialog({ kind: "disc", fileId: file.id }),
      });
    }
    if (canReport) {
      entries.push({
        kind: "action",
        id: "mark-bad",
        label: t("mediaFile.markBad"),
        icon: FileWarning,
        onSelect: () => setReportedFile({ id: file.id, label: reportLabel }),
      });
    }
    if (canTranscode) {
      entries.push({
        kind: "action",
        id: "transcode",
        label: t("transcoding.queue.action"),
        icon: Repeat2,
        onSelect: () => setMenuDialog({ kind: "transcode", fileId: file.id }),
      });
    }
    if (onDeleteFile) {
      entries.push(
        { kind: "separator" },
        {
          kind: "action",
          id: "delete",
          label: t("mediaFile.delete"),
          icon: Trash2,
          tone: "danger",
          disabled: deletingFileIds?.has(file.id) ?? false,
          onSelect: () => onDeleteFile(file.id),
        },
      );
    }
    return entries;
  };
  const menuGesture = useItemMenuGesture((ask: ItemMenuAsk) => {
    const row = ask.target.closest<HTMLElement>(FILE_ROW_SELECTOR);
    const found = filesById.get(row?.dataset.mediaFileId ?? "");
    if (!found) return;
    const { reportLabel, file } = presentFile(found.entry, found.ordinal);
    itemMenu.open({
      anchor: ask.anchor,
      byKeyboard: ask.byKeyboard,
      heading: reportLabel,
      label: t("title.menuActionsFor", { name: reportLabel }),
      entries: fileMenuEntries(
        file,
        reportLabel,
        scoreRefreshes.current.get(file.id),
      ),
      opener: document.getElementById(selectorId(mediaInfoIdPrefix, file.id)),
    });
  }, FILE_MENU_ITEMS);
  const menuDialogFound = menuDialog
    ? filesById.get(menuDialog.fileId)
    : undefined;
  const menuDialogFile = menuDialogFound
    ? presentFile(menuDialogFound.entry, menuDialogFound.ordinal).file
    : null;
  const menuDialogDisc = menuDialogFile ? discAnalysisOf(menuDialogFile) : null;
  const onMenuDialogOpenChange = (open: boolean) => {
    if (!open) setMenuDialog(null);
  };

  // `fileIndex` is the file's place in its group; `ordinal` its place among
  // all of the title's files.
  const renderFile = (entry: TFile, fileIndex: number, ordinal: number) => {
    const { reportLabel, file } = presentFile(entry, ordinal);
    const reportAction = canReport ? (
      <IconButton
        label={t("mediaFile.markBad")}
        aria-label={t("mediaFile.markBadFile", { file: reportLabel })}
        onClick={() => setReportedFile({ id: file.id, label: reportLabel })}
      >
        <FileWarning className="h-4 w-4" />
      </IconButton>
    ) : null;
    const downloads = subtitleDownloadsByMediaFile[file.id] ?? [];
    const role = file.role?.toLowerCase() ?? "";
    const isAdditionalFile = role === "additional";
    const isPrimaryFile = role === "primary";
    const isPromotingFile = primaryFileUpdatingId === file.id;
    const isDeletingFile = deletingFileIds?.has(file.id) ?? false;
    const discAnalysis = discAnalysisOf(file);
    const fileDate = formatMediaFileDate(file.createdAt, dateTimeFormat);
    const shownPath = file.filePath || reportLabel;
    const baseName = mediaFileBaseName(shownPath) ?? shownPath;
    // A path that ends in a separator has no name to split off.
    const shownName = shownPath.endsWith(baseName) ? baseName : shownPath;
    const PathIcon = selectedTitlePresentation ? FileIcon : HardDrive;
    const unknownLabel = t("label.unknown");
    const selectedTitleAudio = selectedTitleAudioLabel(file);
    const formatPill = (label: string) => ({
      className: "bg-[var(--scry-chip)] text-[var(--scry-muted2)]",
      label,
    });
    const selectedTitleBadges = [
      {
        className:
          "bg-[var(--scry-facet-series-bg)] text-[var(--scry-facet-series-text)]",
        label: selectedTitleResolutionLabel(file) ?? unknownLabel,
      },
      {
        className:
          "bg-[var(--scry-facet-movie-bg)] text-[var(--scry-facet-movie-text)]",
        label: selectedTitleCodecLabel(file) ?? unknownLabel,
      },
      ...hdrFormatPills(file).map(formatPill),
      ...(file.analysis?.is3D ? [formatPill("3D")] : []),
      {
        className:
          "bg-[var(--scry-facet-anime-bg)] text-[var(--scry-facet-anime-text)]",
        label: selectedTitleAudio ?? unknownLabel,
      },
      // The parsed release label can already say "TrueHD Atmos".
      ...audioFormatPills(file)
        .filter(
          (pill) =>
            !selectedTitleAudio?.toLowerCase().includes(pill.toLowerCase()),
        )
        .map(formatPill),
    ];
    const selectedTitleAudioStreams = audioStreamsForFile(file);
    const selectedTitleSubtitleStreams =
      file.subtitleStreams.length > 0
        ? file.subtitleStreams
        : Array.from(
            {
              length: Math.max(
                file.subtitleLanguages.length,
                file.subtitleCodecs.length,
              ),
            },
            (_, index) => ({
              language: file.subtitleLanguages[index] ?? null,
              codec: file.subtitleCodecs[index] ?? null,
              name: null,
              forced: false,
              default: false,
            }),
          );

    return (
      <div
        key={file.id}
        id={selectorId(fileRowIdPrefix, file.id)}
        data-ui="media-file-row"
        data-media-file-id={file.id}
        data-quality-profile-key={file.qualityProfile?.key ?? ""}
        className={cn(
          "@container/media-file text-sm",
          ITEM_MENU_HOLD_CLASS,
          selectedTitlePresentation
            ? fileIndex === 0
              ? "bg-transparent"
              : "border-t border-[var(--scry-line3)] pt-4"
            : "rounded-lg bg-card/55 px-4 py-4 max-sm:bg-transparent max-sm:px-0 max-sm:py-1",
        )}
      >
        <div className="grid grid-cols-1 items-start gap-4 @[56rem]/media-file:grid-cols-[minmax(0,1fr)_auto]">
          <div className="min-w-0 space-y-3">
            {/* The path wraps, so the icon sits beside its first line. */}
            <div className="flex items-start gap-2.5">
              <PathIcon
                className={cn(
                  "shrink-0",
                  selectedTitlePresentation
                    ? "mt-[3px] h-3.5 w-3.5 text-[var(--scry-faint)]"
                    : "mt-0.5 h-3.5 w-3.5 text-muted-foreground/60",
                )}
              />
              <p
                id={
                  filePathIdPrefix
                    ? selectorId(filePathIdPrefix, file.id)
                    : undefined
                }
                title={file.filePath || reportLabel}
                className={cn(
                  // A phone leads with the file's name, its folder below.
                  "min-w-0 leading-5 max-sm:flex max-sm:flex-col-reverse",
                  selectedTitlePresentation
                    ? "font-[family-name:var(--font-code)] text-[12px] [overflow-wrap:anywhere] text-[var(--scry-text2)]"
                    : "font-[family-name:var(--font-code)] text-sm text-muted-foreground [overflow-wrap:anywhere]",
                )}
              >
                {shownPath.length > shownName.length ? (
                  <span className="max-sm:text-[11px] max-sm:leading-4 max-sm:text-[var(--scry-faint)]">
                    {shownPath.slice(0, shownPath.length - shownName.length)}
                  </span>
                ) : null}
                <span className="max-sm:text-[13px] max-sm:font-medium max-sm:text-[var(--scry-ink2)]">
                  {shownName}
                </span>
              </p>
            </div>
            <div
              className={cn(
                "flex flex-wrap items-center gap-2",
                selectedTitlePresentation
                  ? "text-[11px] text-[var(--scry-faint)]"
                  : "text-xs text-muted-foreground/60",
              )}
            >
              {showPrimaryRoleBadge && isPrimaryFile ? (
                <span
                  id={selectorId(
                    roleIdPrefix ?? fileRowIdPrefix,
                    "primary",
                    file.id,
                  )}
                  className={cn(
                    selectedTitlePresentation
                      ? "rounded-[6px] bg-[var(--scry-success-bg)] px-2 py-0.5 text-[10.5px] font-bold text-[var(--scry-success-text)]"
                      : "rounded-full border border-[var(--scry-success-border)] bg-[var(--scry-success-bg)] px-1.5 py-0.5 text-[var(--scry-success-text)]",
                  )}
                >
                  {t("mediaFile.primary")}
                </span>
              ) : null}
              {isAdditionalFile ? (
                <span
                  id={selectorId(
                    roleIdPrefix ?? fileRowIdPrefix,
                    "additional",
                    file.id,
                  )}
                  className={cn(
                    selectedTitlePresentation
                      ? "rounded-[6px] bg-[var(--scry-info-bg)] px-2 py-0.5 text-[10.5px] font-bold text-[var(--scry-info-text)]"
                      : "rounded-full border border-[var(--scry-info-border)] bg-[var(--scry-info-bg)] px-1.5 py-0.5 text-[var(--scry-info-text)]",
                  )}
                >
                  {t("mediaFile.additional")}
                </span>
              ) : null}
              {fileDate ? <span>{fileDate}</span> : null}
              {file.releaseGroup?.trim() ? (
                <span
                  id={selectorId(fileRowIdPrefix, "release-group", file.id)}
                  title={t("mediaInfo.releaseGroup")}
                  className={cn(
                    selectedTitlePresentation
                      ? "rounded-[6px] bg-[var(--scry-soft)] px-2 py-0.5 text-[10.5px] font-bold text-[var(--scry-text2)]"
                      : "rounded-full border border-[var(--scry-border2)] bg-[var(--scry-soft)] px-1.5 py-0.5 text-[var(--scry-text2)]",
                  )}
                >
                  {file.releaseGroup.trim()}
                </span>
              ) : null}
            </div>
            <FileScoreSummary
              idPrefix={selectorId(fileRowIdPrefix, "score", file.id)}
              evaluation={file.currentScoreEvaluation}
              acquisitionScore={file.acquisitionScore}
              scoringLog={file.scoringLog}
            />
            {selectedTitlePresentation ? (
              <div className="flex flex-wrap gap-1.5">
                {selectedTitleBadges.map((badge, badgeIndex) => (
                  <span
                    key={`${badge.label}-${badgeIndex}`}
                    className={cn(
                      "rounded-[6px] px-[9px] py-[3px] text-[10.5px] font-semibold",
                      badge.className,
                    )}
                  >
                    {badge.label}
                  </span>
                ))}
                {selectedTitleAudioStreams.length > 0 ? (
                  <AudioTracksPopover
                    streams={selectedTitleAudioStreams}
                    presentation="selected-title"
                  />
                ) : null}
                {selectedTitleSubtitleStreams.length > 0 ? (
                  <SubtitleTracksPopover
                    streams={selectedTitleSubtitleStreams}
                    presentation="selected-title"
                  />
                ) : null}
                {hasNoSubtitles(
                  selectedTitleSubtitleStreams.length,
                  downloads.length,
                ) ? (
                  <span className="inline-flex items-center rounded-[6px] bg-[var(--scry-chip)] px-[9px] py-[3px] text-[10.5px] font-semibold text-[var(--scry-muted2)]">
                    {t("uiText.noSubs")}
                  </span>
                ) : null}
                <MediaInfoButton
                  id={selectorId(mediaInfoIdPrefix, file.id)}
                  file={file}
                  presentation="selected-title"
                />
                {file.source?.kind === "TRANSCODE" ? (
                  <TranscodeInfoButton
                    id={selectorId(`${mediaInfoIdPrefix}-transcode`, file.id)}
                    mediaFileId={file.id}
                    presentation="selected-title"
                  />
                ) : null}
                {file.source?.originalReplaced ? (
                  <OriginalReplacedBadge
                    id={selectorId(
                      fileRowIdPrefix,
                      "original-replaced",
                      file.id,
                    )}
                    presentation="selected-title"
                  />
                ) : null}
              </div>
            ) : (
              <div className="flex flex-wrap items-center gap-1">
                <MediaInfoBadges file={file} />
                <MediaInfoButton
                  id={selectorId(mediaInfoIdPrefix, file.id)}
                  file={file}
                />
                {file.source?.kind === "TRANSCODE" ? (
                  <TranscodeInfoButton
                    id={selectorId(`${mediaInfoIdPrefix}-transcode`, file.id)}
                    mediaFileId={file.id}
                  />
                ) : null}
                {file.source?.originalReplaced ? (
                  <OriginalReplacedBadge
                    id={selectorId(
                      fileRowIdPrefix,
                      "original-replaced",
                      file.id,
                    )}
                  />
                ) : null}
              </div>
            )}
            <ExternalSubtitleSection
              downloads={downloads}
              libraryId={libraryId}
              onChanged={onRefreshSubtitles}
              mediaFile={file}
              addActions={false}
            />
          </div>
          <div
            className={cn(
              "flex min-w-0 items-center justify-between gap-3 @[56rem]/media-file:shrink-0 @[56rem]/media-file:flex-col @[56rem]/media-file:items-end @[56rem]/media-file:self-start",
              selectedTitlePresentation
                ? "@[56rem]/media-file:pl-4"
                : "@[56rem]/media-file:pl-6",
            )}
          >
            <div className="shrink-0 text-right @[56rem]/media-file:w-full">
              <div
                className={cn(
                  "font-semibold tracking-tight",
                  selectedTitlePresentation
                    ? "text-sm text-foreground dark:text-white @[56rem]/media-file:text-[23px]"
                    : "text-sm text-foreground @[56rem]/media-file:text-4xl",
                )}
                style={{
                  fontFamily:
                    "var(--font-space-grotesk), var(--font-inter), ui-sans-serif, system-ui, -apple-system, sans-serif",
                }}
              >
                {formatMediaFileSize(file.sizeBytes)}
              </div>
            </div>
            {canSearchSubtitles ||
            canAddSubtitles ||
            canRefreshScores ||
            onMakePrimaryFile ||
            onAssignFileToEpisode ||
            canMoveQualityProfile ||
            canTranscode ||
            onDeleteFile ||
            reportAction ||
            discAnalysis ? (
              <div className="flex min-w-0 flex-wrap items-center justify-end gap-1.5 @[56rem]/media-file:w-full">
                {canSearchSubtitles ? (
                  <IconButton
                    id={selectorId(subtitleSearchIdPrefix, file.id)}
                    label={t("subtitle.search")}
                    tone="search"
                    onClick={() =>
                      setSubtitleSearchTarget({
                        mediaFileId: file.id,
                        filePath: file.filePath,
                      })
                    }
                  >
                    <Captions className="h-4 w-4" />
                  </IconButton>
                ) : null}
                {canAddSubtitles ? (
                  <IconButton
                    id={selectorId(fileRowIdPrefix, "upload-subtitle", file.id)}
                    label={t("subtitle.tools.upload")}
                    onClick={() =>
                      setMenuDialog({
                        kind: "subtitle-upload",
                        fileId: file.id,
                      })
                    }
                  >
                    <Upload className="h-4 w-4" />
                  </IconButton>
                ) : null}
                {canGenerateSubtitles ? (
                  <IconButton
                    id={selectorId(
                      fileRowIdPrefix,
                      "generate-subtitles",
                      file.id,
                    )}
                    label={t("subtitle.generate.title")}
                    onClick={() =>
                      setMenuDialog({
                        kind: "subtitle-generate",
                        fileId: file.id,
                      })
                    }
                  >
                    <ScanText className="h-4 w-4" />
                  </IconButton>
                ) : null}
                {canRefreshScores ? (
                  <FileScoreRefreshButton
                    id={selectorId(fileRowIdPrefix, "refresh-score", file.id)}
                    fileId={file.id}
                    register={registerScoreRefresh}
                  />
                ) : null}
                {isAdditionalFile && onMakePrimaryFile ? (
                  <IconButton
                    id={selectorId(makePrimaryFileIdPrefix, file.id)}
                    label={t("mediaFile.makePrimary")}
                    disabled={isPromotingFile}
                    onClick={() => {
                      void onMakePrimaryFile(file.id);
                    }}
                  >
                    {isPromotingFile ? (
                      <LoadingMark className="h-4 w-4" />
                    ) : (
                      <Star className="h-4 w-4" />
                    )}
                  </IconButton>
                ) : null}
                {onAssignFileToEpisode ? (
                  <IconButton
                    id={selectorId(assignFileIdPrefix, file.id)}
                    label={t("episodeAssign.action")}
                    onClick={() => onAssignFileToEpisode(file.id)}
                  >
                    <ListOrdered className="h-4 w-4" />
                  </IconButton>
                ) : null}
                {canMoveQualityProfile ? (
                  <IconButton
                    id={selectorId(moveQualityProfileIdPrefix, file.id)}
                    label={t("qualityProfiles.moveAction")}
                    onClick={() => onMoveFileToQualityProfile?.(file.id)}
                  >
                    <Layers className="h-4 w-4" />
                  </IconButton>
                ) : null}
                {discAnalysis ? (
                  <DiscTitleButton
                    id={selectorId(discTitleIdPrefix, file.id)}
                    file={{
                      id: file.id,
                      filePath: file.filePath,
                      analysis: discAnalysis,
                      analysisAttempt: file.analysisAttempt,
                      videoBitrateKbps: file.videoBitrateKbps,
                    }}
                  />
                ) : null}
                {reportAction}
                {canTranscode ? (
                  <TranscodeFileButton
                    id={selectorId(fileRowIdPrefix, "transcode", file.id)}
                    mediaFileId={file.id}
                  />
                ) : null}
                {onDeleteFile ? (
                  <IconButton
                    id={selectorId(deleteFileIdPrefix, file.id)}
                    label={t("mediaFile.delete")}
                    tone="delete"
                    disabled={isDeletingFile}
                    onClick={() => onDeleteFile(file.id)}
                  >
                    {isDeletingFile ? (
                      <LoadingMark className="h-4 w-4" />
                    ) : (
                      <Trash2 className="h-4 w-4" />
                    )}
                  </IconButton>
                ) : null}
              </div>
            ) : null}
          </div>
        </div>
      </div>
    );
  };

  return (
    <div>
      {title ? (
        <p className="mb-1 text-xs font-medium text-muted-foreground">
          {title}
        </p>
      ) : null}
      {orderedMediaFiles.length > 0 ? (
        <div
          {...menuGesture}
          className={cn(selectedTitlePresentation ? "space-y-4" : "space-y-2")}
        >
          {qualityProfileGroups
            ? qualityProfileGroups.map((group, groupIndex) => (
                <section
                  key={group.key || "main"}
                  id={selectorId(
                    fileRowIdPrefix,
                    "quality-profile",
                    group.key || "main",
                  )}
                  data-ui="media-files-quality-profile-group"
                  data-quality-profile-key={group.key}
                  data-quality-profile-main={String(group.key === "")}
                  data-quality-profile-wanted={String(
                    Boolean(qualityProfileWantedKeys?.has(group.key)),
                  )}
                  data-quality-profile-file-count={group.files.length}
                  className={cn(
                    selectedTitlePresentation ? "space-y-4" : "space-y-2",
                  )}
                >
                  <div className="flex flex-wrap items-center gap-2">
                    <h3 className="text-xs font-semibold uppercase tracking-[0.08em] text-muted-foreground">
                      {qualityProfileDisplayName(group.profile, t)}
                    </h3>
                    {qualityProfileWantedKeys?.has(group.key) ? (
                      <span className="rounded-[6px] bg-[var(--scry-warning-bg)] px-2 py-0.5 text-[10.5px] font-bold text-[var(--scry-warning-text)]">
                        {t("qualityProfiles.wanted")}
                      </span>
                    ) : null}
                  </div>
                  {group.files.length > 0 ? (
                    group.files.map((file, index) =>
                      renderFile(
                        file,
                        index,
                        (groupNumberOffsets[groupIndex] ?? 0) + index,
                      ),
                    )
                  ) : (
                    <p className="text-sm italic text-muted-foreground/60">
                      {t("qualityProfiles.noFileYet")}
                    </p>
                  )}
                </section>
              ))
            : orderedMediaFiles.map((entry, fileIndex) =>
                renderFile(entry, fileIndex, fileIndex),
              )}
        </div>
      ) : (
        <div className="space-y-3">
          <p className="text-sm italic text-muted-foreground/60">
            {emptyMessage}
            {emptyHint ? ` ${emptyHint}` : ""}
          </p>
          {emptyAction}
        </div>
      )}
      {itemMenu.element}
      {menuDialog?.kind === "subtitle-upload" && menuDialogFile ? (
        <SubtitleUploadDialog
          mediaFileId={menuDialogFile.id}
          onClose={() => setMenuDialog(null)}
          onUploaded={onRefreshSubtitles}
        />
      ) : null}
      {menuDialog?.kind === "subtitle-generate" && menuDialogFile ? (
        <SubtitleGenerateDialog
          mediaFileId={menuDialogFile.id}
          onClose={() => setMenuDialog(null)}
        />
      ) : null}
      {menuDialog?.kind === "info" && menuDialogFile ? (
        <MediaInfoDialog
          open
          onOpenChange={onMenuDialogOpenChange}
          file={menuDialogFile}
        />
      ) : null}
      {menuDialog?.kind === "disc" && menuDialogFile && menuDialogDisc ? (
        <DiscTitleDialog
          open
          onOpenChange={onMenuDialogOpenChange}
          file={{
            id: menuDialogFile.id,
            filePath: menuDialogFile.filePath,
            analysis: menuDialogDisc,
            analysisAttempt: menuDialogFile.analysisAttempt,
            videoBitrateKbps: menuDialogFile.videoBitrateKbps,
          }}
        />
      ) : null}
      {menuDialog?.kind === "transcode-info" && menuDialogFile ? (
        <TranscodeInfoDialog
          key={menuDialogFile.id}
          mediaFileId={menuDialogFile.id}
          onOpenChange={onMenuDialogOpenChange}
        />
      ) : null}
      {menuDialog?.kind === "transcode" && menuDialogFile ? (
        <TranscodeFileDialog
          key={menuDialogFile.id}
          id={selectorId(
            fileRowIdPrefix,
            "transcode-menu-dialog",
            menuDialogFile.id,
          )}
          mediaFileId={menuDialogFile.id}
          onOpenChange={onMenuDialogOpenChange}
        />
      ) : null}
      {canReport &&
      reportedFile &&
      mediaFiles.some((file) => file.id === reportedFile.id) ? (
        <ReportMediaIssueDialog
          key={reportedFile.id}
          file={reportedFile}
          canManage={canRefreshScores}
          onClose={() => setReportedFile(null)}
        />
      ) : null}
      {subtitleSearchTarget && onRefreshSubtitles ? (
        <SubtitleSearchModal
          open={true}
          onOpenChange={(open) => {
            if (!open) {
              setSubtitleSearchTarget(null);
            }
          }}
          mediaFileId={subtitleSearchTarget.mediaFileId}
          libraryId={libraryId}
          filePath={subtitleSearchTarget.filePath}
          downloads={
            subtitleDownloadsByMediaFile[subtitleSearchTarget.mediaFileId] ?? []
          }
          onChanged={() => {
            void onRefreshSubtitles();
          }}
        />
      ) : null}
    </div>
  );
}

function mediaFileRoleSortRank(role: string | null | undefined) {
  const normalized = role?.toLowerCase() ?? "";
  if (normalized === "primary") {
    return 0;
  }
  if (normalized === "additional") {
    return 1;
  }
  return 2;
}

function formatMediaFileDate(
  iso: string | null | undefined,
  dateTimeFormat: UiDateTimeFormat,
) {
  if (!iso) {
    return null;
  }

  return formatUiDate(iso, dateTimeFormat, { fallback: iso });
}
