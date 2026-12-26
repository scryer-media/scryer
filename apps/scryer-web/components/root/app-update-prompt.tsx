import * as React from "react";
import { toast } from "@/components/ui/sonner";
import { useTranslate } from "@/lib/context/translate-context";
import { onWsReconnected } from "@/lib/graphql/ws-client";
import {
  BUILD_MANIFEST_PATH,
  compareBuild,
  pageEntryAsset,
  reloadIntoNewBuild,
  watchForNewBuild,
} from "@/lib/pwa/app-update";
import { buildAppUrl } from "@/lib/runtime-config";

const APP_UPDATE_TOAST_ID = "app-update";
const APP_UPDATE_CHECK_TIMEOUT_MS = 30 * 1000;

/**
 * Offers a reload once the server runs a newer build than this page. The page
 * never reloads by itself, so nothing being typed is lost.
 */
export function AppUpdatePrompt() {
  const t = useTranslate();
  const [available, setAvailable] = React.useState(false);

  React.useEffect(() => {
    // The dev server has no built entry script, and so no builds to compare.
    const entryAsset = pageEntryAsset();
    if (!entryAsset) return;
    return watchForNewBuild(
      {
        check: async () => {
          const response = await fetch(buildAppUrl(BUILD_MANIFEST_PATH), {
            cache: "no-store",
            // A request that never answers must not stop later checks.
            signal: AbortSignal.timeout(APP_UPDATE_CHECK_TIMEOUT_MS),
          });
          return response.ok
            ? compareBuild(entryAsset, await response.json())
            : "unknown";
        },
        now: () => performance.now(),
        isVisible: () => document.visibilityState === "visible",
        onVisible: (listener) => {
          const onChange = () => {
            if (document.visibilityState === "visible") listener();
          };
          document.addEventListener("visibilitychange", onChange);
          return () =>
            document.removeEventListener("visibilitychange", onChange);
        },
        onReconnected: onWsReconnected,
        setTimeout: (callback, ms) => window.setTimeout(callback, ms),
        clearTimeout: (handle) => window.clearTimeout(handle as number),
      },
      () => setAvailable(true),
    );
  }, []);

  React.useEffect(() => {
    if (!available) return;
    toast.info(t("pwa.updateAvailable"), {
      id: APP_UPDATE_TOAST_ID,
      duration: Infinity,
      history: false,
      action: {
        label: t("pwa.reload"),
        onClick: () => void reloadIntoNewBuild(),
      },
      cancel: { label: t("label.dismiss"), onClick: () => setAvailable(false) },
      onDismiss: () => setAvailable(false),
    });
  }, [available, t]);

  return null;
}
