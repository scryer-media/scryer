import { memo, useMemo } from "react";

import { LoadingMark } from "@/components/common/loading-mark";
import { Badge } from "@/components/ui/badge";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import { useServiceStatuses } from "@/lib/hooks/use-service-statuses";
import { cn } from "@/lib/utils";
import {
  SERVICE_NAME_KEYS,
  SERVICE_STATE_KEYS,
  type ServiceState,
  type ServiceStatus,
} from "@/lib/utils/activity-services";
import { formatUiDateTime } from "@/lib/utils/date-format";
import { selectorId } from "@/lib/utils/dom-ids";

function serviceTone(
  state: ServiceState,
): "neutral" | "warning" | "negative" | "info" {
  switch (state) {
    case "WORKING":
      return "info";
    case "WAITING":
      return "warning";
    case "FAILING":
      return "negative";
    default:
      return "neutral";
  }
}

const NO_SERVICES: readonly ServiceStatus[] = [];

/** The order the state counts are listed in, the most pressing first. */
const SERVICE_STATE_ORDER: readonly ServiceState[] = [
  "FAILING",
  "WORKING",
  "WAITING",
  "IDLE",
];

const ServiceRow = memo(function ServiceRow({
  service,
}: {
  service: ServiceStatus;
}) {
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const time = (value: string) =>
    formatUiDateTime(value, dateTimeFormat, { fallback: value });
  const idle = service.state === "IDLE";
  return (
    <li
      id={selectorId("system-service", service.key)}
      data-state={service.state}
      className="min-w-0 border-b border-border/60 px-4 py-2"
    >
      <div className="flex items-center justify-between gap-2">
        <span
          className={cn(
            "min-w-0 truncate text-[13px] font-medium",
            idle ? "text-[var(--scry-body)]" : "text-[var(--scry-ink2)]",
          )}
        >
          {t(SERVICE_NAME_KEYS[service.key])}
        </span>
        <Badge tone={serviceTone(service.state)}>
          {t(SERVICE_STATE_KEYS[service.state])}
        </Badge>
      </div>
      <div className="mt-0.5 flex flex-wrap gap-x-3 text-xs text-[var(--scry-faint)]">
        <span>
          {service.lastActivityAt
            ? t("activity.jobs.services.lastActivity", {
                value: time(service.lastActivityAt),
              })
            : t("activity.jobs.services.noActivity")}
        </span>
        {service.nextWakeAt && (
          <span>
            {t("activity.jobs.services.nextWake", {
              value: time(service.nextWakeAt),
            })}
          </span>
        )}
      </div>
      {service.state === "FAILING" && service.lastError && (
        <p className="mt-1 break-words text-xs text-[var(--scry-danger-text)]">
          {service.lastError}
        </p>
      )}
    </li>
  );
});

/** The background services and what each is doing. */
export function SystemServicesCard({
  className,
  headerClassName,
  titleClassName,
}: {
  className: string;
  headerClassName: string;
  titleClassName: string;
}) {
  const services = useServiceStatuses(true) ?? NO_SERVICES;
  const t = useTranslate();
  // Only failing services move to the top. The others keep their places, or the
  // rows would jump whenever a service starts or stops working.
  const sorted = useMemo(
    () => [
      ...services.filter((service) => service.state === "FAILING"),
      ...services.filter((service) => service.state !== "FAILING"),
    ],
    [services],
  );
  const counts = useMemo(() => {
    const byState = new Map<ServiceState, number>();
    for (const service of services) {
      byState.set(service.state, (byState.get(service.state) ?? 0) + 1);
    }
    return SERVICE_STATE_ORDER.flatMap((state) => {
      const count = byState.get(state) ?? 0;
      return count > 0 ? [{ state, count }] : [];
    });
  }, [services]);
  return (
    <section id="system-services" className={className}>
      <div
        className={cn(
          headerClassName,
          "flex flex-wrap items-center justify-between gap-2",
        )}
      >
        <h2 className={titleClassName}>{t("activity.jobs.services.title")}</h2>
        <div className="flex flex-wrap gap-1.5">
          {counts.map(({ state, count }) => (
            <Badge key={state} tone={serviceTone(state)}>
              {t(SERVICE_STATE_KEYS[state])}
              <span className="tabular-nums">{count}</span>
            </Badge>
          ))}
        </div>
      </div>
      {services.length === 0 ? (
        <p className="inline-flex items-center gap-2 px-4 py-6 text-sm text-muted-foreground">
          <LoadingMark className="h-4 w-4" />
          {t("label.loading")}
        </p>
      ) : (
        <ul
          id="system-services-list"
          className="-mb-px grid sm:grid-cols-2 xl:grid-cols-3"
        >
          {sorted.map((service) => (
            <ServiceRow key={service.key} service={service} />
          ))}
        </ul>
      )}
    </section>
  );
}
