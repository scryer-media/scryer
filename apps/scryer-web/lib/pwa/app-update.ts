/** Written by the build: every file under `assets/` that the build holds. */
export const BUILD_MANIFEST_PATH = "/sw-precache.json";
/** How often a page left open looks for a new build while it is in view. */
export const APP_UPDATE_INTERVAL_MS = 30 * 60 * 1000;
/** Returning to the tab again within this time does not look again. */
export const APP_UPDATE_MIN_GAP_MS = 60 * 1000;

/** `current`: this page's own build. `unknown`: the server gave no answer. */
export type BuildCheck = "current" | "new-build" | "unknown";

/** The `assets/…` file of a page's entry script, or null outside a build. */
export function entryAssetOf(scriptUrl: string | null): string | null {
  return scriptUrl?.match(/\/(assets\/[^/?#]+)(?:[?#]|$)/)?.[1] ?? null;
}

/** Whether the server's build still holds the entry script this page runs. */
export function compareBuild(
  entryAsset: string,
  manifest: unknown,
): BuildCheck {
  const files = (manifest as { files?: unknown } | null)?.files;
  if (!Array.isArray(files) || files.length === 0) return "unknown";
  return files.includes(entryAsset) ? "current" : "new-build";
}

export type AppUpdateEnvironment = {
  check: () => Promise<BuildCheck>;
  now: () => number;
  isVisible: () => boolean;
  /** The page came back into view. */
  onVisible: (listener: () => void) => () => void;
  /** The server connection came back, as it does after an upgrade. */
  onReconnected: (listener: () => void) => () => void;
  setTimeout: (callback: () => void, ms: number) => unknown;
  clearTimeout: (handle: unknown) => void;
};

/**
 * Calls `onNewBuild` once, when the server runs a build other than this
 * page's. Looks when the connection comes back, when the page returns to
 * view, and at a slow interval in between; a hidden page looks only once it
 * is seen again. Returns a function that stops looking.
 */
export function watchForNewBuild(
  env: AppUpdateEnvironment,
  onNewBuild: () => void,
): () => void {
  let stopped = false;
  let checking = false;
  let checkedAt = env.now();
  // The connection came back and no check has started since.
  let reconnectPending = false;
  let timer: unknown = null;

  const schedule = () => {
    if (timer !== null) env.clearTimeout(timer);
    timer = null;
    if (stopped || !env.isVisible()) return;
    timer = env.setTimeout(() => {
      timer = null;
      void look();
    }, APP_UPDATE_INTERVAL_MS);
  };

  const look = async () => {
    if (stopped || checking || !env.isVisible()) return;
    checking = true;
    reconnectPending = false;
    const result = await env.check().catch((): BuildCheck => "unknown");
    checking = false;
    if (stopped) return;
    if (result === "new-build") {
      stop();
      onNewBuild();
      return;
    }
    // No answer is not a result: the next return to the page asks again.
    if (result === "current") checkedAt = env.now();
    if (reconnectPending) void look();
    else schedule();
  };

  const unsubscribes = [
    env.onVisible(() => {
      if (reconnectPending || env.now() - checkedAt >= APP_UPDATE_MIN_GAP_MS) {
        void look();
      } else {
        schedule();
      }
    }),
    env.onReconnected(() => {
      reconnectPending = true;
      void look();
    }),
  ];

  function stop() {
    stopped = true;
    if (timer !== null) env.clearTimeout(timer);
    timer = null;
    for (const unsubscribe of unsubscribes) unsubscribe();
  }

  schedule();
  return stop;
}

/** The entry script this page was loaded with. */
export function pageEntryAsset(): string | null {
  const script = document.querySelector<HTMLScriptElement>(
    'script[type="module"][src*="/assets/"]',
  );
  return entryAssetOf(script?.src ?? null);
}

/** Loads the new build, and the new service worker when one is waiting. */
export async function reloadIntoNewBuild(): Promise<void> {
  try {
    const registration = await navigator.serviceWorker?.getRegistration();
    registration?.waiting?.postMessage({ type: "scryer:activate-update" });
  } catch {
    // The page itself loads from the network, so the reload is enough.
  }
  window.location.reload();
}
