import type { LucideIcon } from "lucide-react";
import { Database, KeyRound, Search, Upload } from "lucide-react";
import type { IndexerSettingsTab } from "@/components/root/types";

/// The Indexers page's tabs as both the page tabs and the sidebar subnav draw
/// them, so the two always show the same label and icon.
export const INDEXER_SETTINGS_TAB_ITEMS: Record<
  IndexerSettingsTab,
  { labelKey: string; icon: LucideIcon }
> = {
  indexers: { labelKey: "settings.indexers", icon: Database },
  search: { labelKey: "settings.indexerSearch", icon: Search },
  clients: { labelKey: "settings.indexerClients", icon: KeyRound },
  seedingProfiles: { labelKey: "settings.seedingProfiles", icon: Upload },
};
