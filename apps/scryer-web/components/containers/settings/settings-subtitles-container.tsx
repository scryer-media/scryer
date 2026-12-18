import { userFacingGraphQlErrorMessage } from "../../../lib/graphql/error-message.ts";
import { Panel } from "@/components/common/panel";
import * as React from "react";
import { createPortal } from "react-dom";
import { Subtitles } from "lucide-react";
import { useClient } from "urql";
import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { SettingsToggleSwitch } from "@/components/common/settings-toggle-switch";
import { SETTINGS_REFERENCE_SLOT_ID } from "@/components/containers/settings/settings-container";
import { FilteredPluginList } from "@/components/views/settings/filtered-plugin-list";
import { SettingsSubtitleProvidersSection } from "@/components/views/settings/settings-subtitle-providers-section";
import { SettingsSubtitlesSection } from "@/components/views/settings/settings-subtitles-section";
import { SettingsSubtitleProfilesContainer } from "@/components/containers/settings/settings-subtitle-profiles-container";
import type {
  PluginInstallProgressRecord,
  RegistryPluginRecord,
} from "@/components/views/settings/settings-plugins-section";
import { useBackoffPoller } from "@/lib/hooks/use-backoff-poller";
import {
  createPluginOperations,
  PLUGIN_OPERATION_RECONCILE_DELAYS_MS,
} from "@/lib/utils/plugin-install-state";
import {
  pluginInstallProgressSubscription,
  pluginsQuery,
  subtitleProviderConfigsQuery,
  subtitleSettingsInitQuery,
  subtitleProviderTypesQuery,
} from "@/lib/graphql/queries";
import {
  beginInstallPluginMutation,
  createSubtitleProviderConfigMutation,
  deleteSubtitleProviderConfigMutation,
  testSubtitleProviderConnectionMutation,
  updateSubtitleProviderConfigMutation,
  updateSubtitleSettingsMutation,
} from "@/lib/graphql/mutations";
import { providerConfigRecordToValues } from "@/lib/utils/provider-config";
import { useTranslate } from "@/lib/context/translate-context";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { wsClient } from "@/lib/graphql/ws-client";
import {
  isReportedConnectionFeedbackError,
  runConnectionFeedback,
} from "@/lib/utils/connection-feedback";
import type {
  ConfigFieldDef,
  SubtitleProviderConfigRecord,
  SubtitleProviderDraft,
  SubtitleProviderTypeInfo,
  SubtitleProviderValidationResult,
  SubtitleSettings,
} from "@/lib/types";
import { LoadingMark } from "@/components/common/loading-mark";
import { PANEL_BODY_CLASS } from "@/lib/utils/panel-styles";

const DEFAULTS: SubtitleSettings = {
  enabled: false,
  languages: [],
  autoDownloadOnImport: false,
  minimumScoreSeries: 90,
  minimumScoreMovie: 70,
  searchIntervalHours: 6,
  includeAiTranslated: false,
  includeMachineTranslated: false,
  countEmbeddedImageSubtitles: true,
  upgradeEnabled: true,
  upgradeWindowDays: 7,
  cleanDownloadedSubtitles: false,
  syncEnabled: true,
  syncThresholdSeries: 99,
  syncThresholdMovie: 98,
  syncMaxOffsetSeconds: 60,
};

const ENHANCED_SUBTITLE_SYNC_PLUGIN_ID = "enhanced-subtitle-sync";
const ENHANCED_SUBTITLE_SYNC_PLUGIN_NAME = "Enhanced Subtitle Sync";

type PluginInstallProgressSubscriptionResult = {
  data?: {
    pluginInstallProgress?: PluginInstallProgressRecord;
  };
};

const DEFAULT_PROVIDER_DRAFT: SubtitleProviderDraft = {
  name: "",
  providerType: "",
  isEnabled: true,
  enabledFacets: [],
  configValues: {},
  persistedConfigValues: {},
  storedSecretKeys: [],
  configDirty: false,
};

const LEGACY_OPENSUBTITLES_CONFIG_KEYS = new Set([
  "include_ai_translated",
  "include_machine_translated",
]);

function sanitizePersistedConfigValues(
  providerType: string,
  configValues: Record<string, string>,
): Record<string, string> {
  if (providerType.trim().toLowerCase() !== "opensubtitles") {
    return configValues;
  }

  return Object.fromEntries(
    Object.entries(configValues).filter(
      ([key]) => !LEGACY_OPENSUBTITLES_CONFIG_KEYS.has(key),
    ),
  );
}

function buildDraftConfigValues(
  fields: ConfigFieldDef[],
  parsedConfigValues: Record<string, string>,
): Record<string, string> {
  if (fields.length === 0) {
    return { ...parsedConfigValues };
  }

  const nextValues: Record<string, string> = {};
  for (const field of fields) {
    if (field.valueSource === "HOST_BINDING") {
      continue;
    }
    nextValues[field.key] =
      parsedConfigValues[field.key] ??
      field.defaultValue ??
      (field.fieldType === "BOOL" ? "false" : "");
  }
  return nextValues;
}

function serializeProviderConfigValues(
  fields: ConfigFieldDef[],
  configValues: Record<string, string>,
  persistedConfigValues: Record<string, string>,
): ReturnType<typeof providerConfigRecordToValues> {
  const entries: Record<string, string> = {};

  if (fields.length === 0) {
    for (const [key, value] of Object.entries(configValues)) {
      if (value.trim() !== "") {
        entries[key] = value;
      }
    }
    return providerConfigRecordToValues(entries);
  }

  const fieldKeySet = new Set(fields.map((field) => field.key));
  const secretInputKeys = fields
    .filter((field) => field.fieldType === "PASSWORD")
    .map((field) => field.key);
  for (const [key, value] of Object.entries(persistedConfigValues)) {
    if (!fieldKeySet.has(key) && value.trim() !== "") {
      entries[key] = value;
    }
  }

  for (const field of fields) {
    if (field.valueSource === "HOST_BINDING") {
      continue;
    }

    let nextValue = configValues[field.key] ?? "";
    const isSecretField = field.fieldType === "PASSWORD";

    if (isSecretField && nextValue.trim() === "") {
      continue;
    }

    if (field.fieldType === "BOOL") {
      entries[field.key] = nextValue.trim() || field.defaultValue || "false";
      continue;
    }

    if (nextValue.trim() === "" && field.defaultValue) {
      nextValue = field.defaultValue;
    }

    if (nextValue.trim() !== "") {
      entries[field.key] = nextValue;
    }
  }

  return providerConfigRecordToValues(entries, secretInputKeys);
}

type SettingsSubtitlesContainerProps = {
  providerCatalogVersion?: number;
};

type PendingSubtitleProviderEditorAction =
  | { type: "create" }
  | { type: "edit"; provider: SubtitleProviderConfigRecord }
  | { type: "close" }
  | null;

function cloneProviderDraft(
  draft: SubtitleProviderDraft,
): SubtitleProviderDraft {
  return {
    ...draft,
    enabledFacets: [...draft.enabledFacets],
    configValues: { ...draft.configValues },
    persistedConfigValues: { ...draft.persistedConfigValues },
    storedSecretKeys: [...draft.storedSecretKeys],
  };
}

export function SettingsSubtitlesContainer({
  providerCatalogVersion = 0,
}: SettingsSubtitlesContainerProps) {
  const setGlobalStatus = useGlobalStatus();
  const t = useTranslate();
  const client = useClient();
  const [settings, setSettings] = React.useState<SubtitleSettings>(DEFAULTS);
  const [saving, setSaving] = React.useState(false);
  const [loading, setLoading] = React.useState(true);
  const [plugins, setPlugins] = React.useState<RegistryPluginRecord[]>([]);
  const [pluginsTarget, setPluginsTarget] = React.useState<HTMLElement | null>(
    null,
  );
  const [pluginsLoading, setPluginsLoading] = React.useState(true);
  const [syncPluginInstallError, setSyncPluginInstallError] = React.useState<
    string | null
  >(null);
  const [syncPluginProgress, setSyncPluginProgress] =
    React.useState<PluginInstallProgressRecord | null>(null);
  const [installingSyncPlugin, setInstallingSyncPlugin] = React.useState(false);
  const [providerTypes, setProviderTypes] = React.useState<
    SubtitleProviderTypeInfo[]
  >([]);
  const [providerConfigs, setProviderConfigs] = React.useState<
    SubtitleProviderConfigRecord[]
  >([]);
  const [providerDraft, setProviderDraft] =
    React.useState<SubtitleProviderDraft>(DEFAULT_PROVIDER_DRAFT);
  const [editingProviderId, setEditingProviderId] = React.useState<
    string | null
  >(null);
  const [mutatingProviderId, setMutatingProviderId] = React.useState<
    string | null
  >(null);
  const [pendingDeleteProvider, setPendingDeleteProvider] =
    React.useState<SubtitleProviderConfigRecord | null>(null);
  const [isTestingProviderConnection, setIsTestingProviderConnection] =
    React.useState(false);
  const [isProviderEditorOpen, setIsProviderEditorOpen] = React.useState(false);
  const [providerEditorMode, setProviderEditorMode] = React.useState<
    "create" | "edit"
  >("create");
  const [pendingProviderEditorAction, setPendingProviderEditorAction] =
    React.useState<PendingSubtitleProviderEditorAction>(null);
  const [providerDraftBaseline, setProviderDraftBaseline] =
    React.useState<SubtitleProviderDraft>(() =>
      cloneProviderDraft(DEFAULT_PROVIDER_DRAFT),
    );
  const [awaitingProviderBaselineSync, setAwaitingProviderBaselineSync] =
    React.useState(false);
  const [subtitlesExpanded, setSubtitlesExpanded] = React.useState(true);
  // Bumped when saved settings change the default profile's languages, so
  // the profile list shows them.
  const [profilesReloadKey, setProfilesReloadKey] = React.useState(0);
  const loadedRef = React.useRef(false);
  const lastSubmittedSettingsRef = React.useRef<SubtitleSettings | null>(null);
  const providerCatalogVersionRef = React.useRef(providerCatalogVersion);
  const syncPluginProgressSubscriptionRef = React.useRef<(() => void) | null>(
    null,
  );
  // The sync plugin install this page follows. Its progress stream reports
  // it; the plugin list settles it when the stream leaves it unfinished.
  const [syncPluginOperations] = React.useState(createPluginOperations);

  React.useEffect(() => {
    setPluginsTarget(document.getElementById(SETTINGS_REFERENCE_SLOT_ID));
  }, []);

  const resetProviderDraft = React.useCallback(() => {
    setEditingProviderId(null);
    setProviderDraft(cloneProviderDraft(DEFAULT_PROVIDER_DRAFT));
  }, []);

  React.useEffect(() => {
    if (!awaitingProviderBaselineSync) {
      return;
    }

    setProviderDraftBaseline(cloneProviderDraft(providerDraft));
    setAwaitingProviderBaselineSync(false);
  }, [awaitingProviderBaselineSync, providerDraft]);

  React.useEffect(() => {
    setSubtitlesExpanded(settings.enabled);
  }, [settings.enabled]);

  const isProviderDraftDirty =
    JSON.stringify(providerDraft) !== JSON.stringify(providerDraftBaseline);

  const loadPlugins = React.useCallback(async () => {
    const { data, error } = await client
      .query(pluginsQuery, {}, { requestPolicy: "network-only" })
      .toPromise();
    if (error) {
      throw error;
    }
    return (data?.plugins ?? []) as RegistryPluginRecord[];
  }, [client]);

  const stopSyncPluginProgressSubscription = React.useCallback(() => {
    const unsubscribe = syncPluginProgressSubscriptionRef.current;
    if (unsubscribe) {
      unsubscribe();
      syncPluginProgressSubscriptionRef.current = null;
    }
  }, []);

  // End the install once a plugin list loaded after `mark` shows it finished.
  const settleSyncPluginInstall = React.useCallback(
    (nextPlugins: RegistryPluginRecord[], mark: number) => {
      for (const { pluginId, operation } of syncPluginOperations.settledBy(
        nextPlugins,
        mark,
      )) {
        if (!syncPluginOperations.end(pluginId, operation)) continue;
        stopSyncPluginProgressSubscription();
        setInstallingSyncPlugin(false);
        setSyncPluginProgress(null);
      }
    },
    [stopSyncPluginProgressSubscription, syncPluginOperations],
  );

  const reloadPluginsAndSettle = React.useCallback(async () => {
    const mark = syncPluginOperations.mark();
    const nextPlugins = await loadPlugins();
    setPlugins(nextPlugins);
    settleSyncPluginInstall(nextPlugins, mark);
  }, [loadPlugins, settleSyncPluginInstall, syncPluginOperations]);

  // While the install is followed, the plugin list is loaded now and then,
  // so progress ends even when its stream never connects, drops, or misses
  // the last step. Stops once nothing is followed and while the tab is hidden.
  const pollSyncPluginInstall = React.useCallback(async () => {
    if (syncPluginOperations.size() === 0) return false;
    await reloadPluginsAndSettle();
    return syncPluginOperations.size() > 0;
  }, [reloadPluginsAndSettle, syncPluginOperations]);
  const syncPluginInstallPoller = useBackoffPoller(
    PLUGIN_OPERATION_RECONCILE_DELAYS_MS,
    pollSyncPluginInstall,
  );

  const refreshProviderConfigs = React.useCallback(async () => {
    const { data, error } = await client
      .query(
        subtitleProviderConfigsQuery,
        {},
        { requestPolicy: "network-only" },
      )
      .toPromise();
    if (error) {
      throw error;
    }
    setProviderConfigs(
      (data?.subtitleProviderConfigs ?? []) as SubtitleProviderConfigRecord[],
    );
  }, [client]);

  const refreshProviderTypes = React.useCallback(async () => {
    const { data, error } = await client
      .query(subtitleProviderTypesQuery, {}, { requestPolicy: "network-only" })
      .toPromise();
    if (error) {
      throw error;
    }
    setProviderTypes(
      (data?.subtitleProviderTypes ?? []) as SubtitleProviderTypeInfo[],
    );
  }, [client]);

  React.useEffect(() => {
    let cancelled = false;
    setPluginsLoading(true);
    loadPlugins()
      .then((nextPlugins) => {
        if (cancelled) {
          return;
        }
        setPlugins(nextPlugins);
        setSyncPluginInstallError(null);
      })
      .catch((error: unknown) => {
        if (cancelled) {
          return;
        }
        const message = userFacingGraphQlErrorMessage(
          error,
          t("settings.sub.syncPluginLoadFailed"),
          t,
        );
        setPlugins([]);
        setSyncPluginInstallError(message);
      })
      .finally(() => {
        if (!cancelled) {
          setPluginsLoading(false);
        }
      });

    return () => {
      cancelled = true;
    };
  }, [loadPlugins, t]);

  React.useEffect(
    () => () => {
      stopSyncPluginProgressSubscription();
    },
    [stopSyncPluginProgressSubscription],
  );

  React.useEffect(() => {
    if (editingProviderId || providerTypes.length === 0) {
      return;
    }

    setProviderDraft((previous) => {
      const configuredProvider =
        providerTypes.find(
          (providerType) => providerType.providerType === previous.providerType,
        ) ?? null;
      const nextProvider = configuredProvider ?? providerTypes[0] ?? null;
      if (!nextProvider) {
        return previous;
      }

      const shouldAutofillName =
        previous.name.trim().length === 0 ||
        previous.name === (configuredProvider?.name ?? previous.providerType);
      const nextProviderType = configuredProvider
        ? previous.providerType
        : nextProvider.providerType;
      const nextName = shouldAutofillName ? nextProvider.name : previous.name;

      if (
        nextProviderType === previous.providerType &&
        nextName === previous.name
      ) {
        return previous;
      }

      // Picking the type here must match picking it by hand, which also takes
      // the type's recommended facets; a provider saved with none never searches.
      const typeChanged = nextProviderType !== previous.providerType;
      return {
        ...previous,
        providerType: nextProviderType,
        name: nextName,
        enabledFacets: typeChanged
          ? [...(nextProvider.recommendedFacets ?? [])]
          : previous.enabledFacets,
      };
    });
  }, [editingProviderId, providerTypes]);

  React.useEffect(() => {
    let cancelled = false;
    (async () => {
      try {
        const { data, error } = await client
          .query(
            subtitleSettingsInitQuery,
            {},
            { requestPolicy: "network-only" },
          )
          .toPromise();
        if (error) {
          throw error;
        }
        if (cancelled) {
          return;
        }

        const payload = data?.subtitleSettings;
        const nextSettings = {
          ...DEFAULTS,
          ...(payload ?? {}),
        };
        lastSubmittedSettingsRef.current = nextSettings;
        setSettings(nextSettings);
        setProviderTypes(
          (data?.subtitleProviderTypes ?? []) as SubtitleProviderTypeInfo[],
        );
        setProviderConfigs(
          (data?.subtitleProviderConfigs ??
            []) as SubtitleProviderConfigRecord[],
        );
        loadedRef.current = true;
      } catch {
        // Keep defaults on failure.
      } finally {
        if (!cancelled) {
          setLoading(false);
        }
      }
    })();

    return () => {
      cancelled = true;
    };
  }, [client]);

  React.useEffect(() => {
    if (providerCatalogVersion === providerCatalogVersionRef.current) {
      return;
    }

    providerCatalogVersionRef.current = providerCatalogVersion;
    void refreshProviderTypes().catch((error: unknown) => {
      const message = userFacingGraphQlErrorMessage(
        error,
        t("status.failedToLoad"),
        t,
      );
      setGlobalStatus(message, { level: "ERROR" });
    });
  }, [providerCatalogVersion, refreshProviderTypes, setGlobalStatus, t]);

  const syncPlugin = React.useMemo(
    () =>
      plugins.find(
        (plugin) =>
          plugin.id === ENHANCED_SUBTITLE_SYNC_PLUGIN_ID ||
          plugin.providerType === ENHANCED_SUBTITLE_SYNC_PLUGIN_ID,
      ) ?? null,
    [plugins],
  );
  const syncPluginName = syncPlugin?.name ?? ENHANCED_SUBTITLE_SYNC_PLUGIN_NAME;
  const syncPluginActive =
    syncPlugin?.isInstalled === true && syncPlugin.isEnabled;
  const syncPluginInstallBusy =
    installingSyncPlugin || syncPlugin?.installInProgress === true;
  const syncPluginBlockedReason =
    syncPlugin?.isInstalled === true && !syncPlugin.isEnabled
      ? t("settings.sub.syncPluginDisabled")
      : syncPlugin?.blockedReason
        ? t("settings.sub.syncPluginBlocked", {
            reason: syncPlugin.blockedReason,
          })
        : null;

  const beginSyncPluginProgress = React.useCallback(
    (
      plugin: RegistryPluginRecord,
      initialSnapshot: PluginInstallProgressRecord,
    ) => {
      stopSyncPluginProgressSubscription();
      const operation = syncPluginOperations.begin(plugin.id);
      const isCurrent = () =>
        syncPluginOperations.isCurrent(plugin.id, operation);
      setSyncPluginProgress(initialSnapshot);
      syncPluginInstallPoller.restart();
      const unsubscribe = wsClient.subscribe(
        {
          query: pluginInstallProgressSubscription,
          variables: { pluginId: plugin.id },
        },
        {
          next: (result: PluginInstallProgressSubscriptionResult) => {
            const snapshot = result.data?.pluginInstallProgress;
            if (!snapshot || !isCurrent()) {
              return;
            }
            setSyncPluginProgress(snapshot);

            if (snapshot.state === "SUCCEEDED" || snapshot.state === "FAILED") {
              if (!syncPluginOperations.end(plugin.id, operation)) {
                return;
              }
              syncPluginInstallPoller.stop();
              stopSyncPluginProgressSubscription();
              void (async () => {
                try {
                  if (snapshot.state === "SUCCEEDED") {
                    setSyncPluginInstallError(null);
                    const nextPlugins = await loadPlugins();
                    setPlugins(nextPlugins);
                    await refreshProviderTypes();
                    setGlobalStatus(
                      t("settings.sub.syncPluginInstalled", {
                        plugin: plugin.name,
                      }),
                    );
                  } else {
                    const detail = snapshot.error ?? snapshot.label;
                    const message = t("settings.sub.syncPluginInstallFailed", {
                      plugin: plugin.name,
                      error: detail,
                    });
                    setSyncPluginInstallError(message);
                    setGlobalStatus(message, { level: "ERROR" });
                  }
                } catch (error: unknown) {
                  const detail = userFacingGraphQlErrorMessage(
                    error,
                    String(error),
                    t,
                  );
                  const message = t("settings.sub.syncPluginInstallFailed", {
                    plugin: plugin.name,
                    error: detail,
                  });
                  setSyncPluginInstallError(message);
                  setGlobalStatus(message, { level: "ERROR" });
                } finally {
                  setInstallingSyncPlugin(false);
                  setSyncPluginProgress(null);
                }
              })();
            }
          },
          // A stream that fails or ends before the last step (it could not
          // connect, the finished snapshot aged out before it attached, an
          // auth change closed the socket) says nothing about the install
          // itself: the plugin list says whether it is still running.
          error: (error) => {
            if (!isCurrent()) {
              return;
            }
            console.error("[plugins] install progress stream failed:", error);
            syncPluginProgressSubscriptionRef.current = null;
            void reloadPluginsAndSettle().catch(() => undefined);
          },
          complete: () => {
            if (!isCurrent()) {
              return;
            }
            syncPluginProgressSubscriptionRef.current = null;
            void reloadPluginsAndSettle().catch(() => undefined);
          },
        },
      );
      if (isCurrent()) {
        syncPluginProgressSubscriptionRef.current = unsubscribe;
      } else {
        unsubscribe();
      }
    },
    [
      loadPlugins,
      refreshProviderTypes,
      reloadPluginsAndSettle,
      setGlobalStatus,
      stopSyncPluginProgressSubscription,
      syncPluginInstallPoller,
      syncPluginOperations,
      t,
    ],
  );

  const installSyncPlugin = React.useCallback(async () => {
    if (
      !syncPlugin ||
      syncPlugin.blockedReason ||
      syncPlugin.isInstalled ||
      syncPlugin.installInProgress
    ) {
      return;
    }

    setInstallingSyncPlugin(true);
    setSyncPluginInstallError(null);
    setSyncPluginProgress(null);
    try {
      const { data, error } = await client
        .mutation(beginInstallPluginMutation, { pluginId: syncPlugin.id })
        .toPromise();
      if (error) {
        throw error;
      }
      const snapshot = data?.beginInstallPlugin as
        PluginInstallProgressRecord | undefined;
      if (!snapshot) {
        throw new Error("plugin install did not return progress");
      }
      beginSyncPluginProgress(syncPlugin, snapshot);
    } catch (error: unknown) {
      const detail = userFacingGraphQlErrorMessage(error, String(error), t);
      const message = t("settings.sub.syncPluginInstallFailed", {
        plugin: syncPluginName,
        error: detail,
      });
      setSyncPluginInstallError(message);
      setGlobalStatus(message, { level: "ERROR" });
      setInstallingSyncPlugin(false);
    }
  }, [
    beginSyncPluginProgress,
    client,
    setGlobalStatus,
    syncPlugin,
    syncPluginName,
    t,
  ]);

  React.useEffect(() => {
    if (!loadedRef.current || settings === lastSubmittedSettingsRef.current) {
      return;
    }

    const languagesChanged =
      lastSubmittedSettingsRef.current !== null &&
      lastSubmittedSettingsRef.current.languages !== settings.languages;
    lastSubmittedSettingsRef.current = settings;
    setSaving(true);
    client
      .mutation(updateSubtitleSettingsMutation, {
        input: {
          enabled: settings.enabled,
          languages: settings.languages.map((language) => ({
            code: language.code,
            hearingImpairedMode: language.hearingImpairedMode,
            forced: language.forced,
          })),
          autoDownloadOnImport: settings.autoDownloadOnImport,
          minimumScoreSeries: settings.minimumScoreSeries,
          minimumScoreMovie: settings.minimumScoreMovie,
          searchIntervalHours: settings.searchIntervalHours,
          includeAiTranslated: settings.includeAiTranslated,
          includeMachineTranslated: settings.includeMachineTranslated,
          countEmbeddedImageSubtitles: settings.countEmbeddedImageSubtitles,
          upgradeEnabled: settings.upgradeEnabled,
          upgradeWindowDays: settings.upgradeWindowDays,
          cleanDownloadedSubtitles: settings.cleanDownloadedSubtitles,
          syncEnabled: settings.syncEnabled,
          syncThresholdSeries: settings.syncThresholdSeries,
          syncThresholdMovie: settings.syncThresholdMovie,
          syncMaxOffsetSeconds: settings.syncMaxOffsetSeconds,
        },
      })
      .toPromise()
      .then(({ error }) => {
        if (error) {
          const message = userFacingGraphQlErrorMessage(
            error,
            t("status.failedToUpdate"),
            t,
          );
          setGlobalStatus(message, { level: "ERROR" });
        } else if (languagesChanged) {
          setProfilesReloadKey((key) => key + 1);
        }
      })
      .catch((error: unknown) => {
        const message = userFacingGraphQlErrorMessage(
          error,
          t("status.failedToUpdate"),
          t,
        );
        setGlobalStatus(message, { level: "ERROR" });
      })
      .finally(() => setSaving(false));
  }, [client, setGlobalStatus, settings, t]);

  // The default profile was saved in its editor: show its languages here
  // without saving them again.
  const applyDefaultProfileLanguages = React.useCallback(
    (languages: SubtitleSettings["languages"]) => {
      setSettings((current) => {
        const next = { ...current, languages };
        lastSubmittedSettingsRef.current = next;
        return next;
      });
    },
    [],
  );

  // Throws when the provider rejects the values, so saving and the Test button
  // share one definition of "working".
  const probeProviderConnection = React.useCallback(
    async (
      providerType: string,
      config: ReturnType<typeof serializeProviderConfigValues>,
    ) => {
      const { data, error } = await client
        .mutation(testSubtitleProviderConnectionMutation, {
          input: {
            id: editingProviderId ?? undefined,
            providerType,
            config,
          },
        })
        .toPromise();
      if (error) {
        throw error;
      }

      const validation = data?.testSubtitleProviderConnection as
        SubtitleProviderValidationResult | undefined;
      const success =
        validation?.status === "valid" || validation?.status === "ok";
      if (!success) {
        throw new Error(
          validation?.message ||
            t("status.subtitleProviderConnectionTestFailed"),
        );
      }

      return (
        validation?.message || t("status.subtitleProviderConnectionTestPassed")
      );
    },
    [client, editingProviderId, t],
  );

  const submitProvider = React.useCallback(
    async (event: React.FormEvent<HTMLFormElement>) => {
      event.preventDefault();

      const normalizedProviderType = providerDraft.providerType
        .trim()
        .toLowerCase();
      const selectedProvider =
        providerTypes.find(
          (providerType) =>
            providerType.providerType === normalizedProviderType,
        ) ?? null;
      const persistedConfigValues = sanitizePersistedConfigValues(
        normalizedProviderType,
        providerDraft.persistedConfigValues,
      );
      const payload = {
        name: providerDraft.name.trim(),
        providerType: normalizedProviderType,
        isEnabled: providerDraft.isEnabled,
        enabledFacets: providerDraft.enabledFacets,
      };
      const config = serializeProviderConfigValues(
        selectedProvider?.configFields ?? [],
        providerDraft.configValues,
        persistedConfigValues,
      );

      if (!payload.name || !payload.providerType) {
        setGlobalStatus(t("form.subtitleProviderValidation"));
        return;
      }
      if (payload.enabledFacets.length === 0) {
        setGlobalStatus(t("form.subtitleProviderFacetsRequired"));
        return;
      }

      setMutatingProviderId(editingProviderId || "new");
      try {
        await runConnectionFeedback({
          setGlobalStatus,
          startMessage: t("status.testingSubtitleProviderConnection"),
          successMessage: t("status.subtitleProviderConnectionTestPassed"),
          failureFallbackMessage: t(
            "status.subtitleProviderConnectionTestFailed",
          ),
          t,
          announceSuccess: false,
          run: () => probeProviderConnection(payload.providerType, config),
        });

        if (editingProviderId) {
          const { error } = await client
            .mutation(updateSubtitleProviderConfigMutation, {
              input: {
                id: editingProviderId,
                name: payload.name,
                providerType: payload.providerType,
                config: providerDraft.configDirty ? config : undefined,
                enabledFacets: payload.enabledFacets,
                isEnabled: payload.isEnabled,
              },
            })
            .toPromise();
          if (error) {
            throw error;
          }
          setGlobalStatus(t("settings.subtitleProviderUpdated"), {
            level: "SUCCESS",
          });
        } else {
          const { error } = await client
            .mutation(createSubtitleProviderConfigMutation, {
              input: {
                name: payload.name,
                providerType: payload.providerType,
                config,
                enabledFacets: payload.enabledFacets,
                isEnabled: payload.isEnabled,
              },
            })
            .toPromise();
          if (error) {
            throw error;
          }
          setGlobalStatus(t("settings.subtitleProviderCreated"), {
            level: "SUCCESS",
          });
        }
        resetProviderDraft();
        setIsProviderEditorOpen(false);
        setProviderEditorMode("create");
        setAwaitingProviderBaselineSync(true);
        await refreshProviderConfigs();
      } catch (error) {
        if (!isReportedConnectionFeedbackError(error)) {
          setGlobalStatus(
            userFacingGraphQlErrorMessage(error, t("status.failedToUpdate"), t),
            { level: "ERROR" },
          );
        }
      } finally {
        setMutatingProviderId(null);
      }
    },
    [
      client,
      editingProviderId,
      probeProviderConnection,
      providerDraft,
      providerTypes,
      refreshProviderConfigs,
      resetProviderDraft,
      setGlobalStatus,
      t,
    ],
  );

  const editProvider = React.useCallback(
    (provider: SubtitleProviderConfigRecord) => {
      const persistedConfigValues = sanitizePersistedConfigValues(
        provider.providerType,
        {},
      );
      const selectedProvider =
        providerTypes.find(
          (providerType) =>
            providerType.providerType === provider.providerType.toLowerCase(),
        ) ?? null;

      setEditingProviderId(provider.id);
      setProviderDraft({
        name: provider.name,
        providerType: provider.providerType,
        isEnabled: provider.isEnabled,
        enabledFacets: provider.enabledFacets ?? [],
        configValues: buildDraftConfigValues(
          selectedProvider?.configFields ?? [],
          persistedConfigValues,
        ),
        persistedConfigValues,
        storedSecretKeys: provider.storedSecretKeys ?? [],
        configDirty: false,
      });
      setGlobalStatus(
        t("status.editingSubtitleProvider", { name: provider.name }),
      );
    },
    [providerTypes, setGlobalStatus, t],
  );

  const openCreateProviderEditor = React.useCallback(() => {
    resetProviderDraft();
    setProviderEditorMode("create");
    setIsProviderEditorOpen(true);
    setAwaitingProviderBaselineSync(true);
  }, [resetProviderDraft]);

  const openEditProviderEditor = React.useCallback(
    (provider: SubtitleProviderConfigRecord) => {
      editProvider(provider);
      setProviderEditorMode("edit");
      setIsProviderEditorOpen(true);
      setAwaitingProviderBaselineSync(true);
    },
    [editProvider],
  );

  const requestCreateProviderEditor = React.useCallback(() => {
    if (!isProviderEditorOpen || !isProviderDraftDirty) {
      openCreateProviderEditor();
      return;
    }

    setPendingProviderEditorAction({ type: "create" });
  }, [isProviderDraftDirty, isProviderEditorOpen, openCreateProviderEditor]);

  const requestEditProvider = React.useCallback(
    (provider: SubtitleProviderConfigRecord) => {
      if (!isProviderEditorOpen || !isProviderDraftDirty) {
        openEditProviderEditor(provider);
        return;
      }

      setPendingProviderEditorAction({ type: "edit", provider });
    },
    [isProviderDraftDirty, isProviderEditorOpen, openEditProviderEditor],
  );

  const requestCloseProviderEditor = React.useCallback(() => {
    if (!isProviderEditorOpen) {
      return;
    }

    if (!isProviderDraftDirty) {
      setIsProviderEditorOpen(false);
      setProviderEditorMode("create");
      resetProviderDraft();
      setAwaitingProviderBaselineSync(true);
      return;
    }

    setPendingProviderEditorAction({ type: "close" });
  }, [isProviderDraftDirty, isProviderEditorOpen, resetProviderDraft]);

  const confirmPendingProviderEditorAction = React.useCallback(() => {
    if (!pendingProviderEditorAction) {
      return;
    }

    if (pendingProviderEditorAction.type === "create") {
      openCreateProviderEditor();
    } else if (pendingProviderEditorAction.type === "edit") {
      openEditProviderEditor(pendingProviderEditorAction.provider);
    } else {
      setIsProviderEditorOpen(false);
      setProviderEditorMode("create");
      resetProviderDraft();
      setAwaitingProviderBaselineSync(true);
    }

    setPendingProviderEditorAction(null);
  }, [
    openCreateProviderEditor,
    openEditProviderEditor,
    pendingProviderEditorAction,
    resetProviderDraft,
  ]);

  const toggleProviderEnabled = React.useCallback(
    async (provider: SubtitleProviderConfigRecord) => {
      setMutatingProviderId(provider.id);
      try {
        const { error } = await client
          .mutation(updateSubtitleProviderConfigMutation, {
            input: {
              id: provider.id,
              isEnabled: !provider.isEnabled,
              enabledFacets: provider.enabledFacets ?? [],
            },
          })
          .toPromise();
        if (error) {
          throw error;
        }
        setGlobalStatus(t("settings.subtitleProviderUpdated"), {
          level: "SUCCESS",
        });
        await refreshProviderConfigs();
      } catch (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.failedToUpdate"), t),
          { level: "ERROR" },
        );
      } finally {
        setMutatingProviderId(null);
      }
    },
    [client, refreshProviderConfigs, setGlobalStatus, t],
  );

  const deleteProvider = React.useCallback(
    async (provider: SubtitleProviderConfigRecord) => {
      setPendingDeleteProvider(provider);
    },
    [],
  );

  const confirmDeleteProvider = React.useCallback(async () => {
    if (!pendingDeleteProvider) {
      return;
    }

    setMutatingProviderId(pendingDeleteProvider.id);
    try {
      const { error } = await client
        .mutation(deleteSubtitleProviderConfigMutation, {
          id: pendingDeleteProvider.id,
        })
        .toPromise();
      if (error) {
        throw error;
      }
      setGlobalStatus(
        t("settings.subtitleProviderDeleted", {
          name: pendingDeleteProvider.name,
        }),
        { level: "SUCCESS" },
      );
      await refreshProviderConfigs();
      if (editingProviderId === pendingDeleteProvider.id) {
        resetProviderDraft();
        setIsProviderEditorOpen(false);
        setProviderEditorMode("create");
        setAwaitingProviderBaselineSync(true);
      }
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToDelete"), t),
        { level: "ERROR" },
      );
    } finally {
      setMutatingProviderId(null);
      setPendingDeleteProvider(null);
    }
  }, [
    client,
    editingProviderId,
    pendingDeleteProvider,
    refreshProviderConfigs,
    resetProviderDraft,
    setGlobalStatus,
    t,
  ]);

  const testProviderConnection = React.useCallback(async () => {
    const normalizedProviderType = providerDraft.providerType
      .trim()
      .toLowerCase();
    const selectedProvider =
      providerTypes.find(
        (providerType) => providerType.providerType === normalizedProviderType,
      ) ?? null;
    const persistedConfigValues = sanitizePersistedConfigValues(
      normalizedProviderType,
      providerDraft.persistedConfigValues,
    );
    if (!normalizedProviderType) {
      setGlobalStatus(t("form.subtitleProviderValidation"));
      return;
    }

    setIsTestingProviderConnection(true);
    try {
      await runConnectionFeedback({
        setGlobalStatus,
        startMessage: t("status.testingSubtitleProviderConnection"),
        successMessage: t("status.subtitleProviderConnectionTestPassed"),
        failureFallbackMessage: t(
          "status.subtitleProviderConnectionTestFailed",
        ),
        t,
        run: () =>
          probeProviderConnection(
            normalizedProviderType,
            serializeProviderConfigValues(
              selectedProvider?.configFields ?? [],
              providerDraft.configValues,
              persistedConfigValues,
            ),
          ),
      });
    } catch {
      // Connection feedback is already surfaced through the shared helper.
    } finally {
      setIsTestingProviderConnection(false);
    }
  }, [
    probeProviderConnection,
    providerDraft,
    providerTypes,
    setGlobalStatus,
    t,
  ]);

  return (
    <>
      {pluginsTarget
        ? createPortal(
            <FilteredPluginList
              family="SUBTITLE"
              refreshProviderOptions={refreshProviderTypes}
            />,
            pluginsTarget,
          )
        : null}
      <div className="space-y-4">
        <Panel
          id="settings-subtitles-section"
          title={
            <button
              type="button"
              className="flex items-center gap-2 text-left"
              onClick={() => setSubtitlesExpanded((current) => !current)}
              aria-expanded={subtitlesExpanded}
            >
              <Subtitles className="h-4 w-4" />
              {t("settings.subtitles")}
              {saving ? <LoadingMark className="h-3.5 w-3.5" /> : null}
            </button>
          }
          description={t("settings.subtitlesDescription")}
          flush
          actions={
            <SettingsToggleSwitch
              id="settings-subtitles-enabled"
              checked={settings.enabled}
              disabled={loading}
              size="lg"
              ariaLabel={
                settings.enabled ? t("label.enabled") : t("label.disabled")
              }
              onChange={(nextValue) =>
                setSettings({ ...settings, enabled: nextValue })
              }
            />
          }
        >
          {subtitlesExpanded ? (
            <div className={`${PANEL_BODY_CLASS} space-y-6`}>
              <SettingsSubtitlesSection
                settings={settings}
                setSettings={setSettings}
                loading={loading}
                syncPluginActive={syncPluginActive}
                syncPluginAvailable={syncPlugin !== null}
                syncPluginBlockedReason={syncPluginBlockedReason}
                syncPluginError={syncPluginInstallError}
                syncPluginInstalling={syncPluginInstallBusy}
                syncPluginLoading={pluginsLoading}
                syncPluginName={syncPluginName}
                syncPluginProgress={syncPluginProgress}
                onInstallSyncPlugin={installSyncPlugin}
              />
              {!loading ? (
                <SettingsSubtitleProfilesContainer
                  reloadKey={profilesReloadKey}
                  onDefaultLanguagesSaved={applyDefaultProfileLanguages}
                />
              ) : null}
              {!loading ? (
                <SettingsSubtitleProvidersSection
                  editingProviderId={editingProviderId}
                  providerDraft={providerDraft}
                  setProviderDraft={setProviderDraft}
                  submitProvider={submitProvider}
                  mutatingProviderId={mutatingProviderId}
                  resetProviderDraft={requestCloseProviderEditor}
                  providerConfigs={providerConfigs}
                  editProvider={requestEditProvider}
                  toggleProviderEnabled={toggleProviderEnabled}
                  deleteProvider={deleteProvider}
                  providerTypes={providerTypes}
                  testProviderConnection={testProviderConnection}
                  isTestingConnection={isTestingProviderConnection}
                  isEditorOpen={isProviderEditorOpen}
                  editorMode={providerEditorMode}
                  startCreateProvider={requestCreateProviderEditor}
                />
              ) : null}
            </div>
          ) : null}
        </Panel>
      </div>
      <ConfirmDialog
        open={pendingProviderEditorAction !== null}
        title={t("settings.subtitleProviderConfirmDiscardTitle")}
        description={t("settings.subtitleProviderConfirmDiscardDescription")}
        confirmLabel={
          pendingProviderEditorAction?.type === "create"
            ? t("settings.subtitleProviderCreateNew")
            : pendingProviderEditorAction?.type === "edit"
              ? t("label.edit")
              : t("label.discard")
        }
        cancelLabel={t("label.cancel")}
        isBusy={mutatingProviderId !== null}
        onConfirm={confirmPendingProviderEditorAction}
        onCancel={() => setPendingProviderEditorAction(null)}
      />
      <ConfirmDialog
        open={pendingDeleteProvider !== null}
        title={t("label.delete")}
        description={
          pendingDeleteProvider
            ? t("status.deletingSubtitleProvider", {
                name: pendingDeleteProvider.name,
              })
            : ""
        }
        confirmLabel={t("label.delete")}
        cancelLabel={t("label.cancel")}
        isBusy={mutatingProviderId !== null}
        onConfirm={confirmDeleteProvider}
        onCancel={() => setPendingDeleteProvider(null)}
      />
    </>
  );
}
