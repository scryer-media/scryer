import { userFacingGraphQlErrorMessage } from "../../lib/graphql/error-message.ts";

import { PageHeader } from "@/components/common/page-header";
import { memo, type ReactNode, useCallback, useEffect, useState } from "react";
import { useClient } from "urql";
import {
  Recycle,
  ScrollText,
  Server,
  TextSearch,
  Timer,
  type LucideIcon,
} from "lucide-react";
import { SystemLogsView, SystemView } from "@/components/views/system-view";
import { SystemAuditContainer } from "@/components/containers/system-audit-container";
import { SystemJobsContainer } from "@/components/containers/system-jobs-container";
import { SettingsRecycleBinContainer } from "@/components/containers/settings/settings-recycle-bin-container";
import { systemHealthQuery } from "@/lib/graphql/queries";
import type { SystemHealth } from "@/components/root/types";
import { useTranslate } from "@/lib/context/translate-context";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { PAGE_GUTTER_CLASS } from "@/lib/utils/panel-styles";
import type { LogsSection, SystemSection } from "@/components/root/types";

function SystemPageFrame({
  breadcrumbLabel,
  children,
  icon: Icon,
  maxWidthClass = "max-w-[1280px]",
  title,
}: {
  breadcrumbLabel: string;
  children: ReactNode;
  icon: LucideIcon;
  maxWidthClass?: string;
  title: string;
}) {
  const t = useTranslate();

  return (
    <div className="min-w-0 flex-1 bg-transparent">
      <div
        className={`mx-auto w-full ${maxWidthClass} ${PAGE_GUTTER_CLASS} md:pb-[60px]`}
      >
        <PageHeader
          trail={[t("nav.group.system")]}
          crumb={breadcrumbLabel}
          icon={Icon}
          title={title}
        />
        {children}
      </div>
    </div>
  );
}

export const SystemContainer = memo(function SystemContainer({
  systemSection,
  scryerVersion,
}: {
  systemSection: SystemSection | LogsSection;
  scryerVersion: string | null;
}) {
  const setGlobalStatus = useGlobalStatus();
  const t = useTranslate();
  const client = useClient();
  const [systemHealth, setSystemHealth] = useState<SystemHealth | null>(null);
  const [systemLoading, setSystemLoading] = useState(false);

  const refreshSystem = useCallback(async () => {
    setSystemLoading(true);
    try {
      const { data, error } = await client
        .query(systemHealthQuery, {})
        .toPromise();
      if (error) throw error;
      setSystemHealth(data?.systemHealth ?? null);
      setGlobalStatus(
        data?.systemHealth?.serviceReady
          ? t("system.loaded")
          : t("system.notReady"),
      );
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
        { level: "ERROR" },
      );
    } finally {
      setSystemLoading(false);
    }
  }, [client, setGlobalStatus, t]);

  useEffect(() => {
    if (systemSection !== "overview") {
      return;
    }
    void refreshSystem();
  }, [refreshSystem, systemSection]);

  if (systemSection === "jobs") {
    return (
      <SystemPageFrame
        breadcrumbLabel={t("jobs.title")}
        icon={Timer}
        maxWidthClass="max-w-[1680px]"
        title={t("jobs.title")}
      >
        <SystemJobsContainer />
      </SystemPageFrame>
    );
  }
  if (systemSection === "logs") {
    return (
      <SystemPageFrame
        breadcrumbLabel={t("nav.serviceLogs")}
        icon={ScrollText}
        maxWidthClass="max-w-[1600px]"
        title={t("nav.serviceLogs")}
      >
        <SystemLogsView />
      </SystemPageFrame>
    );
  }
  if (systemSection === "audit") {
    return (
      <SystemPageFrame
        breadcrumbLabel={t("nav.auditLogs")}
        icon={TextSearch}
        maxWidthClass="max-w-[1520px]"
        title={t("nav.auditLogs")}
      >
        <SystemAuditContainer />
      </SystemPageFrame>
    );
  }
  if (systemSection === "recycleBin") {
    return (
      <SystemPageFrame
        breadcrumbLabel={t("settings.recycleBin")}
        icon={Recycle}
        maxWidthClass="max-w-[1520px]"
        title={t("settings.recycleBin")}
      >
        <SettingsRecycleBinContainer />
      </SystemPageFrame>
    );
  }

  const systemTitle = t("system.title");

  return (
    <SystemPageFrame
      breadcrumbLabel={t("system.title")}
      icon={Server}
      title={systemTitle}
    >
      <SystemView
        scryerVersion={scryerVersion}
        state={{
          systemHealth,
          systemLoading,
          refreshSystem,
        }}
      />
    </SystemPageFrame>
  );
});
