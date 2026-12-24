import * as React from "react";
import { useClient, useQuery } from "urql";

import { useTranslate } from "@/lib/context/translate-context";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import { updateServiceSettingsMutation } from "@/lib/graphql/mutations";
import { tvNetworkChoiceQuery } from "@/lib/graphql/queries";
import { useDevicePairingOffer } from "@/lib/hooks/use-device-pairing-offer";
import { useNetworkRestart } from "@/lib/hooks/use-network-restart";
import { NETWORK_HOST } from "@/lib/utils/network-bind";

import type { PairingReach } from "./tv-setup-pairing";

/**
 * The code and address a phone joins this TV with, on offer while `active`,
 * and the way to let the network reach the TV when nothing can yet.
 */
export function useTvPairing(
  active: boolean,
  /** Turn the home network on without being asked, once, so the code shows. */
  auto = false,
): {
  reach: PairingReach;
  /** How many devices are paired; null until the server has said. */
  pairedCount: number | null;
} {
  const client = useClient();
  const t = useTranslate();
  const pairing = useDevicePairingOffer(active);
  const restart = useNetworkRestart();
  const [allowing, setAllowing] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);
  // Only a TV nothing else can reach yet has this choice to make.
  const unreachable =
    pairing.offer !== null && pairing.offer.addresses.length === 0;
  const [network] = useQuery<{ serviceSettings: { bindEditable: boolean } }>({
    query: tvNetworkChoiceQuery,
    pause: !active || !unreachable,
    requestPolicy: "network-only",
  });

  const allow = async () => {
    setAllowing(true);
    setError(null);
    const { error: failure } = await client
      .mutation(updateServiceSettingsMutation, {
        input: { bindHost: NETWORK_HOST },
      })
      .toPromise();
    if (failure) {
      setError(
        userFacingGraphQlErrorMessage(
          failure,
          t("settings.networkSaveError"),
          t,
        ),
      );
    } else {
      await restart.restart();
    }
    setAllowing(false);
  };

  // The first screen is there to hand over to a phone, so it does not wait
  // for a press. One try only: a failure leaves the button to press.
  const canAllow = network.data?.serviceSettings.bindEditable ?? false;
  const tried = React.useRef(false);
  React.useEffect(() => {
    if (!auto || !unreachable || !canAllow || tried.current) return;
    tried.current = true;
    void allow();
    // `allow` is rebuilt each render; the guard above is what bounds this.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [auto, unreachable, canAllow]);

  return {
    reach: {
      offer: pairing.offer,
      remaining: pairing.remaining,
      error: error ?? restart.error ?? pairing.error,
      canAllow,
      allowing,
      restart: restart.phase,
      onAllow: () => void allow(),
    },
    pairedCount: pairing.devices?.length ?? null,
  };
}
