import { Hint } from "@/components/common/hint";
import * as React from "react";
import {
  ArrowUp,
  FileVideo,
  Hourglass,
  ListX,
  Puzzle,
  Replace,
  RotateCcw,
  TriangleAlert,
  Check,
  ArrowUpCircle,
  Edit,
  FileInput,
  ThumbsDown,
} from "lucide-react";
import { Link } from "react-router";

import { AuthenticatedAvatar } from "@/components/common/authenticated-avatar";
import { DownloadClientTypeLogo } from "@/components/common/download-client-type-logo";
import {
  IndexerErrorHistoryModal,
  type IndexerErrorHistoryScope,
} from "@/components/common/indexer-error-history-modal";
import { ActivityProgressBar } from "@/components/views/activity-progress-bar";
import {
  DashboardPanel,
  DashboardPanelEmpty,
} from "@/components/views/dashboard/dashboard-panel";
import { DASHBOARD_PANEL_ICONS } from "@/components/views/dashboard/dashboard-panel-icons";
import {
  CalendarEventHoverCard,
  type CalendarEpisodeItem,
} from "@/components/views/calendar-view";
import { StorageUsageRing } from "@/components/views/dashboard/storage-usage-ring";
import {
  usageTagBadgeTone,
  usageTagLabelKey,
  usageToneStyle,
} from "@/components/views/dashboard/usage-tone-style";
import { joinMenuGroups } from "@/components/views/series-overview/series-item-menu";
import { facetPillStyle } from "@/components/setup/import/facet-style";
import { TitlePoster } from "@/components/title-poster";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { IconButton } from "@/components/ui/icon-button";
import {
  ITEM_MENU_HOLD_CLASS,
  useItemMenu,
  useItemMenuGesture,
  type ItemMenuEntry,
  type ItemMenuRequest,
} from "@/components/ui/item-menu";
import { Skeleton } from "@/components/ui/skeleton";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { useTranslate } from "@/lib/context/translate-context";
import { useAuth } from "@/lib/hooks/use-auth";
import { useIsMobile } from "@/lib/hooks/use-mobile";
import { viewFromFacet } from "@/lib/facets/helpers";
import { facetById } from "@/lib/facets/registry";
import { resolveFacetId } from "@/lib/facets/visibility";
import type {
  DashboardImportedItem,
  DashboardIndexerStat,
  DashboardOverview,
  DashboardPluginUpdate,
  DashboardRequest,
  DashboardStorageRoot,
  StorageCapacityCaveat,
  DownloadQueueItem,
  Facet,
} from "@/lib/types";
import { cn } from "@/lib/utils";
import { APP_PERMISSIONS, hasAnyAppPermission } from "@/lib/utils/permissions";
import {
  deriveQueueRowPresentation,
  formatBytes,
  getProgressBarColor,
} from "@/lib/utils/activity-utils";
import {
  aggregateClientActivity,
  attentionTotal,
  compareProviderRows,
  formatCompactAge,
  formatCompactCountdown,
  formatStorageSize,
  formatTebibytes,
  groupStorageRootsByLibrary,
  storageRingPercents,
  isProviderCoolingDown,
  isProviderErroring,
  summarizeIndexerHealth,
  usagePercent,
  usageTone,
} from "@/lib/utils/dashboard";
import { selectPosterVariantUrl } from "@/lib/utils/poster-images";
import type {
  DashboardPanelState,
  DashboardPanelStates,
} from "@/lib/utils/dashboard-refresh";
import type {
  DashboardBreakpoint,
  DashboardTier,
} from "@/lib/utils/dashboard-layout";
import { downloadClientTypeLabel } from "@/lib/utils/download-clients";
import { buildOverviewDetailPath, buildViewPath } from "@/lib/utils/routing";
import { episodeTitleOrTba } from "@/lib/utils/episode-title";
import { useFacets } from "@/lib/facets/use-facets";

/** Opens the dashboard's one item menu; omitted = rows have no menu. */
type OpenItemMenu = (request: ItemMenuRequest) => void;

/** A menu is a row's; everything around the rows keeps the browser's. */
const PLUGIN_MENU_ITEMS = { items: "[data-dashboard-plugin-id]" };
const REQUEST_MENU_ITEMS = { items: "[data-dashboard-request-id]" };
const IMPORT_MENU_ITEMS = { items: "[data-dashboard-import-id]" };
const INDEXER_MENU_ITEMS = { items: "[data-dashboard-indexer-id]" };

/** List panels scroll inside whatever height their grid cell gives them. */
const PREVIEW_PANE_CLASS = "overflow-y-auto";
/** Queue rows shown per tier; the expanded panel has room for a longer list. */
const QUEUE_PREVIEW_LIMIT: Record<DashboardTier, number> = {
  compact: 5,
  regular: 5,
  expanded: 25,
};
/**
 * Provider tables scroll inside their grid cell. This goes on the table's own
 * wrapper (`wrapperClassName`), not the panel body: `Table` already makes that
 * wrapper a scroll container, and a sticky header only sticks to the scroller
 * it lives inside.
 */
const TABLE_PANE_CLASS = "h-full overflow-y-auto";
/**
 * Provider tables pick their columns from their own width, not the panel's
 * grid size: a few grid columns on a wide screen have room for every column,
 * and the same span on a narrow one does not. Each optional column shows from
 * the width its content needs, so narrowing the panel drops the type first,
 * then the counts, down to name and status.
 */
const PROVIDER_TABLE_PANE_CLASS = `${TABLE_PANE_CLASS} @container`;
const INDEXER_STATS_COLUMN = "hidden @min-[440px]:table-cell";
const INDEXER_TYPE_COLUMN = "hidden @min-[580px]:table-cell";
const CLIENT_STATS_COLUMN = "hidden @min-[340px]:table-cell";
const CLIENT_TYPE_COLUMN = "hidden @min-[480px]:table-cell";
/**
 * Header stays put while rows scroll. `sticky` goes on the header *cells*, not
 * the header row: a sticky `<tr>` is constrained to its `<thead>`, which is one
 * row tall, so it has no travel and scrolls away with the body. A `<th>` is
 * contained by the table itself and pins for the table's full height. The
 * opaque background is what the rows scroll under.
 */
const TABLE_HEAD_CLASS =
  "sticky top-0 z-10 h-8 bg-card px-3 text-[10px] max-sm:text-xs uppercase";
const TABLE_HEAD_RIGHT_CLASS =
  "sticky top-0 z-10 h-8 bg-card px-3 text-right text-[10px] max-sm:text-xs uppercase";

/**
 * Everything the grid's panels read and act on. The container owns the data;
 * the lazily loaded grid hands it to whichever panels are placed.
 */
export type DashboardPanelData = {
  panels: DashboardPanelStates;
  storageRoots: DashboardStorageRoot[];
  overview: DashboardOverview | null;
  requests: DashboardRequest[];
  importActivity: DownloadQueueItem[];
  importActivityTotal: number;
  recentImports: DashboardImportedItem[];
  queueItems: DownloadQueueItem[];
  queueTotal: number;
  actionRequestId: string | null;
  /** Import-activity row currently running an action, disabling its buttons. */
  importActionItemId: string | null;
  onApproveRequest: (request: DashboardRequest) => void;
  onDismissRequest: (request: DashboardRequest) => void;
  onImportItem: (item: DownloadQueueItem) => void;
  onMarkImportFailed: (item: DownloadQueueItem) => void;
  onRetryImportNow: (item: DownloadQueueItem) => void;
  onRemoveImportItem: (item: DownloadQueueItem) => void;
};

export type DashboardViewProps = {
  overview: DashboardOverview | null;
  pluginUpdates: DashboardPluginUpdate[];
  updatingPluginIds: string[];
  onUpdatePlugin: (pluginId: string) => void;
  onUpdateAllPlugins: () => void;
  /** Whether the grid is being arranged; the header's Edit control hides. */
  editing: boolean;
  onEdit: () => void;
  /** The panel grid, given the way to open the dashboard's item menu. */
  children: (onOpenItemMenu: OpenItemMenu) => React.ReactNode;
};

/** A panel's own loading and error state around its content, filling its cell. */
export function DashboardPanelLoad({
  state,
  children,
}: {
  state: DashboardPanelState;
  children: React.ReactNode;
}) {
  return (
    <div
      className="flex h-full min-h-0 min-w-0 flex-col"
      aria-busy={state.loading}
    >
      {state.error ? (
        <p role="alert" className="shrink-0 p-3 text-sm text-destructive">
          {state.error}
        </p>
      ) : null}
      {state.ready ? (
        <div className="min-h-0 min-w-0 flex-1">{children}</div>
      ) : state.loading ? (
        <Skeleton className="h-full w-full rounded-xl" />
      ) : null}
    </div>
  );
}

/** Stand-in while the grid's code loads: the default LG rhythm in outline. */
export function DashboardGridFallback() {
  return (
    <div className="flex flex-col gap-3" aria-busy="true">
      <Skeleton className="h-[52px] w-full rounded-xl" />
      <Skeleton className="h-[212px] w-full rounded-xl" />
      <Skeleton className="h-[276px] w-full rounded-xl" />
    </div>
  );
}

/**
 * The fixed part of the dashboard: the greeting and the plugin-update strip
 * are alert surfaces and always sit above the grid, which a user can arrange
 * but never use to hide them.
 */
export function DashboardView({
  overview,
  pluginUpdates,
  updatingPluginIds,
  onUpdatePlugin,
  onUpdateAllPlugins,
  editing,
  onEdit,
  children,
}: DashboardViewProps) {
  const itemMenu = useItemMenu();
  const indexerHealth = React.useMemo(
    () => summarizeIndexerHealth(overview?.indexers ?? []),
    [overview?.indexers],
  );

  return (
    <div className="flex w-full flex-col gap-3 px-5 pb-10 pt-4 max-sm:px-2 max-sm:pt-3">
      <DashboardHeader
        username={overview?.username ?? null}
        requestCount={overview?.pendingRequestCount ?? 0}
        importCount={overview?.activityImportCount ?? 0}
        pluginCount={pluginUpdates.length}
        indexerErrorCount={indexerHealth.erroring}
        editing={editing}
        onEdit={onEdit}
      />

      <PluginUpdateStrip
        updates={pluginUpdates}
        updatingPluginIds={updatingPluginIds}
        onUpdatePlugin={onUpdatePlugin}
        onUpdateAllPlugins={onUpdateAllPlugins}
        onOpenItemMenu={itemMenu.open}
      />

      {children(itemMenu.open)}
      {itemMenu.element}
    </div>
  );
}

// ── Header ──────────────────────────────────────────────────────────────────

function DashboardHeader({
  username,
  requestCount,
  importCount,
  pluginCount,
  indexerErrorCount,
  editing,
  onEdit,
}: {
  username: string | null;
  requestCount: number;
  importCount: number;
  pluginCount: number;
  indexerErrorCount: number;
  editing: boolean;
  onEdit: () => void;
}) {
  const t = useTranslate();
  const total = attentionTotal({
    requests: requestCount,
    imports: importCount,
    pluginUpdates: pluginCount,
    indexerErrors: indexerErrorCount,
  });

  const sources = [
    requestCount > 0 ? t("dashboard.sourceRequests") : null,
    importCount > 0 ? t("dashboard.sourceImports") : null,
    pluginCount > 0 ? t("dashboard.sourcePlugins") : null,
    indexerErrorCount > 0 ? t("dashboard.sourceIndexers") : null,
  ].filter((value): value is string => value !== null);

  return (
    <header className="flex min-w-0 items-start gap-3">
      <div className="flex min-w-0 flex-1 flex-col gap-1">
        <h1 className="font-[family-name:var(--font-space-grotesk)] text-[19px] font-bold text-[var(--scry-ink2)]">
          {t(greetingKey(), { name: username ?? "" })}
        </h1>
        <p className="text-[12px] text-[var(--scry-muted)]">
          {total === 0
            ? t("dashboard.allClear")
            : `${
                total === 1
                  ? t("dashboard.attentionCountOne")
                  : t("dashboard.attentionCount", { count: total })
              } · ${sources.join(", ")}`}
        </p>
      </div>
      {editing ? null : (
        <Button
          type="button"
          size="sm"
          variant="secondary"
          className="shrink-0"
          aria-label={t("dashboard.layout.edit")}
          onClick={onEdit}
        >
          <Edit className="h-3.5 w-3.5" aria-hidden="true" />
          {t("label.edit")}
        </Button>
      )}
    </header>
  );
}

/** Greeting keyed off the viewer's own clock. */
function greetingKey(): string {
  const hour = new Date().getHours();
  if (hour < 12) {
    return "dashboard.greetingMorning";
  }
  if (hour < 18) {
    return "dashboard.greetingAfternoon";
  }
  return "dashboard.greetingEvening";
}

// ── Plugin updates ──────────────────────────────────────────────────────────

function PluginUpdateStrip({
  updates,
  updatingPluginIds,
  onUpdatePlugin,
  onUpdateAllPlugins,
  onOpenItemMenu,
}: {
  updates: DashboardPluginUpdate[];
  updatingPluginIds: string[];
  onUpdatePlugin: (pluginId: string) => void;
  onUpdateAllPlugins: () => void;
  onOpenItemMenu: OpenItemMenu;
}) {
  const t = useTranslate();
  const updatesById = React.useMemo(
    () => new Map(updates.map((update) => [update.id, update])),
    [updates],
  );
  const menuGesture = useItemMenuGesture((ask) => {
    const row = ask.target.closest("[data-dashboard-plugin-id]");
    const id = row?.getAttribute("data-dashboard-plugin-id");
    const update = id ? updatesById.get(id) : undefined;
    if (!row || !update) return;
    onOpenItemMenu({
      heading: update.name,
      entries: [
        {
          kind: "action",
          id: "update",
          label: t("label.update"),
          icon: ArrowUpCircle,
          disabled: updatingPluginIds.includes(update.id),
          onSelect: () => onUpdatePlugin(update.id),
        },
      ],
      label: t("title.menuActionsFor", { name: update.name }),
      anchor: ask.anchor,
      byKeyboard: ask.byKeyboard,
      opener: row.querySelector("button"),
    });
  }, PLUGIN_MENU_ITEMS);
  // The strip must occupy no space at all when nothing needs updating.
  if (updates.length === 0) {
    return null;
  }

  const busy = updatingPluginIds.length > 0;

  return (
    <section
      data-slot="dashboard-plugin-strip"
      className="flex min-w-0 flex-wrap items-center gap-x-3 gap-y-2 rounded-xl border border-[var(--scry-warning-border)] bg-[var(--scry-warning-bg)] px-3 py-2"
    >
      <Puzzle
        className="h-4 w-4 shrink-0 text-[var(--scry-warning-text)]"
        aria-hidden="true"
      />
      <span className="shrink-0 whitespace-nowrap text-[12px] font-semibold text-[var(--scry-warning-text)]">
        {updates.length === 1
          ? t("dashboard.pluginUpdateCountOne")
          : t("dashboard.pluginUpdateCount", { count: updates.length })}
      </span>

      <ul
        {...menuGesture}
        className="hidden min-w-0 flex-wrap items-center gap-2 min-[761px]:flex"
      >
        {updates.map((update) => (
          <li
            key={update.id}
            data-dashboard-plugin-id={update.id}
            className={cn(
              "flex min-w-0 items-center gap-1.5 rounded-md border border-[var(--scry-warning-border)] px-2 py-0.5 text-[11px] max-sm:text-xs",
              ITEM_MENU_HOLD_CLASS,
            )}
          >
            <span className="truncate text-[var(--scry-ink2)]">
              {update.name}
            </span>
            <span className="whitespace-nowrap font-[family-name:var(--font-code)] text-[var(--scry-muted2)]">
              {update.fromVersion ?? "—"}
            </span>
            <ArrowUp
              className="h-3 w-3 shrink-0 text-[var(--scry-muted2)]"
              aria-hidden="true"
            />
            <span className="whitespace-nowrap font-[family-name:var(--font-code)] text-[var(--scry-success-text)]">
              {update.toVersion ?? "—"}
            </span>
            {update.breaking ? (
              <Badge
                tone="negative"
                className="px-1 py-0 text-[10px] max-sm:text-xs uppercase"
              >
                {t("dashboard.pluginBreaking")}
              </Badge>
            ) : null}
            <IconButton
              appearance="ghost"
              tone="upgrade"
              label={`${t("label.update")} ${update.name}`}
              disabled={updatingPluginIds.includes(update.id)}
              onClick={() => onUpdatePlugin(update.id)}
            >
              <ArrowUpCircle className="h-3 w-3" aria-hidden="true" />
            </IconButton>
          </li>
        ))}
      </ul>

      <div className="ml-auto flex shrink-0 items-center gap-2">
        <Button
          type="button"
          size="sm"
          variant="secondary"
          disabled={busy}
          onClick={onUpdateAllPlugins}
        >
          {t("dashboard.pluginUpdateAll")}
        </Button>
        <Link
          to={buildViewPath("settings", "plugins")}
          className="whitespace-nowrap text-[11px] max-sm:text-xs font-medium text-[var(--scry-warning-text)] hover:underline focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--scry-accent-ring)] focus-visible:ring-offset-0"
        >
          {t("dashboard.pluginManage")}
        </Link>
      </div>
    </section>
  );
}

// ── Stats ───────────────────────────────────────────────────────────────────

// Two across puts the library tile on a row of its own, so the other two
// share the next row instead of one sitting alone.
const TWO_STATS_COLUMNS = "grid-cols-2 [&>:first-child]:col-span-2";

const STATS_COLUMNS: Record<DashboardTier, string> = {
  compact: "grid-cols-1",
  regular: TWO_STATS_COLUMNS,
  expanded: "grid-cols-[1.25fr_1fr_1fr]",
};

/**
 * The full-width panel at SM (701 to 1240px) keeps the old dashboard's extra
 * step: two tiles across, then all three from a 1081px viewport.
 */
const SM_FULL_WIDTH_STATS_COLUMNS = `${TWO_STATS_COLUMNS} min-[1081px]:grid-cols-[1.25fr_1fr_1fr] min-[1081px]:[&>:first-child]:col-span-1`;

/**
 * The three stat tiles as one panel. How many sit side by side follows the
 * panel's size tier rather than the viewport, so a narrowed panel stacks them.
 */
export function StatsPanel({
  overview,
  tier,
  breakpoint,
}: {
  overview: DashboardOverview | null;
  tier: DashboardTier;
  breakpoint: DashboardBreakpoint;
}) {
  const t = useTranslate();
  const { filter: visibleFacetItems } = useFacets();
  const activity = overview?.activity;
  const grabbedDelta = activity
    ? activity.current.grabbed - activity.previous.grabbed
    : 0;
  const importedDelta = activity
    ? activity.current.imported - activity.previous.imported
    : 0;

  return (
    <div
      className={cn(
        "grid h-full auto-rows-fr gap-3",
        breakpoint === "SM" && tier === "regular"
          ? SM_FULL_WIDTH_STATS_COLUMNS
          : STATS_COLUMNS[tier],
      )}
    >
      <StatTile
        label={t("dashboard.statLibrary")}
        metrics={visibleFacetItems(
          [
            {
              key: "movies",
              value: overview?.library.movies ?? 0,
              label: t("dashboard.metricMovies", {
                count: overview?.library.movies ?? 0,
              }),
              facet: "MOVIE",
            },
            {
              key: "series",
              value: overview?.library.series ?? 0,
              label: t("dashboard.metricSeries", {
                count: overview?.library.series ?? 0,
              }),
              facet: "SERIES",
            },
            {
              key: "anime",
              value: overview?.library.anime ?? 0,
              label: t("dashboard.metricAnime"),
              facet: "ANIME",
            },
          ],
          (metric) => metric.facet,
        )}
      />
      <StatTile
        label={t("dashboard.statWindow")}
        delta={grabbedDelta}
        metrics={[
          {
            key: "queued",
            value: activity?.current.grabbed ?? 0,
            label: t("dashboard.metricQueued"),
          },
          {
            key: "upgrades",
            value: activity?.current.upgraded ?? 0,
            label: t("dashboard.metricUpgrades"),
          },
        ]}
      />
      <StatTile
        label={t("dashboard.statWindow")}
        delta={importedDelta}
        metrics={[
          {
            key: "imported",
            value: activity?.current.imported ?? 0,
            label: t("dashboard.metricImported"),
          },
          {
            key: "failed",
            value: activity?.current.importFailed ?? 0,
            label: t("dashboard.metricFailed"),
            tone: "danger",
          },
        ]}
      />
    </div>
  );
}

type StatMetric = {
  key: string;
  value: number;
  label: string;
  facet?: Facet;
  tone?: "danger";
};

function StatTile({
  label,
  metrics,
  delta,
}: {
  label: string;
  metrics: StatMetric[];
  delta?: number;
}) {
  const t = useTranslate();

  return (
    <Card className="flex min-w-0 flex-wrap items-center gap-x-4 gap-y-2 px-3 py-2 max-sm:gap-x-3">
      <span className="shrink-0 text-[10px] max-sm:text-xs font-semibold uppercase tracking-wide text-[var(--scry-muted2)]">
        {label}
      </span>
      {metrics.map((metric) => {
        const facet = metric.facet;
        const Icon = facet ? facetById(facet)?.icon : null;
        return (
          <span key={metric.key} className="flex shrink-0 items-center gap-1.5">
            {Icon && facet ? (
              <Icon
                className="h-3.5 w-3.5"
                style={{ color: facetPillStyle(facet).color }}
                aria-hidden="true"
              />
            ) : null}
            <span
              className={cn(
                "font-[family-name:var(--font-space-grotesk)] text-[18px] font-bold tabular-nums",
                metric.tone === "danger" && metric.value > 0
                  ? "text-[var(--scry-danger-text)]"
                  : "text-[var(--scry-ink2)]",
              )}
            >
              {metric.value.toLocaleString()}
            </span>
            {/* `shrink-0` is load-bearing: without it these labels collapse to
                zero width and the tile reads as bare numbers. */}
            {/* A phone has room for three facets by icon only; words would push
                the last one out of the tile. */}
            <span
              className={cn(
                "shrink-0 text-[11px] max-sm:text-xs text-[var(--scry-muted)]",
                facet && "max-sm:sr-only",
              )}
            >
              {metric.label}
            </span>
          </span>
        );
      })}
      {typeof delta === "number" && delta !== 0 ? (
        <Hint
          hint={t("dashboard.deltaHint")}
          className={cn(
            "ml-auto shrink-0 whitespace-nowrap text-[11px] max-sm:text-xs font-semibold tabular-nums",
            delta > 0
              ? "text-[var(--scry-success-text)]"
              : "text-[var(--scry-danger-text)]",
          )}
        >
          {delta > 0 ? `+${delta}` : delta}
        </Hint>
      ) : null}
    </Card>
  );
}

// ── Requests ────────────────────────────────────────────────────────────────

export function RequestsPanel({
  requests,
  totalCount,
  actionRequestId,
  onApprove,
  onDismiss,
  onOpenItemMenu,
  tier,
}: {
  tier: DashboardTier;
  requests: DashboardRequest[];
  totalCount: number;
  actionRequestId: string | null;
  onApprove: (request: DashboardRequest) => void;
  onDismiss: (request: DashboardRequest) => void;
  onOpenItemMenu?: OpenItemMenu;
}) {
  const t = useTranslate();
  const requestsById = React.useMemo(
    () => new Map(requests.map((request) => [request.id, request])),
    [requests],
  );
  const menuGesture = useItemMenuGesture((ask) => {
    const row = ask.target.closest("[data-dashboard-request-id]");
    const id = row?.getAttribute("data-dashboard-request-id");
    const request = id ? requestsById.get(id) : undefined;
    if (!onOpenItemMenu || !row || !request) return;
    const name = request.title;
    const disabled = actionRequestId === request.id;
    onOpenItemMenu({
      heading: name,
      entries: [
        {
          kind: "action",
          id: "approve",
          label: t("dashboard.approveRequest", { name }),
          icon: Check,
          disabled,
          onSelect: () => onApprove(request),
        },
        {
          kind: "action",
          id: "dismiss",
          label: t("dashboard.dismissRequest", { name }),
          icon: ThumbsDown,
          disabled,
          onSelect: () => onDismiss(request),
        },
      ],
      label: t("title.menuActionsFor", { name }),
      anchor: ask.anchor,
      byKeyboard: ask.byKeyboard,
      opener: row.querySelector("button"),
    });
  }, REQUEST_MENU_ITEMS);

  return (
    <DashboardPanel
      icon={DASHBOARD_PANEL_ICONS.requests}
      title={t("nav.requests")}
      count={totalCount}
      linkTo="/requests"
      linkLabel={t("dashboard.viewAll")}
      bodyClassName={PREVIEW_PANE_CLASS}
    >
      {requests.length === 0 ? (
        <DashboardPanelEmpty message={t("dashboard.emptyRequests")} />
      ) : (
        <ul {...(onOpenItemMenu ? menuGesture : undefined)}>
          {requests.map((request) => {
            const requester = request.requesters[0];
            const busy = actionRequestId === request.id;
            return (
              <li
                key={request.id}
                data-dashboard-request-id={request.id}
                className={cn(
                  "flex min-w-0 items-center gap-2 border-b border-border px-3 py-[7px] last:border-b-0",
                  onOpenItemMenu && ITEM_MENU_HOLD_CLASS,
                )}
              >
                <RowPoster
                  posterUrl={request.posterUrl}
                  facet={request.facet}
                />
                <span className="flex min-w-0 flex-1 flex-col">
                  <span className="truncate text-[12px] font-medium max-sm:text-[13px] text-[var(--scry-ink2)]">
                    {request.title}
                    {request.year ? (
                      <span className="ml-1 text-[var(--scry-muted2)]">
                        {request.year}
                      </span>
                    ) : null}
                  </span>
                  {tier === "compact" ? null : (
                    <span className="flex min-w-0 items-center gap-1.5">
                      {tier === "expanded" && request.requesters.length > 1 ? (
                        <span className="truncate text-[11px] max-sm:text-xs text-[var(--scry-muted2)]">
                          {t("dashboard.requestedBy", {
                            names: request.requesters
                              .map((entry) => entry.username)
                              .join(", "),
                          })}
                        </span>
                      ) : requester ? (
                        <span className="flex min-w-0 items-center gap-1">
                          <AuthenticatedAvatar
                            avatarUrl={requester.avatarUrl}
                            label={requester.username}
                            imageClassName="h-3.5 w-3.5 rounded-full object-cover"
                            fallbackClassName="flex h-3.5 w-3.5 items-center justify-center rounded-full bg-muted text-[8px] text-muted-foreground"
                          />
                          <span className="truncate text-[11px] max-sm:text-xs text-[var(--scry-muted2)]">
                            {requester.username}
                          </span>
                        </span>
                      ) : null}
                      <FacetChip facet={request.facet} />
                    </span>
                  )}
                </span>
                {tier === "compact" ? null : (
                  <AgeLabel isoDate={request.createdAt} />
                )}
                <IconButton
                  appearance="boxed"
                  tone="enabled"
                  disabled={busy}
                  label={t("dashboard.approveRequest", { name: request.title })}
                  onClick={() => onApprove(request)}
                >
                  <Check className="h-3.5 w-3.5" aria-hidden="true" />
                </IconButton>
                <IconButton
                  appearance="boxed"
                  tone="neutral"
                  disabled={busy}
                  label={t("dashboard.dismissRequest", { name: request.title })}
                  onClick={() => onDismiss(request)}
                >
                  <ThumbsDown className="h-3.5 w-3.5" aria-hidden="true" />
                </IconButton>
              </li>
            );
          })}
        </ul>
      )}
    </DashboardPanel>
  );
}

function RowPoster({
  posterUrl,
  facet,
}: {
  posterUrl: string | null;
  facet: Facet | null;
}) {
  const [failed, setFailed] = React.useState(false);
  const variantUrl = selectPosterVariantUrl(posterUrl, "w70");
  const Icon = facet ? facetById(facet)?.icon : null;

  if (!variantUrl || failed) {
    return (
      <span className="flex h-[35px] w-6 shrink-0 items-center justify-center rounded-[3px] bg-[var(--scry-chip)]">
        {Icon ? (
          <Icon
            className="h-3 w-3 text-[var(--scry-muted2)]"
            aria-hidden="true"
          />
        ) : null}
      </span>
    );
  }

  return (
    <TitlePoster
      src={variantUrl}
      alt=""
      className="h-[35px] w-6 shrink-0 rounded-[3px] object-cover"
      onError={() => setFailed(true)}
    />
  );
}

// ── Manual imports ──────────────────────────────────────────────────────────

export function ManualImportsPanel({
  items,
  totalCount,
  busyItemId,
  onImport,
  onMarkFailed,
  onRetryImportNow,
  onRemove,
  onOpenItemMenu,
  tier,
}: {
  tier: DashboardTier;
  items: DownloadQueueItem[];
  totalCount: number;
  busyItemId: string | null;
  onImport: (item: DownloadQueueItem) => void;
  onMarkFailed: (item: DownloadQueueItem) => void;
  onRetryImportNow: (item: DownloadQueueItem) => void;
  onRemove: (item: DownloadQueueItem) => void;
  onOpenItemMenu?: OpenItemMenu;
}) {
  const t = useTranslate();
  const itemsById = React.useMemo(
    () => new Map(items.map((item) => [item.id, item])),
    [items],
  );
  const menuGesture = useItemMenuGesture((ask) => {
    const row = ask.target.closest("[data-dashboard-import-id]");
    const id = row?.getAttribute("data-dashboard-import-id");
    const item = id ? itemsById.get(id) : undefined;
    if (!onOpenItemMenu || !row || !item) return;
    const presentation = deriveQueueRowPresentation(item, t);
    const disabled = busyItemId === item.id;
    const actions: ItemMenuEntry[] = [];
    if (
      presentation.canInteractiveManualImport ||
      presentation.canDirectManualImport
    ) {
      actions.push({
        kind: "action",
        id: "manual-import",
        label: t("queue.manualImportTooltip"),
        icon: FileInput,
        disabled,
        onSelect: () => onImport(item),
      });
    }
    if (presentation.canRetryImportNow) {
      actions.push({
        kind: "action",
        id: "retry-import-now",
        label: t("queue.retryImportNow"),
        icon: RotateCcw,
        disabled,
        onSelect: () => onRetryImportNow(item),
      });
    }
    const destructive: ItemMenuEntry[] = [
      {
        kind: "action",
        id: "delete",
        label: t("queue.removeFromDownloader"),
        icon: ListX,
        tone: "danger",
        disabled,
        onSelect: () => onRemove(item),
      },
    ];
    if (presentation.canMarkFailed) {
      destructive.push({
        kind: "action",
        id: "mark-failed-search-again",
        label: t("queue.markFailedSearchAgain"),
        icon: Replace,
        tone: "danger",
        disabled,
        onSelect: () => onMarkFailed(item),
      });
    }
    onOpenItemMenu({
      heading: presentation.displayTitle,
      entries: joinMenuGroups([actions, destructive]),
      label: t("title.menuActionsFor", { name: presentation.displayTitle }),
      anchor: ask.anchor,
      byKeyboard: ask.byKeyboard,
      opener: row.querySelector("button"),
    });
  }, IMPORT_MENU_ITEMS);

  return (
    <DashboardPanel
      icon={DASHBOARD_PANEL_ICONS["manual-imports"]}
      title={t("dashboard.manualImports")}
      count={totalCount}
      linkTo="/activity/import"
      linkLabel={t("dashboard.viewAll")}
      bodyClassName={PREVIEW_PANE_CLASS}
    >
      {items.length === 0 ? (
        <DashboardPanelEmpty message={t("dashboard.emptyImports")} />
      ) : (
        <ul {...(onOpenItemMenu ? menuGesture : undefined)}>
          {items.map((item) => (
            <ImportActivityRow
              key={item.id}
              hasMenu={onOpenItemMenu !== undefined}
              item={item}
              tier={tier}
              busy={busyItemId === item.id}
              onImport={onImport}
              onMarkFailed={onMarkFailed}
              onRetryImportNow={onRetryImportNow}
              onRemove={onRemove}
            />
          ))}
        </ul>
      )}
    </DashboardPanel>
  );
}

function ImportActivityRow({
  hasMenu,
  item,
  tier,
  busy,
  onImport,
  onMarkFailed,
  onRetryImportNow,
  onRemove,
}: {
  hasMenu: boolean;
  item: DownloadQueueItem;
  tier: DashboardTier;
  busy: boolean;
  onImport: (item: DownloadQueueItem) => void;
  onMarkFailed: (item: DownloadQueueItem) => void;
  onRetryImportNow: (item: DownloadQueueItem) => void;
  onRemove: (item: DownloadQueueItem) => void;
}) {
  const t = useTranslate();
  // The same derivation Activity → Imports uses, so the dashboard can never
  // disagree with that page about what an import is doing or why it stopped.
  // Every button below is gated on the server's own action set, so a row here
  // and the same row on Activity are never offered different things; the
  // dashboard is a compact strip and renders a subset of them (assigning a
  // title and ignoring need the Activity page's dialogs).
  const presentation = deriveQueueRowPresentation(item, t);
  const failed =
    item.attentionRequired ||
    presentation.displayStateKey === "IMPORT_FAILED" ||
    presentation.displayStateKey === "FAILED";
  const blocked = presentation.displayStateKey === "IMPORT_BLOCKED";
  const StateIcon = failed ? TriangleAlert : FileVideo;
  const stateClass = failed
    ? "text-[var(--scry-danger-text)]"
    : blocked
      ? "text-[var(--scry-warning-text)]"
      : "text-[var(--scry-muted)]";

  return (
    <li
      data-dashboard-import-id={item.id}
      className={cn(
        "flex min-w-0 items-center gap-2 border-b border-border px-3 py-[7px] last:border-b-0",
        hasMenu && ITEM_MENU_HOLD_CLASS,
      )}
    >
      <StateIcon
        className={cn("h-4 w-4 shrink-0", stateClass)}
        aria-hidden="true"
      />
      <span className="flex min-w-0 flex-1 flex-col">
        <span
          className="truncate text-[12px] font-medium max-sm:text-[13px] text-[var(--scry-ink2)]"
          title={presentation.releaseTitle || presentation.displayTitle}
        >
          {presentation.displayTitle}
        </span>
        <span className="flex items-center gap-1.5 text-[11px] max-sm:text-xs">
          <Hint
            className={stateClass}
            hint={presentation.failureReason || undefined}
          >
            {presentation.statusLabel}
          </Hint>
          {tier === "compact" ? null : (
            <span className="text-[var(--scry-muted2)] tabular-nums">
              {formatBytes(item.sizeBytes)}
            </span>
          )}
          {tier === "expanded" && presentation.failureReason ? (
            <span className="min-w-0 truncate text-[var(--scry-muted2)]">
              {presentation.failureReason}
            </span>
          ) : null}
        </span>
      </span>
      {tier === "compact" ? null : (
        <AgeLabel isoDate={item.queuedAt ?? item.lastUpdatedAt} />
      )}
      <span className="flex shrink-0 items-center gap-1">
        {presentation.canInteractiveManualImport ||
        presentation.canDirectManualImport ? (
          <IconButton
            tone="accent"
            label={t("queue.manualImportTooltip")}
            disabled={busy}
            onClick={() => onImport(item)}
          >
            <FileInput className="h-3.5 w-3.5" aria-hidden="true" />
          </IconButton>
        ) : null}
        {presentation.canRetryImportNow ? (
          <IconButton
            tone="neutral"
            label={t("queue.retryImportNow")}
            disabled={busy}
            onClick={() => onRetryImportNow(item)}
          >
            <RotateCcw className="h-3.5 w-3.5" aria-hidden="true" />
          </IconButton>
        ) : null}
        <IconButton
          tone="neutral"
          label={t("queue.removeFromDownloader")}
          disabled={busy}
          onClick={() => onRemove(item)}
        >
          <ListX className="h-3.5 w-3.5" aria-hidden="true" />
        </IconButton>
        {presentation.canMarkFailed ? (
          <IconButton
            tone="delete"
            label={t("queue.markFailedSearchAgain")}
            disabled={busy}
            onClick={() => onMarkFailed(item)}
          >
            <Replace className="h-3.5 w-3.5" aria-hidden="true" />
          </IconButton>
        ) : null}
      </span>
    </li>
  );
}

// ── Recently imported ───────────────────────────────────────────────────────

type RecentlyImportedHoverPreview = {
  item: DashboardImportedItem;
  anchor: {
    top: number;
    right: number;
    bottom: number;
    left: number;
  };
};

function calendarEpisodeForImportedItem(
  item: DashboardImportedItem,
): CalendarEpisodeItem {
  const facet = resolveFacetId(item.facet)?.toLowerCase() ?? "";
  return {
    id: item.episode?.id ?? item.id,
    titleId: item.titleId,
    libraryId: item.libraryId ?? "Unknown library",
    libraryName: item.libraryId,
    titleName: item.titleName ?? item.titleId,
    titleFacet: facet,
    seasonNumber: item.episode?.seasonNumber ?? null,
    episodeNumber: item.episode?.episodeNumber ?? null,
    episodeTitle: item.episode?.title ?? null,
    overview: item.episode?.overview ?? null,
    imageUrl: item.episode?.imageUrl ?? null,
    airDate: item.episode?.airDate ?? null,
    monitored: true,
    playbackLinks: [],
    mediaAvailability: {
      state: "AVAILABLE",
      primaryQualityLabel: item.quality,
    },
  };
}

export function RecentlyImportedPanel({
  items,
  tier,
}: {
  items: DashboardImportedItem[];
  tier: DashboardTier;
}) {
  const t = useTranslate();
  const isMobile = useIsMobile();
  const [hoverPreview, setHoverPreview] =
    React.useState<RecentlyImportedHoverPreview | null>(null);
  const hoverTimerRef = React.useRef<number | null>(null);

  const clearHoverTimer = React.useCallback(() => {
    if (hoverTimerRef.current !== null) {
      window.clearTimeout(hoverTimerRef.current);
      hoverTimerRef.current = null;
    }
  }, []);

  const scheduleHoverPreviewClose = React.useCallback(() => {
    clearHoverTimer();
    hoverTimerRef.current = window.setTimeout(() => {
      setHoverPreview(null);
      hoverTimerRef.current = null;
    }, 180);
  }, [clearHoverTimer]);

  const handleRowMouseEnter = React.useCallback(
    (item: DashboardImportedItem, target: HTMLElement) => {
      if (isMobile) return;
      clearHoverTimer();
      const rect = target.getBoundingClientRect();
      setHoverPreview({
        item,
        anchor: {
          top: rect.top,
          right: rect.right,
          bottom: rect.bottom,
          left: rect.left,
        },
      });
    },
    [clearHoverTimer, isMobile],
  );

  React.useEffect(() => () => clearHoverTimer(), [clearHoverTimer]);

  React.useEffect(() => {
    if (!hoverPreview) return;
    const closePreview = () => setHoverPreview(null);
    window.addEventListener("resize", closePreview);
    window.addEventListener("scroll", closePreview, true);
    return () => {
      window.removeEventListener("resize", closePreview);
      window.removeEventListener("scroll", closePreview, true);
    };
  }, [hoverPreview]);

  return (
    <>
      <DashboardPanel
        icon={DASHBOARD_PANEL_ICONS["recently-imported"]}
        title={t("dashboard.recentlyImported")}
        linkTo={buildViewPath(
          "activity",
          undefined,
          undefined,
          undefined,
          undefined,
          "history",
        )}
        linkLabel={t("dashboard.viewAll")}
        bodyClassName={PREVIEW_PANE_CLASS}
      >
        {items.length === 0 ? (
          <DashboardPanelEmpty message={t("dashboard.emptyImported")} />
        ) : (
          <ul>
            {items.map((item) => {
              const facet = resolveFacetId(item.facet);
              const titleView = viewFromFacet(facet);
              return (
                <li
                  key={item.id}
                  className="flex min-w-0 items-center gap-2 border-b border-border px-3 py-[7px] last:border-b-0"
                  onMouseEnter={(event) =>
                    handleRowMouseEnter(item, event.currentTarget)
                  }
                  onMouseLeave={scheduleHoverPreviewClose}
                  onFocus={(event) =>
                    handleRowMouseEnter(item, event.currentTarget)
                  }
                  onBlur={scheduleHoverPreviewClose}
                  onKeyDown={(event) => {
                    if (event.key === "Escape") setHoverPreview(null);
                  }}
                >
                  {tier === "compact" ? null : (
                    <RowPoster posterUrl={item.posterUrl} facet={facet} />
                  )}
                  <span className="flex min-w-0 flex-1 flex-col">
                    {titleView ? (
                      <Link
                        className="truncate text-[12px] font-medium max-sm:text-[13px] text-[var(--scry-ink2)] hover:underline"
                        to={`${buildOverviewDetailPath(titleView, null, null)}?id=${encodeURIComponent(item.titleId)}${item.episode ? `&episodeId=${encodeURIComponent(item.episode.id)}` : ""}`}
                      >
                        {item.titleName ?? item.titleId}
                      </Link>
                    ) : (
                      <span className="truncate text-[12px] font-medium max-sm:text-[13px] text-[var(--scry-ink2)]">
                        {item.titleName ?? item.titleId}
                      </span>
                    )}
                    {item.episode ? (
                      <span className="truncate text-[11px] max-sm:text-xs">
                        {`S${item.episode.seasonNumber ?? "?"}E${item.episode.episodeNumber ?? "?"}`}{" "}
                        {episodeTitleOrTba(item.episode.title, t)}
                      </span>
                    ) : null}
                    {tier === "compact" ? null : (
                      <span className="flex min-w-0 items-center gap-1.5 text-[11px] max-sm:text-xs text-[var(--scry-muted2)]">
                        {facet ? <FacetChip facet={facet} /> : null}
                        {item.quality ? (
                          <span className="truncate">{item.quality}</span>
                        ) : null}
                        <span className="tabular-nums">
                          {formatBytes(item.sizeBytes)}
                        </span>
                      </span>
                    )}
                    {tier === "expanded" && item.episode?.overview ? (
                      <span className="line-clamp-2 text-[11px] max-sm:text-xs text-[var(--scry-muted)]">
                        {item.episode.overview}
                      </span>
                    ) : null}
                  </span>
                  {item.kind === "UPGRADE" ? (
                    <Badge
                      tone="info"
                      className="shrink-0 px-1 py-0 text-[10px] max-sm:text-xs"
                    >
                      <ArrowUp className="h-2.5 w-2.5" aria-hidden="true" />
                      {t("dashboard.upgradeBadge")}
                    </Badge>
                  ) : (
                    <Badge className="shrink-0 px-1 py-0 text-[10px] max-sm:text-xs">
                      {t(
                        item.kind === "NEW_IMPORT"
                          ? "dashboard.newImportBadge"
                          : "history.imported",
                      )}
                    </Badge>
                  )}
                  <AgeLabel isoDate={item.occurredAt} />
                </li>
              );
            })}
          </ul>
        )}
      </DashboardPanel>
      {!isMobile && hoverPreview ? (
        <CalendarEventHoverCard
          key={hoverPreview.item.id}
          posterFallbackUrl={hoverPreview.item.posterUrl}
          preview={{
            episode: calendarEpisodeForImportedItem(hoverPreview.item),
            anchor: hoverPreview.anchor,
          }}
          onMouseEnter={clearHoverTimer}
          onMouseLeave={scheduleHoverPreviewClose}
        />
      ) : null}
    </>
  );
}

// ── Indexers ────────────────────────────────────────────────────────────────

/** With nothing set up there is nothing to be healthy, so the tone is neutral. */
function healthTone(enabled: number, erroring: number) {
  if (erroring > 0) return "warning";
  return enabled > 0 ? "positive" : "neutral";
}

export function IndexersPanel({
  overview,
  onOpenItemMenu,
}: {
  overview: DashboardOverview | null;
  onOpenItemMenu?: OpenItemMenu;
}) {
  const t = useTranslate();
  const { user } = useAuth();
  const canViewErrorHistory = hasAnyAppPermission(user, [
    APP_PERMISSIONS.manageSystemSettings,
  ]);
  const [errorHistoryIndexer, setErrorHistoryIndexer] =
    React.useState<IndexerErrorHistoryScope | null>(null);
  const indexers = React.useMemo(
    () => overview?.indexers ?? [],
    [overview?.indexers],
  );
  const statsById = React.useMemo(() => {
    const map = new Map<string, DashboardIndexerStat>();
    for (const stat of overview?.indexerStats ?? []) {
      map.set(stat.indexerId, stat);
    }
    return map;
  }, [overview?.indexerStats]);
  const health = React.useMemo(
    () => summarizeIndexerHealth(indexers),
    [indexers],
  );
  // Attention first, then busiest: an erroring indexer outranks a heavily used
  // healthy one, and unused healthy ones settle to the bottom.
  const sortedIndexers = React.useMemo(() => {
    const entry = (indexer: (typeof indexers)[number]) => ({
      needsAttention:
        !isProviderCoolingDown(indexer.rateLimitedUntil) &&
        isProviderErroring(
          indexer.isEnabled,
          indexer.lastHealthStatus,
          indexer.lastErrorMessage,
        ),
      usage:
        (statsById.get(indexer.id)?.queriesLast24H ?? 0) +
        (statsById.get(indexer.id)?.grabsLast24H ?? 0),
      name: indexer.name,
    });
    return [...indexers].sort((left, right) =>
      compareProviderRows(entry(left), entry(right)),
    );
  }, [indexers, statsById]);
  const indexersById = React.useMemo(
    () => new Map(indexers.map((indexer) => [indexer.id, indexer])),
    [indexers],
  );
  const menuGesture = useItemMenuGesture((ask) => {
    const row = ask.target.closest("[data-dashboard-indexer-id]");
    const id = row?.getAttribute("data-dashboard-indexer-id");
    const indexer = id ? indexersById.get(id) : undefined;
    if (!onOpenItemMenu || !row || !indexer) return;
    onOpenItemMenu({
      heading: indexer.name,
      entries: [
        {
          kind: "action",
          id: "error-history",
          label: t("indexerErrors.history"),
          icon: TriangleAlert,
          onSelect: () =>
            setErrorHistoryIndexer({ id: indexer.id, name: indexer.name }),
        },
      ],
      label: t("title.menuActionsFor", { name: indexer.name }),
      anchor: ask.anchor,
      byKeyboard: ask.byKeyboard,
      opener: row.querySelector("button"),
    });
  }, INDEXER_MENU_ITEMS);

  return (
    <DashboardPanel
      icon={DASHBOARD_PANEL_ICONS.indexers}
      title={t("settings.indexers")}
      pills={
        <>
          <Badge tone={healthTone(health.enabled, health.erroring)}>
            {t("dashboard.healthCount", {
              healthy: health.healthy,
              total: health.enabled,
            })}
          </Badge>
          {health.erroring > 0 ? (
            <Badge tone="negative">
              {health.erroring === 1
                ? t("dashboard.erroringCountOne")
                : t("dashboard.erroringCount", { count: health.erroring })}
            </Badge>
          ) : null}
          <Badge>{t("dashboard.statWindow")}</Badge>
        </>
      }
      linkTo="/integrations/indexers"
      linkLabel={t("dashboard.pluginManage")}
    >
      {indexers.length === 0 ? (
        <DashboardPanelEmpty message={t("dashboard.emptyIndexers")} />
      ) : (
        <Table
          density="dense"
          wrapperClassName={PROVIDER_TABLE_PANE_CLASS}
          {...(onOpenItemMenu ? menuGesture : undefined)}
        >
          <TableHeader>
            <TableRow>
              <TableHead className={TABLE_HEAD_CLASS}>
                {t("dashboard.columnIndexer")}
              </TableHead>
              <TableHead className={cn(TABLE_HEAD_CLASS, INDEXER_TYPE_COLUMN)}>
                {t("dashboard.columnType")}
              </TableHead>
              <TableHead
                className={cn(TABLE_HEAD_RIGHT_CLASS, INDEXER_STATS_COLUMN)}
              >
                {t("dashboard.columnSearch")}
              </TableHead>
              <TableHead
                className={cn(TABLE_HEAD_RIGHT_CLASS, INDEXER_STATS_COLUMN)}
              >
                {t("dashboard.columnGrab")}
              </TableHead>
              <TableHead
                className={cn(TABLE_HEAD_RIGHT_CLASS, INDEXER_STATS_COLUMN)}
              >
                {t("dashboard.columnFail")}
              </TableHead>
              <TableHead className={cn(TABLE_HEAD_CLASS, INDEXER_STATS_COLUMN)}>
                {t("dashboard.columnQuota")}
              </TableHead>
              <TableHead className={TABLE_HEAD_CLASS}>
                {t("dashboard.columnStatus")}
              </TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {sortedIndexers.map((indexer) => {
              const stat = statsById.get(indexer.id);
              const failed = stat?.failedLast24H ?? 0;
              // Only a row whose status opens the error history has an action.
              const hasMenu =
                onOpenItemMenu !== undefined &&
                canViewErrorHistory &&
                indexer.isEnabled &&
                !isProviderCoolingDown(indexer.rateLimitedUntil) &&
                isProviderErroring(
                  indexer.isEnabled,
                  indexer.lastHealthStatus,
                  indexer.lastErrorMessage,
                );
              return (
                <TableRow
                  key={indexer.id}
                  data-dashboard-indexer-id={hasMenu ? indexer.id : undefined}
                  className={hasMenu ? ITEM_MENU_HOLD_CLASS : undefined}
                >
                  <TableCell className="px-3 py-[7px]">
                    <span
                      className="block max-w-[160px] truncate text-[12px] text-[var(--scry-ink2)]"
                      title={`${indexer.name} · ${indexer.providerType}`}
                    >
                      {indexer.name}
                    </span>
                  </TableCell>
                  <TableCell
                    className={cn(
                      "px-3 py-[7px] text-[11px] max-sm:text-xs text-[var(--scry-muted)]",
                      INDEXER_TYPE_COLUMN,
                    )}
                  >
                    {indexer.providerType}
                  </TableCell>
                  <TableCell
                    className={cn(
                      "px-3 py-[7px] text-right tabular-nums text-[var(--scry-muted)]",
                      INDEXER_STATS_COLUMN,
                    )}
                  >
                    {stat?.queriesLast24H ?? 0}
                  </TableCell>
                  <TableCell
                    className={cn(
                      "px-3 py-[7px] text-right tabular-nums text-[var(--scry-success-text)]",
                      INDEXER_STATS_COLUMN,
                    )}
                  >
                    {stat?.grabsLast24H ?? 0}
                  </TableCell>
                  <TableCell
                    className={cn(
                      INDEXER_STATS_COLUMN,
                      "px-3 py-[7px] text-right tabular-nums",
                      failed > 0
                        ? "text-[var(--scry-danger-text)]"
                        : "text-[var(--scry-muted2)]",
                    )}
                  >
                    {failed}
                  </TableCell>
                  <TableCell
                    className={cn("px-3 py-[7px]", INDEXER_STATS_COLUMN)}
                  >
                    <QuotaBar
                      current={stat?.apiCurrent ?? null}
                      max={stat?.apiMax ?? null}
                    />
                  </TableCell>
                  <TableCell className="px-3 py-[7px]">
                    <ProviderStatus
                      isEnabled={indexer.isEnabled}
                      lastHealthStatus={indexer.lastHealthStatus}
                      lastError={indexer.lastErrorMessage}
                      lastErrorAt={indexer.lastErrorAt}
                      rateLimitedUntil={indexer.rateLimitedUntil}
                      onOpenErrorHistory={
                        canViewErrorHistory
                          ? () =>
                              setErrorHistoryIndexer({
                                id: indexer.id,
                                name: indexer.name,
                              })
                          : undefined
                      }
                    />
                  </TableCell>
                </TableRow>
              );
            })}
          </TableBody>
        </Table>
      )}
      <IndexerErrorHistoryModal
        open={errorHistoryIndexer != null}
        onOpenChange={(open) => {
          if (!open) setErrorHistoryIndexer(null);
        }}
        indexer={errorHistoryIndexer}
      />
    </DashboardPanel>
  );
}

/** API quota as a thin bar on the shared usage ramp; unmetered shows ∞. */
function QuotaBar({
  current,
  max,
}: {
  current: number | null;
  max: number | null;
}) {
  const t = useTranslate();
  const percent = usagePercent(current, max);

  if (percent === null) {
    return (
      <Hint
        className="text-[12px] text-[var(--scry-muted2)]"
        hint={t("dashboard.unmetered")}
      >
        ∞
      </Hint>
    );
  }

  const tone = usageToneStyle(usageTone(percent).tone);
  return (
    <span className="flex items-center gap-1.5">
      <span
        className="h-1 w-14 shrink-0 overflow-hidden rounded-full"
        style={{ background: `rgba(${tone.rgb}, 0.16)` }}
      >
        <span
          className="block h-full rounded-full"
          style={{ width: `${percent}%`, background: tone.solid }}
        />
      </span>
      <Hint
        className="text-[11px] max-sm:text-xs tabular-nums"
        style={{ color: tone.text }}
        hint={`${current}/${max}`}
      >
        {Math.round(percent)}%
      </Hint>
    </span>
  );
}

function ProviderStatus({
  isEnabled,
  lastHealthStatus,
  lastError,
  lastErrorAt,
  rateLimitedUntil,
  onOpenErrorHistory,
}: {
  isEnabled: boolean;
  lastHealthStatus: string | null;
  lastError: string | null;
  lastErrorAt?: string | null;
  rateLimitedUntil?: string | null;
  onOpenErrorHistory?: () => void;
}) {
  const t = useTranslate();

  if (!isEnabled) {
    return (
      <span className="text-[11px] max-sm:text-xs text-[var(--scry-muted2)]">
        {t("label.disabled")}
      </span>
    );
  }

  // A cooldown outranks whatever error text is still on file: the indexer
  // asked for the pause and it lifts without anyone doing anything.
  if (isProviderCoolingDown(rateLimitedUntil)) {
    return (
      <Hint
        className="flex items-center gap-1 text-[11px] max-sm:text-xs text-[var(--scry-muted)]"
        hint={t("settings.indexerCoolingDownHelp")}
      >
        <Hourglass className="h-3 w-3 shrink-0" aria-hidden="true" />
        <span className="truncate">
          {t("settings.indexerCoolingDownUntil", {
            time: formatCompactCountdown(rateLimitedUntil) ?? "",
          })}
        </span>
      </Hint>
    );
  }

  if (isProviderErroring(isEnabled, lastHealthStatus, lastError)) {
    const age = formatCompactAge(lastErrorAt);
    const contents = (
      <>
        <TriangleAlert className="h-3 w-3 shrink-0" aria-hidden="true" />
        <span className="truncate">{t("dashboard.statusError")}</span>
        {age ? <span className="text-[var(--scry-muted2)]">{age}</span> : null}
      </>
    );
    if (onOpenErrorHistory) {
      return (
        <button
          type="button"
          className="touch-target flex items-center gap-1 text-left text-[11px] max-sm:text-xs text-[var(--scry-danger-text)] underline-offset-2 hover:underline focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
          title={lastError ?? t("indexerErrors.history")}
          onClick={onOpenErrorHistory}
        >
          {contents}
        </button>
      );
    }
    return (
      <Hint
        className="flex items-center gap-1 text-[11px] max-sm:text-xs text-[var(--scry-danger-text)]"
        hint={lastError ?? t("dashboard.statusError")}
      >
        {contents}
      </Hint>
    );
  }

  return (
    <span className="text-[11px] max-sm:text-xs text-[var(--scry-success-text)]">
      {t("dashboard.statusOk")}
    </span>
  );
}

// ── Download clients ────────────────────────────────────────────────────────

export function DownloadClientsPanel({
  overview,
  queueItems,
}: {
  overview: DashboardOverview | null;
  queueItems: DownloadQueueItem[];
}) {
  const t = useTranslate();
  const clients = React.useMemo(
    () => overview?.downloadClients ?? [],
    [overview?.downloadClients],
  );
  const activity = React.useMemo(
    () => aggregateClientActivity(queueItems),
    [queueItems],
  );
  const enabled = clients.filter((client) => client.isEnabled);
  const down = enabled.filter((client) =>
    isProviderErroring(client.isEnabled, client.status, client.lastError),
  ).length;
  // Attention first, then busiest by live activity; disabled clients carry no
  // activity and no attention, so they settle to the bottom naturally.
  const sortedClients = React.useMemo(() => {
    const entry = (client: (typeof clients)[number]) => {
      const counts = activity.get(client.id);
      return {
        needsAttention: isProviderErroring(
          client.isEnabled,
          client.status,
          client.lastError,
        ),
        usage: (counts?.active ?? 0) + (counts?.queued ?? 0),
        name: client.name,
      };
    };
    return [...clients].sort((left, right) =>
      compareProviderRows(entry(left), entry(right)),
    );
  }, [activity, clients]);

  return (
    <DashboardPanel
      icon={DASHBOARD_PANEL_ICONS["download-clients"]}
      title={t("settings.downloadClients")}
      pills={
        <>
          <Badge tone={healthTone(enabled.length, down)}>
            {t("dashboard.healthCount", {
              healthy: enabled.length - down,
              total: enabled.length,
            })}
          </Badge>
          {down > 0 ? (
            <Badge tone="negative">
              {down === 1
                ? t("dashboard.downCountOne")
                : t("dashboard.downCount", { count: down })}
            </Badge>
          ) : null}
        </>
      }
      linkTo="/integrations/download-clients"
      linkLabel={t("dashboard.pluginManage")}
    >
      {clients.length === 0 ? (
        <DashboardPanelEmpty message={t("dashboard.emptyClients")} />
      ) : (
        <Table density="dense" wrapperClassName={PROVIDER_TABLE_PANE_CLASS}>
          <TableHeader>
            <TableRow>
              <TableHead className={TABLE_HEAD_CLASS}>
                {t("dashboard.columnClient")}
              </TableHead>
              <TableHead className={cn(TABLE_HEAD_CLASS, CLIENT_TYPE_COLUMN)}>
                {t("dashboard.columnType")}
              </TableHead>
              <TableHead
                className={cn(TABLE_HEAD_RIGHT_CLASS, CLIENT_STATS_COLUMN)}
              >
                {t("dashboard.columnActive")}
              </TableHead>
              <TableHead
                className={cn(TABLE_HEAD_RIGHT_CLASS, CLIENT_STATS_COLUMN)}
              >
                {t("dashboard.columnQueue")}
              </TableHead>
              <TableHead className={TABLE_HEAD_CLASS}>
                {t("dashboard.columnStatus")}
              </TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {sortedClients.map((client) => {
              const counts = activity.get(client.id) ?? {
                active: 0,
                queued: 0,
              };
              return (
                <TableRow key={client.id}>
                  <TableCell className="px-3 py-[7px]">
                    <span className="flex min-w-0 items-center gap-1.5">
                      <DownloadClientTypeLogo
                        typeValue={client.clientType}
                        className="h-3.5 w-3.5 shrink-0"
                      />
                      <span
                        className="max-w-[150px] truncate text-[12px] text-[var(--scry-ink2)]"
                        title={`${client.name} · ${downloadClientTypeLabel(client.clientType)}`}
                      >
                        {client.name}
                      </span>
                    </span>
                  </TableCell>
                  <TableCell
                    className={cn(
                      "px-3 py-[7px] text-[11px] max-sm:text-xs text-[var(--scry-muted)]",
                      CLIENT_TYPE_COLUMN,
                    )}
                  >
                    {downloadClientTypeLabel(client.clientType)}
                  </TableCell>
                  <TableCell
                    className={cn(
                      CLIENT_STATS_COLUMN,
                      "px-3 py-[7px] text-right tabular-nums",
                      counts.active > 0
                        ? "text-[var(--scry-ink2)]"
                        : "text-[var(--scry-muted2)]",
                    )}
                  >
                    {counts.active}
                  </TableCell>
                  <TableCell
                    className={cn(
                      "px-3 py-[7px] text-right tabular-nums text-[var(--scry-muted)]",
                      CLIENT_STATS_COLUMN,
                    )}
                  >
                    {counts.queued}
                  </TableCell>
                  <TableCell className="px-3 py-[7px]">
                    {/* `lastSeenAt` is the last successful contact, not the
                        time of the error, so it is not passed as an error age. */}
                    <ProviderStatus
                      isEnabled={client.isEnabled}
                      lastHealthStatus={client.status}
                      lastError={client.lastError}
                    />
                  </TableCell>
                </TableRow>
              );
            })}
          </TableBody>
        </Table>
      )}
    </DashboardPanel>
  );
}

// ── Storage ─────────────────────────────────────────────────────────────────

export function StoragePanel({
  roots: allRoots,
  tier,
}: {
  roots: DashboardStorageRoot[];
  tier: DashboardTier;
}) {
  const t = useTranslate();
  const { filter: visibleFacetItems } = useFacets();
  const roots = React.useMemo(
    () => visibleFacetItems(allRoots, (root) => root.facet),
    [allRoots, visibleFacetItems],
  );
  const groups = React.useMemo(
    () => groupStorageRootsByLibrary(roots),
    [roots],
  );

  return (
    <DashboardPanel
      icon={DASHBOARD_PANEL_ICONS.storage}
      title={t("dashboard.storage")}
      bodyClassName="overflow-y-auto"
      pills={
        <>
          <Badge className="whitespace-nowrap">
            {roots.length === 1
              ? t("dashboard.rootCountOne")
              : t("dashboard.rootCount", { count: roots.length })}
          </Badge>
        </>
      }
    >
      {roots.length === 0 ? (
        <DashboardPanelEmpty message={t("dashboard.emptyStorage")} />
      ) : // Flex-wrap rather than an auto-fill grid: a grid materialises a track
      // per tile width regardless of item count, so a single-root library
      // leaves most of its row blank. Flex growth fills the last row exactly.
      tier === "expanded" ? (
        // With room to spare, roots sit under their library's heading.
        <div className="flex flex-col gap-3 p-3">
          {groups.map((group) => (
            <section
              key={group.libraryId}
              className="flex min-w-0 flex-col gap-1.5"
            >
              <h3 className="flex min-w-0 items-baseline gap-1.5 text-[10px] max-sm:text-xs font-semibold uppercase tracking-wide text-[var(--scry-muted2)]">
                <span className="min-w-0 truncate">{group.libraryName}</span>
                <StorageLibrarySize root={group.roots[0]} />
              </h3>
              <div className="flex flex-wrap gap-2">
                {group.roots.map((root) => (
                  <StorageRootTile
                    key={`${group.libraryId}:${root.path}`}
                    libraryName={group.libraryName}
                    root={root}
                    compact={false}
                  />
                ))}
              </div>
            </section>
          ))}
        </div>
      ) : (
        <div className="flex flex-wrap gap-2 p-3">
          {groups.flatMap((group) =>
            group.roots.map((root) => (
              <StorageRootTile
                key={`${group.libraryId}:${root.path}`}
                libraryName={group.libraryName}
                root={root}
                compact={tier === "compact"}
              />
            )),
          )}
        </div>
      )}
    </DashboardPanel>
  );
}

/** A library's own size beside its heading, when the server reported it. */
function StorageLibrarySize({
  root,
}: {
  root: DashboardStorageRoot | undefined;
}) {
  const t = useTranslate();
  const size = formatStorageSize(root?.libraryBytes);
  if (!size) {
    return null;
  }
  return (
    <span className="shrink-0 font-normal normal-case tabular-nums">
      {t("dashboard.storageLibrarySize", {
        size: `${size.value} ${size.unit}`,
      })}
    </span>
  );
}

/** The sentence shown for each reason a root's figures may be another disk's. */
const STORAGE_CAVEAT_KEYS: Record<StorageCapacityCaveat, string> = {
  DOCKER_DESKTOP_FILE_SHARE: "dashboard.storageCaveatDockerDesktop",
};

function StorageRootTile({
  libraryName,
  root,
  compact,
}: {
  libraryName: string;
  root: DashboardStorageRoot;
  /** Path and percentage only, for a panel squeezed to its minimum. */
  compact: boolean;
}) {
  const t = useTranslate();
  // The disk's fullness is the tile's reading: the percentage, the tone and
  // the filled arc. The folder's own files are shown as their part of it.
  const { diskPercent: percent, folderPercent } = storageRingPercents(root);
  const { tone, tag } = usageTone(percent ?? 0);
  const toneStyle = usageToneStyle(tone);
  const tagTone = percent === null ? null : usageTagBadgeTone(tag);
  const tagKey = percent === null ? null : usageTagLabelKey(tag);
  const usedTib = formatTebibytes(root.usedBytes);
  const totalTib = formatTebibytes(root.totalBytes);
  const folderColor = facetPillStyle(root.facet).color;
  const folderSize =
    folderPercent === null ? null : formatStorageSize(root.rootBytes);
  const ringHint =
    percent === null || folderPercent === null
      ? undefined
      : t("dashboard.storageRingHint", {
          disk: Math.round(percent),
          folder: Math.round(folderPercent),
        });
  const freeStorage =
    root.usedBytes !== null && root.totalBytes !== null
      ? formatStorageSize(Math.max(0, root.totalBytes - root.usedBytes))
      : null;
  const Icon = facetById(root.facet)?.icon;
  const caveatKey = root.capacityCaveat
    ? STORAGE_CAVEAT_KEYS[root.capacityCaveat]
    : undefined;
  const caveat = caveatKey ? t(caveatKey) : null;

  return (
    <div className="flex min-w-0 flex-[1_1_196px] items-center gap-2 rounded-lg border border-border px-2 py-1.5">
      <Hint className="flex shrink-0" hint={ringHint}>
        <StorageUsageRing
          percent={percent}
          folderPercent={folderPercent}
          folderColor={folderColor}
        />
      </Hint>
      <div className="flex min-w-0 flex-1 flex-col gap-0.5">
        <div className="flex min-w-0 items-center gap-1.5">
          <Hint
            className="min-w-0 flex-1 truncate font-[family-name:var(--font-code)] text-[11px] max-sm:text-xs text-[var(--scry-ink2)]"
            hint={root.path}
          >
            {root.path}
          </Hint>
          {caveat ? (
            <Hint
              className="shrink-0"
              aria-label={caveat}
              hint={caveat}
              data-testid="storage-capacity-caveat"
            >
              <TriangleAlert
                className="h-3 w-3"
                style={{ color: "var(--scry-warning-text)" }}
                aria-hidden="true"
              />
            </Hint>
          ) : null}
          {tagTone && tagKey ? (
            <Badge
              tone={tagTone}
              className="shrink-0 px-1 py-0 text-[9px] max-sm:text-xs"
            >
              {t(tagKey)}
            </Badge>
          ) : null}
          <span
            className="shrink-0 font-[family-name:var(--font-space-grotesk)] text-[15px] font-bold tabular-nums"
            style={{
              color: percent === null ? "var(--scry-muted2)" : toneStyle.text,
            }}
          >
            {percent === null ? "—" : `${Math.round(percent)}%`}
          </span>
        </div>
        {compact ? null : (
          <div className="flex min-w-0 flex-wrap items-center gap-x-1.5 text-[10px] max-sm:text-xs text-[var(--scry-muted2)]">
            <span className="flex shrink-0 items-center gap-1">
              {Icon ? (
                <Icon
                  className="h-2.5 w-2.5"
                  style={{ color: folderColor }}
                  aria-hidden="true"
                />
              ) : null}
              <span className="max-w-[90px] truncate">{libraryName}</span>
            </span>
            {folderSize ? (
              <span
                className="shrink-0 tabular-nums"
                style={{ color: folderColor }}
                data-testid="storage-root-size"
              >
                {t("dashboard.storageRootSize", {
                  size: `${folderSize.value} ${folderSize.unit}`,
                })}
              </span>
            ) : null}
            {percent === null ? (
              <span>{t("dashboard.storageUnavailable")}</span>
            ) : (
              <>
                <span className="min-w-0 truncate tabular-nums">
                  {t("dashboard.storageUsage", {
                    used: usedTib ?? "—",
                    total: totalTib ?? "—",
                  })}
                </span>
                <span
                  className="shrink-0 tabular-nums"
                  style={
                    tag === "crit"
                      ? { color: "var(--scry-danger-text)" }
                      : undefined
                  }
                >
                  {t("dashboard.storageFree", {
                    size: freeStorage
                      ? `${freeStorage.value} ${freeStorage.unit}`
                      : "—",
                  })}
                </span>
              </>
            )}
          </div>
        )}
      </div>
    </div>
  );
}

// ── Active queue ────────────────────────────────────────────────────────────

export function ActiveQueuePanel({
  items,
  totalCount,
  tier,
}: {
  tier: DashboardTier;
  items: DownloadQueueItem[];
  totalCount: number;
}) {
  const t = useTranslate();
  const visible = items.slice(0, QUEUE_PREVIEW_LIMIT[tier]);

  return (
    <DashboardPanel
      icon={DASHBOARD_PANEL_ICONS["active-queue"]}
      title={t("dashboard.activeQueue")}
      bodyClassName={PREVIEW_PANE_CLASS}
      pills={
        <Badge className="whitespace-nowrap">
          {totalCount === 1
            ? t("dashboard.queueCountOne")
            : t("dashboard.queueCount", { count: totalCount })}
        </Badge>
      }
      linkTo="/activity"
      linkLabel={t("dashboard.viewAll")}
    >
      {visible.length === 0 ? (
        <DashboardPanelEmpty message={t("dashboard.emptyQueue")} />
      ) : (
        <ul>
          {visible.map((item) => (
            <QueueRow key={item.id} item={item} tier={tier} />
          ))}
        </ul>
      )}
    </DashboardPanel>
  );
}

function QueueRow({
  item,
  tier,
}: {
  item: DownloadQueueItem;
  tier: DashboardTier;
}) {
  const t = useTranslate();
  // Reuses the activity view's state derivation so the dashboard can never
  // disagree with the queue page about what a row is doing.
  const presentation = deriveQueueRowPresentation(item, t);

  return (
    <li className="flex min-w-0 flex-col gap-1 border-b border-border px-3 py-[7px] last:border-b-0">
      <div className="flex min-w-0 items-center gap-2">
        <span className="min-w-0 flex-1 truncate text-[12px] font-medium max-sm:text-[13px] text-[var(--scry-ink2)]">
          {presentation.displayTitle}
        </span>
        <span className="shrink-0 text-[11px] max-sm:text-xs text-[var(--scry-muted)]">
          {presentation.statusLabel}
        </span>
      </div>
      {tier === "compact" ? null : (
        <>
          <ActivityProgressBar
            percent={presentation.percent}
            remainingLabel={presentation.remainingLabel}
            colorClass={getProgressBarColor(presentation.displayStateKey)}
            compact
            hideLabel
          />
          <div className="flex min-w-0 items-center gap-2 text-[10px] max-sm:text-xs text-[var(--scry-muted2)]">
            {tier === "expanded" ? (
              <span className="min-w-0 truncate">{item.clientName}</span>
            ) : null}
            <span className="tabular-nums">{formatBytes(item.sizeBytes)}</span>
            <span className="tabular-nums">{presentation.percent}%</span>
            <span className="ml-auto shrink-0 tabular-nums">
              {presentation.remainingLabel ?? "—"}
            </span>
          </div>
        </>
      )}
    </li>
  );
}

// ── Shared bits ─────────────────────────────────────────────────────────────

function FacetChip({ facet }: { facet: Facet }) {
  const t = useTranslate();
  const definition = facetById(facet);
  const Icon = definition?.icon;

  return (
    <span
      className="inline-flex shrink-0 items-center gap-1 whitespace-nowrap rounded px-1 py-px text-[10px] max-sm:text-xs"
      style={facetPillStyle(facet)}
    >
      {Icon ? <Icon className="h-2.5 w-2.5" aria-hidden="true" /> : null}
      {t(definition?.navLabelKey ?? "label.unknown")}
    </span>
  );
}

function AgeLabel({ isoDate }: { isoDate: string | null }) {
  const age = formatCompactAge(isoDate);
  return (
    <span
      className="shrink-0 whitespace-nowrap text-[11px] max-sm:text-xs tabular-nums text-[var(--scry-muted2)]"
      title={isoDate ?? undefined}
    >
      {age ?? "—"}
    </span>
  );
}
