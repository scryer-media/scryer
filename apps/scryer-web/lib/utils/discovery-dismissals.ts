// The titles this page hides because its user is not interested in them.
//
// The server leaves dismissed titles out of everything it sends, so this only
// covers cards already on the page: a card goes at once, comes back when the
// server refuses or the user undoes it, and the next load fills the gap.

import type { DiscoverySectionKind } from "../types/discovery.ts";
import { FROM_YOUR_WATCHLIST_SECTION_TYPE } from "./discovery-sections.ts";

/** The most titles one call may name. */
export const DISCOVERY_DISMISSAL_BATCH_SIZE = 200;

/** Where the page kept its list before the server did. */
export const LEGACY_HIDDEN_ITEMS_STORAGE_KEY =
  "scryer.discovery.hiddenItems.v1";

export type DiscoveryDismissalCalls = {
  dismiss: (targetKeys: string[], skipUnknown: boolean) => Promise<void>;
  restore: (targetKeys: string[]) => Promise<void>;
  restoreAll: () => Promise<void>;
};

type StringStorage = Pick<Storage, "getItem" | "removeItem">;

const NOTHING_HIDDEN: ReadonlySet<string> = new Set();

function normalizedKey(targetKey: string): string {
  return targetKey.trim().toLowerCase();
}

/** The notice that says a title was hidden, one per title. */
export function discoveryDismissedToastId(targetKey: string): string {
  return `discovery-dismissed:${normalizedKey(targetKey)}`;
}

/** Whether `hidden` holds the title with this target key. */
export function discoveryTitleIsHidden(
  hidden: ReadonlySet<string>,
  targetKey: string,
): boolean {
  return hidden.size > 0 && hidden.has(normalizedKey(targetKey));
}

/**
 * The target keys in the old browser list, whose entries read
 * `targetKind:targetKey`; empty when there is no list or it cannot be read.
 */
export function legacyHiddenTargetKeys(raw: string | null): string[] {
  if (!raw) return [];
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return [];
  }
  if (!Array.isArray(parsed)) return [];
  const keys = new Set<string>();
  for (const entry of parsed) {
    if (typeof entry !== "string") continue;
    const separator = entry.indexOf(":");
    const key = separator < 0 ? "" : normalizedKey(entry.slice(separator + 1));
    if (key) keys.add(key);
  }
  return [...keys];
}

export class DiscoveryDismissals {
  #calls: DiscoveryDismissalCalls;
  #hidden: ReadonlySet<string> = NOTHING_HIDDEN;
  #listeners = new Set<() => void>();
  // One request at a time, in the order asked, so an undo never overtakes the
  // dismissal it takes back.
  #queue: Promise<void> = Promise.resolve();
  // The newest change asked for each title. A failed request puts a title back
  // only when nothing newer was asked for it.
  #latest = new Map<string, number>();
  #sequence = 0;

  constructor(calls: DiscoveryDismissalCalls) {
    this.#calls = calls;
  }

  subscribe = (listener: () => void): (() => void) => {
    this.#listeners.add(listener);
    return () => {
      this.#listeners.delete(listener);
    };
  };

  /** Lower-case target keys of the titles hidden on this page. */
  hidden = (): ReadonlySet<string> => this.#hidden;

  /** Resolves once every change asked for so far was answered. */
  settled(): Promise<void> {
    return this.#queue;
  }

  dismiss(targetKey: string): Promise<void> {
    return this.#change([targetKey], true, (keys) =>
      this.#calls.dismiss(keys, false),
    );
  }

  restore(targetKey: string): Promise<void> {
    return this.#change([targetKey], false, (keys) =>
      this.#calls.restore(keys),
    );
  }

  restoreAll(): Promise<void> {
    return this.#change([...this.#hidden], false, () =>
      this.#calls.restoreAll(),
    );
  }

  /**
   * Hands the old browser list to the server, once. Titles the server does not
   * know are skipped. The list stays when any part of it failed, so the next
   * visit tries again.
   */
  async importLegacyList(storage: StringStorage): Promise<void> {
    const keys = legacyHiddenTargetKeys(
      storage.getItem(LEGACY_HIDDEN_ITEMS_STORAGE_KEY),
    );
    const batches: Promise<void>[] = [];
    for (
      let start = 0;
      start < keys.length;
      start += DISCOVERY_DISMISSAL_BATCH_SIZE
    ) {
      batches.push(
        this.#change(
          keys.slice(start, start + DISCOVERY_DISMISSAL_BATCH_SIZE),
          true,
          (batch) => this.#calls.dismiss(batch, true),
        ),
      );
    }
    const results = await Promise.allSettled(batches);
    const failed = results.find((result) => result.status === "rejected");
    if (failed) throw failed.reason;
    storage.removeItem(LEGACY_HIDDEN_ITEMS_STORAGE_KEY);
  }

  #change(
    targetKeys: string[],
    hide: boolean,
    send: (keys: string[]) => Promise<void>,
  ): Promise<void> {
    const keys = targetKeys.map(normalizedKey);
    const sequence = ++this.#sequence;
    for (const key of keys) this.#latest.set(key, sequence);
    this.#show(keys, hide);
    const request = this.#queue.then(() => send(keys));
    this.#queue = request.then(
      () => undefined,
      () => {
        this.#show(
          keys.filter((key) => this.#latest.get(key) === sequence),
          !hide,
        );
      },
    );
    // Settles after the page was put right.
    return this.#queue.then(() => request);
  }

  #show(keys: string[], hide: boolean) {
    const next = new Set(this.#hidden);
    for (const key of keys) {
      if (hide) next.add(key);
      else next.delete(key);
    }
    if (
      next.size === this.#hidden.size &&
      [...next].every((key) => this.#hidden.has(key))
    ) {
      return;
    }
    this.#hidden = next;
    for (const listener of this.#listeners) listener();
  }
}

type SectionWithItems = {
  kind: DiscoverySectionKind | null;
  items: readonly { targetKey: string }[];
};

/**
 * The sections without the hidden titles, and without a section that has
 * nothing left. The watchlist rail keeps its titles: the user put them there.
 */
export function sectionsWithoutHiddenTitles<T extends SectionWithItems>(
  sections: T[],
  hidden: ReadonlySet<string>,
): T[] {
  if (hidden.size === 0) return sections;
  return sections
    .map((section) =>
      discoverySectionKeepsHiddenTitles(section)
        ? section
        : {
            ...section,
            items: section.items.filter(
              (item) => !discoveryTitleIsHidden(hidden, item.targetKey),
            ),
          },
    )
    .filter((section) => section.items.length > 0);
}

/** Whether a section shows titles the user said they are not interested in. */
export function discoverySectionKeepsHiddenTitles(section: {
  kind: DiscoverySectionKind | null;
}): boolean {
  return section.kind === FROM_YOUR_WATCHLIST_SECTION_TYPE;
}

/**
 * The card that takes over the featured place when its title was dismissed:
 * the first one the viewer could add, in page order.
 */
export function nextFeaturedCard<T extends { ownedInInput: boolean }>(
  sections: readonly { items: readonly T[] }[],
  eligible: (item: T) => boolean,
): T | null {
  for (const section of sections) {
    const card = section.items.find(
      (item) => !item.ownedInInput && eligible(item),
    );
    if (card) return card;
  }
  return null;
}
