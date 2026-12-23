import * as React from "react";
import {
  ChevronRight,
  FolderOpen,
  LoaderCircle,
  RefreshCw,
  Server,
} from "lucide-react";
import { Button } from "@/components/ui/button";
import { CheckboxField } from "@/components/ui/checkbox";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { useTranslate } from "@/lib/context/translate-context";
import {
  useNetworkShareSetup,
  type AddedShare,
  type NetworkShareSetup as Setup,
  type ShareSetupStep,
} from "@/lib/hooks/use-network-share-setup";
import { accountIsReady } from "@/lib/utils/network-share-setup";
import { PANEL_INSET_CLASS } from "@/lib/utils/panel-styles";

const STEPS: readonly ShareSetupStep[] = ["server", "account", "share"];
const STEP_KEYS: Record<ShareSetupStep, string> = {
  server: "networkShares.stepServer",
  account: "networkShares.stepAccount",
  share: "networkShares.share",
};

const ROW_CLASS =
  "flex w-full items-center gap-3 rounded-[10px] border border-[var(--scry-line2)] bg-[var(--scry-card)] px-3 py-2.5 text-left transition-colors hover:border-[var(--scry-accent)] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--scry-accent)] disabled:opacity-60";

/**
 * Adds a network share in three steps: pick a server found on the network
 * or type one, sign in when it wants an account, pick a share.
 */
export function NetworkShareSetup({
  onAdded,
  onCancel,
}: {
  onAdded: (share: AddedShare) => void;
  onCancel: () => void;
}) {
  const t = useTranslate();
  const setup = useNetworkShareSetup(onAdded);
  const titleId = React.useId();
  const at = STEPS.indexOf(setup.step);
  return (
    <section
      aria-labelledby={titleId}
      aria-busy={setup.busy != null}
      className={`${PANEL_INSET_CLASS} space-y-4 p-4`}
    >
      <ol className="flex flex-wrap items-center gap-2 text-xs">
        {STEPS.map((step, index) => (
          <li
            key={step}
            aria-current={index === at ? "step" : undefined}
            className={
              index === at
                ? "flex items-center gap-2 font-medium text-[var(--scry-ink)]"
                : "flex items-center gap-2 text-[var(--scry-muted)]"
            }
          >
            {index > 0 ? (
              <ChevronRight aria-hidden className="size-3.5" />
            ) : null}
            <span
              className={
                index <= at
                  ? "grid size-5 place-items-center rounded-full bg-[var(--scry-accent)] font-mono text-[11px] text-white"
                  : "grid size-5 place-items-center rounded-full border border-[var(--scry-line2)] font-mono text-[11px]"
              }
            >
              {index + 1}
            </span>
            {t(STEP_KEYS[step])}
          </li>
        ))}
      </ol>
      {setup.step === "server" ? (
        <ServerStep setup={setup} titleId={titleId} />
      ) : setup.step === "account" ? (
        <AccountStep setup={setup} titleId={titleId} />
      ) : (
        <ShareStep setup={setup} titleId={titleId} />
      )}
      {setup.error ? (
        <p role="alert" className="text-sm text-red-400">
          {setup.error}
        </p>
      ) : null}
      <div className="flex flex-wrap gap-3 border-t border-[var(--scry-line2)] pt-3">
        {setup.step === "server" ? null : (
          <Button type="button" variant="outline" onClick={setup.back}>
            {t("label.back")}
          </Button>
        )}
        <Button type="button" variant="outline" onClick={onCancel}>
          {t("label.cancel")}
        </Button>
      </div>
    </section>
  );
}

type StepProps = { setup: Setup; titleId: string };

function ServerStep({ setup, titleId }: StepProps) {
  const t = useTranslate();
  const [typed, setTyped] = React.useState("");
  const [unreadable, setUnreadable] = React.useState(false);
  const inputId = React.useId();
  const connecting = setup.busy === "connect";
  const { search } = setup;
  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h3 id={titleId} className="text-sm font-medium text-[var(--scry-ink)]">
          {t("networkShares.chooseServer")}
        </h3>
        <Button
          type="button"
          size="sm"
          variant="outline"
          disabled={search.status === "searching" || connecting}
          onClick={setup.findServers}
        >
          <RefreshCw aria-hidden className="size-3.5" />
          {t("networkShares.searchAgain")}
        </Button>
      </div>
      {search.status === "searching" ? (
        <p
          role="status"
          className="flex items-center gap-2 text-sm text-[var(--scry-muted)]"
        >
          <LoaderCircle aria-hidden className="size-4 animate-spin" />
          {t("networkShares.searching")}
        </p>
      ) : search.status === "failed" ? (
        <p role="alert" className="text-sm text-red-400">
          {t("networkShares.searchFailed")}
        </p>
      ) : search.servers.length === 0 ? (
        <p role="status" className="text-sm text-[var(--scry-muted)]">
          {t("networkShares.noServersFound")}
        </p>
      ) : (
        <div className="space-y-2">
          <ul className="grid gap-2 sm:grid-cols-2">
            {search.servers.map((server) => (
              <li key={`${server.address}:${server.port}`}>
                <button
                  type="button"
                  className={ROW_CLASS}
                  disabled={connecting}
                  onClick={() => setup.chooseFound(server)}
                >
                  <Server
                    aria-hidden
                    className="size-5 shrink-0 text-[var(--scry-accent)]"
                  />
                  <span className="min-w-0 flex-1">
                    <span className="block truncate text-sm font-medium text-[var(--scry-ink)]">
                      {server.name ?? t("networkShares.unnamedServer")}
                    </span>
                    <span className="block truncate font-mono text-xs text-[var(--scry-muted)]">
                      {server.address}
                      {server.workgroup ?? server.domain
                        ? ` · ${server.workgroup ?? server.domain}`
                        : ""}
                    </span>
                  </span>
                  <ChevronRight
                    aria-hidden
                    className="size-4 shrink-0 text-[var(--scry-muted)]"
                  />
                </button>
              </li>
            ))}
          </ul>
          <p className="text-xs text-[var(--scry-muted)]">
            {t("networkShares.foundNote")}
          </p>
        </div>
      )}
      <form
        className="space-y-1"
        onSubmit={(event) => {
          event.preventDefault();
          setUnreadable(!setup.chooseTyped(typed));
        }}
      >
        <Label htmlFor={inputId}>{t("networkShares.typeAddress")}</Label>
        <div className="flex gap-2">
          <Input
            id={inputId}
            value={typed}
            maxLength={400}
            placeholder="nas.local · smb://nas/Media"
            autoCapitalize="none"
            spellCheck={false}
            aria-invalid={unreadable}
            aria-describedby={unreadable ? `${inputId}-error` : undefined}
            disabled={connecting}
            onChange={(event) => {
              setTyped(event.target.value);
              setUnreadable(false);
            }}
          />
          <Button type="submit" disabled={connecting || !typed.trim()}>
            {t(
              connecting ? "networkShares.connecting" : "networkShares.connect",
            )}
          </Button>
        </div>
        {unreadable ? (
          <p
            id={`${inputId}-error`}
            role="alert"
            className="text-sm text-red-400"
          >
            {t("networkShares.addressUnreadable")}
          </p>
        ) : null}
      </form>
    </div>
  );
}

function AccountStep({ setup, titleId }: StepProps) {
  const t = useTranslate();
  const formId = React.useId();
  const { account } = setup;
  const busy = setup.busy != null;
  const update = (change: Partial<typeof account>) =>
    setup.setAccount({ ...account, ...change });
  return (
    <form
      className="space-y-4"
      onSubmit={(event) => {
        event.preventDefault();
        setup.signIn();
      }}
    >
      <h3 id={titleId} className="text-sm font-medium text-[var(--scry-ink)]">
        {t("networkShares.signInTo", { server: setup.serverName })}
      </h3>
      <ToggleGroup
        type="single"
        variant="outline"
        size="md"
        aria-label={t("networkShares.stepAccount")}
        value={account.guest ? "guest" : "account"}
        onValueChange={(value) => {
          if (value) update({ guest: value === "guest" });
        }}
      >
        <ToggleGroupItem value="account" variant="outline" size="md">
          {t("networkShares.stepAccount")}
        </ToggleGroupItem>
        <ToggleGroupItem value="guest" variant="outline" size="md">
          {t("networkShares.guest")}
        </ToggleGroupItem>
      </ToggleGroup>
      {account.guest ? null : (
        <div className="grid gap-3 sm:grid-cols-2">
          <div className="space-y-1">
            <Label htmlFor={`${formId}-username`}>
              {t("settings.username")}
            </Label>
            <Input
              id={`${formId}-username`}
              value={account.username}
              maxLength={256}
              required
              autoFocus
              autoCapitalize="none"
              spellCheck={false}
              ignorePasswordManagers
              disabled={busy}
              onChange={(event) => update({ username: event.target.value })}
            />
          </div>
          <div className="space-y-1">
            <Label htmlFor={`${formId}-password`}>
              {t("settings.password")}
            </Label>
            <Input
              id={`${formId}-password`}
              type="password"
              value={account.password}
              maxLength={256}
              ignorePasswordManagers
              disabled={busy}
              onChange={(event) => update({ password: event.target.value })}
            />
          </div>
          <div className="space-y-1">
            <Label htmlFor={`${formId}-domain`}>
              {t("networkShares.domain")}
            </Label>
            <Input
              id={`${formId}-domain`}
              value={account.domain}
              maxLength={256}
              autoCapitalize="none"
              spellCheck={false}
              disabled={busy}
              onChange={(event) => update({ domain: event.target.value })}
            />
          </div>
        </div>
      )}
      <CheckboxField
        id={`${formId}-encryption`}
        label={t("networkShares.requireEncryption")}
        checked={account.requireEncryption}
        disabled={busy}
        onCheckedChange={(checked) =>
          update({ requireEncryption: checked === true })
        }
      />
      <Button type="submit" disabled={busy || !accountIsReady(account)}>
        {t(
          setup.busy === "connect"
            ? "networkShares.connecting"
            : "networkShares.connect",
        )}
      </Button>
    </form>
  );
}

function ShareStep({ setup, titleId }: StepProps) {
  const t = useTranslate();
  const inputId = React.useId();
  const busy = setup.busy != null;
  return (
    <div className="space-y-4">
      <div className="space-y-1">
        <h3 id={titleId} className="text-sm font-medium text-[var(--scry-ink)]">
          {t("networkShares.chooseShare", { server: setup.serverName })}
        </h3>
        <p className="flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-[var(--scry-muted)]">
          {setup.account.guest
            ? t("networkShares.connectedAsGuest")
            : t("networkShares.connectedAs", {
                username: setup.account.username,
              })}
          {setup.account.guest ? (
            <button
              type="button"
              className="text-[var(--scry-accent)] underline-offset-2 hover:underline"
              disabled={busy}
              onClick={setup.useAccount}
            >
              {t("networkShares.useAccount")}
            </button>
          ) : null}
        </p>
      </div>
      {setup.offered.length === 0 ? (
        <p role="status" className="text-sm text-[var(--scry-muted)]">
          {t("networkShares.noSharesFound")}
        </p>
      ) : (
        <ul className="grid gap-2 sm:grid-cols-2 lg:grid-cols-3">
          {setup.offered.map((name) => (
            <li key={name}>
              <button
                type="button"
                className={ROW_CLASS}
                disabled={busy}
                onClick={() => {
                  setup.setShare(name);
                  void setup.add(name);
                }}
              >
                <FolderOpen
                  aria-hidden
                  className="size-5 shrink-0 text-[var(--scry-accent)]"
                />
                <span className="min-w-0 flex-1 truncate text-sm font-medium text-[var(--scry-ink)]">
                  {name}
                </span>
                {setup.busy === "add" && setup.share === name ? (
                  <LoaderCircle
                    aria-hidden
                    className="size-4 shrink-0 animate-spin text-[var(--scry-muted)]"
                  />
                ) : null}
              </button>
            </li>
          ))}
        </ul>
      )}
      <form
        className="space-y-1"
        onSubmit={(event) => {
          event.preventDefault();
          void setup.add(setup.share);
        }}
      >
        <Label htmlFor={inputId}>{t("networkShares.typeShare")}</Label>
        <div className="flex gap-2">
          <Input
            id={inputId}
            value={setup.share}
            maxLength={80}
            autoCapitalize="none"
            spellCheck={false}
            disabled={busy}
            onChange={(event) => setup.setShare(event.target.value)}
          />
          <Button type="submit" disabled={busy || !setup.share.trim()}>
            {t(
              setup.busy === "add"
                ? "networkShares.checking"
                : "networkShares.add",
            )}
          </Button>
        </div>
      </form>
    </div>
  );
}
