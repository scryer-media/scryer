import type { TourDefinition } from "./types.ts";

/** A settings page's code comes in two parts: the settings frame and the page. */
const loadSettingsPage = (page: () => Promise<unknown>) =>
  Promise.all([
    import("@/components/containers/settings/settings-container"),
    page(),
  ]);

/**
 * Every guided tour the web offers. Add a tour or a step here; the engine,
 * persistence and gating need no other change.
 *
 * - `onboarding` is offered once to a new account.
 * - Each `highlights` tour introduces one release. An account sees the newest
 *   one it has not seen; finishing it settles the older ones too.
 * - A shipped tour id is permanent: it is stored with every account that saw
 *   it. A materially new tour gets a new id.
 * - Steps point at durable `selectorId` ids only, and every key they name
 *   must exist in the English dictionary (the registry test checks both).
 * - A step about a page shows the way to it through the menu (`path`), opens
 *   it, and points at what matters on it (`target`). The target is a card or a
 *   control, not a page's full-width frame, which would light empty margins.
 * - A step's gate matches the gate of what it points at, so a viewer is never
 *   shown a stop they cannot open.
 */
export const TOUR_REGISTRY: readonly TourDefinition[] = [
  {
    id: "onboarding",
    kind: "onboarding",
    finish: "search",
    steps: [
      {
        id: "welcome",
        titleKey: "tours.onboarding.welcome.title",
        bodyKey: "tours.onboarding.welcome.body",
        requesterBodyKey: "tours.onboarding.welcome.requesterBody",
        icon: "sparkles",
      },
      {
        id: "search",
        titleKey: "tours.onboarding.search.title",
        bodyKey: "tours.onboarding.search.body",
        requesterBodyKey: "tours.onboarding.search.requesterBody",
        icon: "search",
        target: ["global-search-trigger"],
        mobileTarget: ["global-search-mobile-trigger"],
      },
      {
        id: "libraries",
        titleKey: "tours.onboarding.libraries.title",
        bodyKey: "tours.onboarding.libraries.body",
        icon: "library",
        path: {
          section: "catalogs",
          hops: [
            {
              labelKey: "nav.:catalog",
              target: ["root-sidebar-nav", ":catalog"],
              route: "/:catalog",
            },
          ],
        },
        load: () => import("@/components/containers/media-content-container"),
        target: ["title-context-list-drawer"],
        when: ({ permissions }) => permissions.canViewCatalog,
      },
      {
        id: "discover",
        titleKey: "tours.onboarding.discover.title",
        bodyKey: "tours.onboarding.discover.body",
        requesterBodyKey: "tours.onboarding.discover.requesterBody",
        icon: "discover",
        path: {
          section: "discover",
          hops: [
            {
              labelKey: "nav.discovery",
              requesterLabelKey: "nav.group.discover",
              target: ["root-sidebar-nav", "discovery"],
              route: "/discovery",
            },
          ],
        },
        load: () => import("@/components/containers/discovery-container"),
        target: ["discovery-hero"],
        when: ({ permissions }) =>
          permissions.canRequestMedia || permissions.canManageTitle,
      },
      {
        id: "lists",
        titleKey: "tours.onboarding.lists.title",
        bodyKey: "tours.onboarding.lists.body",
        icon: "lists",
        path: {
          section: "automation",
          hops: [
            {
              labelKey: "nav.lists",
              target: ["root-sidebar-nav", "lists"],
              route: "/lists",
            },
          ],
        },
        load: () => import("@/components/containers/lists-container"),
        target: ["lists-catalog"],
        when: ({ permissions }) => permissions.canAccessLists,
      },
      {
        id: "activity",
        titleKey: "tours.onboarding.activity.title",
        bodyKey: "tours.onboarding.activity.body",
        icon: "activity",
        path: {
          section: "automation",
          hops: [
            {
              labelKey: "nav.activity",
              target: ["root-sidebar-nav", "activity"],
              route: "/activity",
            },
          ],
        },
        load: () => import("@/components/containers/activity-container"),
        target: ["activity-view", "activity"],
        when: ({ permissions }) => permissions.canAccessActivity,
      },
      {
        id: "indexers",
        titleKey: "tours.onboarding.indexers.title",
        bodyKey: "tours.onboarding.indexers.body",
        icon: "system",
        path: {
          section: "integrations",
          hops: [
            {
              labelKey: "settings.indexers",
              target: ["root-sidebar-settings-shortcut", "indexers"],
              route: "/integrations/indexers",
            },
          ],
        },
        load: () =>
          loadSettingsPage(
            () =>
              import("@/components/containers/settings/settings-indexers-container"),
          ),
        target: ["settings-indexers-section"],
        // A phone's page is too short to scroll the table clear of the card.
        mobileTarget: ["settings-indexers-subnav"],
        when: ({ permissions }) => permissions.canManageSystemSettings,
      },
      {
        id: "media-servers",
        titleKey: "tours.onboarding.mediaServers.title",
        bodyKey: "tours.onboarding.mediaServers.body",
        icon: "library",
        path: {
          section: "integrations",
          hops: [
            {
              labelKey: "settings.mediaServers",
              target: ["root-sidebar-settings-shortcut", "mediaservers"],
              route: "/integrations/media-servers",
            },
          ],
        },
        load: () =>
          loadSettingsPage(
            () =>
              import("@/components/containers/settings/settings-media-servers-container"),
          ),
        target: ["settings-media-servers-section"],
        when: ({ permissions }) => permissions.canManageSystemSettings,
      },
      {
        id: "quality-profiles",
        titleKey: "tours.onboarding.qualityProfiles.title",
        bodyKey: "tours.onboarding.qualityProfiles.body",
        icon: "settings",
        path: {
          section: "system",
          hops: [
            {
              labelKey: "nav.settings",
              target: ["root-sidebar-nav", "settings"],
              route: "/settings/profile",
            },
            {
              labelKey: "settings.qualityProfiles",
              target: ["root-sidebar-settings", "qualityprofiles"],
              route: "/settings/quality-profiles",
            },
          ],
        },
        load: () =>
          loadSettingsPage(
            () =>
              import("@/components/containers/settings/settings-quality-profiles-container"),
          ),
        target: ["settings-quality-profiles-table-card"],
        when: ({ permissions }) => permissions.canManageCatalogSettings,
      },
      {
        id: "rules",
        titleKey: "tours.onboarding.rules.title",
        bodyKey: "tours.onboarding.rules.body",
        icon: "rules",
        path: {
          section: "automation",
          hops: [
            {
              labelKey: "nav.rules",
              target: ["root-sidebar-settings-shortcut", "rules"],
              route: "/automation/rules/scoring",
            },
          ],
        },
        load: () =>
          loadSettingsPage(
            () =>
              import("@/components/containers/settings/settings-rules-container"),
          ),
        target: ["settings-rules-content"],
        when: ({ permissions }) => permissions.canManageCatalogSettings,
      },
      {
        id: "notifications",
        titleKey: "tours.onboarding.notifications.title",
        bodyKey: "tours.onboarding.notifications.body",
        icon: "notifications",
        path: {
          section: "integrations",
          hops: [
            {
              labelKey: "settings.notifications",
              target: ["root-sidebar-settings-shortcut", "notifications"],
              route: "/integrations/notifications",
            },
          ],
        },
        load: () =>
          loadSettingsPage(
            () =>
              import("@/components/containers/settings/settings-notifications-container"),
          ),
        target: ["settings-notifications-section"],
        when: ({ permissions }) => permissions.canManageSystemSettings,
      },
      {
        id: "plugins",
        titleKey: "tours.onboarding.plugins.title",
        bodyKey: "tours.onboarding.plugins.body",
        icon: "plugins",
        path: {
          section: "system",
          hops: [
            {
              labelKey: "nav.settings",
              target: ["root-sidebar-nav", "settings"],
              route: "/settings/profile",
            },
            {
              labelKey: "settings.plugins",
              target: ["root-sidebar-settings", "plugins"],
              route: "/settings/plugins",
            },
          ],
        },
        load: () =>
          loadSettingsPage(
            () =>
              import("@/components/containers/settings/settings-plugins-container"),
          ),
        target: ["settings-plugins-installed-table"],
        when: ({ permissions }) => permissions.canManageSystemSettings,
      },
    ],
  },
  {
    id: "release-0.24.0",
    kind: "highlights",
    release: "0.24.0",
    steps: [
      {
        id: "welcome",
        titleKey: "tours.release0240.welcome.title",
        bodyKey: "tours.release0240.welcome.body",
        icon: "sparkles",
      },
      {
        id: "quality-profiles",
        titleKey: "tours.release0240.qualityProfiles.title",
        bodyKey: "tours.release0240.qualityProfiles.body",
        icon: "library",
        path: {
          section: "catalogs",
          hops: [
            {
              labelKey: "nav.:catalog",
              target: ["root-sidebar-nav", ":catalog"],
              route: "/:catalog",
            },
            {
              labelKey: "nav.settings",
              target: ["root-sidebar-media", ":catalog", "settings"],
              route: "/:catalog/settings/library",
            },
          ],
        },
        load: () => import("@/components/containers/media-content-container"),
        target: ["library-additional-quality-profiles"],
        when: ({ permissions }) => permissions.canManageLibrarySettings,
      },
      {
        id: "filters",
        titleKey: "tours.release0240.filters.title",
        bodyKey: "tours.release0240.filters.body",
        icon: "search",
        path: {
          section: "automation",
          hops: [
            {
              labelKey: "nav.calendar",
              target: ["root-sidebar-nav", "calendar"],
              route: "/calendar",
            },
          ],
        },
        load: () => import("@/components/containers/calendar-container"),
        target: ["page-filters-open"],
        when: ({ permissions }) => permissions.canViewCatalog,
      },
      {
        id: "overlays",
        titleKey: "tours.release0240.overlays.title",
        bodyKey: "tours.release0240.overlays.body",
        icon: "settings",
        path: {
          section: "integrations",
          hops: [
            {
              labelKey: "settings.overlays.title",
              target: ["root-sidebar-settings-shortcut", "posteroverlays"],
              route: "/settings/overlays",
            },
          ],
        },
        load: () =>
          loadSettingsPage(
            () =>
              import("@/components/containers/settings/settings-poster-overlays-container"),
          ),
        target: ["settings-poster-overlays-libraries"],
        when: ({ permissions }) => permissions.canManageCatalogSettings,
      },
      {
        id: "transcoding",
        titleKey: "tours.release0240.transcoding.title",
        bodyKey: "tours.release0240.transcoding.body",
        icon: "system",
        path: {
          section: "automation",
          hops: [
            {
              labelKey: "transcoding.title",
              target: ["root-sidebar-settings-shortcut", "transcoding"],
              route: "/automation/transcoding",
            },
          ],
        },
        load: () =>
          loadSettingsPage(
            () =>
              import("@/components/containers/settings/settings-transcoding-container"),
          ),
        target: ["settings-transcoding-workers"],
        when: ({ permissions, transcodingAvailable }) =>
          transcodingAvailable && permissions.canManageCatalogSettings,
      },
      {
        id: "jobs",
        titleKey: "tours.release0240.jobs.title",
        bodyKey: "tours.release0240.jobs.body",
        icon: "activity",
        path: {
          section: "automation",
          hops: [
            {
              labelKey: "nav.activity",
              target: ["root-sidebar-nav", "activity"],
              route: "/activity",
            },
          ],
        },
        load: () => import("@/components/containers/activity-container"),
        // The block hides when nothing runs, so the tour fills it.
        panel: { id: "runningJobs" },
        target: ["activity-running-jobs"],
        // Anyone else lands on the imports, which have no such block.
        when: ({ permissions }) =>
          permissions.canAccessActivity && permissions.canViewLibraryInternals,
      },
      {
        id: "notifications",
        titleKey: "tours.release0240.notifications.title",
        bodyKey: "tours.release0240.notifications.body",
        icon: "notifications",
        panel: {
          id: "notifications",
          opener: ["notification-center-trigger"],
        },
        target: ["notification-center-preview"],
      },
      {
        id: "appearance",
        titleKey: "tours.release0240.appearance.title",
        bodyKey: "tours.release0240.appearance.body",
        icon: "sparkles",
        path: {
          section: "system",
          hops: [
            {
              labelKey: "nav.settings",
              requesterLabelKey: "settings.profile",
              target: ["root-sidebar-nav", "settings"],
              route: "/settings/profile",
            },
          ],
        },
        load: () =>
          loadSettingsPage(
            () =>
              import("@/components/containers/settings/settings-profile-container"),
          ),
        target: ["profile-palette"],
      },
    ],
  },
];
