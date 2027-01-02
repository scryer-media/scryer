import { userFacingGraphQlErrorMessage } from "../../../lib/graphql/error-message.ts";
import { type FormEvent, useCallback, useEffect, useState } from "react";
import { ConfirmDialog } from "@/components/common/confirm-dialog";
import {
  ProxyTestForm,
  type ProxyUrlTestResult,
} from "@/components/views/settings/proxy-test-form";
import { SettingsProxiesSection } from "@/components/views/settings/settings-proxies-section";
import { useClient } from "urql";
import { useTranslate } from "@/lib/context/translate-context";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import type {
  ProxyDraft,
  ProxyProviderTypeValue,
  ProxyRecord,
} from "@/lib/types";
import {
  PROXY_DEFAULT_BASE_URLS,
  PROXY_INITIAL_DRAFT,
  WIREGUARD_MTU_MAX,
  WIREGUARD_MTU_MIN,
  formatTunnelList,
  isSshTunnelProxyProvider,
  isWireguardProxyProvider,
  looksLikeWireguardKey,
  normalizeProxyDraft,
  splitTunnelList,
  supportsProxyRemoteDns,
} from "@/lib/types";
import {
  buildCreateProxyInput,
  buildUpdateProxyInput,
} from "@/lib/utils/settings-mutation-inputs";
import { parseWireguardConfig } from "@/lib/utils/wireguard-config";
import { copyText, selectFieldById } from "@/lib/utils/clipboard";
import { proxyConfigsQuery } from "@/lib/graphql/queries";
import {
  createProxyConfigMutation,
  deleteProxyConfigMutation,
  resetProxyHostKeyMutation,
  testProxyConfigMutation,
  updateProxyConfigMutation,
} from "@/lib/graphql/mutations";
import { FORM_VALIDATION_STATUS } from "@/lib/utils/status-toast";

export function SettingsProxiesContainer() {
  const setGlobalStatus = useGlobalStatus();
  const t = useTranslate();
  const client = useClient();
  const [proxyConfigs, setProxyConfigs] = useState<ProxyRecord[]>([]);
  const [editingProxyId, setEditingProxyId] = useState<string | null>(null);
  const [isProxyEditorOpen, setIsProxyEditorOpen] = useState(false);
  const [mutatingProxyId, setMutatingProxyId] = useState<string | null>(null);
  const [testingProxyId, setTestingProxyId] = useState<string | null>(null);
  const [pendingTestProxy, setPendingTestProxy] = useState<ProxyRecord | null>(
    null,
  );
  const [resettingHostKeyProxyId, setResettingHostKeyProxyId] = useState<
    string | null
  >(null);
  const [pendingDeleteProxy, setPendingDeleteProxy] =
    useState<ProxyRecord | null>(null);
  const [pendingHostKeyResetProxy, setPendingHostKeyResetProxy] =
    useState<ProxyRecord | null>(null);
  const [proxyDraft, setProxyDraft] = useState<ProxyDraft>(() => ({
    ...PROXY_INITIAL_DRAFT,
  }));

  const refreshProxyConfigs = useCallback(async () => {
    try {
      const { data, error } = await client
        .query(proxyConfigsQuery, {}, { requestPolicy: "network-only" })
        .toPromise();
      if (error) throw error;
      setProxyConfigs(data?.proxyConfigs || []);
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
        { level: "ERROR" },
      );
    }
  }, [client, setGlobalStatus, t]);

  useEffect(() => {
    void refreshProxyConfigs();
  }, [refreshProxyConfigs]);

  const resetProxyDraft = useCallback(() => {
    setEditingProxyId(null);
    setIsProxyEditorOpen(false);
    setProxyDraft({ ...PROXY_INITIAL_DRAFT });
  }, []);

  const editProxy = useCallback(
    (proxy: ProxyRecord) => {
      setEditingProxyId(proxy.id);
      setIsProxyEditorOpen(true);
      setProxyDraft({
        ...PROXY_INITIAL_DRAFT,
        // Kept verbatim rather than coerced to a known value: the provider is
        // immutable while editing, and relabelling a row from a newer server
        // as something else would be a lie.
        providerType: proxy.providerType as ProxyProviderTypeValue,
        name: proxy.name,
        baseUrl: proxy.baseUrl,
        requestTimeoutSeconds: proxy.requestTimeoutSeconds,
        // Secrets are write-only: they are never read back, so the editor
        // opens blank, meaning "leave the stored secret alone".
        hasStoredCredentials: proxy.hasCredentials,
        hasStoredPrivateKey: proxy.hasPrivateKey,
        hasStoredPresharedKey: proxy.hasPresharedKey,
        // The peer's key and the two lists are not secrets, so they come back
        // in full and the editor shows what is actually stored.
        peerPublicKey: proxy.peerPublicKey ?? "",
        tunnelAddresses: formatTunnelList(proxy.tunnelAddresses),
        tunnelDnsServers: formatTunnelList(proxy.tunnelDnsServers),
        tunnelMtu: proxy.tunnelMtu === null ? "" : String(proxy.tunnelMtu),
        hasStoredTunnelMtu: proxy.tunnelMtu !== null,
        tunnelKeepaliveSeconds:
          proxy.tunnelKeepaliveSeconds === null
            ? ""
            : String(proxy.tunnelKeepaliveSeconds),
        hasStoredTunnelKeepaliveSeconds: proxy.tunnelKeepaliveSeconds !== null,
        reachThroughProxyConfigId: proxy.reachThroughProxyConfigId ?? "",
        remoteDns: proxy.remoteDns,
        isEnabled: proxy.isEnabled,
      });
      setGlobalStatus(t("status.editingProxy", { name: proxy.name }));
    },
    [setGlobalStatus, t],
  );

  const startCreateProxy = useCallback(() => {
    setEditingProxyId(null);
    setProxyDraft({ ...PROXY_INITIAL_DRAFT });
    setIsProxyEditorOpen(true);
  }, []);

  const changeProxyProvider = useCallback(
    (providerType: ProxyProviderTypeValue) => {
      setProxyDraft((prev) => {
        if (prev.providerType === providerType) {
          return prev;
        }
        const previousDefault = PROXY_DEFAULT_BASE_URLS[prev.providerType];
        return {
          ...prev,
          providerType,
          // Only reseed a URL the operator has not customized; a typed value
          // survives so switching provider by accident costs nothing.
          baseUrl:
            prev.baseUrl.trim() === "" || prev.baseUrl === previousDefault
              ? PROXY_DEFAULT_BASE_URLS[providerType]
              : prev.baseUrl,
          // Fields the new provider rejects must not linger in the draft.
          username: "",
          password: "",
          clearCredentials: false,
          privateKey: "",
          privateKeyPassphrase: "",
          clearPrivateKey: false,
          peerPublicKey: "",
          presharedKey: "",
          clearPresharedKey: false,
          tunnelAddresses: "",
          tunnelDnsServers: "",
          tunnelMtu: "",
          tunnelKeepaliveSeconds: "",
          reachThroughProxyConfigId: "",
          remoteDns: supportsProxyRemoteDns(providerType)
            ? prev.remoteDns
            : false,
        };
      });
    },
    [],
  );

  /**
   * WireGuard's own rules, in the order the workflow checks them. The 44-char
   * base64 shape is a cheap pre-check used only to say something useful about
   * a key that is obviously wrong — the backend parses it and stays the
   * authority on whether it is usable.
   */
  const wireguardValidationMessage = useCallback(
    (draft: ProxyDraft): string | null => {
      const privateKey = draft.privateKey.trim();
      const keepsPrivateKey =
        draft.hasStoredPrivateKey && !draft.clearPrivateKey;
      if (privateKey === "" && !keepsPrivateKey) {
        return t("settings.proxyValidationWireguardPrivateKey");
      }
      if (privateKey !== "" && !looksLikeWireguardKey(privateKey)) {
        return t("settings.proxyValidationWireguardKeyShape", {
          field: t("settings.proxyPrivateKey"),
        });
      }
      const peerPublicKey = draft.peerPublicKey.trim();
      if (peerPublicKey === "") {
        return t("settings.proxyValidationWireguardPeerPublicKey");
      }
      if (!looksLikeWireguardKey(peerPublicKey)) {
        return t("settings.proxyValidationWireguardKeyShape", {
          field: t("settings.proxyPeerPublicKey"),
        });
      }
      const presharedKey = draft.presharedKey.trim();
      if (presharedKey !== "" && !looksLikeWireguardKey(presharedKey)) {
        return t("settings.proxyValidationWireguardKeyShape", {
          field: t("settings.proxyPresharedKey"),
        });
      }
      if (splitTunnelList(draft.tunnelAddresses).length === 0) {
        return t("settings.proxyValidationWireguardAddresses");
      }
      const mtu = draft.tunnelMtu.trim();
      if (mtu !== "") {
        const parsed = Number.parseInt(mtu, 10);
        if (
          Number.isNaN(parsed) ||
          parsed < WIREGUARD_MTU_MIN ||
          parsed > WIREGUARD_MTU_MAX
        ) {
          return t("settings.proxyValidationWireguardMtu", {
            min: WIREGUARD_MTU_MIN,
            max: WIREGUARD_MTU_MAX,
          });
        }
      }
      const keepalive = draft.tunnelKeepaliveSeconds.trim();
      if (keepalive !== "") {
        const parsed = Number.parseInt(keepalive, 10);
        if (Number.isNaN(parsed) || parsed < 0) {
          return t("settings.proxyValidationWireguardKeepalive");
        }
      }
      return null;
    },
    [t],
  );

  /**
   * The same rules the API enforces, so an obviously unusable tunnel is
   * refused before a round trip: an SSH tunnel needs a username and a private
   * key; a WireGuard tunnel needs both halves of a key pair and
   * at least one address.
   */
  const tunnelValidationMessage = useCallback(
    (draft: ProxyDraft): string | null => {
      if (isSshTunnelProxyProvider(draft.providerType)) {
        const keepsUsername =
          draft.hasStoredCredentials && !draft.clearCredentials;
        if (draft.username.trim() === "" && !keepsUsername) {
          return t("settings.proxyValidationTunnelUsername");
        }
        const keepsPrivateKey =
          draft.hasStoredPrivateKey && !draft.clearPrivateKey;
        const hasAuth = draft.privateKey.trim() !== "" || keepsPrivateKey;
        return hasAuth ? null : t("settings.proxyValidationTunnelAuth");
      }
      if (isWireguardProxyProvider(draft.providerType)) {
        return wireguardValidationMessage(draft);
      }
      return null;
    },
    [t, wireguardValidationMessage],
  );

  /**
   * Fill the form from a pasted or uploaded `wg-quick` configuration.
   *
   * The whole file is the unit an operator is handed, so reading it beats
   * transcribing eight fields out of it by hand. Only the fields the file
   * actually names are replaced: a name already typed, and the enabled and
   * timeout settings, survive the import.
   */
  const importWireguardConfig = useCallback(
    (text: string): boolean => {
      const parsed = parseWireguardConfig(text);
      if (!parsed) {
        setGlobalStatus(
          t("status.proxyImportConfigUnreadable"),
          FORM_VALIDATION_STATUS,
        );
        return false;
      }
      setProxyDraft((prev) => {
        // A file without an `Endpoint` leaves a typed one alone, but must not
        // leave another provider's default behind on a row that is now a
        // WireGuard tunnel. Same rule the provider switch uses.
        const previousDefault = PROXY_DEFAULT_BASE_URLS[prev.providerType];
        const keptBaseUrl =
          prev.baseUrl.trim() === "" || prev.baseUrl === previousDefault
            ? PROXY_DEFAULT_BASE_URLS.wireguard
            : prev.baseUrl;
        return normalizeProxyDraft({
          ...prev,
          providerType: "wireguard",
          baseUrl: parsed.endpoint || keptBaseUrl,
          privateKey: parsed.privateKey || prev.privateKey,
          clearPrivateKey: parsed.privateKey ? false : prev.clearPrivateKey,
          peerPublicKey: parsed.peerPublicKey || prev.peerPublicKey,
          presharedKey: parsed.presharedKey || prev.presharedKey,
          clearPresharedKey: parsed.presharedKey
            ? false
            : prev.clearPresharedKey,
          tunnelAddresses: parsed.tunnelAddresses || prev.tunnelAddresses,
          tunnelDnsServers: parsed.tunnelDnsServers || prev.tunnelDnsServers,
          tunnelMtu: parsed.tunnelMtu || prev.tunnelMtu,
          tunnelKeepaliveSeconds:
            parsed.tunnelKeepaliveSeconds || prev.tunnelKeepaliveSeconds,
        });
      });
      // One message, so the operator learns in the same breath what was filled
      // in and what the file said that a tunnel proxy cannot honour.
      const notes = [t("status.proxyImportConfigFilled")];
      if (parsed.peerCount > 1) {
        notes.push(
          t("status.proxyImportConfigFirstPeer", { count: parsed.peerCount }),
        );
      }
      if (parsed.ignored.length > 0) {
        notes.push(
          t("status.proxyImportConfigIgnored", {
            keys: parsed.ignored.join(", "),
          }),
        );
      }
      setGlobalStatus(
        notes.join(" "),
        parsed.peerCount > 1 ? { level: "WARNING" } : undefined,
      );
      return true;
    },
    [setGlobalStatus, t],
  );

  const submitProxy = useCallback(
    async (event: FormEvent<HTMLFormElement>) => {
      event.preventDefault();
      // Parse on save: the draft is cleaned once, the form is put back with
      // what was actually parsed, and both the validation below and the payload
      // builders then see exactly the values that will be stored.
      const draft = normalizeProxyDraft(proxyDraft);
      setProxyDraft(draft);
      const name = draft.name.trim();
      const baseUrl = draft.baseUrl.trim();
      if (!name || !baseUrl) {
        setGlobalStatus(t("settings.proxyValidation"), FORM_VALIDATION_STATUS);
        return;
      }
      const tunnelProblem = tunnelValidationMessage(draft);
      if (tunnelProblem) {
        setGlobalStatus(tunnelProblem, FORM_VALIDATION_STATUS);
        return;
      }

      setMutatingProxyId(editingProxyId || "new");
      try {
        if (editingProxyId) {
          const { error } = await client
            .mutation(updateProxyConfigMutation, {
              input: buildUpdateProxyInput(editingProxyId, draft),
            })
            .toPromise();
          if (error) throw error;
          setGlobalStatus(t("status.proxyUpdated"), { level: "SUCCESS" });
        } else {
          const { error } = await client
            .mutation(createProxyConfigMutation, {
              input: buildCreateProxyInput(draft),
            })
            .toPromise();
          if (error) throw error;
          setGlobalStatus(t("status.proxyCreated"), { level: "SUCCESS" });
        }
        resetProxyDraft();
        await refreshProxyConfigs();
      } catch (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.failedToUpdate"), t),
          { level: "ERROR" },
        );
      } finally {
        setMutatingProxyId(null);
      }
    },
    [
      client,
      editingProxyId,
      proxyDraft,
      refreshProxyConfigs,
      resetProxyDraft,
      setGlobalStatus,
      t,
      tunnelValidationMessage,
    ],
  );

  const testProxy = useCallback(
    async (proxy: ProxyRecord, url: string): Promise<ProxyUrlTestResult> => {
      setTestingProxyId(proxy.id);
      try {
        const { data, error } = await client
          .mutation(testProxyConfigMutation, { id: proxy.id, url })
          .toPromise();
        if (error) throw error;
        const result = data?.testProxyConfig;
        if (!result) throw new Error(t("status.proxyTestFailed"));
        await refreshProxyConfigs();
        return result;
      } finally {
        setTestingProxyId(null);
      }
    },
    [client, refreshProxyConfigs, t],
  );

  const deleteProxy = useCallback((proxy: ProxyRecord) => {
    setPendingDeleteProxy(proxy);
  }, []);

  /**
   * The tunnel's own public key is the one value the operator has to carry
   * back to their WireGuard server, so it gets a copy button, reported
   * through the page's own status line.
   */
  const copyTunnelPublicKey = useCallback(
    async (publicKey: string) => {
      if (await copyText(publicKey)) {
        setGlobalStatus(t("status.proxyTunnelPublicKeyCopied"));
      } else {
        // Selected, so the user's own copy keystroke is the next step.
        selectFieldById("settings-indexer-proxy-tunnel-public-key-value");
        setGlobalStatus(t("status.copyFailedSelected"), { level: "ERROR" });
      }
    },
    [setGlobalStatus, t],
  );

  const confirmDeleteProxy = useCallback(async () => {
    if (!pendingDeleteProxy) {
      return;
    }
    const proxy = pendingDeleteProxy;
    setMutatingProxyId(proxy.id);
    try {
      const { error } = await client
        .mutation(deleteProxyConfigMutation, { id: proxy.id })
        .toPromise();
      if (error) throw error;
      setGlobalStatus(t("status.proxyDeleted", { name: proxy.name }), {
        level: "SUCCESS",
      });
      if (editingProxyId === proxy.id) {
        resetProxyDraft();
      }
      await refreshProxyConfigs();
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToDelete"), t),
        { level: "ERROR" },
      );
    } finally {
      setMutatingProxyId(null);
      setPendingDeleteProxy(null);
    }
  }, [
    client,
    editingProxyId,
    pendingDeleteProxy,
    refreshProxyConfigs,
    resetProxyDraft,
    setGlobalStatus,
    t,
  ]);

  const confirmResetHostKey = useCallback(async () => {
    if (!pendingHostKeyResetProxy) {
      return;
    }
    const proxy = pendingHostKeyResetProxy;
    setResettingHostKeyProxyId(proxy.id);
    try {
      const { error } = await client
        .mutation(resetProxyHostKeyMutation, { id: proxy.id })
        .toPromise();
      if (error) throw error;
      setGlobalStatus(t("status.proxyHostKeyReset", { name: proxy.name }));
      await refreshProxyConfigs();
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToUpdate"), t),
        { level: "ERROR" },
      );
    } finally {
      setResettingHostKeyProxyId(null);
      setPendingHostKeyResetProxy(null);
    }
  }, [
    client,
    pendingHostKeyResetProxy,
    refreshProxyConfigs,
    setGlobalStatus,
    t,
  ]);

  return (
    <>
      <SettingsProxiesSection
        proxyConfigs={proxyConfigs}
        proxyDraft={proxyDraft}
        setProxyDraft={setProxyDraft}
        editingProxyId={editingProxyId}
        isProxyEditorOpen={isProxyEditorOpen}
        mutatingProxyId={mutatingProxyId}
        testingProxyId={testingProxyId}
        resettingHostKeyProxyId={resettingHostKeyProxyId}
        submitProxy={submitProxy}
        resetProxyDraft={resetProxyDraft}
        startCreateProxy={startCreateProxy}
        changeProxyProvider={changeProxyProvider}
        editProxy={editProxy}
        importWireguardConfig={importWireguardConfig}
        testProxy={setPendingTestProxy}
        testForm={
          pendingTestProxy && (
            <ProxyTestForm
              key={pendingTestProxy.id}
              proxy={pendingTestProxy}
              onTest={testProxy}
              onClose={() => setPendingTestProxy(null)}
            />
          )
        }
        deleteProxy={deleteProxy}
        requestResetHostKey={setPendingHostKeyResetProxy}
        copyTunnelPublicKey={copyTunnelPublicKey}
      />
      <ConfirmDialog
        open={pendingDeleteProxy !== null}
        contentId="settings-indexer-proxy-delete-dialog"
        title={t("label.delete")}
        description={
          pendingDeleteProxy
            ? t("settings.proxyDeleteConfirmDescription", {
                name: pendingDeleteProxy.name,
              })
            : ""
        }
        confirmLabel={t("label.delete")}
        cancelLabel={t("label.cancel")}
        confirmButtonId="settings-indexer-proxy-delete-confirm"
        cancelButtonId="settings-indexer-proxy-delete-cancel"
        isBusy={mutatingProxyId !== null}
        onConfirm={confirmDeleteProxy}
        onCancel={() => setPendingDeleteProxy(null)}
      />
      <ConfirmDialog
        open={pendingHostKeyResetProxy !== null}
        contentId="settings-indexer-proxy-host-key-reset-dialog"
        title={t("settings.proxyHostKeyReset")}
        description={t("settings.proxyHostKeyResetDescription")}
        confirmLabel={t("settings.proxyHostKeyReset")}
        cancelLabel={t("label.cancel")}
        confirmButtonId="settings-indexer-proxy-host-key-reset-confirm"
        cancelButtonId="settings-indexer-proxy-host-key-reset-cancel"
        isBusy={resettingHostKeyProxyId !== null}
        onConfirm={confirmResetHostKey}
        onCancel={() => setPendingHostKeyResetProxy(null)}
      />
    </>
  );
}
