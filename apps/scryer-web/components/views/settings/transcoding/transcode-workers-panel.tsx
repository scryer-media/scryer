import {
  Ban,
  Copy,
  Cpu,
  FolderTree,
  Gauge,
  Inbox,
  Pencil,
  Plus,
  Trash2,
  TriangleAlert,
} from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { useClient } from "urql";
import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { LoadingMark } from "@/components/common/loading-mark";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { TranscodeWorkerCapabilitiesDialog } from "@/components/views/settings/transcoding/transcode-worker-capabilities-dialog";
import { TranscodeStorageMappingsDialog } from "@/components/views/settings/transcoding/transcode-storage-mappings-dialog";
import { TranscodeThreadsDialog } from "@/components/views/settings/transcoding/transcode-threads-dialog";
import { TranscodeWorkerParkedJobsDialog } from "@/components/views/settings/transcoding/transcode-worker-parked-jobs-dialog";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import {
  registerTranscodeWorkerMutation,
  removeTranscodeWorkerMutation,
  renameTranscodeWorkerMutation,
  revokeTranscodeWorkerMutation,
  transcodeWorkersQuery,
  type TranscodeWorker,
  type TranscodeWorkerFfmpegSource,
  type TranscodeWorkers,
} from "@/lib/graphql/transcoding";
import { formatBytes } from "@/lib/utils/activity-utils";
import { copyText, selectFieldById } from "@/lib/utils/clipboard";
import { formatUiDateTime } from "@/lib/utils/date-format";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  transcodeErrorMessage,
  transcodeWorkerDispatchRefusalMessage,
  transcodeWorkerHealthMessage,
  transcodeWorkerProblemMessage,
} from "@/lib/utils/transcode-error-message";

type WorkersResult = { transcodeWorkers?: TranscodeWorkers | null };
type RegisterResult = {
  registerTranscodeWorker?: {
    enrolmentToken: string;
    enrolmentString: string | null;
    worker: TranscodeWorker;
  } | null;
};

type PendingAction =
  | { kind: "rename"; worker: TranscodeWorker; name: string }
  | { kind: "revoke"; worker: TranscodeWorker }
  | { kind: "remove"; worker: TranscodeWorker };

/** The longest worker name the server keeps. */
const WORKER_NAME_MAX_CHARS = 64;
const TOKEN_FIELD_ID = "settings-transcoding-worker-token";

const FFMPEG_SOURCE_KEYS: Record<TranscodeWorkerFfmpegSource, string> = {
  BUNDLED: "transcoding.workers.ffmpegSource.BUNDLED",
  OPERATOR: "transcoding.workers.ffmpegSource.OPERATOR",
  PATH: "transcoding.workers.ffmpegSource.PATH",
  JELLYFIN: "transcoding.workers.ffmpegSource.JELLYFIN",
  UNKNOWN: "transcoding.workers.ffmpegSource.UNKNOWN",
};

function Fact({ label, value }: { label: string; value: string | null }) {
  if (!value) return null;
  return (
    <div className="min-w-0">
      <dt className="text-[11px] uppercase tracking-wide text-muted-foreground">
        {label}
      </dt>
      <dd className="break-words text-sm text-foreground">{value}</dd>
    </div>
  );
}

/**
 * The machines that run encodes: register one and hand it its token, then
 * see what it last reported, and rename, revoke or remove it.
 */
export function TranscodeWorkersPanel({ canManage }: { canManage: boolean }) {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const dateTimeFormat = useUiDateTimeFormat();
  const [workers, setWorkers] = useState<TranscodeWorkers | null>(null);
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);
  const [registerOpen, setRegisterOpen] = useState(false);
  const [registerName, setRegisterName] = useState("");
  const [issuedToken, setIssuedToken] = useState<{
    name: string;
    /** The enrolment string, or the token alone while the link is off. */
    token: string;
    listening: boolean;
  } | null>(null);
  const [tokenCopied, setTokenCopied] = useState(false);
  const [pending, setPending] = useState<PendingAction | null>(null);
  /** The worker whose parked jobs or capabilities are open, by id. */
  const [parkedWorkerId, setParkedWorkerId] = useState<string | null>(null);
  const [capabilitiesWorkerId, setCapabilitiesWorkerId] = useState<
    string | null
  >(null);
  const parkedWorker =
    workers?.workers.find((worker) => worker.id === parkedWorkerId) ?? null;
  const capabilitiesWorker =
    workers?.workers.find((worker) => worker.id === capabilitiesWorkerId) ??
    null;
  /** The worker whose storage mappings are open, by id. */
  const [mappingsWorkerId, setMappingsWorkerId] = useState<string | null>(
    null,
  );
  const mappingsWorker =
    workers?.workers.find((worker) => worker.id === mappingsWorkerId) ?? null;
  /** The worker whose CPU thread setting is open, by id. */
  const [threadsWorkerId, setThreadsWorkerId] = useState<string | null>(null);
  const threadsWorker =
    workers?.workers.find((worker) => worker.id === threadsWorkerId) ?? null;

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const { data, error } = await client
        .query<WorkersResult>(
          transcodeWorkersQuery,
          {},
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (error) throw error;
      setWorkers(data?.transcodeWorkers ?? null);
    } catch (error) {
      setGlobalStatus(
        transcodeErrorMessage(error, t, t("status.failedToLoad")),
        {
          level: "ERROR",
        },
      );
    } finally {
      setLoading(false);
    }
  }, [client, setGlobalStatus, t]);

  useEffect(() => {
    void load();
  }, [load]);

  const replaceWorker = (worker: TranscodeWorker) =>
    setWorkers((current) =>
      current
        ? {
            ...current,
            workers: current.workers.map((existing) =>
              existing.id === worker.id ? worker : existing,
            ),
          }
        : current,
    );

  const fail = (error: unknown) =>
    setGlobalStatus(
      transcodeErrorMessage(error, t, t("status.failedToUpdate")),
      {
        level: "ERROR",
      },
    );

  const register = async () => {
    setBusy(true);
    try {
      const { data, error } = await client
        .mutation<RegisterResult>(registerTranscodeWorkerMutation, {
          name: registerName.trim(),
        })
        .toPromise();
      if (error) throw error;
      const result = data?.registerTranscodeWorker;
      if (result) {
        setWorkers((current) =>
          current
            ? {
                ...current,
                workers: [...current.workers, result.worker].sort((a, b) =>
                  a.name.localeCompare(b.name),
                ),
              }
            : current,
        );
        setIssuedToken({
          name: result.worker.name,
          token: result.enrolmentString ?? result.enrolmentToken,
          listening: result.enrolmentString !== null,
        });
        setTokenCopied(false);
      }
      setRegisterOpen(false);
      setRegisterName("");
    } catch (error) {
      fail(error);
    } finally {
      setBusy(false);
    }
  };

  const runPending = async () => {
    if (!pending) return;
    setBusy(true);
    try {
      if (pending.kind === "rename") {
        const { data, error } = await client
          .mutation<{ renameTranscodeWorker?: TranscodeWorker | null }>(
            renameTranscodeWorkerMutation,
            { id: pending.worker.id, name: pending.name.trim() },
          )
          .toPromise();
        if (error) throw error;
        if (data?.renameTranscodeWorker)
          replaceWorker(data.renameTranscodeWorker);
      } else if (pending.kind === "revoke") {
        const { data, error } = await client
          .mutation<{ revokeTranscodeWorker?: TranscodeWorker | null }>(
            revokeTranscodeWorkerMutation,
            { id: pending.worker.id },
          )
          .toPromise();
        if (error) throw error;
        if (data?.revokeTranscodeWorker)
          replaceWorker(data.revokeTranscodeWorker);
      } else {
        const { error } = await client
          .mutation(removeTranscodeWorkerMutation, { id: pending.worker.id })
          .toPromise();
        if (error) throw error;
        const removedId = pending.worker.id;
        setWorkers((current) =>
          current
            ? {
                ...current,
                workers: current.workers.filter(
                  (worker) => worker.id !== removedId,
                ),
              }
            : current,
        );
      }
      setPending(null);
    } catch (error) {
      fail(error);
    } finally {
      setBusy(false);
    }
  };

  const standingLabel = (worker: TranscodeWorker): string | null => {
    switch (worker.standing) {
      case "CURRENT":
        return t("transcoding.workers.standing.current");
      case "BEHIND":
        return workers?.latestVersion
          ? t("transcoding.workers.standing.behind", {
              version: workers.latestVersion,
            })
          : t("transcoding.workers.standing.behindUnknown");
      case "REFUSED":
        return t("transcoding.workers.standing.refused");
      case "TOO_NEW":
        return t("transcoding.workers.standing.tooNew");
      case "LATEST_UNKNOWN":
        return t("transcoding.workers.standing.latestUnknown");
      default:
        return null;
    }
  };

  return (
    <section
      id="settings-transcoding-workers"
      className="max-w-[960px] space-y-4"
    >
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div className="space-y-1">
          <h2 className="text-sm font-semibold text-foreground">
            {t("transcoding.workers.title")}
          </h2>
          <p className="max-w-[640px] text-xs text-muted-foreground">
            {t("transcoding.workers.help")}
          </p>
        </div>
        <Button
          id="settings-transcoding-register-worker"
          type="button"
          size="sm"
          disabled={!canManage || busy}
          onClick={() => {
            setRegisterName("");
            setRegisterOpen(true);
          }}
        >
          <Plus className="h-4 w-4" />
          {t("transcoding.workers.register")}
        </Button>
      </div>

      {loading ? (
        <div className="flex items-center gap-2 text-sm text-muted-foreground">
          <LoadingMark className="h-4 w-4" />
          {t("label.loading")}
        </div>
      ) : !workers || workers.workers.length === 0 ? (
        <p
          id="settings-transcoding-no-workers"
          className="text-sm text-muted-foreground"
        >
          {t("transcoding.workers.empty")}
        </p>
      ) : (
        <ul className="space-y-3">
          {workers.workers.map((worker) => {
            const idPrefix = selectorId(
              "settings-transcoding-worker",
              worker.id,
            );
            const checkIn = worker.checkIn;
            const standing = standingLabel(worker);
            const scratch =
              checkIn?.scratchFreeBytes != null &&
              checkIn.scratchTotalBytes != null
                ? t("transcoding.workers.scratchFreeOfTotal", {
                    free: formatBytes(checkIn.scratchFreeBytes),
                    total: formatBytes(checkIn.scratchTotalBytes),
                  })
                : null;
            const os = [checkIn?.osName, checkIn?.osVersion]
              .filter(Boolean)
              .join(" ");
            const cpu = checkIn?.cpuModel
              ? checkIn.cpuThreads
                ? t("transcoding.workers.cpuWithThreads", {
                    model: checkIn.cpuModel,
                    threads: checkIn.cpuThreads,
                  })
                : checkIn.cpuModel
              : null;
            return (
              <li
                key={worker.id}
                id={idPrefix}
                data-worker-name={worker.name}
                className="space-y-3 rounded-md border border-border p-4"
              >
                <div className="flex flex-wrap items-start justify-between gap-2">
                  <div className="min-w-0 space-y-1">
                    <div className="flex flex-wrap items-center gap-2">
                      <p className="font-medium text-foreground">
                        {worker.name}
                      </p>
                      {worker.parkedJobCount > 0 ? (
                        <Badge
                          id={selectorId(idPrefix, "parked-count")}
                          tone="warning"
                        >
                          {t("transcoding.workers.parkedBadge", {
                            count: worker.parkedJobCount,
                          })}
                        </Badge>
                      ) : null}
                    </div>
                    <p
                      id={selectorId(idPrefix, "status")}
                      className="text-xs text-muted-foreground"
                    >
                      {t(`transcoding.workers.status.${worker.status}`)}
                      {worker.status === "AWAITING_ENROLMENT" &&
                      worker.enrolmentExpiresAt
                        ? ` · ${t("transcoding.workers.tokenExpires", {
                            time: formatUiDateTime(
                              worker.enrolmentExpiresAt,
                              dateTimeFormat,
                            ),
                          })}`
                        : null}
                      {worker.lastSeenAt
                        ? ` · ${t("transcoding.workers.lastSeen", {
                            time: formatUiDateTime(
                              worker.lastSeenAt,
                              dateTimeFormat,
                            ),
                          })}`
                        : null}
                      {worker.status === "SEEN"
                        ? ` · ${
                            !worker.takesJobs
                              ? t("transcoding.workers.takesNoJobs")
                              : worker.busy
                                ? t("transcoding.workers.busy")
                                : t("transcoding.workers.idle")
                          } · ${
                            worker.connected
                              ? t("transcoding.workers.connected")
                              : t("transcoding.workers.disconnected")
                          }`
                        : null}
                    </p>
                  </div>
                  <div className="flex flex-wrap gap-1">
                    {worker.parkedJobCount > 0 ? (
                      <Button
                        id={selectorId(idPrefix, "parked")}
                        type="button"
                        variant="ghost"
                        size="sm"
                        onClick={() => setParkedWorkerId(worker.id)}
                      >
                        <Inbox className="h-4 w-4" />
                        {t("transcoding.workers.parkedJobs")}
                      </Button>
                    ) : null}
                    {worker.status === "SEEN" ? (
                      <Button
                        id={selectorId(idPrefix, "capabilities")}
                        type="button"
                        variant="ghost"
                        size="sm"
                        onClick={() => setCapabilitiesWorkerId(worker.id)}
                      >
                        <Cpu className="h-4 w-4" />
                        {t("transcoding.workers.capabilities")}
                      </Button>
                    ) : null}
                    <Button
                      id={selectorId(idPrefix, "mappings")}
                      type="button"
                      variant="ghost"
                      size="sm"
                      onClick={() => setMappingsWorkerId(worker.id)}
                    >
                      <FolderTree className="h-4 w-4" />
                      {t("transcoding.mappings.open")}
                    </Button>
                    <Button
                      id={selectorId(idPrefix, "threads")}
                      type="button"
                      variant="ghost"
                      size="sm"
                      onClick={() => setThreadsWorkerId(worker.id)}
                    >
                      <Gauge className="h-4 w-4" />
                      {worker.cpuThreads.mode === "COUNT"
                        ? t("transcoding.threads.openCount", {
                            count: worker.cpuThreads.count ?? "?",
                          })
                        : t("transcoding.threads.open")}
                    </Button>
                    <Button
                      id={selectorId(idPrefix, "rename")}
                      type="button"
                      variant="ghost"
                      size="sm"
                      disabled={!canManage || busy}
                      onClick={() =>
                        setPending({
                          kind: "rename",
                          worker,
                          name: worker.name,
                        })
                      }
                    >
                      <Pencil className="h-4 w-4" />
                      {t("transcoding.workers.rename")}
                    </Button>
                    {worker.status !== "REVOKED" ? (
                      <Button
                        id={selectorId(idPrefix, "revoke")}
                        type="button"
                        variant="ghost"
                        size="sm"
                        disabled={!canManage || busy}
                        onClick={() => setPending({ kind: "revoke", worker })}
                      >
                        <Ban className="h-4 w-4" />
                        {t("transcoding.workers.revoke")}
                      </Button>
                    ) : null}
                    <Button
                      id={selectorId(idPrefix, "remove")}
                      type="button"
                      variant="ghost"
                      size="sm"
                      disabled={!canManage || busy}
                      onClick={() => setPending({ kind: "remove", worker })}
                    >
                      <Trash2 className="h-4 w-4" />
                      {t("label.remove")}
                    </Button>
                  </div>
                </div>

                {worker.workerVersion || checkIn ? (
                  <dl className="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
                    <Fact
                      label={t("label.version")}
                      value={
                        worker.workerVersion
                          ? standing
                            ? `${worker.workerVersion} · ${standing}`
                            : worker.workerVersion
                          : null
                      }
                    />
                    <Fact
                      label={t("transcoding.workers.runtime")}
                      value={
                        checkIn
                          ? t(`transcoding.workers.runtime.${checkIn.runtime}`)
                          : null
                      }
                    />
                    <Fact
                      label={t("transcoding.workers.system")}
                      value={
                        [os, checkIn?.architecture]
                          .filter(Boolean)
                          .join(" · ") || null
                      }
                    />
                    <Fact label={t("transcoding.workers.cpu")} value={cpu} />
                    <Fact
                      label={t("transcoding.workers.memory")}
                      value={
                        checkIn?.memoryTotalBytes != null
                          ? formatBytes(checkIn.memoryTotalBytes)
                          : null
                      }
                    />
                    <Fact
                      label={t("transcoding.workers.scratch")}
                      value={scratch}
                    />
                    <Fact
                      label={t("transcoding.workers.ffmpeg")}
                      value={
                        checkIn
                          ? checkIn.ffmpegFound
                            ? [
                                worker.ffmpegRelease ??
                                  t("transcoding.workers.ffmpegNoRelease"),
                                t(FFMPEG_SOURCE_KEYS[worker.ffmpegSource]),
                              ]
                                .filter(Boolean)
                                .join(" · ")
                            : t("transcoding.workers.ffmpegNotFound")
                          : null
                      }
                    />
                    <Fact
                      label={t("transcoding.workers.encoders")}
                      value={
                        checkIn && checkIn.encodersOffered.length > 0
                          ? checkIn.encodersOffered.join(", ")
                          : null
                      }
                    />
                    <Fact
                      label={t("transcoding.workers.hardwareEncoders")}
                      value={
                        checkIn
                          ? checkIn.hardwareEncodersPassed.length > 0
                            ? checkIn.hardwareEncodersPassed.join(", ")
                            : t("label.none")
                          : null
                      }
                    />
                  </dl>
                ) : null}

                {!worker.acceptsDispatch ||
                worker.problems.length > 0 ||
                (checkIn && checkIn.healthProblems.length > 0) ? (
                  <ul id={selectorId(idPrefix, "health")} className="space-y-1">
                    {!worker.acceptsDispatch ? (
                      <li
                        id={selectorId(idPrefix, "dispatch-refused")}
                        data-code={worker.dispatchRefusalReason ?? undefined}
                        className="flex items-start gap-2 text-sm font-medium text-[var(--scry-warning-text,inherit)]"
                      >
                        <Ban
                          className="mt-0.5 h-4 w-4 shrink-0"
                          aria-hidden="true"
                        />
                        {worker.dispatchRefusalReason
                          ? transcodeWorkerDispatchRefusalMessage(
                              worker.dispatchRefusalReason,
                              t,
                            )
                          : t("transcoding.workers.takesNoJobs")}
                      </li>
                    ) : null}
                    {worker.problems.map((problem) => (
                      <li
                        key={`scryer-${problem.code}`}
                        data-code={problem.code}
                        className="flex items-start gap-2 text-sm text-[var(--scry-warning-text,inherit)]"
                      >
                        <Ban
                          className="mt-0.5 h-4 w-4 shrink-0"
                          aria-hidden="true"
                        />
                        {transcodeWorkerProblemMessage(problem, t)}
                      </li>
                    ))}
                    {(checkIn?.healthProblems ?? []).map((code) => (
                      <li
                        key={code}
                        data-code={code}
                        className="flex items-start gap-2 text-sm text-[var(--scry-warning-text,inherit)]"
                      >
                        <TriangleAlert
                          className="mt-0.5 h-4 w-4 shrink-0"
                          aria-hidden="true"
                        />
                        {transcodeWorkerHealthMessage(code, t)}
                      </li>
                    ))}
                  </ul>
                ) : null}
              </li>
            );
          })}
        </ul>
      )}

      <Dialog
        open={registerOpen}
        onOpenChange={(open) => {
          if (!busy) setRegisterOpen(open);
        }}
      >
        <DialogContent id="settings-transcoding-register-dialog">
          <DialogHeader>
            <DialogTitle>{t("transcoding.workers.register")}</DialogTitle>
            <DialogDescription>
              {t("transcoding.workers.registerHelp")}
            </DialogDescription>
          </DialogHeader>
          <form
            className="space-y-4"
            onSubmit={(event) => {
              event.preventDefault();
              void register();
            }}
          >
            <div className="space-y-1.5">
              <Label htmlFor="settings-transcoding-register-name">
                {t("label.name")}
              </Label>
              <Input
                id="settings-transcoding-register-name"
                value={registerName}
                maxLength={WORKER_NAME_MAX_CHARS}
                autoFocus
                onChange={(event) => setRegisterName(event.target.value)}
              />
            </div>
            <DialogFooter>
              <Button
                type="button"
                variant="ghost"
                disabled={busy}
                onClick={() => setRegisterOpen(false)}
              >
                {t("label.cancel")}
              </Button>
              <Button
                id="settings-transcoding-register-submit"
                type="submit"
                disabled={busy || registerName.trim() === ""}
              >
                {t("transcoding.workers.register")}
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>

      <Dialog
        open={issuedToken !== null}
        onOpenChange={(open) => {
          if (!open) setIssuedToken(null);
        }}
      >
        <DialogContent id="settings-transcoding-token-dialog">
          <DialogHeader>
            <DialogTitle>
              {t("transcoding.workers.tokenTitle", {
                name: issuedToken?.name ?? "",
              })}
            </DialogTitle>
            <DialogDescription>
              {issuedToken?.listening
                ? t("transcoding.workers.enrolmentHelp")
                : t("transcoding.workers.tokenHelp")}
            </DialogDescription>
          </DialogHeader>
          {issuedToken && !issuedToken.listening ? (
            <p
              id="settings-transcoding-token-link-off"
              className="text-sm text-muted-foreground"
            >
              {t("transcoding.workers.linkNotListening")}
            </p>
          ) : null}
          <div className="flex gap-2">
            <Input
              id={TOKEN_FIELD_ID}
              readOnly
              value={issuedToken?.token ?? ""}
              className="font-mono text-xs"
              onFocus={() => selectFieldById(TOKEN_FIELD_ID)}
            />
            <Button
              id="settings-transcoding-token-copy"
              type="button"
              variant="outline"
              onClick={async () => {
                if (!issuedToken) return;
                const copied = await copyText(issuedToken.token);
                if (copied) setTokenCopied(true);
                else selectFieldById(TOKEN_FIELD_ID);
              }}
            >
              <Copy className="h-4 w-4" />
              {tokenCopied ? t("label.copied") : t("label.copy")}
            </Button>
          </div>
          <DialogFooter>
            <Button
              id="settings-transcoding-token-done"
              type="button"
              onClick={() => setIssuedToken(null)}
            >
              {t("label.close")}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>

      <Dialog
        open={pending?.kind === "rename"}
        onOpenChange={(open) => {
          if (!open && !busy) setPending(null);
        }}
      >
        <DialogContent id="settings-transcoding-rename-dialog">
          <DialogHeader>
            <DialogTitle>{t("transcoding.workers.rename")}</DialogTitle>
          </DialogHeader>
          <form
            className="space-y-4"
            onSubmit={(event) => {
              event.preventDefault();
              void runPending();
            }}
          >
            <div className="space-y-1.5">
              <Label htmlFor="settings-transcoding-rename-name">
                {t("label.name")}
              </Label>
              <Input
                id="settings-transcoding-rename-name"
                value={pending?.kind === "rename" ? pending.name : ""}
                maxLength={WORKER_NAME_MAX_CHARS}
                autoFocus
                onChange={(event) =>
                  setPending((current) =>
                    current?.kind === "rename"
                      ? { ...current, name: event.target.value }
                      : current,
                  )
                }
              />
            </div>
            <DialogFooter>
              <Button
                type="button"
                variant="ghost"
                disabled={busy}
                onClick={() => setPending(null)}
              >
                {t("label.cancel")}
              </Button>
              <Button
                id="settings-transcoding-rename-submit"
                type="submit"
                disabled={
                  busy ||
                  pending?.kind !== "rename" ||
                  pending.name.trim() === ""
                }
              >
                {t("label.save")}
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>

      <ConfirmDialog
        open={pending?.kind === "revoke" || pending?.kind === "remove"}
        title={
          pending?.kind === "remove"
            ? t("transcoding.workers.removeTitle", {
                name: pending.worker.name,
              })
            : t("transcoding.workers.revokeTitle", {
                name: pending?.worker.name ?? "",
              })
        }
        description={
          pending?.kind === "remove"
            ? t("transcoding.workers.removeHelp")
            : t("transcoding.workers.revokeHelp")
        }
        confirmLabel={
          pending?.kind === "remove"
            ? t("label.remove")
            : t("transcoding.workers.revoke")
        }
        cancelLabel={t("label.cancel")}
        contentId="settings-transcoding-worker-confirm"
        confirmButtonId="settings-transcoding-worker-confirm-button"
        isBusy={busy}
        onConfirm={runPending}
        onCancel={() => setPending(null)}
      />

      {parkedWorker ? (
        <TranscodeWorkerParkedJobsDialog
          key={parkedWorker.id}
          worker={parkedWorker}
          canManage={canManage}
          onWorkerChange={replaceWorker}
          onClose={() => setParkedWorkerId(null)}
        />
      ) : null}

      {capabilitiesWorker ? (
        <TranscodeWorkerCapabilitiesDialog
          key={capabilitiesWorker.id}
          worker={capabilitiesWorker}
          onClose={() => setCapabilitiesWorkerId(null)}
        />
      ) : null}

      {mappingsWorker ? (
        <TranscodeStorageMappingsDialog
          key={mappingsWorker.id}
          executorKind="WORKER"
          executorId={mappingsWorker.id}
          executorName={mappingsWorker.name}
          canManage={canManage}
          onClose={() => setMappingsWorkerId(null)}
        />
      ) : null}

      {threadsWorker ? (
        <TranscodeThreadsDialog
          key={threadsWorker.id}
          executorKind="WORKER"
          executorId={threadsWorker.id}
          executorName={threadsWorker.name}
          threads={threadsWorker.cpuThreads}
          canManage={canManage}
          onSaved={(cpuThreads) =>
            replaceWorker({ ...threadsWorker, cpuThreads })
          }
          onClose={() => setThreadsWorkerId(null)}
        />
      ) : null}
    </section>
  );
}
