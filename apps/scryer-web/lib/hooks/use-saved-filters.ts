import * as React from "react";
import { useClient, type Client } from "urql";
import {
  createMySavedFilterMutation,
  deleteMySavedFilterMutation,
  setMyDefaultSavedFilterMutation,
  updateMySavedFilterMutation,
} from "@/lib/graphql/mutations";
import { mySavedFiltersQuery } from "@/lib/graphql/queries";
import { AUTH_SESSION_CHANGED_EVENT } from "@/lib/hooks/use-auth";
import type { Facet } from "@/lib/types";
import type { SavedFilterRecord, SavedFilterScope } from "@/lib/types/settings";

export const SAVED_FILTER_SCOPES: readonly SavedFilterScope[] = [
  "MOVIES",
  "SERIES",
  "ANIME",
  "DISCOVER",
  "WANTED",
  "CALENDAR",
  "HISTORY",
];

export function savedFilterScopeForFacet(facet: Facet): SavedFilterScope {
  return facet === "MOVIE" ? "MOVIES" : facet === "ANIME" ? "ANIME" : "SERIES";
}

type ScopeState = {
  status: "idle" | "loading" | "loaded" | "error";
  items: SavedFilterRecord[];
  error: unknown;
};

const IDLE: ScopeState = { status: "idle", items: [], error: null };

/**
 * The signed-in user's saved filters, shared by every catalog panel and the
 * profile page so each scope loads once per session. Cleared when the session
 * changes, so one user never sees another's.
 */
const states = new Map<SavedFilterScope, ScopeState>();
const inFlight = new Map<SavedFilterScope, Promise<void>>();
const activeIds = new Map<SavedFilterScope, string | null>();
const openedScopes = new Set<SavedFilterScope>();
const listeners = new Set<() => void>();
let snapshotVersion = 0;
let sessionGeneration = 0;
let sessionListenerInstalled = false;

const ACTIVE_STORAGE_PREFIX = "scryer:catalog-saved-filter:v1:";

function emit() {
  snapshotVersion += 1;
  for (const listener of listeners) listener();
}

function installSessionListener() {
  if (sessionListenerInstalled || typeof window === "undefined") return;
  sessionListenerInstalled = true;
  window.addEventListener(AUTH_SESSION_CHANGED_EVENT, () => {
    sessionGeneration += 1;
    states.clear();
    inFlight.clear();
    activeIds.clear();
    openedScopes.clear();
    emit();
  });
}

function subscribe(listener: () => void) {
  installSessionListener();
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

function scopeState(scope: SavedFilterScope): ScopeState {
  return states.get(scope) ?? IDLE;
}

function byName(left: SavedFilterRecord, right: SavedFilterRecord) {
  return left.name.localeCompare(right.name, undefined, {
    sensitivity: "base",
  });
}

function setItems(scope: SavedFilterScope, items: SavedFilterRecord[]) {
  states.set(scope, {
    status: "loaded",
    items: [...items].sort(byName),
    error: null,
  });
  emit();
}

function upsertItem(record: SavedFilterRecord) {
  const current = scopeState(record.scope).items;
  const others = current.filter((item) => item.id !== record.id);
  setItems(
    record.scope,
    record.isDefault
      ? [...others.map((item) => ({ ...item, isDefault: false })), record]
      : [...others, record],
  );
}

/** Loads one scope unless it is loaded or loading; `force` reloads it. */
export function loadSavedFilters(
  client: Client,
  scope: SavedFilterScope,
  force = false,
): Promise<void> {
  const current = scopeState(scope);
  if (!force && current.status === "loaded") return Promise.resolve();
  const pending = inFlight.get(scope);
  if (pending) return pending;
  const generation = sessionGeneration;
  states.set(scope, { ...current, status: "loading" });
  emit();
  const request = client
    .query<{ mySavedFilters?: SavedFilterRecord[] }>(
      mySavedFiltersQuery,
      { scope },
      { requestPolicy: "network-only" },
    )
    .toPromise()
    .then((result) => {
      if (generation !== sessionGeneration) return;
      if (result.error || !result.data?.mySavedFilters) {
        states.set(scope, {
          status: "error",
          items: current.items,
          error: result.error ?? null,
        });
        emit();
        return;
      }
      setItems(scope, result.data.mySavedFilters);
    })
    .catch((error: unknown) => {
      if (generation !== sessionGeneration) return;
      states.set(scope, { status: "error", items: current.items, error });
      emit();
    })
    .finally(() => {
      if (inFlight.get(scope) === request) inFlight.delete(scope);
    });
  inFlight.set(scope, request);
  return request;
}

function readStoredActiveId(scope: SavedFilterScope): string | null {
  try {
    return typeof window === "undefined"
      ? null
      : window.localStorage.getItem(ACTIVE_STORAGE_PREFIX + scope);
  } catch {
    return null;
  }
}

function activeIdFor(scope: SavedFilterScope): string | null {
  if (!activeIds.has(scope)) activeIds.set(scope, readStoredActiveId(scope));
  return activeIds.get(scope) ?? null;
}

/** Marks which saved filter the catalog shows; null when none is applied. */
export function setActiveSavedFilterId(
  scope: SavedFilterScope,
  id: string | null,
) {
  if (activeIdFor(scope) === id) return;
  activeIds.set(scope, id);
  try {
    if (typeof window !== "undefined") {
      if (id) window.localStorage.setItem(ACTIVE_STORAGE_PREFIX + scope, id);
      else window.localStorage.removeItem(ACTIVE_STORAGE_PREFIX + scope);
    }
  } catch {
    // The marker is a convenience; the filters themselves are unaffected.
  }
  emit();
}

/**
 * True the first time a catalog opens in this page session, so its default
 * applies once rather than on every return to the catalog.
 */
export function claimCatalogOpen(scope: SavedFilterScope): boolean {
  if (openedScopes.has(scope)) return false;
  openedScopes.add(scope);
  return true;
}

export type SavedFilterResult =
  | { ok: true; record: SavedFilterRecord | null }
  | { ok: false; error: unknown };

async function run<T>(
  client: Client,
  document: string,
  variables: Record<string, unknown>,
  read: (data: T) => SavedFilterRecord | SavedFilterRecord[] | boolean | null,
): Promise<
  | { ok: true; value: SavedFilterRecord | SavedFilterRecord[] | boolean }
  | { ok: false; error: unknown }
> {
  try {
    const result = await client.mutation<T>(document, variables).toPromise();
    const value = result.data ? read(result.data) : null;
    if (result.error || value === null || value === undefined) {
      return { ok: false, error: result.error ?? null };
    }
    return { ok: true, value };
  } catch (error) {
    return { ok: false, error };
  }
}

export type SavedFilterDraftInput = {
  scope: SavedFilterScope;
  name: string;
  conditions: Record<string, unknown>;
  view: Record<string, unknown> | null;
  isDefault: boolean;
};

export async function createSavedFilter(
  client: Client,
  input: SavedFilterDraftInput,
): Promise<SavedFilterResult> {
  const result = await run<{ createMySavedFilter?: SavedFilterRecord }>(
    client,
    createMySavedFilterMutation,
    { input },
    (data) => data.createMySavedFilter ?? null,
  );
  if (!result.ok) return result;
  const record = result.value as SavedFilterRecord;
  upsertItem(record);
  return { ok: true, record };
}

export async function updateSavedFilter(
  client: Client,
  input: {
    id: string;
    name?: string;
    conditions?: Record<string, unknown>;
    view?: Record<string, unknown> | null;
  },
): Promise<SavedFilterResult> {
  const result = await run<{ updateMySavedFilter?: SavedFilterRecord }>(
    client,
    updateMySavedFilterMutation,
    { input },
    (data) => data.updateMySavedFilter ?? null,
  );
  if (!result.ok) return result;
  const record = result.value as SavedFilterRecord;
  upsertItem(record);
  return { ok: true, record };
}

export async function deleteSavedFilter(
  client: Client,
  record: SavedFilterRecord,
): Promise<SavedFilterResult> {
  const result = await run<{ deleteMySavedFilter?: boolean }>(
    client,
    deleteMySavedFilterMutation,
    { id: record.id },
    (data) => data.deleteMySavedFilter ?? null,
  );
  if (!result.ok) return result;
  setItems(
    record.scope,
    scopeState(record.scope).items.filter((item) => item.id !== record.id),
  );
  if (activeIdFor(record.scope) === record.id) {
    setActiveSavedFilterId(record.scope, null);
  }
  return { ok: true, record: null };
}

/** Makes one filter the scope's default, or clears it when `id` is null. */
export async function setDefaultSavedFilter(
  client: Client,
  scope: SavedFilterScope,
  id: string | null,
): Promise<SavedFilterResult> {
  const result = await run<{ setMyDefaultSavedFilter?: SavedFilterRecord[] }>(
    client,
    setMyDefaultSavedFilterMutation,
    { input: { scope, id } },
    (data) => data.setMyDefaultSavedFilter ?? null,
  );
  if (!result.ok) return result;
  setItems(scope, result.value as SavedFilterRecord[]);
  return { ok: true, record: null };
}

export type SavedFiltersSnapshot = {
  status: ScopeState["status"];
  items: SavedFilterRecord[];
  error: unknown;
  activeId: string | null;
};

/** One scope's saved filters, loaded on first use. */
export function useSavedFilters(scope: SavedFilterScope): SavedFiltersSnapshot {
  const client = useClient();
  React.useSyncExternalStore(
    subscribe,
    () => snapshotVersion,
    () => 0,
  );
  React.useEffect(() => {
    void loadSavedFilters(client, scope);
  }, [client, scope]);
  const state = scopeState(scope);
  return {
    status: state.status,
    items: state.items,
    error: state.error,
    activeId: activeIdFor(scope),
  };
}

/** The saved filters of the given scopes, for the profile page. */
export function useSavedFiltersByScope(
  scopes: readonly SavedFilterScope[],
): Array<SavedFiltersSnapshot & { scope: SavedFilterScope }> {
  const client = useClient();
  React.useSyncExternalStore(
    subscribe,
    () => snapshotVersion,
    () => 0,
  );
  const scopeKey = scopes.join(",");
  React.useEffect(() => {
    for (const scope of scopeKey.split(",")) {
      if (scope) void loadSavedFilters(client, scope as SavedFilterScope);
    }
  }, [client, scopeKey]);
  return scopes.map((scope) => {
    const state = scopeState(scope);
    return {
      scope,
      status: state.status,
      items: state.items,
      error: state.error,
      activeId: activeIdFor(scope),
    };
  });
}
