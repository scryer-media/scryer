import { CalendarClock, FileSliders } from "lucide-react";
import { useLocation } from "react-router";
import { LoadingMark } from "@/components/common/loading-mark";
import type { TranscodingSection } from "@/components/root/types";
import {
  RulePaneTabs,
  type RulePaneTab,
} from "@/components/views/settings/rule-pane-tabs";
import { TranscodeManagedFfmpegPanel } from "@/components/views/settings/transcoding/transcode-managed-ffmpeg-panel";
import { TranscodeProfilesPane } from "@/components/views/settings/transcoding/transcode-profiles-pane";
import { TranscodeSshHostsPane } from "@/components/views/settings/transcoding/transcode-ssh-hosts-pane";
import { TranscodeWorkersPanel } from "@/components/views/settings/transcoding/transcode-workers-panel";
import { TranscodingSettingsPane } from "@/components/views/settings/transcoding/transcoding-settings-pane";
import { useInstanceFeaturesLoaded } from "@/lib/context/instance-features-context";
import { useTranslate } from "@/lib/context/translate-context";
import { useAuth } from "@/lib/hooks/use-auth";
import {
  useTranscodingAvailable,
  useTranscodingDisabledByEnvironment,
} from "@/lib/hooks/use-transcoding-available";
import { APP_PERMISSIONS, hasAnyAppPermission } from "@/lib/utils/permissions";
import {
  buildTranscodingPath,
  transcodingSectionFromPath,
} from "@/lib/utils/routing";

const TRANSCODING_TABS: readonly RulePaneTab<TranscodingSection>[] = [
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
];

/** The Transcoding page: when encodes may run and where, and the profiles. */
export function SettingsTranscodingContainer() {
  const t = useTranslate();
  const { pathname } = useLocation();
  const { user } = useAuth();
  const available = useTranscodingAvailable();
  const disabledByEnvironment = useTranscodingDisabledByEnvironment();
  const featuresLoaded = useInstanceFeaturesLoaded();
  const canManage = hasAnyAppPermission(user, [
    APP_PERMISSIONS.manageCatalogSettings,
  ]);
  // SSH hosts are reached through proxy configurations, which only system
  // administrators can read; installing Scryer's ffmpeg and writing Expert
  // ffmpeg arguments are theirs too.
  const canManageSystem = hasAnyAppPermission(user, [
    APP_PERMISSIONS.manageSystemSettings,
  ]);
  const section = transcodingSectionFromPath(pathname);

  if (!featuresLoaded) {
    return (
      <div className="flex items-center gap-2 text-sm text-muted-foreground">
        <LoadingMark className="h-4 w-4" />
        {t("label.loading")}
      </div>
    );
  }
  if (disabledByEnvironment) {
    return (
      <p
        id="settings-transcoding-disabled-by-environment"
        className="text-sm text-muted-foreground"
      >
        {t("transcoding.disabledByEnvironment", {
          variable: "SCRYER_DISABLE_TRANSCODING",
        })}
      </p>
    );
  }
  if (!available) {
    return (
      <p
        id="settings-transcoding-unavailable"
        className="text-sm text-muted-foreground"
      >
        {t("transcoding.unavailable")}
      </p>
    );
  }

  return (
    <div id="settings-transcoding" className="space-y-5">
      <RulePaneTabs
        id="settings-transcoding-tabs"
        tabIdPrefix="settings-transcoding-tab"
        ariaLabel={t("transcoding.title")}
        tabs={TRANSCODING_TABS}
        activeSection={section}
      />
      {section === "profiles" ? (
        <TranscodeProfilesPane
          canManage={canManage}
          canManageSystem={canManageSystem}
        />
      ) : (
        <div className="space-y-4 text-sm">
          <TranscodingSettingsPane canManage={canManage} />
          <TranscodeWorkersPanel canManage={canManage} />
          {canManageSystem ? <TranscodeManagedFfmpegPanel /> : null}
          {canManageSystem ? (
            <TranscodeSshHostsPane canManageSystem={canManageSystem} />
          ) : null}
        </div>
      )}
    </div>
  );
}
