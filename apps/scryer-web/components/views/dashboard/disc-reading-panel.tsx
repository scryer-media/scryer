import { useCallback, useMemo, useState } from "react";
import { Link } from "react-router";
import { useClient } from "urql";

import { useOpticalImportForTitle } from "@/components/containers/optical-disc-import";
import { useOpticalDiscEject } from "@/components/containers/optical-discs-panel";
import { DashboardPanelLoad } from "@/components/views/dashboard-view";
import {
  OpticalDiscEntry,
  type OpticalDiscActions,
} from "@/components/views/optical/optical-disc-entry";
import {
  OpticalImportChips,
  OpticalReadProgressBar,
} from "@/components/views/optical/optical-import-row";
import { DashboardPanel, DashboardPanelEmpty } from "./dashboard-panel";
import { DASHBOARD_PANEL_ICONS } from "./dashboard-panel-icons";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { useTranslate } from "@/lib/context/translate-context";
import {
  opticalImportChangedSubscription,
  type OpticalDrive,
} from "@/lib/graphql/optical";
import { dashboardDiscReadingQuery } from "@/lib/graphql/queries";
import { transcodeWorkersChangedSubscription } from "@/lib/graphql/transcoding";
import { useRefreshOnChange } from "@/lib/hooks/use-refresh-on-change";
import { useTranscodingAvailable } from "@/lib/hooks/use-transcoding-available";
import {
  DISC_ASK_KEYS,
  discAsk,
  discImportsByNeed,
  drivesWaitingForInspection,
  type DashboardDiscImport,
} from "@/lib/utils/dashboard-disc-reading";
import type { DashboardTier } from "@/lib/utils/dashboard-layout";
import { selectorId } from "@/lib/utils/dom-ids";
import { groupOpticalDrivesByWorker } from "@/lib/utils/optical-drives";
import { opticalErrorMessage } from "@/lib/utils/optical-error-message";
import {
  opticalAttentionMessage,
  opticalImportFacts,
  opticalImportPresentation,
  opticalReadProgress,
} from "@/lib/utils/optical-import-status";
import { opticalTitleStagesLine } from "@/lib/utils/optical-import-titles";
import { opticalImportPath } from "@/lib/utils/routing";

type DiscReading = {
  opticalImports: { items: DashboardDiscImport[]; hasNextPage: boolean };
  opticalDrives: OpticalDrive[];
};

/** How many open imports a panel reads, newest first. */
const IMPORTS_LIMIT = 25;
const DISCS_PATH = "/activity/optical";
const ID = "dashboard-disc-reading";

/**
 * The discs in play: what each open import does or asks for, and the discs
 * nobody inspected yet. Mounted only for a placed panel, and reads nothing
 * while transcoding is off.
 */
export function DiscReadingPanel({ tier }: { tier: DashboardTier }) {
  const t = useTranslate();
  if (!useTranscodingAvailable()) {
    return (
      <DashboardPanel
        icon={DASHBOARD_PANEL_ICONS["disc-reading"]}
        title={t("dashboard.discReading")}
      >
        <DashboardPanelEmpty message={t("dashboard.transcodingOff")} />
      </DashboardPanel>
    );
  }
  return <DiscReadingContent tier={tier} />;
}

function DiscReadingContent({ tier }: { tier: DashboardTier }) {
  const t = useTranslate();
  const client = useClient();
  const [data, setData] = useState<DiscReading | null>(null);
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(async () => {
    const result = await client
      .query<DiscReading>(
        dashboardDiscReadingQuery,
        { first: IMPORTS_LIMIT },
        { requestPolicy: "network-only" },
      )
      .toPromise();
    if (result.error || !result.data) {
      setError(opticalErrorMessage(result.error, t, t("status.failedToLoad")));
      return;
    }
    setData(result.data);
    setError(null);
  }, [client, t]);

  const read = useRefreshOnChange({
    subscription: opticalImportChangedSubscription,
    requestKey: "opticalImportChanged.dashboardDiscReading",
    refresh: load,
  });
  // Drives arrive with each worker check-in, which rings this change.
  useRefreshOnChange({
    subscription: transcodeWorkersChangedSubscription,
    requestKey: "transcodeWorkersChanged.dashboardDiscReading",
    refresh: read,
  });

  const imports = useMemo(
    () => discImportsByNeed(data?.opticalImports.items ?? []),
    [data],
  );
  const waiting = useMemo(
    () =>
      data
        ? groupOpticalDrivesByWorker(
            drivesWaitingForInspection(
              data.opticalDrives,
              data.opticalImports.items,
            ),
          )
        : [],
    [data],
  );
  const importFlow = useOpticalImportForTitle(() => void read());
  const { ejecting, eject } = useOpticalDiscEject();
  // Whoever is shown the drives may import from them.
  const discActions: OpticalDiscActions = {
    inspecting: importFlow.inspecting,
    ejecting,
    cancelling: importFlow.cancelling,
    onImport: (drive) => void importFlow.inspect(drive, null),
    onContinue: (importId) => importFlow.view(importId, null),
    onCancel: importFlow.askCancel,
    onEject: (drive) => void eject(drive),
  };
  const needsYou = imports.filter((row) => discAsk(row) !== null).length;
  const more = data?.opticalImports.hasNextPage ?? false;

  // The dialog outlives its disc's row, which goes once the import is open.
  return (
    <>
      <DashboardPanelLoad
        state={{
          loading: data === null && error === null,
          ready: data !== null,
          error,
        }}
      >
        <DashboardPanel
          icon={DASHBOARD_PANEL_ICONS["disc-reading"]}
          title={t("dashboard.discReading")}
          count={more ? null : imports.length}
          pills={
            needsYou > 0 ? (
              <Badge
                id={selectorId(ID, "needs-you")}
                tone="warning"
                className="tabular-nums"
              >
                {t("optical.progress.needsYou")}: {needsYou}
              </Badge>
            ) : null
          }
          linkTo={DISCS_PATH}
          linkLabel={t("activity.optical")}
          bodyClassName="overflow-y-auto"
        >
          {imports.length === 0 && waiting.length === 0 ? (
            <DashboardPanelEmpty
              message={t(
                data?.opticalDrives.length === 0
                  ? "optical.noDrives"
                  : "dashboard.discReadingEmpty",
              )}
            />
          ) : (
            <ul id={selectorId(ID, "list")} className="divide-y divide-border">
              {imports.map((row) => (
                <DiscImportRow key={row.id} row={row} tier={tier} />
              ))}
              {waiting.flatMap(({ drives }) =>
                drives.map((drive, index) => (
                  <OpticalDiscEntry
                    key={drive.id}
                    id={selectorId(ID, "drive", drive.id)}
                    drive={drive}
                    index={index}
                    openImport={null}
                    showWorker
                    actions={discActions}
                  />
                )),
              )}
            </ul>
          )}
          {more ? (
            <p
              id={selectorId(ID, "more")}
              className="px-3 py-2 text-[11px] text-[var(--scry-muted)]"
            >
              {t("dashboard.discReadingMore")}
            </p>
          ) : null}
        </DashboardPanel>
      </DashboardPanelLoad>
      {importFlow.dialog}
    </>
  );
}

function DiscImportRow({
  row,
  tier,
}: {
  row: DashboardDiscImport;
  tier: DashboardTier;
}) {
  const t = useTranslate();
  // The readers tried only choose between retries, which the dialog offers.
  const facts = opticalImportFacts(row);
  const presentation = opticalImportPresentation(facts);
  const progress = opticalReadProgress(facts);
  const attention = opticalAttentionMessage(presentation.attentionCode, t);
  const stages = opticalTitleStagesLine(row.progress.stageCounts, t);
  const ask = discAsk(row);
  const disc = row.discLabel ?? t("optical.import.unlabelled");
  const name = row.titleName ? `${disc} · ${row.titleName}` : disc;
  const action = t(ask ? DISC_ASK_KEYS[ask] : "optical.action.view");
  return (
    <li
      id={selectorId(ID, "import", row.id)}
      data-ask={ask ?? undefined}
      className="min-w-0 space-y-1 px-3 py-2"
    >
      <div className="flex min-w-0 items-center gap-2">
        <span
          className="min-w-0 flex-1 truncate text-[12px] font-medium text-[var(--scry-ink2)]"
          title={name}
        >
          {name}
        </span>
        <Button asChild size="xs" variant={ask ? "primary" : "outline"}>
          <Link
            to={opticalImportPath(row.id)}
            aria-label={`${action}: ${disc}`}
          >
            {action}
          </Link>
        </Button>
      </div>
      <OpticalImportChips
        overall={row.progress.state}
        presentation={presentation}
      />
      {progress ? <OpticalReadProgressBar progress={progress} /> : null}
      {tier !== "compact" && row.readAttempts ? (
        <p className="text-[11px] tabular-nums text-[var(--scry-muted)]">
          {t("optical.attempt.of", {
            attempt: row.readAttempts.attempt,
            most: row.readAttempts.mostAttempts,
          })}
        </p>
      ) : null}
      {stages ? (
        <p className="text-[11px] text-[var(--scry-muted)]">{stages}</p>
      ) : null}
      {attention ? (
        <p className="text-[11px] text-[var(--scry-warning-text)]">
          {attention}
        </p>
      ) : null}
    </li>
  );
}
