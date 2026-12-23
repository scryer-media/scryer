import { CalendarClock, Disc3, FileSliders } from "lucide-react";
import type { TranscodingSection } from "@/components/root/types";
import type { RulePaneTab } from "@/components/views/settings/rule-pane-tabs";
import { buildTranscodingPath } from "@/lib/utils/routing";

/// The Transcoding page's tabs as both the page and the sidebar draw them.
export const TRANSCODING_TABS: readonly RulePaneTab<TranscodingSection>[] = [
  {
    section: "settings",
    labelKey: "transcoding.tab.settings",
    icon: CalendarClock,
    to: buildTranscodingPath("settings"),
  },
  {
    section: "profiles",
    labelKey: "transcoding.tab.profiles",
    icon: FileSliders,
    to: buildTranscodingPath("profiles"),
  },
  {
    section: "optical",
    labelKey: "transcoding.tab.optical",
    icon: Disc3,
    to: buildTranscodingPath("optical"),
  },
];
