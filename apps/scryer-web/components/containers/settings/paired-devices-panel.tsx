import * as React from "react";
import { useClient } from "urql";
import { LoadingMark } from "@/components/common/loading-mark";
import { Panel } from "@/components/common/panel";
import { TotpQrCode } from "@/components/common/totp-qr-code";
import { Button } from "@/components/ui/button";
import { useTranslate } from "@/lib/context/translate-context";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import { removePairedDeviceMutation } from "@/lib/graphql/mutations";
import { devicePairingModeQuery } from "@/lib/graphql/queries";
import {
  useDevicePairingOffer,
  type PairedBrowser,
  type PairedDevice,
  type PairedPlatform,
} from "@/lib/hooks/use-device-pairing-offer";
import {
  countdownText,
  groupPairingCode,
  pairingLink,
} from "@/lib/utils/device-pairing-refusal-keys";
import { PANEL_INSET_CLASS } from "@/lib/utils/panel-styles";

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
  const [removeError, setRemoveError] = React.useState<string | null>(null);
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
        if (!cancelled)
          setOwnScreen(data?.authRuntimeState.deviceSession === true);
      });
    return () => {
      cancelled = true;
    };
  }, [client]);

  const {
    offer,
    remaining,
    devices,
    error: offerError,
    refresh,
  } = useDevicePairingOffer(ownScreen);
  const error = removeError ?? offerError;

  const remove = async (id: string) => {
    setRemoving(id);
    try {
      const { error: failure } = await client
        .mutation(removePairedDeviceMutation, { id })
        .toPromise();
      if (failure) throw failure;
      setRemoveError(null);
      await refresh();
    } catch (failure) {
      setRemoveError(
        userFacingGraphQlErrorMessage(failure, t("pairing.failed"), t),
      );
    } finally {
      setRemoving(null);
    }
  };

  if (!ownScreen) return null;

  const address = offer?.addresses[0] ?? null;
  const loading = devices == null && error == null;
  const code = offer?.state === "CODE" ? offer.code : null;

  return (
    <Panel id="settings-paired-devices" title={t("pairing.title")}>
      <div className="grid gap-6 lg:grid-cols-[minmax(0,1fr)_auto]">
        <div className="min-w-0 space-y-3">
          {loading ? (
            <p
              role="status"
              className="flex items-center gap-2 text-[var(--scry-ink3)]"
            >
              <LoadingMark className="h-4 w-4" />
              {t("label.loading")}
            </p>
          ) : devices == null ? null : devices.length === 0 ? (
            <p className="text-[var(--scry-ink3)]">{t("pairing.noDevices")}</p>
          ) : (
            <ul
              className={`${PANEL_INSET_CLASS} divide-y divide-[var(--scry-border)]`}
            >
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
          {offer == null ? null : offer.state === "PAUSED" ? (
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
