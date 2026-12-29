import type {
  SettingsSection,
  ViewId,
  WantedSection,
} from "@/components/root/types";

/**
 * Parts of Scryer an administrator can hide in the web app for the whole
 * instance (Settings → General). Hiding only changes what the app offers:
 * the server keeps doing whatever is set up, and nothing saved changes.
 */
export const SUBSYSTEM_IDS = [
  "SUBTITLES",
  "POSTER_OVERLAYS",
  "TRANSCODING",
  "POST_PROCESSING",
  "LISTS",
  "PROXIES",
] as const;

export type Subsystem = (typeof SUBSYSTEM_IDS)[number];

export type SubsystemDefinition = {
  id: Subsystem;
  /** Existing navigation label for the subsystem. */
  labelKey: string;
  /** Settings pages that belong to it. */
  settingsSections: readonly SettingsSection[];
  /** Top-level views that belong to it. */
  views: readonly ViewId[];
  /** Tabs of the Wanted page that belong to it. */
  wantedSections: readonly WantedSection[];
  /** Route commands (command palette and search) that open it. */
  routeCommandIds: readonly string[];
};

export const SUBSYSTEM_REGISTRY: readonly SubsystemDefinition[] = [
  {
    id: "SUBTITLES",
    labelKey: "settings.subtitles",
    settingsSections: ["subtitles"],
    views: [],
    wantedSections: ["subtitles"],
    routeCommandIds: ["settings-subtitles", "wanted-subtitles"],
  },
  {
    id: "POSTER_OVERLAYS",
    labelKey: "settings.overlays.title",
    settingsSections: [
      "posterOverlays",
      "posterOverlayCollections",
      "posterOverlaySync",
    ],
    views: [],
    wantedSections: [],
    routeCommandIds: ["settings-poster-overlays"],
  },
  {
    id: "TRANSCODING",
    labelKey: "transcoding.title",
    settingsSections: ["transcoding"],
    views: [],
    wantedSections: [],
    routeCommandIds: ["settings-transcoding"],
  },
  {
    id: "POST_PROCESSING",
    labelKey: "settings.postProcessing",
    settingsSections: ["post-processing"],
    views: [],
    wantedSections: [],
    routeCommandIds: ["settings-post-processing"],
  },
  {
    id: "LISTS",
    labelKey: "nav.lists",
    settingsSections: [],
    views: ["lists"],
    wantedSections: [],
    routeCommandIds: ["lists", "lists-exclusions"],
  },
  {
    id: "PROXIES",
    labelKey: "settings.proxies",
    settingsSections: ["proxies"],
    views: [],
    wantedSections: [],
    routeCommandIds: ["settings-proxies"],
  },
];

export type HiddenSubsystems = ReadonlySet<Subsystem>;

export const NO_HIDDEN_SUBSYSTEMS: HiddenSubsystems = new Set<Subsystem>();

/** The hidden set from the server's list; values this build does not know are dropped. */
export function hiddenSubsystemsFrom(
  values: readonly string[],
): HiddenSubsystems {
  const hidden = new Set<Subsystem>();
  for (const id of SUBSYSTEM_IDS) {
    if (values.includes(id)) hidden.add(id);
  }
  return hidden.size === 0 ? NO_HIDDEN_SUBSYSTEMS : hidden;
}

function anyHidden(
  hidden: HiddenSubsystems,
  owns: (definition: SubsystemDefinition) => boolean,
): boolean {
  if (hidden.size === 0) return false;
  return SUBSYSTEM_REGISTRY.some(
    (definition) => hidden.has(definition.id) && owns(definition),
  );
}

/** Whether a settings page belongs to a hidden subsystem. */
export function isSettingsSectionHidden(
  section: SettingsSection,
  hidden: HiddenSubsystems,
): boolean {
  return anyHidden(hidden, (definition) =>
    definition.settingsSections.includes(section),
  );
}

/** Whether a top-level view belongs to a hidden subsystem. */
export function isViewHidden(view: ViewId, hidden: HiddenSubsystems): boolean {
  return anyHidden(hidden, (definition) => definition.views.includes(view));
}

/** Whether a tab of the Wanted page belongs to a hidden subsystem. */
export function isWantedSectionHidden(
  section: WantedSection,
  hidden: HiddenSubsystems,
): boolean {
  return anyHidden(hidden, (definition) =>
    definition.wantedSections.includes(section),
  );
}

/**
 * Whether an address opens a page of a hidden subsystem. The settings and
 * wanted sections count only on the view they belong to: a route carries a
 * default for each of them on every other view.
 */
export function isRouteHidden(
  route: {
    view: ViewId;
    settingsSection: SettingsSection;
    wantedSection: WantedSection;
  },
  hidden: HiddenSubsystems,
): boolean {
  return (
    isViewHidden(route.view, hidden) ||
    (route.view === "settings" &&
      isSettingsSectionHidden(route.settingsSection, hidden)) ||
    (route.view === "wanted" &&
      isWantedSectionHidden(route.wantedSection, hidden))
  );
}

/** Whether a route command opens a hidden subsystem. */
export function isRouteCommandHidden(
  commandId: string,
  hidden: HiddenSubsystems,
): boolean {
  return anyHidden(hidden, (definition) =>
    definition.routeCommandIds.includes(commandId),
  );
}
