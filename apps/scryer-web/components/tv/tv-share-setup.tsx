import * as React from "react";
import { FolderOpen, RefreshCw, Server, UserRound } from "lucide-react";

import {
  Bullet,
  Title,
  TvButton,
  TvField,
  type TvFieldHandle,
  TvRow,
  useLanding,
} from "@/components/setup/tv/tv-kit";
import { useTranslate } from "@/lib/context/translate-context";
import {
  useNetworkShareSetup,
  type AddedShare,
  type NetworkShareSetup,
  type ShareSetupStep,
} from "@/lib/hooks/use-network-share-setup";
import { accountIsReady } from "@/lib/utils/network-share-setup";

const STEP_ORDER: Record<ShareSetupStep, number> = {
  server: 0,
  account: 1,
  share: 2,
};

/**
 * The remote's Back key walks the steps: each step forward is one entry in
 * the browser's history under the same address, and coming back to it goes
 * one step back. Back on the first step leaves the screen.
 */
function useBackThroughSteps(setup: NetworkShareSetup) {
  const depth = React.useRef(0);
  const leaving = React.useRef<(() => void) | null>(null);
  const last = React.useRef<ShareSetupStep>(setup.step);
  const { back, step } = setup;
  React.useEffect(() => {
    if (STEP_ORDER[step] > STEP_ORDER[last.current]) {
      window.history.pushState(window.history.state, "");
      depth.current += 1;
    }
    last.current = step;
  }, [step]);
  React.useEffect(() => {
    const onBack = () => {
      const leave = leaving.current;
      if (leave) {
        leaving.current = null;
        leave();
        return;
      }
      if (depth.current === 0) return;
      depth.current -= 1;
      back();
    };
    window.addEventListener("popstate", onBack);
    return () => window.removeEventListener("popstate", onBack);
  }, [back]);
  /** Takes the steps out of the history, then runs `then`. */
  return React.useCallback((then: () => void) => {
    const steps = depth.current;
    if (steps === 0) {
      then();
      return;
    }
    depth.current = 0;
    leaving.current = then;
    window.history.go(-steps);
  }, []);
}

/**
 * Adds a network share with a remote: pick a server found on the network
 * or type one, sign in when it wants an account, pick a share. Drawn on the
 * television stage; the caller frames it.
 */
export function TvShareSetup({
  onAdded,
}: {
  onAdded: (share: AddedShare) => void;
}) {
  const leave = React.useRef<(then: () => void) => void>((then) => then());
  const setup = useNetworkShareSetup((share) =>
    leave.current(() => onAdded(share)),
  );
  const unwind = useBackThroughSteps(setup);
  React.useEffect(() => {
    leave.current = unwind;
  }, [unwind]);
  const found =
    setup.search.status === "done" ? setup.search.servers.length : -1;
  useLanding(`${setup.step}:${found}`);
  if (setup.step === "server") return <ServerStep setup={setup} />;
  if (setup.step === "account") return <AccountStep setup={setup} />;
  return <ShareStep setup={setup} />;
}

function Alert({ setup }: { setup: NetworkShareSetup }) {
  return setup.error ? (
    <p className="tvs-alert" role="alert">
      {setup.error}
    </p>
  ) : null;
}

function ServerStep({ setup }: { setup: NetworkShareSetup }) {
  const t = useTranslate();
  const [typed, setTyped] = React.useState("");
  const [unreadable, setUnreadable] = React.useState(false);
  const { search } = setup;
  const connecting = setup.busy === "connect";
  const servers = search.status === "done" ? search.servers : [];
  const connect = () => {
    if (typed.trim()) setUnreadable(!setup.chooseTyped(typed));
  };
  return (
    <>
      <Title>{t("networkShares.chooseServer")}</Title>
      <div className="tvs-split">
        <div className="tvs-list">
          {search.status === "searching" ? (
            <p className="tvs-p" role="status">
              {t("networkShares.searching")}
            </p>
          ) : search.status === "failed" ? (
            <p className="tvs-alert" role="alert">
              {t("networkShares.searchFailed")}
            </p>
          ) : servers.length === 0 ? (
            <p className="tvs-p" role="status">
              {t("networkShares.noServersFound")}
            </p>
          ) : (
            <div
              className="tvs-list tvs-scroll"
              data-tvf-scroll=""
              style={{ maxHeight: 596 }}
            >
              {servers.map((server, index) => (
                <TvRow
                  key={`${server.address}:${server.port}`}
                  first={index === 0}
                  icon={Server}
                  name={server.name ?? t("networkShares.unnamedServer")}
                  note={server.address}
                  end={server.workgroup ?? server.domain ?? undefined}
                  unavailable={connecting}
                  onClick={() => setup.chooseFound(server)}
                />
              ))}
            </div>
          )}
          <Alert setup={setup} />
        </div>
        <aside className="tvs-card tvs-aside" style={{ height: 660 }}>
          <TvField
            label={t("networkShares.typeAddress")}
            first={search.status === "done" && servers.length === 0}
            value={typed}
            maxLength={400}
            placeholder="nas.local"
            aria-invalid={unreadable}
            onChange={(value) => {
              setTyped(value);
              setUnreadable(false);
            }}
            onEnter={connect}
          />
          {unreadable ? (
            <p className="tvs-alert" role="alert">
              {t("networkShares.addressUnreadable")}
            </p>
          ) : null}
          <TvButton
            kind="primary"
            unavailable={connecting || !typed.trim()}
            onClick={connect}
          >
            {t(
              connecting ? "networkShares.connecting" : "networkShares.connect",
            )}
          </TvButton>
          <div className="tvs-grow" />
          {servers.length > 0 ? (
            <Bullet>{t("networkShares.foundNote")}</Bullet>
          ) : null}
          <TvButton
            kind="solid"
            icon={RefreshCw}
            unavailable={search.status === "searching" || connecting}
            onClick={setup.findServers}
          >
            {t("networkShares.searchAgain")}
          </TvButton>
        </aside>
      </div>
    </>
  );
}

function AccountStep({ setup }: { setup: NetworkShareSetup }) {
  const t = useTranslate();
  const { account } = setup;
  const busy = setup.busy != null;
  const password = React.useRef<TvFieldHandle | null>(null);
  const update = (change: Partial<typeof account>) =>
    setup.setAccount({ ...account, ...change });
  return (
    <>
      <Title>{t("networkShares.signInTo", { server: setup.serverName })}</Title>
      <div
        className="tvs-list"
        style={{ marginTop: 36, maxWidth: 980, flexGrow: 0, gap: 24 }}
      >
        <TvField
          first
          label={t("settings.username")}
          value={account.username}
          maxLength={256}
          disabled={busy}
          onChange={(username) => update({ username })}
          onEnter={() => password.current?.edit()}
        />
        <TvField
          ref={password}
          label={t("settings.password")}
          type="password"
          value={account.password}
          maxLength={256}
          disabled={busy}
          onChange={(password) => update({ password })}
          onEnter={setup.signIn}
        />
        <TvField
          label={t("networkShares.domain")}
          value={account.domain}
          maxLength={256}
          disabled={busy}
          onChange={(domain) => update({ domain })}
          onEnter={setup.signIn}
        />
        <Alert setup={setup} />
        <div className="tvs-row-flex" style={{ marginTop: 8 }}>
          <TvButton
            kind="primary"
            unavailable={busy || !accountIsReady(account)}
            onClick={setup.signIn}
          >
            {t(
              setup.busy === "connect"
                ? "networkShares.connecting"
                : "networkShares.connect",
            )}
          </TvButton>
        </div>
      </div>
    </>
  );
}

function ShareStep({ setup }: { setup: NetworkShareSetup }) {
  const t = useTranslate();
  const busy = setup.busy != null;
  const add = (name: string) => {
    setup.setShare(name);
    void setup.add(name);
  };
  return (
    <>
      <Title>
        {t("networkShares.chooseShare", { server: setup.serverName })}
      </Title>
      <div className="tvs-split">
        <div className="tvs-list">
          {setup.offered.length === 0 ? (
            <p className="tvs-p" role="status">
              {t("networkShares.noSharesFound")}
            </p>
          ) : (
            <div
              className="tvs-share-grid tvs-scroll"
              data-tvf-scroll=""
              style={{ maxHeight: 596 }}
            >
              {setup.offered.map((name, index) => (
                <TvRow
                  key={name}
                  first={index === 0}
                  icon={FolderOpen}
                  name={name}
                  note={`//${setup.serverName}/${name}`}
                  end={
                    setup.busy === "add" && setup.share === name
                      ? t("networkShares.checking")
                      : undefined
                  }
                  unavailable={busy}
                  onClick={() => add(name)}
                />
              ))}
            </div>
          )}
          <Alert setup={setup} />
        </div>
        <aside className="tvs-card tvs-aside" style={{ height: 660 }}>
          <div className="tvs-note">
            {setup.account.guest
              ? t("networkShares.connectedAsGuest")
              : t("networkShares.connectedAs", {
                  username: setup.account.username,
                })}
          </div>
          <TvField
            label={t("networkShares.typeShare")}
            first={setup.offered.length === 0}
            value={setup.share}
            maxLength={80}
            disabled={busy}
            onChange={setup.setShare}
            onEnter={() => void setup.add(setup.share)}
          />
          <TvButton
            kind="primary"
            unavailable={busy || !setup.share.trim()}
            onClick={() => void setup.add(setup.share)}
          >
            {t(
              setup.busy === "add"
                ? "networkShares.checking"
                : "networkShares.add",
            )}
          </TvButton>
          <div className="tvs-grow" />
          {setup.account.guest ? (
            <TvButton
              kind="solid"
              icon={UserRound}
              unavailable={busy}
              onClick={setup.useAccount}
            >
              {t("networkShares.useAccount")}
            </TvButton>
          ) : null}
        </aside>
      </div>
    </>
  );
}
