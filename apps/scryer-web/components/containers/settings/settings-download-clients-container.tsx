import { userFacingGraphQlErrorMessage } from "../../../lib/graphql/error-message.ts";

import {
  type ComponentProps,
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { createPortal } from "react-dom";
import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { FilteredPluginList } from "@/components/views/settings/filtered-plugin-list";
import { SETTINGS_REFERENCE_SLOT_ID } from "@/components/containers/settings/settings-container";
import { WeaverLinkPanel } from "@/components/containers/settings/weaver-link-panel";
import { SettingsDownloadClientsSection } from "@/components/views/settings/settings-download-clients-section";
import {
  createDownloadClientMutation,
  deleteDownloadClientMutation,
  reorderDownloadClientsMutation,
  testDownloadClientConnectionMutation,
  updateDownloadClientMutation,
  updateDownloadClientRoutingMutation,
} from "@/lib/graphql/mutations";
import {
  downloadClientProviderTypesQuery,
  downloadClientRoutingAllScopesQuery,
  downloadClientsInitQuery,
  settingsDownloadClientsQuery,
} from "@/lib/graphql/queries";
import { DEFAULT_DOWNLOAD_CLIENT_DRAFT } from "@/lib/constants/download-clients";
import { useClient } from "urql";
import { useTranslate } from "@/lib/context/translate-context";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { dismissGlobalStatusToast } from "@/lib/hooks/use-global-status-toast";
import { translateProviderConfigText } from "@/lib/i18n/provider-config-text";
import {
  isReportedConnectionFeedbackError,
  runConnectionFeedback,
} from "@/lib/utils/connection-feedback";
import {
  buildDownloadClientConfigValues,
  buildDownloadClientSaveFields,
  downloadClientIsTestedOnSave,
  downloadClientConnectionTestBlocker,
  normalizeDownloadClientDraft,
  buildDownloadClientDraftFromRecord,
  buildDownloadClientTypeOptions,
  findMissingRequiredDownloadClientConfigField,
  ensureDownloadClientTypeOption,
  isBuiltInDownloadClientType,
  localizedDownloadClientConfigFields,
  isHostlessDownloadClient,
  normalizeDownloadClientType,
} from "@/lib/utils/download-clients";
import { providerConfigValuesToRecord } from "@/lib/utils/provider-config";
import {
  buildDownloadClientConnectionTestInput,
  buildDownloadClientProxyCreateInput,
  buildDownloadClientProxyUpdateInput,
} from "@/lib/utils/settings-mutation-inputs";
import {
  localPathStyleFromRuntimeValue,
  type LocalPathStyle,
} from "@/lib/utils/local-path-style";
import type {
  DownloadClientRecord,
  DownloadClientDraft,
  DownloadClientRoutingSettings,
  DownloadClientRoutingSettingsByScope,
  DownloadClientTypeOption,
  ProviderTypeInfo,
  ProxyRecord,
} from "@/lib/types";
import type { ViewCategoryId } from "@/lib/types/quality-profiles";
import { DOWNLOAD_CLIENT_ROUTING_EMPTY } from "@/lib/constants/nzbget";
import {
  buildDownloadClientRoutingState,
  serializeDownloadClientRoutingEntries,
} from "@/lib/utils/download-client-routing";
import {
  readWeaverLinkReturn,
  weaverLinkRefusalKey,
} from "@/lib/utils/weaver-link";
import { FORM_VALIDATION_STATUS } from "@/lib/utils/status-toast";

type SettingsDownloadClientsSectionProps = ComponentProps<
  typeof SettingsDownloadClientsSection
>;
const DOWNLOAD_CLIENT_ADJACENT_PLUGIN_TYPES = ["archive_extractor"] as const;
const DOWNLOAD_CLIENT_TEST_PASSED_TOAST_ID =
  "settings-download-client-test-passed-toast";
const DOWNLOAD_CLIENT_TEST_FAILED_TOAST_ID =
  "settings-download-client-test-failed-toast";

const EMPTY_DOWNLOAD_CLIENT_ROUTING_BY_SCOPE: DownloadClientRoutingSettingsByScope =
  {
    MOVIE: {},
    SERIES: {},
    ANIME: {},
  };

const EMPTY_DOWNLOAD_CLIENT_ROUTING_ORDER_BY_SCOPE: Record<
  ViewCategoryId,
  string[]
> = {
  MOVIE: [],
  SERIES: [],
  ANIME: [],
};

type SettingsDownloadClientsContainerProps = {
  providerCatalogVersion?: number;
  onDownloadClientsChanged?: () => Promise<void> | void;
};

type PendingDownloadClientEditorAction =
  | { type: "create" }
  | { type: "edit"; downloadClient: DownloadClientRecord }
  | { type: "close" }
  | null;

function cloneDownloadClientDraft(
  draft: DownloadClientDraft,
): DownloadClientDraft {
  return { ...draft, configValues: { ...draft.configValues } };
}

export function SettingsDownloadClientsContainer({
  providerCatalogVersion = 0,
  onDownloadClientsChanged,
}: SettingsDownloadClientsContainerProps) {
  const setGlobalStatus = useGlobalStatus();
  const t = useTranslate();
  const client = useClient();
  const [settingsDownloadClients, setSettingsDownloadClients] = useState<
    SettingsDownloadClientsSectionProps["settingsDownloadClients"]
  >([]);
  const [pluginsTarget, setPluginsTarget] = useState<HTMLElement | null>(null);
  useEffect(() => {
    setPluginsTarget(document.getElementById(SETTINGS_REFERENCE_SLOT_ID));
  }, []);
  const [downloadClientTypeOptions, setDownloadClientTypeOptions] = useState<
    DownloadClientTypeOption[]
  >(() => buildDownloadClientTypeOptions([]));
  const [downloadClientDraft, setDownloadClientDraft] =
    useState<DownloadClientDraft>(() => ({
      ...DEFAULT_DOWNLOAD_CLIENT_DRAFT,
    }));
  const [editingDownloadClientId, setEditingDownloadClientId] = useState<
    string | null
  >(null);
  const [mutatingDownloadClientId, setMutatingDownloadClientId] = useState<
    string | null
  >(null);
  const [missingConfigFieldKey, setMissingConfigFieldKey] = useState<
    string | null
  >(null);
  // The Weaver known to be linked; the form asks for no API key while it is
  // the client being edited.
  const [linkedWeaverId, setLinkedWeaverId] = useState<string | null>(null);
  const handleWeaverLinkedChange = useCallback(
    (linked: boolean) =>
      setLinkedWeaverId(linked ? editingDownloadClientId : null),
    [editingDownloadClientId],
  );
  // What the last test or save said was about the type just replaced.
  const handleDownloadClientTypeChanged = useCallback(() => {
    dismissGlobalStatusToast(DOWNLOAD_CLIENT_TEST_FAILED_TOAST_ID);
    setMissingConfigFieldKey(null);
  }, []);
  const [
    isTestingDownloadClientConnection,
    setIsTestingDownloadClientConnection,
  ] = useState(false);
  const [pendingDeleteDownloadClient, setPendingDeleteDownloadClient] =
    useState<DownloadClientRecord | null>(null);
  const [downloadClientOrder, setDownloadClientOrder] = useState<string[]>([]);
  const [isSavingOrder, setIsSavingOrder] = useState(false);
  const [isEditorOpen, setIsEditorOpen] = useState(false);
  const [editorMode, setEditorMode] = useState<"create" | "edit">("create");
  const [localPathStyle, setLocalPathStyle] = useState<
    LocalPathStyle | undefined
  >(undefined);
  const [proxyConfigs, setProxyConfigs] = useState<ProxyRecord[]>([]);
  const [downloadClientRoutingByScope, setDownloadClientRoutingByScope] =
    useState<DownloadClientRoutingSettingsByScope>(
      EMPTY_DOWNLOAD_CLIENT_ROUTING_BY_SCOPE,
    );
  const [
    downloadClientRoutingOrderByScope,
    setDownloadClientRoutingOrderByScope,
  ] = useState<Record<ViewCategoryId, string[]>>(
    EMPTY_DOWNLOAD_CLIENT_ROUTING_ORDER_BY_SCOPE,
  );
  const [downloadClientRoutingLoaded, setDownloadClientRoutingLoaded] =
    useState(false);
  const [downloadClientRoutingLoading, setDownloadClientRoutingLoading] =
    useState(false);
  const [
    mutatingDownloadClientRoutingScopes,
    setMutatingDownloadClientRoutingScopes,
  ] = useState<Set<ViewCategoryId>>(() => new Set());
  const downloadClientRoutingLoadPromiseRef = useRef<Promise<void> | null>(
    null,
  );
  const [pendingEditorAction, setPendingEditorAction] =
    useState<PendingDownloadClientEditorAction>(null);
  const [draftBaseline, setDraftBaseline] = useState<DownloadClientDraft>(() =>
    cloneDownloadClientDraft({
      ...DEFAULT_DOWNLOAD_CLIENT_DRAFT,
    }),
  );
  const [awaitingBaselineSync, setAwaitingBaselineSync] = useState(false);
  const providerCatalogVersionRef = useRef(providerCatalogVersion);

  const getDownloadClientErrorMessage = useCallback(
    (error: unknown, fallback: string) =>
      userFacingGraphQlErrorMessage(error, fallback, t),
    [t],
  );

  const resetDownloadClientDraft = useCallback(() => {
    setEditingDownloadClientId(null);
    setMissingConfigFieldKey(null);
    setDownloadClientDraft(
      cloneDownloadClientDraft({
        ...DEFAULT_DOWNLOAD_CLIENT_DRAFT,
        isEnabled: true,
      }),
    );
  }, []);

  useEffect(() => {
    if (!awaitingBaselineSync) {
      return;
    }

    setDraftBaseline(cloneDownloadClientDraft(downloadClientDraft));
    setAwaitingBaselineSync(false);
  }, [awaitingBaselineSync, downloadClientDraft]);

  const isDraftDirty =
    JSON.stringify(downloadClientDraft) !== JSON.stringify(draftBaseline);

  const refreshDownloadClients = useCallback(async () => {
    try {
      const { data, error } = await client
        .query(
          settingsDownloadClientsQuery,
          {},
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (error) throw error;
      const clients: DownloadClientRecord[] = data.downloadClientConfigs || [];
      setSettingsDownloadClients(clients);
      setDownloadClientOrder(clients.map((c) => c.id));
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
        { level: "ERROR" },
      );
    }
  }, [client, setGlobalStatus, t]);

  const refreshProviderTypes = useCallback(async () => {
    const { data, error } = await client
      .query(
        downloadClientProviderTypesQuery,
        {},
        { requestPolicy: "network-only" },
      )
      .toPromise();
    if (error) throw error;
    setDownloadClientTypeOptions(
      buildDownloadClientTypeOptions(
        (data?.downloadClientProviderTypes as ProviderTypeInfo[] | undefined) ??
          [],
      ),
    );
  }, [client]);

  const loadDownloadClientRouting = useCallback(async () => {
    if (downloadClientRoutingLoaded) {
      return;
    }
    if (downloadClientRoutingLoadPromiseRef.current) {
      return downloadClientRoutingLoadPromiseRef.current;
    }

    setDownloadClientRoutingLoading(true);
    const request = (async () => {
      try {
        const { data, error } = await client
          .query(
            downloadClientRoutingAllScopesQuery,
            {},
            { requestPolicy: "network-only" },
          )
          .toPromise();
        if (error) throw error;

        const movie = buildDownloadClientRoutingState(
          settingsDownloadClients,
          data?.movie ?? [],
        );
        const series = buildDownloadClientRoutingState(
          settingsDownloadClients,
          data?.series ?? [],
        );
        const anime = buildDownloadClientRoutingState(
          settingsDownloadClients,
          data?.anime ?? [],
        );
        setDownloadClientRoutingByScope({
          MOVIE: movie.routing,
          SERIES: series.routing,
          ANIME: anime.routing,
        });
        setDownloadClientRoutingOrderByScope({
          MOVIE: movie.order,
          SERIES: series.order,
          ANIME: anime.order,
        });
        setDownloadClientRoutingLoaded(true);
      } catch (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
          { level: "ERROR" },
        );
      } finally {
        setDownloadClientRoutingLoading(false);
        downloadClientRoutingLoadPromiseRef.current = null;
      }
    })();
    downloadClientRoutingLoadPromiseRef.current = request;
    return request;
  }, [
    client,
    downloadClientRoutingLoaded,
    setGlobalStatus,
    settingsDownloadClients,
    t,
  ]);

  const updateDownloadClientRoutingForScope = useCallback(
    async (
      scope: ViewCategoryId,
      clientId: string,
      nextValue: Partial<DownloadClientRoutingSettings>,
      options?: { save?: boolean },
    ) => {
      const previousScopeRouting = downloadClientRoutingByScope[scope] ?? {};
      const currentRouting =
        previousScopeRouting[clientId] ?? DOWNLOAD_CLIENT_ROUTING_EMPTY;
      const nextRouting = { ...currentRouting, ...nextValue };
      const nextScopeRouting = {
        ...previousScopeRouting,
        [clientId]: nextRouting,
      };
      const previousOrder = downloadClientRoutingOrderByScope[scope] ?? [];
      const nextOrder = previousOrder.includes(clientId)
        ? previousOrder
        : [...previousOrder, clientId];

      setDownloadClientRoutingByScope((previous) => ({
        ...previous,
        [scope]: nextScopeRouting,
      }));
      if (!previousOrder.includes(clientId)) {
        setDownloadClientRoutingOrderByScope((previous) => ({
          ...previous,
          [scope]: nextOrder,
        }));
      }
      if (options?.save === false) {
        return;
      }

      setMutatingDownloadClientRoutingScopes((previous) => {
        const next = new Set(previous);
        next.add(scope);
        return next;
      });
      try {
        const { data, error } = await client
          .mutation(updateDownloadClientRoutingMutation, {
            input: {
              scope,
              entries: serializeDownloadClientRoutingEntries(
                settingsDownloadClients,
                nextScopeRouting,
                nextOrder,
              ),
            },
          })
          .toPromise();
        if (error) throw error;

        const saved = buildDownloadClientRoutingState(
          settingsDownloadClients,
          data?.updateDownloadClientRouting ?? [],
        );
        setDownloadClientRoutingByScope((previous) => ({
          ...previous,
          [scope]: saved.routing,
        }));
        setDownloadClientRoutingOrderByScope((previous) => ({
          ...previous,
          [scope]: saved.order,
        }));
        const clientName =
          settingsDownloadClients.find((entry) => entry.id === clientId)
            ?.name ?? t("label.unknown");
        setGlobalStatus(
          t("settings.downloadClientRoutingSavedFor", { name: clientName }),
          { level: "SUCCESS" },
        );
      } catch (error) {
        setDownloadClientRoutingByScope((previous) => ({
          ...previous,
          [scope]: previousScopeRouting,
        }));
        setDownloadClientRoutingOrderByScope((previous) => ({
          ...previous,
          [scope]: previousOrder,
        }));
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.failedToUpdate"), t),
          { level: "ERROR" },
        );
      } finally {
        setMutatingDownloadClientRoutingScopes((previous) => {
          const next = new Set(previous);
          next.delete(scope);
          return next;
        });
      }
    },
    [
      client,
      downloadClientRoutingByScope,
      downloadClientRoutingOrderByScope,
      setGlobalStatus,
      settingsDownloadClients,
      t,
    ],
  );

  useEffect(() => {
    let cancelled = false;
    const load = async () => {
      try {
        const { data, error } = await client
          .query(
            downloadClientsInitQuery,
            {},
            { requestPolicy: "network-only" },
          )
          .toPromise();
        if (error && !data?.downloadClientConfigs) throw error;
        if (cancelled) return;
        const clients: DownloadClientRecord[] =
          data?.downloadClientConfigs || [];
        setSettingsDownloadClients(clients);
        setDownloadClientOrder(clients.map((clientRecord) => clientRecord.id));
        setLocalPathStyle(
          localPathStyleFromRuntimeValue(data?.runtimeInfo?.runtimePathStyle),
        );
        setDownloadClientTypeOptions(
          buildDownloadClientTypeOptions(
            (data?.downloadClientProviderTypes as
              ProviderTypeInfo[] | undefined) ?? [],
          ),
        );
        setProxyConfigs(data?.proxyConfigs || []);
      } catch (error) {
        setDownloadClientTypeOptions(buildDownloadClientTypeOptions([]));
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
          { level: "ERROR" },
        );
      }
    };
    void load();
    return () => {
      cancelled = true;
    };
  }, [client, setGlobalStatus, t]);

  useEffect(() => {
    if (providerCatalogVersion === providerCatalogVersionRef.current) {
      return;
    }

    providerCatalogVersionRef.current = providerCatalogVersion;
    void refreshProviderTypes().catch((error: unknown) => {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
        { level: "ERROR" },
      );
    });
  }, [providerCatalogVersion, refreshProviderTypes, setGlobalStatus, t]);

  useEffect(() => {
    if (editingDownloadClientId) {
      return;
    }

    setDownloadClientDraft((prev) => {
      const normalizedClientType = normalizeDownloadClientType(prev.clientType);
      const configuredOption =
        downloadClientTypeOptions.find(
          (option) => option.value === normalizedClientType,
        ) ?? null;
      const nextOption =
        configuredOption ?? downloadClientTypeOptions[0] ?? null;

      if (!nextOption) {
        return prev;
      }

      const previousLabel = configuredOption?.label ?? prev.clientType.trim();
      const shouldAutofillName =
        prev.name.trim().length === 0 || prev.name === previousLabel;
      const nextClientType = configuredOption
        ? prev.clientType
        : nextOption.value;
      const nextName = shouldAutofillName ? nextOption.label : prev.name;

      if (nextClientType === prev.clientType && nextName === prev.name) {
        return prev;
      }

      return {
        ...prev,
        clientType: nextClientType,
        name: nextName,
      };
    });
  }, [downloadClientTypeOptions, editingDownloadClientId]);

  const availableDownloadClientTypeOptions = useMemo(
    () =>
      ensureDownloadClientTypeOption(
        downloadClientTypeOptions,
        downloadClientDraft.clientType,
      ),
    [downloadClientDraft.clientType, downloadClientTypeOptions],
  );

  const selectedDownloadClientLabel = useMemo(() => {
    const normalizedClientType = normalizeDownloadClientType(
      downloadClientDraft.clientType,
      "",
    );
    const configuredClientLabel = downloadClientDraft.clientType.trim();
    return (
      availableDownloadClientTypeOptions.find(
        (option) => option.value === normalizedClientType,
      )?.label ??
      (configuredClientLabel || "Download client")
    );
  }, [availableDownloadClientTypeOptions, downloadClientDraft.clientType]);
  const selectedDownloadClientConfigFields = useMemo(() => {
    const normalizedClientType = normalizeDownloadClientType(
      downloadClientDraft.clientType,
      "",
    );
    return (
      availableDownloadClientTypeOptions.find(
        (option) => option.value === normalizedClientType,
      )?.configFields ?? []
    );
  }, [availableDownloadClientTypeOptions, downloadClientDraft.clientType]);
  const selectedDownloadClientIsHostless = useMemo(
    () =>
      isHostlessDownloadClient(
        downloadClientDraft.clientType,
        availableDownloadClientTypeOptions,
      ),
    [availableDownloadClientTypeOptions, downloadClientDraft.clientType],
  );
  const editingStoredSecretKeys = useMemo(
    () =>
      new Set<string>(
        settingsDownloadClients.find(
          (downloadClient) => downloadClient.id === editingDownloadClientId,
        )?.storedSecretKeys ?? [],
      ),
    [settingsDownloadClients, editingDownloadClientId],
  );
  // The saved values a save compares against, so only a value the operator
  // cleared is sent empty. A new client has none.
  const editingSavedConfigValues = useMemo(() => {
    const record = settingsDownloadClients.find(
      (downloadClient) => downloadClient.id === editingDownloadClientId,
    );
    return record ? providerConfigValuesToRecord(record.config) : {};
  }, [settingsDownloadClients, editingDownloadClientId]);

  const openCreateEditor = useCallback(() => {
    resetDownloadClientDraft();
    setEditorMode("create");
    setIsEditorOpen(true);
    setAwaitingBaselineSync(true);
  }, [resetDownloadClientDraft]);

  // Refuses a blank required field before anything is sent, naming the field by
  // its label and marking it.
  const refuseMissingConfigField = (draft: DownloadClientDraft): boolean => {
    const missing = findMissingRequiredDownloadClientConfigField(
      draft,
      selectedDownloadClientConfigFields,
      editingStoredSecretKeys,
    );
    setMissingConfigFieldKey(missing?.key ?? null);
    if (!missing) {
      return false;
    }
    const [shown = missing] = localizedDownloadClientConfigFields(
      draft.clientType,
      [missing],
      t,
    );
    setGlobalStatus(
      t("validation.fieldRequired", {
        field: translateProviderConfigText(shown.label, t),
      }),
      {
        ...FORM_VALIDATION_STATUS,
        toastId: DOWNLOAD_CLIENT_TEST_FAILED_TOAST_ID,
      },
    );
    return true;
  };

  const submitDownloadClient = async (
    event: React.FormEvent<HTMLFormElement>,
  ) => {
    event.preventDefault();
    // Parse on save: a URL pasted into the host box is taken apart into the
    // host, port, URL-base and SSL fields, and the form is put back with them
    // so the operator sees where their address went.
    const { draft, ...saveFields } = buildDownloadClientSaveFields(
      downloadClientDraft,
      selectedDownloadClientConfigFields,
      editingStoredSecretKeys,
      editingSavedConfigValues,
      selectedDownloadClientIsHostless,
    );
    setDownloadClientDraft(draft);
    const payload = {
      ...saveFields,
      proxyConfigId: draft.proxyConfigId,
      isEnabled: draft.isEnabled,
    };

    if (!payload.name || (!payload.host && !selectedDownloadClientIsHostless)) {
      const message = t("settings.downloadClientValidation");
      setGlobalStatus(message, FORM_VALIDATION_STATUS);
      return;
    }

    if (refuseMissingConfigField(draft)) {
      return;
    }

    setMutatingDownloadClientId(editingDownloadClientId || "new");
    try {
      if (
        isBuiltInDownloadClientType(payload.clientType) &&
        downloadClientIsTestedOnSave(
          payload.clientType,
          draft.apiKey,
          editingStoredSecretKeys,
        )
      ) {
        await runConnectionFeedback({
          setGlobalStatus,
          t,
          failureToastId: DOWNLOAD_CLIENT_TEST_FAILED_TOAST_ID,
          startMessage: t("status.testingDownloadClient", {
            client: selectedDownloadClientLabel,
          }),
          successMessage: t("status.downloadClientConnectionTestPassed", {
            client: selectedDownloadClientLabel,
          }),
          failureFallbackMessage: t(
            "status.downloadClientConnectionTestFailed",
            {
              client: selectedDownloadClientLabel,
            },
          ),
          announceSuccess: false,
          run: async () => {
            const { data: testData, error: testError } = await client
              .mutation(testDownloadClientConnectionMutation, {
                input: buildDownloadClientConnectionTestInput(
                  editingDownloadClientId,
                  payload.clientType,
                  payload.config,
                  payload.proxyConfigId,
                ),
              })
              .toPromise();
            if (testError) throw testError;
            const validation = testData?.testDownloadClientConnection;
            if (validation?.status !== "ok") {
              throw new Error(
                validation?.message ??
                  t("status.downloadClientConnectionTestFailed", {
                    client: selectedDownloadClientLabel,
                  }),
              );
            }
          },
        });
      }

      if (editingDownloadClientId) {
        const { error } = await client
          .mutation(updateDownloadClientMutation, {
            input: {
              id: editingDownloadClientId,
              name: payload.name,
              clientType: payload.clientType,
              config: payload.config,
              ...buildDownloadClientProxyUpdateInput(payload.proxyConfigId),
              isEnabled: payload.isEnabled,
            },
          })
          .toPromise();
        if (error) throw error;
        setGlobalStatus(t("status.downloadClientUpdated"), {
          level: "SUCCESS",
        });
      } else {
        const { error } = await client
          .mutation(createDownloadClientMutation, {
            input: {
              name: payload.name,
              clientType: payload.clientType,
              config: payload.config,
              ...buildDownloadClientProxyCreateInput(payload.proxyConfigId),
              isEnabled: payload.isEnabled,
            },
          })
          .toPromise();
        if (error) throw error;
        setGlobalStatus(t("status.downloadClientCreated"), {
          level: "SUCCESS",
        });
      }
      resetDownloadClientDraft();
      setIsEditorOpen(false);
      setEditorMode("create");
      setAwaitingBaselineSync(true);
      void onDownloadClientsChanged?.();
      await refreshDownloadClients();
    } catch (error) {
      if (!isReportedConnectionFeedbackError(error)) {
        const message = getDownloadClientErrorMessage(
          error,
          t("status.failedToUpdate"),
        );
        setGlobalStatus(message, { level: "ERROR" });
      }
    } finally {
      setMutatingDownloadClientId(null);
    }
  };

  const testDownloadClientConnection = async () => {
    // The test dials what a save would store, so it normalizes the same way.
    const draft = normalizeDownloadClientDraft(downloadClientDraft);
    setDownloadClientDraft(draft);
    const payload = {
      clientType: normalizeDownloadClientType(draft.clientType),
      config: buildDownloadClientConfigValues(
        draft,
        selectedDownloadClientConfigFields,
        editingStoredSecretKeys,
        editingSavedConfigValues,
        selectedDownloadClientIsHostless,
      ),
      proxyConfigId: draft.proxyConfigId,
    };

    const blocker = downloadClientConnectionTestBlocker(
      draft,
      selectedDownloadClientIsHostless,
    );
    if (blocker) {
      setGlobalStatus(t(blocker), FORM_VALIDATION_STATUS);
      return;
    }
    if (refuseMissingConfigField(draft)) {
      return;
    }

    setIsTestingDownloadClientConnection(true);
    try {
      await runConnectionFeedback({
        setGlobalStatus,
        t,
        successToastId: DOWNLOAD_CLIENT_TEST_PASSED_TOAST_ID,
        failureToastId: DOWNLOAD_CLIENT_TEST_FAILED_TOAST_ID,
        startMessage: t("status.testingDownloadClient", {
          client: selectedDownloadClientLabel,
        }),
        successMessage: t("status.downloadClientConnectionTestPassed", {
          client: selectedDownloadClientLabel,
        }),
        failureFallbackMessage: t("status.downloadClientConnectionTestFailed", {
          client: selectedDownloadClientLabel,
        }),
        run: async () => {
          const { data: testData, error: testError } = await client
            .mutation(testDownloadClientConnectionMutation, {
              input: buildDownloadClientConnectionTestInput(
                editingDownloadClientId,
                payload.clientType,
                payload.config,
                payload.proxyConfigId,
              ),
            })
            .toPromise();
          if (testError) throw testError;
          const validation = testData?.testDownloadClientConnection;
          if (validation?.status !== "ok") {
            throw new Error(
              validation?.message ??
                t("status.downloadClientConnectionTestFailed", {
                  client: selectedDownloadClientLabel,
                }),
            );
          }
        },
      });
    } catch {
      // Connection feedback is already surfaced through the shared helper.
    } finally {
      setIsTestingDownloadClientConnection(false);
    }
  };

  const moveDownloadClient = useCallback(
    async (clientId: string, direction: "up" | "down") => {
      if (isSavingOrder) {
        return;
      }

      const currentOrder =
        downloadClientOrder.length > 0
          ? downloadClientOrder
          : settingsDownloadClients.map((downloadClient) => downloadClient.id);
      const index = currentOrder.indexOf(clientId);
      if (index < 0) {
        return;
      }

      const nextIndex = direction === "up" ? index - 1 : index + 1;
      if (nextIndex < 0 || nextIndex >= currentOrder.length) {
        return;
      }

      const nextOrder = [...currentOrder];
      [nextOrder[index], nextOrder[nextIndex]] = [
        nextOrder[nextIndex],
        nextOrder[index],
      ];
      setDownloadClientOrder(nextOrder);
      setIsSavingOrder(true);

      try {
        const { error } = await client
          .mutation(reorderDownloadClientsMutation, {
            input: { ids: nextOrder },
          })
          .toPromise();
        if (error) {
          throw error;
        }
        await refreshDownloadClients();
      } catch (error) {
        setDownloadClientOrder(currentOrder);
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.failedToUpdate"), t),
          { level: "ERROR" },
        );
      } finally {
        setIsSavingOrder(false);
      }
    },
    [
      client,
      downloadClientOrder,
      isSavingOrder,
      refreshDownloadClients,
      setGlobalStatus,
      settingsDownloadClients,
      t,
    ],
  );

  const editDownloadClient = useCallback(
    (downloadClient: DownloadClientRecord) => {
      setEditingDownloadClientId(downloadClient.id);
      setDownloadClientDraft(
        buildDownloadClientDraftFromRecord(downloadClient),
      );
      setGlobalStatus(
        t("status.editingDownloadClient", { name: downloadClient.name }),
      );
    },
    [setGlobalStatus, t],
  );

  const openEditEditor = useCallback(
    (downloadClient: DownloadClientRecord) => {
      editDownloadClient(downloadClient);
      setEditorMode("edit");
      setIsEditorOpen(true);
      setAwaitingBaselineSync(true);
    },
    [editDownloadClient],
  );

  // Weaver sent the browser back: say how it went and reopen the client. The
  // address is read once the client is loaded, and cleaned so a reload does
  // not say it again.
  useEffect(() => {
    if (settingsDownloadClients.length === 0) return;
    const outcome = readWeaverLinkReturn(window.location.search);
    if (!outcome) return;
    window.history.replaceState(
      window.history.state,
      "",
      `${window.location.pathname}${outcome.search}`,
    );
    const linked = settingsDownloadClients.find(
      (downloadClient) => downloadClient.id === outcome.clientId,
    );
    if (linked) openEditEditor(linked);
    if (outcome.refusal) {
      setGlobalStatus(t(weaverLinkRefusalKey(outcome.refusal)), {
        level: "ERROR",
      });
    } else {
      setGlobalStatus(t("settings.weaverLinkConnected"), { level: "SUCCESS" });
    }
  }, [openEditEditor, setGlobalStatus, settingsDownloadClients, t]);

  const requestCreateEditor = useCallback(() => {
    if (!isEditorOpen || !isDraftDirty) {
      openCreateEditor();
      return;
    }

    setPendingEditorAction({ type: "create" });
  }, [isDraftDirty, isEditorOpen, openCreateEditor]);

  const requestEditDownloadClient = useCallback(
    (downloadClient: DownloadClientRecord) => {
      if (!isEditorOpen || !isDraftDirty) {
        openEditEditor(downloadClient);
        return;
      }

      setPendingEditorAction({ type: "edit", downloadClient });
    },
    [isDraftDirty, isEditorOpen, openEditEditor],
  );

  const requestCloseEditor = useCallback(() => {
    if (!isEditorOpen) {
      return;
    }

    if (!isDraftDirty) {
      setIsEditorOpen(false);
      setEditorMode("create");
      resetDownloadClientDraft();
      setAwaitingBaselineSync(true);
      return;
    }

    setPendingEditorAction({ type: "close" });
  }, [isDraftDirty, isEditorOpen, resetDownloadClientDraft]);

  const confirmPendingEditorAction = useCallback(() => {
    if (!pendingEditorAction) {
      return;
    }

    if (pendingEditorAction.type === "create") {
      openCreateEditor();
    } else if (pendingEditorAction.type === "edit") {
      openEditEditor(pendingEditorAction.downloadClient);
    } else {
      setIsEditorOpen(false);
      setEditorMode("create");
      resetDownloadClientDraft();
      setAwaitingBaselineSync(true);
    }

    setPendingEditorAction(null);
  }, [
    openCreateEditor,
    openEditEditor,
    pendingEditorAction,
    resetDownloadClientDraft,
  ]);

  const toggleDownloadClientEnabled = useCallback(
    async (downloadClient: DownloadClientRecord) => {
      const nextIsEnabled = !downloadClient.isEnabled;
      setMutatingDownloadClientId(downloadClient.id);
      try {
        const { error } = await client
          .mutation(updateDownloadClientMutation, {
            input: {
              id: downloadClient.id,
              isEnabled: nextIsEnabled,
            },
          })
          .toPromise();
        if (error) throw error;
        setGlobalStatus(t("status.downloadClientUpdated"), {
          level: "SUCCESS",
        });
        void onDownloadClientsChanged?.();
        await refreshDownloadClients();
      } catch (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.failedToUpdate"), t),
          { level: "ERROR" },
        );
      } finally {
        setMutatingDownloadClientId(null);
      }
    },
    [
      client,
      onDownloadClientsChanged,
      refreshDownloadClients,
      setGlobalStatus,
      t,
    ],
  );

  const deleteDownloadClient = useCallback(
    async (downloadClient: DownloadClientRecord) => {
      setPendingDeleteDownloadClient(downloadClient);
    },
    [],
  );

  const confirmDeleteDownloadClient = useCallback(async () => {
    if (!pendingDeleteDownloadClient) {
      return;
    }
    const downloadClient = pendingDeleteDownloadClient;
    setMutatingDownloadClientId(downloadClient.id);
    try {
      const { data, error } = await client
        .mutation(deleteDownloadClientMutation, {
          id: downloadClient.id,
        })
        .toPromise();
      if (error) throw error;
      const clearedIndexerMappingCount =
        data?.deleteDownloadClientConfig?.clearedIndexerMappingCount ?? 0;
      void onDownloadClientsChanged?.();
      await refreshDownloadClients();
      setGlobalStatus(
        t("status.downloadClientDeletedWithMappings", {
          name: downloadClient.name,
          count: clearedIndexerMappingCount,
        }),
        { level: "SUCCESS" },
      );
      if (editingDownloadClientId === downloadClient.id) {
        resetDownloadClientDraft();
        setIsEditorOpen(false);
        setEditorMode("create");
        setAwaitingBaselineSync(true);
      }
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToDelete"), t),
        { level: "ERROR" },
      );
    } finally {
      setMutatingDownloadClientId(null);
      setPendingDeleteDownloadClient(null);
    }
  }, [
    client,
    editingDownloadClientId,
    pendingDeleteDownloadClient,
    onDownloadClientsChanged,
    refreshDownloadClients,
    resetDownloadClientDraft,
    setGlobalStatus,
    t,
  ]);

  return (
    <>
      {pluginsTarget
        ? createPortal(
            <FilteredPluginList
              family="DOWNLOAD_CLIENT"
              catalogVersion={providerCatalogVersion}
              extraPluginTypes={DOWNLOAD_CLIENT_ADJACENT_PLUGIN_TYPES}
              refreshProviderOptions={refreshProviderTypes}
            />,
            pluginsTarget,
          )
        : null}
      <SettingsDownloadClientsSection
        editingDownloadClientId={editingDownloadClientId}
        downloadClientTypeOptions={availableDownloadClientTypeOptions}
        downloadClientDraft={downloadClientDraft}
        setDownloadClientDraft={setDownloadClientDraft}
        proxyConfigs={proxyConfigs}
        submitDownloadClient={submitDownloadClient}
        testDownloadClientConnection={testDownloadClientConnection}
        isTestingDownloadClientConnection={isTestingDownloadClientConnection}
        mutatingDownloadClientId={mutatingDownloadClientId}
        resetDownloadClientDraft={requestCloseEditor}
        settingsDownloadClients={settingsDownloadClients}
        downloadClientRoutingByScope={downloadClientRoutingByScope}
        downloadClientRoutingLoaded={downloadClientRoutingLoaded}
        downloadClientRoutingLoading={downloadClientRoutingLoading}
        mutatingDownloadClientRoutingScopes={
          mutatingDownloadClientRoutingScopes
        }
        loadDownloadClientRouting={loadDownloadClientRouting}
        updateDownloadClientRoutingForScope={
          updateDownloadClientRoutingForScope
        }
        editDownloadClient={requestEditDownloadClient}
        toggleDownloadClientEnabled={toggleDownloadClientEnabled}
        deleteDownloadClient={deleteDownloadClient}
        downloadClientOrder={downloadClientOrder}
        moveDownloadClient={moveDownloadClient}
        isSavingOrder={isSavingOrder}
        isEditorOpen={isEditorOpen}
        editorMode={editorMode}
        localPathStyle={localPathStyle}
        startCreateDownloadClient={requestCreateEditor}
        weaverLink={
          editingDownloadClientId ? (
            <WeaverLinkPanel
              key={editingDownloadClientId}
              clientId={editingDownloadClientId}
              hasUnsavedChanges={isDraftDirty}
              onLinkedChange={handleWeaverLinkedChange}
            />
          ) : (
            <p className="text-xs text-muted-foreground">
              {t("settings.weaverLinkAfterSaving")}
            </p>
          )
        }
        isWeaverLinked={
          editingDownloadClientId !== null &&
          linkedWeaverId === editingDownloadClientId
        }
        onDownloadClientTypeChanged={handleDownloadClientTypeChanged}
        missingConfigFieldKey={missingConfigFieldKey}
      />
      <ConfirmDialog
        open={pendingEditorAction !== null}
        title={t("settings.downloadClientConfirmDiscardTitle")}
        description={t("settings.downloadClientConfirmDiscardDescription")}
        confirmLabel={
          pendingEditorAction?.type === "create"
            ? t("settings.downloadClientCreateNew")
            : pendingEditorAction?.type === "edit"
              ? t("label.edit")
              : t("label.discard")
        }
        cancelLabel={t("label.cancel")}
        confirmButtonId="settings-download-client-editor-action-confirm"
        cancelButtonId="settings-download-client-editor-action-cancel"
        isBusy={mutatingDownloadClientId !== null}
        onConfirm={confirmPendingEditorAction}
        onCancel={() => setPendingEditorAction(null)}
      />
      <ConfirmDialog
        open={pendingDeleteDownloadClient !== null}
        contentId="settings-download-client-delete-dialog"
        title={t("label.delete")}
        description={
          pendingDeleteDownloadClient
            ? t("settings.downloadClientDeleteConfirmDescription", {
                name: pendingDeleteDownloadClient.name,
              })
            : ""
        }
        confirmLabel={t("label.delete")}
        cancelLabel={t("label.cancel")}
        confirmButtonId="settings-download-client-delete-confirm"
        cancelButtonId="settings-download-client-delete-cancel"
        isBusy={mutatingDownloadClientId !== null}
        onConfirm={confirmDeleteDownloadClient}
        onCancel={() => setPendingDeleteDownloadClient(null)}
      />
    </>
  );
}
