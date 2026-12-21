import { LayoutTemplate, ListPlus, RefreshCw } from "lucide-react";
import type { SettingsSection } from "@/components/root/types";
import type { RulePaneTab } from "@/components/views/settings/rule-pane-tabs";
import { buildViewPath } from "@/lib/utils/routing";

/// The Overlays page's tabs as both the page and the sidebar draw them. Each
/// is its own settings section, so it keeps its own address.
export const POSTER_OVERLAY_TABS: readonly RulePaneTab<SettingsSection>[] = [
  {
    section: "posterOverlays",
    labelKey: "settings.overlays.navTemplates",
    icon: LayoutTemplate,
    to: buildViewPath("settings", "posterOverlays"),
  },
  {
    section: "posterOverlayCollections",
    labelKey: "settings.overlays.navCollections",
    icon: ListPlus,
    to: buildViewPath("settings", "posterOverlayCollections"),
  },
  {
    section: "posterOverlaySync",
    labelKey: "settings.overlays.navSync",
    icon: RefreshCw,
    to: buildViewPath("settings", "posterOverlaySync"),
  },
];

export function isPosterOverlaysSection(section: SettingsSection): boolean {
  return POSTER_OVERLAY_TABS.some((tab) => tab.section === section);
}
