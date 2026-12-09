import {
  Cpu,
  FolderTree,
  Gauge,
  Pencil,
  Plug,
  Plus,
  Trash2,
  TriangleAlert,
} from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { Link } from "react-router";
import { useClient } from "urql";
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
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Switch } from "@/components/ui/switch";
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

/** The host being added (`id` null) or edited. */
type Draft = TranscodeSshHostSettingsInput & { id: string | null };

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

  const openAdd = () => {
    const firstOn = proxies.find((proxy) => proxy.isEnabled) ?? proxies[0];
    setDraftError(null);
    setDraft({
      id: null,
      name: "",
      proxyConfigId: firstOn?.id ?? "",
      ffmpegPath: "",
      scratchDir: "",
      isEnabled: firstOn?.isEnabled ?? false,
    });
  };

  const openEdit = (host: TranscodeSshHost) => {
    setDraftError(null);
    setDraft({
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
      setDraft(null);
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
      className="text-sm font-medium text-[var(--scry-accent-text,inherit)] underline-offset-4 hover:underline"
    >
      {t("transcoding.sshHosts.openProxies")}
    </Link>
  );

  return (
    <section
      id="settings-transcoding-ssh-hosts"
      className="max-w-[960px] space-y-4"
    >
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div className="space-y-1">
          <h2 className="text-sm font-semibold text-foreground">
            {t("transcoding.sshHosts.title")}
          </h2>
          <p className="max-w-[640px] text-xs text-muted-foreground">
            {t("transcoding.sshHosts.help")}
          </p>
        </div>
        <Button
          id="settings-transcoding-add-ssh-host"
          type="button"
          size="sm"
          disabled={busy || loading || proxies.length === 0}
          onClick={openAdd}
        >
          <Plus className="h-4 w-4" />
          {t("transcoding.sshHosts.add")}
        </Button>
      </div>

      {loading ? (
        <div className="flex items-center gap-2 text-sm text-muted-foreground">
          <LoadingMark className="h-4 w-4" />
          {t("label.loading")}
        </div>
      ) : (
        <>
          {proxies.length === 0 ? (
            <div
              id="settings-transcoding-ssh-no-proxies"
              className="space-y-1 rounded-md border border-dashed border-border p-4"
            >
              <p className="text-sm text-muted-foreground">
                {t("transcoding.sshHosts.noProxies")}
              </p>
              {proxyLink}
            </div>
          ) : null}
          {!hosts || hosts.length === 0 ? (
            <p
              id="settings-transcoding-no-ssh-hosts"
              className="text-sm text-muted-foreground"
            >
              {t("transcoding.sshHosts.empty")}
            </p>
          ) : (
            <ul className="space-y-3">
              {hosts.map((host) => {
                const idPrefix = selectorId(
                  "settings-transcoding-ssh-host",
                  host.id,
                );
                return (
                  <li
                    key={host.id}
                    id={idPrefix}
                    data-ssh-host-name={host.name}
                    className="space-y-2 rounded-md border border-border p-4"
                  >
                    <div className="flex flex-wrap items-start justify-between gap-2">
                      <div className="flex min-w-0 items-center gap-3">
                        <Switch
                          id={selectorId(idPrefix, "enabled")}
                          checked={host.isEnabled}
                          disabled={busy}
                          aria-label={t("transcoding.sshHosts.enabledFor", {
                            name: host.name,
                          })}
                          onCheckedChange={(checked) =>
                            void setEnabled(host, checked)
                          }
                        />
                        <div className="min-w-0">
                          <p className="font-medium text-foreground">
                            {host.name}
                          </p>
                          <p
                            id={selectorId(idPrefix, "proxy")}
                            className="text-xs text-muted-foreground"
                          >
                            {t("transcoding.sshHosts.through", {
                              proxy:
                                host.proxyName ??
                                t("transcoding.sshHosts.proxyMissing"),
                            })}
                          </p>
                        </div>
                      </div>
                      <div className="flex flex-wrap gap-1">
                        <Button
                          id={selectorId(idPrefix, "test")}
                          type="button"
                          variant="ghost"
                          size="sm"
                          disabled={busy || testingHostId !== null}
                          onClick={() => void test(host)}
                        >
                          {testingHostId === host.id ? (
                            <LoadingMark className="h-4 w-4" />
                          ) : (
                            <Plug className="h-4 w-4" />
                          )}
                          {t("transcoding.sshHosts.test")}
                        </Button>
                        {host.lastProbe?.ffmpegVersion ? (
                          <Button
                            id={selectorId(idPrefix, "capabilities")}
                            type="button"
                            variant="ghost"
                            size="sm"
                            onClick={() => setCapabilitiesHostId(host.id)}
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
                          onClick={() => setMappingsHostId(host.id)}
                        >
                          <FolderTree className="h-4 w-4" />
                          {t("transcoding.mappings.open")}
                        </Button>
                        <Button
                          id={selectorId(idPrefix, "threads")}
                          type="button"
                          variant="ghost"
                          size="sm"
                          onClick={() => setThreadsHostId(host.id)}
                        >
                          <Gauge className="h-4 w-4" />
                          {host.cpuThreads.mode === "COUNT"
                            ? t("transcoding.threads.openCount", {
                                count: host.cpuThreads.count ?? "?",
                              })
                            : t("transcoding.threads.open")}
                        </Button>
                        <Button
                          id={selectorId(idPrefix, "edit")}
                          type="button"
                          variant="ghost"
                          size="sm"
                          disabled={busy}
                          onClick={() => openEdit(host)}
                        >
                          <Pencil className="h-4 w-4" />
                          {t("label.edit")}
                        </Button>
                        <Button
                          id={selectorId(idPrefix, "remove")}
                          type="button"
                          variant="ghost"
                          size="sm"
                          disabled={busy}
                          onClick={() => setRemoving(host)}
                        >
                          <Trash2 className="h-4 w-4" />
                          {t("label.remove")}
                        </Button>
                      </div>
                    </div>
                    <dl className="grid gap-3 sm:grid-cols-2">
                      <div className="min-w-0">
                        <dt className="text-[11px] uppercase tracking-wide text-muted-foreground">
                          {t("transcoding.sshHosts.ffmpegPath")}
                        </dt>
                        <dd className="break-words font-mono text-xs text-foreground">
                          {host.ffmpegPath}
                        </dd>
                      </div>
                      <div className="min-w-0">
                        <dt className="text-[11px] uppercase tracking-wide text-muted-foreground">
                          {t("transcoding.sshHosts.scratchDir")}
                        </dt>
                        <dd className="break-words font-mono text-xs text-foreground">
                          {host.scratchDir}
                        </dd>
                      </div>
                    </dl>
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
                      className={
                        host.lastProbe && !host.lastProbe.ready
                          ? "flex items-start gap-2 text-sm text-[var(--scry-warning-text,inherit)]"
                          : "text-xs text-muted-foreground"
                      }
                    >
                      {host.lastProbe && !host.lastProbe.ready ? (
                        <TriangleAlert
                          className="mt-0.5 h-4 w-4 shrink-0"
                          aria-hidden="true"
                        />
                      ) : null}
                      <span className="min-w-0 break-words">
                        {host.lastProbe
                          ? probeSummary(host.lastProbe)
                          : t("transcoding.sshHosts.neverTested")}
                        {host.lastProbe?.ok &&
                        host.lastProbe.scratchCheck === "NOT_CHECKED"
                          ? ` · ${t("transcoding.sshHosts.scratchNotChecked")}`
                          : null}
                      </span>
                    </p>
                    {host.lastProbe ? (
                      <SshHostReadiness
                        idPrefix={idPrefix}
                        probe={host.lastProbe}
                      />
                    ) : null}
                    {host.sourceForward ? (
                      <p
                        id={selectorId(idPrefix, "source-forward")}
                        data-forward-reason={host.sourceForward.reason}
                        className="flex items-start gap-2 text-sm text-[var(--scry-warning-text,inherit)]"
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
                        className="flex items-start gap-2 text-sm text-[var(--scry-warning-text,inherit)]"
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
                  </li>
                );
              })}
            </ul>
          )}
        </>
      )}

      <Dialog
        open={draft !== null}
        onOpenChange={(open) => {
          if (!open && !busy) setDraft(null);
        }}
      >
        <DialogContent id="settings-transcoding-ssh-host-dialog">
          <DialogHeader>
            <DialogTitle>
              {draft?.id === null
                ? t("transcoding.sshHosts.add")
                : t("transcoding.sshHosts.edit")}
            </DialogTitle>
            <DialogDescription>
              {t("transcoding.sshHosts.dialogHelp")}
            </DialogDescription>
          </DialogHeader>
          {draft ? (
            <form
              className="space-y-4"
              onSubmit={(event) => {
                event.preventDefault();
                void saveDraft();
              }}
            >
              <div className="space-y-1.5">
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
              <div className="space-y-1.5">
                <Label htmlFor="settings-transcoding-ssh-host-proxy">
                  {t("transcoding.sshHosts.proxy")}
                </Label>
                {proxies.length === 0 ? (
                  <div className="space-y-1">
                    <p className="text-sm text-muted-foreground">
                      {t("transcoding.sshHosts.noProxies")}
                    </p>
                    {proxyLink}
                  </div>
                ) : (
                  <Select
                    value={draft.proxyConfigId || undefined}
                    onValueChange={(proxyConfigId) =>
                      setDraft({ ...draft, proxyConfigId })
                    }
                  >
                    <SelectTrigger id="settings-transcoding-ssh-host-proxy">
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
                <p className="text-xs text-muted-foreground">
                  {t("transcoding.sshHosts.proxyHelp")}
                </p>
              </div>
              <div className="space-y-1.5">
                <Label htmlFor="settings-transcoding-ssh-host-ffmpeg">
                  {t("transcoding.sshHosts.ffmpegPath")}
                </Label>
                <Input
                  id="settings-transcoding-ssh-host-ffmpeg"
                  value={draft.ffmpegPath ?? ""}
                  maxLength={FFMPEG_PATH_MAX_CHARS}
                  placeholder="ffmpeg"
                  className="font-mono text-xs"
                  onChange={(event) =>
                    setDraft({ ...draft, ffmpegPath: event.target.value })
                  }
                />
                <p className="text-xs text-muted-foreground">
                  {t("transcoding.sshHosts.ffmpegPathHelp")}
                </p>
              </div>
              <div className="space-y-1.5">
                <Label htmlFor="settings-transcoding-ssh-host-scratch">
                  {t("transcoding.sshHosts.scratchDir")}
                </Label>
                <Input
                  id="settings-transcoding-ssh-host-scratch"
                  value={draft.scratchDir}
                  maxLength={SCRATCH_DIR_MAX_CHARS}
                  placeholder="/var/tmp/scryer-transcode"
                  className="font-mono text-xs"
                  onChange={(event) =>
                    setDraft({ ...draft, scratchDir: event.target.value })
                  }
                />
                <p className="text-xs text-muted-foreground">
                  {t("transcoding.sshHosts.scratchDirHelp")}
                </p>
              </div>
              {draft.id === null ? (
                <div className="flex items-center gap-3">
                  <Switch
                    id="settings-transcoding-ssh-host-enabled"
                    checked={draft.isEnabled}
                    onCheckedChange={(isEnabled) =>
                      setDraft({ ...draft, isEnabled })
                    }
                  />
                  <Label htmlFor="settings-transcoding-ssh-host-enabled">
                    {t("label.enabled")}
                  </Label>
                </div>
              ) : null}
              {draftError ? (
                <p
                  id="settings-transcoding-ssh-host-error"
                  role="alert"
                  className="text-sm text-[var(--scry-danger-text,inherit)]"
                >
                  {draftError}
                </p>
              ) : null}
              <DialogFooter>
                <Button
                  type="button"
                  variant="ghost"
                  disabled={busy}
                  onClick={() => setDraft(null)}
                >
                  {t("label.cancel")}
                </Button>
                <Button
                  id="settings-transcoding-ssh-host-save"
                  type="submit"
                  disabled={
                    busy ||
                    draft.name.trim() === "" ||
                    draft.proxyConfigId === "" ||
                    draft.scratchDir.trim() === ""
                  }
                >
                  {t("label.save")}
                </Button>
              </DialogFooter>
            </form>
          ) : null}
        </DialogContent>
      </Dialog>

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
    </section>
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
      className="grid gap-x-3 gap-y-1 text-xs sm:grid-cols-[max-content_1fr]"
    >
      {rows.map((row) => (
        <div key={row.key} className="contents">
          <dt className="text-muted-foreground">{row.label}</dt>
          <dd
            id={selectorId(idPrefix, `readiness-${row.key}`)}
            data-check-state={row.state}
            className={
              row.state === "failed"
                ? "min-w-0 break-words text-[var(--scry-warning-text,inherit)]"
                : "min-w-0 break-words text-foreground"
            }
          >
            {row.value}
            {row.detail ? (
              <span className="block text-muted-foreground">{row.detail}</span>
            ) : null}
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
