import { grabDecision } from "@/lib/utils/release-decision-code";
import { isArchivePasswordFailure } from "@/lib/utils/archive-password-reason";
import * as React from "react";
import { Link } from "react-router";
import { useQuery } from "urql";
import { Link2Off, RotateCcw } from "lucide-react";
import { Button } from "@/components/ui/button";
import { TableDisclosureButton } from "@/components/ui/table-disclosure-button";
import {
  CalendarEventHoverCard,
  type CalendarEpisodeItem,
} from "@/components/views/calendar-view";
import { PasswordRetryDialog } from "@/components/dialogs/password-retry-dialog";
import {
  Table,
  TableActionsHead,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { ActionTooltip } from "@/components/ui/tooltip";
import type { TitleHistoryEvent } from "@/lib/types";
import { useItemMenu, type ItemMenuRequest } from "@/components/ui/item-menu";
import {
  RECORD_MENU_CLASS,
  recordMenuItem,
  useRecordMenuGesture,
} from "@/components/views/settings/record-menu";
import { cn } from "@/lib/utils";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import { useIsMobile } from "@/lib/hooks/use-mobile";
import {
  useDownloadPasswordRetry,
  type DownloadPasswordRetryTarget,
} from "@/lib/hooks/use-download-password-retry";
import { formatUiDate, formatUiTime } from "@/lib/utils/date-format";
import {
  compareHistoryEpisodes,
  formatHistoryEpisodeLabel,
  type HistoryEpisodeDisplay,
} from "@/lib/utils/history-episodes";
import { redactHistoryApiKeys } from "@/lib/utils/history-redaction";
import {
  historyHoverData,
  historyHoverDetails,
  historyHoverString,
  type HistoryHoverDetails,
} from "@/lib/utils/history-hover";
import { selectorId } from "@/lib/utils/dom-ids";
import { failedLinkPlacements } from "@/lib/utils/history-placements";
import { qualityProfileRowLabel } from "@/lib/types/title-quality-profiles";
import { buildOverviewDetailPath } from "@/lib/utils/routing";
import type { ViewId } from "@/components/root/types";
import { HistoryEventIcon } from "./history-event-icon";
import {
  HistoryEventDetailContent,
  buildHistoryEventDetail,
} from "./history-event-detail";
import {
  getTitleHistoryEventLabel,
  getTitleHistoryEventMeta,
  SUBTITLE_HISTORY_EVENT_TYPES,
} from "./title-history-event-meta";
import { LoadingMark } from "@/components/common/loading-mark";
import { TABLE_FRAME_CLASS } from "@/lib/utils/panel-styles";

/**
 * Panel chrome for the history table — the framed surface settings tables pass
 * to `wrapperClassName`, so the table reads as one bordered card wherever it is
 * embedded. Callers own the frame and supply their own `overflow` (both `auto`
 * and `hidden` clip the header gradient to the radius) because only they know
 * whether the table is the scroller or a block inside one.
 */
export const HISTORY_TABLE_SHELL_CLASS = TABLE_FRAME_CLASS;

/** Stand-in rendered when an event carries no name or path to show. */
const HISTORY_EMPTY_VALUE = "\u2014";

function primarySourceLabel(event: TitleHistoryEvent): string {
  return redactHistoryApiKeys(
    event.displayTitle ??
      event.sourceTitle ??
      event.sourcePath ??
      event.destPath ??
      HISTORY_EMPTY_VALUE,
  );
}

function historySource(
  event: TitleHistoryEvent,
): { label: string; to: string } | null {
  if (SUBTITLE_HISTORY_EVENT_TYPES.has(event.eventType)) {
    // A subtitle row's source is the subtitle provider that served it.
    const provider = event.sourceSystem;
    return provider?.trim()
      ? { label: redactHistoryApiKeys(provider), to: "/automation/subtitles" }
      : null;
  }
  const isGrab = event.eventType === "grabbed";
  const label = isGrab
    ? (event.sourceProvider ?? event.sourceHint ?? event.sourceSystem)
    : (event.clientName ?? event.sourceSystem ?? event.sourceHint);
  if (!label?.trim()) {
    return null;
  }

  return {
    label: redactHistoryApiKeys(label),
    to: isGrab ? "/integrations/indexers" : "/integrations/download-clients",
  };
}

function actorLabel(event: TitleHistoryEvent): string {
  return (
    event.actorDisplayName ?? event.actorUserId ?? event.actorKind ?? "\u2014"
  );
}

function historyTypeLabel(
  event: TitleHistoryEvent,
  t: ReturnType<typeof useTranslate>,
): string {
  switch (grabDecision(event.scoring?.decisionCode)) {
    case "upgrade":
      return t("history.upgrade");
    case "manual_override":
      return t("scoring.manualOverride");
    case "initial":
    case null:
      return event.eventType === "file_upgraded"
        ? t("history.upgrade")
        : t("history.initial");
  }
}

// What the title column shows. An unlinked grab has no catalog title, so its
// name comes from the release the grab submitted under; falling back to the
// title id would print an empty string for it.
function historyEventTitleLabel(event: TitleHistoryEvent): string {
  return event.titleName ?? event.titleId ?? "";
}

function titleHistoryHref(event: TitleHistoryEvent): string | null {
  const viewByFacet: Record<string, ViewId> = {
    MOVIE: "movies",
    SERIES: "series",
    ANIME: "anime",
  };
  const view = viewByFacet[event.facet?.trim().toUpperCase() ?? ""];
  // An unlinked grab (spec 0002, D8) records a facet but no title: nothing to link to.
  const titleId = event.titleId?.trim() ?? "";
  if (!view || !titleId) {
    return null;
  }

  return `${buildOverviewDetailPath(view, null, null)}?id=${encodeURIComponent(titleId)}`;
}

function historyEpisodeHref(
  event: TitleHistoryEvent,
  episodeId: string,
): string | null {
  const titleHref = titleHistoryHref(event);
  return titleHref
    ? `${titleHref}&episodeId=${encodeURIComponent(episodeId)}`
    : null;
}

type HistoryEpisode = HistoryEpisodeDisplay;

function calendarEpisodeForHistoryEvent(
  event: TitleHistoryEvent,
  details: HistoryHoverDetails,
  episodeLabel?: string | null,
): CalendarEpisodeItem {
  const libraryName = event.sourceSystem ?? event.clientName ?? null;
  return {
    id: event.id,
    titleId: event.titleId ?? "",
    libraryId: libraryName ?? "Scryer",
    libraryName,
    titleName: historyEventTitleLabel(event),
    titleFacet: details.facet?.toLowerCase() ?? "",
    seasonNumber: null,
    episodeNumber: null,
    episodeTitle: episodeLabel ?? null,
    overview: event.quality,
    imageUrl: null,
    airDate: event.occurredAt,
    monitored: true,
    playbackLinks: [],
    mediaAvailability: { state: "UNMONITORED", primaryQualityLabel: null },
  };
}

function HistoryTitleHoverLink({
  event,
  label,
  href,
  className,
  episodeLabel,
}: {
  event: TitleHistoryEvent;
  label: string;
  href: string | null;
  className: string;
  episodeLabel?: string | null;
}) {
  const isMobile = useIsMobile();
  const [previewAnchor, setPreviewAnchor] = React.useState<{
    top: number;
    right: number;
    bottom: number;
    left: number;
  } | null>(null);
  const hoverTimerRef = React.useRef<number | null>(null);
  const canPreview =
    event.eventType === "imported" || event.eventType === "file_upgraded";
  const details = historyHoverDetails(event);

  const clearHoverTimer = React.useCallback(() => {
    if (hoverTimerRef.current !== null) {
      window.clearTimeout(hoverTimerRef.current);
      hoverTimerRef.current = null;
    }
  }, []);

  const scheduleClose = React.useCallback(() => {
    clearHoverTimer();
    hoverTimerRef.current = window.setTimeout(() => {
      setPreviewAnchor(null);
      hoverTimerRef.current = null;
    }, 180);
  }, [clearHoverTimer]);

  const handleMouseEnter = React.useCallback(
    (target: HTMLElement) => {
      if (!canPreview || isMobile) return;
      clearHoverTimer();
      const rect = target.getBoundingClientRect();
      setPreviewAnchor({
        top: rect.top,
        right: rect.right,
        bottom: rect.bottom,
        left: rect.left,
      });
    },
    [canPreview, clearHoverTimer, isMobile],
  );

  React.useEffect(() => () => clearHoverTimer(), [clearHoverTimer]);

  React.useEffect(() => {
    if (!previewAnchor) return;
    const closePreview = () => setPreviewAnchor(null);
    window.addEventListener("resize", closePreview);
    window.addEventListener("scroll", closePreview, true);
    return () => {
      window.removeEventListener("resize", closePreview);
      window.removeEventListener("scroll", closePreview, true);
    };
  }, [previewAnchor]);

  const hoverProps = canPreview
    ? {
        onMouseEnter: (mouseEvent: React.MouseEvent<HTMLElement>) =>
          handleMouseEnter(mouseEvent.currentTarget),
        onMouseLeave: scheduleClose,
      }
    : undefined;
  const content = href ? (
    <Link to={href} className={className} title={label} {...hoverProps}>
      {label}
    </Link>
  ) : (
    <span className={className} title={label} {...hoverProps}>
      {label}
    </span>
  );

  return (
    <>
      {content}
      {!isMobile && previewAnchor ? (
        <CalendarEventHoverCard
          key={event.id}
          posterFallbackUrl={details.posterUrl}
          preview={{
            episode: calendarEpisodeForHistoryEvent(
              event,
              details,
              episodeLabel,
            ),
            anchor: previewAnchor,
          }}
          onMouseEnter={clearHoverTimer}
          onMouseLeave={scheduleClose}
        />
      ) : null}
    </>
  );
}

function historyEpisodesQuery(episodeCount: number): string {
  const variables = Array.from(
    { length: episodeCount },
    (_, index) => `$episode${index}: ID!`,
  ).join(", ");
  const selections = Array.from(
    { length: episodeCount },
    (
      _,
      index,
    ) => `episode${index}: episode(titleId: $titleId, episodeId: $episode${index}) {
      id
      seasonNumber
      episodeNumber
      episodeLabel
      title
    }`,
  ).join("\n");
  return `query HistoryEventEpisodes($titleId: ID!, ${variables}) {${selections}\n}`;
}

/**
 * An expanded event's details, then the episodes it is about. One lookup reads
 * those episodes for both.
 */
function HistoryEventDetails({
  event,
  hasDetail,
}: {
  event: TitleHistoryEvent;
  hasDetail: boolean;
}) {
  const t = useTranslate();
  const listsEpisodes =
    (event.eventType === "imported" || event.eventType === "grabbed") &&
    event.episodeIds.length > 0;
  const episodeIds = React.useMemo(
    () => [...new Set(event.episodeIds)],
    [event.episodeIds],
  );
  // A query must select something, also while it is paused for want of ids.
  const query = React.useMemo(
    () => historyEpisodesQuery(Math.max(1, episodeIds.length)),
    [episodeIds.length],
  );
  const variables = React.useMemo(
    () => ({
      titleId: event.titleId ?? "",
      ...Object.fromEntries(
        episodeIds.map((episodeId, index) => [`episode${index}`, episodeId]),
      ),
    }),
    [event.titleId, episodeIds],
  );
  const [{ data, fetching }] = useQuery<Record<string, HistoryEpisode | null>>({
    query,
    variables,
    pause: !listsEpisodes,
  });
  const episodesById = React.useMemo(
    () =>
      new Map(
        episodeIds.flatMap((episodeId, index) => {
          const episode = data?.[`episode${index}`];
          return episode ? [[episodeId, episode] as const] : [];
        }),
      ),
    [data, episodeIds],
  );

  return (
    <>
      {hasDetail ? (
        <HistoryEventDetailContent event={event} episodesById={episodesById} />
      ) : null}
      {listsEpisodes ? (
        <HistoryEpisodes
          event={event}
          episodeIds={episodeIds}
          episodesById={episodesById}
          fetching={fetching}
          label={
            event.eventType === "grabbed"
              ? t("history.prospectiveEpisodes")
              : t("history.imported")
          }
        />
      ) : null}
    </>
  );
}

function HistoryEpisodes({
  event,
  episodeIds,
  episodesById,
  fetching,
  label,
}: {
  event: TitleHistoryEvent;
  episodeIds: string[];
  episodesById: ReadonlyMap<string, HistoryEpisode>;
  fetching: boolean;
  label: string;
}) {
  const t = useTranslate();
  const orderedEpisodes = episodeIds
    .map((episodeId) => ({
      episodeId,
      episode: episodesById.get(episodeId) ?? null,
    }))
    .sort((left, right) => compareHistoryEpisodes(left.episode, right.episode));

  return (
    <div className="grid min-w-0 grid-cols-1 gap-x-3 gap-y-1 text-xs @min-[32rem]/history:grid-cols-[auto_minmax(0,1fr)]">
      <span className="text-muted-foreground">{label}</span>
      <div className="flex min-w-0 flex-col gap-y-1">
        {orderedEpisodes.map(({ episodeId, episode }) => {
          const href = historyEpisodeHref(event, episodeId);
          const label = fetching
            ? t("label.loading")
            : formatHistoryEpisodeLabel(episode, t);
          return (
            <HistoryTitleHoverLink
              key={episodeId}
              event={event}
              label={label}
              href={href}
              episodeLabel={label}
              className={
                href
                  ? "max-w-full [overflow-wrap:anywhere] text-[var(--scry-accent-text)] transition-colors hover:underline focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
                  : "[overflow-wrap:anywhere] text-foreground"
              }
            />
          );
        })}
      </div>
    </div>
  );
}

function passwordRetryTarget(
  event: TitleHistoryEvent,
): DownloadPasswordRetryTarget | null {
  if (event.eventType !== "download_failed") return null;
  const payload = historyHoverData(event.dataJson);
  const data = historyHoverData(payload?.data) ?? payload;
  const reason = historyHoverString(data, "reason");
  const reasonCode =
    event.failureReasonCode ?? historyHoverString(data, "reason_code");
  const downloadId = historyHoverString(data, "canonical_download_id");
  const clientId = historyHoverString(data, "client_id");
  const clientType = historyHoverString(data, "client_type");
  const downloadClientItemId = historyHoverString(data, "download_id");
  if (
    !downloadId ||
    !clientId ||
    !clientType ||
    !downloadClientItemId ||
    !["sabnzbd", "nzbget", "weaver"].includes(clientType) ||
    !isArchivePasswordFailure(reasonCode, reason)
  )
    return null;
  return {
    downloadId,
    clientId,
    clientType,
    downloadClientItemId,
    titleName: primarySourceLabel(event),
  };
}

function canRetryEvent(
  event: TitleHistoryEvent,
  onRetry?: (importId: string, password?: string) => Promise<void>,
): boolean {
  if (passwordRetryTarget(event)) return true;
  return Boolean(
    onRetry &&
    event.importId &&
    (event.eventType === "import_failed" ||
      event.eventType === "import_skipped" ||
      event.eventType === "import_rejected_by_rule"),
  );
}

const historyEventId = (event: TitleHistoryEvent) => event.id;

export function HistoryEventTable({
  events,
  showTitle = false,
  showActor = false,
  titleNameMap,
  emptyMessage,
  onRetry,
  focusEventId,
  onOpenItemMenu,
}: {
  events: TitleHistoryEvent[];
  showTitle?: boolean;
  showActor?: boolean;
  titleNameMap?: Record<string, string>;
  emptyMessage?: string;
  onRetry?: (importId: string, password?: string) => Promise<void>;
  /** Row a link opened: expanded, marked and scrolled to once it loads. */
  focusEventId?: string | null;
  /** The screen's menu, when it has one; otherwise the table has its own. */
  onOpenItemMenu?: (request: ItemMenuRequest) => void;
}) {
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const itemMenu = useItemMenu();
  const [expandedRows, setExpandedRows] = React.useState<
    Record<string, boolean>
  >({});
  const [passwordRetry, setPasswordRetry] =
    React.useState<TitleHistoryEvent | null>(null);
  const [retryingId, setRetryingId] = React.useState<string | null>(null);
  const { request: requestDownloadPassword, dialog: downloadPasswordDialog } =
    useDownloadPasswordRetry();
  const showActions =
    Boolean(onRetry) ||
    events.some((event) => passwordRetryTarget(event) !== null);
  const columnCount =
    1 + // expander
    1 + // event
    (showTitle ? 1 : 0) +
    1 + // release name
    1 + // source
    1 + // type
    (showActor ? 1 : 0) +
    1 + // date
    (showActions ? 1 : 0);

  // Each linked row is opened once, so a later collapse or refetch keeps the
  // user's choice.
  const focusedEventIdRef = React.useRef<string | null>(null);
  const focusedRowId = React.useMemo(() => {
    const event = focusEventId
      ? events.find((candidate) => candidate.id === focusEventId)
      : undefined;
    return event
      ? selectorId("history-event-row", event.eventType, event.id)
      : null;
  }, [events, focusEventId]);
  React.useEffect(() => {
    if (
      !focusEventId ||
      !focusedRowId ||
      focusedEventIdRef.current === focusEventId
    ) {
      return;
    }
    focusedEventIdRef.current = focusEventId;
    setExpandedRows((current) => ({ ...current, [focusEventId]: true }));
    const frame = requestAnimationFrame(() => {
      document
        .getElementById(focusedRowId)
        ?.scrollIntoView({ behavior: "smooth", block: "center" });
    });
    return () => cancelAnimationFrame(frame);
  }, [focusEventId, focusedRowId]);

  const toggleExpanded = React.useCallback((eventId: string) => {
    setExpandedRows((current) => ({
      ...current,
      [eventId]: !current[eventId],
    }));
  }, []);

  const handleRetry = React.useCallback(
    async (event: TitleHistoryEvent, password?: string) => {
      const target = passwordRetryTarget(event);
      if (target) {
        setRetryingId(event.id);
        try {
          await requestDownloadPassword(target);
        } finally {
          setRetryingId(null);
        }
        return;
      }
      if (!onRetry || !event.importId) {
        return;
      }

      if (event.retryRequiresPassword && !password) {
        setPasswordRetry(event);
        return;
      }

      setRetryingId(event.id);
      try {
        await onRetry(event.importId, password || undefined);
      } finally {
        setRetryingId(null);
      }
    },
    [onRetry, requestDownloadPassword],
  );

  const menuGesture = useRecordMenuGesture({
    menu: { open: onOpenItemMenu ?? itemMenu.open },
    records: events,
    recordId: historyEventId,
    contents: (event) => ({
      name: primarySourceLabel(event),
      entries: canRetryEvent(event, onRetry)
        ? [
            {
              kind: "action",
              id: "retry",
              label: t("importHistory.retry"),
              icon: RotateCcw,
              disabled: retryingId === event.id,
              onSelect: () => void handleRetry(event),
            },
          ]
        : [],
    }),
  });

  if (events.length === 0) {
    return (
      <p className="px-4 py-4 text-sm text-muted-foreground">
        {emptyMessage ?? t("history.empty")}
      </p>
    );
  }

  return (
    <div className="@container/history min-w-0 overflow-hidden">
      <Table
        {...menuGesture}
        overflow="auto"
        layout="fixed"
        density="dense"
        className="@max-[64rem]/history:block"
      >
        <TableHeader className="@max-[64rem]/history:hidden">
          <TableRow>
            <TableHead className="w-10 text-center" />
            <TableHead className="w-36">{t("history.event")}</TableHead>
            {showTitle ? (
              <TableHead className="w-44">{t("history.titleColumn")}</TableHead>
            ) : null}
            <TableHead>
              {t("queue.releaseTitle")} {t("label.name")}
            </TableHead>
            <TableHead className="w-32 text-center">
              {t("queue.source")}
            </TableHead>
            <TableHead className="w-24 text-center">
              {t("label.type")}
            </TableHead>
            {showActor ? (
              <TableHead className="w-28 text-center">
                {t("history.actor")}
              </TableHead>
            ) : null}
            <TableHead className="w-28 text-center">
              {t("history.date")}
            </TableHead>
            {showActions ? (
              <TableActionsHead className="w-28">
                {t("history.actions")}
              </TableActionsHead>
            ) : null}
          </TableRow>
        </TableHeader>
        <TableBody className="@max-[64rem]/history:block">
          {events.map((event) => {
            const meta = getTitleHistoryEventMeta(event.eventType);
            const titleHref = titleHistoryHref(event);
            const releaseName = primarySourceLabel(event);
            const qualityProfileLabel = qualityProfileRowLabel(
              event.qualityProfile,
              t,
            );
            const source = historySource(event);
            const isExpanded = expandedRows[event.id] ?? false;
            const detail = buildHistoryEventDetail(event);
            const retryable = canRetryEvent(event, onRetry);
            const hasExpandableContent =
              detail.hasDetail ||
              retryable ||
              event.episodeIds.length > 0 ||
              Boolean(event.collectionId);

            return (
              <React.Fragment key={event.id}>
                <TableRow
                  id={selectorId(
                    "history-event-row",
                    event.eventType,
                    event.id,
                  )}
                  data-ui="settings-table-row"
                  data-history-event-type={event.eventType}
                  data-history-source-title={event.sourceTitle ?? undefined}
                  data-history-quality-profile-key={
                    event.qualityProfile === undefined
                      ? undefined
                      : (event.qualityProfile?.key ?? "")
                  }
                  data-focused={event.id === focusEventId || undefined}
                  {...recordMenuItem(event.id)}
                  className={cn(
                    RECORD_MENU_CLASS,
                    "data-[focused]:bg-[rgba(var(--scry-accent-rgb),0.12)] @max-[64rem]/history:relative @max-[64rem]/history:grid @max-[64rem]/history:grid-cols-2 @max-[64rem]/history:gap-3 @max-[64rem]/history:p-3 @max-[64rem]/history:[&>td]:min-w-0 @max-[64rem]/history:[&>td]:p-0 @max-[64rem]/history:[&>td]:text-left @max-[64rem]/history:[&>td]:[overflow-wrap:anywhere]",
                  )}
                >
                  <TableCell className="align-middle text-center @max-[64rem]/history:absolute @max-[64rem]/history:right-3 @max-[64rem]/history:top-3">
                    {hasExpandableContent ? (
                      <TableDisclosureButton
                        id={selectorId("history-event-expand", event.id)}
                        onClick={() => toggleExpanded(event.id)}
                        expanded={isExpanded}
                        aria-controls={
                          isExpanded
                            ? `history-event-details-${event.id}`
                            : undefined
                        }
                        aria-label={
                          isExpanded
                            ? t("history.collapseDetails")
                            : t("history.expandDetails")
                        }
                      />
                    ) : null}
                  </TableCell>
                  <TableCell className="align-middle @max-[64rem]/history:col-span-2 @max-[64rem]/history:pr-10!">
                    <span
                      className={`inline-flex items-center gap-2 rounded-full border px-2.5 py-1 text-xs font-medium ${meta.badgeClassName}`}
                    >
                      <HistoryEventIcon eventType={event.eventType} size={14} />
                      <span>
                        {getTitleHistoryEventLabel(event.eventType, t)}
                      </span>
                    </span>
                    {failedLinkPlacements(event.filePlacements).length > 0 ? (
                      <ActionTooltip
                        content={t("history.linkFallbackFailed")}
                        wrapperClassName="ml-1.5 inline-flex align-middle"
                        wrapperTabIndex={0}
                      >
                        <Link2Off
                          id={selectorId("history-event-link-failed", event.id)}
                          aria-label={t("history.linkFallbackFailed")}
                          className="h-3.5 w-3.5 text-[var(--scry-warning-text)]"
                        />
                      </ActionTooltip>
                    ) : null}
                  </TableCell>
                  {showTitle ? (
                    <TableCell className="align-middle @max-[64rem]/history:col-span-2 @max-[64rem]/history:[&_a]:whitespace-normal @max-[64rem]/history:[&_span]:whitespace-normal">
                      <HistoryTitleHoverLink
                        event={event}
                        label={
                          (event.titleId
                            ? titleNameMap?.[event.titleId]
                            : undefined) ?? historyEventTitleLabel(event)
                        }
                        href={titleHref}
                        className={
                          titleHref
                            ? "block truncate text-sm font-medium text-foreground transition-colors hover:text-primary hover:underline focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
                            : "block truncate text-sm font-medium text-foreground"
                        }
                      />
                      {event.episodeIds.length > 0 ? (
                        <div className="mt-1 text-xs text-muted-foreground">
                          {event.episodeIds.length === 1
                            ? t("history.episodeCountSingle")
                            : t("history.episodeCountMultiple", {
                                count: event.episodeIds.length,
                              })}
                        </div>
                      ) : null}
                    </TableCell>
                  ) : null}
                  <TableCell className="align-middle @max-[64rem]/history:col-span-2">
                    {/* Release names are long paths that the fixed column
                     * ellipses, so the full value lives in a hover tooltip. */}
                    <ActionTooltip
                      content={
                        releaseName === HISTORY_EMPTY_VALUE ? null : releaseName
                      }
                      className="max-w-[32rem] break-all"
                      wrapperClassName="block w-full min-w-0"
                      wrapperTabIndex={0}
                    >
                      <div className="truncate text-sm text-foreground @max-[64rem]/history:whitespace-normal @max-[64rem]/history:[overflow-wrap:anywhere]">
                        {releaseName}
                      </div>
                    </ActionTooltip>
                    {qualityProfileLabel ? (
                      <div className="mt-1 truncate text-xs text-muted-foreground">
                        {qualityProfileLabel}
                      </div>
                    ) : null}
                  </TableCell>
                  <TableCell className="align-middle text-center text-sm">
                    <span className="mb-1 hidden text-xs text-muted-foreground @max-[64rem]/history:block">
                      {t("queue.source")}
                    </span>
                    {source ? (
                      <Link
                        to={source.to}
                        className="inline-block max-w-full truncate text-[var(--scry-accent-text)] transition-colors hover:underline focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
                        title={source.label}
                      >
                        {source.label}
                      </Link>
                    ) : (
                      <span className="text-muted-foreground">-</span>
                    )}
                  </TableCell>
                  <TableCell className="align-middle text-center text-sm text-muted-foreground">
                    <span className="mb-1 hidden text-xs @max-[64rem]/history:block">
                      {t("label.type")}
                    </span>
                    {historyTypeLabel(event, t)}
                  </TableCell>
                  {showActor ? (
                    <TableCell
                      id={selectorId(
                        "history-event-actor",
                        event.eventType,
                        event.id,
                      )}
                      className="align-middle text-center text-sm text-muted-foreground"
                    >
                      <span className="mb-1 hidden text-xs @max-[64rem]/history:block">
                        {t("history.actor")}
                      </span>
                      <span
                        className="block truncate @max-[64rem]/history:whitespace-normal"
                        title={actorLabel(event)}
                      >
                        {actorLabel(event)}
                      </span>
                    </TableCell>
                  ) : null}
                  <TableCell className="align-middle text-center text-sm text-muted-foreground">
                    <span className="mb-1 hidden text-xs @max-[64rem]/history:block">
                      {t("history.date")}
                    </span>
                    <div className="font-medium text-foreground">
                      {formatUiDate(
                        event.occurredAt ?? event.createdAt,
                        dateTimeFormat,
                      )}
                    </div>
                    <div className="mt-1 text-xs text-muted-foreground">
                      {formatUiTime(
                        event.occurredAt ?? event.createdAt,
                        dateTimeFormat,
                      )}
                    </div>
                  </TableCell>
                  {showActions ? (
                    <TableCell className="align-middle text-center @max-[64rem]/history:col-span-2">
                      {retryable && !isExpanded ? (
                        <div className="flex justify-center">
                          <Button
                            type="button"
                            variant="outline"
                            size="sm"
                            disabled={retryingId === event.id}
                            title={t("importHistory.retryHelp")}
                            className="h-auto min-h-8 max-w-full whitespace-normal py-1.5"
                            onClick={() => void handleRetry(event)}
                          >
                            {retryingId === event.id ? (
                              <LoadingMark className="mr-2 h-4 w-4" />
                            ) : (
                              <RotateCcw className="mr-2 h-4 w-4" />
                            )}
                            {t("importHistory.retry")}
                          </Button>
                        </div>
                      ) : null}
                    </TableCell>
                  ) : null}
                </TableRow>
                {isExpanded ? (
                  <TableRow
                    id={`history-event-details-${event.id}`}
                    className="@max-[64rem]/history:block"
                  >
                    <TableCell
                      colSpan={columnCount}
                      className="bg-card/30 @max-[64rem]/history:block @max-[64rem]/history:p-3"
                    >
                      <div className="min-w-0 space-y-4 rounded-lg border border-border/60 bg-background/40 p-3 sm:p-4">
                        <HistoryEventDetails
                          event={event}
                          hasDetail={detail.hasDetail}
                        />
                        {event.collectionId ? (
                          <div className="grid min-w-0 grid-cols-[auto_minmax(0,1fr)] gap-x-3 text-xs">
                            <span className="whitespace-nowrap text-muted-foreground">
                              {t("history.collectionId")}
                            </span>
                            <span className="break-all text-foreground">
                              {event.collectionId}
                            </span>
                          </div>
                        ) : null}
                        {retryable ? (
                          <div className="space-y-2 border-t border-border/60 pt-4">
                            <p className="text-xs text-muted-foreground">
                              {t("importHistory.retryHelp")}
                            </p>
                            {event.retryRequiresPassword ? (
                              <div className="space-y-2">
                                <p className="text-xs text-muted-foreground">
                                  {t("importHistory.passwordRequired")}
                                </p>
                                <div className="flex flex-col gap-2 sm:flex-row">
                                  <Button
                                    type="button"
                                    variant="outline"
                                    size="sm"
                                    disabled={retryingId === event.id}
                                    onClick={() => void handleRetry(event)}
                                  >
                                    {retryingId === event.id ? (
                                      <LoadingMark className="mr-2 h-4 w-4" />
                                    ) : (
                                      <RotateCcw className="mr-2 h-4 w-4" />
                                    )}
                                    {t("importHistory.retryWithPassword")}
                                  </Button>
                                </div>
                              </div>
                            ) : (
                              <Button
                                type="button"
                                variant="outline"
                                size="sm"
                                disabled={retryingId === event.id}
                                onClick={() => void handleRetry(event)}
                              >
                                {retryingId === event.id ? (
                                  <LoadingMark className="mr-2 h-4 w-4" />
                                ) : (
                                  <RotateCcw className="mr-2 h-4 w-4" />
                                )}
                                {t("importHistory.retry")}
                              </Button>
                            )}
                          </div>
                        ) : null}
                      </div>
                    </TableCell>
                  </TableRow>
                ) : null}
              </React.Fragment>
            );
          })}
        </TableBody>
      </Table>
      <PasswordRetryDialog
        key={passwordRetry?.id ?? "closed"}
        open={passwordRetry !== null}
        jobLabel={passwordRetry ? primarySourceLabel(passwordRetry) : ""}
        onCancel={() => setPasswordRetry(null)}
        onConfirm={async (password) => {
          const event = passwordRetry;
          setPasswordRetry(null);
          if (event) await handleRetry(event, password);
        }}
      />
      {downloadPasswordDialog}
      {itemMenu.element}
    </div>
  );
}
