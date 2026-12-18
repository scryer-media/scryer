import * as React from "react";
import { useClient } from "urql";
import { Panel } from "@/components/common/panel";
import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { LoadingMark } from "@/components/common/loading-mark";
import { usePermissionGroups } from "@/components/containers/settings/permission-groups-container";
import { Button } from "@/components/ui/button";
import { CheckboxField } from "@/components/ui/checkbox";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { MultiSelectDropdown } from "@/components/ui/multi-select-dropdown";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Textarea } from "@/components/ui/textarea";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import {
  addOidcGroupMappingMutation,
  deleteOidcProviderMutation,
  removeOidcGroupMappingMutation,
  saveOidcProviderMutation,
  testOidcProviderMutation,
} from "@/lib/graphql/mutations";
import { oidcSettingsQuery } from "@/lib/graphql/queries";
import type {
  OidcProvider,
  OidcProviderTest,
  OidcSettings,
} from "@/lib/types/settings";
import { selectorId } from "@/lib/utils/dom-ids";
import { PANEL_INSET_CLASS } from "@/lib/utils/panel-styles";

type ProviderDraft = {
  enabled: boolean;
  displayName: string;
  issuer: string;
  clientId: string;
  clientSecret: string;
  requiredGroup: string;
  addNewUsers: boolean;
  startingGroupIds: string[];
  caCertificatePem: string;
  requireSecondFactor: boolean;
};

const EMPTY_DRAFT: ProviderDraft = {
  enabled: true,
  displayName: "",
  issuer: "",
  clientId: "",
  clientSecret: "",
  requiredGroup: "",
  addNewUsers: false,
  startingGroupIds: [],
  caCertificatePem: "",
  requireSecondFactor: false,
};

function draftOf(provider: OidcProvider | null): ProviderDraft {
  if (!provider) return EMPTY_DRAFT;
  return {
    enabled: provider.enabled,
    displayName: provider.displayName,
    issuer: provider.issuer,
    clientId: provider.clientId,
    clientSecret: "",
    requiredGroup: provider.requiredGroup ?? "",
    addNewUsers: provider.addNewUsers,
    startingGroupIds: provider.startingGroupIds,
    caCertificatePem: provider.caCertificatePem ?? "",
    requireSecondFactor: provider.requireSecondFactor,
  };
}

function providerInput(draft: ProviderDraft, groupsClaim: string | null) {
  return {
    displayName: draft.displayName.trim(),
    enabled: draft.enabled,
    issuer: draft.issuer.trim(),
    clientId: draft.clientId.trim(),
    clientSecret: draft.clientSecret || null,
    groupsClaim,
    requiredGroup: draft.requiredGroup.trim() || null,
    addNewUsers: draft.addNewUsers,
    caCertificatePem: draft.caCertificatePem.trim() || null,
    requireSecondFactor: draft.requireSecondFactor,
    startingGroupIds: draft.startingGroupIds,
  };
}

function graphQlReason(error: unknown): string | null {
  const errors = (
    error as {
      graphQLErrors?: Array<{ extensions?: { reason?: unknown; code?: unknown } }>;
    }
  )?.graphQLErrors;
  const extensions = errors?.[0]?.extensions;
  const reason = extensions?.reason ?? extensions?.code;
  return typeof reason === "string" ? reason : null;
}

type TestResult =
  | { state: "passed" }
  | { state: "failed"; reason: string; message: string };

/** The single sign-on provider: its settings, the Test button, and group
 *  mappings. Shown to people who manage users and permissions. */
export function SingleSignOnSettingsPanel() {
  const client = useClient();
  const t = useTranslate();
  const setGlobalStatus = useGlobalStatus();
  const { groups, refreshGroups } = usePermissionGroups();
  const [loading, setLoading] = React.useState(true);
  const [settings, setSettings] = React.useState<OidcSettings | null>(null);
  const [draft, setDraft] = React.useState<ProviderDraft>(EMPTY_DRAFT);
  const [busy, setBusy] = React.useState(false);
  const [testResult, setTestResult] = React.useState<TestResult | null>(null);
  const [mappingProviderGroup, setMappingProviderGroup] = React.useState("");
  const [mappingGroupId, setMappingGroupId] = React.useState("");
  const [deleteOpen, setDeleteOpen] = React.useState(false);
  const provider = settings?.provider ?? null;

  const load = React.useCallback(async () => {
    setLoading(true);
    try {
      const { data, error } = await client
        .query<{ oidcSettings?: OidcSettings }>(
          oidcSettingsQuery,
          {},
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (error) throw error;
      const loaded = data?.oidcSettings ?? null;
      setSettings(loaded);
      setDraft(draftOf(loaded?.provider ?? null));
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
        { level: "ERROR" },
      );
    } finally {
      setLoading(false);
    }
  }, [client, setGlobalStatus, t]);

  React.useEffect(() => {
    void load();
    void refreshGroups();
  }, [load, refreshGroups]);

  const update = <K extends keyof ProviderDraft>(
    key: K,
    value: ProviderDraft[K],
  ) => {
    setDraft((current) => ({ ...current, [key]: value }));
    setTestResult(null);
  };

  const groupName = (groupId: string) =>
    groups.find((entry) => entry.group.id === groupId)?.group.name ?? groupId;

  const handleTest = async () => {
    setBusy(true);
    setTestResult(null);
    try {
      const { data, error } = await client
        .mutation<{ testOidcProvider?: OidcProviderTest }>(
          testOidcProviderMutation,
          { input: providerInput(draft, provider?.groupsClaim ?? null) },
        )
        .toPromise();
      if (error) {
        setTestResult({
          state: "failed",
          reason: graphQlReason(error) ?? "UNKNOWN",
          message: userFacingGraphQlErrorMessage(
            error,
            t("sso.testFailed"),
            t,
          ),
        });
        return;
      }
      const result = data?.testOidcProvider;
      setTestResult(
        result?.ok
          ? { state: "passed" }
          : {
              state: "failed",
              reason: result?.reason ?? "UNKNOWN",
              message: result?.message ?? t("sso.testFailed"),
            },
      );
    } finally {
      setBusy(false);
    }
  };

  const applyProvider = (saved: OidcProvider | undefined) => {
    if (!saved) return;
    setSettings((current) => ({
      callbackUrl: saved.callbackUrl ?? current?.callbackUrl ?? null,
      provider: saved,
    }));
  };

  const handleSave = async () => {
    setBusy(true);
    try {
      const { data, error } = await client
        .mutation<{ saveOidcProvider?: OidcProvider }>(saveOidcProviderMutation, {
          input: providerInput(draft, provider?.groupsClaim ?? null),
        })
        .toPromise();
      if (error) throw error;
      applyProvider(data?.saveOidcProvider);
      setDraft(draftOf(data?.saveOidcProvider ?? null));
      setGlobalStatus(t("sso.saved"));
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToUpdate"), t),
        { level: "ERROR" },
      );
    } finally {
      setBusy(false);
    }
  };

  const changeMapping = async (
    mutation: string,
    field: "addOidcGroupMapping" | "removeOidcGroupMapping",
    providerGroup: string,
    groupId: string,
  ) => {
    setBusy(true);
    try {
      const { data, error } = await client
        .mutation<Record<string, OidcProvider | undefined>>(mutation, {
          input: { providerGroup, groupId },
        })
        .toPromise();
      if (error) throw error;
      applyProvider(data?.[field]);
      if (field === "addOidcGroupMapping") {
        setMappingProviderGroup("");
        setMappingGroupId("");
      }
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToUpdate"), t),
        { level: "ERROR" },
      );
    } finally {
      setBusy(false);
    }
  };

  const handleDelete = async () => {
    setBusy(true);
    try {
      const { error } = await client
        .mutation(deleteOidcProviderMutation, {})
        .toPromise();
      if (error) throw error;
      setDeleteOpen(false);
      await load();
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToUpdate"), t),
        { level: "ERROR" },
      );
    } finally {
      setBusy(false);
    }
  };

  const callbackUrl = provider?.callbackUrl ?? settings?.callbackUrl ?? "";
  const groupOptions = groups.map((entry) => ({
    value: entry.group.id,
    label: entry.group.name,
    id: selectorId("settings-oidc-starting-groups", entry.group.name),
  }));

  return (
    <Panel
      id="settings-oidc-panel"
      title={t("sso.title")}
      description={t("sso.description")}
      actions={
        loading ? (
          <LoadingMark className="h-4 w-4 text-[var(--scry-muted3)]" />
        ) : null
      }
    >
      <div className="space-y-4">
        <CheckboxField
          id="settings-oidc-enabled"
          label={t("sso.enabled")}
          checked={draft.enabled}
          disabled={busy}
          onCheckedChange={(checked) => update("enabled", checked === true)}
        />
        <div className="grid gap-3 sm:grid-cols-2">
          <div className="space-y-1">
            <Label htmlFor="settings-oidc-display-name">
              {t("sso.displayName")}
            </Label>
            <Input
              id="settings-oidc-display-name"
              value={draft.displayName}
              maxLength={100}
              disabled={busy}
              onChange={(event) => update("displayName", event.target.value)}
            />
          </div>
          <div className="space-y-1">
            <Label htmlFor="settings-oidc-issuer">{t("sso.issuer")}</Label>
            <Input
              id="settings-oidc-issuer"
              value={draft.issuer}
              placeholder="https://"
              disabled={busy}
              onChange={(event) => update("issuer", event.target.value)}
            />
          </div>
          <div className="space-y-1">
            <Label htmlFor="settings-oidc-client-id">
              {t("sso.clientId")}
            </Label>
            <Input
              id="settings-oidc-client-id"
              value={draft.clientId}
              disabled={busy}
              onChange={(event) => update("clientId", event.target.value)}
            />
          </div>
          <div className="space-y-1">
            <Label htmlFor="settings-oidc-client-secret">
              {t("sso.clientSecret")}
            </Label>
            <Input
              id="settings-oidc-client-secret"
              type="password"
              autoComplete="off"
              ignorePasswordManagers
              value={draft.clientSecret}
              placeholder={
                provider?.clientSecretSet ? t("sso.clientSecretKept") : ""
              }
              disabled={busy}
              onChange={(event) => update("clientSecret", event.target.value)}
            />
          </div>
          <div className="space-y-1">
            <Label htmlFor="settings-oidc-required-group">
              {t("sso.requiredGroup")}
            </Label>
            <Input
              id="settings-oidc-required-group"
              value={draft.requiredGroup}
              placeholder={t("sso.requiredGroupHint")}
              disabled={busy}
              onChange={(event) => update("requiredGroup", event.target.value)}
            />
          </div>
          <div className="space-y-1">
            <Label htmlFor="settings-oidc-callback-url">
              {t("sso.callbackUrl")}
            </Label>
            <Input
              id="settings-oidc-callback-url"
              value={callbackUrl}
              placeholder={t("sso.callbackUrlMissing")}
              readOnly
            />
          </div>
        </div>
        <CheckboxField
          id="settings-oidc-add-new-users"
          label={t("sso.addNewUsers")}
          checked={draft.addNewUsers}
          disabled={busy}
          onCheckedChange={(checked) => update("addNewUsers", checked === true)}
        />
        <div className="space-y-1">
          <Label htmlFor="settings-oidc-starting-groups-trigger">
            {t("sso.startingGroups")}
          </Label>
          <MultiSelectDropdown
            id="settings-oidc-starting-groups-trigger"
            options={groupOptions}
            selectedValues={draft.startingGroupIds}
            onSelectedValuesChange={(values) =>
              update("startingGroupIds", values)
            }
            triggerLabel={t("sso.startingGroups")}
            placeholder={t("sso.startingGroups")}
            disabled={busy || groupOptions.length === 0}
          />
        </div>
        <CheckboxField
          id="settings-oidc-require-second-factor"
          label={t("sso.requireSecondFactor")}
          checked={draft.requireSecondFactor}
          disabled={busy}
          onCheckedChange={(checked) =>
            update("requireSecondFactor", checked === true)
          }
        />
        <div className="space-y-1">
          <Label htmlFor="settings-oidc-ca-certificate">
            {t("sso.caCertificate")}
          </Label>
          <Textarea
            id="settings-oidc-ca-certificate"
            value={draft.caCertificatePem}
            rows={3}
            spellCheck={false}
            disabled={busy}
            onChange={(event) =>
              update("caCertificatePem", event.target.value)
            }
          />
        </div>
        <p className="text-xs text-[var(--scry-muted3)]">
          {t("sso.backChannelNote")}
        </p>
        <div className="flex flex-wrap items-center gap-2">
          <Button
            id="settings-oidc-save"
            type="button"
            disabled={busy}
            onClick={() => void handleSave()}
          >
            {t("label.save")}
          </Button>
          <Button
            id="settings-oidc-test"
            type="button"
            variant="secondary"
            disabled={busy}
            onClick={() => void handleTest()}
          >
            {t("sso.test")}
          </Button>
          {provider ? (
            <Button
              id="settings-oidc-delete"
              type="button"
              variant="destructive"
              disabled={busy}
              onClick={() => setDeleteOpen(true)}
            >
              {t("sso.delete")}
            </Button>
          ) : null}
        </div>
        {testResult ? (
          <p
            id="settings-oidc-test-result"
            role="status"
            data-state={testResult.state}
            data-reason={
              testResult.state === "failed" ? testResult.reason : undefined
            }
            className="text-sm text-[var(--scry-muted2)]"
          >
            {testResult.state === "passed"
              ? t("sso.testPassed")
              : testResult.message}
          </p>
        ) : null}

        {provider ? (
          <section className={`${PANEL_INSET_CLASS} space-y-3 p-3`}>
            <div className="space-y-1">
              <h4 className="text-sm font-medium text-[var(--scry-ink2)]">
                {t("sso.mappings")}
              </h4>
              <p className="text-xs text-[var(--scry-muted3)]">
                {t("sso.mappingsHint")}
              </p>
            </div>
            <ul className="space-y-1">
              {provider.mappings.map((mapping) => {
                const name = groupName(mapping.groupId);
                return (
                  <li
                    key={`${mapping.providerGroup}\u0000${mapping.groupId}`}
                    id={selectorId(
                      "settings-oidc-mapping",
                      mapping.providerGroup,
                      name,
                    )}
                    className="flex items-center justify-between gap-2 text-sm"
                  >
                    <span className="min-w-0 truncate">
                      {mapping.providerGroup} → {name}
                    </span>
                    <Button
                      id={selectorId(
                        "settings-oidc-mapping-remove",
                        mapping.providerGroup,
                        name,
                      )}
                      type="button"
                      size="sm"
                      variant="ghost"
                      disabled={busy}
                      onClick={() =>
                        void changeMapping(
                          removeOidcGroupMappingMutation,
                          "removeOidcGroupMapping",
                          mapping.providerGroup,
                          mapping.groupId,
                        )
                      }
                    >
                      {t("label.remove")}
                    </Button>
                  </li>
                );
              })}
            </ul>
            <div className="flex flex-wrap items-end gap-2">
              <div className="min-w-[12rem] flex-1 space-y-1">
                <Label htmlFor="settings-oidc-mapping-provider-group">
                  {t("sso.mappingProviderGroup")}
                </Label>
                <Input
                  id="settings-oidc-mapping-provider-group"
                  value={mappingProviderGroup}
                  maxLength={512}
                  disabled={busy}
                  onChange={(event) =>
                    setMappingProviderGroup(event.target.value)
                  }
                />
              </div>
              <div className="min-w-[12rem] flex-1 space-y-1">
                <Label htmlFor="settings-oidc-mapping-group-trigger">
                  {t("sso.mappingGroup")}
                </Label>
                <Select
                  value={mappingGroupId}
                  onValueChange={setMappingGroupId}
                  disabled={busy || groups.length === 0}
                >
                  <SelectTrigger id="settings-oidc-mapping-group-trigger">
                    <SelectValue placeholder={t("sso.mappingGroup")} />
                  </SelectTrigger>
                  <SelectContent>
                    {groups.map((entry) => (
                      <SelectItem
                        key={entry.group.id}
                        id={selectorId(
                          "settings-oidc-mapping-group",
                          entry.group.name,
                        )}
                        value={entry.group.id}
                      >
                        {entry.group.name}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              </div>
              <Button
                id="settings-oidc-mapping-add"
                type="button"
                disabled={
                  busy || !mappingProviderGroup.trim() || !mappingGroupId
                }
                onClick={() =>
                  void changeMapping(
                    addOidcGroupMappingMutation,
                    "addOidcGroupMapping",
                    mappingProviderGroup.trim(),
                    mappingGroupId,
                  )
                }
              >
                {t("label.add")}
              </Button>
            </div>
          </section>
        ) : null}
      </div>
      <ConfirmDialog
        open={deleteOpen}
        contentId="settings-oidc-delete-dialog"
        title={t("sso.delete")}
        description={t("sso.deleteConfirm")}
        confirmLabel={t("sso.delete")}
        cancelLabel={t("label.cancel")}
        confirmButtonId="settings-oidc-delete-confirm"
        cancelButtonId="settings-oidc-delete-cancel"
        isBusy={busy}
        onConfirm={() => void handleDelete()}
        onCancel={() => setDeleteOpen(false)}
      />
    </Panel>
  );
}
