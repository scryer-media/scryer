import {
  Check,
  ChevronRight,
  CircleMinus,
  Edit,
  Plus,
  Trash2,
  TriangleAlert,
  X,
} from "lucide-react";
import { Fragment, useCallback, useEffect, useState } from "react";
import { Link } from "react-router";
import { useClient } from "urql";
import { AddNewButton } from "@/components/common/add-new-button";
import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { InfoHelp } from "@/components/common/info-help";
import { LoadingMark } from "@/components/common/loading-mark";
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
import { TranscodeSshHostCapabilitiesDialog } from "@/components/views/settings/transcoding/transcode-worker-capabilities-dialog";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import {
  createTranscodeSshHostMutation,
  probeTranscodeSshHostMutation,
  removeTranscodeSshHostMutation,
  setTranscodeSshHostEnabledMutation,
  transcodeSshHostSourceForwardsQuery,
  transcodeSshHostsQuery,
  transcodeSshProxyOptionsQuery,
  updateTranscodeSshHostMutation,
  type TranscodeSshHost,
  type TranscodeSshHostProbe,
  type TranscodeSshHostSettingsInput,
  type TranscodeSshProxyOption,
} from "@/lib/graphql/transcoding";
import { cn } from "@/lib/utils";
import { formatByteCount } from "@/lib/utils/byte-size";
import { formatUiDateTime } from "@/lib/utils/date-format";
import { selectorId } from "@/lib/utils/dom-ids";
import { buildViewPath } from "@/lib/utils/routing";
import {
  transcodeErrorMessage,
  transcodeSshForwardProblem,
  transcodeSshReadinessProblem,
} from "@/lib/utils/transcode-error-message";

/** The longest SSH host name the server keeps. */
const SSH_HOST_NAME_MAX_CHARS = 64;
const FFMPEG_PATH_MAX_CHARS = 1024;
const SCRATCH_DIR_MAX_CHARS = 4096;
/** The proxy provider an SSH host is reached through. */
const SSH_TUNNEL_PROVIDER = "ssh_tunnel";
const SSH_COLUMNS = 8;

/** The host being added (`id` null) or edited. */
type Draft = TranscodeSshHostSettingsInput & { id: string | null };

/** Whether a draft differs from the one the form opened with. */
function draftChanged(start: Draft, current: Draft): boolean {
  return (
    start.name !== current.name ||
    start.proxyConfigId !== current.proxyConfigId ||
    (start.ffmpegPath ?? "") !== (current.ffmpegPath ?? "") ||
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
 * Machines Scryer reaches over an SSH tunnel proxy to run ffmpeg there. Each
 * counts as one worker: it runs one encode at a time.
 */
export function TranscodeSshHostsPanel() {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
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
  const [mappingsHostId, setMappingsHostId] = useState<string | null>(null);
  const mappingsHost =
    hosts?.find((host) => host.id === mappingsHostId) ?? null;
  const [threadsHostId, setThreadsHostId] = useState<string | null>(null);
  const threadsHost = hosts?.find((host) => host.id === threadsHostId) ?? null;
  const [testingHostId, setTestingHostId] = useState<string | null>(null);
  const [capabilitiesHostId, setCapabilitiesHostId] = useState<string | null>(
    null,
  );
  const capabilitiesHost =
    hosts?.find((host) => host.id === capabilitiesHostId) ?? null;
  const dateTimeFormat = useUiDateTimeFormat();
  /**
   * Rows the operator opened or closed. A row with a problem starts open;
   * the rest start closed.
   */
  const [openOverrides, setOpenOverrides] = useState<Map<string, boolean>>(
    () => new Map(),
  );

  const load = useCallback(async () => {
    setLoading(true);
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
    } catch (error) {
      setGlobalStatus(
        transcodeErrorMessage(error, t, t("status.failedToLoad")),
        { level: "ERROR" },
      );
    } finally {
      setLoading(false);
    }
  }, [client, setGlobalStatus, t]);

  useEffect(() => {
    void load();
  }, [load]);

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

  const test = async (host: TranscodeSshHost) => {
    setTestingHostId(host.id);
    try {
      const { data, error } = await client
        .mutation<{ probeTranscodeSshHost?: TranscodeSshHostProbe | null }>(
          probeTranscodeSshHostMutation,
          { id: host.id },
        )
        .toPromise();
      if (error) throw error;
      const lastProbe = data?.probeTranscodeSshHost ?? null;
      if (lastProbe) {
        setHosts((current) =>
          current
            ? current.map((existing) =>
                existing.id === host.id ? { ...existing, lastProbe } : existing,
              )
            : current,
        );
        // The test keeps what it found about the forward as the host's
        // source forward; read that alone.
        const forwards = await client
          .query<{
            transcodeSshHosts?: Pick<
              TranscodeSshHost,
              "id" | "sourceForward"
            >[];
          }>(
            transcodeSshHostSourceForwardsQuery,
            {},
            { requestPolicy: "network-only" },
          )
          .toPromise();
        if (forwards.error) throw forwards.error;
        const sourceForward =
          forwards.data?.transcodeSshHosts?.find(
            (candidate) => candidate.id === host.id,
          )?.sourceForward ?? null;
        setHosts((current) =>
          current
            ? current.map((existing) =>
                existing.id === host.id
                  ? { ...existing, sourceForward }
                  : existing,
              )
            : current,
        );
      }
    } catch (error) {
      fail(error);
    } finally {
      setTestingHostId(null);
    }
  };

  const probeSummary = (probe: TranscodeSshHostProbe) => {
    const time = formatUiDateTime(probe.probedAt, dateTimeFormat);
    const problem = transcodeSshReadinessProblem(probe, t, formatByteCount);
    return problem === null
      ? t("transcoding.sshHosts.lastTestPassed", {
          time,
          version: probe.ffmpegVersion ?? t("label.unknown"),
        })
      : t("transcoding.sshHosts.lastTestFailed", { time, problem });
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
      className="font-medium text-[var(--scry-accent-text,inherit)] underline-offset-4 hover:underline"
    >
      {t("transcoding.sshHosts.openProxies")}
    </Link>
  );

  const hostHasProblems = (host: TranscodeSshHost) =>
    Boolean(host.lastProbe && !host.lastProbe.ready) ||
    host.sourceForward !== null ||
    host.proxyName === null ||
    !host.proxyEnabled;

  const toggleOpen = (host: TranscodeSshHost, open: boolean) =>
    setOpenOverrides((current) => {
      const next = new Map(current);
      next.set(host.id, !open);
      return next;
    });

  const renderDetail = (host: TranscodeSshHost, idPrefix: string) => (
    <div className="space-y-4">
      {host.sourceForward || host.proxyName === null || !host.proxyEnabled ? (
        <div className="space-y-1">
          {host.sourceForward ? (
            <p
              id={selectorId(idPrefix, "source-forward")}
              data-forward-reason={host.sourceForward.reason}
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
                {transcodeSshForwardProblem(host.sourceForward, t)}
              </span>
            </p>
          ) : null}
          {host.proxyName === null || !host.proxyEnabled ? (
            <p
              id={selectorId(idPrefix, "proxy-problem")}
              className={cn(
                "flex items-start gap-2 text-sm",
                STATUS_TONE_CLASS.warn,
              )}
            >
              <TriangleAlert
                className="mt-0.5 h-4 w-4 shrink-0"
                aria-hidden="true"
              />
              {host.proxyName === null
                ? t("transcoding.sshHosts.proxyMissingHelp")
                : t("transcoding.sshHosts.proxyOffHelp")}
            </p>
          ) : null}
        </div>
      ) : null}
      {host.lastProbe ? (
        <SshHostReadiness idPrefix={idPrefix} probe={host.lastProbe} />
      ) : null}
      <div className="flex flex-wrap gap-2">
        {host.lastProbe?.ffmpegVersion ? (
          <Button
            id={selectorId(idPrefix, "capabilities")}
            type="button"
            variant="outline"
            size="sm"
            onClick={() => setCapabilitiesHostId(host.id)}
          >
            {t("transcoding.workers.capabilities")}
          </Button>
        ) : null}
        <Button
          id={selectorId(idPrefix, "mappings")}
          type="button"
          variant="outline"
          size="sm"
          onClick={() => setMappingsHostId(host.id)}
        >
          {t("transcoding.mappings.open")}
        </Button>
        <Button
          id={selectorId(idPrefix, "threads")}
          type="button"
          variant="outline"
          size="sm"
          onClick={() => setThreadsHostId(host.id)}
        >
          {host.cpuThreads.mode === "COUNT"
            ? t("transcoding.threads.openCount", {
                count: host.cpuThreads.count ?? "?",
              })
            : t("transcoding.threads.open")}
        </Button>
      </div>
    </div>
  );

  return (
    <div className="space-y-4">
      <TranscodeSectionCard
        id="settings-transcoding-ssh-hosts"
        title={t("transcoding.sshHosts.title")}
        help={t("transcoding.sshHosts.help")}
      >
        <Table id="settings-transcoding-ssh-hosts-table">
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
                {t("transcoding.sshHosts.ffmpegPath")}
              </SectionTableHead>
              <SectionTableHead>
                {t("transcoding.sshHosts.scratchDir")}
              </SectionTableHead>
              <SectionTableHead>{t("label.status")}</SectionTableHead>
              <SectionTableHead className="w-44 text-right">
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
                const open =
                  openOverrides.get(host.id) ?? hostHasProblems(host);
                const failed = Boolean(host.lastProbe && !host.lastProbe.ready);
                return (
                  <Fragment key={host.id}>
                    <TableRow
                      id={idPrefix}
                      data-ssh-host-name={host.name}
                      className={SECTION_TABLE_ROW_CLASS}
                    >
                      <TableCell>
                        <button
                          type="button"
                          className="inline-flex h-6 w-6 shrink-0 items-center justify-center rounded text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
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
                      <TableCell className="text-center">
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
                      <TableCell className="break-all font-mono text-xs text-[var(--scry-ink2)]">
                        {host.ffmpegPath}
                      </TableCell>
                      <TableCell className="break-all font-mono text-xs text-[var(--scry-ink2)]">
                        {host.scratchDir}
                      </TableCell>
                      <TableCell>
                        <p
                          id={selectorId(idPrefix, "last-test")}
                          data-probe-reason={
                            host.lastProbe?.readyReason ?? undefined
                          }
                          data-ready={
                            host.lastProbe
                              ? String(host.lastProbe.ready)
                              : undefined
                          }
                          className={cn(
                            "min-w-0 break-words",
                            failed
                              ? STATUS_TONE_CLASS.bad
                              : host.lastProbe
                                ? null
                                : STATUS_TONE_CLASS.muted,
                          )}
                        >
                          {host.lastProbe
                            ? probeSummary(host.lastProbe)
                            : t("transcoding.sshHosts.neverTested")}
                          {host.lastProbe?.ok &&
                          host.lastProbe.scratchCheck === "NOT_CHECKED"
                            ? ` · ${t("transcoding.sshHosts.scratchNotChecked")}`
                            : null}
                        </p>
                      </TableCell>
                      <TableCell className="text-right">
                        <div className="flex justify-end gap-2">
                          <Button
                            id={selectorId(idPrefix, "test")}
                            type="button"
                            variant="outline"
                            size="sm"
                            className="h-9"
                            disabled={busy || testingHostId !== null}
                            onClick={() => void test(host)}
                          >
                            {testingHostId === host.id ? (
                              <LoadingMark className="h-4 w-4" />
                            ) : null}
                            {t("transcoding.sshHosts.test")}
                          </Button>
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
            <div className="grid gap-4 p-4 sm:grid-cols-2 sm:p-5">
              <div className="min-w-0 space-y-2">
                <Label htmlFor="settings-transcoding-ssh-host-name">
                  {t("label.name")}
                </Label>
                <Input
                  id="settings-transcoding-ssh-host-name"
                  value={draft.name}
                  maxLength={SSH_HOST_NAME_MAX_CHARS}
                  autoFocus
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
                        <SelectItem key={proxy.id} value={proxy.id}>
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
              <div className="min-w-0 space-y-2">
                <div className="flex items-center gap-1">
                  <Label htmlFor="settings-transcoding-ssh-host-ffmpeg">
                    {t("transcoding.sshHosts.ffmpegPath")}
                  </Label>
                  <InfoHelp
                    text={t("transcoding.sshHosts.ffmpegPathHelp")}
                    ariaLabel={t("transcoding.sshHosts.ffmpegPath")}
                  />
                </div>
                <span
                  id="settings-transcoding-ssh-host-ffmpeg-help"
                  className="sr-only"
                >
                  {t("transcoding.sshHosts.ffmpegPathHelp")}
                </span>
                <Input
                  id="settings-transcoding-ssh-host-ffmpeg"
                  aria-describedby="settings-transcoding-ssh-host-ffmpeg-help"
                  value={draft.ffmpegPath ?? ""}
                  maxLength={FFMPEG_PATH_MAX_CHARS}
                  placeholder="ffmpeg"
                  className="font-mono text-xs"
                  onChange={(event) =>
                    setDraft({ ...draft, ffmpegPath: event.target.value })
                  }
                />
              </div>
              <div className="min-w-0 space-y-2">
                <div className="flex items-center gap-1">
                  <Label htmlFor="settings-transcoding-ssh-host-scratch">
                    {t("transcoding.sshHosts.scratchDir")}
                  </Label>
                  <InfoHelp
                    text={t("transcoding.sshHosts.scratchDirHelp")}
                    ariaLabel={t("transcoding.sshHosts.scratchDir")}
                  />
                </div>
                <span
                  id="settings-transcoding-ssh-host-scratch-help"
                  className="sr-only"
                >
                  {t("transcoding.sshHosts.scratchDirHelp")}
                </span>
                <Input
                  id="settings-transcoding-ssh-host-scratch"
                  aria-describedby="settings-transcoding-ssh-host-scratch-help"
                  value={draft.scratchDir}
                  maxLength={SCRATCH_DIR_MAX_CHARS}
                  placeholder="/var/tmp/scryer-transcode"
                  className="font-mono text-xs"
                  onChange={(event) =>
                    setDraft({ ...draft, scratchDir: event.target.value })
                  }
                />
              </div>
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
                  draft.scratchDir.trim() === ""
                }
              >
                {t("label.save")}
              </Button>
            </div>
          </TranscodeSectionCard>
        </form>
      ) : (
        <div className="flex justify-center">
          <AddNewButton
            id="settings-transcoding-add-ssh-host"
            icon={Plus}
            label={t("transcoding.sshHosts.add")}
            disabled={busy || loading || proxies.length === 0}
            onClick={openAdd}
          />
        </div>
      )}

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

      {mappingsHost ? (
        <TranscodeStorageMappingsDialog
          key={mappingsHost.id}
          executorKind="SSH_HOST"
          executorId={mappingsHost.id}
          executorName={mappingsHost.name}
          canManage
          onClose={() => setMappingsHostId(null)}
        />
      ) : null}

      {threadsHost ? (
        <TranscodeThreadsDialog
          key={threadsHost.id}
          executorKind="SSH_HOST"
          executorId={threadsHost.id}
          executorName={threadsHost.name}
          threads={threadsHost.cpuThreads}
          canManage
          onSaved={(cpuThreads) => replaceHost({ ...threadsHost, cpuThreads })}
          onClose={() => setThreadsHostId(null)}
        />
      ) : null}

      {capabilitiesHost ? (
        <TranscodeSshHostCapabilitiesDialog
          key={capabilitiesHost.id}
          host={capabilitiesHost}
          onClose={() => setCapabilitiesHostId(null)}
        />
      ) : null}
    </div>
  );
}

/** Readiness check states, as one row shows them. */
type CheckState = "passed" | "failed" | "notChecked";

/**
 * Each check the dispatcher makes before it gives an SSH host a job, as the
 * host's last test found it.
 */
function SshHostReadiness({
  idPrefix,
  probe,
}: {
  idPrefix: string;
  probe: TranscodeSshHostProbe;
}) {
  const t = useTranslate();
  const notChecked = t("transcoding.sshHosts.readiness.notChecked");
  const rows: Array<{
    key: string;
    label: string;
    state: CheckState;
    value: string;
    detail?: string;
  }> = [
    {
      key: "connection",
      label: t("transcoding.sshHosts.readiness.connection"),
      state: probe.connected ? "passed" : "failed",
      value: probe.connected
        ? t("transcoding.sshHosts.readiness.connected")
        : t("transcoding.sshHosts.readiness.notConnected"),
    },
    {
      key: "ffmpeg",
      label: t("transcoding.sshHosts.readiness.ffmpeg"),
      state: !probe.connected
        ? "notChecked"
        : probe.ffmpegFound
          ? "passed"
          : "failed",
      value: !probe.connected
        ? notChecked
        : probe.ffmpegFound
          ? (probe.ffmpegVersion ?? t("label.unknown"))
          : t("transcoding.sshHosts.readiness.ffmpegNotFound"),
      detail: probe.ffmpegFound
        ? [
            probe.listedVideoEncoders.length > 0
              ? t("transcoding.sshHosts.readiness.encodersListed", {
                  encoders: probe.listedVideoEncoders.join(", "),
                })
              : t("transcoding.sshHosts.readiness.noEncodersListed"),
            probe.unavailableListings.length > 0
              ? t("transcoding.sshHosts.readiness.listingsUnread", {
                  listings: probe.unavailableListings
                    .map((listing) =>
                      t(`transcoding.capabilities.listing.${listing}`),
                    )
                    .join(", "),
                })
              : null,
          ]
            .filter((line) => line !== null)
            .join(" ")
        : undefined,
    },
    scratchSpaceRow(probe, t, notChecked),
  ];
  return (
    <dl
      id={selectorId(idPrefix, "readiness")}
      aria-label={t("transcoding.sshHosts.readiness.title")}
      className="grid gap-x-8 gap-y-3 sm:grid-cols-2 lg:grid-cols-4"
    >
      {rows.map((row) => (
        <div key={row.key} className="min-w-0 space-y-1">
          <dt className="text-xs text-muted-foreground">{row.label}</dt>
          <dd
            id={selectorId(idPrefix, `readiness-${row.key}`)}
            data-check-state={row.state}
            className="flex min-w-0 items-start gap-2 break-words text-sm text-[var(--scry-ink2)]"
          >
            {row.state === "passed" ? (
              <Check
                className={cn("mt-0.5 h-4 w-4 shrink-0", STATUS_TONE_CLASS.ok)}
                aria-hidden="true"
              />
            ) : row.state === "failed" ? (
              <X
                className={cn("mt-0.5 h-4 w-4 shrink-0", STATUS_TONE_CLASS.bad)}
                aria-hidden="true"
              />
            ) : (
              <CircleMinus
                className="mt-0.5 h-4 w-4 shrink-0 text-muted-foreground"
                aria-hidden="true"
              />
            )}
            <span className="min-w-0">
              {row.value}
              {row.detail ? (
                <span className="block text-xs text-muted-foreground">
                  {row.detail}
                </span>
              ) : null}
            </span>
          </dd>
        </div>
      ))}
    </dl>
  );
}

/** The scratch free space row: the bytes free against the floor. */
function scratchSpaceRow(
  probe: TranscodeSshHostProbe,
  t: ReturnType<typeof useTranslate>,
  notChecked: string,
): { key: string; label: string; state: CheckState; value: string } {
  const label = t("transcoding.sshHosts.readiness.scratchSpace");
  if (!probe.readinessChecked) {
    return {
      key: "scratch-space",
      label,
      state: "notChecked",
      value: notChecked,
    };
  }
  if (probe.scratchFreeBytes === null || probe.scratchFloorBytes === null) {
    return {
      key: "scratch-space",
      label,
      state: "failed",
      value: t("transcoding.sshHosts.readiness.scratchSpaceUnread"),
    };
  }
  const values = {
    free: formatByteCount(probe.scratchFreeBytes),
    floor: formatByteCount(probe.scratchFloorBytes),
  };
  return probe.scratchFreeBytes < probe.scratchFloorBytes
    ? {
        key: "scratch-space",
        label,
        state: "failed",
        value: t("transcoding.sshHosts.readiness.scratchSpaceLow", values),
      }
    : {
        key: "scratch-space",
        label,
        state: "passed",
        value: t("transcoding.sshHosts.readiness.scratchSpaceOk", values),
      };
}
