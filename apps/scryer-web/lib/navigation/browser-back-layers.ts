import { BackLayers, type BackLayer } from "@/lib/navigation/back-layers";
import { isAndroidApp } from "@/lib/utils/tv-setup";

type RouterLike = {
  state: {
    historyAction: string;
    location: { key: string; state: unknown };
  };
  createHref: (location: never) => string;
  subscribe: (listener: () => void) => () => void;
};

declare global {
  interface Window {
    /** Asked by the Android app on Back; true when the page used the press. */
    scryerBack?: () => boolean;
  }
}

/**
 * A menu is a short list of choices over the page. The browser's back button
 * passes it by; the Android app's Back closes it like any other layer.
 */
export type BackLayerKind = "panel" | "menu";

const TRAVERSAL_EXPIRY_MS = 1000;

/** Set when the layers are installed: the module is also loaded where there is no browser. */
let inAndroidApp = false;

let backLayers: BackLayers | null = null;

/**
 * Call before the router is created, so a move that closes a layer is stopped
 * before the router's own listener. `connect` hands over the router.
 */
export function installBackLayers(): { connect: (router: RouterLike) => void } {
  inAndroidApp = isAndroidApp(window.navigator.userAgent);
  window.addEventListener(
    "popstate",
    (event) => {
      if (backLayers?.popped()) event.stopImmediatePropagation();
    },
    { capture: true },
  );
  return {
    connect(router) {
      const layers = new BackLayers({
        keepsEntries: !inAndroidApp,
        history: window.history,
        routerEntry: () => {
          const { location } = router.state;
          return {
            state: { usr: location.state, key: location.key },
            href: router.createHref(location as never),
          };
        },
        settle: (run) => void window.setTimeout(run, 0),
        expire: (run) => void window.setTimeout(run, TRAVERSAL_EXPIRY_MS),
      });
      backLayers = layers;
      if (inAndroidApp) window.scryerBack = () => layers.back();
      router.subscribe(() =>
        layers.navigated(router.state.historyAction === "PUSH"),
      );
    },
  };
}

/**
 * Registers an open layer with the back button: every layer in the Android
 * app, on a television too, and panels on phones and tablets. With a mouse,
 * back keeps its usual meaning.
 */
export function addBackLayer(
  layer: BackLayer,
  kind: BackLayerKind,
): () => void {
  if (!backLayers) return () => {};
  const takesBack =
    inAndroidApp ||
    (kind === "panel" && window.matchMedia("(pointer: coarse)").matches);
  return takesBack ? backLayers.add(layer) : () => {};
}
