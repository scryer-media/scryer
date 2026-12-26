import type { ReactNode } from "react";

/**
 * What the header's notification flyout lists: toasts the user dismissed or
 * that closed on their own, and progress cards the user sent to the
 * background.
 *
 * Dismissed toasts mirror the server's per-user history (the newest 100, kept
 * in server memory), so they survive a reload and show on every device the
 * user signs in from. Changes apply here at once and go to the server through
 * the attached remote; each list the server sends replaces the local one.
 * Background tasks are live cards on this page and stay local.
 */

export type NotificationTone =
  "success" | "error" | "warning" | "info" | "neutral";

/** The catalog title a toast was about, listed as the same poster card. */
export type NotificationTitleCard = {
  name: string;
  year?: number;
  posterUrl?: string;
  /** The release the toast reported, in full. */
  releaseName?: string;
  /** App path of the title's page. */
  titlePath?: string;
  /** App path of the activity row the toast reported. */
  activityPath?: string;
};

export type DismissedNotification = {
  key: string;
  tone: NotificationTone;
  title: string;
  description?: string;
  card?: NotificationTitleCard;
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

/** Where changes to the dismissed list are sent: the server, once signed in. */
export type NotificationCenterRemote = {
  record: (entry: {
    key: string;
    tone: NotificationTone;
    title: string;
    description?: string;
    card?: NotificationTitleCard;
  }) => void;
  markSeen: (keys: string[]) => void;
  remove: (key: string) => void;
  clear: () => void;
};

/** Entries kept in the dismissed list, matching the server's ring. */
export const MAX_DISMISSED_NOTIFICATIONS = 100;

export type NotificationCenter = ReturnType<typeof createNotificationCenter>;

export function createNotificationCenter(now: () => number = Date.now) {
  let snapshot: NotificationCenterSnapshot = { dismissed: [], background: [] };
  let remote: NotificationCenterRemote | null = null;
  // The signed-in account the snapshot belongs to; undefined until the first
  // sign-in or sign-out this page sees.
  let account: string | null | undefined;
  const listeners = new Set<() => void>();

  const publish = (next: NotificationCenterSnapshot) => {
    snapshot = next;
    for (const listener of listeners) {
      listener();
    }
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

    /** Sends later changes to the server; returns the detach function. */
    attachRemote(next: NotificationCenterRemote): () => void {
      remote = next;
      return () => {
        if (remote === next) {
          remote = null;
        }
      };
    },

    /**
     * Records who is signed in. When the account changes, including a sign
     * out, the previous account's entries and tasks are dropped at once
     * instead of waiting for the next account's history from the server.
     */
    adoptAccount(next: string | null) {
      const previous = account;
      account = next;
      if (previous === undefined || previous === next) {
        return;
      }
      if (snapshot.dismissed.length === 0 && snapshot.background.length === 0) {
        return;
      }
      publish({ dismissed: [], background: [] });
    },

    /** Replaces the dismissed list with the one the server holds. */
    applyServerHistory(entries: DismissedNotification[]) {
      publish({
        ...snapshot,
        dismissed: entries.slice(0, MAX_DISMISSED_NOTIFICATIONS),
      });
    },

    /**
     * Records a toast that left the screen. A key seen again replaces its
     * earlier entry, so a toast updated in place is listed once.
     */
    recordDismissed(entry: {
      key: string;
      tone: NotificationTone;
      title: string;
      description?: string;
      card?: NotificationTitleCard;
    }) {
      const title = entry.title.trim();
      if (title === "") {
        return;
      }
      const description = entry.description?.trim() || undefined;
      const next: DismissedNotification = {
        key: entry.key,
        tone: entry.tone,
        title,
        description,
        card: entry.card,
        at: now(),
        seen: false,
      };
      const rest = snapshot.dismissed.filter(
        (existing) => existing.key !== entry.key,
      );
      publish({
        ...snapshot,
        dismissed: [next, ...rest].slice(0, MAX_DISMISSED_NOTIFICATIONS),
      });
      remote?.record({
        key: entry.key,
        tone: entry.tone,
        title,
        description,
        card: entry.card,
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
      remote?.remove(key);
    },

    clearDismissed() {
      if (snapshot.dismissed.length === 0) {
        return;
      }
      publish({ ...snapshot, dismissed: [] });
      remote?.clear();
    },

    /** Marks every listed entry seen. */
    markAllSeen() {
      const unseen = snapshot.dismissed
        .filter((entry) => !entry.seen)
        .map((entry) => entry.key);
      if (unseen.length === 0) {
        return;
      }
      publish({
        ...snapshot,
        dismissed: snapshot.dismissed.map((entry) =>
          entry.seen ? entry : { ...entry, seen: true },
        ),
      });
      remote?.markSeen(unseen);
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

type ServerToastTone = "SUCCESS" | "ERROR" | "WARNING" | "INFO" | "NEUTRAL";

export type ServerToastHistoryEntry = {
  key: string;
  tone: ServerToastTone;
  title: string;
  description?: string | null;
  card?: {
    name: string;
    year?: number | null;
    posterUrl?: string | null;
    releaseName?: string | null;
    titlePath?: string | null;
    activityPath?: string | null;
  } | null;
  dismissedAt: string;
  seen: boolean;
};

const SERVER_TONES: Record<NotificationTone, ServerToastTone> = {
  success: "SUCCESS",
  error: "ERROR",
  warning: "WARNING",
  info: "INFO",
  neutral: "NEUTRAL",
};

const TONES_FROM_SERVER: Record<ServerToastTone, NotificationTone> = {
  SUCCESS: "success",
  ERROR: "error",
  WARNING: "warning",
  INFO: "info",
  NEUTRAL: "neutral",
};

export function toServerTone(tone: NotificationTone): ServerToastTone {
  return SERVER_TONES[tone];
}

/** A server tone as the flyout shows it; a tone this client does not know reads as neutral. */
export function fromServerTone(tone: string): NotificationTone {
  return Object.hasOwn(TONES_FROM_SERVER, tone)
    ? TONES_FROM_SERVER[tone as ServerToastTone]
    : "neutral";
}

/** The server's entries as the flyout lists them; unknown tones read as neutral. */
export function fromServerHistory(
  entries: ServerToastHistoryEntry[],
): DismissedNotification[] {
  return entries.map((entry) => {
    const at = Date.parse(entry.dismissedAt);
    return {
      key: entry.key,
      tone: fromServerTone(entry.tone),
      title: entry.title,
      description: entry.description ?? undefined,
      card: entry.card
        ? {
            name: entry.card.name,
            year: entry.card.year ?? undefined,
            posterUrl: entry.card.posterUrl ?? undefined,
            releaseName: entry.card.releaseName ?? undefined,
            titlePath: entry.card.titlePath ?? undefined,
            activityPath: entry.card.activityPath ?? undefined,
          }
        : undefined,
      at: Number.isNaN(at) ? 0 : at,
      seen: entry.seen,
    };
  });
}

/** The app-wide instance the toast wrapper and the header share. */
export const notificationCenter = createNotificationCenter();

/**
 * A path inside this app, safe to hand to the router: never another origin.
 * The server keeps only such paths; this guards the render as well.
 */
export function appPath(path: string | undefined): string | undefined {
  if (
    !path ||
    !path.startsWith("/") ||
    path.startsWith("//") ||
    path.startsWith("/\\")
  ) {
    return undefined;
  }
  return path;
}
