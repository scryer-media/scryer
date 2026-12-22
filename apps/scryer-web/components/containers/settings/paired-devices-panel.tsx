import * as React from "react";
import { useClient } from "urql";
import { Panel } from "@/components/common/panel";
import { TotpQrCode } from "@/components/common/totp-qr-code";
import { Button } from "@/components/ui/button";
import { useTranslate } from "@/lib/context/translate-context";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import {
  closeDevicePairingMutation,
  removePairedDeviceMutation,
  showDevicePairingMutation,
} from "@/lib/graphql/mutations";
import {
  devicePairingModeQuery,
  pairedDevicesQuery,
} from "@/lib/graphql/queries";
import {
  countdownText,
  groupPairingCode,
  pairingLink,
} from "@/lib/utils/device-pairing-refusal-keys";
import { PANEL_INSET_CLASS } from "@/lib/utils/panel-styles";

type PairingOffer = {
  state: "CODE" | "PAUSED";
  code: string | null;
  expiresInSeconds: number | null;
  resumesInSeconds: number | null;
  addresses: string[];
};

type PairedBrowser = "CHROME" | "EDGE" | "FIREFOX" | "SAFARI" | "OTHER";
type PairedPlatform =
  | "ANDROID"
  | "CHROME_OS"
  | "IOS"
  | "LINUX"
  | "MAC_OS"
  | "WINDOWS"
  | "OTHER";

type PairedDevice = {
  id: string;
  browser: PairedBrowser;
  platform: PairedPlatform;
  createdAt: string;
};

// Product names: the same in every language.
const BROWSER_NAMES: Record<Exclude<PairedBrowser, "OTHER">, string> = {
  CHROME: "Chrome",
  EDGE: "Edge",
  FIREFOX: "Firefox",
  SAFARI: "Safari",
};
const PLATFORM_NAMES: Record<Exclude<PairedPlatform, "OTHER">, string> = {
  ANDROID: "Android",
  CHROME_OS: "ChromeOS",
  IOS: "iOS",
  LINUX: "Linux",
  MAC_OS: "macOS",
  WINDOWS: "Windows",
};

/** How often the screen asks whether a device used the code. */
const REFRESH_MS = 4000;

function deviceLabel(
  device: PairedDevice,
  t: (key: string, values?: Record<string, string>) => string,
): string {
  const browser =
    device.browser === "OTHER" ? null : BROWSER_NAMES[device.browser];
  const platform =
    device.platform === "OTHER" ? null : PLATFORM_NAMES[device.platform];
  if (browser && platform) {
    return t("pairing.deviceLabel", { browser, platform });
  }
  return browser ?? platform ?? t("pairing.unknownDevice");
}

/**
 * The devices paired with an instance that an app runs on a phone or TV, and
 * the code that adds one. Shown only on that app's own screen. The code is on
 * offer while this panel is open, and renews itself when it runs out.
 */
export function PairedDevicesPanel() {
  const client = useClient();
  const t = useTranslate();
  const [ownScreen, setOwnScreen] = React.useState(false);
  const [offer, setOffer] = React.useState<PairingOffer | null>(null);
  /** When the offer on screen runs out or the pause ends, on the page's monotonic clock. */
  const [deadline, setDeadline] = React.useState<number | null>(null);
  const [remaining, setRemaining] = React.useState(0);
  const [devices, setDevices] = React.useState<PairedDevice[] | null>(null);
  const [error, setError] = React.useState<string | null>(null);
  const [removing, setRemoving] = React.useState<string | null>(null);

  React.useEffect(() => {
    let cancelled = false;
    void client
      .query<{ authRuntimeState: { deviceSession: boolean } }>(
        devicePairingModeQuery,
        {},
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then(({ data }) => {
        if (!cancelled) setOwnScreen(data?.authRuntimeState.deviceSession === true);
      });
    return () => {
      cancelled = true;
    };
  }, [client]);

  const refresh = React.useCallback(async () => {
    const [shown, listed] = await Promise.all([
      client
        .mutation<{ showDevicePairing: PairingOffer }>(
          showDevicePairingMutation,
          {},
        )
        .toPromise(),
      client
        .query<{ pairedDevices: PairedDevice[] }>(
          pairedDevicesQuery,
          {},
          { requestPolicy: "network-only" },
        )
        .toPromise(),
    ]);
    const failure = shown.error ?? listed.error;
    if (failure || !shown.data || !listed.data) {
      setError(userFacingGraphQlErrorMessage(failure, t("pairing.failed"), t));
      return;
    }
    setError(null);
    const next = shown.data.showDevicePairing;
    setOffer(next);
    setDeadline(
      performance.now() +
        (next.expiresInSeconds ?? next.resumesInSeconds ?? 0) * 1000,
    );
    setDevices(listed.data.pairedDevices);
  }, [client, t]);

  React.useEffect(() => {
    if (!ownScreen) return;
    let timer: number | null = null;
    const stop = () => {
      if (timer != null) window.clearInterval(timer);
      timer = null;
    };
    const start = () => {
      stop();
      void refresh();
      timer = window.setInterval(() => void refresh(), REFRESH_MS);
    };
    const onVisibility = () => {
      if (document.hidden) stop();
      else start();
    };
    if (!document.hidden) start();
    document.addEventListener("visibilitychange", onVisibility);
    return () => {
      stop();
      document.removeEventListener("visibilitychange", onVisibility);
      // The screen was left: the code is withdrawn.
      void client.mutation(closeDevicePairingMutation, {}).toPromise();
    };
  }, [client, ownScreen, refresh]);

  React.useEffect(() => {
    if (deadline == null) return;
    const tick = () => {
      const left = (deadline - performance.now()) / 1000;
      setRemaining(left);
      // The code ran out or the pause ended: show the next one at once.
      if (left <= 0) void refresh();
    };
    tick();
    const timer = window.setInterval(tick, 1000);
    return () => window.clearInterval(timer);
  }, [deadline, refresh]);

  const remove = async (id: string) => {
    setRemoving(id);
    try {
      const { error: failure } = await client
        .mutation(removePairedDeviceMutation, { id })
        .toPromise();
      if (failure) throw failure;
      await refresh();
    } catch (failure) {
      setError(userFacingGraphQlErrorMessage(failure, t("pairing.failed"), t));
    } finally {
      setRemoving(null);
    }
  };

  if (!ownScreen) return null;

  const address = offer?.addresses[0] ?? null;
  const code = offer?.state === "CODE" ? offer.code : null;

  return (
    <Panel id="settings-paired-devices" title={t("pairing.title")}>
      <div className="grid gap-6 lg:grid-cols-[minmax(0,1fr)_auto]">
        <div className="min-w-0 space-y-3">
          {devices == null ? null : devices.length === 0 ? (
            <p className="text-[var(--scry-ink3)]">{t("pairing.noDevices")}</p>
          ) : (
            <ul className={`${PANEL_INSET_CLASS} divide-y divide-[var(--scry-border)]`}>
              {devices.map((device) => (
                <li
                  key={device.id}
                  className="flex items-center justify-between gap-4 px-4 py-3"
                >
                  <div className="min-w-0">
                    <div className="truncate font-medium text-[var(--scry-ink)]">
                      {deviceLabel(device, t)}
                    </div>
                    <div className="text-xs text-[var(--scry-ink3)]">
                      {t("pairing.added", {
                        date: new Date(device.createdAt).toLocaleDateString(),
                      })}
                    </div>
                  </div>
                  <Button
                    type="button"
                    variant="outline"
                    disabled={removing != null}
                    onClick={() => void remove(device.id)}
                  >
                    {t("label.remove")}
                  </Button>
                </li>
              ))}
            </ul>
          )}
          {error ? (
            <p role="alert" className="text-[var(--scry-danger-text)]">
              {error}
            </p>
          ) : null}
        </div>
        <div className="flex flex-col items-center gap-3 text-center lg:w-72">
          <h3 className="font-medium text-[var(--scry-ink)]">
            {t("pairing.addDevice")}
          </h3>
          {offer?.state === "PAUSED" ? (
            <p className="text-[var(--scry-warning-text)]">
              {t("pairing.paused", { time: countdownText(remaining) })}
            </p>
          ) : address == null ? (
            <p className="text-[var(--scry-ink3)]">{t("pairing.networkOff")}</p>
          ) : code ? (
            <>
              <TotpQrCode
                value={pairingLink(address, code)}
                ariaLabel={t("pairing.qrLabel")}
                className="w-44"
              />
              <p className="text-[var(--scry-ink3)]">
                {t("pairing.instructions")}
              </p>
              <div className="break-all font-mono text-[var(--scry-ink)]">
                {address}
              </div>
              <div
                className="font-mono text-3xl tracking-[0.2em] text-[var(--scry-ink)]"
                aria-live="polite"
              >
                {groupPairingCode(code)}
              </div>
              <p className="text-xs text-[var(--scry-ink3)]">
                {t("pairing.newCodeIn", { time: countdownText(remaining) })}
              </p>
            </>
          ) : null}
        </div>
      </div>
    </Panel>
  );
}
