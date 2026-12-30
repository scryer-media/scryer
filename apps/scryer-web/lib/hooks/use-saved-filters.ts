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
  "MOVIE_FILES",
  "SERIES_FILES",
  "ANIME_FILES",
];

export function savedFilterScopeForFacet(facet: Facet): SavedFilterScope {
  return facet === "MOVIE" ? "MOVIES" : facet === "ANIME" ? "ANIME" : "SERIES";
}

/** The Files page of a facet, which keeps its own filters and default. */
export function savedFilterFilesScopeForFacet(facet: Facet): SavedFilterScope {
  switch (facet) {
    case "MOVIE":
      return "MOVIE_FILES";
    case "SERIES":
      return "SERIES_FILES";
    case "ANIME":
      return "ANIME_FILES";
  }
}

/** The label key naming the page a filter was saved on. */
export function savedFilterScopeLabelKey(scope: SavedFilterScope): string {
  switch (scope) {
    case "MOVIES":
      return "nav.movies";
    case "SERIES":
      return "nav.series";
    case "ANIME":
      return "nav.anime";
    case "DISCOVER":
      return "nav.discovery";
    case "WANTED":
      return "nav.wanted";
    case "CALENDAR":
      return "nav.calendar";
    case "HISTORY":
      return "history.title";
    case "MOVIE_FILES":
      return "savedFilters.pageMovieFiles";
    case "SERIES_FILES":
      return "savedFilters.pageSeriesFiles";
    case "ANIME_FILES":
      return "savedFilters.pageAnimeFiles";
  }
}

type StoreState = {
  status: "idle" | "loading" | "loaded" | "error";
  items: SavedFilterRecord[];
  error: unknown;
};

const IDLE: StoreState = { status: "idle", items: [], error: null };

/**
 * The signed-in user's saved filters, shared by every page and the profile
 * page: every filter applies on every page, so they load once per session.
 * Cleared when the session changes, so one user never sees another's.
 */
let store: StoreState = IDLE;
let inFlight: Promise<void> | null = null;
const activeIds = new Map<SavedFilterScope, string | null>();
const openedScopes = new Set<SavedFilterScope>();
const listeners = new Set<() => void>();
let sessionGeneration = 0;
let sessionListenerInstalled = false;

const ACTIVE_STORAGE_PREFIX = "scryer:catalog-saved-filter:v1:";

function emit() {
  for (const listener of listeners) listener();
}

function installSessionListener() {
  if (sessionListenerInstalled || typeof window === "undefined") return;
  sessionListenerInstalled = true;
  window.addEventListener(AUTH_SESSION_CHANGED_EVENT, () => {
    sessionGeneration += 1;
    store = IDLE;
    inFlight = null;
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

function byName(left: SavedFilterRecord, right: SavedFilterRecord) {
  return left.name.localeCompare(right.name, undefined, {
    sensitivity: "base",
  });
}

function setItems(items: SavedFilterRecord[]) {
  store = { status: "loaded", items: [...items].sort(byName), error: null };
  emit();
}

/** Whether a filter is the one `scope` opens with. */
export function isSavedFilterDefaultFor(
  record: SavedFilterRecord,
  scope: SavedFilterScope,
): boolean {
  return record.defaultFor.includes(scope);
}

/**
 * Puts a filter the server returned in place. A page has one default, so the
 * pages it opens are no longer any other filter's.
 */
function upsertItem(record: SavedFilterRecord) {
  const others = store.items
    .filter((item) => item.id !== record.id)
    .map((item) =>
      item.defaultFor.some((scope) => record.defaultFor.includes(scope))
        ? {
            ...item,
            defaultFor: item.defaultFor.filter(
              (scope) => !record.defaultFor.includes(scope),
            ),
          }
        : item,
    );
  setItems([...others, record]);
}

/** Loads every saved filter unless loaded or loading; `force` reloads. */
export function loadSavedFilters(client: Client, force = false): Promise<void> {
  const current = store;
  if (!force && current.status === "loaded") return Promise.resolve();
  if (inFlight) return inFlight;
  const generation = sessionGeneration;
  store = { ...current, status: "loading" };
  emit();
  const request: Promise<void> = client
    .query<{ mySavedFilters?: SavedFilterRecord[] }>(
      mySavedFiltersQuery,
      {},
      { requestPolicy: "network-only" },
    )
    .toPromise()
    .then((result) => {
      if (generation !== sessionGeneration) return;
      if (result.error || !result.data?.mySavedFilters) {
        store = {
          status: "error",
          items: current.items,
          error: result.error ?? null,
        };
        emit();
        return;
      }
      setItems(result.data.mySavedFilters);
    })
    .catch((error: unknown) => {
      if (generation !== sessionGeneration) return;
      store = { status: "error", items: current.items, error };
      emit();
    })
    .finally(() => {
      if (inFlight === request) inFlight = null;
    });
  inFlight = request;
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

/**
 * `superseded` means the session changed while the request ran: the store
 * belongs to another user now, so nothing was applied and nothing is shown.
 */
export type SavedFilterResult =
  | { ok: true; record: SavedFilterRecord | null }
  | { ok: false; superseded: false; error: unknown }
  | { ok: false; superseded: true };

async function run<T>(
  client: Client,
  document: string,
  variables: Record<string, unknown>,
  read: (data: T) => SavedFilterRecord | SavedFilterRecord[] | boolean | null,
): Promise<
  | { ok: true; value: SavedFilterRecord | SavedFilterRecord[] | boolean }
  | { ok: false; superseded: false; error: unknown }
  | { ok: false; superseded: true }
> {
  const generation = sessionGeneration;
  let outcome:
    | { ok: true; value: SavedFilterRecord | SavedFilterRecord[] | boolean }
    | { ok: false; superseded: false; error: unknown };
  try {
    const result = await client.mutation<T>(document, variables).toPromise();
    const value = result.data ? read(result.data) : null;
    outcome =
      result.error || value === null || value === undefined
        ? { ok: false, superseded: false, error: result.error ?? null }
        : { ok: true, value };
  } catch (error) {
    outcome = { ok: false, superseded: false, error };
  }
  if (generation !== sessionGeneration) return { ok: false, superseded: true };
  return outcome;
}

export type SavedFilterDraftInput = {
  scope: SavedFilterScope;
  name: string;
  conditions: Record<string, unknown>;
  view: Record<string, unknown> | null;
  /** Make it the default of the page it is saved on. */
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
  setItems(store.items.filter((item) => item.id !== record.id));
  // Any page showing the filter shows none now.
  for (const scope of SAVED_FILTER_SCOPES) {
    if (activeIdFor(scope) === record.id) setActiveSavedFilterId(scope, null);
  }
  return { ok: true, record: null };
}

/**
 * Makes a filter, saved on any page, the one `scope` opens with, or clears
 * the page's default when `id` is null.
 */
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
  setItems(result.value as SavedFilterRecord[]);
  return { ok: true, record: null };
}

export type SavedFiltersSnapshot = {
  status: StoreState["status"];
  /** Every saved filter, whichever page it was saved on. */
  items: SavedFilterRecord[];
  error: unknown;
  /** The filter `scope` shows, or null. */
  activeId: string | null;
};

/** Every saved filter, and the one `scope` shows; loaded on first use. */
export function useSavedFilters(scope: SavedFilterScope): SavedFiltersSnapshot {
  const all = useAllSavedFilters();
  const activeId = React.useSyncExternalStore(
    subscribe,
    () => activeIdFor(scope),
    () => null,
  );
  return { ...all, activeId };
}

/** Every saved filter, for the profile page. */
export function useAllSavedFilters(): Omit<SavedFiltersSnapshot, "activeId"> {
  const client = useClient();
  // Return the subscribed snapshot so compiled renders track every store change.
  const snapshot = React.useSyncExternalStore(
    subscribe,
    () => store,
    () => IDLE,
  );
  React.useEffect(() => {
    if (snapshot.status === "idle") void loadSavedFilters(client);
  }, [client, snapshot.status]);
  return snapshot;
}
