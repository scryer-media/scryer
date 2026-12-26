import * as React from "react";
import {
  Bell,
  CircleCheckIcon,
  InfoIcon,
  OctagonXIcon,
  TriangleAlertIcon,
  X,
} from "lucide-react";

import { createPortal } from "react-dom";
import { useNavigate } from "react-router";
import { useClient } from "urql";

import { TitleToastCard } from "@/components/root/catalog-add-toast";

import { useRequester } from "@/lib/context/requester-context";
import { useTours } from "@/lib/context/tours-context";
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
  appPath,
  fromServerHistory,
  notificationBadgeCount,
  notificationCenter,
  toServerTone,
  type DismissedNotification,
  type NotificationCenterSnapshot,
  type NotificationTone,
  type ServerToastHistoryEntry,
} from "@/lib/notification-center";
import { cn } from "@/lib/utils";

// The same colours the toaster gives each kind of toast.
const TONE_STYLE: Record<
  NotificationTone,
  { Icon: typeof Bell; text: string; border: string }
> = {
  success: {
    Icon: CircleCheckIcon,
    text: "text-[var(--scry-success-text)]",
    border: "!border-[var(--scry-success-border)]",
  },
  error: {
    Icon: OctagonXIcon,
    text: "text-[var(--scry-danger-text)]",
    border: "!border-[var(--scry-danger-border)]",
  },
  warning: {
    Icon: TriangleAlertIcon,
    text: "text-[var(--scry-warning-text)]",
    border: "!border-[var(--scry-warning-border)]",
  },
  info: {
    Icon: InfoIcon,
    text: "text-[var(--scry-info-text)]",
    border: "!border-[var(--scry-info-border)]",
  },
  neutral: {
    Icon: Bell,
    text: "text-[var(--popover-foreground)]",
    border: "!border-[var(--scry-border2)]",
  },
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
            card: entry.card
              ? {
                  name: entry.card.name,
                  year: entry.card.year ?? null,
                  posterUrl: entry.card.posterUrl ?? null,
                  releaseName: entry.card.releaseName ?? null,
                  titlePath: entry.card.titlePath ?? null,
                  activityPath: entry.card.activityPath ?? null,
                }
              : null,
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

function EntryTime({ at }: { at: number }) {
  return (
    <time
      className="mt-1 block text-[11px] text-[var(--scry-muted3)]"
      dateTime={new Date(at).toISOString()}
    >
      {formatClock(at)}
    </time>
  );
}

function DismissedRow({
  entry,
  onNavigate,
}: {
  entry: DismissedNotification;
  onNavigate: (path: string) => void;
}) {
  const t = useTranslate();
  const { requestOnly } = useRequester();
  const remove = () => notificationCenter.removeDismissed(entry.key);
  const card = entry.card;

  if (card) {
    // A request-only viewer can open neither page.
    const titlePath = requestOnly ? null : appPath(card.titlePath);
    const activityPath = requestOnly ? null : appPath(card.activityPath);
    return (
      <li>
        <TitleToastCard
          flat
          titleName={card.name}
          year={card.year}
          posterUrl={card.posterUrl}
          headline={entry.title}
          note={entry.description}
          releaseName={card.releaseName}
          posterEmptyLabel={t("label.noArt")}
          viewLabel={t("toast.viewInCatalog")}
          dismissLabel={t("label.remove")}
          onDismiss={remove}
          onView={titlePath ? () => onNavigate(titlePath) : undefined}
          viewActivityLabel={t("toast.viewInActivity")}
          onViewActivity={
            activityPath ? () => onNavigate(activityPath) : undefined
          }
          meta={<EntryTime at={entry.at} />}
        />
      </li>
    );
  }

  const { Icon, text, border } = TONE_STYLE[entry.tone];
  return (
    <li
      className={cn(
        "flex items-start gap-2 rounded-[12px] border bg-[var(--background)] p-4 text-[13px]",
        border,
        text,
      )}
    >
      <Icon className="mt-0.5 size-4 shrink-0" aria-hidden />
      <div className="min-w-0 flex-1">
        <div className="font-medium break-words">{entry.title}</div>
        {entry.description ? (
          <div className="mt-0.5 break-words whitespace-pre-line opacity-90">
            {entry.description}
          </div>
        ) : null}
        <EntryTime at={entry.at} />
      </div>
      <Button
        type="button"
        variant="ghost"
        size="icon-xs"
        aria-label={t("label.remove")}
        title={t("label.remove")}
        onClick={remove}
      >
        <X aria-hidden="true" />
      </Button>
    </li>
  );
}

/**
 * The flyout's contents, mounted only while it is open, so background cards
 * render and listen only then.
 */
function NotificationCenterBody({
  onNavigate,
}: {
  onNavigate: (path: string) => void;
}) {
  const snapshot = useNotificationCenterSnapshot();

  // Everything listed while the flyout is open has been seen.
  React.useEffect(() => {
    notificationCenter.markAllSeen();
  }, [snapshot.dismissed]);

  return <NotificationList {...snapshot} onNavigate={onNavigate} />;
}

function NotificationList({
  dismissed,
  background,
  onNavigate,
}: NotificationCenterSnapshot & { onNavigate: (path: string) => void }) {
  const t = useTranslate();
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
                onNavigate={onNavigate}
              />
            ))}
          </ul>
        </section>
      ) : null}
    </div>
  );
}

const FLYOUT_CLASS =
  "w-full gap-0 border-l border-[var(--scry-border2)] shadow-[0_18px_48px_rgba(0,0,0,0.34)] sm:w-[424px] sm:max-w-[424px]";
const FLYOUT_HEADER_CLASS = "border-b border-[var(--scry-border2)] pr-12";

/**
 * The flyout as a tour shows it: sliding in with one sample message, which is
 * never recorded. It is a picture of the flyout, not a dialog, so it takes
 * neither clicks nor the focus from the tour.
 */
function NotificationCenterPreview() {
  const t = useTranslate();
  const [openedAt] = React.useState(() => Date.now());
  return createPortal(
    <div
      id="notification-center-preview"
      inert
      className={cn(
        "bg-background animate-in slide-in-from-right fixed inset-y-0 right-0 z-50 flex h-full flex-col duration-300 ease-out motion-reduce:animate-none",
        FLYOUT_CLASS,
      )}
    >
      <SheetHeader className={FLYOUT_HEADER_CLASS}>
        <h2 className="text-foreground font-semibold">
          {t("notifications.title")}
        </h2>
      </SheetHeader>
      <NotificationList
        dismissed={[
          {
            key: "tour-sample",
            tone: "success",
            title: t("tours.sampleNotification.title"),
            description: t("tours.sampleNotification.body"),
            at: openedAt,
            seen: true,
          },
        ]}
        background={[]}
        onNavigate={() => undefined}
      />
    </div>,
    document.body,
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
  const navigate = useNavigate();
  const count = notificationBadgeCount(snapshot);
  const isPreviewed = useTours().shownPanel === "notifications";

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
        className={FLYOUT_CLASS}
        data-testid="notification-center"
      >
        <SheetHeader className={FLYOUT_HEADER_CLASS}>
          <SheetTitle>{t("notifications.title")}</SheetTitle>
          <SheetDescription className="sr-only">
            {t("notifications.emptyHint")}
          </SheetDescription>
        </SheetHeader>
        <NotificationCenterBody
          onNavigate={(path) => {
            setOpen(false);
            void navigate(path);
          }}
        />
      </SheetContent>
      {isPreviewed ? <NotificationCenterPreview /> : null}
    </Sheet>
  );
}
