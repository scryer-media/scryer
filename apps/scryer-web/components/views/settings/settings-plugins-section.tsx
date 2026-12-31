import { useState, useMemo, useRef } from "react";
import { Panel } from "@/components/common/panel";
import { createPortal } from "react-dom";
import {
  ArrowUpCircle,
  ExternalLink,
  Power,
  PowerOff,
  RefreshCw,
  Upload,
  PackagePlus,
  PackageMinus,
} from "lucide-react";
import { PluginLogo } from "@/components/common/plugin-visual";
import { PluginSettingsPanel } from "./plugin-settings-panel";
import { RenderBooleanIcon } from "@/components/common/boolean-icon";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { IconButton } from "@/components/ui/icon-button";
import { TextActionButton } from "@/components/ui/text-action-button";
import { CheckboxField } from "@/components/ui/checkbox";
import { Input } from "@/components/ui/input";
import { SettingsToggleSwitch } from "@/components/common/settings-toggle-switch";
import { Progress } from "@/components/ui/progress";
import { SingleSelectField } from "@/components/ui/select";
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
  useItemMenu,
  type ItemMenuEntry,
  type ItemMenuRequest,
} from "@/components/ui/item-menu";
import { joinMenuGroups } from "@/components/views/series-overview/series-item-menu";
import {
  RECORD_MENU_CLASS,
  recordMenuItem,
  useRecordMenuGesture,
} from "@/components/views/settings/record-menu";
import { useTranslate } from "@/lib/context/translate-context";
import { selectorId } from "@/lib/utils/dom-ids";
import { cn } from "@/lib/utils";
import type { BoxedActionButtonTone } from "@/lib/utils/action-button-styles";
import { formatByteCount } from "@/lib/utils/byte-size";
import { LoadingMark } from "@/components/common/loading-mark";
import {
  PANEL_BODY_CLASS,
  PANEL_CLASS,
  PANEL_INSET_CLASS,
} from "@/lib/utils/panel-styles";

const PLUGIN_MUTED_TEXT_CLASS = "text-[var(--scry-muted3)]";
const PLUGIN_TABLE_HEADER_CELL_CLASS =
  "!bg-transparent text-xs font-semibold text-[var(--scry-muted3)]";
const PLUGIN_TABLE_ROW_CLASS =
  "border-[var(--scry-border3)] [&>td]:bg-transparent";
const PLUGIN_TABLE_CELL_CLASS = "align-middle";

export type RegistryPluginRecord = {
  id: string;
  name: string;
  description: string;
  version: string;
  latestVersion?: string | null;
  pluginType: string;
  providerType: string;
  author: string;
  official: boolean;
  publisher?: string | null;
  supportTier?: string | null;
  status?: string | null;
  docsUrl?: string | null;
  sourceRepo?: string | null;
  builtin: boolean;
  sourceKind?: string | null;
  blockedReason?: string | null;
  blockedReasonCode?: string | null;
  bytes?: number | null;
  isInstalled: boolean;
  isEnabled: boolean;
  installedVersion: string | null;
  updateAvailable: boolean;
  installInProgress: boolean;
  defaultBaseUrl?: string | null;
};

export type PluginInstallProgressRecord = {
  pluginId: string;
  operationKind: "INSTALL" | "UPGRADE";
  state: "DOWNLOADING" | "VERIFYING" | "INSTALLING" | "SUCCEEDED" | "FAILED";
  label: string;
  stepIndex: number;
  stepCount: number;
  message?: string | null;
  error?: string | null;
};

export type PluginCatalogStatusRecord = {
  refreshState: "READY" | "DEGRADED";
  githubAvailable: boolean;
  lastCheckedAt?: string | null;
  outageMessage?: string | null;
  blockedActions: string[];
  restoreWarnings: string[];
  lastError?: string | null;
};

export type ManualPluginPreviewRecord = {
  githubRepoUrl: string;
  plugin: RegistryPluginRecord;
};

type SettingsPluginsSectionProps = {
  plugins: RegistryPluginRecord[];
  catalogStatus: PluginCatalogStatusRecord | null;
  initialLoading: boolean;
  mutatingPluginIds: string[];
  pluginProgress: Partial<Record<string, PluginInstallProgressRecord>>;
  pluginErrors: Partial<Record<string, string>>;
  refreshing: boolean;
  dismissingRestoreWarnings: boolean;
  upgradingAll: boolean;
  manualRepoUrl: string;
  manualFileName: string | null;
  manualPreview: ManualPluginPreviewRecord | null;
  manualBusy: boolean;
  showManualInstall: boolean;
  headerActionsTarget?: HTMLElement | null;
  autoUpdateEnabled: boolean;
  autoUpdateLoading: boolean;
  autoUpdateSaving: boolean;
  remoteActionsBlocked: {
    install: boolean;
    installManual: boolean;
    upgrade: boolean;
    inspectManual: boolean;
  };
  onAutoUpdateEnabledChange: (enabled: boolean) => void;
  onManualRepoUrlChange: (value: string) => void;
  onToggleManualInstall: () => void;
  onManualPluginFileChange: (
    event: React.ChangeEvent<HTMLInputElement>,
  ) => void;
  onInspectManualPluginRepo: () => void;
  onRequestInstallUploadedPlugin: () => void;
  onInstallManualPlugin: () => void;
  onRefreshRegistry: () => void;
  onDismissRestoreWarnings: () => void;
  onUpgradeAllPlugins: () => void;
  onTogglePlugin: (plugin: RegistryPluginRecord) => void;
  onInstallPlugin: (plugin: RegistryPluginRecord) => void;
  onUninstallPlugin: (plugin: RegistryPluginRecord) => void;
  onUpgradePlugin: (plugin: RegistryPluginRecord) => void;
};

type FilterState = {
  category: string;
  officialOnly: boolean;
};

type Translate = (
  key: string,
  values?: Record<string, string | number | boolean | null | undefined>,
) => string;

/**
 * Why a blocked plugin is not running. The other blocks name the versions
 * involved, which only the server's sentence carries.
 */
function pluginBlockedText(plugin: RegistryPluginRecord, t: Translate): string {
  return plugin.blockedReasonCode === "PLUGIN_PROVIDER_NAME_TAKEN"
    ? t("error.reason.PLUGIN_PROVIDER_NAME_TAKEN")
    : (plugin.blockedReason ?? "");
}

function isDownloadedBuiltinOverride(plugin: RegistryPluginRecord): boolean {
  return plugin.builtin && plugin.sourceKind === "downloaded";
}

function canUninstallPlugin(plugin: RegistryPluginRecord): boolean {
  return !plugin.builtin || plugin.sourceKind === "downloaded";
}

function uninstallLabel(plugin: RegistryPluginRecord, t: Translate): string {
  return isDownloadedBuiltinOverride(plugin)
    ? t("settings.pluginRevertToBundled")
    : t("settings.pluginUninstall");
}

/** A new build of the installed version, rather than a newer version. */
function isOptimizedUpgrade(plugin: RegistryPluginRecord): boolean {
  return (
    plugin.updateAvailable &&
    plugin.isInstalled &&
    plugin.installedVersion === plugin.version
  );
}

function upgradeLabel(plugin: RegistryPluginRecord, t: Translate): string {
  return isOptimizedUpgrade(plugin)
    ? t("settings.pluginInstallOptimizedBuild")
    : t("settings.pluginUpgrade", { version: plugin.version });
}

export function formatPluginBytes(bytes?: number | null): string | null {
  if (bytes == null) {
    return null;
  }
  return formatByteCount(bytes, { fractionDigits: 1, maxUnit: "MiB" });
}

export function isRunningPluginProgress(
  progress?: PluginInstallProgressRecord,
): progress is PluginInstallProgressRecord {
  return (
    progress !== undefined &&
    progress.state !== "SUCCEEDED" &&
    progress.state !== "FAILED"
  );
}

function pluginProgressLabel(
  progress: PluginInstallProgressRecord,
  t: Translate,
): string {
  switch (progress.state) {
    case "DOWNLOADING":
      return t("settings.pluginInstallDownloading");
    case "VERIFYING":
      return t("settings.pluginInstallVerifying");
    case "INSTALLING":
      return t("settings.pluginInstallInstalling");
    case "SUCCEEDED":
    case "FAILED":
      return progress.label;
    default:
      return progress.label;
  }
}

export function PluginInstallProgressBar({
  progress,
  id,
  className = "space-y-1 overflow-hidden",
}: {
  progress: PluginInstallProgressRecord;
  id?: string;
  className?: string;
}) {
  const t = useTranslate();

  return (
    <div className={className}>
      <div className="truncate text-right text-xs leading-tight text-primary">
        {pluginProgressLabel(progress, t)}
      </div>
      <Progress
        id={id}
        value={(progress.stepIndex / Math.max(progress.stepCount, 1)) * 100}
        className="h-1.5"
      />
    </div>
  );
}

function normalizePluginLink(url?: string | null): string | null {
  if (!url) {
    return null;
  }
  const trimmed = url.trim();
  if (!trimmed) {
    return null;
  }
  return trimmed.replace(/\/+$/, "");
}

function PluginActionButton({
  label,
  tone,
  className,
  children,
  ...props
}: Omit<React.ComponentProps<typeof IconButton>, "tone"> & {
  label: string;
  tone: Extract<
    BoxedActionButtonTone,
    "install" | "upgrade" | "enabled" | "disabled" | "delete"
  >;
}) {
  return (
    <IconButton label={label} tone={tone} className={className} {...props}>
      {children}
    </IconButton>
  );
}

function categoryLabel(pluginType: string, t: Translate): string {
  switch (pluginType) {
    case "indexer":
      return t("settings.pluginCategoryIndexer");
    case "usenet_indexer":
      return t("settings.pluginCategoryUsenetIndexer");
    case "torrent_indexer":
      return t("settings.pluginCategoryTorrentIndexer");
    case "download_client":
      return t("settings.pluginCategoryDownloadClient");
    case "archive_extractor":
      return t("settings.pluginCategoryArchiveExtractor");
    case "notification":
      return t("settings.pluginCategoryNotification");
    case "subtitle_provider":
      return t("settings.pluginCategorySubtitleProvider");
    default:
      return pluginType;
  }
}

function applyFilters(
  plugins: RegistryPluginRecord[],
  filters: FilterState,
): RegistryPluginRecord[] {
  return plugins
    .filter(
      (p) => filters.category === "all" || p.pluginType === filters.category,
    )
    .filter((p) => !filters.officialOnly || p.official)
    .sort((a, b) => a.name.localeCompare(b.name));
}

function PluginFilters({
  officialOnlyId,
  filters,
  categories,
  leadingContent,
  onChange,
}: {
  officialOnlyId: string;
  filters: FilterState;
  categories: string[];
  leadingContent?: React.ReactNode;
  onChange: (filters: FilterState) => void;
}) {
  const t = useTranslate();
  return (
    <div className="flex flex-wrap items-center gap-3">
      {leadingContent}
      <SingleSelectField
        value={filters.category}
        onValueChange={(v) => onChange({ ...filters, category: v })}
        chrome="toolbar"
        size="compact"
        triggerClassName="w-44"
        options={[
          {
            value: "all",
            label: t("settings.pluginAllCategories"),
          },
          ...categories.map((cat) => ({
            value: cat,
            label: categoryLabel(cat, t),
          })),
        ]}
      />
      <CheckboxField
        id={officialOnlyId}
        checked={filters.officialOnly}
        onCheckedChange={(checked) =>
          onChange({ ...filters, officialOnly: !!checked })
        }
        label={t("settings.pluginOfficialOnly")}
        size="compact"
        className="items-center gap-2"
        checkboxClassName="mt-0"
        labelClassName={`text-sm font-medium ${PLUGIN_MUTED_TEXT_CLASS}`}
      />
    </div>
  );
}

const pluginId = (plugin: RegistryPluginRecord) => plugin.id;

function PluginTable({
  plugins,
  mutatingPluginIds,
  pluginProgress,
  pluginErrors,
  showActions,
  onTogglePlugin,
  onInstallPlugin,
  onUninstallPlugin,
  onUpgradePlugin,
  installBlocked,
  upgradeBlocked,
  emptyMessage,
  onOpenItemMenu,
}: {
  plugins: RegistryPluginRecord[];
  mutatingPluginIds: string[];
  pluginProgress: Partial<Record<string, PluginInstallProgressRecord>>;
  pluginErrors: Partial<Record<string, string>>;
  showActions: "installed" | "available";
  onTogglePlugin: (plugin: RegistryPluginRecord) => void;
  onInstallPlugin: (plugin: RegistryPluginRecord) => void;
  onUninstallPlugin: (plugin: RegistryPluginRecord) => void;
  onUpgradePlugin: (plugin: RegistryPluginRecord) => void;
  installBlocked: boolean;
  upgradeBlocked: boolean;
  emptyMessage: string;
  onOpenItemMenu: (request: ItemMenuRequest) => void;
}) {
  const t = useTranslate();
  const menuGesture = useRecordMenuGesture({
    menu: { open: onOpenItemMenu },
    records: plugins,
    recordId: pluginId,
    contents: (plugin) => {
      const isBusy =
        mutatingPluginIds.includes(plugin.id) || plugin.installInProgress;
      if (showActions === "available") {
        return {
          name: plugin.name,
          entries: [
            {
              kind: "action",
              id: "install",
              label: t("settings.pluginInstall"),
              icon: PackagePlus,
              disabled: isBusy || installBlocked,
              onSelect: () => onInstallPlugin(plugin),
            },
          ],
        };
      }
      const actions: ItemMenuEntry[] = [
        {
          kind: "action",
          id: "toggle",
          label: t(plugin.isEnabled ? "label.disable" : "label.enable"),
          icon: plugin.isEnabled ? PowerOff : Power,
          disabled: isBusy,
          onSelect: () => onTogglePlugin(plugin),
        },
      ];
      if (plugin.updateAvailable) {
        actions.push({
          kind: "action",
          id: "upgrade",
          label: upgradeLabel(plugin, t),
          icon: ArrowUpCircle,
          disabled: isBusy || upgradeBlocked,
          onSelect: () => onUpgradePlugin(plugin),
        });
      }
      const remove: ItemMenuEntry[] = canUninstallPlugin(plugin)
        ? [
            {
              kind: "action",
              id: "uninstall",
              label: uninstallLabel(plugin, t),
              icon: PackageMinus,
              tone: "danger",
              disabled: isBusy,
              onSelect: () => onUninstallPlugin(plugin),
            },
          ]
        : [];
      return {
        name: plugin.name,
        entries: joinMenuGroups([actions, remove]),
      };
    },
  });
  // Type and size fold into the name cell when the panel is too narrow for
  // every column, so the table fits the panel instead of running off it.
  const nameColumnClass = "min-w-[220px] w-[38%]";
  const wideOnlyClass = "hidden max-sm:hidden @[58rem]/plugin-table:table-cell";
  const installable = showActions === "available";
  const typeColumnClass = cn("min-w-[110px] text-center", wideOnlyClass);
  const versionColumnClass = "min-w-[110px] text-center";
  const sizeColumnClass = cn("w-24 min-w-[88px] text-center", wideOnlyClass);
  const statusColumnClass = "min-w-[120px] text-center";
  const enabledColumnClass = "w-20 min-w-[72px] text-center";
  const actionsColumnClass =
    showActions === "installed"
      ? "w-32 min-w-[120px] text-center"
      : "w-28 min-w-[104px] text-center";

  if (plugins.length === 0) {
    return (
      <p className={`${PANEL_BODY_CLASS} text-sm ${PLUGIN_MUTED_TEXT_CLASS}`}>
        {emptyMessage}
      </p>
    );
  }

  return (
    <Table
      stacked
      id={
        showActions === "installed"
          ? "settings-plugins-installed-table"
          : "settings-plugins-available-table"
      }
      data-plugin-table={showActions}
      {...menuGesture}
      overflow="auto"
      layout="auto"
      density="dense"
      wrapperClassName="@container/plugin-table"
    >
      <TableHeader>
        <TableRow className="border-[var(--scry-border3)] bg-[var(--scry-inset)] hover:bg-[var(--scry-inset)]">
          <TableHead
            className={cn(nameColumnClass, PLUGIN_TABLE_HEADER_CELL_CLASS)}
          >
            {t("label.name")}
          </TableHead>
          <TableHead
            className={cn(typeColumnClass, PLUGIN_TABLE_HEADER_CELL_CLASS)}
          >
            {t("label.type")}
          </TableHead>
          <TableHead
            className={cn(versionColumnClass, PLUGIN_TABLE_HEADER_CELL_CLASS)}
          >
            {t("label.version")}
          </TableHead>
          <TableHead
            className={cn(sizeColumnClass, PLUGIN_TABLE_HEADER_CELL_CLASS)}
          >
            {t("queue.size")}
          </TableHead>
          <TableHead
            className={cn(statusColumnClass, PLUGIN_TABLE_HEADER_CELL_CLASS)}
          >
            {t("label.status")}
          </TableHead>
          {showActions === "installed" && (
            <TableHead
              className={cn(enabledColumnClass, PLUGIN_TABLE_HEADER_CELL_CLASS)}
            >
              {t("label.enabled")}
            </TableHead>
          )}
          <TableActionsHead
            className={cn(actionsColumnClass, PLUGIN_TABLE_HEADER_CELL_CLASS)}
          >
            {t("label.actions")}
          </TableActionsHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        {plugins.map((plugin) => {
          const progress = pluginProgress[plugin.id];
          const runningProgress = isRunningPluginProgress(progress)
            ? progress
            : undefined;
          const isBusy =
            mutatingPluginIds.includes(plugin.id) || plugin.installInProgress;
          const isUpgrading =
            runningProgress?.operationKind === "UPGRADE" ||
            (plugin.installInProgress && showActions === "installed");
          const sourceLink = plugin.sourceRepo;
          const normalizedSourceLink = normalizePluginLink(sourceLink);
          const normalizedDocsLink = normalizePluginLink(plugin.docsUrl);
          const showDocsLink =
            normalizedDocsLink !== null &&
            normalizedDocsLink !== normalizedSourceLink;
          const actionError = pluginErrors[plugin.id];
          const displayVersion =
            showActions === "installed" && plugin.installedVersion
              ? plugin.installedVersion
              : plugin.version;
          const bytesLabel = formatPluginBytes(plugin.bytes);
          return (
            <TableRow
              key={plugin.id}
              id={selectorId("settings-plugin-row", plugin.name)}
              {...recordMenuItem(plugin.id)}
              data-plugin-table={showActions}
              data-plugin-installed={plugin.isInstalled ? "true" : "false"}
              data-plugin-enabled={plugin.isEnabled ? "true" : "false"}
              data-plugin-update-available={
                plugin.updateAvailable ? "true" : "false"
              }
              data-plugin-blocked={plugin.blockedReason ? "true" : "false"}
              data-ui="settings-plugin-table-row"
              className={cn(
                PLUGIN_TABLE_ROW_CLASS,
                RECORD_MENU_CLASS,
                "max-sm:relative",
              )}
            >
              <TableCell
                className={cn(
                  nameColumnClass,
                  PLUGIN_TABLE_CELL_CLASS,
                  installable && "max-sm:pe-14",
                )}
              >
                <div className="flex min-w-0 items-center gap-3">
                  <PluginLogo
                    id={plugin.id}
                    name={plugin.name}
                    providerType={plugin.providerType}
                    pluginType={plugin.pluginType}
                    appearance="bare"
                    className="h-10 w-10"
                  />
                  <div className="min-w-0">
                    <div className="font-medium text-[var(--scry-ink2)]">
                      {plugin.name}
                    </div>
                    <div
                      className={`whitespace-normal break-words text-xs ${PLUGIN_MUTED_TEXT_CLASS}`}
                    >
                      {plugin.description}
                    </div>
                    <div
                      className={`mt-1 text-xs @[58rem]/plugin-table:hidden ${PLUGIN_MUTED_TEXT_CLASS}`}
                    >
                      {[categoryLabel(plugin.pluginType, t), bytesLabel]
                        .filter(Boolean)
                        .join(" · ")}
                      {installable && (
                        <span className="sm:hidden">
                          {" · "}
                          {t("settings.pluginVersion", {
                            version: displayVersion,
                          })}
                        </span>
                      )}
                    </div>
                    {plugin.isInstalled && (
                      <PluginSettingsPanel
                        key={plugin.installedVersion}
                        pluginId={plugin.id}
                      />
                    )}
                    {plugin.blockedReason && (
                      <div
                        data-ui="settings-plugin-blocked-reason"
                        className="mt-1 whitespace-normal break-words text-xs text-destructive"
                      >
                        {pluginBlockedText(plugin, t)}
                      </div>
                    )}
                    {(sourceLink || showDocsLink) && (
                      <div className="mt-2 flex flex-wrap items-center gap-2 text-xs max-sm:gap-5">
                        {sourceLink && (
                          <a
                            href={sourceLink}
                            target="_blank"
                            rel="noreferrer"
                            className="touch-target inline-flex items-center gap-1 text-primary hover:underline max-sm:py-1"
                          >
                            {t("settings.pluginSource")}
                            <ExternalLink className="h-3 w-3" />
                          </a>
                        )}
                        {showDocsLink && plugin.docsUrl && (
                          <a
                            href={plugin.docsUrl}
                            target="_blank"
                            rel="noreferrer"
                            className="touch-target inline-flex items-center gap-1 text-primary hover:underline max-sm:py-1"
                          >
                            {t("settings.pluginDocs")}
                            <ExternalLink className="h-3 w-3" />
                          </a>
                        )}
                      </div>
                    )}
                  </div>
                </div>
              </TableCell>
              <TableCell
                data-label={t("label.type")}
                className={cn(
                  typeColumnClass,
                  PLUGIN_TABLE_CELL_CLASS,
                  "text-sm text-[var(--scry-ink2)]",
                )}
              >
                {categoryLabel(plugin.pluginType, t)}
              </TableCell>
              <TableCell
                data-label={t("label.version")}
                className={cn(
                  versionColumnClass,
                  PLUGIN_TABLE_CELL_CLASS,
                  "text-sm",
                  // The line under the name gives the version on phones.
                  installable && !actionError && "max-sm:hidden",
                )}
              >
                {t("settings.pluginVersion", { version: displayVersion })}
                {plugin.updateAvailable && (
                  <div className="text-xs text-[var(--scry-warning-text)]">
                    {isOptimizedUpgrade(plugin)
                      ? t("settings.pluginOptimizedBuildAvailable")
                      : t("settings.pluginUpdateAvailable", {
                          version: plugin.version,
                        })}
                  </div>
                )}
                {actionError && (
                  <div className="text-xs text-destructive">{actionError}</div>
                )}
              </TableCell>
              <TableCodeCell
                data-label={t("queue.size")}
                className={cn(
                  sizeColumnClass,
                  PLUGIN_TABLE_CELL_CLASS,
                  "text-sm",
                  PLUGIN_MUTED_TEXT_CLASS,
                )}
                title={
                  plugin.bytes != null ? `${plugin.bytes} bytes` : undefined
                }
              >
                {bytesLabel ?? "—"}
              </TableCodeCell>
              <TableCell
                data-label={installable ? undefined : t("label.status")}
                className={cn(
                  statusColumnClass,
                  PLUGIN_TABLE_CELL_CLASS,
                  installable && "max-sm:block max-sm:ps-16",
                )}
              >
                <div className="flex flex-wrap items-center justify-center gap-2 max-sm:justify-start">
                  {plugin.builtin && (
                    <Badge tone="info">{t("settings.pluginBuiltin")}</Badge>
                  )}
                  {plugin.official && (
                    <Badge tone="info">{t("settings.pluginOfficial")}</Badge>
                  )}
                  {plugin.supportTier === "verified_community" && (
                    <Badge tone="positive">
                      {t("settings.pluginVerifiedCommunity")}
                    </Badge>
                  )}
                  {plugin.supportTier === "unverified" && (
                    <Badge tone="warning">
                      {t("settings.pluginUnverified")}
                    </Badge>
                  )}
                  {plugin.status === "beta" && (
                    <Badge tone="warning">{t("settings.pluginBeta")}</Badge>
                  )}
                  {plugin.status === "deprecated" && (
                    <Badge tone="negative">
                      {t("settings.pluginDeprecated")}
                    </Badge>
                  )}
                  {isDownloadedBuiltinOverride(plugin) && (
                    <Badge tone="warning">{t("settings.pluginOverride")}</Badge>
                  )}
                  {plugin.blockedReason && (
                    <Badge tone="negative">{t("settings.pluginBlocked")}</Badge>
                  )}
                </div>
              </TableCell>
              {showActions === "installed" && (
                <TableCell
                  data-label={t("label.enabled")}
                  className={cn(enabledColumnClass, PLUGIN_TABLE_CELL_CLASS)}
                >
                  {plugin.blockedReason ? (
                    // The plugin is still switched on and its configuration is
                    // retained, but it is not running. A checkmark here read as
                    // "working", which is the opposite of the truth.
                    <span
                      data-ui="settings-plugin-enabled-blocked"
                      title={pluginBlockedText(plugin, t)}
                      aria-label={`${t("settings.pluginBlocked")}: ${plugin.name}`}
                      className="text-xs font-medium text-destructive"
                    >
                      {t("settings.pluginBlockedNotRunning")}
                    </span>
                  ) : (
                    <RenderBooleanIcon
                      value={plugin.isEnabled}
                      label={`${t("label.enabled")}: ${plugin.name}`}
                    />
                  )}
                </TableCell>
              )}
              <TableActionsCell
                className={cn(
                  actionsColumnClass,
                  PLUGIN_TABLE_CELL_CLASS,
                  // The install button sits beside the name; its progress
                  // bar needs the whole line.
                  installable &&
                    !runningProgress &&
                    "max-sm:absolute max-sm:top-2 max-sm:right-1 max-sm:w-auto max-sm:min-w-0",
                )}
              >
                {showActions === "installed" ? (
                  <div className="mx-auto flex w-full min-w-0 flex-col items-center gap-2">
                    <div className="flex w-full flex-wrap items-center justify-center gap-2 max-sm:justify-start sm:gap-1">
                      <PluginActionButton
                        id={selectorId("settings-plugin-toggle", plugin.name)}
                        tone={plugin.isEnabled ? "disabled" : "enabled"}
                        disabled={isBusy}
                        onClick={() => onTogglePlugin(plugin)}
                        label={
                          plugin.isEnabled
                            ? t("label.disable")
                            : t("label.enable")
                        }
                      >
                        {plugin.isEnabled ? (
                          <PowerOff className="h-4 w-4" />
                        ) : (
                          <Power className="h-4 w-4" />
                        )}
                      </PluginActionButton>
                      {plugin.updateAvailable && (
                        <PluginActionButton
                          id={selectorId(
                            "settings-plugin-upgrade",
                            plugin.name,
                          )}
                          tone="upgrade"
                          disabled={isBusy || upgradeBlocked}
                          onClick={() => onUpgradePlugin(plugin)}
                          label={upgradeLabel(plugin, t)}
                        >
                          {isUpgrading ? (
                            <LoadingMark className="h-4 w-4" />
                          ) : (
                            <ArrowUpCircle className="h-4 w-4" />
                          )}
                        </PluginActionButton>
                      )}
                      {canUninstallPlugin(plugin) && (
                        <PluginActionButton
                          id={selectorId(
                            "settings-plugin-uninstall",
                            plugin.name,
                          )}
                          tone="delete"
                          disabled={isBusy}
                          onClick={() => onUninstallPlugin(plugin)}
                          label={uninstallLabel(plugin, t)}
                        >
                          <PackageMinus className="h-4 w-4" />
                        </PluginActionButton>
                      )}
                    </div>
                    {runningProgress && (
                      <PluginInstallProgressBar
                        progress={runningProgress}
                        id={selectorId("settings-plugin-progress", plugin.name)}
                        className="w-full space-y-1 overflow-hidden"
                      />
                    )}
                  </div>
                ) : (
                  <div className="mx-auto flex w-full min-w-0 flex-col items-center gap-2">
                    <div className="min-w-0 self-stretch">
                      {runningProgress ? (
                        <PluginInstallProgressBar progress={runningProgress} />
                      ) : null}
                    </div>
                    <div className="flex justify-center">
                      <PluginActionButton
                        id={selectorId("settings-plugin-install", plugin.name)}
                        tone="install"
                        disabled={isBusy || installBlocked}
                        onClick={() => onInstallPlugin(plugin)}
                        label={t("settings.pluginInstall")}
                      >
                        {isBusy ? (
                          <LoadingMark className="h-4 w-4" />
                        ) : (
                          <PackagePlus className="h-4 w-4" />
                        )}
                      </PluginActionButton>
                    </div>
                  </div>
                )}
              </TableActionsCell>
            </TableRow>
          );
        })}
      </TableBody>
    </Table>
  );
}

export function SettingsPluginsSection({
  plugins,
  catalogStatus,
  initialLoading,
  mutatingPluginIds,
  pluginProgress,
  pluginErrors,
  refreshing,
  dismissingRestoreWarnings,
  upgradingAll,
  manualRepoUrl,
  manualFileName,
  manualPreview,
  manualBusy,
  showManualInstall,
  headerActionsTarget,
  autoUpdateEnabled,
  autoUpdateLoading,
  autoUpdateSaving,
  remoteActionsBlocked,
  onAutoUpdateEnabledChange,
  onManualRepoUrlChange,
  onToggleManualInstall,
  onManualPluginFileChange,
  onInspectManualPluginRepo,
  onRequestInstallUploadedPlugin,
  onInstallManualPlugin,
  onRefreshRegistry,
  onDismissRestoreWarnings,
  onUpgradeAllPlugins,
  onTogglePlugin,
  onInstallPlugin,
  onUninstallPlugin,
  onUpgradePlugin,
}: SettingsPluginsSectionProps) {
  const t = useTranslate();
  const itemMenu = useItemMenu();
  const [installedFilters, setInstalledFilters] = useState<FilterState>({
    category: "all",
    officialOnly: false,
  });
  const manualPluginFileInputRef = useRef<HTMLInputElement | null>(null);
  const [availableFilters, setAvailableFilters] = useState<FilterState>({
    category: "all",
    officialOnly: false,
  });

  const installed = useMemo(
    () => plugins.filter((p) => p.isInstalled),
    [plugins],
  );
  const available = useMemo(
    () => plugins.filter((p) => !p.isInstalled),
    [plugins],
  );
  const enabledInstalled = useMemo(
    () => installed.filter((p) => p.isEnabled),
    [installed],
  );
  const runtimeMemoryBytes = useMemo(
    () =>
      enabledInstalled.reduce(
        (total, plugin) => total + (plugin.bytes ?? 0),
        0,
      ),
    [enabledInstalled],
  );
  const runtimeMemoryLabel = formatPluginBytes(runtimeMemoryBytes) ?? "—";
  const allCategories = useMemo(
    () => [...new Set(plugins.map((p) => p.pluginType))].sort(),
    [plugins],
  );

  const filteredInstalled = useMemo(
    () => applyFilters(installed, installedFilters),
    [installed, installedFilters],
  );
  const filteredAvailable = useMemo(
    () => applyFilters(available, availableFilters),
    [available, availableFilters],
  );

  const upgradeCount = installed.filter((p) => p.updateAvailable).length;
  const toolbar = (
    <div className="flex min-h-10 items-center justify-end sm:min-w-[29rem]">
      {/* Equal columns: every action takes the width of the widest, so the
          update count badge does not make Update All the odd one out. */}
      <div className="flex flex-wrap justify-end gap-2 sm:grid sm:auto-cols-fr sm:grid-flow-col">
        {upgradeCount > 0 || upgradingAll ? (
          <TextActionButton
            id="settings-plugins-upgrade-all"
            tone="upgrade"
            size="sm"
            className="sm:w-full"
            disabled={upgradingAll || remoteActionsBlocked.upgrade}
            onClick={onUpgradeAllPlugins}
            leadingIcon={
              upgradingAll ? (
                <LoadingMark className="h-4 w-4" />
              ) : (
                <ArrowUpCircle className="h-4 w-4" />
              )
            }
          >
            {upgradingAll
              ? t("settings.pluginsUpdatingAll")
              : t("settings.pluginsUpdateAll")}
            {upgradeCount > 0 ? (
              <Badge
                tone="info"
                className="ml-2 h-5 min-w-5 rounded-full px-1.5 text-[11px]"
              >
                {upgradeCount}
              </Badge>
            ) : null}
          </TextActionButton>
        ) : null}
        <Button
          id="settings-plugins-manual-toggle"
          variant="outline"
          size="sm"
          className="h-9 sm:w-full"
          onClick={onToggleManualInstall}
        >
          {t("settings.pluginInstallManually")}
        </Button>
        <Button
          id="settings-plugins-refresh"
          variant="outline"
          size="sm"
          className="h-9 sm:w-full"
          disabled={refreshing}
          onClick={onRefreshRegistry}
        >
          {refreshing ? (
            <LoadingMark className="mr-2 h-4 w-4" />
          ) : (
            <RefreshCw className="mr-2 h-4 w-4" />
          )}
          {refreshing ? t("label.refreshing") : t("settings.pluginsRefresh")}
        </Button>
      </div>
    </div>
  );

  return (
    <div className="space-y-4 text-sm">
      {headerActionsTarget ? createPortal(toolbar, headerActionsTarget) : null}

      {catalogStatus?.outageMessage && (
        <div className="rounded-lg border border-[var(--scry-warning-border)] bg-[var(--scry-warning-bg)] p-3 text-sm text-[var(--scry-warning-text)]">
          {catalogStatus.outageMessage}
        </div>
      )}

      {catalogStatus && catalogStatus.restoreWarnings.length > 0 && (
        <div className="rounded-lg border border-[var(--scry-warning-border)] bg-[var(--scry-warning-bg)] p-3 text-sm text-[var(--scry-warning-text)]">
          <div className="flex items-start justify-between gap-3">
            <div className="font-medium">{t("uiText.restoreWarnings")}</div>
            <Button
              id="settings-plugins-dismiss-restore-warnings"
              variant="outline"
              size="sm"
              disabled={dismissingRestoreWarnings}
              onClick={onDismissRestoreWarnings}
            >
              {dismissingRestoreWarnings ? (
                <LoadingMark className="mr-2 h-4 w-4" />
              ) : null}
              {t("label.dismiss")}
            </Button>
          </div>
          <ul className="mt-2 list-disc space-y-1 pl-5">
            {catalogStatus.restoreWarnings.map((warning) => (
              <li key={warning}>{warning}</li>
            ))}
          </ul>
        </div>
      )}

      <Panel
        id="settings-plugins-auto-update"
        title={t("settings.pluginAutoUpdateEnabled")}
        description={t("settings.pluginAutoUpdateEnabledHelp")}
        actions={
          <>
            {autoUpdateSaving ? <LoadingMark className="h-4 w-4" /> : null}
            <SettingsToggleSwitch
              id="settings-plugins-auto-update-toggle"
              checked={autoUpdateEnabled}
              disabled={autoUpdateLoading || autoUpdateSaving}
              ariaLabel={t("settings.pluginAutoUpdateEnabled")}
              onChange={onAutoUpdateEnabledChange}
            />
          </>
        }
      />

      {initialLoading ? (
        <div
          className={`${PANEL_CLASS} flex min-h-48 items-center justify-center`}
        >
          <div
            className={`flex items-center gap-3 text-sm ${PLUGIN_MUTED_TEXT_CLASS}`}
          >
            <LoadingMark className="h-5 w-5" />
            <span>{t("label.loading")}</span>
          </div>
        </div>
      ) : null}

      {!initialLoading && showManualInstall ? (
        <Panel
          title={t("settings.pluginInstallManually")}
          bodyClassName="space-y-4"
        >
          <div className={`${PANEL_INSET_CLASS} p-4`}>
            <div className="space-y-1">
              <h3 className="text-sm font-semibold text-[var(--scry-ink2)]">
                {t("settings.pluginManualUploadTitle")}
              </h3>
              <p className={`text-sm ${PLUGIN_MUTED_TEXT_CLASS}`}>
                {t("settings.pluginManualUploadHelp")}
              </p>
            </div>
            <input
              id="settings-plugins-manual-file-input"
              ref={manualPluginFileInputRef}
              type="file"
              accept=".wasm,.zst"
              className="hidden"
              onChange={onManualPluginFileChange}
            />
            <div className="mt-3 flex flex-col gap-3 md:flex-row md:items-center">
              <Button
                id="settings-plugins-manual-file-select"
                type="button"
                variant="outline"
                onClick={() => manualPluginFileInputRef.current?.click()}
                disabled={manualBusy}
              >
                <Upload className="mr-2 h-4 w-4" />
                {t("settings.pluginManualUploadSelect")}
              </Button>
              <Button
                id="settings-plugins-manual-file-install"
                type="button"
                disabled={manualBusy || !manualFileName}
                onClick={onRequestInstallUploadedPlugin}
              >
                {manualBusy
                  ? t("label.loading")
                  : t("settings.pluginManualUploadInstall")}
              </Button>
            </div>
            <div
              className={`mt-3 space-y-1 text-sm ${PLUGIN_MUTED_TEXT_CLASS}`}
            >
              <p id="settings-plugins-manual-file-name">
                {manualFileName ?? t("settings.pluginManualUploadNoFile")}
              </p>
              <p>{t("settings.pluginManualUploadFormats")}</p>
            </div>
            {pluginErrors.__manualUpload && (
              <p className="text-sm text-destructive">
                {pluginErrors.__manualUpload}
              </p>
            )}
          </div>

          <div className={`${PANEL_INSET_CLASS} p-4`}>
            <div className="space-y-1">
              <h3 className="text-sm font-semibold text-[var(--scry-ink2)]">
                {t("settings.pluginManualRepoTitle")}
              </h3>
              <p className={`text-sm ${PLUGIN_MUTED_TEXT_CLASS}`}>
                {t("settings.pluginManualRepoHelp")}
              </p>
            </div>
            <div className="mt-3 flex flex-col gap-3 md:flex-row md:items-end">
              <label className="flex-1 space-y-1 text-sm">
                <span className="font-medium text-[var(--scry-ink2)]">
                  {t("settings.pluginManualRepoUrl")}
                </span>
                <Input
                  id="settings-plugins-manual-repo-url"
                  value={manualRepoUrl}
                  onChange={(event) =>
                    onManualRepoUrlChange(event.target.value)
                  }
                  placeholder="https://github.com/example/scryer-plugin-example"
                />
              </label>
              <Button
                id="settings-plugins-manual-repo-inspect"
                type="button"
                disabled={
                  manualBusy ||
                  remoteActionsBlocked.inspectManual ||
                  !manualRepoUrl.trim()
                }
                onClick={onInspectManualPluginRepo}
              >
                {manualBusy
                  ? t("label.loading")
                  : t("settings.pluginInspectManual")}
              </Button>
            </div>
          </div>
          {pluginErrors.__manual ? (
            <p className="text-sm text-destructive">{pluginErrors.__manual}</p>
          ) : null}
          {manualPreview ? (
            <div
              className={`${PANEL_INSET_CLASS} flex flex-col gap-3 p-4 md:flex-row md:items-center md:justify-between`}
            >
              <div>
                <div className="font-medium text-[var(--scry-ink2)]">
                  {manualPreview.plugin.name}
                </div>
                <div className={`text-sm ${PLUGIN_MUTED_TEXT_CLASS}`}>
                  {manualPreview.plugin.description}
                </div>
                <div className="mt-1 text-xs text-[var(--scry-warning-text)]">
                  {t("settings.pluginUnverified")}
                </div>
              </div>
              <Button
                id="settings-plugins-manual-repo-install"
                type="button"
                disabled={manualBusy || remoteActionsBlocked.installManual}
                onClick={onInstallManualPlugin}
              >
                {t("settings.pluginInstall")}
              </Button>
            </div>
          ) : null}
        </Panel>
      ) : null}

      {!initialLoading && plugins.length === 0 ? (
        <div className={PANEL_CLASS}>
          <p
            className={`${PANEL_BODY_CLASS} text-sm ${PLUGIN_MUTED_TEXT_CLASS}`}
          >
            {t("settings.pluginsNoPlugins")}
          </p>
        </div>
      ) : !initialLoading ? (
        <>
          <Panel
            title={t("settings.pluginsInstalled")}
            actions={
              <>
                <span
                  id="settings-plugins-runtime-memory-estimate"
                  className={`rounded-full border border-[var(--scry-border3)] bg-[var(--scry-inset)] px-2 py-0.5 text-[11px] font-medium ${PLUGIN_MUTED_TEXT_CLASS}`}
                  title={`${runtimeMemoryBytes} bytes`}
                >
                  {t("settings.pluginRuntimeMemoryEstimate")}:{" "}
                  <span className="text-[var(--scry-ink2)]">
                    {runtimeMemoryLabel}
                  </span>
                </span>
                <PluginFilters
                  officialOnlyId="settings-plugins-installed-official-only"
                  filters={installedFilters}
                  categories={allCategories}
                  onChange={setInstalledFilters}
                />
              </>
            }
            flush
          >
            <PluginTable
              plugins={filteredInstalled}
              mutatingPluginIds={mutatingPluginIds}
              pluginProgress={pluginProgress}
              pluginErrors={pluginErrors}
              showActions="installed"
              onTogglePlugin={onTogglePlugin}
              onInstallPlugin={onInstallPlugin}
              onUninstallPlugin={onUninstallPlugin}
              onUpgradePlugin={onUpgradePlugin}
              installBlocked={remoteActionsBlocked.install}
              upgradeBlocked={remoteActionsBlocked.upgrade}
              emptyMessage={t("settings.pluginsNoInstalled")}
              onOpenItemMenu={itemMenu.open}
            />
          </Panel>

          <Panel
            title={t("settings.pluginsAvailable")}
            actions={
              <PluginFilters
                officialOnlyId="settings-plugins-available-official-only"
                filters={availableFilters}
                categories={allCategories}
                onChange={setAvailableFilters}
              />
            }
            flush
          >
            <PluginTable
              plugins={filteredAvailable}
              mutatingPluginIds={mutatingPluginIds}
              pluginProgress={pluginProgress}
              pluginErrors={pluginErrors}
              showActions="available"
              onTogglePlugin={onTogglePlugin}
              onInstallPlugin={onInstallPlugin}
              onUninstallPlugin={onUninstallPlugin}
              onUpgradePlugin={onUpgradePlugin}
              installBlocked={remoteActionsBlocked.install}
              upgradeBlocked={remoteActionsBlocked.upgrade}
              emptyMessage={t("settings.pluginsNoAvailable")}
              onOpenItemMenu={itemMenu.open}
            />
          </Panel>
        </>
      ) : null}
      {itemMenu.element}
    </div>
  );
}
