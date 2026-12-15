import { Download, RefreshCw } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { useClient } from "urql";
import { LoadingMark } from "@/components/common/loading-mark";
import { SettingsToggleSwitch } from "@/components/common/settings-toggle-switch";
import { Button } from "@/components/ui/button";
import { Label } from "@/components/ui/label";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import {
  checkTranscodeManagedFfmpegUpdateMutation,
  installTranscodeManagedFfmpegMutation,
  setTranscodeLocalFfmpegEnabledMutation,
  setTranscodeManagedFfmpegAutoUpdateMutation,
  transcodeManagedFfmpegQuery,
  updateTranscodeManagedFfmpegMutation,
  type TranscodeManagedFfmpeg,
} from "@/lib/graphql/transcoding";
import { formatBytes } from "@/lib/utils/activity-utils";
import { formatUiDateTime } from "@/lib/utils/date-format";
import {
  localFfmpegSwitch,
  localFfmpegSwitchVariables,
} from "@/lib/utils/transcode-local-ffmpeg-switch";
import {
  transcodeErrorMessage,
  transcodeManagedFfmpegFailureMessage,
} from "@/lib/utils/transcode-error-message";

/** How often a running install is followed while the tab is visible. */
const PROGRESS_POLL_MS = 2000;

type Mutation =
  | "installTranscodeManagedFfmpeg"
  | "checkTranscodeManagedFfmpegUpdate"
  | "updateTranscodeManagedFfmpeg"
  | "setTranscodeManagedFfmpegAutoUpdate"
  | "setTranscodeLocalFfmpegEnabled";

const MUTATIONS: Record<Mutation, string> = {
  installTranscodeManagedFfmpeg: installTranscodeManagedFfmpegMutation,
  checkTranscodeManagedFfmpegUpdate: checkTranscodeManagedFfmpegUpdateMutation,
  updateTranscodeManagedFfmpeg: updateTranscodeManagedFfmpegMutation,
  setTranscodeManagedFfmpegAutoUpdate:
    setTranscodeManagedFfmpegAutoUpdateMutation,
  setTranscodeLocalFfmpegEnabled: setTranscodeLocalFfmpegEnabledMutation,
};

/**
 * Scryer's own ffmpeg build: install it, see the installed release, look for
 * and install a newer one, choose whether newer releases install
 * themselves, and turn it on or off as a transcode executor. Installs run on the server; the panel follows one while the
 * tab is visible.
 */
export function TranscodeManagedFfmpegPanel() {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const dateTimeFormat = useUiDateTimeFormat();
  const [state, setState] = useState<TranscodeManagedFfmpeg | null>(null);
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);

  const read = useCallback(async () => {
    const { data, error } = await client
      .query<{ transcodeManagedFfmpeg?: TranscodeManagedFfmpeg | null }>(
        transcodeManagedFfmpegQuery,
        {},
        { requestPolicy: "network-only" },
      )
      .toPromise();
    if (error) throw error;
    return data?.transcodeManagedFfmpeg ?? null;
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
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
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
          .mutation<Partial<Record<Mutation, TranscodeManagedFfmpeg | null>>>(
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

  const header = (
    <div className="space-y-1">
      <h2 className="text-sm font-semibold text-foreground">
        {t("transcoding.managedFfmpeg.title")}
      </h2>
      <p className="max-w-[640px] text-xs text-muted-foreground">
        {t("transcoding.managedFfmpeg.help")}
      </p>
    </div>
  );

  if (loading || !state) {
    return (
      <section id="settings-transcoding-managed-ffmpeg" className="space-y-4">
        {header}
        {loading ? (
          <div className="flex items-center gap-2 text-sm text-muted-foreground">
            <LoadingMark className="h-4 w-4" />
            {t("label.loading")}
          </div>
        ) : null}
      </section>
    );
  }

  if (!state.target) {
    return (
      <section id="settings-transcoding-managed-ffmpeg" className="space-y-4">
        {header}
        <p
          id="settings-transcoding-managed-ffmpeg-unavailable"
          className="text-sm text-muted-foreground"
        >
          {t("transcoding.managedFfmpeg.unavailable")}
        </p>
      </section>
    );
  }

  const disabled = busy || installing;
  const localSwitch = localFfmpegSwitch(state);
  const { progress, lastFailure, lingering } = state;
  const progressText = progress
    ? progress.phase === "DOWNLOADING"
      ? t("transcoding.managedFfmpeg.phase.downloading", {
          version: progress.version,
          downloaded: formatBytes(progress.downloadedBytes),
          total:
            progress.totalBytes > 0 ? formatBytes(progress.totalBytes) : "?",
        })
      : progress.phase === "UNPACKING"
        ? t("transcoding.managedFfmpeg.phase.unpacking", {
            version: progress.version,
          })
        : t("transcoding.managedFfmpeg.phase.verifying", {
            version: progress.version,
          })
    : null;

  return (
    <section
      id="settings-transcoding-managed-ffmpeg"
      className="max-w-[960px] space-y-4"
    >
      {header}

      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="space-y-1">
          <p
            id="settings-transcoding-managed-ffmpeg-version"
            className="text-sm text-foreground"
          >
            {state.installedVersion
              ? t("transcoding.managedFfmpeg.installed", {
                  version: state.installedVersion,
                })
              : t("transcoding.managedFfmpeg.notInstalled")}
          </p>
          {state.path ? (
            <p className="break-all font-mono text-xs text-muted-foreground">
              {state.path}
            </p>
          ) : null}
          {state.installedVersion ? (
            <p
              id="settings-transcoding-managed-ffmpeg-update-state"
              className="text-xs text-muted-foreground"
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
          {state.installedVersion && state.binaryMissing ? (
            <p
              id="settings-transcoding-managed-ffmpeg-binary-missing"
              className="text-xs text-destructive"
              role="alert"
            >
              {t("transcoding.managedFfmpeg.binaryMissing")}
            </p>
          ) : null}
        </div>
        <div className="flex flex-wrap gap-2">
          {state.installedVersion ? (
            <>
              <Button
                id="settings-transcoding-managed-ffmpeg-check"
                type="button"
                size="sm"
                variant="outline"
                disabled={disabled}
                onClick={() =>
                  void run("checkTranscodeManagedFfmpegUpdate", {}, null)
                }
              >
                <RefreshCw className="h-4 w-4" />
                {t("transcoding.managedFfmpeg.check")}
              </Button>
              {state.updateVersion ? (
                <Button
                  id="settings-transcoding-managed-ffmpeg-update"
                  type="button"
                  size="sm"
                  disabled={disabled}
                  onClick={() =>
                    void run(
                      "updateTranscodeManagedFfmpeg",
                      {},
                      t("transcoding.managedFfmpeg.updateStarted"),
                    )
                  }
                >
                  <Download className="h-4 w-4" />
                  {t("transcoding.managedFfmpeg.update", {
                    version: state.updateVersion,
                  })}
                </Button>
              ) : state.binaryMissing ? (
                <Button
                  id="settings-transcoding-managed-ffmpeg-reinstall"
                  type="button"
                  size="sm"
                  disabled={disabled}
                  onClick={() =>
                    void run(
                      "installTranscodeManagedFfmpeg",
                      {},
                      t("transcoding.managedFfmpeg.installStarted"),
                    )
                  }
                >
                  <Download className="h-4 w-4" />
                  {t("transcoding.managedFfmpeg.reinstall", {
                    version: state.installedVersion,
                  })}
                </Button>
              ) : null}
            </>
          ) : (
            <Button
              id="settings-transcoding-managed-ffmpeg-install"
              type="button"
              size="sm"
              disabled={disabled}
              onClick={() =>
                void run(
                  "installTranscodeManagedFfmpeg",
                  {},
                  t("transcoding.managedFfmpeg.installStarted"),
                )
              }
            >
              <Download className="h-4 w-4" />
              {t("transcoding.managedFfmpeg.install", {
                version: state.defaultVersion,
              })}
            </Button>
          )}
        </div>
      </div>

      {progressText ? (
        <p
          id="settings-transcoding-managed-ffmpeg-progress"
          className="flex items-center gap-2 text-sm text-foreground"
          role="status"
        >
          <LoadingMark className="h-4 w-4" />
          {progressText}
        </p>
      ) : null}

      {lastFailure && !progress ? (
        <p
          id="settings-transcoding-managed-ffmpeg-failure"
          className="text-sm text-destructive"
          role="alert"
        >
          {t("transcoding.managedFfmpeg.lastFailure", {
            time: formatUiDateTime(lastFailure.at, dateTimeFormat),
            reason: transcodeManagedFfmpegFailureMessage(lastFailure, t),
          })}
        </p>
      ) : null}

      {lingering ? (
        <p
          id="settings-transcoding-managed-ffmpeg-lingering"
          className="text-sm text-destructive"
          role="alert"
        >
          {lingering.pid === null
            ? t("transcoding.managedFfmpeg.lingering", {
                time: formatUiDateTime(lingering.since, dateTimeFormat),
              })
            : t("transcoding.managedFfmpeg.lingeringPid", {
                time: formatUiDateTime(lingering.since, dateTimeFormat),
                pid: lingering.pid,
              })}
        </p>
      ) : null}

      {localSwitch.shown ? (
        <div className="flex flex-col gap-3 border-t border-border pt-4 sm:flex-row sm:items-center sm:justify-between">
          <div className="space-y-1">
            <Label htmlFor="settings-transcoding-managed-ffmpeg-enabled">
              {t("transcoding.managedFfmpeg.enabled")}
            </Label>
            <p className="max-w-[560px] text-xs text-muted-foreground">
              {t(localSwitch.helpKey)}
            </p>
          </div>
          <SettingsToggleSwitch
            id="settings-transcoding-managed-ffmpeg-enabled"
            checked={localSwitch.checked}
            disabled={busy}
            onChange={(checked) =>
              void run(
                "setTranscodeLocalFfmpegEnabled",
                localFfmpegSwitchVariables(checked),
                null,
              )
            }
          />
        </div>
      ) : null}

      <div className="flex flex-col gap-3 border-t border-border pt-4 sm:flex-row sm:items-center sm:justify-between">
        <div className="space-y-1">
          <Label htmlFor="settings-transcoding-managed-ffmpeg-auto-update">
            {t("transcoding.managedFfmpeg.autoUpdate")}
          </Label>
          <p className="max-w-[560px] text-xs text-muted-foreground">
            {t("transcoding.managedFfmpeg.autoUpdateHelp")}
          </p>
        </div>
        <SettingsToggleSwitch
          id="settings-transcoding-managed-ffmpeg-auto-update"
          checked={state.autoUpdate}
          disabled={busy}
          onChange={(enabled) =>
            void run("setTranscodeManagedFfmpegAutoUpdate", { enabled }, null)
          }
        />
      </div>
    </section>
  );
}
