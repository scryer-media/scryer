import { LifecycleRulesIcon } from "@/components/common/lifecycle-rules-icon";
import type { LucideIcon } from "lucide-react";
import {
  ActivitySquare,
  Archive,
  Bell,
  CalendarDays,
  Captions,
  Repeat2,
  Database,
  Download,
  FileText,
  FolderCog,
  Inbox,
  Layers,
  LayoutDashboard,
  ListChecks,
  ListPlus,
  Network,
  Puzzle,
  Server,
  Settings,
  ShieldCheck,
  SlidersHorizontal,
  SquareTerminal,
  TextSearch,
  Trash2,
  User,
  Users,
} from "lucide-react";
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
// eslint-disable-next-line no-restricted-imports -- pure builder: the shell passes useFacets().facets; the registry is only the default for tests
import { FACET_REGISTRY } from "../../lib/facets/registry.ts";
import type { FacetDefinition } from "../../lib/facets/registry.ts";
import { buildListsPath } from "../../lib/utils/routing.ts";
import {
  NO_HIDDEN_SUBSYSTEMS,
  isRouteCommandHidden,
  type HiddenSubsystems,
} from "../../lib/subsystems/subsystems.ts";
import type { AuthUser } from "@/lib/hooks/use-auth";
import {
  APP_PERMISSIONS,
  LIBRARY_PERMISSIONS,
  canManageCatalogSettingsPages,
  canManageLibrarySettingsPage,
  hasAnyAppPermission,
  hasAnyLibraryPermission,
  hasAnyPrivilegedLibraryAccess,
  isRequestOnlyUser,
} from "../../lib/utils/permissions.ts";
import {
  canAccessDashboard,
  canAccessListExclusions,
  canAccessListsPage,
  canAccessRecycleBinPage,
} from "../../lib/utils/routes.ts";

export type RouteCommand = {
  id: string;
  label: string;
  description: string;
  groupLabel: string;
  keywords: string[];
  icon: LucideIcon;
  onSelect: () => void;
};

type BuildRouteCommandsArgs = {
  t: Translate;
  user: AuthUser;
  /** Facets to offer commands for: the visible ones from `useFacets()`. */
  facets?: readonly FacetDefinition[];
  /** The member's own lists are not allowed, so Lists offers them nothing. */
  personalListsRefused?: boolean;
  /** Transcoding is offered on this instance (`useTranscodingAvailable()`). */
  transcodingAvailable?: boolean;
  /** Subsystems hidden for the instance (`useHiddenSubsystems()`). */
  hiddenSubsystems?: HiddenSubsystems;
  activityImportCount?: number;
  /**
   * Navigates to a canonical path. Panes that `onNavigate` has no section
   * argument for (the Lists page's exclusions) go through this; without it
   * those commands open the page's default pane instead.
   */
  onNavigatePath?: (path: string) => void;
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

function buildNavigate(
  onNavigate: BuildRouteCommandsArgs["onNavigate"],
  view: ViewId,
  settingsSection?: SettingsSection,
  contentSection?: ContentSettingsSection,
  systemSection?: SystemSection,
  wantedSection?: WantedSection,
  activitySection?: ActivitySection,
  logsSection?: LogsSection,
): () => void {
  return () => {
    onNavigate(
      view,
      settingsSection,
      contentSection,
      systemSection,
      wantedSection,
      activitySection,
      logsSection,
    );
  };
}

export function buildRouteCommands({
  t,
  user,
  facets = FACET_REGISTRY,
  personalListsRefused = false,
  transcodingAvailable = false,
  hiddenSubsystems = NO_HIDDEN_SUBSYSTEMS,
  activityImportCount = 0,
  onNavigatePath,
  onNavigate,
}: BuildRouteCommandsArgs): RouteCommand[] {
  // Their navigation already lists every page they have.
  if (isRequestOnlyUser(user)) return [];
  const canViewCatalog = hasAnyLibraryPermission(
    user,
    LIBRARY_PERMISSIONS.view,
  );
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
  const canAccessActivity = canResolveImports || canManageTitle;
  // Download activity, history and wanted state are privileged.
  const canViewLibraryInternals = hasAnyPrivilegedLibraryAccess(user);
  const canManageUserAccounts = hasAnyAppPermission(user, [
    APP_PERMISSIONS.manageUsers,
  ]);
  const canManageUserAccess = hasAnyAppPermission(user, [
    APP_PERMISSIONS.manageUsers,
    APP_PERMISSIONS.managePermissions,
  ]);
  const canManageSystemSettings = hasAnyAppPermission(user, [
    APP_PERMISSIONS.manageSystemSettings,
  ]);
  const canAccessRecycleBin = canAccessRecycleBinPage(
    canManageSystemSettings,
    canManageTitle,
  );
  const canManageCatalogSettings = hasAnyAppPermission(user, [
    APP_PERMISSIONS.manageCatalogSettings,
  ]);
  const canManageLists = hasAnyAppPermission(user, [
    APP_PERMISSIONS.manageLists,
  ]);
  // A facet's settings pages follow what their saves need on the server.
  const canManageConfig = canManageCatalogSettingsPages(user);
  const canManageLibrarySettings = canManageLibrarySettingsPage(user);
  const automationGroupLabel = t("nav.group.automation");
  const catalogsGroupLabel = t("nav.group.catalogs");
  const overviewGroupLabel = t("nav.group.overview");
  const integrationsGroupLabel = t("nav.group.integrations");
  const requestsGroupLabel = t("nav.group.requests");
  const settingsGroupLabel = t("nav.settings");
  const systemGroupLabel = t("nav.group.system");
  const logsGroupLabel = t("nav.logs");
  const mediaOverviewCommands = canViewCatalog
    ? facets.map(
        (f) =>
          ({
            id: `${f.viewId}-overview`,
            label: t(f.overviewLabelKey),
            description: t(f.navLabelKey),
            groupLabel: catalogsGroupLabel,
            keywords: [
              f.viewId,
              f.id,
              "manage",
              "catalog",
              "overview",
              "library",
            ],
            icon: f.icon,
            onSelect: buildNavigate(
              onNavigate,
              f.viewId as ViewId,
              undefined,
              "overview",
            ),
          }) satisfies RouteCommand,
      )
    : [];
  const mediaFilesCommands = canViewCatalog
    ? facets.map(
        (f) =>
          ({
            id: `${f.viewId}-files`,
            label: `${t(f.navLabelKey)} / ${t("title.files")}`,
            description: t("title.files"),
            groupLabel: catalogsGroupLabel,
            keywords: [f.viewId, f.id, "files", "media files", "disk", "size"],
            icon: f.icon,
            onSelect: buildNavigate(
              onNavigate,
              f.viewId as ViewId,
              undefined,
              "files",
            ),
          }) satisfies RouteCommand,
      )
    : [];
  const mediaDetailCommands =
    canResolveImports || canManageConfig || canManageLibrarySettings
      ? facets.flatMap((f) => {
          const commands: RouteCommand[] = [];

          if (canResolveImports) {
            commands.push({
              id: `${f.viewId}-import`,
              label: `${t(f.navLabelKey)} / ${t("nav.import")}`,
              description: t("nav.import"),
              groupLabel: catalogsGroupLabel,
              keywords: [
                f.viewId,
                f.id,
                "import",
                "pending",
                "unmatched",
                "match",
              ],
              icon: f.icon,
              onSelect: buildNavigate(
                onNavigate,
                f.viewId as ViewId,
                undefined,
                "import",
              ),
            });
          }

          if (canManageLibrarySettings) {
            commands.push({
              id: `${f.viewId}-settings`,
              label: t(f.settingsLabelKey),
              description: t(f.settingsLabelKey),
              groupLabel: catalogsGroupLabel,
              keywords: [
                f.viewId,
                f.id,
                "settings",
                "media",
                "paths",
                "folder",
              ],
              icon: Settings,
              onSelect: buildNavigate(
                onNavigate,
                f.viewId as ViewId,
                undefined,
                "library",
              ),
            });

            const facetSubSections: Array<{
              section: ContentSettingsSection;
              labelKey: string;
              extraKeywords: string[];
            }> = [
              {
                section: "library",
                labelKey: "nav.library",
                extraKeywords: [
                  "library",
                  "roots",
                  "folders",
                  "scan",
                  "overrides",
                ],
              },
              {
                section: "general",
                labelKey: "facetSettings.general",
                extraKeywords: ["general", "sidecar", "nfo", "plexmatch"],
              },
              {
                section: "quality",
                labelKey: "facetSettings.quality",
                extraKeywords: ["quality", "profiles"],
              },
              {
                section: "renaming",
                labelKey: "facetSettings.renaming",
                extraKeywords: ["renaming", "naming", "format"],
              },
              {
                section: "routing",
                labelKey: "facetSettings.routing",
                extraKeywords: ["routing", "paths", "folders", "root"],
              },
            ];
            for (const sub of canManageConfig
              ? facetSubSections
              : facetSubSections.filter(
                  (entry) => entry.section === "library",
                )) {
              commands.push({
                id: `${f.viewId}-settings-${sub.section}`,
                label: `${t(f.settingsLabelKey)} / ${t(sub.labelKey)}`,
                description: t(sub.labelKey),
                groupLabel: catalogsGroupLabel,
                keywords: [f.viewId, f.id, "settings", ...sub.extraKeywords],
                icon: Settings,
                onSelect: buildNavigate(
                  onNavigate,
                  f.viewId as ViewId,
                  undefined,
                  sub.section,
                ),
              });
            }
          }

          return commands;
        })
      : [];

  const commands: RouteCommand[] = [
    ...(canAccessDashboard(canManageSystemSettings)
      ? [
          {
            id: "dashboard",
            label: t("nav.dashboard"),
            description: t("dashboard.commandDescription"),
            groupLabel: overviewGroupLabel,
            keywords: [
              "dashboard",
              "home",
              "overview",
              "attention",
              "storage",
              "queue",
              "status",
            ],
            icon: LayoutDashboard,
            onSelect: buildNavigate(onNavigate, "dashboard"),
          } satisfies RouteCommand,
        ]
      : []),
    ...mediaOverviewCommands,
    ...mediaFilesCommands,
    ...(canManageTitle || canRequestMedia
      ? [
          {
            id: "requests",
            label: t("nav.requests"),
            description: facets.map((f) => t(f.navLabelKey)).join(" / "),
            groupLabel: requestsGroupLabel,
            keywords: [
              "requests",
              "request queue",
              "media requests",
              "movies",
              "series",
              // eslint-disable-next-line no-restricted-syntax -- search keywords for the requests command, not facet choices
              "anime",
              "library",
            ],
            icon: Inbox,
            onSelect: buildNavigate(onNavigate, "requests"),
          } satisfies RouteCommand,
        ]
      : []),
    ...(canViewLibraryInternals
      ? [
          {
            id: "wanted-items",
            label: `${t("nav.wanted")} / ${t("wanted.tabWanted")}`,
            description: t("wanted.tabWanted"),
            groupLabel: automationGroupLabel,
            keywords: [
              "wanted",
              "missing",
              "wanted items",
              "acquisition",
              "search",
            ],
            icon: ListChecks,
            onSelect: buildNavigate(
              onNavigate,
              "wanted",
              undefined,
              undefined,
              undefined,
              "wanted",
            ),
          } satisfies RouteCommand,
        ]
      : []),
    ...(canViewCatalog
      ? [
          {
            id: "calendar",
            label: t("nav.calendar"),
            description: t("nav.calendar"),
            groupLabel: automationGroupLabel,
            keywords: [
              "calendar",
              "episodes",
              "airing",
              "schedule",
              "upcoming",
            ],
            icon: CalendarDays,
            onSelect: buildNavigate(onNavigate, "calendar"),
          } satisfies RouteCommand,
        ]
      : []),
    ...(canAccessListsPage(
      canViewCatalog ||
        hasAnyLibraryPermission(user, LIBRARY_PERMISSIONS.request) ||
        hasAnyLibraryPermission(user, LIBRARY_PERMISSIONS.manageTitles),
      canManageLists || canManageSystemSettings,
      personalListsRefused,
    )
      ? [
          {
            id: "lists",
            label: t("nav.lists"),
            description: t("lists.commandDescription"),
            groupLabel: automationGroupLabel,
            keywords: [
              "lists",
              "import lists",
              "charts",
              "trending",
              "follow",
              "watchlist",
            ],
            icon: ListPlus,
            onSelect: buildNavigate(onNavigate, "lists"),
          } satisfies RouteCommand,
        ]
      : []),
    ...(canAccessListExclusions(canManageLists)
      ? [
          {
            id: "lists-exclusions",
            label: `${t("nav.lists")} / ${t("lists.tab.exclusions")}`,
            description: t("lists.exclusions.commandDescription"),
            groupLabel: automationGroupLabel,
            keywords: [
              "lists",
              "exclusions",
              "exclude",
              "blocked",
              "never add",
            ],
            icon: ListPlus,
            onSelect: onNavigatePath
              ? () => onNavigatePath(buildListsPath("exclusions"))
              : buildNavigate(onNavigate, "lists"),
          } satisfies RouteCommand,
        ]
      : []),
    ...(canAccessActivity && canViewLibraryInternals
      ? [
          {
            id: "activity-overview",
            label: `${t("nav.activity")} / ${t("activity.activity")}`,
            description: t("activity.activity"),
            groupLabel: automationGroupLabel,
            keywords: ["activity", "events", "log", "audit", "system", "queue"],
            icon: ActivitySquare,
            onSelect: buildNavigate(
              onNavigate,
              "activity",
              undefined,
              undefined,
              undefined,
              undefined,
              "activity",
            ),
          } satisfies RouteCommand,
        ]
      : []),
    ...mediaDetailCommands,
    ...(canViewLibraryInternals
      ? [
          {
            id: "wanted-waiting",
            label: `${t("nav.wanted")} / ${t("wanted.tabWaiting")}`,
            description: t("wanted.tabWaiting"),
            groupLabel: automationGroupLabel,
            keywords: ["wanted", "waiting", "availability", "unreleased"],
            icon: ListChecks,
            onSelect: buildNavigate(
              onNavigate,
              "wanted",
              undefined,
              undefined,
              undefined,
              "waiting",
            ),
          } satisfies RouteCommand,
          {
            id: "wanted-cutoff",
            label: `${t("nav.wanted")} / ${t("wanted.tabCutoff")}`,
            description: t("wanted.tabCutoff"),
            groupLabel: automationGroupLabel,
            keywords: ["wanted", "cutoff", "upgrade", "quality", "unmet"],
            icon: ListChecks,
            onSelect: buildNavigate(
              onNavigate,
              "wanted",
              undefined,
              undefined,
              undefined,
              "cutoff",
            ),
          } satisfies RouteCommand,
          {
            id: "wanted-pending",
            label: `${t("nav.wanted")} / ${t("wanted.tabPending")}`,
            description: t("wanted.tabPending"),
            groupLabel: automationGroupLabel,
            keywords: ["wanted", "pending", "delayed", "releases"],
            icon: ListChecks,
            onSelect: buildNavigate(
              onNavigate,
              "wanted",
              undefined,
              undefined,
              undefined,
              "pending",
            ),
          } satisfies RouteCommand,
          {
            id: "wanted-subtitles",
            label: `${t("nav.wanted")} / ${t("wanted.tabSubtitles")}`,
            description: t("wanted.tabSubtitles"),
            groupLabel: automationGroupLabel,
            keywords: ["wanted", "subtitles", "missing", "captions"],
            icon: ListChecks,
            onSelect: buildNavigate(
              onNavigate,
              "wanted",
              undefined,
              undefined,
              undefined,
              "subtitles",
            ),
          } satisfies RouteCommand,
        ]
      : []),
    ...(canAccessActivity && activityImportCount > 0
      ? [
          {
            id: "activity-import",
            label: `${t("nav.activity")} / ${t("activity.import")}`,
            description: t("activity.import"),
            groupLabel: automationGroupLabel,
            keywords: ["activity", "import", "queue", "manual", "blocked"],
            icon: ActivitySquare,
            onSelect: buildNavigate(
              onNavigate,
              "activity",
              undefined,
              undefined,
              undefined,
              undefined,
              "import",
            ),
          } satisfies RouteCommand,
        ]
      : []),
    ...(canAccessActivity && canViewLibraryInternals
      ? [
          {
            id: "activity-history",
            label: `${t("nav.activity")} / ${t("activity.history")}`,
            description: t("activity.history"),
            groupLabel: automationGroupLabel,
            keywords: [
              "activity",
              "history",
              "completed",
              "failed",
              "downloads",
            ],
            icon: ActivitySquare,
            onSelect: buildNavigate(
              onNavigate,
              "activity",
              undefined,
              undefined,
              undefined,
              undefined,
              "history",
            ),
          } satisfies RouteCommand,
        ]
      : []),
    {
      id: "settings-profile",
      label: `${settingsGroupLabel} / ${t("settings.profile")}`,
      description: t("settings.profile"),
      groupLabel: settingsGroupLabel,
      keywords: ["settings", "profile", "account", "me"],
      icon: User,
      onSelect: buildNavigate(onNavigate, "settings", "profile"),
    },
    ...(canManageSystemSettings
      ? [
          {
            id: "settings-general",
            label: `${settingsGroupLabel} / ${t("settings.general")}`,
            description: t("nav.settings"),
            groupLabel: settingsGroupLabel,
            keywords: [
              "settings",
              "general",
              "preferences",
              "configuration",
              "system",
            ],
            icon: Settings,
            onSelect: buildNavigate(onNavigate, "settings", "general"),
          } satisfies RouteCommand,
          {
            id: "settings-acquisition",
            label: `${settingsGroupLabel} / ${t("settings.acquisition")}`,
            description: t("settings.acquisition"),
            groupLabel: settingsGroupLabel,
            keywords: [
              "settings",
              "acquisition",
              "rss",
              "backfill",
              "search",
              "pacing",
            ],
            icon: Settings,
            onSelect: buildNavigate(onNavigate, "settings", "acquisition"),
          } satisfies RouteCommand,
          {
            id: "settings-backups",
            label: `${systemGroupLabel} / ${t("settings.backups")}`,
            description: t("settings.backups"),
            groupLabel: systemGroupLabel,
            keywords: [
              "settings",
              "backups",
              "backup",
              "restore",
              "bundle",
              "download",
            ],
            icon: Archive,
            onSelect: buildNavigate(onNavigate, "settings", "backups"),
          } satisfies RouteCommand,
        ]
      : []),
    ...(canManageUserAccounts
      ? [
          {
            id: "settings-security",
            label: `${systemGroupLabel} / ${t("nav.securityAccess")}`,
            description: t("nav.securityAccess"),
            groupLabel: systemGroupLabel,
            keywords: [
              "settings",
              "security",
              "access",
              "auth",
              "login",
              "password",
              "network",
              "public url",
              "proxy",
            ],
            icon: ShieldCheck,
            onSelect: buildNavigate(onNavigate, "settings", "security"),
          } satisfies RouteCommand,
        ]
      : []),
    ...(canManageUserAccess
      ? [
          {
            id: "settings-users",
            label: `${systemGroupLabel} / ${t("nav.users")}`,
            description: t("settings.users"),
            groupLabel: systemGroupLabel,
            keywords: ["settings", "users", "access", "accounts", "management"],
            icon: Users,
            onSelect: buildNavigate(onNavigate, "settings", "users"),
          } satisfies RouteCommand,
        ]
      : []),
    ...(canManageCatalogSettings
      ? [
          {
            id: "settings-quality-profiles",
            label: `${settingsGroupLabel} / ${t("settings.qualityProfiles")}`,
            description: t("settings.qualityProfiles"),
            groupLabel: settingsGroupLabel,
            keywords: ["settings", "quality", "profiles", "metadata", "rules"],
            icon: Settings,
            onSelect: buildNavigate(onNavigate, "settings", "qualityProfiles"),
          } satisfies RouteCommand,
          {
            id: "settings-delay-profiles",
            label: `${settingsGroupLabel} / ${t("settings.delayProfiles")}`,
            description: t("settings.delayProfiles"),
            groupLabel: settingsGroupLabel,
            keywords: ["settings", "delay", "profiles", "pending", "wait"],
            icon: Settings,
            onSelect: buildNavigate(onNavigate, "settings", "delayProfiles"),
          } satisfies RouteCommand,
          {
            id: "settings-title-tags",
            label: `${settingsGroupLabel} / ${t("settings.titleTags")}`,
            description: t("settings.titleTags"),
            groupLabel: settingsGroupLabel,
            keywords: ["settings", "tags", "labels", "titles", "registry"],
            icon: Settings,
            onSelect: buildNavigate(onNavigate, "settings", "titleTags"),
          } satisfies RouteCommand,
          {
            id: "settings-rules",
            label: `${automationGroupLabel} / ${t("nav.rules")} / ${t("settings.rulesScoring")}`,
            description: t("settings.rulesScoring"),
            groupLabel: automationGroupLabel,
            keywords: ["settings", "rules", "rego", "opa", "scoring", "custom"],
            icon: SlidersHorizontal,
            onSelect: buildNavigate(onNavigate, "settings", "rules"),
          } satisfies RouteCommand,
        ]
      : []),
    ...(canManageSystemSettings
      ? [
          {
            id: "settings-lifecycle-rules",
            label: `${automationGroupLabel} / ${t("nav.rules")} / ${t("settings.lifecycleRules")}`,
            description: t("settings.lifecycleRules"),
            groupLabel: automationGroupLabel,
            keywords: [
              "settings",
              "lifecycle",
              "maintenance",
              "rules",
              "rego",
              "cleanup",
              "prune",
            ],
            icon: LifecycleRulesIcon,
            onSelect: buildNavigate(onNavigate, "settings", "lifecycleRules"),
          } satisfies RouteCommand,
        ]
      : []),
    ...(canManageCatalogSettings
      ? [
          {
            id: "settings-post-processing",
            label: `${automationGroupLabel} / ${t("settings.postProcessing")}`,
            description: t("settings.postProcessing"),
            groupLabel: automationGroupLabel,
            keywords: [
              "settings",
              "post",
              "processing",
              "import",
              "rename",
              "move",
            ],
            icon: FolderCog,
            onSelect: buildNavigate(onNavigate, "settings", "post-processing"),
          } satisfies RouteCommand,
          {
            id: "settings-subtitles",
            label: `${automationGroupLabel} / ${t("settings.subtitles")}`,
            description: t("settings.subtitles"),
            groupLabel: automationGroupLabel,
            keywords: [
              "settings",
              "subtitles",
              "captions",
              "srt",
              "opensubtitles",
            ],
            icon: Captions,
            onSelect: buildNavigate(onNavigate, "settings", "subtitles"),
          } satisfies RouteCommand,
          ...(transcodingAvailable
            ? [
                {
                  id: "settings-transcoding",
                  label: `${automationGroupLabel} / ${t("transcoding.title")}`,
                  description: t("transcoding.title"),
                  groupLabel: automationGroupLabel,
                  keywords: [
                    "settings",
                    "transcoding",
                    "transcode",
                    "encode",
                    "av1",
                    "hevc",
                    "workers",
                  ],
                  icon: Repeat2,
                  onSelect: buildNavigate(
                    onNavigate,
                    "settings",
                    "transcoding",
                  ),
                } satisfies RouteCommand,
              ]
            : []),
          {
            id: "settings-poster-overlays",
            label: `${integrationsGroupLabel} / ${t("settings.overlays.title")}`,
            description: t("settings.overlays.title"),
            groupLabel: integrationsGroupLabel,
            keywords: [
              "settings",
              "overlays",
              "posters",
              "badges",
              "artwork",
              "kometa",
            ],
            icon: Layers,
            onSelect: buildNavigate(onNavigate, "settings", "posterOverlays"),
          } satisfies RouteCommand,
        ]
      : []),
    ...(canManageSystemSettings
      ? [
          {
            id: "settings-download-clients",
            label: `${integrationsGroupLabel} / ${t("settings.downloadClients")}`,
            description: t("settings.downloadClients"),
            groupLabel: integrationsGroupLabel,
            keywords: ["settings", "download", "clients", "indexers"],
            icon: Download,
            onSelect: buildNavigate(onNavigate, "settings", "downloadClients"),
          } satisfies RouteCommand,
          {
            id: "settings-indexers",
            label: `${integrationsGroupLabel} / ${t("settings.indexers")}`,
            description: t("settings.indexers"),
            groupLabel: integrationsGroupLabel,
            // Seeding profiles are a pane of this page, so the palette has to
            // find it by their names too.
            keywords: [
              "settings",
              "indexers",
              "feeds",
              "search",
              "sources",
              "seeding",
              "profiles",
              "ratio",
            ],
            icon: Database,
            onSelect: buildNavigate(onNavigate, "settings", "indexers"),
          } satisfies RouteCommand,
          {
            id: "settings-proxies",
            label: `${integrationsGroupLabel} / ${t("settings.proxies")}`,
            description: t("settings.proxies"),
            groupLabel: integrationsGroupLabel,
            keywords: [
              "settings",
              "proxies",
              "proxy",
              "solver",
              "byparr",
              "trawl",
              "socks",
              "socks5",
              "http",
              "tunnel",
              "ssh",
            ],
            icon: Network,
            onSelect: buildNavigate(onNavigate, "settings", "proxies"),
          } satisfies RouteCommand,
          {
            id: "settings-media-servers",
            label: `${integrationsGroupLabel} / ${t("settings.mediaServers")}`,
            description: t("settings.mediaServers"),
            groupLabel: integrationsGroupLabel,
            keywords: [
              "settings",
              "media",
              "servers",
              "plex",
              "jellyfin",
              "integrations",
            ],
            icon: Server,
            onSelect: buildNavigate(onNavigate, "settings", "mediaServers"),
          } satisfies RouteCommand,
          {
            id: "settings-notifications",
            label: `${integrationsGroupLabel} / ${t("settings.notifications")}`,
            description: t("settings.notifications"),
            groupLabel: integrationsGroupLabel,
            keywords: [
              "settings",
              "notifications",
              "alerts",
              "discord",
              "webhook",
            ],
            icon: Bell,
            onSelect: buildNavigate(onNavigate, "settings", "notifications"),
          } satisfies RouteCommand,
          {
            id: "settings-plugins",
            label: `${settingsGroupLabel} / ${t("settings.plugins")}`,
            description: t("settings.plugins"),
            groupLabel: settingsGroupLabel,
            keywords: ["settings", "plugins", "wasm", "extensions"],
            icon: Puzzle,
            onSelect: buildNavigate(onNavigate, "settings", "plugins"),
          } satisfies RouteCommand,
          {
            id: "settings-scripts",
            label: `${settingsGroupLabel} / ${t("settings.scripts")}`,
            description: t("settings.scriptInterpreters.title"),
            groupLabel: settingsGroupLabel,
            keywords: [
              "settings",
              "scripts",
              "interpreters",
              "python",
              "powershell",
              "batch",
              "go",
            ],
            icon: SquareTerminal,
            onSelect: buildNavigate(onNavigate, "settings", "scripts"),
          } satisfies RouteCommand,
        ]
      : []),
    ...(canAccessRecycleBin
      ? [
          {
            id: "system-recycle-bin",
            label: `${systemGroupLabel} / ${t("settings.recycleBin")}`,
            description: t("settings.recycleBin"),
            groupLabel: systemGroupLabel,
            keywords: ["settings", "recycle", "bin", "trash", "deleted"],
            icon: Trash2,
            onSelect: buildNavigate(
              onNavigate,
              "system",
              undefined,
              undefined,
              "recycleBin",
            ),
          } satisfies RouteCommand,
        ]
      : []),
    ...(canManageSystemSettings
      ? [
          {
            id: "logs-service",
            label: t("nav.serviceLogs"),
            description: t("nav.serviceLogs"),
            groupLabel: logsGroupLabel,
            keywords: ["service", "logs", "log", "tail", "debug", "events"],
            icon: FileText,
            onSelect: buildNavigate(
              onNavigate,
              "logs",
              undefined,
              undefined,
              undefined,
              undefined,
              undefined,
              "logs",
            ),
          } satisfies RouteCommand,
          {
            id: "logs-audit",
            label: t("nav.auditLogs"),
            description: t("nav.auditLogs"),
            groupLabel: logsGroupLabel,
            keywords: ["audit", "events", "logs", "log", "history", "delete"],
            icon: TextSearch,
            onSelect: buildNavigate(
              onNavigate,
              "logs",
              undefined,
              undefined,
              undefined,
              undefined,
              undefined,
              "audit",
            ),
          } satisfies RouteCommand,
        ]
      : []),
  ];
  return hiddenSubsystems.size === 0
    ? commands
    : commands.filter(
        (command) => !isRouteCommandHidden(command.id, hiddenSubsystems),
      );
}
