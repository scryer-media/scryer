import { ArrowUpCircle, Download, RefreshCw } from "lucide-react";
import { type ReactNode, useCallback, useEffect, useState } from "react";
import { useClient } from "urql";
import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { LoadingMark } from "@/components/common/loading-mark";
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
  checkTranscodeLocalUpdateMutation,
  setTranscodeLocalAutoUpdateMutation,
  setTranscodeLocalEnabledMutation,
  transcodeLocalQuery,
  updateTranscodeLocalMutation,
  type TranscodeLocal,
  type TranscodeLocalTool,
} from "@/lib/graphql/transcoding";
import { cn } from "@/lib/utils";
import { formatBytes } from "@/lib/utils/activity-utils";
import { formatUiDateTime } from "@/lib/utils/date-format";
import {
  transcodeErrorMessage,
  transcodeManagedFfmpegFailureMessage,
  transcodeManagedFfmpegHeldMessage,
  transcodeManagedWorkerHeldMessage,
} from "@/lib/utils/transcode-error-message";
import {
  TRANSCODE_LOCAL_CONFIRM_KEYS,
  transcodeLocalAction,
  transcodeLocalAutoUpdateConfirm,
  transcodeLocalFollowed,
  transcodeLocalRunning,
  transcodeLocalSwitchConfirm,
  transcodeLocalSwitchDisabled,
  transcodeLocalUnavailableKey,
  type TranscodeLocalAction,
  type TranscodeLocalConfirm,
} from "@/lib/utils/transcode-local";

const ID = "settings-transcoding-local";

/** How often running work is followed while the tab is visible. */
const PROGRESS_POLL_MS = 2000;

const MUTATIONS = {
  setTranscodeLocalEnabled: setTranscodeLocalEnabledMutation,
  setTranscodeLocalAutoUpdate: setTranscodeLocalAutoUpdateMutation,
  checkTranscodeLocalUpdate: checkTranscodeLocalUpdateMutation,
  updateTranscodeLocal: updateTranscodeLocalMutation,
} as const;

type Mutation = keyof typeof MUTATIONS;

/** What each action of the tools' button runs. Installing is turning on again. */
const ACTIONS: Record<
  TranscodeLocalAction,
  {
    mutation: Mutation;
    variables: Record<string, unknown>;
    labelKey: string;
    icon: typeof Download;
  }
> = {
  INSTALL: {
    mutation: "setTranscodeLocalEnabled",
    variables: { enabled: true },
    labelKey: "transcoding.local.installNow",
    icon: Download,
  },
  UPDATE: {
    mutation: "updateTranscodeLocal",
    variables: {},
    labelKey: "label.update",
    icon: ArrowUpCircle,
  },
  CHECK: {
    mutation: "checkTranscodeLocalUpdate",
    variables: {},
    labelKey: "transcoding.managedFfmpeg.check",
    icon: RefreshCw,
  },
};

const CONFIRMED: Record<
  TranscodeLocalConfirm,
  { mutation: Mutation; enabled: boolean }
> = {
  TURN_ON: { mutation: "setTranscodeLocalEnabled", enabled: true },
  TURN_OFF: { mutation: "setTranscodeLocalEnabled", enabled: false },
  STOP_UPDATES: { mutation: "setTranscodeLocalAutoUpdate", enabled: false },
};

/**
 * Transcoding on this machine: one switch, which installs the transcode
 * worker and ffmpeg when it is turned on and removes them when it is turned
 * off. While it is on, the installed releases, a running install or update,
 * and whether newer releases install themselves. The work runs on the server;
 * the card follows it while the tab is visible.
 */
export function TranscodeLocalPanel() {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const dateTimeFormat = useUiDateTimeFormat();
  const [state, setState] = useState<TranscodeLocal | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);
  const [busy, setBusy] = useState(false);
  const [confirm, setConfirm] = useState<TranscodeLocalConfirm | null>(null);

  const read = useCallback(async () => {
    const { data, error } = await client
      .query<{ transcodeLocal: TranscodeLocal }>(
        transcodeLocalQuery,
        {},
        { requestPolicy: "network-only" },
      )
      .toPromise();
    if (error) throw error;
    return data?.transcodeLocal ?? null;
  }, [client]);

  useEffect(() => {
    let cancelled = false;
    read()
      .then((next) => {
        if (cancelled) return;
        if (next) setState(next);
        else setLoadError(t("status.failedToLoad"));
      })
      .catch((error: unknown) => {
        if (!cancelled) {
          setLoadError(
            transcodeErrorMessage(error, t, t("status.failedToLoad")),
          );
        }
      });
    return () => {
      cancelled = true;
    };
  }, [attempt, read, t]);

  // Follow running work. Polling pauses while the tab is hidden and reads
  // once on return. It stops while a change is sent, so an older answer never
  // replaces the change's own.
  const followed = state !== null && !busy && transcodeLocalFollowed(state);
  useEffect(() => {
    if (!followed) return;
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
  }, [followed, read]);

  const run = async (
    mutation: Mutation,
    variables: Record<string, unknown>,
  ) => {
    setBusy(true);
    try {
      const { data, error } = await client
        .mutation<Partial<Record<Mutation, TranscodeLocal>>>(
          MUTATIONS[mutation],
          variables,
        )
        .toPromise();
      if (error) throw error;
      const next = data?.[mutation];
      if (next) setState(next);
    } catch (error) {
      setGlobalStatus(
        transcodeErrorMessage(error, t, t("status.failedToUpdate")),
        { level: "ERROR" },
      );
    } finally {
      setBusy(false);
      setConfirm(null);
    }
  };

  const card = (children: ReactNode) => (
    <TranscodeSectionCard
      id={ID}
      title={t("transcoding.localWorker.machineName")}
    >
      <div className="px-4 pb-1 pt-1 sm:px-5">{children}</div>
    </TranscodeSectionCard>
  );

  if (!state) {
    return card(
      loadError ? (
        <div className="flex flex-wrap items-center gap-3 py-3">
          <p
            id={`${ID}-load-error`}
            className={cn("text-sm", STATUS_TONE_CLASS.bad)}
            role="alert"
          >
            {loadError}
          </p>
          <Button
            id={`${ID}-load-retry`}
            type="button"
            size="sm"
            variant="outline"
            onClick={() => {
              setLoadError(null);
              setAttempt((current) => current + 1);
            }}
          >
            {t("label.retry")}
          </Button>
        </div>
      ) : (
        <div className="flex items-center gap-2 py-3 text-sm text-muted-foreground">
          <LoadingMark className="h-4 w-4" />
          {t("label.loading")}
        </div>
      ),
    );
  }

  const unavailableKey = transcodeLocalUnavailableKey(state);
  const running = transcodeLocalRunning(state);
  const actionKind = transcodeLocalAction(state);
  const action = actionKind ? ACTIONS[actionKind] : null;
  const ActionIcon = action?.icon;
  const confirmKeys = confirm ? TRANSCODE_LOCAL_CONFIRM_KEYS[confirm] : null;
  const showTools = state.enabled && !state.removing;

  return card(
    <>
      <SwitchRow
        first
        id={`${ID}-enabled`}
        label={t("transcoding.managedFfmpeg.enabled")}
        help={t("transcoding.local.enabledHelp")}
        checked={state.enabled}
        disabled={busy || transcodeLocalSwitchDisabled(state)}
        onChange={(enabled) => setConfirm(transcodeLocalSwitchConfirm(enabled))}
      />
      {unavailableKey ? (
        <p
          id={`${ID}-unavailable`}
          className="pb-3 text-sm text-muted-foreground"
        >
          {t(unavailableKey)}
        </p>
      ) : null}
      {state.removing ? (
        <p
          id={`${ID}-removing`}
          className="flex items-center gap-2 pb-3 text-sm text-foreground"
          role="status"
        >
          <LoadingMark className="h-4 w-4" />
          {t("transcoding.local.removing")}
        </p>
      ) : null}

      {showTools ? (
        <>
          <div className="flex flex-col gap-3 border-t border-[var(--scry-border3)] py-4 sm:flex-row sm:items-start sm:justify-between">
            <ul className="min-w-0 flex-1 space-y-4">
              <LocalTool
                id={`${ID}-tool-worker`}
                name={t("transcoding.managedWorker.heading")}
                tool={state.worker}
                heldText={transcodeManagedWorkerHeldMessage(state.worker, t)}
                missingText={t("transcoding.managedWorker.binaryMissing")}
              />
              <LocalTool
                id={`${ID}-tool-ffmpeg`}
                name={t("transcoding.workers.ffmpeg")}
                tool={state.ffmpeg}
                heldText={transcodeManagedFfmpegHeldMessage(state.ffmpeg, t)}
                missingText={t("transcoding.managedFfmpeg.binaryMissing")}
              />
            </ul>
            {action && ActionIcon ? (
              <Button
                id={`${ID}-action`}
                data-action={actionKind}
                type="button"
                size="sm"
                variant={actionKind === "CHECK" ? "outline" : "default"}
                className="shrink-0 self-start"
                disabled={busy || running}
                onClick={() => void run(action.mutation, action.variables)}
              >
                <ActionIcon className="h-4 w-4" />
                {t(action.labelKey)}
              </Button>
            ) : null}
          </div>
          <SwitchRow
            id={`${ID}-auto-update`}
            label={t("transcoding.managedFfmpeg.autoUpdate")}
            help={t("transcoding.local.autoUpdateHelp")}
            checked={state.autoUpdate}
            disabled={busy}
            onChange={(enabled) => {
              const question = transcodeLocalAutoUpdateConfirm(enabled);
              if (question) setConfirm(question);
              else void run("setTranscodeLocalAutoUpdate", { enabled });
            }}
          />
          <TranscodeLocalWorkerStatus
            installed={state.worker.installedVersion !== null}
          />
        </>
      ) : (
        <>
          <ToolFailure
            id={`${ID}-tool-worker`}
            tool={state.worker}
            dateTimeFormat={dateTimeFormat}
          />
          <ToolFailure
            id={`${ID}-tool-ffmpeg`}
            tool={state.ffmpeg}
            dateTimeFormat={dateTimeFormat}
          />
        </>
      )}

      {confirm && confirmKeys ? (
        <ConfirmDialog
          open
          title={t(confirmKeys.title)}
          description={t(confirmKeys.description)}
          confirmLabel={t(confirmKeys.confirm)}
          cancelLabel={t("label.cancel")}
          contentId={`${ID}-confirm`}
          confirmButtonId={`${ID}-confirm-button`}
          cancelButtonId={`${ID}-confirm-cancel`}
          confirmButtonVariant={
            confirm === "TURN_ON" ? "default" : "destructive"
          }
          isBusy={busy}
          onConfirm={() => {
            const { mutation, enabled } = CONFIRMED[confirm];
            return run(mutation, { enabled });
          }}
          onCancel={() => setConfirm(null)}
        />
      ) : null}
    </>,
  );
}

/** One installed tool: its release, a running install, and what is wrong. */
function LocalTool({
  id,
  name,
  tool,
  heldText,
  missingText,
}: {
  id: string;
  name: string;
  tool: TranscodeLocalTool;
  heldText: string;
  missingText: string;
}) {
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const { progress } = tool;
  return (
    <li id={id} className="space-y-1">
      <p className="text-sm font-medium text-foreground">{name}</p>
      <p
        id={`${id}-version`}
        data-installed-version={tool.installedVersion ?? ""}
        className="text-sm text-foreground"
      >
        {tool.installedVersion
          ? t("transcoding.managedFfmpeg.installed", {
              version: tool.installedVersion,
            })
          : t("transcoding.managedFfmpeg.notInstalled")}
      </p>
      {tool.installedVersion ? (
        <p
          id={`${id}-update-state`}
          className={cn(
            "text-xs",
            tool.updateVersion
              ? STATUS_TONE_CLASS.warn
              : "text-muted-foreground",
          )}
        >
          {tool.updateVersion
            ? t("transcoding.managedFfmpeg.updateAvailable", {
                version: tool.updateVersion,
              })
            : t("transcoding.managedFfmpeg.upToDate")}
          {tool.lastCheckedAt
            ? ` ${t("transcoding.managedFfmpeg.lastChecked", {
                time: formatUiDateTime(tool.lastCheckedAt, dateTimeFormat),
              })}`
            : null}
        </p>
      ) : null}
      {progress ? (
        <p
          id={`${id}-progress`}
          className="flex items-center gap-2 text-sm text-foreground"
          role="status"
        >
          <LoadingMark className="h-4 w-4" />
          {progress.phase === "DOWNLOADING"
            ? t("transcoding.managedFfmpeg.phase.downloading", {
                version: progress.version,
                downloaded: formatBytes(progress.downloadedBytes),
                total:
                  progress.totalBytes > 0
                    ? formatBytes(progress.totalBytes)
                    : "?",
              })
            : progress.phase === "UNPACKING"
              ? t("transcoding.managedFfmpeg.phase.unpacking", {
                  version: progress.version,
                })
              : t("transcoding.managedFfmpeg.phase.verifying", {
                  version: progress.version,
                })}
        </p>
      ) : (
        <>
          {tool.heldReason ? (
            <p
              id={`${id}-held`}
              data-code={tool.heldReason}
              className={cn("text-xs", STATUS_TONE_CLASS.warn)}
            >
              {heldText}
            </p>
          ) : null}
          {tool.installedVersion && tool.binaryMissing ? (
            <p
              id={`${id}-binary-missing`}
              className={cn("text-xs", STATUS_TONE_CLASS.bad)}
              role="alert"
            >
              {missingText}
            </p>
          ) : null}
          <ToolFailure id={id} tool={tool} dateTimeFormat={dateTimeFormat} />
        </>
      )}
    </li>
  );
}

/** Why a tool's last install, update, check or removal failed. */
function ToolFailure({
  id,
  tool,
  dateTimeFormat,
}: {
  id: string;
  tool: Pick<TranscodeLocalTool, "lastFailure" | "progress">;
  dateTimeFormat: ReturnType<typeof useUiDateTimeFormat>;
}) {
  const t = useTranslate();
  const { lastFailure } = tool;
  if (!lastFailure || tool.progress) return null;
  return (
    <p
      id={`${id}-failure`}
      data-code={lastFailure.code}
      className={cn("pb-1 text-sm", STATUS_TONE_CLASS.bad)}
      role="alert"
    >
      {t("transcoding.managedFfmpeg.lastFailure", {
        time: formatUiDateTime(lastFailure.at, dateTimeFormat),
        reason: transcodeManagedFfmpegFailureMessage(lastFailure, t),
      })}
    </p>
  );
}
