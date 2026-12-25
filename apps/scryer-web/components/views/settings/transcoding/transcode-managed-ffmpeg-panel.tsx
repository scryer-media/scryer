import { RefreshCw, ArrowUpCircle, PackagePlus } from "lucide-react";
import { type ReactNode, useCallback, useEffect, useState } from "react";
import { useClient } from "urql";
import { InfoHelp } from "@/components/common/info-help";
import { LoadingMark } from "@/components/common/loading-mark";
import { SettingsToggleSwitch } from "@/components/common/settings-toggle-switch";
import { Button } from "@/components/ui/button";
import { TranscodeLocalWorkerStatus } from "@/components/views/settings/transcoding/transcode-local-worker-status";
import {
  STATUS_TONE_CLASS,
  SwitchRow,
  TranscodeSectionCard,
} from "@/components/views/settings/transcoding/transcode-section-card";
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
import { cn } from "@/lib/utils";
import { toCount } from "@/lib/location-operations";
import { formatBytes } from "@/lib/utils/activity-utils";
import { formatUiDateTime } from "@/lib/utils/date-format";
import {
  localFfmpegSwitch,
  localFfmpegSwitchVariables,
} from "@/lib/utils/transcode-local-ffmpeg-switch";
import {
  transcodeErrorMessage,
  transcodeManagedFfmpegFailureMessage,
  transcodeManagedFfmpegHeldMessage,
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
 * themselves, and turn it on or off as a transcode executor. Installs run on the
 * server; the panel follows one while the tab is visible.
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

  const card = (children: ReactNode) => (
    <TranscodeSectionCard
      id="settings-transcoding-managed-ffmpeg"
      title={t("transcoding.managedFfmpeg.title")}
      help={t("transcoding.managedFfmpeg.help")}
    >
      <div className="px-4 pb-1 pt-4 sm:px-5">{children}</div>
    </TranscodeSectionCard>
  );

  if (loading || !state) {
    return card(
      loading ? (
        <div className="flex items-center gap-2 pb-3 text-sm text-muted-foreground">
          <LoadingMark className="h-4 w-4" />
          {t("label.loading")}
        </div>
      ) : null,
    );
  }

  if (!state.target) {
    return card(
      <p
        id="settings-transcoding-managed-ffmpeg-unavailable"
        className="pb-3 text-sm text-muted-foreground"
      >
        {t("transcoding.managedFfmpeg.unavailable")}
      </p>,
    );
  }

  const disabled = busy || installing;
  const localSwitch = localFfmpegSwitch(state);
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

  return card(
    <>
      <div className="flex flex-col gap-3 pb-4 sm:flex-row sm:items-center sm:justify-between">
        <div className="min-w-0 flex-1 space-y-1">
          <p
            id="settings-transcoding-managed-ffmpeg-version"
            data-installed-version={state.installedVersion ?? ""}
            className="text-sm text-foreground"
          >
            {state.installedVersion
              ? t("transcoding.managedFfmpeg.installed", {
                  version: state.installedVersion,
                })
              : t("transcoding.managedFfmpeg.notInstalled")}
          </p>
          {state.path ? (
            <p className="break-all font-mono text-xs text-[var(--scry-ink2)]">
              {state.path}
            </p>
          ) : null}
          {state.installedVersion ? (
            <p
              id="settings-transcoding-managed-ffmpeg-update-state"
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
              id="settings-transcoding-managed-ffmpeg-held"
              data-code={state.heldReason}
              className={cn("text-xs", STATUS_TONE_CLASS.warn)}
            >
              {transcodeManagedFfmpegHeldMessage(state, t)}
            </p>
          ) : null}
          {state.installedVersion && state.binaryMissing ? (
            <p
              id="settings-transcoding-managed-ffmpeg-binary-missing"
              className={cn("text-xs", STATUS_TONE_CLASS.bad)}
              role="alert"
            >
              {t("transcoding.managedFfmpeg.binaryMissing")}
            </p>
          ) : null}
        </div>
        <div className="flex shrink-0 flex-col items-start gap-3 pointer-coarse:gap-6 sm:items-end">
          <div className="flex flex-wrap gap-2 pointer-coarse:gap-y-3 sm:justify-end">
            {state.installedVersion ? (
              <>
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
                    <ArrowUpCircle className="h-4 w-4" />
                    {t("transcoding.managedFfmpeg.update", {
                      version: state.updateVersion,
                    })}
                  </Button>
                ) : (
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
                    {state.binaryMissing ? (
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
                        <PackagePlus className="h-4 w-4" />
                        {t("transcoding.managedFfmpeg.reinstall", {
                          version: state.installedVersion,
                        })}
                      </Button>
                    ) : null}
                  </>
                )}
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
                <PackagePlus className="h-4 w-4" />
                {t("transcoding.managedFfmpeg.install", {
                  version: state.defaultVersion,
                })}
              </Button>
            )}
          </div>
          <div className="flex items-center gap-2 pointer-coarse:gap-4 text-sm font-medium leading-none">
            <span className="flex items-center gap-2">
              <label htmlFor="settings-transcoding-managed-ffmpeg-auto-update">
                {t("transcoding.managedFfmpeg.autoUpdate")}
              </label>
              <InfoHelp
                text={t("transcoding.managedFfmpeg.autoUpdateHelp")}
                ariaLabel={t("transcoding.managedFfmpeg.autoUpdate")}
              />
            </span>
            <SettingsToggleSwitch
              id="settings-transcoding-managed-ffmpeg-auto-update"
              checked={state.autoUpdate}
              disabled={busy}
              onChange={(enabled) =>
                void run(
                  "setTranscodeManagedFfmpegAutoUpdate",
                  { enabled },
                  null,
                )
              }
            />
          </div>
        </div>
      </div>

      {progressText ? (
        <p
          id="settings-transcoding-managed-ffmpeg-progress"
          className="flex items-center gap-2 pb-4 text-sm text-foreground"
          role="status"
        >
          <LoadingMark className="h-4 w-4" />
          {progressText}
        </p>
      ) : null}

      {lastFailure && !progress ? (
        <p
          id="settings-transcoding-managed-ffmpeg-failure"
          className={cn("pb-4 text-sm", STATUS_TONE_CLASS.bad)}
          role="alert"
        >
          {t("transcoding.managedFfmpeg.lastFailure", {
            time: formatUiDateTime(lastFailure.at, dateTimeFormat),
            reason: transcodeManagedFfmpegFailureMessage(lastFailure, t),
          })}
        </p>
      ) : null}

      {localSwitch.shown ? (
        <SwitchRow
          id="settings-transcoding-managed-ffmpeg-enabled"
          label={t("transcoding.managedFfmpeg.enabled")}
          help={t(localSwitch.helpKey)}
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
      ) : null}
      {localSwitch.shown && localSwitch.checked ? (
        <TranscodeLocalWorkerStatus />
      ) : null}
    </>,
  );
}
