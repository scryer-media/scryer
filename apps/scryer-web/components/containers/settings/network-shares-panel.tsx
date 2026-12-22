import * as React from "react";
import { useClient } from "urql";
import { Panel } from "@/components/common/panel";
import { Button } from "@/components/ui/button";
import { CheckboxField } from "@/components/ui/checkbox";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { useTranslate } from "@/lib/context/translate-context";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import {
  addNetworkShareMutation,
  checkStoredNetworkShareMutation,
  listNetworkServerSharesMutation,
  networkSharesQuery,
  removeNetworkShareMutation,
  updateNetworkShareAccountMutation,
} from "@/lib/graphql/network-shares";
import { useAuth } from "@/lib/hooks/use-auth";
import { formatBytes } from "@/lib/utils/activity-utils";
import { PANEL_INSET_CLASS } from "@/lib/utils/panel-styles";
import { APP_PERMISSIONS, hasAppPermission } from "@/lib/utils/permissions";

type NetworkShare = {
  id: string;
  host: string;
  port: number;
  share: string;
  username: string;
  domain: string;
  requireEncryption: boolean;
  root: string;
};

type ShareSpace = {
  totalBytes: number | string;
  availableBytes: number | string;
};

type Draft = {
  /** The stored share whose account is being changed; null when adding. */
  id: string | null;
  host: string;
  port: string;
  share: string;
  username: string;
  password: string;
  domain: string;
  requireEncryption: boolean;
};

const EMPTY_DRAFT: Draft = {
  id: null,
  host: "",
  port: "",
  share: "",
  username: "",
  password: "",
  domain: "",
  requireEncryption: false,
};

function shareInput(draft: Draft) {
  return {
    host: draft.host.trim(),
    port: draft.port ? Number(draft.port) : null,
    share: draft.share.trim(),
    username: draft.username,
    password: draft.password,
    domain: draft.domain,
    requireEncryption: draft.requireEncryption,
  };
}

/**
 * The shares on other computers that Scryer connects to itself. A share's
 * files appear under its path, where a library or download folder may be put.
 */
export function NetworkSharesPanel() {
  const client = useClient();
  const t = useTranslate();
  const { user } = useAuth();
  const allowed =
    user != null &&
    hasAppPermission(user, APP_PERMISSIONS.manageSystemSettings);
  const [shares, setShares] = React.useState<NetworkShare[] | null>(null);
  const [draft, setDraft] = React.useState<Draft | null>(null);
  const [offered, setOffered] = React.useState<string[] | null>(null);
  const [busy, setBusy] = React.useState<string | null>(null);
  const [space, setSpace] = React.useState<Record<string, ShareSpace>>({});
  const [error, setError] = React.useState<string | null>(null);
  const formId = React.useId();

  const fail = React.useCallback(
    (cause: unknown) =>
      setError(
        userFacingGraphQlErrorMessage(cause, t("networkShares.failed"), t),
      ),
    [t],
  );

  React.useEffect(() => {
    if (!allowed) return;
    let cancelled = false;
    void client
      .query<{ networkShares: NetworkShare[] }>(
        networkSharesQuery,
        {},
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then((result) => {
        if (cancelled) return;
        if (result.error || !result.data) fail(result.error);
        else setShares(result.data.networkShares);
      });
    return () => {
      cancelled = true;
    };
  }, [allowed, client, fail]);

  /** One request at a time; `work` answers whether it went through. */
  async function run(label: string, work: () => Promise<unknown>) {
    if (busy) return;
    setBusy(label);
    setError(null);
    try {
      await work();
    } catch (cause) {
      fail(cause);
    } finally {
      setBusy(null);
    }
  }

  function update<K extends keyof Draft>(key: K, value: Draft[K]) {
    setDraft((current) => (current ? { ...current, [key]: value } : current));
  }

  const findShares = (current: Draft) =>
    run("find", async () => {
      const result = await client
        .mutation<{ listNetworkServerShares: string[] }>(
          listNetworkServerSharesMutation,
          { input: shareInput(current) },
        )
        .toPromise();
      if (result.error || !result.data) throw result.error;
      setOffered(result.data.listNetworkServerShares);
    });

  const save = (current: Draft) =>
    run("save", async () => {
      if (current.id) {
        const result = await client
          .mutation<{ updateNetworkShareAccount: NetworkShare }>(
            updateNetworkShareAccountMutation,
            {
              id: current.id,
              input: {
                username: current.username,
                password: current.password || null,
                domain: current.domain,
                requireEncryption: current.requireEncryption,
              },
            },
          )
          .toPromise();
        if (result.error || !result.data) throw result.error;
        const changed = result.data.updateNetworkShareAccount;
        setShares((list) =>
          (list ?? []).map((share) =>
            share.id === changed.id ? changed : share,
          ),
        );
      } else {
        const result = await client
          .mutation<{ addNetworkShare: NetworkShare }>(
            addNetworkShareMutation,
            { input: shareInput(current) },
          )
          .toPromise();
        if (result.error || !result.data) throw result.error;
        const added = result.data.addNetworkShare;
        setShares((list) => [...(list ?? []), added]);
      }
      setDraft(null);
      setOffered(null);
    });

  const check = (share: NetworkShare) =>
    run(`check:${share.id}`, async () => {
      const result = await client
        .mutation<{ checkStoredNetworkShare: ShareSpace }>(
          checkStoredNetworkShareMutation,
          { id: share.id },
        )
        .toPromise();
      if (result.error || !result.data) throw result.error;
      const found = result.data.checkStoredNetworkShare;
      setSpace((known) => ({ ...known, [share.id]: found }));
    });

  const remove = (share: NetworkShare) =>
    run(`remove:${share.id}`, async () => {
      const result = await client
        .mutation<{ removeNetworkShare: { id: string } }>(
          removeNetworkShareMutation,
          { id: share.id },
        )
        .toPromise();
      if (result.error || !result.data) throw result.error;
      setShares((list) => (list ?? []).filter((kept) => kept.id !== share.id));
    });

  if (!allowed) return null;
  const editing = draft?.id != null;
  return (
    <Panel
      aria-labelledby={`${formId}-title`}
      title={<span id={`${formId}-title`}>{t("networkShares.title")}</span>}
      description={t("networkShares.help")}
      actions={
        draft ? null : (
          <Button
            size="sm"
            disabled={busy != null}
            onClick={() => {
              setError(null);
              setDraft(EMPTY_DRAFT);
            }}
          >
            {t("networkShares.add")}
          </Button>
        )
      }
      bodyClassName="space-y-4"
      aria-busy={busy != null}
    >
      {shares == null ? (
        error ? null : (
          <p role="status">{t("label.loading")}</p>
        )
      ) : shares.length === 0 ? (
        <p className="text-sm text-[var(--scry-muted)]">
          {t("networkShares.empty")}
        </p>
      ) : (
        <ul className="space-y-2">
          {shares.map((share) => {
            const found = space[share.id];
            return (
              <li
                key={share.id}
                className={`${PANEL_INSET_CLASS} flex flex-wrap items-center justify-between gap-3 p-3`}
              >
                <div className="min-w-0 space-y-1">
                  <p className="truncate text-sm font-medium text-[var(--scry-ink)]">
                    {`//${share.host}${share.port === 445 ? "" : `:${share.port}`}/${share.share}`}
                  </p>
                  <p className="truncate font-mono text-xs text-[var(--scry-muted)]">
                    {share.root}
                  </p>
                  {found ? (
                    <p role="status" className="text-xs text-green-400">
                      {t("networkShares.space", {
                        available: formatBytes(found.availableBytes),
                        total: formatBytes(found.totalBytes),
                      })}
                    </p>
                  ) : null}
                </div>
                <div className="flex flex-wrap gap-2">
                  <Button
                    size="sm"
                    variant="outline"
                    disabled={busy != null}
                    onClick={() => void check(share)}
                  >
                    {t(
                      busy === `check:${share.id}`
                        ? "networkShares.checking"
                        : "uiText.check",
                    )}
                  </Button>
                  <Button
                    size="sm"
                    variant="outline"
                    disabled={busy != null}
                    onClick={() => {
                      setError(null);
                      setOffered(null);
                      setDraft({
                        ...EMPTY_DRAFT,
                        id: share.id,
                        host: share.host,
                        port: String(share.port),
                        share: share.share,
                        username: share.username,
                        domain: share.domain,
                        requireEncryption: share.requireEncryption,
                      });
                    }}
                  >
                    {t("networkShares.changeAccount")}
                  </Button>
                  <Button
                    size="sm"
                    variant="outline"
                    disabled={busy != null}
                    onClick={() => void remove(share)}
                  >
                    {t("label.remove")}
                  </Button>
                </div>
              </li>
            );
          })}
        </ul>
      )}
      {draft ? (
        <form
          className={`${PANEL_INSET_CLASS} space-y-4 p-4`}
          onSubmit={(event) => {
            event.preventDefault();
            void save(draft);
          }}
        >
          <div className="grid gap-3 sm:grid-cols-2">
            <div className="space-y-1">
              <Label htmlFor={`${formId}-host`}>{t("settings.host")}</Label>
              <Input
                id={`${formId}-host`}
                value={draft.host}
                maxLength={253}
                required
                autoCapitalize="none"
                spellCheck={false}
                disabled={editing || busy != null}
                onChange={(event) => update("host", event.target.value)}
              />
            </div>
            <div className="space-y-1">
              <Label htmlFor={`${formId}-port`}>{t("settings.port")}</Label>
              <Input
                id={`${formId}-port`}
                value={draft.port}
                placeholder="445"
                inputMode="numeric"
                maxLength={5}
                disabled={editing || busy != null}
                onChange={(event) =>
                  update("port", event.target.value.replace(/\D+/g, ""))
                }
              />
            </div>
            <div className="space-y-1">
              <Label htmlFor={`${formId}-username`}>
                {t("settings.username")}
              </Label>
              <Input
                id={`${formId}-username`}
                value={draft.username}
                maxLength={256}
                autoCapitalize="none"
                spellCheck={false}
                ignorePasswordManagers
                disabled={busy != null}
                onChange={(event) => update("username", event.target.value)}
              />
            </div>
            <div className="space-y-1">
              <Label htmlFor={`${formId}-password`}>
                {t("settings.password")}
              </Label>
              <Input
                id={`${formId}-password`}
                type="password"
                value={draft.password}
                maxLength={256}
                placeholder={editing ? t("networkShares.passwordKeep") : ""}
                ignorePasswordManagers
                disabled={busy != null}
                onChange={(event) => update("password", event.target.value)}
              />
            </div>
            <div className="space-y-1">
              <Label htmlFor={`${formId}-domain`}>
                {t("networkShares.domain")}
              </Label>
              <Input
                id={`${formId}-domain`}
                value={draft.domain}
                maxLength={256}
                autoCapitalize="none"
                spellCheck={false}
                disabled={busy != null}
                onChange={(event) => update("domain", event.target.value)}
              />
            </div>
            <div className="space-y-1">
              <Label htmlFor={`${formId}-share`}>
                {t("networkShares.share")}
              </Label>
              <div className="flex gap-2">
                <Input
                  id={`${formId}-share`}
                  value={draft.share}
                  maxLength={80}
                  required
                  autoCapitalize="none"
                  spellCheck={false}
                  disabled={editing || busy != null}
                  onChange={(event) => update("share", event.target.value)}
                />
                {editing ? null : (
                  <Button
                    type="button"
                    variant="outline"
                    disabled={busy != null || !draft.host.trim()}
                    onClick={() => void findShares(draft)}
                  >
                    {t(
                      busy === "find"
                        ? "networkShares.checking"
                        : "networkShares.findShares",
                    )}
                  </Button>
                )}
              </div>
            </div>
          </div>
          {offered == null ? null : offered.length === 0 ? (
            <p role="status" className="text-sm text-[var(--scry-muted)]">
              {t("networkShares.noSharesFound")}
            </p>
          ) : (
            <div className="flex flex-wrap gap-2">
              {offered.map((name) => (
                <Button
                  key={name}
                  type="button"
                  size="sm"
                  variant={name === draft.share ? "default" : "outline"}
                  aria-pressed={name === draft.share}
                  disabled={busy != null}
                  onClick={() => update("share", name)}
                >
                  {name}
                </Button>
              ))}
            </div>
          )}
          <CheckboxField
            id={`${formId}-encryption`}
            label={t("networkShares.requireEncryption")}
            checked={draft.requireEncryption}
            disabled={busy != null}
            onCheckedChange={(checked) =>
              update("requireEncryption", checked === true)
            }
          />
          <div className="flex flex-wrap gap-3">
            <Button type="submit" disabled={busy != null}>
              {t(
                busy === "save"
                  ? "networkShares.checking"
                  : editing
                    ? "label.save"
                    : "networkShares.add",
              )}
            </Button>
            <Button
              type="button"
              variant="outline"
              disabled={busy != null}
              onClick={() => {
                setDraft(null);
                setOffered(null);
                setError(null);
              }}
            >
              {t("label.cancel")}
            </Button>
          </div>
        </form>
      ) : null}
      {error ? (
        <p role="alert" className="text-sm text-red-400">
          {error}
        </p>
      ) : null}
    </Panel>
  );
}
