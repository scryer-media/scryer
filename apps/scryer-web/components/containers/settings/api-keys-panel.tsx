import { userFacingGraphQlErrorMessage } from "../../../lib/graphql/error-message.ts";
import { applyApiKeyLoadRefusal } from "../../../lib/utils/api-key-load.ts";
import { useCallback, useEffect, useRef, useState } from "react";
import { useClient } from "urql";
import {
  CheckCircle2,
  KeyRound,
  ShieldAlert,
  Check,
  Copy,
  Edit,
  Plus,
  ShieldX,
} from "lucide-react";
import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { TotpCodeForm } from "@/components/auth/totp-code-form";
import {
  Dialog,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  DialogDescription,
} from "@/components/ui/dialog";
import { CheckboxField } from "@/components/ui/checkbox";
import { ApiKeyPermissionsEditor } from "@/components/containers/settings/api-key-permissions-editor";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { SingleSelectField } from "@/components/ui/select";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import { useItemMenu } from "@/components/ui/item-menu";
import {
  RECORD_MENU_CLASS,
  recordMenuItem,
  useRecordMenuGesture,
} from "@/components/views/settings/record-menu";
import { useTranslate } from "@/lib/context/translate-context";
import type { AuthUser } from "@/lib/hooks/use-auth";
import { withMfaStepUp } from "@/lib/utils/with-mfa-step-up";
import {
  createMyApiKeyMutation,
  mfaVerifyStepUpMutation,
  revokeMyApiKeyMutation,
  updateMyApiKeyAccessMutation,
} from "@/lib/graphql/mutations";
import { librariesQuery, myApiKeysQuery } from "@/lib/graphql/queries";
import type { LibraryRecord } from "@/lib/types";
import type { ApiKeySummary, UiDateTimeFormat } from "@/lib/types/settings";
import {
  apiKeyPermissionsInput,
  draftFromApiKey,
  draftGivesAnything,
  emptyApiKeyPermissionDraft,
  type ApiKeyPermissionDraft,
} from "@/lib/utils/api-key-permissions";
import type { PermissionUser } from "@/lib/utils/permissions";
import { formatUiDateTime } from "@/lib/utils/date-format";
import { LoadingMark } from "@/components/common/loading-mark";
import { copyText, selectFieldById } from "@/lib/utils/clipboard";
import { PANEL_CLASS, PANEL_INSET_CLASS } from "@/lib/utils/panel-styles";

const REVEALED_API_KEY_FIELD_ID = "settings-profile-api-key-revealed";

/** An existing key whose access is being changed. */
type AccessEdit = {
  key: ApiKeySummary;
  /** For a full access key: whether the owner chose to limit it. */
  limit: boolean;
  draft: ApiKeyPermissionDraft;
  mcpAccess: boolean;
};

function stepUpOptions(verifiedToken?: string | null) {
  return verifiedToken
    ? {
        fetchOptions: {
          headers: { Authorization: `Bearer ${verifiedToken}` },
        },
      }
    : undefined;
}

type MyApiKeysQueryResult = {
  canCreateMyApiKeys: boolean;
  myApiKeys: ApiKeySummary[];
};

function errorMessage(
  error: unknown,
  fallback: string,
  translate?: Parameters<typeof userFacingGraphQlErrorMessage>[2],
) {
  return userFacingGraphQlErrorMessage(error, fallback, translate);
}

function apiKeyStatus(
  key: ApiKeySummary,
  canCreate: boolean,
  t: (key: string) => string,
) {
  if (key.revokedAt) {
    return { label: t("apiKeys.ui.Revoked"), tone: "negative" as const };
  }
  if (key.expiresAt && new Date(key.expiresAt).getTime() <= Date.now()) {
    return { label: t("apiKeys.ui.Expired"), tone: "warning" as const };
  }
  if (!canCreate) {
    return { label: t("apiKeys.ui.Policy_disabled"), tone: "warning" as const };
  }
  return { label: t("apiKeys.ui.Active"), tone: "positive" as const };
}

function formatTimestamp(value: string, dateTimeFormat: UiDateTimeFormat) {
  return formatUiDateTime(value, dateTimeFormat, { fallback: value });
}

const apiKeyId = (key: ApiKeySummary) => key.id;

export function ApiKeysPanel({
  adoptSession,
  owner,
}: {
  adoptSession: (
    token: string,
    user: AuthUser | null,
    persistSession?: boolean,
  ) => void;
  /** The signed-in user, whose permissions a key is chosen from. */
  owner: PermissionUser | null;
}) {
  const client = useClient();
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const [keys, setKeys] = useState<ApiKeySummary[]>([]);
  const [canCreate, setCanCreate] = useState(false);
  const [loaded, setLoaded] = useState(false);
  const [label, setLabel] = useState("");
  const [expiry, setExpiry] = useState("DAYS_90");
  const [libraries, setLibraries] = useState<LibraryRecord[]>([]);
  const [draft, setDraft] = useState<ApiKeyPermissionDraft>(
    emptyApiKeyPermissionDraft,
  );
  const [mcpAccess, setMcpAccess] = useState(false);
  const [accessEdit, setAccessEdit] = useState<AccessEdit | null>(null);
  const [savingAccess, setSavingAccess] = useState(false);
  const [revealed, setRevealed] = useState<string | null>(null);
  const [revealedCopied, setRevealedCopied] = useState(false);
  const [busy, setBusy] = useState(false);
  const [revokingId, setRevokingId] = useState<string | null>(null);
  const [pendingRevoke, setPendingRevoke] = useState<ApiKeySummary | null>(
    null,
  );
  const [status, setStatus] = useState<string | null>(null);
  const statusRef = useRef<HTMLDivElement>(null);
  // Every status here is a refusal or a failure, and the panel is longer than
  // a phone's screen, so it is brought into view.
  const revealStatus = useCallback(() => {
    statusRef.current?.scrollIntoView({ block: "nearest" });
  }, []);
  useEffect(() => {
    if (status) revealStatus();
  }, [revealStatus, status]);
  const [mfaOpen, setMfaOpen] = useState(false);
  const [mfaCode, setMfaCode] = useState("");
  const [mfaBusy, setMfaBusy] = useState(false);
  const [mfaError, setMfaError] = useState<string | null>(null);
  const verificationRef = useRef<((token: string | null) => void) | null>(null);

  useEffect(
    () => () => {
      verificationRef.current?.(null);
      verificationRef.current = null;
    },
    [],
  );

  const requestMfa = useCallback(
    () =>
      new Promise<string | null>((resolve) => {
        verificationRef.current = resolve;
        setMfaCode("");
        setMfaError(null);
        setMfaOpen(true);
      }),
    [],
  );

  const cancelMfa = useCallback(() => {
    if (mfaBusy) return;
    verificationRef.current?.(null);
    verificationRef.current = null;
    setMfaOpen(false);
    setMfaCode("");
    setMfaError(null);
  }, [mfaBusy]);

  const verifyMfa = useCallback(async () => {
    if (mfaBusy || !mfaCode.trim()) return;
    setMfaBusy(true);
    setMfaError(null);
    try {
      const result = await client
        .mutation<{
          mfaVerifyStepUp?: {
            token: string;
            user: AuthUser | null;
            persistSession: boolean;
          };
        }>(mfaVerifyStepUpMutation, { input: { code: mfaCode } })
        .toPromise();
      if (!verificationRef.current) return;
      const session = result.data?.mfaVerifyStepUp;
      if (result.error || !session) {
        setMfaError(t("settings.mfaStepUpFailed"));
        setMfaCode("");
        return;
      }
      adoptSession(session.token, session.user, session.persistSession);
      verificationRef.current(session.token);
      verificationRef.current = null;
      setMfaOpen(false);
      setMfaCode("");
    } catch {
      setMfaError(t("settings.mfaStepUpFailed"));
    } finally {
      setMfaBusy(false);
    }
  }, [adoptSession, client, mfaBusy, mfaCode, t]);

  const load = useCallback(async () => {
    const result = await client
      .query<MyApiKeysQueryResult>(
        myApiKeysQuery,
        {},
        { requestPolicy: "network-only" },
      )
      .toPromise();
    if (result.error || !result.data) {
      if (
        applyApiKeyLoadRefusal(result.error, {
          setKeys,
          setCanCreate,
          setLoaded,
          setStatus,
        })
      ) {
        return;
      }
      setLoaded(true);
      setStatus(
        errorMessage(result.error, t("error.fallback.unableToLoadAPIKeys"), t),
      );
      return;
    }
    setKeys(result.data.myApiKeys);
    setCanCreate(result.data.canCreateMyApiKeys);
    setLoaded(true);
    setStatus(null);
  }, [client, t]);

  useEffect(() => {
    void load();
  }, [load]);

  // The libraries a key can be given permissions on; read once.
  useEffect(() => {
    let active = true;
    void client
      .query<{ libraries: LibraryRecord[] }>(librariesQuery, {})
      .toPromise()
      .then((result) => {
        if (active && result.data) {
          setLibraries(result.data.libraries);
        }
      });
    return () => {
      active = false;
    };
  }, [client]);

  const create = useCallback(async () => {
    if (busy) return;
    const trimmedLabel = label.trim();
    if (!trimmedLabel) {
      setStatus(t("apiKeys.ui.Enter_a_name_for_this_API_key"));
      return;
    }
    if (!draftGivesAnything(draft)) {
      setStatus(t("apiKeys.permissions.chooseSome"));
      // The same refusal twice changes nothing on the page.
      revealStatus();
      return;
    }
    setBusy(true);
    setStatus(null);
    try {
      const result = await withMfaStepUp(
        (verifiedToken) =>
          client
            .mutation<{
              createMyApiKey?: { apiKey: string; key: { id: string } };
            }>(
              createMyApiKeyMutation,
              {
                input: {
                  label: trimmedLabel,
                  expiry,
                  permissions: apiKeyPermissionsInput(draft),
                  mcpAccess,
                },
              },
              stepUpOptions(verifiedToken),
            )
            .toPromise(),
        requestMfa,
      );
      if (!result) return;
      const created = result.data?.createMyApiKey;
      if (result.error || !created) {
        setStatus(
          errorMessage(
            result.error,
            t("error.fallback.unableToCreateAPIKey"),
            t,
          ),
        );
        return;
      }
      setRevealed(created.apiKey);
      setRevealedCopied(false);
      setLabel("");
      setDraft(emptyApiKeyPermissionDraft());
      setMcpAccess(false);
      await load();
    } catch (error) {
      setStatus(
        errorMessage(error, t("error.fallback.unableToCreateAPIKey"), t),
      );
    } finally {
      setBusy(false);
    }
  }, [
    busy,
    client,
    draft,
    expiry,
    label,
    load,
    mcpAccess,
    requestMfa,
    revealStatus,
    t,
  ]);

  const saveAccess = useCallback(async () => {
    if (!accessEdit || savingAccess) return;
    const limiting =
      accessEdit.key.accessKind === "LIMITED" || accessEdit.limit;
    if (limiting && !draftGivesAnything(accessEdit.draft)) {
      setStatus(t("apiKeys.permissions.chooseSome"));
      // The same refusal twice changes nothing on the page.
      revealStatus();
      return;
    }
    setSavingAccess(true);
    setStatus(null);
    try {
      const result = await withMfaStepUp(
        (verifiedToken) =>
          client
            .mutation<{ updateMyApiKeyAccess?: { id: string } }>(
              updateMyApiKeyAccessMutation,
              {
                input: {
                  id: accessEdit.key.id,
                  mcpAccess: accessEdit.mcpAccess,
                  permissions: limiting
                    ? apiKeyPermissionsInput(accessEdit.draft)
                    : null,
                },
              },
              stepUpOptions(verifiedToken),
            )
            .toPromise(),
        requestMfa,
      );
      if (!result) return;
      if (result.error || !result.data?.updateMyApiKeyAccess) {
        setStatus(
          errorMessage(result.error, t("apiKeys.permissions.unableToSave"), t),
        );
        return;
      }
      setAccessEdit(null);
      await load();
    } catch (error) {
      setStatus(errorMessage(error, t("apiKeys.permissions.unableToSave"), t));
    } finally {
      setSavingAccess(false);
    }
  }, [accessEdit, client, load, requestMfa, revealStatus, savingAccess, t]);

  const copyRevealedKey = useCallback(async () => {
    if (!revealed) {
      return;
    }
    const taken = await copyText(revealed);
    // The key is selected either way: a copy the browser refuses leaves the
    // user's own copy keystroke as the next thing to do.
    selectFieldById(REVEALED_API_KEY_FIELD_ID);
    if (taken) {
      setRevealedCopied(true);
      setStatus(null);
    } else {
      setRevealedCopied(false);
      setStatus(t("status.copyFailedSelected"));
    }
  }, [revealed, t]);

  const revoke = useCallback(
    async (id: string) => {
      setPendingRevoke(null);
      setRevokingId(id);
      setStatus(null);
      try {
        const result = await client
          .mutation(revokeMyApiKeyMutation, { id })
          .toPromise();
        if (result.error || !result.data?.revokeMyApiKey?.revoked) {
          setStatus(
            errorMessage(
              result.error,
              t("error.fallback.unableToRevokeAPIKey"),
              t,
            ),
          );
          return;
        }
        await load();
      } finally {
        setRevokingId(null);
      }
    },
    [client, load, t],
  );

  const editKeyAccess = (key: ApiKeySummary) => {
    setStatus(null);
    setAccessEdit({
      key,
      limit: false,
      draft: draftFromApiKey(key),
      mcpAccess: key.mcpAccess,
    });
  };

  const closeAccessEdit = () => {
    setStatus(null);
    setAccessEdit(null);
  };

  const itemMenu = useItemMenu();
  const menuGesture = useRecordMenuGesture({
    menu: itemMenu,
    records: keys,
    recordId: apiKeyId,
    contents: (key) => ({
      name: key.label,
      entries:
        key.provisioningSource === "environment" || key.revokedAt
          ? []
          : [
              {
                kind: "action",
                id: "edit-access",
                label: t("apiKeys.permissions.editAccess"),
                icon: Edit,
                disabled: savingAccess || owner === null,
                onSelect: () => editKeyAccess(key),
              },
              { kind: "separator" },
              {
                kind: "action",
                id: "revoke",
                label: t("apiKeys.ui.Revoke"),
                icon: ShieldX,
                tone: "danger",
                disabled: revokingId === key.id,
                onSelect: () => setPendingRevoke(key),
              },
            ],
    }),
  });

  const statusNote = status ? (
    <div
      ref={statusRef}
      id="settings-profile-api-key-status"
      role="alert"
      className="scroll-my-24 rounded-[10px] border border-[var(--scry-danger-border)] bg-[var(--scry-danger-bg)] px-3 py-2 text-sm text-[var(--scry-danger-text)]"
    >
      {status}
    </div>
  ) : null;

  return (
    <>
      <Dialog
        open={mfaOpen}
        onOpenChange={(open) => {
          if (!open) cancelMfa();
        }}
      >
        <DialogContent onInteractOutside={(event) => event.preventDefault()}>
          <DialogHeader>
            <DialogTitle>{t("profile.apiKeyMfaTitle")}</DialogTitle>
            <DialogDescription>
              {t("profile.apiKeyMfaDescription")}
            </DialogDescription>
          </DialogHeader>
          <TotpCodeForm
            id="api-key-mfa-form"
            inputId="api-key-mfa-code"
            code={mfaCode}
            title={t("profile.apiKeyMfaCode")}
            description={t("profile.apiKeyMfaDescription")}
            submitLabel={t("settings.mfaStepUpSubmit")}
            busyLabel={t("settings.mfaStepUpVerifying")}
            cancelLabel={t("label.cancel")}
            busy={mfaBusy}
            allowRecoveryCode
            onCodeChange={setMfaCode}
            onSubmit={verifyMfa}
            onCancel={cancelMfa}
          />
          {mfaError ? (
            <p role="alert" className="text-sm text-destructive">
              {mfaError}
            </p>
          ) : null}
        </DialogContent>
      </Dialog>
      <section
        id="settings-profile-api-keys"
        className={`${PANEL_CLASS} mt-6 space-y-4 p-5`}
      >
        <div className="space-y-1">
          <div className="flex items-center gap-2">
            <KeyRound
              className="h-4 w-4 text-[var(--scry-accent-text)]"
              aria-hidden="true"
            />
            <h3 className="text-base font-semibold text-[var(--scry-ink2)]">
              {t("uiText.aPIKeys")}
            </h3>
          </div>
        </div>

        {accessEdit ? null : statusNote}

        {revealed ? (
          <div className="space-y-3 rounded-[12px] border border-[var(--scry-warning-border)] bg-[var(--scry-warning-bg)] p-4">
            <div className="flex items-start gap-2">
              <ShieldAlert
                className="mt-0.5 h-4 w-4 shrink-0 text-[var(--scry-warning-text)]"
                aria-hidden="true"
              />
              <div>
                <p className="font-medium text-[var(--scry-warning-text)]">
                  {t("uiText.copyThisKeyNow")}
                </p>
                <p className="text-xs leading-5 text-[var(--scry-muted3)]">
                  {t("uiText.forYourSecurityScryerWillNotDisplayItAgain")}
                </p>
              </div>
            </div>
            <div className="flex w-fit max-w-full items-center">
              <Input
                readOnly
                value={revealed}
                size={revealed.length + 2}
                id={REVEALED_API_KEY_FIELD_ID}
                aria-label={t("uiAttr.New_API_key")}
                className="h-10 w-auto max-w-full rounded-r-none font-[family-name:var(--font-code)] text-sm text-[var(--scry-ink2)]"
              />
              <Button
                type="button"
                variant="outline"
                size="icon-sm"
                className={`-ml-px h-10 shrink-0 rounded-l-none ${revealedCopied ? "text-emerald-600 dark:text-emerald-300" : ""}`}
                aria-label={
                  revealedCopied
                    ? t("apiKeys.ui.API_key_copied")
                    : t("apiKeys.ui.Copy_API_key")
                }
                onClick={() => void copyRevealedKey()}
              >
                {revealedCopied ? (
                  <Check className="h-4 w-4" aria-hidden="true" />
                ) : (
                  <Copy className="h-4 w-4" aria-hidden="true" />
                )}
              </Button>
            </div>
            <div className="flex flex-wrap gap-2">
              <Button type="button" onClick={() => void copyRevealedKey()}>
                <Copy aria-hidden="true" />
                {t("uiText.copyKey")}
              </Button>
              <Button
                type="button"
                variant="outline"
                id="settings-profile-api-key-dismiss"
                onClick={() => setRevealed(null)}
              >
                {t("label.dismiss")}
              </Button>
            </div>
          </div>
        ) : null}

        {canCreate ? (
          <form
            className={`${PANEL_INSET_CLASS} space-y-4 p-4`}
            onSubmit={(event) => {
              event.preventDefault();
              void create();
            }}
          >
            <div className="grid grid-cols-1 gap-4 sm:grid-cols-[minmax(0,1fr)_minmax(180px,0.45fr)_auto] sm:items-end">
              <div className="space-y-1.5">
                <Label
                  htmlFor="settings-profile-api-key-name"
                  className="min-h-5"
                >
                  {t("label.name")}
                </Label>
                <Input
                  id="settings-profile-api-key-name"
                  value={label}
                  onChange={(event) => setLabel(event.target.value)}
                  maxLength={120}
                  placeholder={t("uiAttr.e_g_Home_automation")}
                  disabled={busy}
                  className="h-10"
                />
              </div>
              <SingleSelectField
                id="settings-profile-api-key-expiry"
                label={t("uiAttr.Expires")}
                value={expiry}
                onValueChange={setExpiry}
                disabled={busy}
                labelClassName="flex min-h-5 items-center leading-none"
                options={[
                  { value: "DAYS_30", label: t("apiKeys.ui.30_days") },
                  { value: "DAYS_90", label: t("apiKeys.ui.90_days") },
                  { value: "DAYS_365", label: t("apiKeys.ui.1_year") },
                  { value: "NEVER", label: t("apiKeys.ui.Never") },
                ]}
              />
              <div className="space-y-0 sm:space-y-1.5">
                <span
                  aria-hidden="true"
                  className="invisible hidden min-h-5 items-center text-sm font-medium leading-none sm:flex"
                >
                  {t("apiKeys.ui.Action")}
                </span>
                <Button
                  id="settings-profile-api-key-create"
                  type="submit"
                  disabled={busy || label.trim().length === 0}
                  className="h-10 w-full sm:w-auto"
                >
                  {busy ? <LoadingMark /> : <Plus aria-hidden="true" />}
                  {busy
                    ? t("apiKeys.ui.Creating")
                    : t("apiKeys.ui.Create_API_key")}
                </Button>
              </div>
            </div>
            {owner ? (
              <ApiKeyPermissionsEditor
                owner={owner}
                libraries={libraries}
                draft={draft}
                mcpAccess={mcpAccess}
                disabled={busy}
                idPrefix="settings-profile-api-key-new"
                onDraftChange={setDraft}
                onMcpAccessChange={setMcpAccess}
              />
            ) : null}
          </form>
        ) : loaded ? (
          <div className="flex items-start gap-2 rounded-[12px] border border-[var(--scry-warning-border)] bg-[var(--scry-warning-bg)] p-4 text-sm text-[var(--scry-warning-text)]">
            <ShieldAlert
              className="mt-0.5 h-4 w-4 shrink-0"
              aria-hidden="true"
            />
            {t("uiText.aPIKeyCreationIsDisabledByTheCurrentSecurityPolicy")}
          </div>
        ) : null}

        {!loaded ? (
          <div className="flex items-center gap-2 py-2 text-sm text-[var(--scry-muted3)]">
            <LoadingMark className="h-4 w-4" />
            {t("uiText.loadingAPIKeys")}
          </div>
        ) : keys.length === 0 ? (
          <div className="rounded-[12px] border border-dashed border-[var(--scry-border2)] px-4 py-6 text-center text-sm text-[var(--scry-muted3)]">
            {t("uiText.noAPIKeysYet")}
          </div>
        ) : (
          <div className="space-y-3" {...menuGesture}>
            {keys.map((key) => {
              const keyStatus = apiKeyStatus(key, canCreate, t);
              return (
                <div
                  key={key.id}
                  {...recordMenuItem(key.id)}
                  className={`${PANEL_INSET_CLASS} ${RECORD_MENU_CLASS} flex flex-col gap-4 p-4 lg:flex-row lg:items-center lg:justify-between`}
                >
                  <div className="min-w-0 flex-1 space-y-3">
                    <div className="flex flex-wrap items-center gap-2">
                      <span className="font-medium text-[var(--scry-ink2)]">
                        {key.label}
                      </span>
                      <Badge tone={keyStatus.tone}>{keyStatus.label}</Badge>
                      {key.provisioningSource === "environment" ? (
                        <Badge tone="info">{t("apiKeys.ui.Managed")}</Badge>
                      ) : null}
                      <Badge
                        tone={key.accessKind === "FULL" ? "warning" : "neutral"}
                      >
                        {key.accessKind === "FULL"
                          ? t("apiKeys.permissions.fullAccess")
                          : t("apiKeys.permissions.limited")}
                      </Badge>
                      {key.mcpAccess ? (
                        <Badge tone="info">
                          {t("apiKeys.permissions.mcp")}
                        </Badge>
                      ) : null}
                    </div>
                    <dl className="grid grid-cols-1 gap-x-6 gap-y-2 text-xs sm:grid-cols-2 xl:grid-cols-4">
                      <div className="min-w-0">
                        <dt className="text-[var(--scry-muted3)]">
                          {t("apiKeys.ui.Actor")}
                        </dt>
                        <dd className="break-words font-[family-name:var(--font-code)] text-[var(--scry-ink2)]">
                          {key.actor}
                        </dd>
                      </div>
                      <div>
                        <dt className="text-[var(--scry-muted3)]">
                          {t("apiKeys.ui.Created")}
                        </dt>
                        <dd className="text-[var(--scry-ink2)]">
                          {formatTimestamp(key.createdAt, dateTimeFormat)}
                        </dd>
                      </div>
                      <div>
                        <dt className="text-[var(--scry-muted3)]">
                          {t("uiText.expires")}
                        </dt>
                        <dd className="text-[var(--scry-ink2)]">
                          {key.expiresAt
                            ? formatTimestamp(key.expiresAt, dateTimeFormat)
                            : t("apiKeys.ui.Never")}
                        </dd>
                      </div>
                      <div>
                        <dt className="text-[var(--scry-muted3)]">
                          {t("apiKeys.ui.Last_used")}
                        </dt>
                        <dd className="text-[var(--scry-ink2)]">
                          {key.lastUsedAt
                            ? formatTimestamp(key.lastUsedAt, dateTimeFormat)
                            : t("apiKeys.ui.Never")}
                        </dd>
                      </div>
                    </dl>
                  </div>
                  {key.provisioningSource === "environment" ? (
                    <div className="flex items-center gap-1.5 text-xs text-[var(--scry-muted3)]">
                      <CheckCircle2 className="h-4 w-4" aria-hidden="true" />
                      {t("uiText.managedByScryer")}
                    </div>
                  ) : !key.revokedAt ? (
                    <div className="flex flex-wrap gap-2">
                      <Button
                        type="button"
                        variant="outline"
                        disabled={savingAccess || owner === null}
                        onClick={() => editKeyAccess(key)}
                        className="w-fit"
                      >
                        <Edit aria-hidden="true" />
                        {t("apiKeys.permissions.editAccess")}
                      </Button>
                      <Button
                        type="button"
                        variant="destructive"
                        disabled={revokingId === key.id}
                        onClick={() => setPendingRevoke(key)}
                        className="w-fit"
                      >
                        {revokingId === key.id ? (
                          <LoadingMark />
                        ) : (
                          <ShieldX aria-hidden="true" />
                        )}
                        {revokingId === key.id
                          ? t("apiKeys.ui.Revoking")
                          : t("apiKeys.ui.Revoke")}
                      </Button>
                    </div>
                  ) : null}
                </div>
              );
            })}
          </div>
        )}
      </section>

      <Dialog
        open={accessEdit !== null}
        onOpenChange={(open) => {
          if (!open && !savingAccess) closeAccessEdit();
        }}
      >
        <DialogContent className="sm:max-w-3xl">
          <DialogHeader>
            <DialogTitle>{t("apiKeys.permissions.editTitle")}</DialogTitle>
            <DialogDescription>
              {accessEdit
                ? t("apiKeys.permissions.editDescription", {
                    label: accessEdit.key.label,
                  })
                : ""}
            </DialogDescription>
          </DialogHeader>
          {accessEdit && owner ? (
            <div className="space-y-4">
              {accessEdit.key.accessKind === "FULL" ? (
                <CheckboxField
                  id="settings-profile-api-key-limit"
                  label={t("apiKeys.permissions.limitKey")}
                  description={t("apiKeys.permissions.limitKeyDescription")}
                  checked={accessEdit.limit}
                  disabled={savingAccess}
                  onCheckedChange={(checked) =>
                    setAccessEdit({ ...accessEdit, limit: checked === true })
                  }
                />
              ) : null}
              {accessEdit.key.accessKind === "LIMITED" || accessEdit.limit ? (
                <ApiKeyPermissionsEditor
                  owner={owner}
                  libraries={libraries}
                  draft={accessEdit.draft}
                  mcpAccess={accessEdit.mcpAccess}
                  disabled={savingAccess}
                  idPrefix="settings-profile-api-key-edit"
                  onDraftChange={(next) =>
                    setAccessEdit({ ...accessEdit, draft: next })
                  }
                  onMcpAccessChange={(next) =>
                    setAccessEdit({ ...accessEdit, mcpAccess: next })
                  }
                />
              ) : (
                <CheckboxField
                  id="settings-profile-api-key-edit-mcp-access"
                  label={t("apiKeys.permissions.mcpAccess")}
                  description={t("apiKeys.permissions.mcpAccessDescription")}
                  checked={accessEdit.mcpAccess}
                  disabled={savingAccess}
                  onCheckedChange={(checked) =>
                    setAccessEdit({
                      ...accessEdit,
                      mcpAccess: checked === true,
                    })
                  }
                />
              )}
            </div>
          ) : null}
          {statusNote}
          <DialogFooter>
            <Button
              type="button"
              variant="outline"
              disabled={savingAccess}
              onClick={closeAccessEdit}
            >
              {t("label.cancel")}
            </Button>
            <Button
              type="button"
              id="settings-profile-api-key-save-access"
              disabled={savingAccess}
              onClick={() => void saveAccess()}
            >
              {savingAccess ? <LoadingMark /> : null}
              {t("label.save")}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>

      <ConfirmDialog
        open={pendingRevoke !== null}
        title={t("uiAttr.Revoke_API_key")}
        description={
          pendingRevoke
            ? t("apiKeys.ui.revokeDescription", { label: pendingRevoke.label })
            : ""
        }
        confirmLabel={t("uiAttr.Revoke_key")}
        cancelLabel={t("uiAttr.Cancel")}
        isBusy={pendingRevoke ? revokingId === pendingRevoke.id : false}
        onCancel={() => setPendingRevoke(null)}
        onConfirm={() => {
          if (pendingRevoke) {
            void revoke(pendingRevoke.id);
          }
        }}
      />
      {itemMenu.element}
    </>
  );
}
