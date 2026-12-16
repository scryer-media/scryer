import {
  Ban,
  ChevronRight,
  Copy,
  Edit,
  Plus,
  Trash2,
  TriangleAlert,
} from "lucide-react";
import { Fragment, useCallback, useEffect, useState } from "react";
import { useClient } from "urql";
import { AddNewButton } from "@/components/common/add-new-button";
import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { LoadingMark } from "@/components/common/loading-mark";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { IconButton } from "@/components/ui/icon-button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  Table,
  TableBody,
  TableCell,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import {
  SECTION_FOOTER_CLASS,
  SECTION_FRAME_CLASS,
  SECTION_TABLE_DETAIL_ROW_CLASS,
  SECTION_TABLE_ROW_CLASS,
  STATUS_TONE_CLASS,
  SectionTableHead,
  SectionTableHeadRow,
  TranscodeSectionCard,
} from "@/components/views/settings/transcoding/transcode-section-card";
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
import { cn } from "@/lib/utils";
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
const WORKER_COLUMNS = 6;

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
    <div className="min-w-0 space-y-1">
      <dt className="text-xs text-muted-foreground">{label}</dt>
      <dd className="break-words text-sm text-[var(--scry-ink2)]">{value}</dd>
    </div>
  );
}

/** Whether the worker has anything wrong to show in its detail row. */
function workerHasProblems(worker: TranscodeWorker): boolean {
  return (
    !worker.acceptsDispatch ||
    worker.problems.length > 0 ||
    (worker.checkIn?.healthProblems.length ?? 0) > 0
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
  const [mappingsWorkerId, setMappingsWorkerId] = useState<string | null>(null);
  const mappingsWorker =
    workers?.workers.find((worker) => worker.id === mappingsWorkerId) ?? null;
  /** The worker whose CPU thread setting is open, by id. */
  const [threadsWorkerId, setThreadsWorkerId] = useState<string | null>(null);
  /**
   * Rows the operator opened or closed. A row with problems starts open;
   * the rest start closed.
   */
  const [openOverrides, setOpenOverrides] = useState<Map<string, boolean>>(
    () => new Map(),
  );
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

  const statusOf = (
    worker: TranscodeWorker,
  ): { text: string; tone: keyof typeof STATUS_TONE_CLASS | null } => {
    switch (worker.status) {
      case "SEEN":
        if (!worker.connected)
          return {
            text: t("transcoding.workers.disconnected"),
            tone: "muted",
          };
        if (!worker.takesJobs || !worker.acceptsDispatch)
          return { text: t("transcoding.workers.takesNoJobs"), tone: "warn" };
        return worker.busy
          ? { text: t("transcoding.workers.busy"), tone: "ok" }
          : { text: t("transcoding.workers.idle"), tone: null };
      case "REVOKED":
        return {
          text: t("transcoding.workers.status.REVOKED"),
          tone: "bad",
        };
      case "ENROLMENT_EXPIRED":
        return {
          text: t("transcoding.workers.status.ENROLMENT_EXPIRED"),
          tone: "warn",
        };
      default:
        return {
          text: t(`transcoding.workers.status.${worker.status}`),
          tone: "muted",
        };
    }
  };

  const standingTone = (
    worker: TranscodeWorker,
  ): keyof typeof STATUS_TONE_CLASS | null => {
    switch (worker.standing) {
      case "BEHIND":
        return "warn";
      case "REFUSED":
      case "TOO_NEW":
        return "bad";
      case "LATEST_UNKNOWN":
        return "muted";
      default:
        return null;
    }
  };

  const toggleOpen = (worker: TranscodeWorker, open: boolean) =>
    setOpenOverrides((current) => {
      const next = new Map(current);
      next.set(worker.id, !open);
      return next;
    });

  const renderDetail = (worker: TranscodeWorker, idPrefix: string) => {
    const checkIn = worker.checkIn;
    const scratch =
      checkIn?.scratchFreeBytes != null && checkIn.scratchTotalBytes != null
        ? t("transcoding.workers.scratchFreeOfTotal", {
            free: formatBytes(checkIn.scratchFreeBytes),
            total: formatBytes(checkIn.scratchTotalBytes),
          })
        : null;
    const os = [checkIn?.osName, checkIn?.osVersion].filter(Boolean).join(" ");
    const cpu = checkIn?.cpuModel
      ? checkIn.cpuThreads
        ? t("transcoding.workers.cpuWithThreads", {
            model: checkIn.cpuModel,
            threads: checkIn.cpuThreads,
          })
        : checkIn.cpuModel
      : null;
    const hasProblems = workerHasProblems(worker);
    return (
      <div className="space-y-4">
        {hasProblems ? (
          <ul id={selectorId(idPrefix, "health")} className="space-y-1">
            {!worker.acceptsDispatch ? (
              <li
                id={selectorId(idPrefix, "dispatch-refused")}
                data-code={worker.dispatchRefusalReason ?? undefined}
                className={cn(
                  "flex items-start gap-2 text-sm font-medium",
                  STATUS_TONE_CLASS.warn,
                )}
              >
                <Ban className="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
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
                className={cn(
                  "flex items-start gap-2 text-sm",
                  STATUS_TONE_CLASS.warn,
                )}
              >
                <Ban className="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
                {transcodeWorkerProblemMessage(problem, t)}
              </li>
            ))}
            {(checkIn?.healthProblems ?? []).map((code) => (
              <li
                key={code}
                data-code={code}
                className={cn(
                  "flex items-start gap-2 text-sm",
                  STATUS_TONE_CLASS.warn,
                )}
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
        {checkIn ? (
          <dl className="grid gap-x-8 gap-y-3 sm:grid-cols-2 lg:grid-cols-4">
            <Fact
              label={t("transcoding.workers.runtime")}
              value={t(`transcoding.workers.runtime.${checkIn.runtime}`)}
            />
            <Fact
              label={t("transcoding.workers.system")}
              value={
                [os, checkIn.architecture].filter(Boolean).join(" ") || null
              }
            />
            <Fact label={t("transcoding.workers.cpu")} value={cpu} />
            <Fact
              label={t("transcoding.workers.memory")}
              value={
                checkIn.memoryTotalBytes != null
                  ? formatBytes(checkIn.memoryTotalBytes)
                  : null
              }
            />
            <Fact label={t("transcoding.workers.scratch")} value={scratch} />
            <Fact
              label={t("transcoding.workers.ffmpeg")}
              value={
                checkIn.ffmpegFound
                  ? [
                      worker.ffmpegRelease ??
                        t("transcoding.workers.ffmpegNoRelease"),
                      t(FFMPEG_SOURCE_KEYS[worker.ffmpegSource]),
                    ].join(" · ")
                  : t("transcoding.workers.ffmpegNotFound")
              }
            />
            <Fact
              label={t("transcoding.workers.encoders")}
              value={
                checkIn.encodersOffered.length > 0
                  ? checkIn.encodersOffered.join(", ")
                  : null
              }
            />
            <Fact
              label={t("transcoding.workers.hardwareEncoders")}
              value={
                checkIn.hardwareEncodersPassed.length > 0
                  ? checkIn.hardwareEncodersPassed.join(", ")
                  : t("label.none")
              }
            />
          </dl>
        ) : null}
        <div className="flex flex-wrap gap-2">
          {worker.status === "SEEN" ? (
            <Button
              id={selectorId(idPrefix, "capabilities")}
              type="button"
              variant="outline"
              size="sm"
              onClick={() => setCapabilitiesWorkerId(worker.id)}
            >
              {t("transcoding.workers.capabilities")}
            </Button>
          ) : null}
          <Button
            id={selectorId(idPrefix, "mappings")}
            type="button"
            variant="outline"
            size="sm"
            onClick={() => setMappingsWorkerId(worker.id)}
          >
            {t("transcoding.mappings.open")}
          </Button>
          <Button
            id={selectorId(idPrefix, "threads")}
            type="button"
            variant="outline"
            size="sm"
            onClick={() => setThreadsWorkerId(worker.id)}
          >
            {worker.cpuThreads.mode === "COUNT"
              ? t("transcoding.threads.openCount", {
                  count: worker.cpuThreads.count ?? "?",
                })
              : t("transcoding.threads.open")}
          </Button>
          {worker.parkedJobCount > 0 ? (
            <Button
              id={selectorId(idPrefix, "parked")}
              type="button"
              variant="outline"
              size="sm"
              onClick={() => setParkedWorkerId(worker.id)}
            >
              {t("transcoding.workers.parkedJobs")}
            </Button>
          ) : null}
        </div>
      </div>
    );
  };

  return (
    <div className="space-y-4">
      <TranscodeSectionCard
        id="settings-transcoding-workers"
        title={t("transcoding.workers.title")}
        help={t("transcoding.workers.help")}
      >
        <Table id="settings-transcoding-workers-table">
          <TableHeader>
            <SectionTableHeadRow>
              <SectionTableHead className="w-10" />
              <SectionTableHead>{t("label.name")}</SectionTableHead>
              <SectionTableHead>{t("label.status")}</SectionTableHead>
              <SectionTableHead>{t("label.version")}</SectionTableHead>
              <SectionTableHead>
                {t("transcoding.workers.ffmpeg")}
              </SectionTableHead>
              <SectionTableHead className="w-36 text-right">
                {t("label.actions")}
              </SectionTableHead>
            </SectionTableHeadRow>
          </TableHeader>
          <TableBody>
            {loading ? (
              <TableRow className={SECTION_TABLE_ROW_CLASS}>
                <TableCell colSpan={WORKER_COLUMNS}>
                  <span className="flex items-center gap-2 text-muted-foreground">
                    <LoadingMark className="h-4 w-4" />
                    {t("label.loading")}
                  </span>
                </TableCell>
              </TableRow>
            ) : !workers || workers.workers.length === 0 ? (
              <TableRow className={SECTION_TABLE_ROW_CLASS}>
                <TableCell
                  id="settings-transcoding-no-workers"
                  colSpan={WORKER_COLUMNS}
                  className="text-muted-foreground"
                >
                  {t("transcoding.workers.empty")}
                </TableCell>
              </TableRow>
            ) : (
              workers.workers.map((worker) => {
                const idPrefix = selectorId(
                  "settings-transcoding-worker",
                  worker.id,
                );
                const open =
                  openOverrides.get(worker.id) ?? workerHasProblems(worker);
                const status = statusOf(worker);
                const standing = standingLabel(worker);
                const standingClass = standingTone(worker);
                const lastLine =
                  worker.status === "AWAITING_ENROLMENT" &&
                  worker.enrolmentExpiresAt
                    ? t("transcoding.workers.tokenExpires", {
                        time: formatUiDateTime(
                          worker.enrolmentExpiresAt,
                          dateTimeFormat,
                        ),
                      })
                    : worker.lastSeenAt
                      ? t("transcoding.workers.lastSeen", {
                          time: formatUiDateTime(
                            worker.lastSeenAt,
                            dateTimeFormat,
                          ),
                        })
                      : null;
                // A worker that dropped its link while busy still holds the
                // job until it comes back or the job is reassigned.
                const holdsJob =
                  worker.status === "SEEN" && !worker.connected && worker.busy;
                const subLine = holdsJob
                  ? [t("transcoding.workers.holdsJob"), lastLine]
                      .filter(Boolean)
                      .join(" · ")
                  : lastLine;
                return (
                  <Fragment key={worker.id}>
                    <TableRow
                      id={idPrefix}
                      data-worker-name={worker.name}
                      className={SECTION_TABLE_ROW_CLASS}
                    >
                      <TableCell>
                        <button
                          type="button"
                          className="inline-flex h-6 w-6 shrink-0 items-center justify-center rounded text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
                          aria-label={t("transcoding.detailsFor", {
                            name: worker.name,
                          })}
                          aria-controls={selectorId(idPrefix, "detail")}
                          aria-expanded={open}
                          onClick={() => toggleOpen(worker, open)}
                        >
                          <ChevronRight
                            className={cn(
                              "h-4 w-4 transition-transform",
                              open && "rotate-90",
                            )}
                          />
                        </button>
                      </TableCell>
                      <TableCell className="font-medium text-[var(--scry-ink2)]">
                        {worker.name}
                      </TableCell>
                      <TableCell>
                        <div
                          id={selectorId(idPrefix, "status")}
                          className="space-y-1"
                        >
                          <div
                            className={cn(
                              "flex items-center gap-1.5",
                              status.tone
                                ? STATUS_TONE_CLASS[status.tone]
                                : null,
                            )}
                          >
                            {status.text}
                            {workerHasProblems(worker) ? (
                              <TriangleAlert
                                className={cn(
                                  "h-3.5 w-3.5 shrink-0",
                                  STATUS_TONE_CLASS.warn,
                                )}
                                aria-hidden="true"
                              />
                            ) : null}
                          </div>
                          {subLine ? (
                            <div className="text-xs text-muted-foreground">
                              {subLine}
                            </div>
                          ) : null}
                          {worker.parkedJobCount > 0 ? (
                            <button
                              id={selectorId(idPrefix, "parked-count")}
                              type="button"
                              className="text-xs text-[var(--scry-accent-text)] underline-offset-4 hover:underline"
                              onClick={() => setParkedWorkerId(worker.id)}
                            >
                              {t("transcoding.workers.parkedBadge", {
                                count: worker.parkedJobCount,
                              })}
                            </button>
                          ) : null}
                        </div>
                      </TableCell>
                      <TableCell>
                        {worker.workerVersion ? (
                          <div className="space-y-1">
                            <div>{worker.workerVersion}</div>
                            {standing && standingClass ? (
                              <div
                                id={selectorId(idPrefix, "standing")}
                                className={cn(
                                  "text-xs",
                                  STATUS_TONE_CLASS[standingClass],
                                )}
                              >
                                {standing}
                              </div>
                            ) : null}
                          </div>
                        ) : (
                          <span className="text-muted-foreground">—</span>
                        )}
                      </TableCell>
                      <TableCell>
                        {worker.ffmpegRelease ? (
                          worker.ffmpegRelease
                        ) : worker.checkIn && !worker.checkIn.ffmpegFound ? (
                          <span className={STATUS_TONE_CLASS.bad}>
                            {t("transcoding.workers.ffmpegNotFound")}
                          </span>
                        ) : (
                          <span className="text-muted-foreground">—</span>
                        )}
                      </TableCell>
                      <TableCell className="text-right">
                        <div className="flex justify-end gap-2">
                          <IconButton
                            id={selectorId(idPrefix, "rename")}
                            tone="edit"
                            label={t("transcoding.workers.rename")}
                            disabled={!canManage || busy}
                            onClick={() =>
                              setPending({
                                kind: "rename",
                                worker,
                                name: worker.name,
                              })
                            }
                          >
                            <Edit className="h-4 w-4" />
                          </IconButton>
                          {worker.status !== "REVOKED" ? (
                            <IconButton
                              id={selectorId(idPrefix, "revoke")}
                              tone="upgrade"
                              label={t("transcoding.workers.revoke")}
                              disabled={!canManage || busy}
                              onClick={() =>
                                setPending({ kind: "revoke", worker })
                              }
                            >
                              <Ban className="h-4 w-4" />
                            </IconButton>
                          ) : null}
                          <IconButton
                            id={selectorId(idPrefix, "remove")}
                            tone="delete"
                            label={t("label.remove")}
                            disabled={!canManage || busy}
                            onClick={() =>
                              setPending({ kind: "remove", worker })
                            }
                          >
                            <Trash2 className="h-4 w-4" />
                          </IconButton>
                        </div>
                      </TableCell>
                    </TableRow>
                    {open ? (
                      <TableRow
                        id={selectorId(idPrefix, "detail")}
                        className={SECTION_TABLE_DETAIL_ROW_CLASS}
                      >
                        <TableCell
                          colSpan={WORKER_COLUMNS}
                          className="bg-muted/20 p-4"
                        >
                          {renderDetail(worker, idPrefix)}
                        </TableCell>
                      </TableRow>
                    ) : null}
                  </Fragment>
                );
              })
            )}
          </TableBody>
        </Table>
      </TranscodeSectionCard>

      <div className="flex justify-center">
        <AddNewButton
          id="settings-transcoding-register-worker"
          icon={Plus}
          label={t("transcoding.workers.register")}
          disabled={!canManage || busy}
          onClick={() => {
            setRegisterName("");
            setRegisterOpen(true);
          }}
        />
      </div>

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
          <div className={SECTION_FRAME_CLASS}>
            <div className="p-3">
              <Input
                id={TOKEN_FIELD_ID}
                readOnly
                aria-label={t("transcoding.workers.tokenTitle", {
                  name: issuedToken?.name ?? "",
                })}
                value={issuedToken?.token ?? ""}
                className="font-mono text-xs"
                onFocus={() => selectFieldById(TOKEN_FIELD_ID)}
              />
            </div>
            <div className={cn(SECTION_FOOTER_CLASS, "flex justify-end")}>
              <Button
                id="settings-transcoding-token-copy"
                type="button"
                variant="outline"
                size="sm"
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
    </div>
  );
}
