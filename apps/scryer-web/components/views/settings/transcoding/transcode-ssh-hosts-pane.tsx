import {
  ChevronRight,
  Edit,
  Plus,
  TriangleAlert,
  CircleMinus,
} from "lucide-react";
import { Fragment, useCallback, useRef, useState } from "react";
import { Link } from "react-router";
import { useClient } from "urql";
import { AddNewButton } from "@/components/common/add-new-button";
import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { InfoHelp } from "@/components/common/info-help";
import { LoadingMark } from "@/components/common/loading-mark";
import type { Translate } from "@/components/root/types";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { IconButton } from "@/components/ui/icon-button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import {
  Table,
  TableBody,
  TableCell,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import {
  SECTION_FOOTER_CLASS,
  SECTION_TABLE_DETAIL_ROW_CLASS,
  SECTION_TABLE_ROW_CLASS,
  STATUS_TONE_CLASS,
  SectionTableHead,
  SectionTableHeadRow,
  TranscodeSectionCard,
} from "@/components/views/settings/transcoding/transcode-section-card";
import { TranscodeStorageMappingsDialog } from "@/components/views/settings/transcoding/transcode-storage-mappings-dialog";
import { TranscodeThreadsDialog } from "@/components/views/settings/transcoding/transcode-threads-dialog";
import { TranscodeWorkerCapabilitiesDialog } from "@/components/views/settings/transcoding/transcode-worker-capabilities-dialog";
import {
  TranscodeWorkerDetail,
  transcodeWorkerStatus,
  workerHasProblems,
} from "@/components/views/settings/transcoding/transcode-worker-detail";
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
  createTranscodeSshHostMutation,
  removeTranscodeSshHostMutation,
  resetTranscodeSshHostWorkerKeyMutation,
  setTranscodeSshHostEnabledMutation,
  transcodeSshHostsQuery,
  updateTranscodeSshHostMutation,
  type TranscodeSshHost,
  type TranscodeSshHostSettingsInput,
} from "@/lib/graphql/transcode-ssh-hosts";
import {
  transcodeSshProxyOptionsQuery,
  transcodeWorkersChangedSubscription,
  type TranscodeSshProxyOption,
} from "@/lib/graphql/transcoding";
import { useRefreshAt } from "@/lib/hooks/use-refresh-at";
import { useRefreshOnChange } from "@/lib/hooks/use-refresh-on-change";
import { cn } from "@/lib/utils";
import { formatUiDateTime } from "@/lib/utils/date-format";
import { selectorId } from "@/lib/utils/dom-ids";
import { nextScheduleChange } from "@/lib/utils/transcode-schedule-week";
import { buildViewPath } from "@/lib/utils/routing";
import {
  TRANSCODE_REFUSAL_KEYS,
  transcodeErrorMessage,
} from "@/lib/utils/transcode-error-message";
import { focusesFieldOnOpen } from "@/lib/utils/open-focus";

/** The longest SSH host name the server keeps. */
const SSH_HOST_NAME_MAX_CHARS = 64;
/** The longest ffmpeg or worker path the server keeps. */
const HOST_PATH_MAX_CHARS = 1024;
const SCRATCH_DIR_MAX_CHARS = 4096;
/** The proxy provider an SSH host is reached through. */
const SSH_TUNNEL_PROVIDER = "ssh_tunnel";
const SSH_COLUMNS = 7;

/** The host being added (`id` null) or edited. */
type Draft = TranscodeSshHostSettingsInput & { id: string | null };

/** Whether a draft differs from the one the form opened with. */
function draftChanged(start: Draft, current: Draft): boolean {
  return (
    start.name !== current.name ||
    start.proxyConfigId !== current.proxyConfigId ||
    (start.ffmpegPath ?? "") !== (current.ffmpegPath ?? "") ||
    start.workerPath !== current.workerPath ||
    start.scratchDir !== current.scratchDir ||
    start.isEnabled !== current.isEnabled
  );
}

function sortHosts(hosts: TranscodeSshHost[]): TranscodeSshHost[] {
  return [...hosts].sort((a, b) =>
    a.name.localeCompare(b.name, undefined, { sensitivity: "base" }),
  );
}

/**
 * Why a host's worker last ended, by its code. A code this client does not
 * know shows the server's sentence.
 */
function workerExitMessage(host: TranscodeSshHost, t: Translate): string {
  const code = host.workerExitReason ?? "";
  return Object.hasOwn(TRANSCODE_REFUSAL_KEYS, code)
    ? t(TRANSCODE_REFUSAL_KEYS[code])
    : (host.workerExitMessage ?? code);
}

/** Whether a host has anything wrong to show in its detail. */
function hostHasProblems(host: TranscodeSshHost): boolean {
  return (
    host.proxyName === null ||
    !host.proxyEnabled ||
    (host.worker !== null
      ? !host.worker.connected || workerHasProblems(host.worker)
      : host.workerExitReason !== null)
  );
}

/** A host's state in a few words, with the tone to show it in. */
function hostStatus(
  host: TranscodeSshHost,
  t: Translate,
): { text: string; tone: keyof typeof STATUS_TONE_CLASS | null } {
  if (host.worker?.connected) return transcodeWorkerStatus(host.worker, t);
  if (host.workerExitReason) {
    return { text: workerExitMessage(host, t), tone: "bad" };
  }
  return host.worker
    ? transcodeWorkerStatus(host.worker, t)
    : { text: t("transcoding.sshHosts.workerNotStarted"), tone: "muted" };
}

const sshHostId = (host: TranscodeSshHost) => host.id;
const NO_HOSTS: readonly TranscodeSshHost[] = [];

/**
 * Machines Scryer reaches over an SSH tunnel proxy and starts its worker on.
 * Each host's worker is shown with the detail every worker has.
 */
export function TranscodeSshHostsPane({
  canManageSystem,
}: {
  canManageSystem: boolean;
}) {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const dateTimeFormat = useUiDateTimeFormat();
  const [hosts, setHosts] = useState<TranscodeSshHost[] | null>(null);
  const [proxies, setProxies] = useState<TranscodeSshProxyOption[]>([]);
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);
  const [draft, setDraft] = useState<Draft | null>(null);
  // The draft as the form opened it, to tell whether it was changed.
  const [draftStart, setDraftStart] = useState<Draft | null>(null);
  // A draft waiting for the open one's changes to be discarded.
  const [pendingDraft, setPendingDraft] = useState<Draft | null>(null);
  const [draftError, setDraftError] = useState<string | null>(null);
  const [removing, setRemoving] = useState<TranscodeSshHost | null>(null);
  const [resetting, setResetting] = useState<TranscodeSshHost | null>(null);
  const [dialog, setDialog] = useState<{
    kind: "mappings" | "threads" | "schedule" | "capabilities" | "parked";
    hostId: string;
  } | null>(null);
  const dialogHost = hosts?.find((host) => host.id === dialog?.hostId) ?? null;
  /**
   * Rows the operator opened or closed. A row with a problem starts open;
   * the rest start closed.
   */
  const [openOverrides, setOpenOverrides] = useState<Map<string, boolean>>(
    () => new Map(),
  );

  const shown = useRef(false);

  const load = useCallback(async () => {
    try {
      const [hostsResult, proxiesResult] = await Promise.all([
        client
          .query<{ transcodeSshHosts?: TranscodeSshHost[] | null }>(
            transcodeSshHostsQuery,
            {},
            { requestPolicy: "network-only" },
          )
          .toPromise(),
        client
          .query<{ proxyConfigs?: TranscodeSshProxyOption[] | null }>(
            transcodeSshProxyOptionsQuery,
            {},
            { requestPolicy: "network-only" },
          )
          .toPromise(),
      ]);
      if (hostsResult.error) throw hostsResult.error;
      if (proxiesResult.error) throw proxiesResult.error;
      setHosts(sortHosts(hostsResult.data?.transcodeSshHosts ?? []));
      setProxies(
        (proxiesResult.data?.proxyConfigs ?? [])
          .filter((proxy) => proxy.providerType === SSH_TUNNEL_PROVIDER)
          .sort((a, b) => a.name.localeCompare(b.name)),
      );
      shown.current = true;
    } catch (error) {
      // The list on screen stays, and the next change reads it again.
      if (shown.current) return;
      setGlobalStatus(
        transcodeErrorMessage(error, t, t("status.failedToLoad")),
        { level: "ERROR" },
      );
    } finally {
      setLoading(false);
    }
  }, [client, setGlobalStatus, t]);

  useRefreshOnChange({
    subscription: transcodeWorkersChangedSubscription,
    requestKey: "transcodeWorkersChanged.sshHosts",
    refresh: load,
  });

  // A worker's schedule opens or closes without anything ringing.
  useRefreshAt(
    nextScheduleChange(hosts?.map((host) => host.schedule) ?? []),
    load,
  );

  const replaceHost = (host: TranscodeSshHost) =>
    setHosts((current) =>
      current
        ? sortHosts([
            ...current.filter((existing) => existing.id !== host.id),
            host,
          ])
        : current,
    );

  const fail = (error: unknown) =>
    setGlobalStatus(
      transcodeErrorMessage(error, t, t("status.failedToUpdate")),
      { level: "ERROR" },
    );

  const showDraft = (next: Draft | null) => {
    setDraftError(null);
    setDraft(next);
    setDraftStart(next);
  };
  const openDraft = (next: Draft) => {
    if (draft && draftStart && draftChanged(draftStart, draft)) {
      setPendingDraft(next);
      return;
    }
    showDraft(next);
  };

  const openAdd = () => {
    const firstOn = proxies.find((proxy) => proxy.isEnabled) ?? proxies[0];
    openDraft({
      id: null,
      name: "",
      proxyConfigId: firstOn?.id ?? "",
      ffmpegPath: "",
      workerPath: "",
      scratchDir: "",
      isEnabled: firstOn?.isEnabled ?? false,
    });
  };

  const openEdit = (host: TranscodeSshHost) => {
    // The host already open stays as it is.
    if (draft?.id === host.id) return;
    openDraft({
      id: host.id,
      name: host.name,
      proxyConfigId: host.proxyConfigId,
      ffmpegPath: host.ffmpegPath,
      workerPath: host.workerPath,
      scratchDir: host.scratchDir,
      isEnabled: host.isEnabled,
    });
  };

  const saveDraft = async () => {
    if (!draft) return;
    setBusy(true);
    setDraftError(null);
    const input: TranscodeSshHostSettingsInput = {
      name: draft.name.trim(),
      proxyConfigId: draft.proxyConfigId,
      ffmpegPath: draft.ffmpegPath?.trim() ? draft.ffmpegPath.trim() : null,
      workerPath: draft.workerPath.trim(),
      scratchDir: draft.scratchDir.trim(),
      isEnabled: draft.isEnabled,
    };
    try {
      if (draft.id === null) {
        const { data, error } = await client
          .mutation<{ createTranscodeSshHost?: TranscodeSshHost | null }>(
            createTranscodeSshHostMutation,
            { input },
          )
          .toPromise();
        if (error) throw error;
        if (data?.createTranscodeSshHost) {
          replaceHost(data.createTranscodeSshHost);
        }
      } else {
        const { data, error } = await client
          .mutation<{ updateTranscodeSshHost?: TranscodeSshHost | null }>(
            updateTranscodeSshHostMutation,
            { id: draft.id, input },
          )
          .toPromise();
        if (error) throw error;
        if (data?.updateTranscodeSshHost) {
          replaceHost(data.updateTranscodeSshHost);
        }
      }
      showDraft(null);
    } catch (error) {
      setDraftError(
        transcodeErrorMessage(error, t, t("status.failedToUpdate")),
      );
    } finally {
      setBusy(false);
    }
  };

  const setEnabled = async (host: TranscodeSshHost, enabled: boolean) => {
    setBusy(true);
    try {
      const { data, error } = await client
        .mutation<{ setTranscodeSshHostEnabled?: TranscodeSshHost | null }>(
          setTranscodeSshHostEnabledMutation,
          { id: host.id, enabled },
        )
        .toPromise();
      if (error) throw error;
      if (data?.setTranscodeSshHostEnabled) {
        replaceHost(data.setTranscodeSshHostEnabled);
      }
    } catch (error) {
      fail(error);
    } finally {
      setBusy(false);
    }
  };

  const resetKey = async () => {
    if (!resetting) return;
    setBusy(true);
    try {
      const { error } = await client
        .mutation(resetTranscodeSshHostWorkerKeyMutation, { id: resetting.id })
        .toPromise();
      if (error) throw error;
      setResetting(null);
      setGlobalStatus(t("transcoding.sshHosts.resetWorkerKeyDone"), {
        level: "SUCCESS",
      });
    } catch (error) {
      fail(error);
    } finally {
      setBusy(false);
    }
  };

  const remove = async () => {
    if (!removing) return;
    setBusy(true);
    try {
      const { error } = await client
        .mutation(removeTranscodeSshHostMutation, { id: removing.id })
        .toPromise();
      if (error) throw error;
      const removedId = removing.id;
      setHosts((current) =>
        current ? current.filter((host) => host.id !== removedId) : current,
      );
      setRemoving(null);
      // The host being edited is gone; so is its form.
      if (draft?.id === removedId) showDraft(null);
      if (pendingDraft?.id === removedId) setPendingDraft(null);
    } catch (error) {
      fail(error);
    } finally {
      setBusy(false);
    }
  };

  const proxyLink = (
    <Link
      id="settings-transcoding-ssh-proxies-link"
      to={buildViewPath("settings", "proxies")}
      className="touch-target font-medium text-[var(--scry-accent-text,inherit)] underline-offset-4 hover:underline"
    >
      {t("transcoding.sshHosts.openProxies")}
    </Link>
  );

  const toggleOpen = (host: TranscodeSshHost, open: boolean) =>
    setOpenOverrides((current) => {
      const next = new Map(current);
      next.set(host.id, !open);
      return next;
    });

  const isOpen = (host: TranscodeSshHost) =>
    openOverrides.get(host.id) ?? hostHasProblems(host);

  const itemMenu = useItemMenu();
  const menuGesture = useRecordMenuGesture({
    menu: itemMenu,
    records: hosts ?? NO_HOSTS,
    recordId: sshHostId,
    contents: (host) => {
      const details: ItemMenuEntry[] = [];
      if (host.worker?.status === "SEEN") {
        details.push({
          kind: "action",
          id: "capabilities",
          label: t("transcoding.workers.capabilities"),
          onSelect: () => setDialog({ kind: "capabilities", hostId: host.id }),
        });
      }
      if (host.worker && host.worker.parkedJobCount > 0) {
        details.push({
          kind: "action",
          id: "parked",
          label: t("transcoding.workers.parkedJobs"),
          onSelect: () => setDialog({ kind: "parked", hostId: host.id }),
        });
      }
      details.push(
        {
          kind: "action",
          id: "mappings",
          label: t("transcoding.mappings.open"),
          onSelect: () => setDialog({ kind: "mappings", hostId: host.id }),
        },
        {
          kind: "action",
          id: "threads",
          label:
            host.cpuThreads.mode === "COUNT"
              ? t("transcoding.threads.openCount", {
                  count: host.cpuThreads.count ?? "?",
                })
              : t("transcoding.threads.open"),
          onSelect: () => setDialog({ kind: "threads", hostId: host.id }),
        },
        {
          kind: "action",
          id: "schedule",
          label: t("transcoding.settings.schedule"),
          onSelect: () => setDialog({ kind: "schedule", hostId: host.id }),
        },
      );
      if (canManageSystem) {
        details.push({
          kind: "action",
          id: "reset-key",
          label: t("transcoding.sshHosts.resetWorkerKey"),
          disabled: busy,
          onSelect: () => setResetting(host),
        });
      }
      return {
        name: host.name,
        entries: joinMenuGroups([
          openMenuEntries(t, isOpen(host), () => toggleOpen(host, false)),
          [
            {
              kind: "action",
              id: "edit",
              label: t("label.edit"),
              icon: Edit,
              disabled: busy,
              onSelect: () => openEdit(host),
            },
          ],
          details,
          [
            {
              kind: "action",
              id: "remove",
              label: t("label.remove"),
              icon: CircleMinus,
              tone: "danger",
              disabled: busy,
              onSelect: () => setRemoving(host),
            },
          ],
        ]),
      };
    },
  });

  const renderDetail = (host: TranscodeSshHost, idPrefix: string) => {
    const worker = host.worker;
    const hostProblems = [
      host.proxyName === null
        ? {
            key: "proxy-missing",
            text: t("transcoding.sshHosts.proxyMissingHelp"),
          }
        : null,
      host.proxyName !== null && !host.proxyEnabled
        ? { key: "proxy-off", text: t("transcoding.sshHosts.proxyOffHelp") }
        : null,
    ].filter((problem) => problem !== null);
    const showExit = !worker?.connected && host.workerExitReason !== null;
    const actions = (
      <>
        {worker?.status === "SEEN" ? (
          <Button
            id={selectorId(idPrefix, "capabilities")}
            type="button"
            variant="outline"
            size="sm"
            onClick={() => setDialog({ kind: "capabilities", hostId: host.id })}
          >
            {t("transcoding.workers.capabilities")}
          </Button>
        ) : null}
        {worker && worker.parkedJobCount > 0 ? (
          <Button
            id={selectorId(idPrefix, "parked")}
            type="button"
            variant="outline"
            size="sm"
            onClick={() => setDialog({ kind: "parked", hostId: host.id })}
          >
            {t("transcoding.workers.parkedJobs")}
          </Button>
        ) : null}
        <Button
          id={selectorId(idPrefix, "mappings")}
          type="button"
          variant="outline"
          size="sm"
          onClick={() => setDialog({ kind: "mappings", hostId: host.id })}
        >
          {t("transcoding.mappings.open")}
        </Button>
        <Button
          id={selectorId(idPrefix, "threads")}
          type="button"
          variant="outline"
          size="sm"
          onClick={() => setDialog({ kind: "threads", hostId: host.id })}
        >
          {host.cpuThreads.mode === "COUNT"
            ? t("transcoding.threads.openCount", {
                count: host.cpuThreads.count ?? "?",
              })
            : t("transcoding.threads.open")}
        </Button>
        <Button
          id={selectorId(idPrefix, "schedule")}
          type="button"
          variant="outline"
          size="sm"
          onClick={() => setDialog({ kind: "schedule", hostId: host.id })}
        >
          {t("transcoding.settings.schedule")}
        </Button>
        {canManageSystem ? (
          <Button
            id={selectorId(idPrefix, "reset-key")}
            type="button"
            variant="outline"
            size="sm"
            disabled={busy}
            onClick={() => setResetting(host)}
          >
            {t("transcoding.sshHosts.resetWorkerKey")}
          </Button>
        ) : null}
      </>
    );
    return (
      <div className="space-y-4">
        {hostProblems.length > 0 || showExit || host.workerStartingAgainAt ? (
          <div className="space-y-1">
            {hostProblems.map((problem) => (
              <p
                key={problem.key}
                id={selectorId(idPrefix, problem.key)}
                className={cn(
                  "flex items-start gap-2 text-sm",
                  STATUS_TONE_CLASS.warn,
                )}
              >
                <TriangleAlert
                  className="mt-0.5 h-4 w-4 shrink-0"
                  aria-hidden="true"
                />
                {problem.text}
              </p>
            ))}
            {showExit ? (
              <p
                id={selectorId(idPrefix, "worker-exit")}
                data-code={host.workerExitReason ?? undefined}
                className={cn(
                  "flex items-start gap-2 text-sm",
                  STATUS_TONE_CLASS.warn,
                )}
              >
                <TriangleAlert
                  className="mt-0.5 h-4 w-4 shrink-0"
                  aria-hidden="true"
                />
                <span className="min-w-0 break-words">
                  {workerExitMessage(host, t)}
                </span>
              </p>
            ) : null}
            {!worker?.connected && host.workerStartingAgainAt ? (
              <p
                id={selectorId(idPrefix, "worker-starting-again")}
                className="text-xs text-muted-foreground"
              >
                {t("transcoding.sshHosts.workerStartingAgainAt", {
                  time: formatUiDateTime(
                    host.workerStartingAgainAt,
                    dateTimeFormat,
                  ),
                })}
              </p>
            ) : null}
          </div>
        ) : null}
        {worker ? (
          <TranscodeWorkerDetail
            worker={worker}
            idPrefix={idPrefix}
            t={t}
            actions={actions}
            lastExit={
              worker.connected &&
              (host.workerExitReason || host.workerExitMessage)
                ? workerExitMessage(host, t)
                : null
            }
          />
        ) : (
          <div className="flex flex-wrap gap-2">{actions}</div>
        )}
      </div>
    );
  };

  return (
    <div className="space-y-4">
      <TranscodeSectionCard
        id="settings-transcoding-ssh-hosts"
        title={t("transcoding.sshHosts.title")}
        help={t("transcoding.sshHosts.help")}
        aside={
          draft ? null : (
            <AddNewButton
              id="settings-transcoding-add-ssh-host"
              size="header"
              icon={Plus}
              label={t("transcoding.sshHosts.add")}
              disabled={busy || loading || proxies.length === 0}
              onClick={openAdd}
            />
          )
        }
      >
        <Table
          stacked
          id="settings-transcoding-ssh-hosts-table"
          {...menuGesture}
        >
          <TableHeader>
            <SectionTableHeadRow>
              <SectionTableHead className="w-10" />
              <SectionTableHead className="w-24 text-center">
                {t("label.enabled")}
              </SectionTableHead>
              <SectionTableHead>{t("label.name")}</SectionTableHead>
              <SectionTableHead>
                {t("transcoding.sshHosts.proxy")}
              </SectionTableHead>
              <SectionTableHead>
                {t("transcoding.sshHosts.workerPath")}
              </SectionTableHead>
              <SectionTableHead>{t("label.status")}</SectionTableHead>
              <SectionTableHead className="w-28 text-right">
                {t("label.actions")}
              </SectionTableHead>
            </SectionTableHeadRow>
          </TableHeader>
          <TableBody>
            {loading ? (
              <TableRow className={SECTION_TABLE_ROW_CLASS}>
                <TableCell colSpan={SSH_COLUMNS}>
                  <span className="flex items-center gap-2 text-muted-foreground">
                    <LoadingMark className="h-4 w-4" />
                    {t("label.loading")}
                  </span>
                </TableCell>
              </TableRow>
            ) : !hosts || hosts.length === 0 ? (
              <TableRow className={SECTION_TABLE_ROW_CLASS}>
                {proxies.length === 0 ? (
                  <TableCell
                    id="settings-transcoding-ssh-no-proxies"
                    colSpan={SSH_COLUMNS}
                    className="text-muted-foreground"
                  >
                    {t("transcoding.sshHosts.noProxies")} {proxyLink}
                  </TableCell>
                ) : (
                  <TableCell
                    id="settings-transcoding-no-ssh-hosts"
                    colSpan={SSH_COLUMNS}
                    className="text-muted-foreground"
                  >
                    {t("transcoding.sshHosts.empty")}
                  </TableCell>
                )}
              </TableRow>
            ) : (
              hosts.map((host) => {
                const idPrefix = selectorId(
                  "settings-transcoding-ssh-host",
                  host.id,
                );
                const open = isOpen(host);
                const status = hostStatus(host, t);
                return (
                  <Fragment key={host.id}>
                    <TableRow
                      id={idPrefix}
                      data-ssh-host-name={host.name}
                      data-worker-status={host.worker?.status ?? "NONE"}
                      data-connected={host.worker?.connected ? "true" : "false"}
                      {...recordMenuItem(host.id)}
                      className={cn(SECTION_TABLE_ROW_CLASS, RECORD_MENU_CLASS)}
                    >
                      <TableCell stack="lead">
                        <button
                          id={selectorId(idPrefix, "toggle")}
                          type="button"
                          className="touch-target inline-flex h-6 w-6 shrink-0 items-center justify-center rounded text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
                          aria-label={t("transcoding.detailsFor", {
                            name: host.name,
                          })}
                          aria-controls={selectorId(idPrefix, "detail")}
                          aria-expanded={open}
                          onClick={() => toggleOpen(host, open)}
                        >
                          <ChevronRight
                            className={cn(
                              "h-4 w-4 transition-transform",
                              open && "rotate-90",
                            )}
                          />
                        </button>
                      </TableCell>
                      <TableCell
                        data-label={t("label.enabled")}
                        className="text-center"
                      >
                        <Checkbox
                          id={selectorId(idPrefix, "enabled")}
                          size="large"
                          checked={host.isEnabled}
                          disabled={busy}
                          aria-label={t("transcoding.sshHosts.enabledFor", {
                            name: host.name,
                          })}
                          onCheckedChange={(checked) =>
                            void setEnabled(host, checked === true)
                          }
                        />
                      </TableCell>
                      <TableCell className="font-medium text-[var(--scry-ink2)]">
                        {host.name}
                      </TableCell>
                      <TableCell
                        data-label={t("transcoding.sshHosts.proxy")}
                        id={selectorId(idPrefix, "proxy")}
                        className={
                          host.proxyName === null
                            ? STATUS_TONE_CLASS.bad
                            : !host.proxyEnabled
                              ? STATUS_TONE_CLASS.warn
                              : undefined
                        }
                      >
                        {host.proxyName ??
                          t("transcoding.sshHosts.proxyRemoved")}
                      </TableCell>
                      <TableCell
                        data-label={t("transcoding.sshHosts.workerPath")}
                        className="break-all font-mono text-xs text-[var(--scry-ink2)]"
                      >
                        {host.workerPath}
                      </TableCell>
                      <TableCell data-label={t("label.status")}>
                        <p
                          id={selectorId(idPrefix, "status")}
                          data-code={host.workerExitReason ?? undefined}
                          className={cn(
                            "min-w-0 break-words",
                            status.tone && STATUS_TONE_CLASS[status.tone],
                          )}
                        >
                          {status.text}
                        </p>
                        <TranscodeWorkerScheduleStatus
                          id={selectorId(idPrefix, "outside-schedule")}
                          schedule={host.schedule}
                        />
                      </TableCell>
                      <TableCell className="text-right">
                        <div className="flex justify-end gap-2">
                          <IconButton
                            id={selectorId(idPrefix, "edit")}
                            tone="edit"
                            label={t("label.edit")}
                            disabled={busy}
                            onClick={() => openEdit(host)}
                          >
                            <Edit className="h-4 w-4" />
                          </IconButton>
                          <IconButton
                            id={selectorId(idPrefix, "remove")}
                            tone="delete"
                            label={t("label.remove")}
                            disabled={busy}
                            onClick={() => setRemoving(host)}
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
                          colSpan={SSH_COLUMNS}
                          className="bg-muted/20 p-4"
                        >
                          {renderDetail(host, idPrefix)}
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

      {draft ? (
        <form
          key={draft.id ?? "new"}
          onSubmit={(event) => {
            event.preventDefault();
            void saveDraft();
          }}
        >
          <TranscodeSectionCard
            id="settings-transcoding-ssh-host-dialog"
            title={
              draft.id === null
                ? t("transcoding.sshHosts.add")
                : t("transcoding.sshHosts.edit")
            }
            help={t("transcoding.sshHosts.dialogHelp")}
          >
            <div className="grid grid-cols-1 gap-4 p-4 sm:grid-cols-2 sm:p-5">
              <div className="min-w-0 space-y-2">
                <Label htmlFor="settings-transcoding-ssh-host-name">
                  {t("label.name")}
                </Label>
                <Input
                  id="settings-transcoding-ssh-host-name"
                  value={draft.name}
                  maxLength={SSH_HOST_NAME_MAX_CHARS}
                  autoFocus={focusesFieldOnOpen()}
                  onChange={(event) =>
                    setDraft({ ...draft, name: event.target.value })
                  }
                />
              </div>
              <div className="min-w-0 space-y-2">
                <div className="flex items-center gap-1">
                  <Label htmlFor="settings-transcoding-ssh-host-proxy">
                    {t("transcoding.sshHosts.proxy")}
                  </Label>
                  <InfoHelp
                    text={t("transcoding.sshHosts.proxyHelp")}
                    ariaLabel={t("transcoding.sshHosts.proxy")}
                  />
                </div>
                <span
                  id="settings-transcoding-ssh-host-proxy-help"
                  className="sr-only"
                >
                  {t("transcoding.sshHosts.proxyHelp")}
                </span>
                {proxies.length === 0 ? (
                  <p className="text-sm text-muted-foreground">
                    {t("transcoding.sshHosts.noProxies")} {proxyLink}
                  </p>
                ) : (
                  <Select
                    value={draft.proxyConfigId || undefined}
                    onValueChange={(proxyConfigId) =>
                      setDraft({ ...draft, proxyConfigId })
                    }
                  >
                    <SelectTrigger
                      id="settings-transcoding-ssh-host-proxy"
                      aria-describedby="settings-transcoding-ssh-host-proxy-help"
                    >
                      <SelectValue
                        placeholder={t("transcoding.sshHosts.proxyPlaceholder")}
                      />
                    </SelectTrigger>
                    <SelectContent>
                      {proxies.map((proxy) => (
                        <SelectItem
                          key={proxy.id}
                          id={selectorId(
                            "settings-transcoding-ssh-host-proxy-option",
                            proxy.name,
                          )}
                          value={proxy.id}
                        >
                          {proxy.isEnabled
                            ? proxy.name
                            : t("transcoding.sshHosts.proxyOffOption", {
                                name: proxy.name,
                              })}
                        </SelectItem>
                      ))}
                    </SelectContent>
                  </Select>
                )}
              </div>
              <PathField
                id="settings-transcoding-ssh-host-worker"
                label={t("transcoding.sshHosts.workerPath")}
                help={t("transcoding.sshHosts.workerPathHelp")}
                value={draft.workerPath}
                maxLength={HOST_PATH_MAX_CHARS}
                placeholder="/usr/local/bin/scryer-transcode-worker"
                onChange={(workerPath) => setDraft({ ...draft, workerPath })}
              />
              <PathField
                id="settings-transcoding-ssh-host-ffmpeg"
                label={t("transcoding.sshHosts.ffmpegPath")}
                help={t("transcoding.sshHosts.ffmpegPathHelp")}
                value={draft.ffmpegPath ?? ""}
                maxLength={HOST_PATH_MAX_CHARS}
                placeholder="ffmpeg"
                onChange={(ffmpegPath) => setDraft({ ...draft, ffmpegPath })}
              />
              <PathField
                id="settings-transcoding-ssh-host-scratch"
                label={t("transcoding.sshHosts.scratchDir")}
                help={t("transcoding.sshHosts.scratchDirHelp")}
                value={draft.scratchDir}
                maxLength={SCRATCH_DIR_MAX_CHARS}
                placeholder="/var/tmp/scryer-transcode"
                onChange={(scratchDir) => setDraft({ ...draft, scratchDir })}
              />
              {draft.id === null ? (
                <label className="flex items-center gap-3 text-sm font-medium sm:col-span-2">
                  <Checkbox
                    id="settings-transcoding-ssh-host-enabled"
                    size="large"
                    checked={draft.isEnabled}
                    onCheckedChange={(checked) =>
                      setDraft({ ...draft, isEnabled: checked === true })
                    }
                  />
                  {t("label.enabled")}
                </label>
              ) : null}
              {draftError ? (
                <p
                  id="settings-transcoding-ssh-host-error"
                  role="alert"
                  className={cn("text-sm sm:col-span-2", STATUS_TONE_CLASS.bad)}
                >
                  {draftError}
                </p>
              ) : null}
            </div>
            <div
              className={cn(
                SECTION_FOOTER_CLASS,
                "flex items-center justify-end gap-2",
              )}
            >
              <Button
                id="settings-transcoding-ssh-host-cancel"
                type="button"
                variant="ghost"
                size="sm"
                disabled={busy}
                onClick={() => showDraft(null)}
              >
                {t("label.cancel")}
              </Button>
              <Button
                id="settings-transcoding-ssh-host-save"
                type="submit"
                size="sm"
                disabled={
                  busy ||
                  draft.name.trim() === "" ||
                  draft.proxyConfigId === "" ||
                  draft.workerPath.trim() === "" ||
                  draft.scratchDir.trim() === ""
                }
              >
                {t("label.save")}
              </Button>
            </div>
          </TranscodeSectionCard>
        </form>
      ) : null}

      <ConfirmDialog
        open={pendingDraft !== null}
        title={t("transcoding.sshHosts.confirmDiscardTitle")}
        description={t("transcoding.sshHosts.confirmDiscardDescription")}
        confirmLabel={t("label.discard")}
        cancelLabel={t("label.cancel")}
        contentId="settings-transcoding-ssh-host-discard"
        confirmButtonId="settings-transcoding-ssh-host-discard-confirm"
        cancelButtonId="settings-transcoding-ssh-host-discard-cancel"
        onConfirm={() => {
          showDraft(pendingDraft);
          setPendingDraft(null);
        }}
        onCancel={() => setPendingDraft(null)}
      />
      <ConfirmDialog
        open={removing !== null}
        title={t("transcoding.sshHosts.removeTitle", {
          name: removing?.name ?? "",
        })}
        description={t("transcoding.sshHosts.removeHelp")}
        confirmLabel={t("label.remove")}
        cancelLabel={t("label.cancel")}
        contentId="settings-transcoding-ssh-host-confirm"
        confirmButtonId="settings-transcoding-ssh-host-confirm-button"
        isBusy={busy}
        onConfirm={remove}
        onCancel={() => setRemoving(null)}
      />
      <ConfirmDialog
        open={resetting !== null}
        title={t("transcoding.sshHosts.resetWorkerKeyTitle", {
          name: resetting?.name ?? "",
        })}
        description={t("transcoding.sshHosts.resetWorkerKeyHelp")}
        confirmLabel={t("transcoding.sshHosts.resetWorkerKey")}
        cancelLabel={t("label.cancel")}
        contentId="settings-transcoding-ssh-host-reset-key"
        confirmButtonId="settings-transcoding-ssh-host-reset-key-confirm"
        isBusy={busy}
        onConfirm={resetKey}
        onCancel={() => setResetting(null)}
      />

      {dialogHost && dialog?.kind === "mappings" ? (
        <TranscodeStorageMappingsDialog
          key={dialogHost.id}
          executorKind="SSH_HOST"
          executorId={dialogHost.id}
          executorName={dialogHost.name}
          canManage
          onClose={() => setDialog(null)}
        />
      ) : null}
      {dialogHost && dialog?.kind === "schedule" ? (
        <TranscodeWorkerScheduleDialog
          key={dialogHost.id}
          workerName={dialogHost.name}
          schedule={dialogHost.schedule}
          canManage
          onSaved={(schedule) => replaceHost({ ...dialogHost, schedule })}
          onClose={() => setDialog(null)}
        />
      ) : null}
      {dialogHost && dialog?.kind === "threads" ? (
        <TranscodeThreadsDialog
          key={dialogHost.id}
          executorKind="SSH_HOST"
          executorId={dialogHost.id}
          executorName={dialogHost.name}
          threads={dialogHost.cpuThreads}
          canManage
          onSaved={(cpuThreads) => replaceHost({ ...dialogHost, cpuThreads })}
          onClose={() => setDialog(null)}
        />
      ) : null}
      {dialogHost?.worker && dialog?.kind === "capabilities" ? (
        <TranscodeWorkerCapabilitiesDialog
          key={dialogHost.id}
          worker={dialogHost.worker}
          onClose={() => setDialog(null)}
        />
      ) : null}
      {dialogHost?.worker && dialog?.kind === "parked" ? (
        <TranscodeWorkerParkedJobsDialog
          key={dialogHost.id}
          worker={dialogHost.worker}
          canManage
          onWorkerChange={(worker) => replaceHost({ ...dialogHost, worker })}
          onClose={() => setDialog(null)}
        />
      ) : null}
      {itemMenu.element}
    </div>
  );
}

/** A path on the host, with its help. */
function PathField({
  id,
  label,
  help,
  value,
  maxLength,
  placeholder,
  onChange,
}: {
  id: string;
  label: string;
  help: string;
  value: string;
  maxLength: number;
  placeholder: string;
  onChange: (value: string) => void;
}) {
  return (
    <div className="min-w-0 space-y-2">
      <div className="flex items-center gap-1">
        <Label htmlFor={id}>{label}</Label>
        <InfoHelp text={help} ariaLabel={label} />
      </div>
      <span id={`${id}-help`} className="sr-only">
        {help}
      </span>
      <Input
        id={id}
        aria-describedby={`${id}-help`}
        value={value}
        maxLength={maxLength}
        placeholder={placeholder}
        className="font-mono text-xs"
        onChange={(event) => onChange(event.target.value)}
      />
    </div>
  );
}
