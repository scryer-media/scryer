import * as React from "react";
import { HardDrive, Plus, RotateCw, SlidersHorizontal } from "lucide-react";
import { useNavigate } from "react-router";
import { useQuery } from "urql";

import { Choice, TvButton, useLanding } from "@/components/setup/tv/tv-kit";
import { useStorageName } from "@/components/setup/tv/tv-setup-library";
import { useTranslate } from "@/lib/context/translate-context";
import { networkSharesQuery } from "@/lib/graphql/network-shares";
import {
  storageLocationsQuery,
  tvSettingsQuery,
  tvStorageQuery,
} from "@/lib/graphql/queries";
import type { AuthUser } from "@/lib/hooks/use-auth";
import { formatBytes } from "@/lib/utils/activity-utils";
import {
  APP_PERMISSIONS,
  hasAnyPrivilegedLibraryAccess,
  hasAppPermission,
} from "@/lib/utils/permissions";
import { TV_SHARE_PATH } from "@/lib/utils/tv-app";
import {
  tvStoragePlace,
  tvStorageRows,
  type TvStorageRoot,
} from "@/lib/utils/tv-settings";
import { storageLocations } from "@/lib/utils/tv-setup";

type TvSettingsData = { scryerVersion?: string | null };
type TvStorageData = { storageRoots?: TvStorageRoot[] | null };
type TvLocationsData = {
  browsePath?: Parameters<typeof storageLocations>[0] | null;
};
type TvShare = {
  id: string;
  host: string;
  share: string;
  username: string | null;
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
          <TvButton icon={RotateCw} onClick={onRetry}>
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

/** The few things a TV sets, and how this server is doing. */
export function TvSettings({
  user,
  onOpenFullApp,
}: {
  user: AuthUser;
  onOpenFullApp: () => void;
}) {
  const t = useTranslate();
  const navigate = useNavigate();
  const seesStorage = hasAnyPrivilegedLibraryAccess(user);
  const managesShares = hasAppPermission(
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
    pause: !managesShares,
    requestPolicy: "cache-and-network",
  });
  useLanding("settings");

  const version = about.data?.scryerVersion;
  const roots = React.useMemo(
    () => tvStorageRows(storage.data?.storageRoots ?? []),
    [storage.data],
  );
  const shareList = shares.data?.networkShares ?? [];

  return (
    <div className="tva-lib">
      <div className="tva-lib-head">
        <h1>{t("nav.settings")}</h1>
        {version ? (
          <span>
            {t("label.version")} {version}
          </span>
        ) : null}
      </div>
      <div className="tva-set" data-tvf-scroll="">
        <div className="tva-actions tva-set-actions">
          {managesShares ? (
            <TvButton
              kind="solid"
              icon={Plus}
              first
              onClick={() => navigate(TV_SHARE_PATH)}
            >
              {t("networkShares.add")}
            </TvButton>
          ) : null}
          <TvButton
            icon={SlidersHorizontal}
            first={!managesShares}
            onClick={onOpenFullApp}
          >
            {t("tvApp.openFullApp")}
          </TvButton>
        </div>
        {seesStorage ? (
          <Block
            title={t("dashboard.storage")}
            waiting={!storage.data && storage.fetching}
            failed={!storage.data && storage.error != null}
            empty={roots.length === 0 ? t("tvApp.storageEmpty") : null}
            onRetry={() => reloadStorage({ requestPolicy: "network-only" })}
          >
            {roots.map((root) => (
              <Choice
                key={root.path}
                unavailable
                className={`tva-act tva-set-row is-${root.tone}`}
              >
                <HardDrive size={44} aria-hidden="true" />
                <span className="tva-act-text">
                  <span className="tva-act-name">{folderName(root.path)}</span>
                  {root.libraries.length > 0 ? (
                    <span className="tva-act-sub">
                      {root.libraries.join(" · ")}
                    </span>
                  ) : null}
                  {root.percent !== null ? (
                    <i>
                      <b style={{ width: `${root.percent}%` }} />
                    </i>
                  ) : null}
                </span>
                <span className="tva-act-end">
                  <span className="tva-act-state">
                    {root.freeBytes === null
                      ? t("dashboard.storageUnavailable")
                      : t("dashboard.storageFree", {
                          size: formatBytes(root.freeBytes),
                        })}
                  </span>
                  {root.totalBytes !== null ? (
                    <span className="tva-act-sub">
                      {formatBytes(root.totalBytes)}
                    </span>
                  ) : null}
                </span>
              </Choice>
            ))}
          </Block>
        ) : null}
        {managesShares ? (
          <Block
            title={t("networkShares.title")}
            waiting={!shares.data && shares.fetching}
            failed={!shares.data && shares.error != null}
            empty={shareList.length === 0 ? t("networkShares.empty") : null}
            onRetry={() => reloadShares({ requestPolicy: "network-only" })}
          >
            {shareList.map((share) => (
              <Choice
                key={share.id}
                unavailable
                className="tva-act tva-set-row is-idle"
              >
                <span className="tva-act-text">
                  <span className="tva-act-name">
                    {`//${share.host}/${share.share}`}
                  </span>
                  <span className="tva-act-sub">
                    {share.username || t("networkShares.guest")}
                  </span>
                </span>
              </Choice>
            ))}
          </Block>
        ) : null}
      </div>
    </div>
  );
}
