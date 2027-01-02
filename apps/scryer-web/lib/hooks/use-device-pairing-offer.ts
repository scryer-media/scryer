import { useCallback, useEffect, useState } from "react";
import { useClient } from "urql";

import { useTranslate } from "@/lib/context/translate-context";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import {
  closeDevicePairingMutation,
  showDevicePairingMutation,
} from "@/lib/graphql/mutations";
import { pairedDevicesQuery } from "@/lib/graphql/queries";

export type PairingOffer = {
  state: "CODE" | "PAUSED";
  code: string | null;
  expiresInSeconds: number | null;
  resumesInSeconds: number | null;
  addresses: string[];
};

export type PairedBrowser = "CHROME" | "EDGE" | "FIREFOX" | "SAFARI" | "OTHER";
export type PairedPlatform =
  "ANDROID" | "CHROME_OS" | "IOS" | "LINUX" | "MAC_OS" | "WINDOWS" | "OTHER";

export type PairedDevice = {
  id: string;
  browser: PairedBrowser;
  platform: PairedPlatform;
  createdAt: string;
};

/** How often the screen asks whether a device used the code. */
const REFRESH_MS = 4000;

/**
 * The pairing code on offer on this instance's own screen, and the devices
 * paired so far. The code is on offer while `active` and the page is shown;
 * it renews itself when it runs out, and is withdrawn when the screen that
 * shows it goes away.
 */
export function useDevicePairingOffer(active: boolean) {
  const client = useClient();
  const t = useTranslate();
  const [offer, setOffer] = useState<PairingOffer | null>(null);
  /** When the offer on screen runs out or the pause ends, on the page's monotonic clock. */
  const [deadline, setDeadline] = useState<number | null>(null);
  const [remaining, setRemaining] = useState(0);
  const [devices, setDevices] = useState<PairedDevice[] | null>(null);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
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

  useEffect(() => {
    if (!active) return;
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
  }, [active, client, refresh]);

  useEffect(() => {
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

  return { offer, remaining, devices, error, refresh };
}
