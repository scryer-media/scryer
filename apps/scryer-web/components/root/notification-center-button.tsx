import * as React from "react";
import {
  Bell,
  CircleCheckIcon,
  InfoIcon,
  OctagonXIcon,
  TriangleAlertIcon,
  X,
} from "lucide-react";

import { useClient } from "urql";

import { Button } from "@/components/ui/button";
import {
  Sheet,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
  SheetTrigger,
} from "@/components/ui/sheet";
import { useTranslate } from "@/lib/context/translate-context";
import {
  clearToastHistoryMutation,
  markToastsSeenMutation,
  recordToastMutation,
  removeToastMutation,
} from "@/lib/graphql/mutations";
import { toastHistorySubscription } from "@/lib/graphql/queries";
import { useDeferredWsSubscription } from "@/lib/hooks/use-deferred-ws-subscription";
import {
  fromServerHistory,
  notificationBadgeCount,
  notificationCenter,
  toServerTone,
  type DismissedNotification,
  type NotificationTone,
  type ServerToastHistoryEntry,
} from "@/lib/notification-center";
import { cn } from "@/lib/utils";

const TONE_ICON: Record<
  NotificationTone,
  { Icon: typeof Bell; className: string }
> = {
  success: {
    Icon: CircleCheckIcon,
    className: "text-[var(--scry-success-text)]",
  },
  error: { Icon: OctagonXIcon, className: "text-[var(--scry-danger-text)]" },
  warning: {
    Icon: TriangleAlertIcon,
    className: "text-[var(--scry-warning-text)]",
  },
  info: { Icon: InfoIcon, className: "text-[var(--scry-info-text)]" },
  neutral: { Icon: Bell, className: "text-[var(--scry-muted3)]" },
};

function useNotificationCenterSnapshot() {
  return React.useSyncExternalStore(
    notificationCenter.subscribe,
    notificationCenter.getSnapshot,
    notificationCenter.getSnapshot,
  );
}

function formatClock(at: number): string {
  const date = new Date(at);
  const sameDay = date.toDateString() === new Date().toDateString();
  return sameDay
    ? date.toLocaleTimeString(undefined, { hour: "numeric", minute: "2-digit" })
    : date.toLocaleString(undefined, {
        month: "short",
        day: "numeric",
        hour: "numeric",
        minute: "2-digit",
      });
}

/**
 * Keeps the dismissed list in step with the server, which holds the user's
 * newest 100 toasts for every device they use until it restarts.
 */
function useToastHistorySync() {
  const client = useClient();

  React.useEffect(() => {
    const send = (query: string, variables: Record<string, unknown> = {}) => {
      void client
        .mutation(query, variables)
        .toPromise()
        .then((result) => {
          if (result.error) {
            console.error(
              "[notifications] history update failed:",
              result.error,
            );
          }
        });
    };
    return notificationCenter.attachRemote({
      record: (entry) =>
        send(recordToastMutation, {
          input: {
            key: entry.key,
            tone: toServerTone(entry.tone),
            title: entry.title,
            description: entry.description ?? null,
          },
        }),
      markSeen: (keys) => send(markToastsSeenMutation, { keys }),
      remove: (key) => send(removeToastMutation, { key }),
      clear: () => send(clearToastHistoryMutation),
    });
  }, [client]);

  useDeferredWsSubscription<{
    data?: { toastHistory?: { entries: ServerToastHistoryEntry[] } };
  }>({
    enabled: true,
    requestKey: "toastHistory",
    request: { query: toastHistorySubscription },
    onNext(result) {
      const entries = result.data?.toastHistory?.entries;
      if (entries) {
        notificationCenter.applyServerHistory(fromServerHistory(entries));
      }
    },
    onError(err) {
      console.error("[notifications] history subscription error:", err);
    },
  });
}

function DismissedRow({
  entry,
  removeLabel,
}: {
  entry: DismissedNotification;
  removeLabel: string;
}) {
  const { Icon, className } = TONE_ICON[entry.tone];
  return (
    <li className="group relative flex gap-3 rounded-[12px] border border-[var(--scry-border2)] bg-[var(--background)] p-3 pr-9">
      <Icon className={cn("mt-0.5 size-4 shrink-0", className)} aria-hidden />
      <div className="min-w-0 flex-1 space-y-1">
        <div className="text-sm font-medium break-words text-[var(--scry-ink2)]">
          {entry.title}
        </div>
        {entry.description ? (
          <div className="text-xs break-words whitespace-pre-line text-[var(--scry-muted3)]">
            {entry.description}
          </div>
        ) : null}
        <time
          className="block text-[11px] text-[var(--scry-muted3)]"
          dateTime={new Date(entry.at).toISOString()}
        >
          {formatClock(entry.at)}
        </time>
      </div>
      <button
        type="button"
        className="absolute top-2.5 right-2.5 rounded-md p-1 text-[var(--scry-muted3)] opacity-70 transition hover:bg-[rgba(255,255,255,0.06)] hover:text-[var(--scry-ink2)] hover:opacity-100 focus-visible:opacity-100"
        aria-label={removeLabel}
        onClick={() => notificationCenter.removeDismissed(entry.key)}
      >
        <X className="size-3.5" aria-hidden />
      </button>
    </li>
  );
}

/**
 * The flyout's contents, mounted only while it is open, so background cards
 * render and listen only then.
 */
function NotificationCenterBody() {
  const t = useTranslate();
  const { dismissed, background } = useNotificationCenterSnapshot();

  // Everything listed while the flyout is open has been seen.
  React.useEffect(() => {
    notificationCenter.markAllSeen();
  }, [dismissed]);

  return (
    <div className="flex-1 space-y-6 overflow-y-auto p-4">
      {background.length === 0 && dismissed.length === 0 ? (
        <div className="flex flex-col items-center gap-2 px-6 py-16 text-center">
          <Bell className="size-6 text-[var(--scry-muted3)]" aria-hidden />
          <p className="text-sm font-medium text-[var(--scry-ink2)]">
            {t("notifications.empty")}
          </p>
          <p className="text-xs text-[var(--scry-muted3)]">
            {t("notifications.emptyHint")}
          </p>
        </div>
      ) : null}
      {background.length > 0 ? (
        <section className="space-y-3">
          <h3 className="text-[11px] font-semibold tracking-wide text-[var(--scry-muted3)] uppercase">
            {t("notifications.background")}
          </h3>
          <ul className="space-y-3">
            {background.map((task) => (
              <li key={task.key}>{task.render()}</li>
            ))}
          </ul>
        </section>
      ) : null}
      {dismissed.length > 0 ? (
        <section className="space-y-3">
          <div className="flex items-baseline justify-between gap-3">
            <h3 className="text-[11px] font-semibold tracking-wide text-[var(--scry-muted3)] uppercase">
              {t("notifications.recent")}
            </h3>
            <button
              type="button"
              className="text-xs font-medium text-[var(--scry-accent-ring)] transition hover:text-[var(--scry-accent-text)]"
              onClick={() => notificationCenter.clearDismissed()}
            >
              {t("notifications.clearAll")}
            </button>
          </div>
          <ul className="space-y-2">
            {dismissed.map((entry) => (
              <DismissedRow
                key={entry.key}
                entry={entry}
                removeLabel={t("label.remove")}
              />
            ))}
          </ul>
        </section>
      ) : null}
    </div>
  );
}

/**
 * The header's bell: a count of unseen dismissed toasts and background tasks,
 * opening a flyout from the right that leaves the page usable behind it.
 */
export function NotificationCenterButton() {
  useToastHistorySync();
  const t = useTranslate();
  const snapshot = useNotificationCenterSnapshot();
  const [open, setOpen] = React.useState(false);
  const count = notificationBadgeCount(snapshot);

  const label =
    count > 0
      ? t("notifications.titleWithCount", { count: String(count) })
      : t("notifications.title");

  return (
    <Sheet open={open} onOpenChange={setOpen} modal={false}>
      <SheetTrigger asChild>
        <Button
          id="notification-center-trigger"
          type="button"
          variant="ghost"
          className={cn(
            "relative size-10 shrink-0 rounded-[11px] border border-[var(--scry-border2)] p-0 text-[var(--scry-body)] transition hover:border-[rgba(var(--scry-accent-rgb),0.48)] hover:bg-[rgba(var(--scry-accent-rgb),0.08)] hover:text-[var(--scry-ink2)]",
            open
              ? "border-[rgba(var(--scry-accent-rgb),0.78)] bg-[rgba(var(--scry-accent-rgb),0.14)] text-[var(--scry-ink2)]"
              : null,
          )}
          aria-label={label}
          title={t("notifications.title")}
        >
          <Bell className="size-[18px]" aria-hidden />
          {count > 0 ? (
            <span
              className="absolute -top-1.5 -right-1.5 flex h-[18px] min-w-[18px] items-center justify-center rounded-full bg-[var(--scry-accent-ring)] px-1 text-[10px] leading-none font-bold text-[var(--background)] shadow-[0_0_0_2px_var(--background)]"
              aria-hidden
            >
              {count > 99 ? "99+" : count}
            </span>
          ) : null}
        </Button>
      </SheetTrigger>
      <SheetContent
        side="right"
        className="w-full gap-0 border-l border-[var(--scry-border2)] shadow-[0_18px_48px_rgba(0,0,0,0.34)] sm:w-[424px] sm:max-w-[424px]"
        data-testid="notification-center"
      >
        <SheetHeader className="border-b border-[var(--scry-border2)] pr-12">
          <SheetTitle>{t("notifications.title")}</SheetTitle>
          <SheetDescription className="sr-only">
            {t("notifications.emptyHint")}
          </SheetDescription>
        </SheetHeader>
        <NotificationCenterBody />
      </SheetContent>
    </Sheet>
  );
}
