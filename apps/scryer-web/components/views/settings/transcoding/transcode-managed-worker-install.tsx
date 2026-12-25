import { Download, RefreshCw } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { useClient } from "urql";
import { InfoHelp } from "@/components/common/info-help";
import { LoadingMark } from "@/components/common/loading-mark";
import { SettingsToggleSwitch } from "@/components/common/settings-toggle-switch";
import { Button } from "@/components/ui/button";
import { STATUS_TONE_CLASS } from "@/components/views/settings/transcoding/transcode-section-card";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import {
  checkTranscodeManagedWorkerUpdateMutation,
  installTranscodeManagedWorkerMutation,
  setTranscodeManagedWorkerAutoUpdateMutation,
  transcodeManagedWorkerQuery,
  updateTranscodeManagedWorkerMutation,
  type TranscodeManagedWorker,
} from "@/lib/graphql/transcoding";
import { cn } from "@/lib/utils";
import { toCount } from "@/lib/location-operations";
import { formatBytes } from "@/lib/utils/activity-utils";
import { formatUiDateTime } from "@/lib/utils/date-format";
import {
  transcodeErrorMessage,
  transcodeManagedFfmpegFailureMessage,
  transcodeManagedWorkerHeldMessage,
} from "@/lib/utils/transcode-error-message";

/** How often a running install is followed while the tab is visible. */
const PROGRESS_POLL_MS = 2000;

const ID = "settings-transcoding-managed-worker";

type Mutation =
  | "installTranscodeManagedWorker"
  | "checkTranscodeManagedWorkerUpdate"
  | "updateTranscodeManagedWorker"
  | "setTranscodeManagedWorkerAutoUpdate";

const MUTATIONS: Record<Mutation, string> = {
  installTranscodeManagedWorker: installTranscodeManagedWorkerMutation,
  checkTranscodeManagedWorkerUpdate: checkTranscodeManagedWorkerUpdateMutation,
  updateTranscodeManagedWorker: updateTranscodeManagedWorkerMutation,
  setTranscodeManagedWorkerAutoUpdate:
    setTranscodeManagedWorkerAutoUpdateMutation,
};

/**
 * The transcode worker Scryer installs for this machine: its installed
 * release, an install or update running, and how the last one went. Scryer
 * installs it on its own while transcoding on this machine is on; the
 * buttons start one now. A running install is followed while the tab is
 * visible.
 */
export function TranscodeManagedWorkerInstall() {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const dateTimeFormat = useUiDateTimeFormat();
  const [state, setState] = useState<TranscodeManagedWorker | null>(null);
  const [busy, setBusy] = useState(false);

  const read = useCallback(async () => {
    const { data, error } = await client
      .query<{ transcodeManagedWorker?: TranscodeManagedWorker | null }>(
        transcodeManagedWorkerQuery,
        {},
        { requestPolicy: "network-only" },
      )
      .toPromise();
    if (error) throw error;
    return data?.transcodeManagedWorker ?? null;
  }, [client]);

  useEffect(() => {
    let cancelled = false;
    read()
      .then((next) => {
        if (!cancelled) setState(next);
      })
      .catch((error: unknown) => {
        if (!cancelled) {
          setGlobalStatus(
            transcodeErrorMessage(error, t, t("status.failedToLoad")),
            { level: "ERROR" },
          );
        }
      });
    return () => {
      cancelled = true;
    };
  }, [read, setGlobalStatus, t]);

  // Follow a running install. Polling pauses while the tab is hidden and
  // reads once on return.
  const installing = Boolean(state?.progress);
  useEffect(() => {
    if (!installing) return;
    let cancelled = false;
    const check = async () => {
      if (document.hidden) return;
      try {
        const next = await read();
        if (!cancelled && next) setState(next);
      } catch {
        // The next tick tries again; a lasting failure shows on reload.
      }
    };
    const timer = window.setInterval(() => void check(), PROGRESS_POLL_MS);
    const onVisible = () => {
      if (!document.hidden) void check();
    };
    document.addEventListener("visibilitychange", onVisible);
    return () => {
      cancelled = true;
      window.clearInterval(timer);
      document.removeEventListener("visibilitychange", onVisible);
    };
  }, [installing, read]);

  const run = useCallback(
    async (
      mutation: Mutation,
      variables: Record<string, unknown>,
      success: string | null,
    ) => {
      setBusy(true);
      try {
        const { data, error } = await client
          .mutation<Partial<Record<Mutation, TranscodeManagedWorker | null>>>(
            MUTATIONS[mutation],
            variables,
          )
          .toPromise();
        if (error) throw error;
        const next = data?.[mutation] ?? null;
        if (next) setState(next);
        if (success) setGlobalStatus(success, { level: "SUCCESS" });
      } catch (error) {
        setGlobalStatus(
          transcodeErrorMessage(error, t, t("status.failedToUpdate")),
          { level: "ERROR" },
        );
      } finally {
        setBusy(false);
      }
    },
    [client, setGlobalStatus, t],
  );

  if (!state) return null;

  if (!state.target) {
    return (
      <div id={ID} className="space-y-1 pb-4">
        <p className="text-sm font-medium text-foreground">
          {t("transcoding.managedWorker.heading")}
        </p>
        <p
          id={`${ID}-unavailable`}
          className={cn("text-sm", STATUS_TONE_CLASS.warn)}
        >
          {t("transcoding.managedWorker.unavailable")}
        </p>
      </div>
    );
  }

  const disabled = busy || installing;
  const { progress, lastFailure } = state;
  const progressText = progress
    ? progress.phase === "DOWNLOADING"
      ? t("transcoding.managedFfmpeg.phase.downloading", {
          version: progress.version,
          downloaded: formatBytes(progress.downloadedBytes),
          total:
            toCount(progress.totalBytes) > 0
              ? formatBytes(progress.totalBytes)
              : "?",
        })
      : progress.phase === "UNPACKING"
        ? t("transcoding.managedFfmpeg.phase.unpacking", {
            version: progress.version,
          })
        : t("transcoding.managedFfmpeg.phase.verifying", {
            version: progress.version,
          })
    : null;
  const installButton = (labelKey: string, version: string) => (
    <Button
      id={`${ID}-install`}
      type="button"
      size="sm"
      disabled={disabled}
      onClick={() =>
        void run(
          "installTranscodeManagedWorker",
          {},
          t("transcoding.managedWorker.installStarted"),
        )
      }
    >
      <Download className="h-4 w-4" />
      {t(labelKey, { version })}
    </Button>
  );

  return (
    <div id={ID} className="space-y-3 pb-4">
      <div className="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
        <div className="min-w-0 flex-1 space-y-1">
          <p className="text-sm font-medium text-foreground">
            {t("transcoding.managedWorker.heading")}
          </p>
          <p
            id={`${ID}-version`}
            data-installed-version={state.installedVersion ?? ""}
            className="text-sm text-foreground"
          >
            {state.installedVersion
              ? t("transcoding.managedFfmpeg.installed", {
                  version: state.installedVersion,
                })
              : t("transcoding.managedFfmpeg.notInstalled")}
          </p>
          {!state.installedVersion ? (
            <p id={`${ID}-waiting`} className="text-xs text-muted-foreground">
              {t("transcoding.managedWorker.waiting")}
            </p>
          ) : null}
          {state.path ? (
            <p className="break-all font-mono text-xs text-[var(--scry-ink2)]">
              {state.path}
            </p>
          ) : null}
          {state.installedVersion ? (
            <p
              id={`${ID}-update-state`}
              className={cn(
                "text-xs",
                state.updateVersion
                  ? STATUS_TONE_CLASS.warn
                  : "text-muted-foreground",
              )}
            >
              {state.updateVersion
                ? t("transcoding.managedFfmpeg.updateAvailable", {
                    version: state.updateVersion,
                  })
                : t("transcoding.managedFfmpeg.upToDate")}
              {state.lastCheckedAt
                ? ` ${t("transcoding.managedFfmpeg.lastChecked", {
                    time: formatUiDateTime(state.lastCheckedAt, dateTimeFormat),
                  })}`
                : null}
            </p>
          ) : null}
          {state.heldReason && !progress ? (
            <p
              id={`${ID}-held`}
              data-code={state.heldReason}
              className={cn("text-xs", STATUS_TONE_CLASS.bad)}
              role="alert"
            >
              {transcodeManagedWorkerHeldMessage(state, t)}
            </p>
          ) : null}
          {state.installedVersion && state.binaryMissing ? (
            <p
              id={`${ID}-binary-missing`}
              className={cn("text-xs", STATUS_TONE_CLASS.bad)}
              role="alert"
            >
              {t("transcoding.managedWorker.binaryMissing")}
            </p>
          ) : null}
        </div>
        <div className="flex shrink-0 flex-col items-start gap-3 sm:items-end">
          <div className="flex flex-wrap gap-2 sm:justify-end">
            {!state.installedVersion || state.heldReason ? (
              installButton(
                "transcoding.managedWorker.install",
                state.defaultVersion,
              )
            ) : state.updateVersion ? (
              <Button
                id={`${ID}-update`}
                type="button"
                size="sm"
                disabled={disabled}
                onClick={() =>
                  void run(
                    "updateTranscodeManagedWorker",
                    {},
                    t("transcoding.managedWorker.updateStarted"),
                  )
                }
              >
                <Download className="h-4 w-4" />
                {t("transcoding.managedFfmpeg.update", {
                  version: state.updateVersion,
                })}
              </Button>
            ) : (
              <>
                <Button
                  id={`${ID}-check`}
                  type="button"
                  size="sm"
                  variant="outline"
                  disabled={disabled}
                  onClick={() =>
                    void run("checkTranscodeManagedWorkerUpdate", {}, null)
                  }
                >
                  <RefreshCw className="h-4 w-4" />
                  {t("transcoding.managedFfmpeg.check")}
                </Button>
                {state.binaryMissing
                  ? installButton(
                      "transcoding.managedFfmpeg.reinstall",
                      state.installedVersion,
                    )
                  : null}
              </>
            )}
          </div>
          <span className="flex items-center gap-2 text-sm font-medium leading-none">
            <label htmlFor={`${ID}-auto-update`}>
              {t("transcoding.managedFfmpeg.autoUpdate")}
            </label>
            <InfoHelp
              text={t("transcoding.managedWorker.autoUpdateHelp")}
              ariaLabel={t("transcoding.managedFfmpeg.autoUpdate")}
            />
            <SettingsToggleSwitch
              id={`${ID}-auto-update`}
              checked={state.autoUpdate}
              disabled={busy}
              onChange={(enabled) =>
                void run(
                  "setTranscodeManagedWorkerAutoUpdate",
                  { enabled },
                  null,
                )
              }
            />
          </span>
        </div>
      </div>

      {progressText ? (
        <p
          id={`${ID}-progress`}
          className="flex items-center gap-2 text-sm text-foreground"
          role="status"
        >
          <LoadingMark className="h-4 w-4" />
          {progressText}
        </p>
      ) : null}

      {lastFailure && !progress ? (
        <p
          id={`${ID}-failure`}
          data-code={lastFailure.code}
          className={cn("text-sm", STATUS_TONE_CLASS.bad)}
          role="alert"
        >
          {t("transcoding.managedFfmpeg.lastFailure", {
            time: formatUiDateTime(lastFailure.at, dateTimeFormat),
            reason: transcodeManagedFfmpegFailureMessage(lastFailure, t),
          })}
        </p>
      ) : null}
    </div>
  );
}
