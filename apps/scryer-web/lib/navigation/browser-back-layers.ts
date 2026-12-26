import { BackLayers, type BackLayer } from "@/lib/navigation/back-layers";

type RouterLike = {
  state: {
    historyAction: string;
    location: { key: string; state: unknown };
  };
  createHref: (location: never) => string;
  subscribe: (listener: () => void) => () => void;
};

const TRAVERSAL_EXPIRY_MS = 1000;

let backLayers: BackLayers | null = null;

/**
 * Call before the router is created, so a move that closes a layer is stopped
 * before the router's own listener. `connect` hands over the router.
 */
export function installBackLayers(): { connect: (router: RouterLike) => void } {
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
      router.subscribe(() =>
        layers.navigated(router.state.historyAction === "PUSH"),
      );
    },
  };
}

/**
 * Registers an open layer with the back button. Phones and tablets only: with
 * a mouse, back keeps its usual meaning.
 */
export function addBackLayer(layer: BackLayer): () => void {
  if (!backLayers || !window.matchMedia("(pointer: coarse)").matches) {
    return () => {};
  }
  return backLayers.add(layer);
}
