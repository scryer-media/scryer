import { LifecycleRulesIcon } from "@/components/common/lifecycle-rules-icon";
import * as React from "react";
import { useRequester } from "@/lib/context/requester-context";
import { useTours } from "@/lib/context/tours-context";
import type { LucideIcon } from "lucide-react";
import type {
  ActivitySection,
  ContentSettingsSection,
  LogsSection,
  SettingsSection,
  SystemSection,
  Translate,
  ViewId,
  WantedSection,
} from "@/components/root/types";
import { useTranslate } from "@/lib/context/translate-context";
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupContent,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarMenuSub,
  SidebarMenuSubButton,
  SidebarMenuSubItem,
  SidebarInset,
  SidebarProvider,
  SidebarTrigger,
  useSidebar,
} from "@/components/ui/sidebar";
import {
  Activity,
  Archive,
  Bell,
  BookOpen,
  CalendarClock,
  Captions,
  Code2,
  ChevronDown,
  Clock,
  Repeat2,
  Database,
  Disc3,
  Download,
  FileText,
  FolderCog,
  FolderInput,
  HardDrive,
  Gauge,
  Heart,
  History,
  Inbox,
  LayoutGrid,
  ListChecks,
  Layers,
  MessagesSquare,
  Palette,
  RefreshCw,
  Network,
  Puzzle,
  Rss,
  Server,
  Settings2,
  ShieldCheck,
  SlidersHorizontal,
  Sparkles,
  SquareTerminal,
  Tag,
  TextSearch,
  Timer,
  Recycle,
  User,
  Users,
} from "lucide-react";
import { useTheme } from "next-themes";
import { Link, useLocation } from "react-router";
import { INDEXER_SETTINGS_TAB_ITEMS } from "@/components/views/settings/indexer-settings-tabs";
import {
  isPosterOverlaysSection,
  POSTER_OVERLAY_TABS,
} from "@/components/views/settings/poster-overlay-tabs";
import {
  buildIndexerSettingsPath,
  buildRulesPath,
  indexerSettingsTabFromPath,
  INDEXER_SETTINGS_TABS,
  RULES_SECTIONS,
  rulesSectionFromPath,
  transcodingSectionFromPath,
} from "@/lib/utils/routing";
import type { RulesSection } from "@/components/root/types";
import { PalettePicker } from "@/components/views/settings/palette-picker";
import { QuickHighlightColorPicker } from "@/components/views/settings/quick-highlight-color-picker";
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from "@/components/ui/popover";
import { Button } from "@/components/ui/button";
import { isStandaloneDisplay } from "@/lib/pwa/standalone-display";
import { publicAssetUrl } from "@/lib/runtime-config";
import { cn } from "@/lib/utils";
import type { PendingImportCounts } from "@/lib/types";
import { pendingImportCountForView } from "@/lib/types";
import { useInstanceFeatures } from "@/lib/context/instance-features-context";
import { useTranscodingAvailable } from "@/lib/hooks/use-transcoding-available";
import {
  isSettingsSectionHidden,
  isViewHidden,
} from "@/lib/subsystems/subsystems";
import { useHiddenSubsystems } from "@/lib/subsystems/use-subsystems";
import { TRANSCODING_TABS } from "@/components/views/settings/transcoding/transcoding-tabs";
import { useUiSettings } from "@/lib/context/ui-settings-context";
// eslint-disable-next-line no-restricted-imports -- the shell passes topNav already filtered by useFacets()
import { isMediaView, MEDIA_VIEW_IDS } from "@/lib/facets/registry";
import type { AuthUser } from "@/lib/hooks/use-auth";
import {
  APP_PERMISSIONS,
  LIBRARY_PERMISSIONS,
  canManageCatalogSettingsPages,
  canManageLibrarySettingsPage,
  hasAnyAppPermission,
  hasAnyLibraryPermission,
  hasAnyPrivilegedLibraryAccess,
} from "@/lib/utils/permissions";
import type { AppPermission, LibraryPermission } from "@/lib/utils/permissions";
import {
  canAccessApiExplorer,
  canAccessDashboard,
  canAccessListsPage,
  canAccessSystemSection,
} from "@/lib/utils/routes";
import { selectorId } from "@/lib/utils/dom-ids";
import { ScrollEdgeFades } from "@/components/views/media-content/catalog-filters-panel";
import { useLongRunningJobCount } from "@/lib/hooks/use-long-running-job-count";

type NavItem = {
  id: ViewId;
  label: string;
  icon: LucideIcon;
};

type TopNavGroupDefinition = {
  id: string;
  /** Without one the items sit directly in the nav, under no section. */
  labelKey?: string;
  label?: string;
  items: TopNavGroupItemDefinition[];
};

type TopNavGroup = {
  id: string;
  label: string | null;
  items: TopNavGroupItem[];
};

/// The kinds of rule listed under the sidebar's Rules entry.
const RULES_SECTION_ITEMS: Record<
  RulesSection,
  { labelKey: string; icon: LucideIcon }
> = {
  scoring: { labelKey: "settings.rulesScoring", icon: SlidersHorizontal },
  lifecycle: { labelKey: "settings.lifecycleRules", icon: LifecycleRulesIcon },
  request: { labelKey: "settings.requestRules", icon: Inbox },
};

type TopNavGroupItemDefinition =
  | { kind: "view"; id: ViewId }
  | { kind: "apiExplorer"; icon: LucideIcon }
  | { kind: "requests"; icon: LucideIcon }
  | { kind: "logs"; id: LogsSection; labelKey: string; icon: LucideIcon }
  | { kind: "system"; id: SystemSection; labelKey: string; icon: LucideIcon }
  | {
      kind: "settings";
      id: SettingsSection;
      labelKey?: string;
      icon: LucideIcon;
    };

/// Whether a sidebar settings entry owns the section currently open. Rules is
/// one entry over two sections, so it stays lit while either kind of rule is
/// open; every other entry is the section it names.
function isSettingsNavEntryActive(
  entryId: SettingsSection,
  settingsSection: SettingsSection,
): boolean {
  if (entryId === "rules") {
    return (
      settingsSection === "rules" ||
      settingsSection === "lifecycleRules" ||
      settingsSection === "requestRules"
    );
  }
  if (entryId === "posterOverlays") {
    return isPosterOverlaysSection(settingsSection);
  }
  return entryId === settingsSection;
}

type TopNavGroupItem =
  | (NavItem & { kind: "view" })
  | {
      kind: "apiExplorer";
      id: "api-explorer";
      label: string;
      icon: LucideIcon;
    }
  | {
      kind: "requests";
      id: "requests";
      label: string;
      icon: LucideIcon;
    }
  | {
      kind: "logs";
      id: LogsSection;
      label: string;
      icon: LucideIcon;
    }
  | {
      kind: "system";
      id: SystemSection;
      label: string;
      icon: LucideIcon;
    }
  | {
      kind: "settings";
      id: SettingsSection;
      label: string;
      icon: LucideIcon;
    };

type HeaderWithMobileNavigationProps = {
  mobileNavigation?: React.ReactNode;
};

const MEDIA_NAV_VIEW_IDS = MEDIA_VIEW_IDS as ViewId[];

const TOP_NAV_GROUPS: TopNavGroupDefinition[] = [
  {
    id: "dashboard",
    items: [{ kind: "view", id: "dashboard" }],
  },
  {
    id: "catalogs",
    labelKey: "nav.group.catalogs",
    items: MEDIA_NAV_VIEW_IDS.map((id) => ({ kind: "view", id })),
  },
  {
    id: "discover",
    labelKey: "nav.group.discover",
    items: [
      { kind: "view", id: "discovery" },
      { kind: "requests", icon: Inbox },
    ],
  },
  {
    id: "automation",
    labelKey: "nav.group.automation",
    items: [
      { kind: "view", id: "wanted" },
      { kind: "view", id: "calendar" },
      { kind: "view", id: "lists" },
      { kind: "view", id: "activity" },
      { kind: "settings", id: "subtitles", icon: Captions },
      // Scoring, lifecycle and request rules share this entry; while one is
      // open, the three kinds are listed under it.
      {
        kind: "settings",
        id: "rules",
        labelKey: "nav.rules",
        icon: SlidersHorizontal,
      },
      { kind: "settings", id: "post-processing", icon: FolderCog },
      { kind: "settings", id: "transcoding", icon: Repeat2 },
    ],
  },
  {
    id: "integrations",
    labelKey: "nav.group.integrations",
    items: [
      { kind: "settings", id: "indexers", icon: Database },
      { kind: "settings", id: "downloadClients", icon: Download },
      { kind: "settings", id: "proxies", icon: Network },
      { kind: "settings", id: "mediaServers", icon: Server },
      { kind: "settings", id: "posterOverlays", icon: Layers },
      { kind: "settings", id: "notifications", icon: Bell },
    ],
  },
  {
    id: "system",
    labelKey: "nav.group.system",
    items: [
      {
        kind: "settings",
        id: "users",
        labelKey: "nav.users",
        icon: Users,
      },
      {
        kind: "settings",
        id: "security",
        labelKey: "nav.securityAccess",
        icon: ShieldCheck,
      },
      { kind: "view", id: "system" },
      { kind: "apiExplorer", icon: Code2 },
      { kind: "system", id: "jobs", labelKey: "system.jobsTitle", icon: Timer },
      {
        kind: "system",
        id: "recycleBin",
        labelKey: "settings.recycleBin",
        icon: Recycle,
      },
      { kind: "settings", id: "backups", icon: Archive },
      { kind: "view", id: "settings" },
    ],
  },
  {
    id: "logs",
    labelKey: "nav.logs",
    items: [
      { kind: "logs", id: "logs", labelKey: "nav.serviceLogs", icon: FileText },
      {
        kind: "logs",
        id: "audit",
        labelKey: "nav.auditLogs",
        icon: TextSearch,
      },
    ],
  },
];

const PROMOTED_SETTINGS_SHORTCUT_IDS = new Set<SettingsSection>(
  TOP_NAV_GROUPS.flatMap((group) =>
    group.items.flatMap((item) => (item.kind === "settings" ? [item.id] : [])),
  ),
);

/// Whether a promoted shortcut already owns the open section, which is what
/// keeps the Settings entry dark. Ownership runs through the same predicate the
/// shortcuts light themselves with, so an entry standing in for more than one
/// section covers all of them here too.
function promotedSettingsEntry(
  settingsSection: SettingsSection,
): SettingsSection | null {
  for (const entryId of PROMOTED_SETTINGS_SHORTCUT_IDS) {
    if (isSettingsNavEntryActive(entryId, settingsSection)) {
      return entryId;
    }
  }
  return null;
}

function isPromotedSettingsSection(settingsSection: SettingsSection): boolean {
  return promotedSettingsEntry(settingsSection) !== null;
}
const DEFAULT_SETTINGS_SECTION_ORDER: SettingsSection[] = [
  "general",
  "profile",
  "qualityProfiles",
  "delayProfiles",
  "titleTags",
  "plugins",
  "scripts",
  "listProviderApps",
];

type RootSidebarProps = {
  topNav: NavItem[];
  /** The page being shown, or null when the address matches no page. */
  view: ViewId | null;
  settingsSection: SettingsSection;
  contentSettingsSection: ContentSettingsSection;
  systemSection: SystemSection;
  logsSection: LogsSection;
  activitySection: ActivitySection;
  wantedSection: WantedSection;
  user: AuthUser;
  /** The member's own lists are not allowed, so Lists offers them nothing. */
  personalListsRefused?: boolean;
  pendingImportCounts: PendingImportCounts | null;
  pendingMediaRequestCounts: PendingImportCounts | null;
  manualImportRequiredCount: number;
  manualImportCountKnown?: boolean;
  manualImportCountStale?: boolean;
  pluginUpdateCount: number;
  pluginBlockedCount: number;
  /** Discs in drives, ready to import. */
  opticalDiscsWaitingCount: number;
  header?: React.ReactNode;
  children?: React.ReactNode;
  onNavigate: (
    nextView: ViewId,
    nextSettingsSection?: SettingsSection,
    nextContentSection?: ContentSettingsSection,
    nextSystemSection?: SystemSection,
    nextWantedSection?: WantedSection,
    nextActivitySection?: ActivitySection,
    nextLogsSection?: LogsSection,
  ) => void;
};

const settingsEntries: Array<{
  id: SettingsSection;
  label: (t: Translate) => string;
  icon?: LucideIcon;
  requiredAnyAppPermission?: AppPermission[];
  requiredAnyLibraryPermission?: LibraryPermission[];
}> = [
  {
    id: "profile",
    label: (t) => t("settings.profile"),
    icon: User,
  },
  {
    id: "general",
    label: (t) => t("settings.general"),
    icon: Settings2,
    requiredAnyAppPermission: [APP_PERMISSIONS.manageSystemSettings],
  },
  {
    id: "backups",
    label: (t) => t("settings.backups"),
    requiredAnyAppPermission: [APP_PERMISSIONS.manageSystemSettings],
  },
  {
    id: "security",
    label: (t) => t("nav.securityAccess"),
    icon: ShieldCheck,
    requiredAnyAppPermission: [APP_PERMISSIONS.manageUsers],
  },
  {
    id: "users",
    label: (t) => t("settings.users"),
    requiredAnyAppPermission: [
      APP_PERMISSIONS.manageUsers,
      APP_PERMISSIONS.managePermissions,
    ],
  },
  {
    id: "mediaServers",
    label: (t) => t("settings.mediaServers"),
    requiredAnyAppPermission: [APP_PERMISSIONS.manageSystemSettings],
  },
  {
    id: "qualityProfiles",
    label: (t) => t("settings.qualityProfiles"),
    icon: SlidersHorizontal,
    requiredAnyAppPermission: [APP_PERMISSIONS.manageCatalogSettings],
  },
  {
    id: "delayProfiles",
    label: (t) => t("settings.delayProfiles"),
    icon: Timer,
    requiredAnyAppPermission: [APP_PERMISSIONS.manageCatalogSettings],
  },
  {
    id: "titleTags",
    label: (t) => t("settings.titleTags"),
    icon: Tag,
    requiredAnyAppPermission: [APP_PERMISSIONS.manageCatalogSettings],
  },
  {
    id: "downloadClients",
    label: (t) => t("settings.downloadClients"),
    requiredAnyAppPermission: [APP_PERMISSIONS.manageSystemSettings],
  },
  {
    id: "acquisition",
    label: (t) => t("settings.acquisition"),
    icon: Rss,
    requiredAnyAppPermission: [APP_PERMISSIONS.manageSystemSettings],
  },
  {
    id: "indexers",
    label: (t) => t("settings.indexers"),
    requiredAnyAppPermission: [APP_PERMISSIONS.manageSystemSettings],
  },
  {
    id: "proxies",
    label: (t) => t("settings.proxies"),
    icon: Network,
    requiredAnyAppPermission: [APP_PERMISSIONS.manageSystemSettings],
  },
  {
    id: "rules",
    label: (t) => t("settings.rules"),
    requiredAnyAppPermission: [APP_PERMISSIONS.manageCatalogSettings],
  },
  {
    id: "requestRules",
    label: (t) => t("settings.requestRules"),
    icon: Inbox,
    requiredAnyAppPermission: [APP_PERMISSIONS.manageCatalogSettings],
  },
  {
    id: "lifecycleRules",
    label: (t) => t("settings.lifecycleRules"),
    icon: LifecycleRulesIcon,
    requiredAnyAppPermission: [APP_PERMISSIONS.manageSystemSettings],
  },
  {
    id: "plugins",
    label: (t) => t("settings.plugins"),
    icon: Puzzle,
    requiredAnyAppPermission: [APP_PERMISSIONS.manageSystemSettings],
  },
  {
    id: "scripts",
    label: (t) => t("settings.scripts"),
    icon: SquareTerminal,
    requiredAnyAppPermission: [APP_PERMISSIONS.manageSystemSettings],
  },
  {
    id: "notifications",
    label: (t) => t("settings.notifications"),
    requiredAnyAppPermission: [APP_PERMISSIONS.manageSystemSettings],
  },
  {
    id: "post-processing",
    label: (t) => t("settings.postProcessing"),
    requiredAnyAppPermission: [APP_PERMISSIONS.manageCatalogSettings],
  },
  {
    id: "subtitles",
    label: (t) => t("settings.subtitles"),
    icon: Captions,
    requiredAnyAppPermission: [APP_PERMISSIONS.manageCatalogSettings],
  },
  {
    id: "transcoding",
    label: (t) => t("transcoding.title"),
    icon: Repeat2,
    requiredAnyAppPermission: [APP_PERMISSIONS.manageCatalogSettings],
  },
  {
    id: "posterOverlays",
    label: (t) => t("settings.overlays.title"),
    icon: Layers,
    requiredAnyAppPermission: [APP_PERMISSIONS.manageCatalogSettings],
  },
  {
    id: "posterOverlayCollections",
    label: (t) => t("settings.overlays.navCollections"),
    icon: Layers,
    requiredAnyAppPermission: [APP_PERMISSIONS.manageCatalogSettings],
  },
  {
    id: "posterOverlaySync",
    label: (t) => t("settings.overlays.navSync"),
    icon: Layers,
    requiredAnyAppPermission: [APP_PERMISSIONS.manageCatalogSettings],
  },
];

const SETTINGS_NAV_GROUPS: Array<{
  id: string;
  labelKey: string;
  itemIds: SettingsSection[];
}> = [
  {
    id: "settings",
    labelKey: "nav.settings",
    itemIds: [
      "profile",
      "general",
      "acquisition",
      "qualityProfiles",
      "delayProfiles",
      "titleTags",
      "plugins",
      "scripts",
      "listProviderApps",
    ],
  },
];

const MEDIA_SETTINGS_SUB_PAGES: Array<{
  id: ContentSettingsSection;
  labelKey: string;
}> = [
  { id: "library", labelKey: "nav.library" },
  { id: "general", labelKey: "facetSettings.general" },
  { id: "quality", labelKey: "facetSettings.quality" },
  { id: "renaming", labelKey: "facetSettings.renaming" },
  { id: "routing", labelKey: "facetSettings.routing" },
];

const SYSTEM_SUB_PAGES: Array<{
  id: SystemSection;
  labelKey: string;
  icon: LucideIcon;
}> = [{ id: "overview", labelKey: "system.title", icon: Gauge }];

const LOGS_SUB_PAGES: Array<{ id: LogsSection; labelKey: string }> = [
  { id: "logs", labelKey: "nav.serviceLogs" },
  { id: "audit", labelKey: "nav.auditLogs" },
];

const ACTIVITY_SUB_PAGES: Array<{
  id: ActivitySection;
  labelKey: string;
  icon: LucideIcon;
}> = [
  { id: "import", labelKey: "activity.import", icon: FolderInput },
  { id: "activity", labelKey: "activity.activity", icon: Activity },
  { id: "history", labelKey: "activity.history", icon: History },
  { id: "optical", labelKey: "activity.optical", icon: Disc3 },
];

const WANTED_SUB_PAGES: Array<{
  id: WantedSection;
  labelKey: string;
  icon: LucideIcon;
}> = [
  { id: "wanted", labelKey: "wanted.tabWanted", icon: ListChecks },
  { id: "waiting", labelKey: "wanted.tabWaiting", icon: CalendarClock },
  { id: "cutoff", labelKey: "wanted.tabCutoff", icon: Gauge },
  { id: "pending", labelKey: "wanted.tabPending", icon: Clock },
  { id: "subtitles", labelKey: "wanted.tabSubtitles", icon: Captions },
];

const SIDEBAR_COLLAPSED_GROUPS_STORAGE_KEY = "scryer:sidebar-collapsed-groups";

function readCollapsedTopNavGroups(): ReadonlySet<string> {
  if (typeof window === "undefined") {
    return new Set();
  }

  try {
    const storedValue = window.localStorage.getItem(
      SIDEBAR_COLLAPSED_GROUPS_STORAGE_KEY,
    );
    const parsedValue: unknown = storedValue ? JSON.parse(storedValue) : [];
    return new Set(
      Array.isArray(parsedValue)
        ? parsedValue.filter(
            (value): value is string => typeof value === "string",
          )
        : [],
    );
  } catch {
    return new Set();
  }
}

function persistCollapsedTopNavGroups(groups: ReadonlySet<string>) {
  if (typeof window === "undefined") {
    return;
  }

  try {
    window.localStorage.setItem(
      SIDEBAR_COLLAPSED_GROUPS_STORAGE_KEY,
      JSON.stringify([...groups]),
    );
  } catch {
    // Local storage can be unavailable in private browsing contexts.
  }
}

const LEAF_NAV_BADGE_BASE_CLASS =
  "ml-auto inline-flex h-4 min-w-4 items-center justify-center rounded-md px-1 text-[10px] font-medium leading-none tabular-nums";

const TOP_NAV_BUTTON_CLASS =
  "h-9 rounded-[10px] px-2.5 text-[13px] font-medium transition-colors hover:!bg-[var(--scry-hover)] hover:text-sidebar-accent-foreground data-[active=true]:bg-[linear-gradient(90deg,rgba(var(--scry-accent-rgb),0.30),rgba(var(--scry-accent-rgb),0.10))] data-[active=true]:font-semibold data-[active=true]:text-foreground data-[active=true]:shadow-[inset_2px_0_0_rgb(var(--scry-accent-rgb))] data-[active=true]:hover:!bg-[linear-gradient(90deg,rgba(var(--scry-accent-rgb),0.30),rgba(var(--scry-accent-rgb),0.10))] data-[active=true]:[&>svg]:text-primary";

const SUB_NAV_BUTTON_CLASS =
  "min-h-[30px] rounded-[8px] px-[11px] text-[12.5px] font-medium !text-[var(--scry-muted)] transition-colors hover:!bg-[var(--scry-hover)] hover:!text-[var(--scry-body)] data-[active=true]:!bg-[var(--scry-hover)] data-[active=true]:!bg-none data-[active=true]:font-semibold data-[active=true]:!text-[var(--scry-text2)]";

const SUB_NAV_MENU_CLASS =
  "mx-0 mb-0.5 ml-[17px] mt-0.5 gap-0.5 border-[var(--scry-border2)] px-0 py-0 pl-[11px]";

// Badges sit at the end of the row's flex layout, so they centre with it.
const TOP_NAV_BADGE_GROUP_CLASS =
  "ml-auto flex shrink-0 items-center gap-1 select-none group-data-[collapsible=icon]:hidden";

const TOP_NAV_BADGE_BASE_CLASS =
  "inline-flex h-5 min-w-5 items-center justify-center rounded-md px-1 text-xs font-medium tabular-nums";

type NavBadgeTone = "cta" | "danger" | "warning" | "request";

function navBadgeToneClass(tone: NavBadgeTone) {
  switch (tone) {
    case "danger":
      return "bg-[var(--scry-danger-solid)] text-[var(--scry-danger-on-solid)]";
    case "warning":
      return "bg-[var(--scry-warning-solid)] text-[var(--scry-warning-on-solid)] peer-hover/menu-button:text-[var(--scry-warning-on-solid)] peer-data-[active=true]/menu-button:text-[var(--scry-warning-on-solid)]";
    case "request":
      return "bg-primary text-primary-foreground";
    case "cta":
    default:
      return "bg-primary text-primary-foreground";
  }
}

function TopNavBadge({
  tone = "cta",
  label,
  children,
}: {
  tone?: NavBadgeTone;
  label?: string;
  children: React.ReactNode;
}) {
  return (
    <span className={TOP_NAV_BADGE_GROUP_CLASS}>
      <span
        className={cn(TOP_NAV_BADGE_BASE_CLASS, navBadgeToneClass(tone))}
        title={label}
        aria-label={label}
      >
        {children}
      </span>
    </span>
  );
}

/** Activity's badges: running jobs, then imports needing attention. */
function ActivityNavBadges({
  jobCount,
  jobLabel,
  importBadge,
}: {
  jobCount: number;
  jobLabel: string;
  importBadge: { text: string; label?: string } | null;
}) {
  if (jobCount <= 0 && !importBadge) {
    return null;
  }
  return (
    <span className={TOP_NAV_BADGE_GROUP_CLASS}>
      {jobCount > 0 ? (
        <span
          id="root-sidebar-activity-running-jobs"
          className={cn(TOP_NAV_BADGE_BASE_CLASS, navBadgeToneClass("cta"))}
          title={jobLabel}
          aria-label={jobLabel}
        >
          {jobCount}
        </span>
      ) : null}
      {importBadge ? (
        <span
          className={cn(TOP_NAV_BADGE_BASE_CLASS, navBadgeToneClass("cta"))}
          title={importBadge.label}
          aria-label={importBadge.label}
        >
          {importBadge.text}
        </span>
      ) : null}
    </span>
  );
}

function FacetNavBadges({ importCount }: { importCount: number }) {
  if (importCount <= 0) {
    return null;
  }

  return <TopNavBadge>{importCount}</TopNavBadge>;
}

function LeafNavBadge({
  count,
  tone = "cta",
  label,
}: {
  count: number;
  tone?: NavBadgeTone;
  label?: string;
}) {
  return (
    <span
      className={cn(LEAF_NAV_BADGE_BASE_CLASS, navBadgeToneClass(tone))}
      title={label}
      aria-label={label}
    >
      {count}
    </span>
  );
}

function isSettingsSubPage(section: ContentSettingsSection): boolean {
  return (
    section === "library" ||
    section === "general" ||
    section === "quality" ||
    section === "renaming" ||
    section === "routing"
  );
}

function getMediaOverviewLabel(_viewId: ViewId, t: Translate): string {
  return t("nav.catalog");
}

function getMediaSettingsLabel(_viewId: ViewId, t: Translate): string {
  return t("nav.settings");
}

type RequesterNavItem = {
  id: ViewId;
  settingsSection?: SettingsSection;
  label: string;
  icon: LucideIcon;
};

function RootSidebarContent({
  topNav,
  view,
  settingsSection,
  contentSettingsSection,
  systemSection,
  logsSection,
  activitySection,
  wantedSection,
  user,
  personalListsRefused = false,
  pendingImportCounts,
  pendingMediaRequestCounts,
  manualImportRequiredCount,
  manualImportCountKnown = true,
  manualImportCountStale = false,
  pluginUpdateCount,
  pluginBlockedCount,
  opticalDiscsWaitingCount,
  header,
  children,
  onNavigate,
}: RootSidebarProps) {
  const t = useTranslate();
  const navScrollRef = React.useRef<HTMLDivElement>(null);
  const { apiExplorerEnabled } = useInstanceFeatures();
  const transcodingAvailable = useTranscodingAvailable();
  const hiddenSubsystems = useHiddenSubsystems();
  const { isMobile, setOpenMobile } = useSidebar();
  const { resolvedTheme } = useTheme();
  const { uiSettings } = useUiSettings();
  const [themeMounted, setThemeMounted] = React.useState(false);
  const [socialMenuOpen, setSocialMenuOpen] = React.useState(false);
  const socialTriggerRef = React.useRef<HTMLButtonElement>(null);
  const socialContentRef = React.useRef<HTMLDivElement>(null);
  const socialOpenedByPointerRef = React.useRef(false);
  const handleSocialPointerLeave = (event: React.PointerEvent) => {
    const next = event.relatedTarget;
    if (
      next instanceof Node &&
      (socialTriggerRef.current?.contains(next) ||
        socialContentRef.current?.contains(next))
    )
      return;
    setSocialMenuOpen(false);
  };
  const brandLogoUrl =
    themeMounted && resolvedTheme === "light"
      ? publicAssetUrl("scryer-lockup-dark.webp")
      : publicAssetUrl("scryer-lockup-light.webp");
  const { activeTourId } = useTours();
  const { requestOnly, pendingCount: ownPendingRequestCount } = useRequester();
  const [collapsedTopNavGroups, setCollapsedTopNavGroups] = React.useState<
    ReadonlySet<string>
  >(readCollapsedTopNavGroups);
  React.useEffect(() => setThemeMounted(true), []);
  // A tour points at entries in any section, so it opens the ones the viewer
  // had collapsed, and they stay open once it ends.
  if (activeTourId !== null && collapsedTopNavGroups.size > 0) {
    setCollapsedTopNavGroups(new Set());
  }
  React.useEffect(() => {
    if (activeTourId !== null) persistCollapsedTopNavGroups(new Set());
  }, [activeTourId]);
  // A tour walks from entry to entry. The submenus it opens on the way stay
  // open until it ends, so nothing in the menu folds away as it moves on.
  const [tourSubnavs, setTourSubnavs] = React.useState<ReadonlySet<string>>(
    () => new Set(),
  );
  const promotedEntry =
    view === "settings" ? promotedSettingsEntry(settingsSection) : null;
  const openSubnav = promotedEntry ? `settings/${promotedEntry}` : view;
  if (activeTourId === null) {
    if (tourSubnavs.size > 0) setTourSubnavs(new Set());
  } else if (openSubnav !== null && !tourSubnavs.has(openSubnav)) {
    setTourSubnavs(new Set([...tourSubnavs, openSubnav]));
  }
  const isPromotedSubnavOpen = (entryId: SettingsSection) =>
    promotedEntry === entryId || tourSubnavs.has(`settings/${entryId}`);
  const toggleTopNavGroup = React.useCallback((groupId: string) => {
    setCollapsedTopNavGroups((previous) => {
      const next = new Set(previous);
      if (next.has(groupId)) {
        next.delete(groupId);
      } else {
        next.add(groupId);
      }
      persistCollapsedTopNavGroups(next);
      return next;
    });
  }, []);
  const canManageSystemSettings = hasAnyAppPermission(user, [
    APP_PERMISSIONS.manageSystemSettings,
  ]);
  // A facet's settings pages follow what their saves need on the server.
  const canManageConfig = canManageCatalogSettingsPages(user);
  const canManageLibrarySettings = canManageLibrarySettingsPage(user);
  const canViewCatalog = hasAnyLibraryPermission(
    user,
    LIBRARY_PERMISSIONS.view,
  );
  const canManageLists = hasAnyAppPermission(user, [
    APP_PERMISSIONS.manageLists,
  ]);
  const canManageTitle = hasAnyLibraryPermission(
    user,
    LIBRARY_PERMISSIONS.manageTitles,
  );
  const canRequestMedia = hasAnyLibraryPermission(
    user,
    LIBRARY_PERMISSIONS.request,
  );
  const canResolveImports = hasAnyLibraryPermission(
    user,
    LIBRARY_PERMISSIONS.resolveImports,
  );
  const canAccessFacetImport = canResolveImports;
  // Download activity, history and wanted state are privileged; a caller who
  // can only view libraries or resolve imports does not get those pages.
  const canViewLibraryInternals = hasAnyPrivilegedLibraryAccess(user);
  const visibleMediaSettingsSubPages = React.useMemo(
    () =>
      canManageConfig
        ? MEDIA_SETTINGS_SUB_PAGES
        : canManageLibrarySettings
          ? MEDIA_SETTINGS_SUB_PAGES.filter(
              (subPage) => subPage.id === "library",
            )
          : [],
    [canManageConfig, canManageLibrarySettings],
  );
  const canAccessMediaSettings = visibleMediaSettingsSubPages.length > 0;

  const visibleSettingsEntries = React.useMemo(
    () =>
      settingsEntries.filter(
        (entry) =>
          (entry.id !== "transcoding" || transcodingAvailable) &&
          !isSettingsSectionHidden(entry.id, hiddenSubsystems) &&
          (!entry.requiredAnyAppPermission ||
            hasAnyAppPermission(user, entry.requiredAnyAppPermission) ||
            entry.requiredAnyLibraryPermission?.some((permission) =>
              hasAnyLibraryPermission(user, permission),
            )),
      ),
    [user, transcodingAvailable, hiddenSubsystems],
  );
  const groupedSettingsEntries = React.useMemo(() => {
    const entriesById = new Map(
      visibleSettingsEntries.map((entry) => [entry.id, entry]),
    );
    return SETTINGS_NAV_GROUPS.map((group) => ({
      ...group,
      entries: group.itemIds.flatMap((id) => {
        const entry = entriesById.get(id);
        return entry ? [entry] : [];
      }),
    })).filter((group) => group.entries.length > 0);
  }, [visibleSettingsEntries]);
  const canAccessMediaTopNav =
    canViewCatalog || canResolveImports || canManageLibrarySettings;
  const defaultMediaContentSection: ContentSettingsSection = canViewCatalog
    ? "overview"
    : canResolveImports
      ? "import"
      : "library";
  const visibleTopNav = React.useMemo(
    () =>
      topNav.filter(
        (item) =>
          !isViewHidden(item.id, hiddenSubsystems) &&
          (!MEDIA_NAV_VIEW_IDS.includes(item.id) || canAccessMediaTopNav) &&
          (item.id !== "calendar" || canViewCatalog) &&
          (item.id !== "lists" ||
            canAccessListsPage(
              canViewCatalog ||
                hasAnyLibraryPermission(user, LIBRARY_PERMISSIONS.request) ||
                canManageTitle,
              canManageLists || canManageSystemSettings,
              personalListsRefused,
            )) &&
          (item.id !== "wanted" || canViewLibraryInternals) &&
          (item.id !== "dashboard" ||
            canAccessDashboard(canManageSystemSettings)) &&
          (item.id !== "system" || canManageSystemSettings) &&
          (item.id !== "activity" || canResolveImports || canManageTitle),
      ),
    [
      canAccessMediaTopNav,
      canViewLibraryInternals,
      canManageLists,
      canManageSystemSettings,
      canManageTitle,
      canResolveImports,
      canViewCatalog,
      hiddenSubsystems,
      personalListsRefused,
      topNav,
      user,
    ],
  );
  // A request-only user gets one flat list: no groups, nothing to collapse.
  const requesterNav: RequesterNavItem[] = [
    {
      id: "discovery",
      label: t("nav.group.discover"),
      icon: Sparkles,
    },
    { id: "requests", label: t("requests.myTitle"), icon: Inbox },
    {
      id: "settings",
      settingsSection: "profile",
      label: t("settings.profile"),
      icon: User,
    },
  ];
  const groupedTopNav = React.useMemo<TopNavGroup[]>(() => {
    const itemsById = new Map(visibleTopNav.map((item) => [item.id, item]));
    const settingsEntriesById = new Map(
      visibleSettingsEntries.map((entry) => [entry.id, entry]),
    );
    const groupedIds = new Set<ViewId>();
    const groups = TOP_NAV_GROUPS.map((group) => {
      const items = group.items.flatMap<TopNavGroupItem>((definition) => {
        if (definition.kind === "settings") {
          const entry = settingsEntriesById.get(definition.id);
          if (!entry) {
            return [];
          }
          return [
            {
              kind: "settings",
              id: definition.id,
              label: definition.labelKey
                ? t(definition.labelKey)
                : entry.label(t),
              icon: definition.icon,
            },
          ];
        }
        if (definition.kind === "apiExplorer") {
          if (
            !canAccessApiExplorer(canManageSystemSettings, apiExplorerEnabled)
          ) {
            return [];
          }
          return [
            {
              kind: "apiExplorer",
              id: "api-explorer",
              label: "API",
              icon: definition.icon,
            },
          ];
        }
        if (definition.kind === "requests") {
          if (!canManageTitle && !canRequestMedia) {
            return [];
          }
          return [
            {
              kind: "requests",
              id: "requests",
              label: t("nav.requests"),
              icon: definition.icon,
            },
          ];
        }
        if (definition.kind === "logs") {
          if (!canManageSystemSettings) {
            return [];
          }
          return [
            {
              kind: "logs",
              id: definition.id,
              label: t(definition.labelKey),
              icon: definition.icon,
            },
          ];
        }
        if (definition.kind === "system") {
          const canAccess = canAccessSystemSection(
            definition.id,
            canManageSystemSettings,
            canManageTitle,
          );
          if (!canAccess) {
            return [];
          }
          return [
            {
              kind: "system",
              id: definition.id,
              label: t(definition.labelKey),
              icon: definition.icon,
            },
          ];
        }

        const item = itemsById.get(definition.id);
        if (!item) {
          return [];
        }
        groupedIds.add(definition.id);
        return [{ kind: "view", ...item }];
      });
      const label = group.label ?? (group.labelKey ? t(group.labelKey) : null);
      return { id: group.id, label, items };
    }).filter((group) => group.items.length > 0);
    const ungroupedItems = visibleTopNav
      .filter((item) => !groupedIds.has(item.id))
      .map<TopNavGroupItem>((item) => ({ kind: "view", ...item }));

    return ungroupedItems.length > 0
      ? [
          ...groups,
          { id: "more", label: t("nav.group.more"), items: ungroupedItems },
        ]
      : groups;
  }, [
    apiExplorerEnabled,
    canManageSystemSettings,
    canManageTitle,
    canRequestMedia,
    t,
    visibleSettingsEntries,
    visibleTopNav,
  ]);
  const defaultSettingsSectionForTopNav = React.useMemo<SettingsSection>(() => {
    const visibleIds = new Set(visibleSettingsEntries.map((entry) => entry.id));
    return (
      DEFAULT_SETTINGS_SECTION_ORDER.find((section) =>
        visibleIds.has(section),
      ) ??
      visibleSettingsEntries[0]?.id ??
      "profile"
    );
  }, [visibleSettingsEntries]);

  const pendingImportCountForNavView = React.useCallback(
    (viewId: ViewId) => pendingImportCountForView(pendingImportCounts, viewId),
    [pendingImportCounts],
  );
  const pendingMediaRequestCountForNavView = React.useCallback(
    (viewId: ViewId) =>
      pendingImportCountForView(pendingMediaRequestCounts, viewId),
    [pendingMediaRequestCounts],
  );
  const pendingMediaRequestCount = MEDIA_NAV_VIEW_IDS.reduce(
    (total, viewId) => total + pendingMediaRequestCountForNavView(viewId),
    0,
  );
  const isRequestsSection = view === "requests";
  const activityImportBadgeCount = Math.max(0, manualImportRequiredCount);
  const hasActivityImportBadge =
    !manualImportCountKnown ||
    manualImportCountStale ||
    activityImportBadgeCount > 0;
  const activityImportBadgeLabel = !manualImportCountKnown
    ? t("activity.countUnknown")
    : manualImportCountStale
      ? t("activity.countStale")
      : undefined;
  const activityImportBadgeText = !manualImportCountKnown
    ? "…"
    : `${activityImportBadgeCount}${manualImportCountStale ? "*" : ""}`;
  const longRunningJobCount = useLongRunningJobCount();
  const activityNavBadges = (
    <ActivityNavBadges
      jobCount={longRunningJobCount}
      jobLabel={t("activity.runningJobs", { count: longRunningJobCount })}
      importBadge={
        hasActivityImportBadge
          ? { text: activityImportBadgeText, label: activityImportBadgeLabel }
          : null
      }
    />
  );
  const visibleActivitySubPages = React.useMemo(
    () =>
      canViewLibraryInternals
        ? ACTIVITY_SUB_PAGES
        : ACTIVITY_SUB_PAGES.filter(
            (entry) =>
              entry.id === "import" ||
              (entry.id === "optical" && canResolveImports),
          ),
    [canResolveImports, canViewLibraryInternals],
  );
  const hasVisibleActivitySubnav = React.useMemo(
    () => visibleActivitySubPages.some((entry) => entry.id !== "activity"),
    [visibleActivitySubPages],
  );
  const visibleWantedSubPages = React.useMemo(
    () =>
      hiddenSubsystems.has("SUBTITLES")
        ? WANTED_SUB_PAGES.filter((entry) => entry.id !== "subtitles")
        : WANTED_SUB_PAGES,
    [hiddenSubsystems],
  );

  const { pathname } = useLocation();
  const activeIndexerSettingsTab = indexerSettingsTabFromPath(pathname);
  const activeRulesSection = rulesSectionFromPath(pathname);
  const activeTranscodingSection = transcodingSectionFromPath(pathname);
  const handleNavigate = React.useCallback(
    (
      event: React.MouseEvent,
      nextView: ViewId,
      nextSettingsSection?: SettingsSection,
      nextContentSection?: ContentSettingsSection,
      nextSystemSection?: SystemSection,
      nextWantedSection?: WantedSection,
      nextActivitySection?: ActivitySection,
      nextLogsSection?: LogsSection,
    ) => {
      event.preventDefault();
      onNavigate(
        nextView,
        nextSettingsSection,
        nextContentSection,
        nextSystemSection,
        nextWantedSection,
        nextActivitySection,
        nextLogsSection,
      );
      if (isMobile) {
        setOpenMobile(false);
      }
    },
    [isMobile, onNavigate, setOpenMobile],
  );

  const currentTopLevelLabel = React.useMemo(() => {
    if (isRequestsSection) {
      return t("nav.requests");
    }
    if (view === "logs") {
      return t("nav.logs");
    }

    return (
      visibleTopNav.find((item) => item.id === view)?.label ??
      topNav.find((item) => item.id === view)?.label ??
      t("nav.library")
    );
  }, [isRequestsSection, topNav, t, view, visibleTopNav]);

  const currentSubsectionLabel = React.useMemo(() => {
    if (view === "settings") {
      return (
        visibleSettingsEntries
          .find((entry) => entry.id === settingsSection)
          ?.label(t) ?? null
      );
    }

    if (view === "movies" || view === "series" || view === "anime") {
      if (contentSettingsSection === "overview") {
        return getMediaOverviewLabel(view, t);
      }

      if (contentSettingsSection === "files") {
        return t("title.files");
      }

      if (contentSettingsSection === "import") {
        return canAccessFacetImport
          ? t("nav.import")
          : getMediaOverviewLabel(view, t);
      }

      if (isSettingsSubPage(contentSettingsSection)) {
        if (!canAccessMediaSettings) {
          return getMediaOverviewLabel(view, t);
        }
        const mediaSettingsLabel = visibleMediaSettingsSubPages.find(
          (subPage) => subPage.id === contentSettingsSection,
        )?.labelKey;
        return mediaSettingsLabel
          ? t(mediaSettingsLabel)
          : getMediaOverviewLabel(view, t);
      }
    }

    if (view === "system") {
      return SYSTEM_SUB_PAGES.find((entry) => entry.id === systemSection)
        ?.labelKey
        ? t(
            SYSTEM_SUB_PAGES.find((entry) => entry.id === systemSection)!
              .labelKey,
          )
        : null;
    }

    if (view === "logs") {
      return LOGS_SUB_PAGES.find((entry) => entry.id === logsSection)?.labelKey
        ? t(LOGS_SUB_PAGES.find((entry) => entry.id === logsSection)!.labelKey)
        : null;
    }

    if (view === "activity") {
      return visibleActivitySubPages.find(
        (entry) => entry.id === activitySection,
      )?.labelKey
        ? t(
            visibleActivitySubPages.find(
              (entry) => entry.id === activitySection,
            )!.labelKey,
          )
        : null;
    }

    if (view === "wanted") {
      return visibleWantedSubPages.find((entry) => entry.id === wantedSection)
        ?.labelKey
        ? t(
            visibleWantedSubPages.find((entry) => entry.id === wantedSection)!
              .labelKey,
          )
        : null;
    }

    return null;
  }, [
    contentSettingsSection,
    settingsSection,
    systemSection,
    logsSection,
    activitySection,
    t,
    view,
    canAccessFacetImport,
    canAccessMediaSettings,
    visibleMediaSettingsSubPages,
    visibleActivitySubPages,
    visibleSettingsEntries,
    visibleWantedSubPages,
    wantedSection,
  ]);

  const mobileNavigationTrigger = (
    <SidebarTrigger
      id="root-sidebar-mobile-trigger"
      aria-label={t("nav.mobileTrigger")}
      className="size-10 rounded-[11px] border border-[var(--scry-border2)] bg-well text-[var(--scry-muted2)] shadow-none transition hover:border-[var(--scry-bhover2)] hover:bg-[var(--scry-hover)] hover:text-foreground focus-visible:ring-primary/25 min-[1024px]:hidden"
    />
  );
  const canInjectMobileNavigation =
    React.isValidElement<HeaderWithMobileNavigationProps>(header) &&
    typeof header.type !== "string";
  const headerWithMobileNavigation = canInjectMobileNavigation
    ? React.cloneElement(header, { mobileNavigation: mobileNavigationTrigger })
    : header;

  return (
    <>
      <Sidebar
        variant="sidebar"
        collapsible={isMobile ? "offcanvas" : "none"}
        mobileTitle={t("nav.mobileTitle")}
        mobileDescription={t("nav.mobileDescription")}
        className="overflow-hidden border-r border-[var(--scry-border3)] bg-[var(--scry-bg)] shadow-[4px_0_16px_rgba(2,6,23,0.04)] dark:shadow-[12px_0_40px_rgba(2,6,23,0.22)] min-[1024px]:sticky min-[1024px]:top-[var(--root-shell-top-offset,0px)] min-[1024px]:h-[calc(100dvh-var(--root-shell-top-offset,0px))] min-[1024px]:max-h-[calc(100dvh-var(--root-shell-top-offset,0px))] min-[1024px]:self-start"
      >
        <SidebarHeader className="px-4 py-0">
          <div className="flex w-full items-center justify-center">
            <img
              src={brandLogoUrl}
              alt="Scryer"
              className="h-auto w-[220px] object-contain"
            />
          </div>
        </SidebarHeader>
        <div
          data-slot="sidebar-content-frame"
          className="relative flex min-h-0 flex-1 flex-col"
        >
          <SidebarContent
            ref={navScrollRef}
            className="overflow-y-auto px-3 pb-3 [scrollbar-color:var(--scry-border2)_transparent] [scrollbar-width:thin] [&::-webkit-scrollbar]:w-2.5 [&::-webkit-scrollbar-track]:bg-transparent [&::-webkit-scrollbar-thumb]:rounded-full [&::-webkit-scrollbar-thumb]:border-[3px] [&::-webkit-scrollbar-thumb]:border-transparent [&::-webkit-scrollbar-thumb]:bg-[var(--scry-border2)] [&::-webkit-scrollbar-thumb]:bg-clip-content"
          >
            {requestOnly ? (
              <SidebarGroup className="px-0 py-1 first:pt-0">
                <SidebarMenu
                  id="root-sidebar-requester-nav"
                  className="space-y-0.5"
                >
                  {requesterNav.map(
                    ({ id, settingsSection: section, label, icon: Icon }) => (
                      <SidebarMenuItem key={id}>
                        <SidebarMenuButton
                          id={selectorId("root-sidebar-nav", id)}
                          isActive={view === id}
                          className={TOP_NAV_BUTTON_CLASS}
                          onClick={(event) => {
                            handleNavigate(event, id, section);
                          }}
                        >
                          <Icon className="h-4 w-4" />
                          <span className="min-w-0 flex-1 truncate">
                            {label}
                          </span>
                          {id === "requests" && ownPendingRequestCount > 0 ? (
                            <TopNavBadge tone="request">
                              {ownPendingRequestCount}
                            </TopNavBadge>
                          ) : null}
                        </SidebarMenuButton>
                      </SidebarMenuItem>
                    ),
                  )}
                </SidebarMenu>
              </SidebarGroup>
            ) : null}
            {(requestOnly ? [] : groupedTopNav).map((group) => {
              const isCollapsed = collapsedTopNavGroups.has(group.id);
              const groupContentId = selectorId("root-sidebar-group", group.id);

              return (
                <SidebarGroup key={group.id} className="px-0 py-1 first:pt-0">
                  {group.label ? (
                    <SidebarGroupLabel asChild className="h-auto p-0">
                      <button
                        type="button"
                        className="flex w-full items-center justify-between rounded-md px-1 py-1.5 text-left text-[10.5px] font-bold uppercase tracking-[0.13em] text-[var(--scry-faint3)] hover:text-[var(--scry-ink2)] focus-visible:ring-2 focus-visible:ring-ring"
                        aria-controls={groupContentId}
                        aria-expanded={!isCollapsed}
                        onClick={() => toggleTopNavGroup(group.id)}
                      >
                        {group.label}
                        <ChevronDown
                          className={cn(
                            "h-4 w-4 transition-transform",
                            isCollapsed && "-rotate-90",
                          )}
                        />
                      </button>
                    </SidebarGroupLabel>
                  ) : null}
                  {isCollapsed ? null : (
                    <SidebarMenu id={groupContentId} className="space-y-0.5">
                      {group.items.map((item) => {
                        const Icon = item.icon;
                        if (item.kind === "apiExplorer") {
                          return (
                            <React.Fragment key="api-explorer">
                              <SidebarMenuItem>
                                <SidebarMenuButton
                                  id="root-sidebar-api-explorer"
                                  tooltip="API"
                                  isActive={view === "api-explorer"}
                                  className={TOP_NAV_BUTTON_CLASS}
                                  onClick={(event) => {
                                    handleNavigate(event, "api-explorer");
                                  }}
                                >
                                  <Icon className="h-4 w-4" />
                                  {item.label}
                                </SidebarMenuButton>
                              </SidebarMenuItem>
                            </React.Fragment>
                          );
                        }
                        if (item.kind === "requests") {
                          return (
                            <React.Fragment key="requests">
                              <SidebarMenuItem>
                                <SidebarMenuButton
                                  id={selectorId(
                                    "root-sidebar-nav",
                                    "requests",
                                  )}
                                  isActive={isRequestsSection}
                                  className={TOP_NAV_BUTTON_CLASS}
                                  onClick={(event) => {
                                    handleNavigate(event, "requests");
                                  }}
                                >
                                  <Icon className="h-4 w-4" />
                                  <span className="min-w-0 flex-1 truncate">
                                    {item.label}
                                  </span>
                                  {pendingMediaRequestCount > 0 ? (
                                    <TopNavBadge tone="request">
                                      {pendingMediaRequestCount}
                                    </TopNavBadge>
                                  ) : null}
                                </SidebarMenuButton>
                              </SidebarMenuItem>
                            </React.Fragment>
                          );
                        }
                        if (item.kind === "settings") {
                          return (
                            <React.Fragment key={`settings-${item.id}`}>
                              <SidebarMenuItem>
                                <SidebarMenuButton
                                  id={selectorId(
                                    "root-sidebar-settings-shortcut",
                                    item.id,
                                  )}
                                  isActive={
                                    view === "settings" &&
                                    isSettingsNavEntryActive(
                                      item.id,
                                      settingsSection,
                                    )
                                  }
                                  className={TOP_NAV_BUTTON_CLASS}
                                  onClick={(event) => {
                                    handleNavigate(event, "settings", item.id);
                                  }}
                                >
                                  <Icon className="h-4 w-4" />
                                  {item.label}
                                </SidebarMenuButton>
                              </SidebarMenuItem>
                              {item.id === "indexers" &&
                              isPromotedSubnavOpen(item.id) ? (
                                <SidebarGroupContent>
                                  <SidebarMenuSub
                                    className={SUB_NAV_MENU_CLASS}
                                  >
                                    {INDEXER_SETTINGS_TABS.map((tab) => {
                                      const tabItem =
                                        INDEXER_SETTINGS_TAB_ITEMS[tab];
                                      return (
                                        <SidebarMenuSubItem key={tab}>
                                          <SidebarMenuSubButton
                                            asChild
                                            isActive={
                                              promotedEntry === "indexers" &&
                                              activeIndexerSettingsTab === tab
                                            }
                                            className={SUB_NAV_BUTTON_CLASS}
                                          >
                                            <Link
                                              id={selectorId(
                                                "root-sidebar-indexers",
                                                tab,
                                              )}
                                              to={buildIndexerSettingsPath(tab)}
                                              onClick={() => {
                                                if (isMobile)
                                                  setOpenMobile(false);
                                              }}
                                            >
                                              <tabItem.icon className="h-3.5 w-3.5 shrink-0" />
                                              <span>{t(tabItem.labelKey)}</span>
                                            </Link>
                                          </SidebarMenuSubButton>
                                        </SidebarMenuSubItem>
                                      );
                                    })}
                                  </SidebarMenuSub>
                                </SidebarGroupContent>
                              ) : null}
                              {item.id === "posterOverlays" &&
                              isPromotedSubnavOpen(item.id) ? (
                                <SidebarGroupContent>
                                  <SidebarMenuSub
                                    className={SUB_NAV_MENU_CLASS}
                                  >
                                    {POSTER_OVERLAY_TABS.map((entry) => (
                                      <SidebarMenuSubItem key={entry.section}>
                                        <SidebarMenuSubButton
                                          id={selectorId(
                                            "root-sidebar-poster-overlays",
                                            entry.section,
                                          )}
                                          isActive={
                                            view === "settings" &&
                                            settingsSection === entry.section
                                          }
                                          className={SUB_NAV_BUTTON_CLASS}
                                          onClick={(event) => {
                                            handleNavigate(
                                              event,
                                              "settings",
                                              entry.section,
                                            );
                                          }}
                                        >
                                          <entry.icon className="h-3.5 w-3.5 shrink-0" />
                                          <span>{t(entry.labelKey)}</span>
                                        </SidebarMenuSubButton>
                                      </SidebarMenuSubItem>
                                    ))}
                                  </SidebarMenuSub>
                                </SidebarGroupContent>
                              ) : null}
                              {item.id === "transcoding" &&
                              isPromotedSubnavOpen(item.id) ? (
                                <SidebarGroupContent>
                                  <SidebarMenuSub
                                    className={SUB_NAV_MENU_CLASS}
                                  >
                                    {TRANSCODING_TABS.map((entry) => (
                                      <SidebarMenuSubItem key={entry.section}>
                                        <SidebarMenuSubButton
                                          asChild
                                          isActive={
                                            promotedEntry === "transcoding" &&
                                            activeTranscodingSection ===
                                              entry.section
                                          }
                                          className={SUB_NAV_BUTTON_CLASS}
                                        >
                                          <Link
                                            id={selectorId(
                                              "root-sidebar-transcoding",
                                              entry.section,
                                            )}
                                            to={entry.to}
                                            onClick={() => {
                                              if (isMobile)
                                                setOpenMobile(false);
                                            }}
                                          >
                                            <entry.icon className="h-3.5 w-3.5 shrink-0" />
                                            <span>{t(entry.labelKey)}</span>
                                          </Link>
                                        </SidebarMenuSubButton>
                                      </SidebarMenuSubItem>
                                    ))}
                                  </SidebarMenuSub>
                                </SidebarGroupContent>
                              ) : null}
                              {item.id === "rules" &&
                              isPromotedSubnavOpen(item.id) ? (
                                <SidebarGroupContent>
                                  <SidebarMenuSub
                                    className={SUB_NAV_MENU_CLASS}
                                  >
                                    {RULES_SECTIONS.filter(
                                      (section) =>
                                        section !== "lifecycle" ||
                                        canManageSystemSettings,
                                    ).map((section) => {
                                      const rulesItem =
                                        RULES_SECTION_ITEMS[section];
                                      return (
                                        <SidebarMenuSubItem key={section}>
                                          <SidebarMenuSubButton
                                            asChild
                                            isActive={
                                              promotedEntry === "rules" &&
                                              activeRulesSection === section
                                            }
                                            className={SUB_NAV_BUTTON_CLASS}
                                          >
                                            <Link
                                              id={selectorId(
                                                "root-sidebar-rules",
                                                section,
                                              )}
                                              to={buildRulesPath(section)}
                                              onClick={() => {
                                                if (isMobile)
                                                  setOpenMobile(false);
                                              }}
                                            >
                                              <rulesItem.icon className="h-3.5 w-3.5 shrink-0" />
                                              <span>
                                                {t(rulesItem.labelKey)}
                                              </span>
                                            </Link>
                                          </SidebarMenuSubButton>
                                        </SidebarMenuSubItem>
                                      );
                                    })}
                                  </SidebarMenuSub>
                                </SidebarGroupContent>
                              ) : null}
                            </React.Fragment>
                          );
                        }
                        if (item.kind === "system") {
                          return (
                            <React.Fragment key={`system-${item.id}`}>
                              <SidebarMenuItem>
                                <SidebarMenuButton
                                  id={selectorId(
                                    "root-sidebar-system-shortcut",
                                    item.id,
                                  )}
                                  isActive={
                                    view === "system" &&
                                    systemSection === item.id
                                  }
                                  className={TOP_NAV_BUTTON_CLASS}
                                  onClick={(event) => {
                                    handleNavigate(
                                      event,
                                      "system",
                                      undefined,
                                      undefined,
                                      item.id,
                                    );
                                  }}
                                >
                                  <Icon className="h-4 w-4" />
                                  {item.label}
                                </SidebarMenuButton>
                              </SidebarMenuItem>
                            </React.Fragment>
                          );
                        }
                        if (item.kind === "logs") {
                          return (
                            <React.Fragment key={`logs-${item.id}`}>
                              <SidebarMenuItem>
                                <SidebarMenuButton
                                  id={selectorId(
                                    "root-sidebar-logs-shortcut",
                                    item.id,
                                  )}
                                  isActive={
                                    view === "logs" && logsSection === item.id
                                  }
                                  className={TOP_NAV_BUTTON_CLASS}
                                  onClick={(event) => {
                                    handleNavigate(
                                      event,
                                      "logs",
                                      undefined,
                                      undefined,
                                      undefined,
                                      undefined,
                                      undefined,
                                      item.id,
                                    );
                                  }}
                                >
                                  <Icon className="h-4 w-4" />
                                  {item.label}
                                </SidebarMenuButton>
                              </SidebarMenuItem>
                            </React.Fragment>
                          );
                        }

                        const isMediaSection = isMediaView(item.id);
                        const isSettingsTop = item.id === "settings";
                        const isWantedTop = item.id === "wanted";
                        const isSystemTop = item.id === "system";
                        const isActivityTop = item.id === "activity";
                        const isActiveMediaSection =
                          isMediaSection &&
                          view === item.id &&
                          !isRequestsSection;
                        const isActiveSettingsSection =
                          isSettingsTop &&
                          view === "settings" &&
                          !isPromotedSettingsSection(settingsSection);
                        const isActiveSystemSection =
                          isSystemTop &&
                          view === "system" &&
                          systemSection === "overview";
                        const mediaFacetImportBadgeCount = isMediaSection
                          ? pendingImportCountForNavView(item.id)
                          : 0;
                        const hasVisibleSystemSubnav =
                          SYSTEM_SUB_PAGES.length > 1;
                        const hasExpandableChildren =
                          isMediaSection ||
                          isSettingsTop ||
                          isWantedTop ||
                          (isSystemTop && hasVisibleSystemSubnav) ||
                          (isActivityTop && hasVisibleActivitySubnav);
                        // Promoted shortcuts (Recycle Bin, Backups) are settings
                        // sections with their own top-level entry, so opening one
                        // leaves the Settings subnav closed.
                        const shouldShowChildren =
                          hasExpandableChildren &&
                          (tourSubnavs.has(item.id) ||
                            (isSettingsTop
                              ? isActiveSettingsSection
                              : view === item.id));
                        if (
                          !isMediaSection &&
                          !isSettingsTop &&
                          !isWantedTop &&
                          !isSystemTop &&
                          !isActivityTop
                        ) {
                          return (
                            <React.Fragment key={item.id}>
                              <SidebarMenuItem>
                                <SidebarMenuButton
                                  id={selectorId("root-sidebar-nav", item.id)}
                                  isActive={view === item.id}
                                  className={TOP_NAV_BUTTON_CLASS}
                                  onClick={(event) => {
                                    handleNavigate(event, item.id);
                                  }}
                                >
                                  <Icon className="h-4 w-4" />
                                  <span className="min-w-0 flex-1 truncate">
                                    {item.label}
                                  </span>
                                  {item.id === "activity"
                                    ? activityNavBadges
                                    : null}
                                </SidebarMenuButton>
                              </SidebarMenuItem>
                            </React.Fragment>
                          );
                        }

                        return (
                          <React.Fragment key={item.id}>
                            <SidebarMenuItem>
                              <SidebarMenuButton
                                id={selectorId("root-sidebar-nav", item.id)}
                                isActive={
                                  isSettingsTop
                                    ? isActiveSettingsSection
                                    : isSystemTop
                                      ? isActiveSystemSection
                                      : isMediaSection
                                        ? isActiveMediaSection
                                        : view === item.id
                                }
                                className={TOP_NAV_BUTTON_CLASS}
                                aria-expanded={
                                  hasExpandableChildren
                                    ? shouldShowChildren
                                    : undefined
                                }
                                onClick={(event) => {
                                  event.preventDefault();
                                  if (isMobile && !hasExpandableChildren)
                                    setOpenMobile(false);
                                  if (isSettingsTop) {
                                    onNavigate(
                                      "settings",
                                      defaultSettingsSectionForTopNav,
                                    );
                                    return;
                                  }
                                  if (isWantedTop) {
                                    onNavigate("wanted");
                                    return;
                                  }
                                  if (isSystemTop) {
                                    onNavigate(
                                      "system",
                                      undefined,
                                      undefined,
                                      "overview",
                                    );
                                    return;
                                  }
                                  if (isActivityTop) {
                                    onNavigate(
                                      "activity",
                                      undefined,
                                      undefined,
                                      undefined,
                                      undefined,
                                      visibleActivitySubPages.some(
                                        (entry) => entry.id === activitySection,
                                      )
                                        ? activitySection
                                        : "activity",
                                    );
                                    return;
                                  }
                                  onNavigate(
                                    item.id,
                                    undefined,
                                    defaultMediaContentSection,
                                  );
                                }}
                              >
                                <Icon className="h-4 w-4" />
                                <span className="min-w-0 flex-1 truncate">
                                  {item.label}
                                </span>
                                {item.id === "activity"
                                  ? activityNavBadges
                                  : null}
                                {isSettingsTop && pluginBlockedCount > 0 ? (
                                  // Only one badge fits the collapsed row; a plugin
                                  // that is not running outranks one with an update.
                                  <TopNavBadge tone="danger">
                                    {pluginBlockedCount}
                                  </TopNavBadge>
                                ) : isSettingsTop && pluginUpdateCount > 0 ? (
                                  <TopNavBadge tone="warning">
                                    {pluginUpdateCount}
                                  </TopNavBadge>
                                ) : null}
                                {isMediaSection ? (
                                  <FacetNavBadges
                                    importCount={mediaFacetImportBadgeCount}
                                  />
                                ) : null}
                              </SidebarMenuButton>
                            </SidebarMenuItem>

                            {shouldShowChildren ? (
                              <SidebarGroupContent>
                                <SidebarMenuSub className={SUB_NAV_MENU_CLASS}>
                                  {isSettingsTop ? (
                                    groupedSettingsEntries.map((group) => (
                                      <React.Fragment key={group.id}>
                                        {groupedSettingsEntries.length > 1 ? (
                                          <SidebarMenuSubItem>
                                            <div className="px-2 pb-1 pt-2 text-[10px] font-semibold uppercase tracking-[0.13em] text-sidebar-foreground/40">
                                              {t(group.labelKey)}
                                            </div>
                                          </SidebarMenuSubItem>
                                        ) : null}
                                        {group.entries.map((entry) => (
                                          <SidebarMenuSubItem key={entry.id}>
                                            <SidebarMenuSubButton
                                              id={selectorId(
                                                "root-sidebar-settings",
                                                entry.id,
                                              )}
                                              isActive={
                                                view === "settings" &&
                                                settingsSection === entry.id
                                              }
                                              className={SUB_NAV_BUTTON_CLASS}
                                              onClick={(event) => {
                                                handleNavigate(
                                                  event,
                                                  "settings",
                                                  entry.id,
                                                );
                                              }}
                                            >
                                              {entry.icon ? (
                                                <entry.icon className="h-3.5 w-3.5 shrink-0" />
                                              ) : null}
                                              <span className="min-w-0 flex-1 truncate">
                                                {entry.label(t)}
                                              </span>
                                              {entry.id === "plugins" &&
                                              pluginBlockedCount > 0 ? (
                                                <LeafNavBadge
                                                  count={pluginBlockedCount}
                                                  tone="danger"
                                                />
                                              ) : null}
                                              {entry.id === "plugins" &&
                                              pluginUpdateCount > 0 ? (
                                                <LeafNavBadge
                                                  count={pluginUpdateCount}
                                                  tone="warning"
                                                />
                                              ) : null}
                                            </SidebarMenuSubButton>
                                          </SidebarMenuSubItem>
                                        ))}
                                      </React.Fragment>
                                    ))
                                  ) : isWantedTop ? (
                                    visibleWantedSubPages.map((entry) => (
                                      <SidebarMenuSubItem key={entry.id}>
                                        <SidebarMenuSubButton
                                          id={selectorId(
                                            "root-sidebar-wanted",
                                            entry.id,
                                          )}
                                          isActive={
                                            view === "wanted" &&
                                            wantedSection === entry.id
                                          }
                                          className={SUB_NAV_BUTTON_CLASS}
                                          onClick={(event) =>
                                            handleNavigate(
                                              event,
                                              "wanted",
                                              undefined,
                                              undefined,
                                              undefined,
                                              entry.id,
                                            )
                                          }
                                        >
                                          <entry.icon className="h-3.5 w-3.5 shrink-0" />
                                          <span>{t(entry.labelKey)}</span>
                                        </SidebarMenuSubButton>
                                      </SidebarMenuSubItem>
                                    ))
                                  ) : isSystemTop ? (
                                    SYSTEM_SUB_PAGES.map((entry) => (
                                      <SidebarMenuSubItem key={entry.id}>
                                        <SidebarMenuSubButton
                                          id={selectorId(
                                            "root-sidebar-system",
                                            entry.id,
                                          )}
                                          isActive={
                                            view === "system" &&
                                            systemSection === entry.id
                                          }
                                          className={SUB_NAV_BUTTON_CLASS}
                                          onClick={(event) => {
                                            handleNavigate(
                                              event,
                                              "system",
                                              undefined,
                                              undefined,
                                              entry.id,
                                            );
                                          }}
                                        >
                                          <entry.icon className="h-3.5 w-3.5 shrink-0" />
                                          <span>{t(entry.labelKey)}</span>
                                        </SidebarMenuSubButton>
                                      </SidebarMenuSubItem>
                                    ))
                                  ) : isActivityTop ? (
                                    visibleActivitySubPages.map((entry) => (
                                      <SidebarMenuSubItem key={entry.id}>
                                        <SidebarMenuSubButton
                                          id={selectorId(
                                            "root-sidebar-activity",
                                            entry.id,
                                          )}
                                          isActive={
                                            view === "activity" &&
                                            activitySection === entry.id
                                          }
                                          className={SUB_NAV_BUTTON_CLASS}
                                          onClick={(event) => {
                                            handleNavigate(
                                              event,
                                              "activity",
                                              undefined,
                                              undefined,
                                              undefined,
                                              undefined,
                                              entry.id,
                                            );
                                          }}
                                        >
                                          <entry.icon className="h-3.5 w-3.5 shrink-0" />
                                          <span className="min-w-0 flex-1 truncate">
                                            {t(entry.labelKey)}
                                          </span>
                                          {entry.id === "import" &&
                                          hasActivityImportBadge ? (
                                            <span
                                              className="ml-auto rounded-full bg-primary px-2 text-xs text-primary-foreground"
                                              title={activityImportBadgeLabel}
                                              aria-label={
                                                activityImportBadgeLabel
                                              }
                                            >
                                              {activityImportBadgeText}
                                            </span>
                                          ) : null}
                                          {entry.id === "optical" &&
                                          opticalDiscsWaitingCount > 0 ? (
                                            <LeafNavBadge
                                              count={opticalDiscsWaitingCount}
                                              label={t(
                                                "activity.opticalWaiting",
                                                {
                                                  count:
                                                    opticalDiscsWaitingCount,
                                                },
                                              )}
                                            />
                                          ) : null}
                                        </SidebarMenuSubButton>
                                      </SidebarMenuSubItem>
                                    ))
                                  ) : (
                                    <>
                                      {canViewCatalog ? (
                                        <SidebarMenuSubItem>
                                          <SidebarMenuSubButton
                                            id={selectorId(
                                              "root-sidebar-media",
                                              item.id,
                                              "overview",
                                            )}
                                            isActive={
                                              view === item.id &&
                                              contentSettingsSection ===
                                                "overview"
                                            }
                                            className={SUB_NAV_BUTTON_CLASS}
                                            onClick={(event) => {
                                              handleNavigate(
                                                event,
                                                item.id,
                                                undefined,
                                                "overview",
                                              );
                                            }}
                                          >
                                            <LayoutGrid className="h-3.5 w-3.5 shrink-0" />
                                            <span className="min-w-0 flex-1 truncate">
                                              {getMediaOverviewLabel(
                                                item.id,
                                                t,
                                              )}
                                            </span>
                                          </SidebarMenuSubButton>
                                        </SidebarMenuSubItem>
                                      ) : null}
                                      {canViewCatalog ? (
                                        <SidebarMenuSubItem>
                                          <SidebarMenuSubButton
                                            id={selectorId(
                                              "root-sidebar-media",
                                              item.id,
                                              "files",
                                            )}
                                            isActive={
                                              view === item.id &&
                                              contentSettingsSection === "files"
                                            }
                                            className={SUB_NAV_BUTTON_CLASS}
                                            onClick={(event) => {
                                              handleNavigate(
                                                event,
                                                item.id,
                                                undefined,
                                                "files",
                                              );
                                            }}
                                          >
                                            <HardDrive className="h-3.5 w-3.5 shrink-0" />
                                            <span className="min-w-0 flex-1 truncate">
                                              {t("title.files")}
                                            </span>
                                          </SidebarMenuSubButton>
                                        </SidebarMenuSubItem>
                                      ) : null}
                                      {canAccessFacetImport &&
                                      mediaFacetImportBadgeCount > 0 ? (
                                        <SidebarMenuSubItem>
                                          <SidebarMenuSubButton
                                            id={selectorId(
                                              "root-sidebar-media",
                                              item.id,
                                              "import",
                                            )}
                                            isActive={
                                              view === item.id &&
                                              contentSettingsSection ===
                                                "import"
                                            }
                                            className={SUB_NAV_BUTTON_CLASS}
                                            onClick={(event) => {
                                              handleNavigate(
                                                event,
                                                item.id,
                                                undefined,
                                                "import",
                                              );
                                            }}
                                          >
                                            <FolderInput className="h-3.5 w-3.5 shrink-0" />
                                            <span className="min-w-0 flex-1 truncate">
                                              {t("nav.import")}
                                            </span>
                                            <LeafNavBadge
                                              count={mediaFacetImportBadgeCount}
                                            />
                                          </SidebarMenuSubButton>
                                        </SidebarMenuSubItem>
                                      ) : null}
                                      {canAccessMediaSettings ? (
                                        <SidebarMenuSubItem>
                                          <SidebarMenuSubButton
                                            id={selectorId(
                                              "root-sidebar-media",
                                              item.id,
                                              "settings",
                                            )}
                                            isActive={
                                              view === item.id &&
                                              isSettingsSubPage(
                                                contentSettingsSection,
                                              )
                                            }
                                            className={SUB_NAV_BUTTON_CLASS}
                                            onClick={(event) => {
                                              handleNavigate(
                                                event,
                                                item.id,
                                                undefined,
                                                "library",
                                              );
                                            }}
                                          >
                                            <Settings2 className="h-3.5 w-3.5 shrink-0" />
                                            <span className="min-w-0 flex-1 truncate">
                                              {getMediaSettingsLabel(
                                                item.id,
                                                t,
                                              )}
                                            </span>
                                          </SidebarMenuSubButton>
                                        </SidebarMenuSubItem>
                                      ) : null}
                                    </>
                                  )}
                                </SidebarMenuSub>
                              </SidebarGroupContent>
                            ) : null}
                          </React.Fragment>
                        );
                      })}
                    </SidebarMenu>
                  )}
                </SidebarGroup>
              );
            })}
          </SidebarContent>
          <ScrollEdgeFades
            scrollRef={navScrollRef}
            ground="var(--scry-sidebar-fade, var(--sidebar))"
            className="group-data-[collapsible=icon]:hidden"
          />
        </div>
        <SidebarFooter className="space-y-1.5 border-t border-[var(--scry-border3)] px-3.5 py-2.5">
          {/* An installed app has no browser reload button. */}
          {isMobile && isStandaloneDisplay() ? (
            <Button
              id="root-sidebar-reload"
              type="button"
              variant="secondary"
              size="lg"
              className="w-full"
              onClick={() => window.location.reload()}
            >
              <RefreshCw className="size-4" />
              {t("label.refresh")}
            </Button>
          ) : null}
          <div
            className={cn(
              "grid grid-cols-2 gap-1.5 group-data-[collapsible=icon]:flex group-data-[collapsible=icon]:justify-center",
            )}
          >
            {!requestOnly && !uiSettings.hideSponsorButton ? (
              <a
                id="root-sidebar-sponsor-link"
                href="https://www.scryer.media/scryer/donate/"
                target="_blank"
                rel="noopener noreferrer"
                className={cn(
                  "flex min-w-0 items-center justify-center gap-1.5 rounded-lg border border-[var(--scry-border2)] bg-[var(--scry-card2)] px-2 py-1 text-xs font-semibold text-[var(--scry-ink2)] transition hover:border-[var(--scry-accent)] hover:bg-[var(--scry-hover)] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary/25 group-data-[collapsible=icon]:hidden",
                )}
              >
                <Heart className="h-3.5 w-3.5 text-[var(--scry-danger-text-soft)]" />
                <span className="truncate">{t("uiText.sponsor")}</span>
              </a>
            ) : null}
            {themeMounted ? (
              <Popover>
                <PopoverTrigger asChild>
                  <button
                    id="root-sidebar-theme-toggle"
                    type="button"
                    aria-label={t("palette.choose")}
                    className="flex min-w-0 items-center justify-center gap-1.5 rounded-lg px-2 py-1 text-xs font-medium text-muted-foreground hover:bg-muted focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
                  >
                    <Palette className="size-4 shrink-0" />
                    <span className="truncate">{t("theme.label")}</span>
                  </button>
                </PopoverTrigger>
                <PopoverContent
                  side="top"
                  align="start"
                  className="max-h-[80dvh] w-[min(28rem,calc(100vw-2rem))] overflow-y-auto shadow-[0_12px_32px_rgba(0,0,0,0.18),0_2px_8px_rgba(0,0,0,0.10)] dark:shadow-[0_18px_50px_rgba(0,0,0,0.45),0_4px_14px_rgba(0,0,0,0.3)]"
                >
                  <PalettePicker idPrefix="palette" />
                  <QuickHighlightColorPicker />
                </PopoverContent>
              </Popover>
            ) : null}
            {requestOnly ? null : (
              <>
                <a
                  id="root-sidebar-docs-link"
                  href="https://www.scryer.media/scryer/docs/"
                  target="_blank"
                  rel="noopener noreferrer"
                  className="flex min-w-0 items-center justify-center gap-1.5 rounded-lg border border-transparent bg-transparent px-2 py-1 text-xs font-medium text-[var(--scry-muted)] transition hover:border-[var(--scry-border2)] hover:bg-[var(--scry-hover)] hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary/25 group-data-[collapsible=icon]:hidden"
                >
                  <BookOpen className="h-4 w-4" />
                  <span className="truncate">{t("settings.pluginDocs")}</span>
                </a>
                <div
                  className={cn(
                    "relative min-w-0 group-data-[collapsible=icon]:hidden",
                    uiSettings.hideSponsorButton && "col-span-2",
                  )}
                >
                  <Popover
                    open={socialMenuOpen}
                    onOpenChange={setSocialMenuOpen}
                  >
                    <PopoverTrigger asChild>
                      <button
                        id="root-sidebar-social-links"
                        ref={socialTriggerRef}
                        type="button"
                        aria-haspopup="menu"
                        onPointerEnter={(event) => {
                          if (event.pointerType !== "mouse") return;
                          socialOpenedByPointerRef.current = true;
                          setSocialMenuOpen(true);
                        }}
                        onPointerLeave={handleSocialPointerLeave}
                        onPointerDown={() => {
                          socialOpenedByPointerRef.current = false;
                        }}
                        onKeyDown={() => {
                          socialOpenedByPointerRef.current = false;
                        }}
                        className="flex w-full min-w-0 items-center justify-center gap-1.5 rounded-lg border border-transparent bg-transparent px-2 py-1 text-xs font-medium text-[var(--scry-muted)] transition hover:border-[var(--scry-border2)] hover:bg-[var(--scry-hover)] hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary/25"
                      >
                        <MessagesSquare className="h-4 w-4" />
                        <span className="truncate">{t("uiText.social")}</span>
                      </button>
                    </PopoverTrigger>
                    <PopoverContent
                      ref={socialContentRef}
                      data-slot="social-menu-bridge"
                      side="right"
                      align="end"
                      sideOffset={0}
                      collisionPadding={8}
                      avoidCollisions={false}
                      onPointerLeave={handleSocialPointerLeave}
                      onOpenAutoFocus={(event) => {
                        event.preventDefault();
                        if (!socialOpenedByPointerRef.current) {
                          socialContentRef.current
                            ?.querySelector<HTMLElement>('[role="menuitem"]')
                            ?.focus();
                        }
                      }}
                      onCloseAutoFocus={(event) => {
                        if (socialOpenedByPointerRef.current)
                          event.preventDefault();
                      }}
                      className="z-[90] w-40 max-w-[var(--radix-popover-content-available-width)] border-0 bg-transparent p-0 pl-2.5 shadow-none"
                    >
                      <div
                        role="menu"
                        aria-label={t("uiAttr.Social_links")}
                        data-slot="floating-panel"
                        className="space-y-0.5 rounded-[14px] border border-[var(--scry-border2)] bg-[var(--scry-bg)] p-1.5 shadow-xl"
                      >
                        <a
                          href="https://www.reddit.com/r/scryer_media/"
                          target="_blank"
                          rel="noopener noreferrer"
                          role="menuitem"
                          className="flex items-center gap-2.5 rounded-[9px] px-2.5 py-2 text-[13px] font-medium text-[var(--scry-ink2)] transition hover:bg-[var(--scry-hover)] focus-visible:bg-[var(--scry-hover)] focus-visible:outline-none"
                        >
                          <img
                            src={publicAssetUrl("social/reddit.svg")}
                            alt=""
                            aria-hidden="true"
                            className="h-4 w-4 shrink-0"
                          />
                          <span>Reddit</span>
                        </a>
                        <a
                          href="https://discord.gg/SQmtZTanqm"
                          target="_blank"
                          rel="noopener noreferrer"
                          role="menuitem"
                          className="flex items-center gap-2.5 rounded-[9px] px-2.5 py-2 text-[13px] font-medium text-[var(--scry-ink2)] transition hover:bg-[var(--scry-hover)] focus-visible:bg-[var(--scry-hover)] focus-visible:outline-none"
                        >
                          <img
                            src={publicAssetUrl("social/discord.svg")}
                            alt=""
                            aria-hidden="true"
                            className="h-4 w-4 shrink-0"
                          />
                          <span>Discord</span>
                        </a>
                      </div>
                    </PopoverContent>
                  </Popover>
                </div>
              </>
            )}
          </div>
        </SidebarFooter>
      </Sidebar>
      <SidebarInset
        data-slot="root-content-panel"
        className="relative min-w-0 min-[1024px]:h-[calc(100dvh-var(--root-shell-top-offset,0px))] min-[1024px]:max-h-[calc(100dvh-var(--root-shell-top-offset,0px))] min-[1024px]:overflow-hidden"
      >
        {headerWithMobileNavigation}
        {canInjectMobileNavigation ? null : (
          <div className="mx-3 mb-3 mt-3 flex items-center gap-3 rounded-xl border border-[var(--scry-border2)] bg-[linear-gradient(180deg,var(--scry-soft),var(--scry-bg))] px-3 py-2 shadow-[0_12px_28px_rgba(2,6,23,0.16)] min-[1024px]:hidden">
            {mobileNavigationTrigger}
            <div className="min-w-0">
              <p className="truncate text-sm font-semibold text-foreground">
                {currentTopLevelLabel}
              </p>
              {currentSubsectionLabel &&
              currentSubsectionLabel !== currentTopLevelLabel ? (
                <p className="truncate text-xs text-muted-foreground">
                  {currentSubsectionLabel}
                </p>
              ) : null}
            </div>
          </div>
        )}
        {children}
      </SidebarInset>
    </>
  );
}

export const RootSidebar = React.memo(function RootSidebar(
  props: RootSidebarProps,
) {
  return (
    <SidebarProvider
      className="min-[1024px]:h-full"
      style={
        {
          "--sidebar-width": "224px",
        } as React.CSSProperties
      }
    >
      <RootSidebarContent {...props} />
    </SidebarProvider>
  );
});
