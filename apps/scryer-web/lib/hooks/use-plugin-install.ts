import * as React from "react";
import { useClient } from "urql";

import type {
  PluginInstallProgressRecord,
  RegistryPluginRecord,
} from "@/components/views/settings/settings-plugins-section";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import { beginInstallPluginMutation } from "@/lib/graphql/mutations";
import { pluginInstallProgressSubscription } from "@/lib/graphql/queries";
import { wsClient } from "@/lib/graphql/ws-client";
import { useBackoffPoller } from "@/lib/hooks/use-backoff-poller";
import {
  createPluginOperations,
  PLUGIN_OPERATION_RECONCILE_DELAYS_MS,
} from "@/lib/utils/plugin-install-state";

type PluginInstallProgressSubscriptionResult = {
  data?: {
    pluginInstallProgress?: PluginInstallProgressRecord;
  };
};

export type PluginInstall = {
  /** The catalog entry, or null when the catalog does not offer it. */
  plugin: RegistryPluginRecord | null;
  /** The plugin's name, or `fallbackName` while the catalog lacks it. */
  name: string;
  /** Installed and enabled. */
  active: boolean;
  /** An install this page started, or one already running, is under way. */
  busy: boolean;
  progress: PluginInstallProgressRecord | null;
  /** Why the last install failed, if it did. */
  error: string | null;
  install: () => Promise<void>;
};

/**
 * Installs one plugin from the catalog and follows its progress. The page
 * owns the catalog list: `loadPlugins` reads it, `setPlugins` keeps it, and
 * `onInstalled` runs after a finished install was read back.
 */
export function usePluginInstall({
  pluginId,
  fallbackName,
  plugins,
  loadPlugins,
  setPlugins,
  onInstalled,
}: {
  pluginId: string;
  fallbackName: string;
  plugins: RegistryPluginRecord[];
  loadPlugins: () => Promise<RegistryPluginRecord[]>;
  setPlugins: (plugins: RegistryPluginRecord[]) => void;
  onInstalled?: () => Promise<void>;
}): PluginInstall {
  const client = useClient();
  const t = useTranslate();
  const setGlobalStatus = useGlobalStatus();
  const [error, setError] = React.useState<string | null>(null);
  const [progress, setProgress] =
    React.useState<PluginInstallProgressRecord | null>(null);
  const [installing, setInstalling] = React.useState(false);
  const subscriptionRef = React.useRef<(() => void) | null>(null);
  // The install this page follows. Its progress stream reports it; the
  // plugin list settles it when the stream leaves it unfinished.
  const [operations] = React.useState(createPluginOperations);

  const plugin = React.useMemo(
    () =>
      plugins.find(
        (candidate) =>
          candidate.id === pluginId || candidate.providerType === pluginId,
      ) ?? null,
    [pluginId, plugins],
  );
  const name = plugin?.name ?? fallbackName;

  const stopSubscription = React.useCallback(() => {
    const unsubscribe = subscriptionRef.current;
    if (unsubscribe) {
      unsubscribe();
      subscriptionRef.current = null;
    }
  }, []);

  // End the install once a plugin list loaded after `mark` shows it finished.
  const settle = React.useCallback(
    (nextPlugins: RegistryPluginRecord[], mark: number) => {
      for (const { pluginId: settled, operation } of operations.settledBy(
        nextPlugins,
        mark,
      )) {
        if (!operations.end(settled, operation)) continue;
        stopSubscription();
        setInstalling(false);
        setProgress(null);
      }
    },
    [operations, stopSubscription],
  );

  const reloadAndSettle = React.useCallback(async () => {
    const mark = operations.mark();
    const nextPlugins = await loadPlugins();
    setPlugins(nextPlugins);
    settle(nextPlugins, mark);
  }, [loadPlugins, operations, setPlugins, settle]);

  // While the install is followed, the plugin list is loaded now and then,
  // so progress ends even when its stream never connects, drops, or misses
  // the last step. Stops once nothing is followed and while the tab is hidden.
  const poll = React.useCallback(async () => {
    if (operations.size() === 0) return false;
    await reloadAndSettle();
    return operations.size() > 0;
  }, [operations, reloadAndSettle]);
  const poller = useBackoffPoller(PLUGIN_OPERATION_RECONCILE_DELAYS_MS, poll);

  React.useEffect(() => () => stopSubscription(), [stopSubscription]);

  const reportFailure = React.useCallback(
    (detail: string, pluginName: string) => {
      const message = t("settings.sub.syncPluginInstallFailed", {
        plugin: pluginName,
        error: detail,
      });
      setError(message);
      setGlobalStatus(message, { level: "ERROR" });
    },
    [setGlobalStatus, t],
  );

  const follow = React.useCallback(
    (
      target: RegistryPluginRecord,
      initialSnapshot: PluginInstallProgressRecord,
    ) => {
      stopSubscription();
      const operation = operations.begin(target.id);
      const isCurrent = () => operations.isCurrent(target.id, operation);
      setProgress(initialSnapshot);
      poller.restart();
      const unsubscribe = wsClient.subscribe(
        {
          query: pluginInstallProgressSubscription,
          variables: { pluginId: target.id },
        },
        {
          next: (result: PluginInstallProgressSubscriptionResult) => {
            const snapshot = result.data?.pluginInstallProgress;
            if (!snapshot || !isCurrent()) return;
            setProgress(snapshot);
            if (snapshot.state !== "SUCCEEDED" && snapshot.state !== "FAILED") {
              return;
            }
            if (!operations.end(target.id, operation)) return;
            poller.stop();
            stopSubscription();
            void (async () => {
              try {
                if (snapshot.state === "SUCCEEDED") {
                  setError(null);
                  setPlugins(await loadPlugins());
                  await onInstalled?.();
                  setGlobalStatus(
                    t("settings.sub.syncPluginInstalled", {
                      plugin: target.name,
                    }),
                  );
                } else {
                  reportFailure(snapshot.error ?? snapshot.label, target.name);
                }
              } catch (failure: unknown) {
                reportFailure(
                  userFacingGraphQlErrorMessage(failure, String(failure), t),
                  target.name,
                );
              } finally {
                setInstalling(false);
                setProgress(null);
              }
            })();
          },
          // A stream that fails or ends before the last step (it could not
          // connect, the finished snapshot aged out before it attached, an
          // auth change closed the socket) says nothing about the install
          // itself: the plugin list says whether it is still running.
          error: (failure) => {
            if (!isCurrent()) return;
            console.error("[plugins] install progress stream failed:", failure);
            subscriptionRef.current = null;
            void reloadAndSettle().catch(() => undefined);
          },
          complete: () => {
            if (!isCurrent()) return;
            subscriptionRef.current = null;
            void reloadAndSettle().catch(() => undefined);
          },
        },
      );
      if (isCurrent()) {
        subscriptionRef.current = unsubscribe;
      } else {
        unsubscribe();
      }
    },
    [
      loadPlugins,
      onInstalled,
      operations,
      poller,
      reloadAndSettle,
      reportFailure,
      setGlobalStatus,
      setPlugins,
      stopSubscription,
      t,
    ],
  );

  const install = React.useCallback(async () => {
    if (
      !plugin ||
      plugin.blockedReason ||
      plugin.isInstalled ||
      plugin.installInProgress
    ) {
      return;
    }
    setInstalling(true);
    setError(null);
    setProgress(null);
    try {
      const { data, error: mutationError } = await client
        .mutation(beginInstallPluginMutation, { pluginId: plugin.id })
        .toPromise();
      if (mutationError) throw mutationError;
      const snapshot = data?.beginInstallPlugin as
        PluginInstallProgressRecord | undefined;
      if (!snapshot) throw new Error("plugin install did not return progress");
      follow(plugin, snapshot);
    } catch (failure: unknown) {
      reportFailure(
        userFacingGraphQlErrorMessage(failure, String(failure), t),
        name,
      );
      setInstalling(false);
    }
  }, [client, follow, name, plugin, reportFailure, t]);

  return {
    plugin,
    name,
    active: plugin?.isInstalled === true && plugin.isEnabled,
    busy: installing || plugin?.installInProgress === true,
    progress,
    error,
    install,
  };
}
