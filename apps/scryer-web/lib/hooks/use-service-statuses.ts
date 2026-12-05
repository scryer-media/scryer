import { useEffect, useState } from "react";
import { useClient } from "urql";

import {
  activityServiceEventsSubscription,
  activityServicesQuery,
} from "@/lib/graphql/queries";
import { useDeferredWsSubscription } from "@/lib/hooks/use-deferred-ws-subscription";
import {
  applyServiceStatus,
  normalizeServiceStatus,
  normalizeServiceStatuses,
  type ServiceStatus,
} from "@/lib/utils/activity-services";

function pageVisible(): boolean {
  return (
    typeof document === "undefined" || document.visibilityState === "visible"
  );
}

/**
 * The server's background services and what each is doing. Loaded once, then
 * kept current from the service event stream. The stream is closed while the
 * tab is hidden; reopening it on return sends every service's status again,
 * which is the one refresh. Null until the first load lands.
 */
export function useServiceStatuses(
  enabled: boolean,
): readonly ServiceStatus[] | null {
  const client = useClient();
  const [services, setServices] = useState<readonly ServiceStatus[] | null>(
    null,
  );
  const [visible, setVisible] = useState(pageVisible);

  useEffect(() => {
    const onVisibility = () => setVisible(pageVisible());
    document.addEventListener("visibilitychange", onVisibility);
    return () => document.removeEventListener("visibilitychange", onVisibility);
  }, []);

  useEffect(() => {
    if (!enabled) {
      setServices(null);
      return;
    }
    let cancelled = false;
    void client
      .query(activityServicesQuery, {}, { requestPolicy: "network-only" })
      .toPromise()
      .then(({ data, error }) => {
        if (cancelled || error) return;
        const loaded = normalizeServiceStatuses(data?.services);
        // Statuses from the stream that landed first are newer than the load.
        setServices((current) =>
          current === null
            ? loaded
            : loaded.reduce(
                (list, status) =>
                  list.some((item) => item.key === status.key)
                    ? list
                    : applyServiceStatus(list, status),
                current,
              ),
        );
      });
    return () => {
      cancelled = true;
    };
  }, [client, enabled]);

  useDeferredWsSubscription<{ data?: { serviceEvents?: unknown } }>({
    enabled: enabled && visible,
    requestKey: "serviceEvents.activityJobs",
    request: { query: activityServiceEventsSubscription },
    onNext(result) {
      const status = normalizeServiceStatus(result.data?.serviceEvents);
      if (!status) return;
      setServices((current) => applyServiceStatus(current ?? [], status));
    },
    onError(error) {
      console.error("[activity-services] subscription error:", error);
    },
  });

  return services;
}
