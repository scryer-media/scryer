import { Hint } from "@/components/common/hint";
import {
  Fragment,
  useEffect,
  useMemo,
  useRef,
  useState,
  type ReactNode,
} from "react";
import { PageHeader } from "@/components/common/page-header";
import {
  StandbyDownloadButton,
  useStandbyDownload,
} from "@/components/common/standby-download-button";
import { LibraryMultiSelect } from "@/components/common/library-multi-select";
import { TitleAutocompletePicker } from "@/components/common/title-autocomplete-picker";
import type {
  OverviewTitleTarget,
  ViewId,
  WantedSection,
} from "@/components/root/types";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import type { Translate } from "@/components/root/types";
import { buildViewPath } from "@/lib/utils/routing";
import { formatByteCount } from "@/lib/utils/byte-size";
import { formatUiDateTime } from "@/lib/utils/date-format";
import {
  selectorId,
  wantedItemRowId,
  wantedItemSearchNowId,
} from "@/lib/utils/dom-ids";
import {
  isHeldOnAvailability,
  movieAvailabilityHold,
} from "@/lib/utils/movie-availability-hold";
import { pendingReleaseReasonText } from "@/lib/utils/pending-release-reason";
import { parseDecisionExplanation } from "@/lib/utils/release-decision-explanation";
import { qualityProfileRowLabel } from "@/lib/types/title-quality-profiles";
import { Button } from "@/components/ui/button";
import { IconButton } from "@/components/ui/icon-button";
import { Card, CardContent } from "@/components/ui/card";
import {
  ITEM_MENU_HOLD_CLASS,
  useItemMenu,
  useItemMenuGesture,
  type ItemMenuAsk,
  type ItemMenuEntry,
  type ItemMenuRequest,
} from "@/components/ui/item-menu";
import {
  Table,
  TableActionsCell,
  TableActionsHead,
  TableBody,
  TableCell,
  TableCodeCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import {
  Captions,
  CalendarClock,
  ChevronDown,
  ChevronRight,
  Clock,
  Download,
  Gauge,
  ListChecks,
  Pause,
  Play,
  RefreshCw,
  RotateCcw,
  Zap,
  ThumbsDown,
} from "lucide-react";
import { ConvergenceBadge } from "@/components/views/convergence-badge";
import {
  joinMenuGroups,
  openMenuEntries,
} from "@/components/views/series-overview/series-item-menu";
import { SubtitleMissingView } from "@/components/views/subtitle-missing-view";
import {
  CutoffUnmetHeaderActions,
  CutoffUnmetView,
} from "@/components/views/cutoff-unmet-view";
import type { CutoffUnmetItem } from "@/components/views/cutoff-unmet-view";
import { ScoreLog, ScoreValue } from "@/components/common/score-log";
import { DecidedByBadge } from "@/components/common/decided-by-badge";
import type {
  AcquisitionSearchJob,
  PendingReleaseItem,
  PendingReleaseStatus,
  LibraryRecord,
  Release,
  ReleaseDecisionItem,
  TitleRecord,
  WantedItem,
  WantedMediaType,
  WantedStatus,
} from "@/lib/types";
import type { UiDateTimeFormat } from "@/lib/types/settings";
import { useIsMobile } from "@/lib/hooks/use-mobile";
import { PAGE_GUTTER_CLASS, TABLE_FRAME_CLASS } from "@/lib/utils/panel-styles";
import { cn } from "@/lib/utils";

/** The search button also carries the item's id, so the row is named too. */
const WANTED_ITEM_SELECTOR =
  '[data-ui="wanted-item-row"], [data-ui="wanted-item-card"]';
const WANTED_MENU_ITEMS = { items: WANTED_ITEM_SELECTOR };
const PENDING_RELEASE_SELECTOR = "[data-pending-release-id]";
const PENDING_RELEASE_MENU_ITEMS = { items: PENDING_RELEASE_SELECTOR };

type OpenItemMenu = (request: ItemMenuRequest) => void;

type CutoffUnmetViewState = {
  items: CutoffUnmetItem[];
  total: number;
  offset: number;
  setOffset: (v: number) => void;
  limit: number;
  loading: boolean;
  facetFilter: string | undefined;
  setFacetFilter: (v: string | undefined) => void;
  libraries: LibraryRecord[];
  librariesLoading: boolean;
  selectedLibraryIds: string[];
  setSelectedLibraryIds: (value: string[]) => void;
  autoSearchingId: string | null;
  interactiveSearchingId: string | null;
  activeInteractiveItemId: string | null;
  searchResultsByItemId: Record<string, Release[]>;
  searchJob: AcquisitionSearchJob | null;
  searchJobStarting: boolean;
  triggerAutoSearch: (item: CutoffUnmetItem) => Promise<void>;
  triggerInteractiveSearch: (item: CutoffUnmetItem) => Promise<void>;
  queueRelease: (item: CutoffUnmetItem, release: Release) => Promise<void>;
  triggerBulkSearch: () => void;
  cancelBulkSearch: () => Promise<void>;
};

type WantedViewState = {
  items: WantedItem[];
  total: number;
  loading: boolean;
  selectedTitle: TitleRecord | null;
  setSelectedTitle: (title: TitleRecord | null) => void;
  libraries: LibraryRecord[];
  librariesLoading: boolean;
  selectedLibraryIds: string[];
  setSelectedLibraryIds: (value: string[]) => void;
  offset: number;
  setOffset: (v: number) => void;
  limit: number;
  refreshItems: () => Promise<void>;
  expandedItemId: string | null;
  decisions: ReleaseDecisionItem[];
  decisionsLoading: boolean;
  standbyReleases: PendingReleaseItem[];
  standbyLoading: boolean;
  refreshStandby: () => Promise<void>;
  loadItemDetails: (id: string, standbyCount: number) => Promise<void>;
  triggerSearch: (id: string) => Promise<void>;
  pauseItem: (id: string) => Promise<void>;
  resumeItem: (id: string) => Promise<void>;
  triggerMismatchRecovery: (titleId: string) => Promise<void>;
  /** The Filters button for the list, beside the title and library pickers. */
  filterControl: ReactNode;
};

function formatWantedMediaType(mediaType: WantedMediaType, t: Translate) {
  const key: Record<WantedMediaType, string> = {
    MOVIE: "wanted.type.movie",
    EPISODE: "wanted.type.episode",
    SERIES_MOVIE: "wanted.type.seriesMovie",
  };
  return t(key[mediaType]);
}

function formatWantedStatus(status: WantedStatus, t: Translate) {
  const key: Record<WantedStatus, string> = {
    WANTED: "wanted.status.wanted",
    GRABBED: "wanted.status.grabbed",
    COMPLETED: "wanted.status.completed",
    PAUSED: "wanted.status.paused",
  };
  return t(key[status]);
}

function formatWantedDecisionCode(code: string, t: Translate) {
  const key = {
    eligible: "wanted.decision.eligible",
    title_mismatch: "wanted.decision.titleMismatch",
    title_year_mismatch: "wanted.decision.titleYearMismatch",
    episodic_release_for_movie: "wanted.decision.episodicReleaseForMovie",
    episode_mismatch: "wanted.decision.episodeMismatch",
    category_mismatch: "wanted.decision.categoryMismatch",
    ambiguous_identity: "wanted.decision.ambiguousIdentity",
    quality_blocked: "wanted.decision.qualityBlocked",
    episode_availability_blocked: "wanted.decision.episodeAvailabilityBlocked",
    minimum_seeders: "wanted.decision.minimumSeeders",
    pack_below_missing_threshold: "wanted.decision.packBelowMissingThreshold",
    pack_for_single_episode: "wanted.decision.packForSingleEpisode",
    upgrade_rejected: "wanted.decision.upgradeRejected",
    pending_delay: "wanted.decision.pendingDelay",
    already_active: "wanted.decision.alreadyActive",
    queued_item_blocks_upgrade: "wanted.decision.queuedItemBlocksUpgrade",
    held_for_other_profile: "wanted.decision.heldForOtherProfile",
    accept_initial: "wanted.decision.acceptInitial",
    accept_upgrade: "wanted.decision.acceptUpgrade",
    reject_insufficient_delta: "wanted.decision.rejectInsufficientDelta",
    reject_cooldown: "wanted.decision.rejectCooldown",
    reject_not_allowed: "wanted.decision.rejectNotAllowed",
  }[code];
  return key ? t(key) : code;
}

function wantedItemContext(item: WantedItem, t: Translate) {
  if (item.mediaType === "SERIES_MOVIE") {
    return t("wanted.context.seriesMovie");
  }
  if (item.mediaType === "EPISODE" && item.seasonNumber) {
    return t("wanted.context.seasonEpisode", {
      seasonNumber: item.seasonNumber,
    });
  }
  if (item.mediaType === "EPISODE") {
    return t("wanted.context.episode");
  }
  return t("wanted.context.movie");
}

function wantedItemOverviewView(item: WantedItem): ViewId | null {
  switch (item.titleFacet) {
    case "movie":
      return "movies";
    case "series":
      return "series";
    case "anime":
      return "anime";
    default:
      return null;
  }
}

function wantedItemOverviewTarget(
  item: WantedItem,
): OverviewTitleTarget | null {
  const normalizedTitleId = item.titleId.trim();
  if (!normalizedTitleId) {
    return null;
  }

  const normalizedSlug = item.titleSlug?.trim() || null;
  return {
    id: normalizedTitleId,
    slug: normalizedSlug,
    libraryId: item.libraryId,
    librarySlug: item.librarySlug,
  };
}

function formatWantedEpisodeCode(item: WantedItem): string | null {
  if (item.mediaType !== "EPISODE") {
    return null;
  }

  const seasonDigits = item.seasonNumber?.match(/\d+/)?.[0] ?? null;
  const episodeDigits = item.episodeNumber?.match(/\d+/)?.[0] ?? null;
  if (!seasonDigits || !episodeDigits) {
    return null;
  }

  return `S${seasonDigits.padStart(2, "0")}E${episodeDigits.padStart(2, "0")}`;
}

function wantedItemSubtitle(item: WantedItem, t: Translate): string {
  const subtitle = formatWantedEpisodeCode(item) ?? wantedItemContext(item, t);
  // A title that keeps files under one quality profile reads as before.
  const profile = qualityProfileRowLabel(item.qualityProfile, t);
  return profile ? `${subtitle} · ${profile}` : subtitle;
}

/** Stable values a wanted row carries for automation; nothing here is shown. */
function wantedItemDataAttributes(item: WantedItem) {
  return {
    "data-wanted-title-id": item.titleId,
    "data-wanted-status": item.status,
    "data-wanted-quality-profile-key": item.qualityProfile?.key ?? "",
    "data-wanted-quality-profile-main": String(
      item.qualityProfile?.isMain ?? true,
    ),
    "data-wanted-latest-decision":
      item.latestReleaseDecision?.decisionCode ?? "",
  };
}

function statusBadge(status: WantedStatus, t: Translate) {
  const colors: Record<WantedStatus, string> = {
    WANTED: "bg-[var(--scry-info-bg-strong)] text-[var(--scry-info-text)]",
    GRABBED:
      "bg-[var(--scry-warning-bg-strong)] text-[var(--scry-warning-text)]",
    COMPLETED:
      "bg-[var(--scry-success-bg-strong)] text-[var(--scry-success-text)]",
    PAUSED: "bg-muted text-muted-foreground",
  };
  return (
    <span
      className={`inline-block rounded px-2 py-0.5 text-xs font-medium ${colors[status] ?? "bg-muted text-muted-foreground"}`}
    >
      {formatWantedStatus(status, t)}
    </span>
  );
}

function decisionBadge(code: string, t: Translate) {
  const colors: Record<string, string> = {
    eligible:
      "bg-[var(--scry-success-bg-strong)] text-[var(--scry-success-text)]",
    title_mismatch:
      "bg-[var(--scry-danger-bg-strong)] text-[var(--scry-danger-text-soft)]",
    title_year_mismatch:
      "bg-[var(--scry-danger-bg-strong)] text-[var(--scry-danger-text-soft)]",
    episodic_release_for_movie:
      "bg-[var(--scry-danger-bg-strong)] text-[var(--scry-danger-text-soft)]",
    episode_mismatch:
      "bg-[var(--scry-danger-bg-strong)] text-[var(--scry-danger-text-soft)]",
    category_mismatch:
      "bg-[var(--scry-danger-bg-strong)] text-[var(--scry-danger-text-soft)]",
    ambiguous_identity:
      "bg-[var(--scry-danger-bg-strong)] text-[var(--scry-danger-text-soft)]",
    quality_blocked:
      "bg-[var(--scry-danger-bg-strong)] text-[var(--scry-danger-text-soft)]",
    upgrade_rejected:
      "bg-[var(--scry-warning-bg-strong)] text-[var(--scry-warning-text)]",
    pending_delay:
      "bg-[var(--scry-warning-bg-strong)] text-[var(--scry-warning-text)]",
    already_active: "bg-muted text-muted-foreground",
    held_for_other_profile: "bg-muted text-muted-foreground",
    download_client_unavailable:
      "bg-[var(--scry-warning-bg-strong)] text-[var(--scry-warning-text)]",
    repack_group_mismatch:
      "bg-[var(--scry-danger-bg-strong)] text-[var(--scry-danger-text-soft)]",
    accept_initial:
      "bg-[var(--scry-success-bg-strong)] text-[var(--scry-success-text)]",
    accept_upgrade:
      "bg-[var(--scry-success-bg-strong)] text-[var(--scry-success-text)]",
    reject_insufficient_delta:
      "bg-[var(--scry-danger-bg-strong)] text-[var(--scry-danger-text-soft)]",
    reject_cooldown:
      "bg-[var(--scry-warning-bg-strong)] text-[var(--scry-warning-text)]",
    reject_not_allowed:
      "bg-[var(--scry-danger-bg-strong)] text-[var(--scry-danger-text-soft)]",
  };
  return (
    <span
      className={`inline-block rounded px-2 py-0.5 text-xs font-medium ${colors[code] ?? "bg-muted text-muted-foreground"}`}
    >
      {formatWantedDecisionCode(code, t)}
    </span>
  );
}

function formatDate(iso: string | null, dateTimeFormat: UiDateTimeFormat) {
  return formatUiDateTime(iso, dateTimeFormat, { fallback: "—" });
}

function formatBytes(bytes: number | null) {
  if (bytes == null) return "—";
  return formatByteCount(bytes, {
    fractionDigits: (_, unit) => (unit === "GiB" ? 2 : 1),
    maxUnit: "GiB",
  });
}

function isSeasonPackRelease(title: string) {
  return (
    /(?:^|[ ._-])S\d{1,2}(?:$|[ ._-])/i.test(title) &&
    !/S\d{1,2}E\d{1,3}/i.test(title)
  );
}

function StandbyReleaseItem({
  release,
  rank,
  onQueued,
  onOpenItemMenu,
}: {
  release: PendingReleaseItem;
  rank: number;
  onQueued: () => Promise<void>;
  onOpenItemMenu?: OpenItemMenu;
}) {
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const download = useStandbyDownload({ release, onQueued });
  const menuGesture = useItemMenuGesture((ask: ItemMenuAsk) => {
    onOpenItemMenu?.({
      anchor: ask.anchor,
      byKeyboard: ask.byKeyboard,
      heading: release.releaseTitle,
      label: t("title.menuActionsFor", { name: release.releaseTitle }),
      entries: [
        {
          kind: "action",
          id: "download-standby",
          label: t("wanted.downloadStandby"),
          icon: Download,
          disabled: download.busy,
          onSelect: () => void download.queue("CHECK"),
        },
      ],
      opener: ask.opener,
    });
  });

  return (
    <div
      className={cn(
        "rounded-lg border border-border bg-background/40 p-3",
        onOpenItemMenu && ITEM_MENU_HOLD_CLASS,
      )}
      {...(onOpenItemMenu ? menuGesture : undefined)}
    >
      <div className="flex flex-wrap items-start gap-2">
        <span className="rounded bg-muted px-2 py-0.5 text-xs font-medium text-muted-foreground">
          {t("wanted.standbyRank", { rank })}
        </span>
        {isSeasonPackRelease(release.releaseTitle) ? (
          <span className="rounded bg-muted px-2 py-0.5 text-xs text-muted-foreground">
            {t("wanted.seasonPack")}
          </span>
        ) : null}
        <p className="min-w-0 flex-1 break-words text-xs font-medium text-foreground">
          {release.releaseTitle}
        </p>
        <StandbyDownloadButton
          release={release}
          onQueued={onQueued}
          download={download}
        />
      </div>
      <div className="mt-2 grid grid-cols-2 gap-x-3 gap-y-1 text-xs text-muted-foreground sm:grid-cols-3">
        <span>
          {t("wanted.standbyIndexer")}: {release.indexerSource ?? "—"}
        </span>
        <span>
          {t("wanted.standbySize")}: {formatBytes(release.releaseSizeBytes)}
        </span>
        {release.seeders == null ? null : (
          <span>
            {t("wanted.standbySeeders")}: {release.seeders}
          </span>
        )}
        <span>
          {t("wanted.standbyScore")}:{" "}
          <ScoreValue score={release.releaseScore} />
        </span>
        <span>
          {t("wanted.standbyAge")}:{" "}
          {formatDate(release.publishedAt ?? release.addedAt, dateTimeFormat)}
        </span>
      </div>
    </div>
  );
}

function StandbyReleasesList({
  items,
  loading,
  onQueued,
  onOpenItemMenu,
}: {
  items: PendingReleaseItem[];
  loading: boolean;
  onQueued: () => Promise<void>;
  onOpenItemMenu?: OpenItemMenu;
}) {
  const t = useTranslate();

  if (loading) {
    return (
      <p className="text-sm text-muted-foreground">
        {t("wanted.loadingStandby")}
      </p>
    );
  }
  if (items.length === 0) {
    return null;
  }

  return (
    <section className="space-y-2" data-ui="wanted-standby-list">
      <h4 className="text-sm font-medium text-foreground">
        {t("wanted.standbyCandidates", { count: items.length })}
      </h4>
      <div className="space-y-2">
        {items.map((release, index) => (
          <StandbyReleaseItem
            key={release.id}
            release={release}
            rank={index + 1}
            onQueued={onQueued}
            onOpenItemMenu={onOpenItemMenu}
          />
        ))}
      </div>
    </section>
  );
}

function StandbyChip({
  item,
  expanded,
  onExpand,
}: {
  item: WantedItem;
  expanded: boolean;
  onExpand: () => void;
}) {
  const t = useTranslate();
  if (item.standbyCount <= 0) {
    return null;
  }
  const tooltip = `${t("wanted.standbyTooltip", { count: item.standbyCount })} ${t("wanted.standbyScopeNote")}`;
  return (
    <button
      type="button"
      className="touch-target rounded border border-[rgba(var(--scry-accent-rgb),0.35)] bg-[rgba(var(--scry-accent-rgb),0.12)] px-2 py-0.5 text-xs font-medium text-[var(--scry-accent-text)] hover:bg-[rgba(var(--scry-accent-rgb),0.2)]"
      title={tooltip}
      aria-label={tooltip}
      aria-expanded={expanded}
      onClick={onExpand}
    >
      {t("wanted.standby", { count: item.standbyCount })}
    </button>
  );
}

/**
 * How far search has got with the item: its convergence, or, for a movie
 * automatic search is waiting on, the hold the overview shows in its place.
 */
function WantedProgress({ item }: { item: WantedItem }) {
  const t = useTranslate();
  // A missing row is a monitored scope with no file, so the hold applies.
  const hold = movieAvailabilityHold(item.movieAvailability, t, {
    monitored: true,
    hasFile: false,
  });
  if (!hold) {
    return (
      <ConvergenceBadge
        state={item.convergenceState}
        indexersCovered={item.indexersCovered}
        indexersRouted={item.indexersRouted}
        recencyLane={item.recencyLane}
      />
    );
  }
  return (
    <span
      data-ui="wanted-item-availability"
      data-status={hold.status}
      title={t("settings.movieAvailability")}
      className="inline-flex max-w-full items-start gap-1.5 rounded bg-[var(--scry-warning-bg-strong)] px-2 py-0.5 text-left text-xs font-medium text-[var(--scry-warning-text)]"
    >
      <Clock className="mt-px h-3.5 w-3.5 shrink-0" />
      <span className="min-w-0 break-words">
        {[hold.statusLabel, hold.dateLabel, hold.reasonLabel]
          .filter(Boolean)
          .join(" · ")}
      </span>
    </span>
  );
}

function NoStandbyCandidates({ item }: { item: WantedItem }) {
  const t = useTranslate();
  if (
    item.status !== "WANTED" ||
    item.convergenceState !== "CONVERGED" ||
    item.standbyCount !== 0
  ) {
    return null;
  }
  return (
    <span className="text-xs text-muted-foreground">
      {t("wanted.noStandbyCandidates")}
    </span>
  );
}

type PendingViewState = {
  items: PendingReleaseItem[];
  total: number;
  loading: boolean;
  hasMore: boolean;
  loadingMore: boolean;
  refreshItems: () => Promise<void>;
  loadMoreItems: () => Promise<void>;
  forceGrab: (id: string) => Promise<void>;
  dismiss: (id: string) => Promise<void>;
};

type WantedViewProps = {
  section: WantedSection;
  wantedState: WantedViewState;
  cutoffState: CutoffUnmetViewState;
  pendingState: PendingViewState;
  onOpenOverview?: (
    targetView: ViewId,
    overviewTarget: OverviewTitleTarget,
    episodeId?: string,
  ) => void;
};

export function WantedView({
  section,
  wantedState,
  cutoffState,
  pendingState,
  onOpenOverview,
}: WantedViewProps) {
  const t = useTranslate();
  const itemMenu = useItemMenu();
  const wantedNav: Array<{
    section: WantedSection;
    label: string;
    count: number | null;
    icon: typeof ListChecks;
    to: string;
    active: boolean;
  }> = [
    {
      section: "wanted",
      label: t("wanted.title"),
      count: section === "waiting" ? null : wantedState.total,
      icon: ListChecks,
      to: buildViewPath("wanted", undefined, undefined, undefined, "wanted"),
      active: section === "wanted",
    },
    {
      section: "waiting",
      label: t("waiting.title"),
      count: section === "waiting" ? wantedState.total : null,
      icon: CalendarClock,
      to: buildViewPath("wanted", undefined, undefined, undefined, "waiting"),
      active: section === "waiting",
    },
    {
      section: "cutoff",
      label: t("cutoff.title"),
      count: cutoffState.total,
      icon: Gauge,
      to: buildViewPath("wanted", undefined, undefined, undefined, "cutoff"),
      active: section === "cutoff",
    },
    {
      section: "pending",
      label: t("pending.title"),
      count: pendingState.total,
      icon: Clock,
      to: buildViewPath("wanted", undefined, undefined, undefined, "pending"),
      active: section === "pending",
    },
    {
      section: "subtitles",
      label: t("wanted.tabSubtitles"),
      count: null,
      icon: Captions,
      to: buildViewPath("wanted", undefined, undefined, undefined, "subtitles"),
      active: section === "subtitles",
    },
  ];
  const activeWantedNavItem =
    wantedNav.find((item) => item.active) ?? wantedNav[0]!;
  const ActiveWantedIcon = activeWantedNavItem.icon;
  const activeRefresh =
    section === "cutoff" || section === "subtitles"
      ? null
      : section === "pending"
        ? { run: pendingState.refreshItems, busy: pendingState.loading }
        : { run: wantedState.refreshItems, busy: wantedState.loading };

  return (
    <div className="md:flex md:h-full md:min-h-0 md:flex-row">
      {itemMenu.element}
      <main className="min-w-0 flex-1 overflow-y-auto bg-transparent">
        <div
          className={`mx-auto flex min-h-full w-full max-w-none flex-col md:pb-[60px] ${PAGE_GUTTER_CLASS}`}
        >
          <PageHeader
            className="mb-3"
            trail={[t("nav.group.automation")]}
            icon={ActiveWantedIcon}
            title={activeWantedNavItem.label}
            actions={
              section === "cutoff" ? (
                <CutoffUnmetHeaderActions state={cutoffState} />
              ) : activeRefresh ? (
                <Button
                  className="h-10 shrink-0 rounded-[10px] border-[var(--scry-border2)] bg-[var(--scry-inset)] px-3 text-[13px] text-[var(--scry-body)] shadow-none hover:bg-[var(--scry-hover)]"
                  size="sm"
                  variant="secondary"
                  onClick={() => void activeRefresh.run()}
                  disabled={activeRefresh.busy}
                >
                  <RefreshCw className="mr-1 h-3 w-3" />
                  {activeRefresh.busy
                    ? t("wanted.refreshing")
                    : t("label.refresh")}
                </Button>
              ) : null
            }
          />
          <div className="min-h-0 flex-1">
            {section === "cutoff" ? (
              <CutoffUnmetView
                state={cutoffState}
                onOpenItemMenu={itemMenu.open}
              />
            ) : section === "pending" ? (
              <PendingReleasesCard
                state={pendingState}
                onOpenItemMenu={itemMenu.open}
              />
            ) : section === "subtitles" ? (
              <SubtitleMissingView
                libraries={cutoffState.libraries}
                librariesLoading={cutoffState.librariesLoading}
                onOpenItemMenu={itemMenu.open}
              />
            ) : (
              <WantedItemsCard
                state={wantedState}
                emptyMessage={
                  section === "waiting"
                    ? t("waiting.noItems")
                    : t("wanted.noItems")
                }
                onOpenOverview={onOpenOverview}
                onOpenItemMenu={itemMenu.open}
              />
            )}
          </div>
        </div>
      </main>
    </div>
  );
}

function WantedItemsCard({
  state,
  emptyMessage,
  onOpenOverview,
  onOpenItemMenu,
}: {
  state: WantedViewState;
  emptyMessage: string;
  onOpenOverview?: (
    targetView: ViewId,
    overviewTarget: OverviewTitleTarget,
    episodeId?: string,
  ) => void;
  onOpenItemMenu?: OpenItemMenu;
}) {
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const isMobile = useIsMobile();
  const {
    items,
    total,
    loading,
    selectedTitle,
    setSelectedTitle,
    libraries,
    librariesLoading,
    selectedLibraryIds,
    setSelectedLibraryIds,
    offset,
    setOffset,
    limit,
    expandedItemId,
    decisions,
    decisionsLoading,
    standbyReleases,
    standbyLoading,
    refreshStandby,
    loadItemDetails,
    triggerSearch,
    pauseItem,
    resumeItem,
    triggerMismatchRecovery,
    filterControl,
  } = state;
  const [expandedDecisionIds, setExpandedDecisionIds] = useState<Set<string>>(
    new Set(),
  );

  const hasPrev = offset > 0;
  const hasNext = offset + limit < total;
  const shouldScrollDesktopTable = !isMobile;

  useEffect(() => {
    setExpandedDecisionIds(new Set());
  }, [expandedItemId, decisions]);

  const toggleDecisionScoring = (decisionId: string) => {
    setExpandedDecisionIds((current) => {
      const next = new Set(current);
      if (next.has(decisionId)) {
        next.delete(decisionId);
      } else {
        next.add(decisionId);
      }
      return next;
    });
  };

  const openWantedItemOverview = (item: WantedItem) => {
    if (!onOpenOverview) {
      return;
    }

    const targetView = wantedItemOverviewView(item);
    const overviewTarget = wantedItemOverviewTarget(item);
    if (!targetView || !overviewTarget) {
      return;
    }

    onOpenOverview(targetView, overviewTarget, item.episodeId ?? undefined);
  };

  const itemsById = useMemo(
    () => new Map(items.map((item) => [item.id, item])),
    [items],
  );
  const wantedMenuEntries = (item: WantedItem): ItemMenuEntry[] => {
    const canOpen =
      onOpenOverview !== undefined &&
      wantedItemOverviewView(item) !== null &&
      wantedItemOverviewTarget(item) !== null;
    const actions: ItemMenuEntry[] = [];
    if (item.standbyCount > 0) {
      actions.push({
        kind: "action",
        id: "standby",
        label: t("wanted.standby", { count: item.standbyCount }),
        onSelect: () => void loadItemDetails(item.id, item.standbyCount),
      });
    }
    if (!isHeldOnAvailability(item.movieAvailability)) {
      actions.push({
        kind: "action",
        id: "search-now",
        label: t("wanted.searchNow"),
        icon: Zap,
        onSelect: () => void triggerSearch(item.id),
      });
    }
    actions.push(
      item.status === "PAUSED"
        ? {
            kind: "action",
            id: "resume",
            label: t("wanted.resume"),
            icon: Play,
            onSelect: () => void resumeItem(item.id),
          }
        : {
            kind: "action",
            id: "pause",
            label: t("wanted.pause"),
            icon: Pause,
            onSelect: () => void pauseItem(item.id),
          },
    );
    if (item.mismatchRecoveryEligible) {
      actions.push({
        kind: "action",
        id: "recover-mismatch",
        label: t("wanted.actionRecoverMismatch"),
        icon: RotateCcw,
        onSelect: () => void triggerMismatchRecovery(item.titleId),
      });
    }
    return joinMenuGroups([
      openMenuEntries(t, !canOpen, () => openWantedItemOverview(item)),
      actions,
    ]);
  };
  const menuGesture = useItemMenuGesture((ask: ItemMenuAsk) => {
    const row = ask.target.closest<HTMLElement>(WANTED_ITEM_SELECTOR);
    const item = itemsById.get(row?.dataset.wantedItemId ?? "");
    if (!row || !item) return;
    const name = item.titleName ?? item.titleId.slice(0, 8);
    onOpenItemMenu?.({
      anchor: ask.anchor,
      byKeyboard: ask.byKeyboard,
      heading: name,
      label: t("title.menuActionsFor", { name }),
      entries: wantedMenuEntries(item),
      opener: row.querySelector<HTMLElement>("[data-wanted-item-open]"),
    });
  }, WANTED_MENU_ITEMS);
  const menuHandlers = onOpenItemMenu ? menuGesture : undefined;

  return (
    <Card
      className={
        shouldScrollDesktopTable
          ? "flex min-h-0 flex-1 flex-col overflow-hidden rounded-none border-0 bg-transparent p-0 shadow-none"
          : "overflow-hidden rounded-none border-0 bg-transparent p-0 shadow-none"
      }
    >
      <CardContent
        className={
          shouldScrollDesktopTable
            ? "flex min-h-0 flex-1 flex-col space-y-3"
            : "space-y-4"
        }
      >
        <div className="flex flex-col gap-3 rounded-[14px] border border-[var(--scry-border3)] bg-[var(--scry-surfC)] p-3 sm:flex-row sm:flex-wrap sm:items-center">
          <TitleAutocompletePicker
            ariaLabel={t("wanted.filterTitle")}
            className="w-full sm:max-w-sm"
            placeholder={t("wanted.filterTitlePlaceholder")}
            selectedTitle={selectedTitle}
            selectedTitleId={selectedTitle?.id ?? null}
            onSelectedTitleChange={setSelectedTitle}
          />

          <LibraryMultiSelect
            libraries={libraries}
            selectedLibraryIds={selectedLibraryIds}
            onSelectedLibraryIdsChange={(libraryIds) => {
              setSelectedLibraryIds(libraryIds);
              setOffset(0);
            }}
            disabled={librariesLoading || libraries.length === 0}
            triggerClassName="h-10 w-full rounded-[10px] border-[var(--scry-border2)] bg-[var(--scry-inset)] text-[13px] text-[var(--scry-body)] shadow-none sm:w-[180px]"
          />

          {filterControl}

          <span className="self-center text-sm font-medium text-[var(--scry-muted3)] sm:ml-auto">
            {t("wanted.totalCount", { count: total })}
          </span>
        </div>

        {isMobile ? (
          items.length === 0 && !loading ? (
            <p className="rounded-[14px] border border-[var(--scry-border2)] bg-[var(--scry-surfC)] px-4 py-8 text-center text-sm text-[var(--scry-muted3)]">
              {emptyMessage}
            </p>
          ) : (
            <div {...menuHandlers} className="space-y-3">
              {items.map((item) => (
                <div
                  key={item.id}
                  data-ui="wanted-item-card"
                  data-wanted-item-id={item.id}
                  {...wantedItemDataAttributes(item)}
                  className={cn(
                    "rounded-[14px] border border-[var(--scry-border2)] bg-[var(--scry-surfC)] p-3 shadow-[0_12px_28px_rgba(2,6,23,0.10)]",
                    onOpenItemMenu && ITEM_MENU_HOLD_CLASS,
                  )}
                >
                  <div className="flex items-start justify-between gap-3">
                    <div className="min-w-0 flex-1">
                      <button
                        type="button"
                        data-wanted-item-open
                        className="block text-left hover:text-foreground"
                        onClick={() => openWantedItemOverview(item)}
                      >
                        <p className="break-words text-sm font-medium text-foreground hover:underline">
                          {item.titleName ?? item.titleId.slice(0, 8)}
                        </p>
                        <p className="mt-1 text-xs text-muted-foreground">
                          {wantedItemSubtitle(item, t)}
                        </p>
                        <p className="mt-1 text-xs text-muted-foreground">
                          {item.libraryName ??
                            item.libraryId ??
                            t("nav.library")}
                        </p>
                        {item.sourceProvider ? (
                          <p className="mt-1 truncate text-xs text-muted-foreground">
                            {item.sourceProvider}
                          </p>
                        ) : null}
                      </button>
                      <div className="mt-2 flex flex-wrap gap-2 pointer-coarse:mt-3 pointer-coarse:gap-y-6">
                        {statusBadge(item.status, t)}
                        <WantedProgress item={item} />
                        <NoStandbyCandidates item={item} />
                        <StandbyChip
                          item={item}
                          expanded={expandedItemId === item.id}
                          onExpand={() =>
                            void loadItemDetails(item.id, item.standbyCount)
                          }
                        />
                        <span className="rounded bg-muted px-2 py-0.5 text-xs text-muted-foreground">
                          {formatWantedMediaType(item.mediaType, t)}
                        </span>
                      </div>
                    </div>
                    <button
                      type="button"
                      className="touch-target [--touch-spread:10px] p-0.5 text-muted-foreground hover:text-foreground"
                      onClick={() =>
                        void loadItemDetails(item.id, item.standbyCount)
                      }
                    >
                      {expandedItemId === item.id ? (
                        <ChevronDown className="h-4 w-4" />
                      ) : (
                        <ChevronRight className="h-4 w-4" />
                      )}
                    </button>
                  </div>
                  <div className="mt-3 grid grid-cols-2 gap-2 text-xs text-muted-foreground">
                    <div>
                      <span className="block">{t("wanted.colLastSearch")}</span>
                      <span className="text-foreground">
                        {formatDate(item.lastSearchAt, dateTimeFormat)}
                      </span>
                    </div>
                    <div>
                      <span className="block">
                        {t("wanted.colLatestDecision")}
                      </span>
                      <span className="text-foreground">
                        {item.latestReleaseDecision
                          ? formatWantedDecisionCode(
                              item.latestReleaseDecision.decisionCode,
                              t,
                            )
                          : "—"}
                      </span>
                    </div>
                    <div>
                      <span className="block">{t("wanted.colScore")}</span>
                      <ScoreValue score={item.currentScore} />
                    </div>
                    <div>
                      <span className="block">{t("wanted.colIndexers")}</span>
                      <span className="text-foreground">
                        {item.indexersCovered}/{item.indexersRouted}
                      </span>
                    </div>
                  </div>
                  <div className="mt-3 flex flex-wrap gap-2">
                    {isHeldOnAvailability(item.movieAvailability) ? null : (
                      <Button
                        size="sm"
                        variant="secondary"
                        className="flex-1 max-sm:h-10"
                        onClick={() => void triggerSearch(item.id)}
                      >
                        <Zap className="h-4 w-4" />
                        <span>{t("wanted.searchNow")}</span>
                      </Button>
                    )}
                    {item.status === "PAUSED" ? (
                      <Button
                        size="sm"
                        variant="secondary"
                        className="flex-1 max-sm:h-10"
                        onClick={() => void resumeItem(item.id)}
                      >
                        <Play className="h-4 w-4" />
                        <span>{t("wanted.resume")}</span>
                      </Button>
                    ) : (
                      <Button
                        size="sm"
                        variant="secondary"
                        className="flex-1 max-sm:h-10"
                        onClick={() => void pauseItem(item.id)}
                      >
                        <Pause className="h-4 w-4" />
                        <span>{t("wanted.pause")}</span>
                      </Button>
                    )}
                    {item.mismatchRecoveryEligible ? (
                      <Button
                        size="sm"
                        variant="outline"
                        className="w-full max-sm:h-10"
                        onClick={() =>
                          void triggerMismatchRecovery(item.titleId)
                        }
                      >
                        <RotateCcw className="h-4 w-4" />
                        <span>{t("wanted.actionRecoverMismatch")}</span>
                      </Button>
                    ) : null}
                  </div>
                  {expandedItemId === item.id ? (
                    <div className="mt-3 border-t border-border pt-3">
                      <StandbyReleasesList
                        items={standbyReleases}
                        loading={standbyLoading}
                        onQueued={refreshStandby}
                        onOpenItemMenu={onOpenItemMenu}
                      />
                      {decisionsLoading ? (
                        <p className="text-sm text-muted-foreground">
                          {t("wanted.loadingDecisions")}
                        </p>
                      ) : decisions.length === 0 ? (
                        <p className="text-sm text-muted-foreground">
                          {t("wanted.noDecisions")}
                        </p>
                      ) : (
                        <div className="space-y-2">
                          {decisions.map((d) => {
                            const scoringEntries = parseDecisionExplanation(
                              d.explanationJson,
                            );
                            const hasScoringBreakdown =
                              scoringEntries.length > 0;
                            const scoringExpanded = expandedDecisionIds.has(
                              d.id,
                            );

                            return (
                              <div
                                key={d.id}
                                className="rounded-lg border border-border bg-background/40 p-3"
                              >
                                <p className="break-words text-xs font-medium text-foreground">
                                  {d.releaseTitle}
                                </p>
                                <div className="mt-2 flex flex-wrap gap-2">
                                  {decisionBadge(d.decisionCode, t)}
                                  <span className="rounded bg-muted px-2 py-0.5 text-xs text-muted-foreground">
                                    {t("wanted.decScore")}:{" "}
                                    <ScoreValue score={d.candidateScore} />
                                  </span>
                                  <span className="rounded bg-muted px-2 py-0.5 text-xs text-muted-foreground">
                                    {t("wanted.decDelta")}:{" "}
                                    <ScoreValue score={d.scoreDelta} />
                                  </span>
                                  <DecidedByBadge
                                    id={selectorId(
                                      "wanted-release-decision-decided-by-mobile",
                                      d.id,
                                    )}
                                    step={d.decidedBy}
                                  />
                                </div>
                                <div className="mt-2 flex flex-wrap gap-3 text-xs text-muted-foreground">
                                  <span>{formatBytes(d.releaseSizeBytes)}</span>
                                  <span>
                                    {formatDate(d.createdAt, dateTimeFormat)}
                                  </span>
                                </div>
                                {hasScoringBreakdown ? (
                                  <div className="mt-3 border-t border-border pt-3">
                                    <button
                                      type="button"
                                      className="touch-target inline-flex items-center gap-1 text-xs text-muted-foreground hover:text-foreground"
                                      onClick={() =>
                                        toggleDecisionScoring(d.id)
                                      }
                                    >
                                      {scoringExpanded ? (
                                        <ChevronDown className="h-3.5 w-3.5" />
                                      ) : (
                                        <ChevronRight className="h-3.5 w-3.5" />
                                      )}
                                      <span>{t("wanted.scoreBreakdown")}</span>
                                    </button>
                                    {scoringExpanded ? (
                                      <ScoreLog
                                        entries={scoringEntries}
                                        total={d.candidateScore}
                                        className="mt-3 rounded-md border border-border"
                                      />
                                    ) : null}
                                  </div>
                                ) : null}
                              </div>
                            );
                          })}
                        </div>
                      )}
                    </div>
                  ) : null}
                </div>
              ))}
            </div>
          )
        ) : items.length === 0 && !loading ? (
          // An empty table is wider than its frame, so its message would sit
          // off to the side; the frame shows the message alone instead.
          <p className="rounded-[14px] border border-[var(--scry-border2)] bg-[var(--scry-surfC)] px-4 py-8 text-center text-sm text-[var(--scry-muted3)]">
            {emptyMessage}
          </p>
        ) : (
          <div
            {...menuHandlers}
            className={
              shouldScrollDesktopTable
                ? `min-h-0 flex-1 overflow-auto ${TABLE_FRAME_CLASS}`
                : "overflow-hidden rounded-[14px] border border-[var(--scry-border2)] bg-[var(--scry-surfC)]"
            }
          >
            <Table
              overflow="visible"
              layout="auto"
              density="dense"
              className="min-w-[1280px]"
            >
              <TableHeader
                className={
                  shouldScrollDesktopTable
                    ? "[&_th]:sticky [&_th]:top-0 [&_th]:z-10"
                    : undefined
                }
              >
                <TableRow>
                  <TableHead className="w-10 min-w-10 text-center" />
                  <TableHead className="w-[30%] min-w-[280px]">
                    {t("wanted.colTitle")}
                  </TableHead>
                  <TableHead className="min-w-[112px] text-center">
                    {t("nav.library")}
                  </TableHead>
                  <TableHead className="min-w-[80px] text-center">
                    {t("wanted.colType")}
                  </TableHead>
                  <TableHead className="min-w-[96px] text-center">
                    {t("wanted.colStatus")}
                  </TableHead>
                  <TableHead className="min-w-[128px] text-center">
                    {t("wanted.colConvergence")}
                  </TableHead>
                  <TableHead className="min-w-[144px] text-center">
                    {t("wanted.colLatestDecision")}
                  </TableHead>
                  <TableHead className="min-w-[128px] text-center">
                    {t("wanted.colLastSearch")}
                  </TableHead>
                  <TableHead className="min-w-[64px] text-center">
                    {t("wanted.colScore")}
                  </TableHead>
                  <TableHead className="min-w-[80px] text-center">
                    {t("wanted.colIndexers")}
                  </TableHead>
                  <TableActionsHead className="min-w-[120px]">
                    {t("label.actions")}
                  </TableActionsHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {items.map((item) => (
                  <Fragment key={item.id}>
                    <TableRow
                      id={wantedItemRowId(item.id)}
                      data-ui="wanted-item-row"
                      data-wanted-item-id={item.id}
                      data-wanted-title={item.titleName ?? item.titleId}
                      {...wantedItemDataAttributes(item)}
                      className={cn(
                        "group",
                        onOpenItemMenu && ITEM_MENU_HOLD_CLASS,
                      )}
                    >
                      <TableCell className="text-center">
                        <button
                          className="touch-target p-0.5 text-muted-foreground hover:text-foreground"
                          onClick={() =>
                            void loadItemDetails(item.id, item.standbyCount)
                          }
                        >
                          {expandedItemId === item.id ? (
                            <ChevronDown className="h-4 w-4" />
                          ) : (
                            <ChevronRight className="h-4 w-4" />
                          )}
                        </button>
                      </TableCell>
                      <TableCell
                        className="min-w-0 text-sm"
                        title={item.titleName ?? item.titleId}
                      >
                        <button
                          type="button"
                          data-wanted-item-open
                          className="block min-w-0 max-w-full text-left hover:text-foreground pointer-coarse:min-h-10"
                          onClick={() => openWantedItemOverview(item)}
                        >
                          <div className="whitespace-normal break-words font-medium hover:underline">
                            {item.titleName ?? item.titleId.slice(0, 8)}
                          </div>
                          <div className="truncate text-xs text-muted-foreground">
                            {wantedItemSubtitle(item, t)}
                          </div>
                          {item.sourceProvider ? (
                            <div className="truncate text-xs text-muted-foreground">
                              {item.sourceProvider}
                            </div>
                          ) : null}
                        </button>
                        <div className="mt-1 pointer-coarse:mt-3">
                          <StandbyChip
                            item={item}
                            expanded={expandedItemId === item.id}
                            onExpand={() =>
                              void loadItemDetails(item.id, item.standbyCount)
                            }
                          />
                        </div>
                      </TableCell>
                      <TableCell className="text-center text-xs text-muted-foreground">
                        <span className="block truncate">
                          {item.libraryName ??
                            item.libraryId ??
                            t("nav.library")}
                        </span>
                      </TableCell>
                      <TableCell className="text-center">
                        {formatWantedMediaType(item.mediaType, t)}
                      </TableCell>
                      <TableCell className="text-center">
                        {statusBadge(item.status, t)}
                      </TableCell>
                      <TableCell className="text-center">
                        <WantedProgress item={item} />
                        <NoStandbyCandidates item={item} />
                      </TableCell>
                      <TableCell className="text-center text-xs">
                        {item.latestReleaseDecision ? (
                          <div className="space-y-1">
                            {decisionBadge(
                              item.latestReleaseDecision.decisionCode,
                              t,
                            )}
                            <div className="text-muted-foreground">
                              {formatDate(
                                item.latestReleaseDecision.createdAt,
                                dateTimeFormat,
                              )}
                            </div>
                          </div>
                        ) : (
                          "—"
                        )}
                      </TableCell>
                      <TableCell className="text-center text-xs">
                        {formatDate(item.lastSearchAt, dateTimeFormat)}
                      </TableCell>
                      <TableCodeCell className="text-center">
                        <ScoreValue score={item.currentScore} />
                      </TableCodeCell>
                      <TableCodeCell className="text-center">
                        {item.indexersCovered}/{item.indexersRouted}
                      </TableCodeCell>
                      <TableActionsCell className="min-w-[120px]">
                        <div className="flex flex-wrap justify-center gap-1 pointer-coarse:gap-4">
                          {isHeldOnAvailability(
                            item.movieAvailability,
                          ) ? null : (
                            <IconButton
                              id={wantedItemSearchNowId(item.id)}
                              data-ui="wanted-item-search-now"
                              data-wanted-item-id={item.id}
                              label={t("wanted.searchNow")}
                              appearance="ghost"
                              className="h-7 w-7"
                              onClick={() => void triggerSearch(item.id)}
                            >
                              <Zap className="h-3.5 w-3.5" />
                            </IconButton>
                          )}
                          {item.status === "PAUSED" ? (
                            <IconButton
                              label={t("wanted.resume")}
                              appearance="ghost"
                              className="h-7 w-7"
                              onClick={() => void resumeItem(item.id)}
                            >
                              <Play className="h-3.5 w-3.5" />
                            </IconButton>
                          ) : (
                            <IconButton
                              label={t("wanted.pause")}
                              appearance="ghost"
                              className="h-7 w-7"
                              onClick={() => void pauseItem(item.id)}
                            >
                              <Pause className="h-3.5 w-3.5" />
                            </IconButton>
                          )}
                          {item.mismatchRecoveryEligible ? (
                            <IconButton
                              label={t("wanted.actionRecoverMismatch")}
                              appearance="ghost"
                              className="h-7 w-7"
                              onClick={() =>
                                void triggerMismatchRecovery(item.titleId)
                              }
                            >
                              <RotateCcw className="h-3.5 w-3.5" />
                            </IconButton>
                          ) : null}
                        </div>
                      </TableActionsCell>
                    </TableRow>
                    {expandedItemId === item.id && (
                      <TableRow>
                        <TableCell
                          colSpan={11}
                          className="space-y-3 bg-muted/30 p-4"
                        >
                          <StandbyReleasesList
                            items={standbyReleases}
                            loading={standbyLoading}
                            onQueued={refreshStandby}
                            onOpenItemMenu={onOpenItemMenu}
                          />
                          {decisionsLoading ? (
                            <p className="text-sm text-muted-foreground">
                              {t("wanted.loadingDecisions")}
                            </p>
                          ) : decisions.length === 0 ? (
                            <p className="text-sm text-muted-foreground">
                              {t("wanted.noDecisions")}
                            </p>
                          ) : (
                            <Table
                              overflow="clip"
                              layout="fixed"
                              density="dense"
                              wrapperClassName={`overflow-hidden ${TABLE_FRAME_CLASS}`}
                            >
                              <TableHeader>
                                <TableRow>
                                  <TableHead className="w-10 text-center" />
                                  <TableHead>
                                    {t("wanted.decRelease")}
                                  </TableHead>
                                  <TableHead className="w-28 text-center">
                                    {t("wanted.decDecision")}
                                  </TableHead>
                                  <TableHead className="w-24 text-center">
                                    {t("wanted.decScore")}
                                  </TableHead>
                                  <TableHead className="w-24 text-center">
                                    {t("wanted.decDelta")}
                                  </TableHead>
                                  <TableHead className="w-28 text-center">
                                    {t("wanted.decSize")}
                                  </TableHead>
                                  <TableHead className="w-32 text-center">
                                    {t("wanted.decDate")}
                                  </TableHead>
                                </TableRow>
                              </TableHeader>
                              <TableBody>
                                {decisions.map((d) => {
                                  const scoringEntries =
                                    parseDecisionExplanation(d.explanationJson);
                                  const hasScoringBreakdown =
                                    scoringEntries.length > 0;
                                  const scoringExpanded =
                                    expandedDecisionIds.has(d.id);

                                  return (
                                    <Fragment key={d.id}>
                                      <TableRow>
                                        <TableCell className="text-center">
                                          {hasScoringBreakdown ? (
                                            <button
                                              type="button"
                                              className="touch-target p-0.5 text-muted-foreground hover:text-foreground"
                                              onClick={() =>
                                                toggleDecisionScoring(d.id)
                                              }
                                            >
                                              {scoringExpanded ? (
                                                <ChevronDown className="h-4 w-4" />
                                              ) : (
                                                <ChevronRight className="h-4 w-4" />
                                              )}
                                            </button>
                                          ) : null}
                                        </TableCell>
                                        <TableCell
                                          className="truncate text-xs"
                                          title={d.releaseTitle}
                                        >
                                          {d.releaseTitle}
                                        </TableCell>
                                        <TableCell className="text-center">
                                          <div className="flex flex-col items-center gap-1">
                                            {decisionBadge(d.decisionCode, t)}
                                            <DecidedByBadge
                                              id={selectorId(
                                                "wanted-release-decision-decided-by",
                                                d.id,
                                              )}
                                              step={d.decidedBy}
                                            />
                                          </div>
                                        </TableCell>
                                        <TableCodeCell className="text-center">
                                          <ScoreValue
                                            score={d.candidateScore}
                                          />
                                        </TableCodeCell>
                                        <TableCodeCell className="text-center">
                                          <ScoreValue score={d.scoreDelta} />
                                        </TableCodeCell>
                                        <TableCodeCell className="text-center text-xs">
                                          {formatBytes(d.releaseSizeBytes)}
                                        </TableCodeCell>
                                        <TableCell className="text-center text-xs">
                                          {formatDate(
                                            d.createdAt,
                                            dateTimeFormat,
                                          )}
                                        </TableCell>
                                      </TableRow>
                                      {scoringExpanded ? (
                                        <TableRow>
                                          <TableCell
                                            colSpan={7}
                                            className="p-0"
                                          >
                                            <ScoreLog
                                              entries={scoringEntries}
                                              total={d.candidateScore}
                                            />
                                          </TableCell>
                                        </TableRow>
                                      ) : null}
                                    </Fragment>
                                  );
                                })}
                              </TableBody>
                            </Table>
                          )}
                        </TableCell>
                      </TableRow>
                    )}
                  </Fragment>
                ))}
              </TableBody>
            </Table>
          </div>
        )}

        {total > limit && (
          <div className="mt-4 flex flex-col gap-2 sm:flex-row sm:items-center sm:justify-between">
            <Button
              className="w-full max-sm:h-10 sm:w-auto"
              size="sm"
              variant="outline"
              disabled={!hasPrev}
              onClick={() => setOffset(Math.max(0, offset - limit))}
            >
              {t("wanted.prev")}
            </Button>
            <span className="text-sm max-sm:text-center text-muted-foreground">
              {offset + 1}–{Math.min(offset + limit, total)} / {total}
            </span>
            <Button
              className="w-full max-sm:h-10 sm:w-auto"
              size="sm"
              variant="outline"
              disabled={!hasNext}
              onClick={() => setOffset(offset + limit)}
            >
              {t("wanted.next")}
            </Button>
          </div>
        )}
      </CardContent>
    </Card>
  );
}

function formatTimeRemaining(delayUntil: string, t: Translate): string {
  const target = new Date(delayUntil).getTime();
  const now = Date.now();
  const diff = target - now;
  if (diff <= 0) return t("wanted.timeNow");
  const hours = Math.floor(diff / (1000 * 60 * 60));
  const minutes = Math.floor((diff % (1000 * 60 * 60)) / (1000 * 60));
  if (hours > 0) {
    return t("wanted.timeHoursMinutes", { hours, minutes });
  }
  return t("wanted.timeMinutes", { minutes });
}

const PENDING_STATUS_LABEL_KEYS: Record<PendingReleaseStatus, string> = {
  WAITING: "pending.status.waiting",
  STANDBY: "pending.status.standby",
  PROCESSING: "pending.status.processing",
  GRABBED: "wanted.status.grabbed",
  SUPERSEDED: "pending.status.superseded",
  EXPIRED: "pending.status.expired",
  DISMISSED: "pending.status.dismissed",
  NEEDS_REVIEW: "pending.status.needsReview",
};

const PENDING_PHASE_LABEL_KEYS: Record<PendingReleaseStatus, string> = {
  WAITING: "pending.phase.scheduled",
  STANDBY: "pending.phase.scheduled",
  PROCESSING: "pending.status.processing",
  GRABBED: "wanted.status.grabbed",
  SUPERSEDED: "pending.status.superseded",
  EXPIRED: "pending.phase.closed",
  DISMISSED: "pending.phase.closed",
  NEEDS_REVIEW: "pending.phase.needsReview",
};

function pendingStatusBadge(status: PendingReleaseStatus, t: Translate) {
  const cls =
    status === "GRABBED"
      ? "border-[var(--scry-success-border)] bg-[var(--scry-success-bg)] text-[var(--scry-success-text)]"
      : status === "EXPIRED" || status === "DISMISSED"
        ? "border-[var(--scry-danger-border)] bg-[var(--scry-danger-bg)] text-[var(--scry-danger-text)]"
        : status === "PROCESSING"
          ? "border-[var(--scry-info-border)] bg-[var(--scry-info-bg)] text-[var(--scry-info-text)]"
          : status === "SUPERSEDED" || status === "NEEDS_REVIEW"
            ? "border-[var(--scry-warning-border)] bg-[var(--scry-warning-bg)] text-[var(--scry-warning-text)]"
            : "border-[var(--scry-border2)] bg-[var(--scry-chip)] text-[var(--scry-muted2)]";
  return (
    <span
      className={`inline-flex rounded-full border px-2 py-0.5 text-xs font-medium ${cls}`}
    >
      {t(PENDING_STATUS_LABEL_KEYS[status])}
    </span>
  );
}

function pendingPhaseBadge(status: PendingReleaseStatus, t: Translate) {
  return (
    <span className="inline-flex rounded-full border border-[rgba(var(--scry-accent-rgb),0.24)] bg-[rgba(var(--scry-accent-rgb),0.13)] px-2 py-0.5 text-xs font-medium text-[var(--scry-accent-text)]">
      {t(PENDING_PHASE_LABEL_KEYS[status])}
    </span>
  );
}

function PendingReleasesCard({
  state,
  onOpenItemMenu,
}: {
  state: PendingViewState;
  onOpenItemMenu?: OpenItemMenu;
}) {
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const contentRef = useRef<HTMLDivElement | null>(null);
  const [useCards, setUseCards] = useState(true);
  useEffect(() => {
    const element = contentRef.current;
    if (!element) return;
    // Fixed columns need 1176px; leave room for the release title and padding.
    const updateLayout = () => setUseCards(element.clientWidth < 1536);
    updateLayout();
    if (typeof ResizeObserver === "undefined") {
      window.addEventListener("resize", updateLayout);
      return () => window.removeEventListener("resize", updateLayout);
    }
    const observer = new ResizeObserver(updateLayout);
    observer.observe(element);
    return () => observer.disconnect();
  }, []);
  const loadMoreRef = useRef<HTMLDivElement | null>(null);
  const {
    items,
    loading,
    hasMore,
    loadingMore,
    loadMoreItems,
    forceGrab,
    dismiss,
  } = state;
  const [expandedPendingId, setExpandedPendingId] = useState<string | null>(
    null,
  );

  const togglePendingExpanded = (id: string) => {
    setExpandedPendingId((current) => (current === id ? null : id));
  };

  const itemsById = useMemo(
    () => new Map(items.map((item) => [item.id, item])),
    [items],
  );
  const menuGesture = useItemMenuGesture((ask: ItemMenuAsk) => {
    const row = ask.target.closest<HTMLElement>(PENDING_RELEASE_SELECTOR);
    const item = itemsById.get(row?.dataset.pendingReleaseId ?? "");
    if (!item) return;
    onOpenItemMenu?.({
      anchor: ask.anchor,
      byKeyboard: ask.byKeyboard,
      heading: item.releaseTitle,
      label: t("title.menuActionsFor", { name: item.releaseTitle }),
      entries: [
        {
          kind: "action",
          id: "force-grab",
          label: t("pending.forceGrab"),
          icon: Download,
          onSelect: () => void forceGrab(item.id),
        },
        {
          kind: "action",
          id: "dismiss",
          label: t("pending.dismiss"),
          icon: ThumbsDown,
          onSelect: () => void dismiss(item.id),
        },
      ],
      opener: document.getElementById(
        selectorId(
          "pending-release",
          useCards ? "force-grab-card" : "force-grab",
          item.id,
        ),
      ),
    });
  }, PENDING_RELEASE_MENU_ITEMS);

  useEffect(() => {
    const node = loadMoreRef.current;
    if (!node || !hasMore || loadingMore) {
      return;
    }

    if (typeof IntersectionObserver === "undefined") {
      void loadMoreItems();
      return;
    }

    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((entry) => entry.isIntersecting)) {
          void loadMoreItems();
        }
      },
      { rootMargin: "900px 0px" },
    );
    observer.observe(node);
    return () => {
      observer.disconnect();
    };
  }, [hasMore, items.length, loadMoreItems, loadingMore]);

  return (
    <Card className="overflow-hidden rounded-none border-0 bg-transparent p-0 shadow-none">
      <CardContent>
        <div ref={contentRef} {...(onOpenItemMenu ? menuGesture : undefined)}>
          {useCards ? (
            items.length === 0 && !loading ? (
              <p className="rounded-[14px] border border-[var(--scry-border2)] bg-[var(--scry-surfC)] px-4 py-8 text-center text-sm text-[var(--scry-muted3)]">
                {t("pending.noItems")}
              </p>
            ) : (
              <div className="space-y-3">
                {items.map((item) => {
                  const expanded = expandedPendingId === item.id;
                  return (
                    <div
                      key={item.id}
                      id={selectorId("pending-release", "card", item.id)}
                      data-ui="pending-release-row"
                      data-release-title={item.releaseTitle}
                      data-pending-status={item.status}
                      data-pending-release-id={item.id}
                      className={cn(
                        "rounded-[14px] border border-[var(--scry-border2)] bg-[var(--scry-surfC)] p-3 shadow-[0_12px_28px_rgba(2,6,23,0.10)]",
                        onOpenItemMenu && ITEM_MENU_HOLD_CLASS,
                      )}
                    >
                      <div className="flex items-start gap-2">
                        <button
                          type="button"
                          className="touch-target [--touch-spread:10px] mt-0.5 p-0.5 text-muted-foreground hover:text-foreground"
                          onClick={() => togglePendingExpanded(item.id)}
                        >
                          {expanded ? (
                            <ChevronDown className="h-4 w-4" />
                          ) : (
                            <ChevronRight className="h-4 w-4" />
                          )}
                        </button>
                        <div className="min-w-0 flex-1">
                          <p className="break-words text-sm font-medium text-foreground">
                            {item.releaseTitle}
                          </p>
                          {qualityProfileRowLabel(item.qualityProfile, t) ? (
                            <p className="mt-1 text-xs text-muted-foreground">
                              {qualityProfileRowLabel(item.qualityProfile, t)}
                            </p>
                          ) : null}
                          <div className="mt-2 flex flex-wrap gap-2">
                            {pendingStatusBadge(item.status, t)}
                            {pendingPhaseBadge(item.status, t)}
                          </div>
                        </div>
                      </div>
                      <div className="mt-2 grid grid-cols-2 gap-2 text-xs text-muted-foreground">
                        <div>
                          <span className="block">{t("pending.colScore")}</span>
                          <ScoreValue score={item.releaseScore} />
                        </div>
                        <div>
                          <span className="block">{t("pending.colSize")}</span>
                          <span className="font-[family-name:var(--font-code)] text-foreground">
                            {item.releaseSizeBytes == null
                              ? "—"
                              : formatBytes(item.releaseSizeBytes)}
                          </span>
                        </div>
                        <div>
                          <span className="block">
                            {t("pending.colIndexer")}
                          </span>
                          <span className="text-foreground">
                            {item.indexerSource ?? "—"}
                          </span>
                        </div>
                        <div>
                          <span className="block">
                            {t("pending.colDelayUntil")}
                          </span>
                          <Hint
                            className="text-foreground"
                            hint={formatDate(item.delayUntil, dateTimeFormat)}
                          >
                            {formatTimeRemaining(item.delayUntil, t)}
                          </Hint>
                        </div>
                        <div>
                          <span className="block">
                            {t("pending.colReason")}
                          </span>
                          <span className="text-foreground">
                            {pendingReleaseReasonText(
                              item.lastDecisionCode,
                              t,
                            ) ?? "—"}
                          </span>
                        </div>
                        <div>
                          <span className="block">{t("pending.colRole")}</span>
                          <span className="text-foreground">
                            {item.role === "PRIMARY"
                              ? t("pending.role.primary")
                              : t("pending.role.fallback")}
                          </span>
                        </div>
                      </div>
                      <p className="mt-2 text-xs text-muted-foreground">
                        {formatDate(item.addedAt, dateTimeFormat)}
                      </p>
                      {expanded ? (
                        <div className="mt-3 grid gap-2 rounded-[10px] border border-[var(--scry-border3)] bg-well p-3 text-xs">
                          <div>
                            <span className="block text-muted-foreground">
                              {t(
                                "settings.notificationScopeIdPlaceholderTitle",
                              )}
                            </span>
                            <span className="break-all text-foreground">
                              {item.titleId}
                            </span>
                          </div>
                          <div>
                            <span className="block text-muted-foreground">
                              {t("uiText.wantedItem")}
                            </span>
                            <span className="break-all text-foreground">
                              {item.wantedItemId}
                            </span>
                          </div>
                        </div>
                      ) : null}
                      <div className="mt-3 flex gap-2">
                        <Button
                          size="sm"
                          variant="secondary"
                          id={selectorId(
                            "pending-release",
                            "force-grab-card",
                            item.id,
                          )}
                          className="flex-1 max-sm:h-10"
                          onClick={() => void forceGrab(item.id)}
                        >
                          <Download className="h-4 w-4" />
                          <span>{t("pending.forceGrab")}</span>
                        </Button>
                        <Button
                          size="sm"
                          variant="outline"
                          id={selectorId(
                            "pending-release",
                            "dismiss-card",
                            item.id,
                          )}
                          className="flex-1 max-sm:h-10"
                          onClick={() => void dismiss(item.id)}
                        >
                          <ThumbsDown className="h-4 w-4" />
                          <span>{t("pending.dismiss")}</span>
                        </Button>
                      </div>
                    </div>
                  );
                })}
              </div>
            )
          ) : items.length === 0 && !loading ? (
            <p className="rounded-[14px] border border-[var(--scry-border2)] bg-[var(--scry-surfC)] px-4 py-8 text-center text-sm text-[var(--scry-muted3)]">
              {t("pending.noItems")}
            </p>
          ) : (
            <div className={`overflow-hidden ${TABLE_FRAME_CLASS}`}>
              <Table overflow="clip" layout="fixed" density="dense">
                <TableHeader>
                  <TableRow>
                    <TableHead className="w-10 text-center" />
                    <TableHead>{t("pending.colRelease")}</TableHead>
                    <TableHead className="w-28 text-center">
                      {t("wanted.colStatus")}
                    </TableHead>
                    <TableHead className="w-28 text-center">
                      {t("wanted.colPhase")}
                    </TableHead>
                    <TableHead className="w-20 text-center">
                      {t("pending.colScore")}
                    </TableHead>
                    <TableHead className="w-28 text-center">
                      {t("pending.colSize")}
                    </TableHead>
                    <TableHead className="w-32 text-center">
                      {t("pending.colIndexer")}
                    </TableHead>
                    <TableHead className="w-32 text-center">
                      {t("pending.colAddedAt")}
                    </TableHead>
                    <TableHead className="w-32 text-center">
                      {t("pending.colDelayUntil")}
                    </TableHead>
                    <TableHead className="w-36 text-center">
                      {t("pending.colReason")}
                    </TableHead>
                    <TableHead className="w-24 text-center">
                      {t("pending.colRole")}
                    </TableHead>
                    <TableActionsHead className="w-24">
                      {t("label.actions")}
                    </TableActionsHead>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  {items.map((item) => {
                    const expanded = expandedPendingId === item.id;
                    return (
                      <Fragment key={item.id}>
                        <TableRow
                          id={selectorId("pending-release", "row", item.id)}
                          data-ui="pending-release-row"
                          data-release-title={item.releaseTitle}
                          data-pending-status={item.status}
                          data-pending-release-id={item.id}
                          className={
                            onOpenItemMenu ? ITEM_MENU_HOLD_CLASS : undefined
                          }
                        >
                          <TableCell className="text-center">
                            <button
                              type="button"
                              id={selectorId(
                                "pending-release",
                                "expand",
                                item.id,
                              )}
                              className="touch-target p-0.5 text-muted-foreground hover:text-foreground"
                              onClick={() => togglePendingExpanded(item.id)}
                            >
                              {expanded ? (
                                <ChevronDown className="h-4 w-4" />
                              ) : (
                                <ChevronRight className="h-4 w-4" />
                              )}
                            </button>
                          </TableCell>
                          <TableCell
                            className="truncate text-sm"
                            title={item.releaseTitle}
                          >
                            {item.releaseTitle}
                            {qualityProfileRowLabel(item.qualityProfile, t) ? (
                              <span className="block truncate text-xs text-muted-foreground">
                                {qualityProfileRowLabel(item.qualityProfile, t)}
                              </span>
                            ) : null}
                          </TableCell>
                          <TableCell className="text-center">
                            {pendingStatusBadge(item.status, t)}
                          </TableCell>
                          <TableCell className="text-center">
                            {pendingPhaseBadge(item.status, t)}
                          </TableCell>
                          <TableCodeCell className="text-center">
                            <ScoreValue score={item.releaseScore} />
                          </TableCodeCell>
                          <TableCodeCell className="text-center text-xs">
                            {item.releaseSizeBytes == null
                              ? "—"
                              : formatBytes(item.releaseSizeBytes)}
                          </TableCodeCell>
                          <TableCell className="text-center text-xs">
                            {item.indexerSource ?? "—"}
                          </TableCell>
                          <TableCell className="text-center text-xs">
                            {formatDate(item.addedAt, dateTimeFormat)}
                          </TableCell>
                          <TableCell className="text-center text-xs">
                            <span
                              title={formatDate(
                                item.delayUntil,
                                dateTimeFormat,
                              )}
                            >
                              {formatTimeRemaining(item.delayUntil, t)}
                            </span>
                          </TableCell>
                          <TableCell
                            className="truncate text-center text-xs"
                            title={
                              pendingReleaseReasonText(
                                item.lastDecisionCode,
                                t,
                              ) ?? undefined
                            }
                          >
                            {pendingReleaseReasonText(
                              item.lastDecisionCode,
                              t,
                            ) ?? "—"}
                          </TableCell>
                          <TableCell className="text-center text-xs">
                            {item.role === "PRIMARY"
                              ? t("pending.role.primary")
                              : t("pending.role.fallback")}
                          </TableCell>
                          <TableActionsCell className="w-24">
                            <div className="flex justify-center gap-1">
                              <IconButton
                                id={selectorId(
                                  "pending-release",
                                  "force-grab",
                                  item.id,
                                )}
                                label={t("pending.forceGrab")}
                                appearance="ghost"
                                className="h-7 w-7"
                                onClick={() => void forceGrab(item.id)}
                              >
                                <Download className="h-3.5 w-3.5" />
                              </IconButton>
                              <IconButton
                                id={selectorId(
                                  "pending-release",
                                  "dismiss",
                                  item.id,
                                )}
                                label={t("pending.dismiss")}
                                appearance="ghost"
                                className="h-7 w-7"
                                onClick={() => void dismiss(item.id)}
                              >
                                <ThumbsDown className="h-3.5 w-3.5" />
                              </IconButton>
                            </div>
                          </TableActionsCell>
                        </TableRow>
                        {expanded ? (
                          <TableRow>
                            <TableCell
                              colSpan={12}
                              className="bg-background/30 p-4"
                            >
                              <div className="grid grid-cols-1 gap-3 text-xs sm:grid-cols-2 lg:grid-cols-4">
                                <div>
                                  <span className="block text-muted-foreground">
                                    {t(
                                      "settings.notificationScopeIdPlaceholderTitle",
                                    )}
                                  </span>
                                  <span className="break-all text-foreground">
                                    {item.titleId}
                                  </span>
                                </div>
                                <div>
                                  <span className="block text-muted-foreground">
                                    {t("uiText.wantedItem")}
                                  </span>
                                  <span className="break-all text-foreground">
                                    {item.wantedItemId}
                                  </span>
                                </div>
                                <div>
                                  <span className="block text-muted-foreground">
                                    {t("pending.colAddedAt")}
                                  </span>
                                  <span className="text-foreground">
                                    {formatDate(item.addedAt, dateTimeFormat)}
                                  </span>
                                </div>
                                <div>
                                  <span className="block text-muted-foreground">
                                    {t("pending.colDelayUntil")}
                                  </span>
                                  <span className="text-foreground">
                                    {formatDate(
                                      item.delayUntil,
                                      dateTimeFormat,
                                    )}
                                  </span>
                                </div>
                                <div>
                                  <span className="block text-muted-foreground">
                                    {t("pending.colReason")}
                                  </span>
                                  <span className="text-foreground">
                                    {pendingReleaseReasonText(
                                      item.lastDecisionCode,
                                      t,
                                    ) ?? "—"}
                                  </span>
                                </div>
                                <div>
                                  <span className="block text-muted-foreground">
                                    {t("pending.colRole")}
                                  </span>
                                  <span className="text-foreground">
                                    {item.role === "PRIMARY"
                                      ? t("pending.role.primary")
                                      : t("pending.role.fallback")}
                                  </span>
                                </div>
                              </div>
                            </TableCell>
                          </TableRow>
                        ) : null}
                      </Fragment>
                    );
                  })}
                </TableBody>
              </Table>
            </div>
          )}
          <div ref={loadMoreRef} aria-hidden="true" className="h-px" />
          {loadingMore ? (
            <p className="mt-3 text-center text-sm text-muted-foreground">
              {t("wanted.refreshing")}
            </p>
          ) : null}
        </div>
      </CardContent>
    </Card>
  );
}
