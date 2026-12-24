import * as React from "react";
import {
  FolderOpen,
  RefreshCw,
  Server,
  Smartphone,
  UserRound,
} from "lucide-react";
import { useLocation, useNavigate } from "react-router";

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
import {
  accountIsReady,
  parseServerAddress,
} from "@/lib/utils/network-share-setup";
import { TV_SHARE_PATH } from "@/lib/utils/tv-app";
import {
  TV_SETTINGS_PATH,
  tvSettingsPanelState,
  tvShareAddress,
} from "@/lib/utils/tv-settings";
import { setTvSettingsReturn } from "@/lib/utils/tv-settings-return";

import { useTvToast } from "./tv-parts";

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
 * television stage; the caller frames it. On its own address it offers a
 * phone first and ends on the settings, at the new share; anywhere else the
 * caller says what follows.
 */
export function TvShareSetup({
  onAdded,
}: {
  /** What follows when this is not on its own address. */
  onAdded?: (share: AddedShare) => void;
}) {
  const t = useTranslate();
  const toast = useTvToast();
  const navigate = useNavigate();
  const location = useLocation();
  const ownScreen = location.pathname === TV_SHARE_PATH;
  const fromSettings = location.state?.tvFromSettings === true;
  const leave = React.useRef<(then: () => void) => void>((then) => then());
  const setup = useNetworkShareSetup((share) =>
    leave.current(() => {
      if (!ownScreen) {
        onAdded?.(share);
        return;
      }
      setTvSettingsReturn({ to: "share", id: share.id });
      toast({ text: t("tvApp.shareAdded", { share: tvShareAddress(share) }) });
      if (fromSettings) navigate(-1);
      else navigate(TV_SETTINGS_PATH, { replace: true });
    }),
  );
  const unwind = useBackThroughSteps(setup);
  React.useEffect(() => {
    leave.current = unwind;
  }, [unwind]);

  // A share already chosen is added as soon as its account is accepted.
  const chosen = React.useRef("");
  const signIn = () => {
    chosen.current = setup.share.trim();
    setup.signIn();
  };
  const { add, busy, share, step } = setup;
  const guest = setup.account.guest;
  React.useEffect(() => {
    if (step !== "share" || guest || busy !== null) return;
    const name = chosen.current;
    chosen.current = "";
    if (name && name === share.trim()) void add(name);
  }, [add, busy, guest, share, step]);

  // Each refusal of a share to a guest takes the remote to the account.
  const [shownError, setShownError] = React.useState(setup.error);
  const [guestRefusals, setGuestRefusals] = React.useState(0);
  if (shownError !== setup.error) {
    setShownError(setup.error);
    if (setup.error && guest && step === "share") {
      setGuestRefusals((count) => count + 1);
    }
  }

  const found =
    setup.search.status === "done" ? setup.search.servers.length : -1;
  // With a phone on offer the remote stays there while servers turn up.
  useLanding(
    step === "server"
      ? `server:${ownScreen ? "" : found}`
      : `${step}:${guestRefusals}`,
  );
  if (step === "server") {
    return (
      <ServerStep
        setup={setup}
        onPhone={
          ownScreen
            ? () =>
                navigate(TV_SETTINGS_PATH, {
                  state: tvSettingsPanelState("phone"),
                })
            : undefined
        }
      />
    );
  }
  if (step === "account") return <AccountStep setup={setup} signIn={signIn} />;
  return <ShareStep setup={setup} />;
}

function Alert({ setup }: { setup: NetworkShareSetup }) {
  return setup.error ? (
    <p className="tvs-alert" role="alert">
      {setup.error}
    </p>
  ) : null;
}

function ServerStep({
  setup,
  onPhone,
}: {
  setup: NetworkShareSetup;
  /** Goes on from a phone or computer; absent where that is offered already. */
  onPhone?: () => void;
}) {
  const t = useTranslate();
  const [typed, setTyped] = React.useState("");
  const [unreadable, setUnreadable] = React.useState(false);
  const { search } = setup;
  const connecting = setup.busy === "connect";
  const address = React.useRef<TvFieldHandle | null>(null);
  const aside = React.useRef<HTMLElement | null>(null);
  const servers = search.status === "done" ? search.servers : [];
  const connect = () => {
    if (connecting) return;
    if (!typed.trim()) {
      address.current?.edit();
      return;
    }
    // A share the address names is kept for after signing in.
    setup.setShare(parseServerAddress(typed)?.share ?? "");
    setUnreadable(!setup.chooseTyped(typed));
  };
  // The card stands beside the servers, where the arrows find nothing under
  // the last one: Down goes on to the top of the card.
  const downToCard = (event: React.KeyboardEvent) => {
    if (event.key !== "ArrowDown") return;
    event.preventDefault();
    event.stopPropagation();
    aside.current
      ?.querySelector<HTMLElement>("[data-tvf]")
      ?.focus({ preventScroll: true });
  };
  return (
    <>
      <Title>{t("networkShares.chooseServer")}</Title>
      {/* As wide as all below it, so Down from it reaches the servers and,
          with none found, the address. */}
      {onPhone ? (
        <div style={{ marginTop: 36, flexShrink: 0 }}>
          <TvRow
            first
            icon={Smartphone}
            name={t("tvApp.phoneSetup")}
            note={t("tvApp.phoneShareNote")}
            end={t("tvSetup.recommended")}
            endTone="ok"
            onClick={onPhone}
          />
        </div>
      ) : null}
      <div
        className="tvs-split"
        style={onPhone ? { marginTop: 28 } : undefined}
      >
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
                  first={!onPhone && index === 0}
                  icon={Server}
                  name={server.name ?? t("networkShares.unnamedServer")}
                  note={server.address}
                  end={server.workgroup ?? server.domain ?? undefined}
                  unavailable={connecting}
                  onKeyDown={
                    index === servers.length - 1 ? downToCard : undefined
                  }
                  onClick={() => {
                    setup.setShare("");
                    setup.chooseFound(server);
                  }}
                />
              ))}
            </div>
          )}
          <Alert setup={setup} />
        </div>
        <aside
          ref={aside}
          className="tvs-card tvs-aside"
          style={{ height: onPhone ? 640 : 660 }}
        >
          <TvField
            ref={address}
            label={t("networkShares.typeAddress")}
            first={!onPhone && search.status === "done" && servers.length === 0}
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
          <TvButton kind="primary" unavailable={connecting} onClick={connect}>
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

function AccountStep({
  setup,
  signIn,
}: {
  setup: NetworkShareSetup;
  signIn: () => void;
}) {
  const t = useTranslate();
  const { account } = setup;
  const busy = setup.busy != null;
  const username = React.useRef<TvFieldHandle | null>(null);
  const password = React.useRef<TvFieldHandle | null>(null);
  const domain = React.useRef<TvFieldHandle | null>(null);
  // The keyboard's enter key goes field to field, and signs in from the last.
  const finish = () => {
    if (accountIsReady(account)) signIn();
    else username.current?.edit();
  };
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
          ref={username}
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
          onEnter={() => domain.current?.edit()}
        />
        <TvField
          ref={domain}
          label={t("networkShares.domain")}
          value={account.domain}
          maxLength={256}
          disabled={busy}
          onChange={(domain) => update({ domain })}
          onEnter={finish}
        />
        <Alert setup={setup} />
        <div className="tvs-row-flex" style={{ marginTop: 8 }}>
          <TvButton kind="primary" unavailable={busy} onClick={finish}>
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
  const shareName = React.useRef<TvFieldHandle | null>(null);
  const addTyped = () => {
    if (setup.share.trim()) void setup.add(setup.share);
    else shareName.current?.edit();
  };
  const guestRefused = setup.account.guest && setup.error !== null;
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
                  first={!guestRefused && index === 0}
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
          {guestRefused ? (
            <p className="tvs-p">{t("tvApp.shareGuestHint")}</p>
          ) : null}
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
            ref={shareName}
            label={t("networkShares.typeShare")}
            first={!guestRefused && setup.offered.length === 0}
            value={setup.share}
            maxLength={80}
            disabled={busy}
            onChange={setup.setShare}
            onEnter={addTyped}
          />
          <TvButton kind="primary" unavailable={busy} onClick={addTyped}>
            {t(
              setup.busy === "add"
                ? "networkShares.checking"
                : "networkShares.add",
            )}
          </TvButton>
          <div className="tvs-grow" />
          {setup.account.guest ? (
            <TvButton
              kind={guestRefused ? "primary" : "solid"}
              first={guestRefused}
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
