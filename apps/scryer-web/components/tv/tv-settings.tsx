import * as React from "react";
import {
  ChevronRight,
  FolderOpen,
  HardDrive,
  type LucideIcon,
  Monitor,
  PlugZap,
  Plus,
  RotateCw,
  Server,
  Smartphone,
  Trash2,
  Undo2,
} from "lucide-react";
import { useLocation, useNavigate } from "react-router";
import { useClient, useQuery } from "urql";

import { Choice, TvButton, useLanding } from "@/components/setup/tv/tv-kit";
import { useStorageName } from "@/components/setup/tv/tv-setup-library";
import { useTranslate } from "@/lib/context/translate-context";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import {
  checkStoredNetworkShareMutation,
  networkSharesQuery,
  removeNetworkShareMutation,
} from "@/lib/graphql/network-shares";
import {
  storageLocationsQuery,
  tvSettingsQuery,
  tvStorageQuery,
} from "@/lib/graphql/queries";
import type { AuthUser } from "@/lib/hooks/use-auth";
import { formatBytes } from "@/lib/utils/activity-utils";
import {
  networkShareProtectionLabelKey,
  type NetworkShareProtection,
} from "@/lib/utils/network-share-protection";
import {
  APP_PERMISSIONS,
  hasAnyPrivilegedLibraryAccess,
  hasAppPermission,
} from "@/lib/utils/permissions";
import { TV_SHARE_PATH } from "@/lib/utils/tv-app";
import {
  TV_SERVER_SCREEN_PATH,
  TV_SETTINGS_PATH,
  tvSettingsPanel,
  tvSettingsPanelState,
  tvShareAddress,
  tvShareServer,
  tvStoragePlace,
  tvStorageRows,
  tvStorageShown,
  type TvStorageRoot,
} from "@/lib/utils/tv-settings";
import {
  setTvSettingsReturn,
  tvSettingsReturn,
} from "@/lib/utils/tv-settings-return";
import { isTvShell, storageLocations } from "@/lib/utils/tv-setup";

import { TvMenu } from "./tv-menu";
import { useTvToast } from "./tv-parts";
import { TvPhonePanel } from "./tv-phone-panel";
import "./tv-settings.css";

/** From this many folders on, each takes one line so that all of them fit. */
const STORAGE_ROOMY = 5;
/** How many folders fit beside the list. */
const STORAGE_ROOM = 9;

type TvSettingsData = { scryerVersion?: string | null };
type TvStorageData = { storageRoots?: TvStorageRoot[] | null };
type TvLocationsData = {
  browsePath?: Parameters<typeof storageLocations>[0] | null;
};
type TvShare = {
  id: string;
  host: string;
  port: number;
  share: string;
  username: string;
};
type TvShareSpace = {
  totalBytes: number;
  availableBytes: number;
  protection: NetworkShareProtection;
};
type TvSharesData = { networkShares?: TvShare[] | null };

/** One block of the screen: its heading, then its rows or its state. */
function Block({
  title,
  waiting,
  failed,
  empty,
  onRetry,
  children,
}: {
  title: string;
  waiting: boolean;
  failed: boolean;
  empty?: string | null;
  onRetry: () => void;
  children: React.ReactNode;
}) {
  const t = useTranslate();
  return (
    <section className="tva-set-block">
      <h2>{title}</h2>
      {waiting ? (
        <p className="tvs-p" role="status">
          {t("label.loading")}
        </p>
      ) : failed ? (
        <div className="tva-set-failed">
          <p className="tvs-p">{t("tvApp.loadFailed")}</p>
          <TvButton className="tva-focus" icon={RotateCw} onClick={onRetry}>
            {t("lists.action.retry")}
          </TvButton>
        </div>
      ) : empty ? (
        <p className="tvs-p">{empty}</p>
      ) : (
        children
      )}
    </section>
  );
}

/** One thing to open from the settings. */
function Entry({
  icon: Icon,
  name,
  note,
  end,
  first,
  busy,
  onClick,
}: {
  icon: LucideIcon;
  name: string;
  note?: string;
  end?: string;
  first?: boolean;
  /** Shown, but pressing it does nothing for now. */
  busy?: boolean;
  onClick: () => void;
}) {
  return (
    <Choice
      className="tva-act tva-set-row tva-set-entry tva-focus"
      first={first}
      unavailable={busy}
      onClick={onClick}
    >
      <Icon size={40} aria-hidden="true" />
      <span className="tva-act-text">
        <span className="tva-act-name">{name}</span>
        {note ? <span className="tva-act-sub">{note}</span> : null}
      </span>
      {end ? <span className="tva-set-badge">{end}</span> : null}
      <ChevronRight size={32} aria-hidden="true" />
    </Choice>
  );
}

type TvSettingsProps = { user: AuthUser; onOpenFullApp: () => void };

/** The few things a TV sets, and how this server is doing. */
export function TvSettings(props: TvSettingsProps) {
  const panel = tvSettingsPanel(useLocation().state);
  return panel === "phone" ? (
    <div className="tva-lib">
      <TvPhonePanel />
    </div>
  ) : (
    <SettingsList {...props} />
  );
}

function SettingsList({ user, onOpenFullApp }: TvSettingsProps) {
  const t = useTranslate();
  const navigate = useNavigate();
  const client = useClient();
  const toast = useTvToast();
  const seesStorage = hasAnyPrivilegedLibraryAccess(user);
  const managesSettings = hasAppPermission(
    user,
    APP_PERMISSIONS.manageSystemSettings,
  );
  const [about] = useQuery<TvSettingsData>({ query: tvSettingsQuery });
  const [storage, reloadStorage] = useQuery<TvStorageData>({
    query: tvStorageQuery,
    pause: !seesStorage,
    requestPolicy: "cache-and-network",
  });
  // What the device calls its storage, so a folder reads as setup named it.
  // Without an answer the folder keeps its path.
  const [places] = useQuery<TvLocationsData>({
    query: storageLocationsQuery,
    variables: { path: "/" },
    pause: !seesStorage,
  });
  const storageName = useStorageName();
  const locations = React.useMemo(
    () => storageLocations(places.data?.browsePath ?? []),
    [places.data],
  );
  const folderName = (path: string) => {
    const place = tvStoragePlace(path, locations);
    return place
      ? [storageName(place.location), ...place.below].join(" / ")
      : path;
  };
  const [shares, reloadShares] = useQuery<TvSharesData>({
    query: networkSharesQuery,
    pause: !managesSettings,
    requestPolicy: "cache-and-network",
  });
  const shareList = shares.data?.networkShares ?? [];
  const roots = React.useMemo(
    () => tvStorageRows(storage.data?.storageRoots ?? []),
    [storage.data],
  );
  const storageShown = tvStorageShown(roots, STORAGE_ROOM);
  const version = about.data?.scryerVersion;

  // Where the remote starts: what it left for, or the share it just added.
  const [landing, setLanding] = React.useState(tvSettingsReturn);
  React.useEffect(() => setTvSettingsReturn(null), []);
  const landsOnShare =
    landing?.to === "share" &&
    shareList.some((share) => share.id === landing.id);
  const landsOnAdd = landing?.to === "add";
  const [removals, setRemovals] = React.useState(0);
  useLanding(`settings:${landsOnAdd}:${landsOnShare}:${removals}`);

  // ── What a share's menu does ──────────────────────────────
  const [menuFor, setMenuFor] = React.useState<TvShare | null>(null);
  const [removing, setRemoving] = React.useState<TvShare | null>(null);
  const [working, setWorking] = React.useState<string | null>(null);
  const failed = (cause: unknown) =>
    toast({
      text: userFacingGraphQlErrorMessage(cause, t("networkShares.failed"), t),
      bad: true,
    });
  const check = async (share: TvShare) => {
    setWorking(share.id);
    const { data, error } = await client
      .mutation<{ checkStoredNetworkShare: TvShareSpace }>(
        checkStoredNetworkShareMutation,
        { id: share.id },
      )
      .toPromise();
    setWorking(null);
    if (error || !data) {
      failed(error);
      return;
    }
    const space = data.checkStoredNetworkShare;
    const found = t("networkShares.space", {
      available: formatBytes(space.availableBytes),
      total: formatBytes(space.totalBytes),
    });
    const protection = networkShareProtectionLabelKey(space.protection);
    toast({ text: protection ? `${found} · ${t(protection)}` : found });
  };
  const remove = async (share: TvShare) => {
    setWorking(share.id);
    const { data, error } = await client
      .mutation<{ removeNetworkShare: { id: string } }>(
        removeNetworkShareMutation,
        { id: share.id },
      )
      .toPromise();
    setWorking(null);
    if (error || !data) {
      failed(error);
      return;
    }
    toast({ text: t("tvApp.shareRemoved", { share: tvShareAddress(share) }) });
    // Its row goes away, so the remote moves to the one below the shares.
    setLanding({ to: "add" });
    setRemovals((count) => count + 1);
    reloadShares({ requestPolicy: "network-only" });
  };

  return (
    <>
      <div className="tva-lib">
        <div className="tva-lib-head">
          <h1>{t("nav.settings")}</h1>
          {version ? (
            <span>
              {t("label.version")} {version}
            </span>
          ) : null}
        </div>
        <div className="tva-set-split">
          <div className="tva-set tva-set-main" data-tvf-scroll="">
            {managesSettings ? (
              <>
                <Entry
                  icon={Smartphone}
                  name={t("tvApp.phoneSetup")}
                  note={t("tvApp.phoneSetupNote")}
                  end={t("tvSetup.recommended")}
                  first={!landsOnAdd && !landsOnShare}
                  onClick={() =>
                    navigate(TV_SETTINGS_PATH, {
                      state: tvSettingsPanelState("phone"),
                    })
                  }
                />
                <Block
                  title={t("networkShares.title")}
                  waiting={!shares.data && shares.fetching}
                  failed={!shares.data && shares.error != null}
                  empty={
                    shareList.length === 0 ? t("networkShares.empty") : null
                  }
                  onRetry={() =>
                    reloadShares({ requestPolicy: "network-only" })
                  }
                >
                  {shareList.map((share) => (
                    <Entry
                      key={share.id}
                      icon={FolderOpen}
                      name={share.share}
                      note={`${tvShareServer(share)} · ${share.username || t("networkShares.guest")}`}
                      end={
                        working === share.id
                          ? t("networkShares.checking")
                          : undefined
                      }
                      first={landsOnShare && landing.id === share.id}
                      busy={working !== null}
                      onClick={() => setMenuFor(share)}
                    />
                  ))}
                </Block>
                <Entry
                  icon={Plus}
                  name={t("networkShares.add")}
                  first={landsOnAdd}
                  onClick={() => {
                    setTvSettingsReturn({ to: "add" });
                    navigate(TV_SHARE_PATH, {
                      state: { tvFromSettings: true },
                    });
                  }}
                />
              </>
            ) : null}
            {isTvShell(window.navigator.userAgent) ? (
              <Entry
                icon={Server}
                name={t("networkShares.stepServer")}
                note={t("tvApp.serverNote")}
                onClick={() => window.location.assign(TV_SERVER_SCREEN_PATH)}
              />
            ) : null}
            <Entry
              icon={Monitor}
              name={t("tvApp.openFullAppHere")}
              note={t("tvApp.openFullAppNote")}
              onClick={onOpenFullApp}
            />
          </div>
          {seesStorage ? (
            <aside
              className={`tva-set-aside${roots.length > STORAGE_ROOMY ? " is-tight" : ""}`}
            >
              <Block
                title={t("dashboard.storage")}
                waiting={!storage.data && storage.fetching}
                failed={!storage.data && storage.error != null}
                empty={roots.length === 0 ? t("tvApp.storageEmpty") : null}
                onRetry={() => reloadStorage({ requestPolicy: "network-only" })}
              >
                {storageShown.shown.map((root) => (
                  <div
                    key={root.path}
                    className={`tva-act tva-set-row tva-set-fact is-${root.tone}`}
                  >
                    <HardDrive size={34} aria-hidden="true" />
                    <span className="tva-act-text">
                      <span className="tva-set-line">
                        <span className="tva-act-name">
                          {folderName(root.path)}
                        </span>
                        <span className="tva-act-state">
                          {root.freeBytes === null
                            ? t("dashboard.storageUnavailable")
                            : t("dashboard.storageFree", {
                                size: formatBytes(root.freeBytes),
                              })}
                        </span>
                      </span>
                      {root.libraries.length > 0 || root.totalBytes !== null ? (
                        <span className="tva-set-line tva-set-more">
                          <span className="tva-act-sub">
                            {root.libraries.join(" · ")}
                          </span>
                          {root.totalBytes !== null ? (
                            <span className="tva-act-sub">
                              {formatBytes(root.totalBytes)}
                            </span>
                          ) : null}
                        </span>
                      ) : null}
                      {root.percent !== null ? (
                        <i>
                          <b style={{ width: `${root.percent}%` }} />
                        </i>
                      ) : null}
                    </span>
                  </div>
                ))}
                {storageShown.hidden > 0 ? (
                  <p className="tvs-note">+{storageShown.hidden}</p>
                ) : null}
              </Block>
            </aside>
          ) : null}
        </div>
      </div>
      {menuFor ? (
        <TvMenu
          title={tvShareAddress(menuFor)}
          items={[
            {
              key: "check",
              name: t("label.testConnection"),
              icon: PlugZap,
              onSelect: () => void check(menuFor),
            },
            {
              key: "remove",
              name: t("label.remove"),
              icon: Trash2,
              onSelect: () => setRemoving(menuFor),
            },
          ]}
          onClose={() => setMenuFor(null)}
        />
      ) : null}
      {removing ? (
        <TvMenu
          title={t("tvApp.shareRemoveAsk", { share: tvShareAddress(removing) })}
          note={t("tvApp.shareRemoveNote")}
          items={[
            {
              key: "cancel",
              name: t("label.cancel"),
              icon: Undo2,
              onSelect: () => {},
            },
            {
              key: "remove",
              name: t("label.remove"),
              icon: Trash2,
              onSelect: () => void remove(removing),
            },
          ]}
          onClose={() => setRemoving(null)}
        />
      ) : null}
    </>
  );
}
