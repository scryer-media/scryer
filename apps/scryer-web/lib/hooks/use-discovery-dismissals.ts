import * as React from "react";
import { useClient, type Client } from "urql";
import { toast } from "@/components/ui/sonner";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  dismissMyDiscoveryItemsMutation,
  restoreAllMyDiscoveryItemsMutation,
  restoreMyDiscoveryItemsMutation,
} from "@/lib/graphql/mutations";
import type { DiscoveryHomeCard } from "@/lib/types";
import {
  DiscoveryDismissals,
  discoveryDismissedToastId,
  type DiscoveryDismissalCalls,
} from "@/lib/utils/discovery-dismissals";
import { discoveryItemDisplayTitle } from "@/lib/utils/discovery-display";
import { discoveryErrorMessage } from "@/lib/utils/discovery-error-message";

function dismissalCalls(client: Client): DiscoveryDismissalCalls {
  const send = async (document: string, variables: Record<string, unknown>) => {
    const result = await client.mutation(document, variables).toPromise();
    if (result.error) throw result.error;
  };
  return {
    dismiss: (targetKeys, skipUnknown) =>
      send(dismissMyDiscoveryItemsMutation, {
        input: { targetKeys, skipUnknown },
      }),
    restore: (targetKeys) =>
      send(restoreMyDiscoveryItemsMutation, { targetKeys }),
    restoreAll: () => send(restoreAllMyDiscoveryItemsMutation, {}),
  };
}

/** The signed-in viewer's "not interested" titles, as this page shows them. */
export function useDiscoveryDismissals(userId: string | null | undefined) {
  const client = useClient();
  const t = useTranslate();
  const setGlobalStatus = useGlobalStatus();
  // A new viewer starts with nothing hidden; the server knows their list.
  const dismissals = React.useMemo(
    () => new DiscoveryDismissals(dismissalCalls(client)),
    // eslint-disable-next-line react-hooks/exhaustive-deps -- the viewer decides whose titles these are
    [client, userId],
  );
  const hiddenKeys = React.useSyncExternalStore(
    dismissals.subscribe,
    dismissals.hidden,
    dismissals.hidden,
  );

  const reportRef = React.useRef<(error: unknown, fallbackKey: string) => void>(
    () => undefined,
  );
  React.useEffect(() => {
    reportRef.current = (error, fallbackKey) =>
      setGlobalStatus(discoveryErrorMessage(error, t, t(fallbackKey)), {
        level: "ERROR",
      });
  }, [setGlobalStatus, t]);

  React.useEffect(() => {
    if (!userId) return;
    let storage: Storage;
    try {
      storage = window.localStorage;
    } catch {
      return;
    }
    // The list stays in the browser on failure and is tried again next time.
    dismissals
      .importLegacyList(storage)
      .catch((error: unknown) =>
        reportRef.current(error, "discovery.dismissFailed"),
      );
  }, [dismissals, userId]);

  const dismissItem = React.useCallback(
    (item: DiscoveryHomeCard) => {
      const toastId = discoveryDismissedToastId(item.targetKey);
      toast(
        t("discovery.dismissedToast", {
          name: discoveryItemDisplayTitle(item),
        }),
        {
          id: toastId,
          history: false,
          action: {
            label: t("discovery.undo"),
            onClick: () => {
              dismissals
                .restore(item.targetKey)
                .catch((error: unknown) =>
                  reportRef.current(error, "discovery.restoreFailed"),
                );
            },
          },
        },
      );
      dismissals.dismiss(item.targetKey).catch((error: unknown) => {
        toast.dismiss(toastId);
        reportRef.current(error, "discovery.dismissFailed");
      });
    },
    [dismissals, t],
  );

  // A restored title is suggested again, so the notice that it will not be goes.
  const restoreItem = React.useCallback(
    async (targetKey: string) => {
      await dismissals.restore(targetKey);
      toast.dismiss(discoveryDismissedToastId(targetKey));
    },
    [dismissals],
  );
  const restoreAllItems = React.useCallback(async () => {
    const restored = [...dismissals.hidden()];
    await dismissals.restoreAll();
    for (const targetKey of restored) {
      toast.dismiss(discoveryDismissedToastId(targetKey));
    }
  }, [dismissals]);

  return { dismissals, hiddenKeys, dismissItem, restoreItem, restoreAllItems };
}
