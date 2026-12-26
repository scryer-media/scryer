import {
  ChevronRight,
  Copy,
  Plus,
  TriangleAlert,
  Pencil,
  CircleMinus,
  ShieldX,
} from "lucide-react";
import { Fragment, useCallback, useMemo, useRef, useState } from "react";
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
import {
  TranscodeWorkerDetail,
  transcodeWorkerStatus,
  workerHasProblems,
} from "@/components/views/settings/transcoding/transcode-worker-detail";
import { TranscodeWorkerCapabilitiesDialog } from "@/components/views/settings/transcoding/transcode-worker-capabilities-dialog";
import { TranscodeStorageMappingsDialog } from "@/components/views/settings/transcoding/transcode-storage-mappings-dialog";
import { TranscodeThreadsDialog } from "@/components/views/settings/transcoding/transcode-threads-dialog";
import { TranscodeWorkerPairings } from "@/components/views/settings/transcoding/transcode-worker-pairings";
import { TranscodeWorkerParkedJobsDialog } from "@/components/views/settings/transcoding/transcode-worker-parked-jobs-dialog";
import {
  TranscodeWorkerScheduleDialog,
  TranscodeWorkerScheduleStatus,
} from "@/components/views/settings/transcoding/transcode-worker-schedule-dialog";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useItemMenu, type ItemMenuEntry } from "@/components/ui/item-menu";
import {
  joinMenuGroups,
  openMenuEntries,
} from "@/components/views/series-overview/series-item-menu";
import {
  RECORD_MENU_CLASS,
  recordMenuItem,
  useRecordMenuGesture,
} from "@/components/views/settings/record-menu";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import {
  opticalDrivesForWorkersQuery,
  type OpticalDrive,
} from "@/lib/graphql/optical";
import {
  registerTranscodeWorkerMutation,
  removeTranscodeWorkerMutation,
  renameTranscodeWorkerMutation,
  revokeTranscodeWorkerMutation,
  transcodeWorkersChangedSubscription,
  transcodeWorkersQuery,
  type ListedTranscodeWorker,
  type TranscodeWorker,
  type TranscodeWorkers,
} from "@/lib/graphql/transcoding";
import { useAuth } from "@/lib/hooks/use-auth";
import { useRefreshAt } from "@/lib/hooks/use-refresh-at";
import { useRefreshOnChange } from "@/lib/hooks/use-refresh-on-change";
import { cn } from "@/lib/utils";
import { copyText, selectFieldById } from "@/lib/utils/clipboard";
import { formatUiDateTime } from "@/lib/utils/date-format";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  hasAnyLibraryPermission,
  LIBRARY_PERMISSIONS,
} from "@/lib/utils/permissions";
import { transcodeErrorMessage } from "@/lib/utils/transcode-error-message";
import { focusesFieldOnOpen } from "@/lib/utils/open-focus";
import { nextScheduleChange } from "@/lib/utils/transcode-schedule-week";
import { WORKER_NAME_MAX_CHARS } from "@/lib/utils/transcode-worker-pairing";
import { workerLinkNotice } from "@/lib/utils/transcode-worker-link";
import { workerIsProbing } from "@/lib/utils/transcode-worker-state";

type WorkersResult = { transcodeWorkers?: TranscodeWorkers | null };
type RegisterResult = {
  registerTranscodeWorker?: {
    enrolmentToken: string;
    enrolmentString: string | null;
    worker: ListedTranscodeWorker;
  } | null;
};

type PendingAction =
  | { kind: "rename"; worker: TranscodeWorker; name: string }
  | { kind: "revoke"; worker: TranscodeWorker }
  | { kind: "remove"; worker: TranscodeWorker };

const TOKEN_FIELD_ID = "settings-transcoding-worker-token";
const WORKER_COLUMNS = 6;

const workerId = (worker: TranscodeWorker) => worker.id;
const NO_WORKERS: readonly ListedTranscodeWorker[] = [];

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
  const { user } = useAuth();
  // Drives are listed to those who resolve imports, and only while optical
  // imports are on; the list is empty otherwise.
  const canSeeDrives = hasAnyLibraryPermission(
    user,
    LIBRARY_PERMISSIONS.resolveImports,
  );
  const [drives, setDrives] = useState<Omit<OpticalDrive, "workerName">[]>([]);
  const drivesByWorker = useMemo(() => {
    const byWorker = new Map<string, Omit<OpticalDrive, "workerName">[]>();
    for (const drive of drives) {
      const list = byWorker.get(drive.workerId);
      if (list) list.push(drive);
      else byWorker.set(drive.workerId, [drive]);
    }
    return byWorker;
  }, [drives]);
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

  /** The worker whose schedule is open, by id. */
  const [scheduleWorkerId, setScheduleWorkerId] = useState<string | null>(null);
  const scheduleWorker =
    workers?.workers.find((worker) => worker.id === scheduleWorkerId) ?? null;

  const shown = useRef(false);

  const load = useCallback(async () => {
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
      shown.current = true;
      if (canSeeDrives) {
        // A drive check-in rings the same change; a failed read keeps the
        // drives on screen.
        const drivesResult = await client
          .query<{ opticalDrives?: Omit<OpticalDrive, "workerName">[] }>(
            opticalDrivesForWorkersQuery,
            {},
            { requestPolicy: "network-only" },
          )
          .toPromise();
        if (!drivesResult.error)
          setDrives(drivesResult.data?.opticalDrives ?? []);
      }
    } catch (error) {
      // The list on screen stays, and the next change reads it again.
      if (shown.current) return;
      setGlobalStatus(
        transcodeErrorMessage(error, t, t("status.failedToLoad")),
        {
          level: "ERROR",
        },
      );
    } finally {
      setLoading(false);
    }
  }, [canSeeDrives, client, setGlobalStatus, t]);

  useRefreshOnChange({
    subscription: transcodeWorkersChangedSubscription,
    requestKey: "transcodeWorkersChanged.workers",
    refresh: load,
  });

  // A worker's schedule opens or closes without anything ringing.
  useRefreshAt(
    nextScheduleChange(workers?.workers.map((worker) => worker.schedule) ?? []),
    load,
  );

  const replaceWorker = (
    worker: TranscodeWorker & Partial<ListedTranscodeWorker>,
  ) =>
    setWorkers((current) =>
      current
        ? {
            ...current,
            workers: current.workers.map((existing) =>
              existing.id === worker.id ? { ...existing, ...worker } : existing,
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
                // The list may have been read again with the worker in it.
                workers: [
                  ...current.workers.filter(
                    (worker) => worker.id !== result.worker.id,
                  ),
                  result.worker,
                ].sort((a, b) => a.name.localeCompare(b.name)),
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

  const statusOf = (worker: TranscodeWorker) =>
    transcodeWorkerStatus(worker, t);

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

  const isOpen = (worker: TranscodeWorker) =>
    openOverrides.get(worker.id) ?? workerHasProblems(worker);

  const itemMenu = useItemMenu();
  const menuGesture = useRecordMenuGesture({
    menu: itemMenu,
    records: workers?.workers ?? NO_WORKERS,
    recordId: workerId,
    contents: (worker) => {
      const disabled = !canManage || busy;
      const details: ItemMenuEntry[] = [];
      if (worker.status === "SEEN") {
        details.push({
          kind: "action",
          id: "capabilities",
          label: t("transcoding.workers.capabilities"),
          onSelect: () => setCapabilitiesWorkerId(worker.id),
        });
      }
      details.push(
        {
          kind: "action",
          id: "mappings",
          label: t("transcoding.mappings.open"),
          onSelect: () => setMappingsWorkerId(worker.id),
        },
        {
          kind: "action",
          id: "threads",
          label:
            worker.cpuThreads.mode === "COUNT"
              ? t("transcoding.threads.openCount", {
                  count: worker.cpuThreads.count ?? "?",
                })
              : t("transcoding.threads.open"),
          onSelect: () => setThreadsWorkerId(worker.id),
        },
        {
          kind: "action",
          id: "schedule",
          label: t("transcoding.settings.schedule"),
          onSelect: () => setScheduleWorkerId(worker.id),
        },
      );
      if (worker.parkedJobCount > 0) {
        details.push({
          kind: "action",
          id: "parked",
          label: t("transcoding.workers.parkedJobs"),
          onSelect: () => setParkedWorkerId(worker.id),
        });
      }
      const remove: ItemMenuEntry[] = [];
      if (worker.status !== "REVOKED") {
        remove.push({
          kind: "action",
          id: "revoke",
          label: t("transcoding.workers.revoke"),
          icon: ShieldX,
          tone: "danger",
          disabled: disabled,
          onSelect: () => setPending({ kind: "revoke", worker }),
        });
      }
      remove.push({
        kind: "action",
        id: "remove",
        label: t("label.remove"),
        icon: CircleMinus,
        tone: "danger",
        disabled: disabled,
        onSelect: () => setPending({ kind: "remove", worker }),
      });
      return {
        name: worker.name,
        entries: joinMenuGroups([
          openMenuEntries(t, isOpen(worker), () => toggleOpen(worker, false)),
          [
            {
              kind: "action",
              id: "rename",
              label: t("transcoding.workers.rename"),
              icon: Pencil,
              disabled: disabled,
              onSelect: () =>
                setPending({ kind: "rename", worker, name: worker.name }),
            },
          ],
          details,
          remove,
        ]),
      };
    },
  });

  const renderDetail = (worker: TranscodeWorker, idPrefix: string) => (
    <TranscodeWorkerDetail
      worker={worker}
      idPrefix={idPrefix}
      t={t}
      opticalDrives={drivesByWorker.get(worker.id)}
      actions={
        <>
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
          <Button
            id={selectorId(idPrefix, "schedule")}
            type="button"
            variant="outline"
            size="sm"
            onClick={() => setScheduleWorkerId(worker.id)}
          >
            {t("transcoding.settings.schedule")}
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
        </>
      }
    />
  );

  const linkNotice = workers ? workerLinkNotice(workers.link) : null;

  return (
    <div className="space-y-4">
      {canManage ? (
        <TranscodeWorkerPairings workers={workers?.workers ?? NO_WORKERS} />
      ) : null}
      <TranscodeSectionCard
        id="settings-transcoding-workers"
        title={t("transcoding.workers.title")}
        help={t("transcoding.workers.help")}
        aside={
          <AddNewButton
            id="settings-transcoding-register-worker"
            size="header"
            icon={Plus}
            label={t("transcoding.workers.register")}
            disabled={!canManage || busy}
            onClick={() => {
              setRegisterName("");
              setRegisterOpen(true);
            }}
          />
        }
      >
        {linkNotice ? (
          <p
            id="settings-transcoding-worker-link"
            role={linkNotice.kind === "problem" ? "alert" : undefined}
            className={cn(
              "px-3 py-2 text-sm",
              linkNotice.kind === "problem"
                ? "text-destructive"
                : "text-muted-foreground",
            )}
          >
            {t(linkNotice.key, linkNotice.values)}
          </p>
        ) : null}
        <Table stacked id="settings-transcoding-workers-table" {...menuGesture}>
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
                const open = isOpen(worker);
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
                      data-status={worker.status}
                      data-connected={worker.connected ? "true" : "false"}
                      {...recordMenuItem(worker.id)}
                      className={cn(SECTION_TABLE_ROW_CLASS, RECORD_MENU_CLASS)}
                    >
                      <TableCell stack="lead">
                        <button
                          id={selectorId(idPrefix, "toggle")}
                          type="button"
                          className="touch-target inline-flex h-6 w-6 shrink-0 items-center justify-center rounded text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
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
                      <TableCell data-label={t("label.status")}>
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
                          {worker.status !== "REVOKED" ? (
                            <TranscodeWorkerScheduleStatus
                              id={selectorId(idPrefix, "outside-schedule")}
                              schedule={worker.schedule}
                            />
                          ) : null}
                          {worker.parkedJobCount > 0 ? (
                            <button
                              id={selectorId(idPrefix, "parked-count")}
                              type="button"
                              className="touch-target text-xs text-[var(--scry-accent-text)] underline-offset-4 hover:underline"
                              onClick={() => setParkedWorkerId(worker.id)}
                            >
                              {t("transcoding.workers.parkedBadge", {
                                count: worker.parkedJobCount,
                              })}
                            </button>
                          ) : null}
                        </div>
                      </TableCell>
                      <TableCell data-label={t("label.version")}>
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
                      <TableCell data-label={t("transcoding.workers.ffmpeg")}>
                        {worker.ffmpegRelease ? (
                          worker.ffmpegRelease
                        ) : worker.checkIn &&
                          !worker.checkIn.ffmpegFound &&
                          !workerIsProbing(worker) ? (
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
                            <Pencil className="h-4 w-4" />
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
                              <ShieldX className="h-4 w-4" />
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
                            <CircleMinus className="h-4 w-4" />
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
                autoFocus={focusesFieldOnOpen()}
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
                autoFocus={focusesFieldOnOpen()}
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

      {scheduleWorker ? (
        <TranscodeWorkerScheduleDialog
          key={scheduleWorker.id}
          workerName={scheduleWorker.name}
          schedule={scheduleWorker.schedule}
          canManage={canManage}
          onSaved={(schedule) => replaceWorker({ ...scheduleWorker, schedule })}
          onClose={() => setScheduleWorkerId(null)}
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
      {itemMenu.element}
    </div>
  );
}
