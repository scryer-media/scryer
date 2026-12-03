import type { ReactNode } from "react";

/**
 * What the header's notification flyout lists: toasts the user dismissed or
 * that closed on their own, and progress cards the user sent to the
 * background. Kept in memory for this page load only.
 */

export type NotificationTone =
  "success" | "error" | "warning" | "info" | "neutral";

export type DismissedNotification = {
  key: string;
  tone: NotificationTone;
  title: ReactNode;
  description?: ReactNode;
  /** Epoch milliseconds when the toast left the screen. */
  at: number;
  /** False until the flyout has been opened with this entry in it. */
  seen: boolean;
};

export type BackgroundTask = {
  key: string;
  /** The task's live card, rendered inside the flyout while it is open. */
  render: () => ReactNode;
};

export type NotificationCenterSnapshot = {
  dismissed: DismissedNotification[];
  background: BackgroundTask[];
};

/** Entries kept in the dismissed list; older ones fall off the end. */
export const MAX_DISMISSED_NOTIFICATIONS = 50;
/** How long a dismissed toast counts as recent. */
export const DISMISSED_NOTIFICATION_TTL_MS = 24 * 60 * 60 * 1000;

export type NotificationCenter = ReturnType<typeof createNotificationCenter>;

export function createNotificationCenter(now: () => number = Date.now) {
  let snapshot: NotificationCenterSnapshot = { dismissed: [], background: [] };
  const listeners = new Set<() => void>();

  const publish = (next: NotificationCenterSnapshot) => {
    snapshot = next;
    for (const listener of listeners) {
      listener();
    }
  };

  const fresh = (entries: DismissedNotification[]) => {
    const cutoff = now() - DISMISSED_NOTIFICATION_TTL_MS;
    return entries.filter((entry) => entry.at >= cutoff);
  };

  return {
    subscribe(listener: () => void): () => void {
      listeners.add(listener);
      return () => {
        listeners.delete(listener);
      };
    },

    getSnapshot(): NotificationCenterSnapshot {
      return snapshot;
    },

    /**
     * Records a toast that left the screen. A toast id seen again replaces
     * its earlier entry, so a toast updated in place is listed once.
     */
    recordDismissed(entry: {
      id: string | number;
      tone: NotificationTone;
      title: ReactNode;
      description?: ReactNode;
    }) {
      const key = String(entry.id);
      const next: DismissedNotification = {
        key,
        tone: entry.tone,
        title: entry.title,
        description: entry.description,
        at: now(),
        seen: false,
      };
      const rest = snapshot.dismissed.filter(
        (existing) => existing.key !== key,
      );
      publish({
        ...snapshot,
        dismissed: fresh([next, ...rest]).slice(0, MAX_DISMISSED_NOTIFICATIONS),
      });
    },

    removeDismissed(key: string) {
      if (!snapshot.dismissed.some((entry) => entry.key === key)) {
        return;
      }
      publish({
        ...snapshot,
        dismissed: snapshot.dismissed.filter((entry) => entry.key !== key),
      });
    },

    clearDismissed() {
      if (snapshot.dismissed.length === 0) {
        return;
      }
      publish({ ...snapshot, dismissed: [] });
    },

    /** Marks every listed entry seen and drops the ones no longer recent. */
    markAllSeen() {
      const kept = fresh(snapshot.dismissed);
      if (
        kept.length === snapshot.dismissed.length &&
        kept.every((entry) => entry.seen)
      ) {
        return;
      }
      publish({
        ...snapshot,
        dismissed: kept.map((entry) =>
          entry.seen ? entry : { ...entry, seen: true },
        ),
      });
    },

    /** Adds a background task, or replaces the one with the same key. */
    putBackground(task: BackgroundTask) {
      const index = snapshot.background.findIndex(
        (existing) => existing.key === task.key,
      );
      const background =
        index === -1
          ? [...snapshot.background, task]
          : snapshot.background.map((existing, at) =>
              at === index ? task : existing,
            );
      publish({ ...snapshot, background });
    },

    removeBackground(key: string) {
      if (!snapshot.background.some((task) => task.key === key)) {
        return;
      }
      publish({
        ...snapshot,
        background: snapshot.background.filter((task) => task.key !== key),
      });
    },
  };
}

/** The badge count: unseen dismissed toasts plus every background task. */
export function notificationBadgeCount(
  snapshot: NotificationCenterSnapshot,
): number {
  return (
    snapshot.dismissed.filter((entry) => !entry.seen).length +
    snapshot.background.length
  );
}

/** The app-wide instance the toast wrapper and the header share. */
export const notificationCenter = createNotificationCenter();
