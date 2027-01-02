import { userFacingGraphQlErrorMessage } from "../../../lib/graphql/error-message.ts";
import {
  useState,
  useCallback,
  useEffect,
  useMemo,
  useRef,
  type FormEvent,
} from "react";
import { useClient } from "urql";
import { notifyExternalAccountInviteSourcesChanged } from "@/components/containers/settings/external-account-invites-container";
import { sanitizeTotpCode } from "@/components/auth/totp-code-form";
import { ApiKeysPanel } from "@/components/containers/settings/api-keys-panel";
import { ProfileListAccounts } from "@/components/containers/settings/profile-list-accounts";
import { SettingsProfileSection } from "@/components/views/settings/settings-profile-section";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  accountSecurityPasswordVerifyMutation,
  deleteMyPasskeyMutation,
  linkEmbyAccountMutation,
  linkJellyfinAccountMutation,
  linkPlexAccountMutation,
  mfaVerifyStepUpMutation,
  revokeMyOauthAppMutation,
  setUserPasswordMutation,
  startOidcLinkMutation,
  completeOidcLinkMutation,
  totpDisableMutation,
  totpEnrollmentCompleteMutation,
  totpEnrollmentStartMutation,
  totpRegenerateRecoveryCodesMutation,
  unlinkExternalAccountMutation,
} from "@/lib/graphql/mutations";
import {
  externalAuthRuntimeSettingsQuery,
  linkedAccountsQuery,
  mediaServerConnectionAccountsQuery,
  meQuery,
  myOauthAppsQuery,
  myPasskeysQuery,
  myTotpQuery,
  singleSignOnSignInQuery,
} from "@/lib/graphql/queries";
import { hasGraphQlErrorReason } from "@/lib/graphql/error-message";
import { getRuntimeBackendUrl } from "@/lib/runtime-config";
import {
  oidcRefusalKey,
  oidcRefusalReason,
} from "@/lib/utils/oidc-refusal-keys";
import { shouldLoadProfilePasskeys } from "@/lib/utils/profile-passkey-gate";
import {
  VISIBLE_EXTERNAL_ACCOUNT_PROVIDERS,
  isVisibleExternalAccountProvider,
} from "@/lib/constants/integration-providers";
import { useTranslate } from "@/lib/context/translate-context";
import { useSubsystemOffered } from "@/lib/subsystems/use-subsystems";
import {
  type GlobalStatusOptions,
  useGlobalStatus,
} from "@/lib/context/global-status-context";
import {
  useUiSettings,
  uiSettingsInputFromSettings,
} from "@/lib/context/ui-settings-context";
import { getAuthToken, useAuth, type AuthUser } from "@/lib/hooks/use-auth";
import { redirectToLogin } from "@/lib/login-redirect";
import { holdWsReconnects } from "@/lib/graphql/ws-client";
import type {
  ExternalAccountProvider,
  ExternalAuthRuntimeConnection,
  ExternalAuthRuntimeSettings,
  LinkedAccount,
  MediaServerConnectionAccount,
  OAuthConnectedApp,
  PasskeySummary,
  TotpEnrollmentComplete,
  TotpEnrollmentStart,
  TotpStatus,
  UiSettings,
  UiSettingsFacet,
} from "@/lib/types/settings";
import type { UserAccountKind } from "@/lib/types/users";
import {
  PasskeyClientError,
  reauthenticateAccountSecurityWithPasskey,
  registerPasskey,
} from "@/lib/utils/passkeys";
import {
  consumeReauthenticatedAction,
  dismissReauthenticationAction,
  queueReauthenticationAction,
  type PendingReauthenticationAction,
} from "@/lib/utils/security-factor-reauthentication";
import { authenticateWithPlexPin } from "@/lib/utils/plex-oauth";
import {
  canSubmitJellyfinLink,
  effectiveEmbyLinkMode,
  selectableUsername,
  serverAccountOptions,
  shouldListServerAccounts,
} from "@/lib/utils/external-account-link-gate";
import { APP_PERMISSIONS, hasAppPermission } from "@/lib/utils/permissions";

type Props = {
  userId?: string;
  username?: string;
};

type SecurityFactorLogin = {
  token: string;
  user: AuthUser | null;
  persistSession: boolean;
};

type PendingSecurityFactorAction =
  | { kind: "add-passkey" }
  | { kind: "start-totp-enrollment" }
  | { kind: "delete-passkey"; id: string }
  | { kind: "link-oidc" };

type AccountSecurityReauthenticationMethod = "password" | "passkey" | "totp";

function requiresAccountSecurityReauthentication(error: unknown): boolean {
  const graphqlErrors = (
    error as {
      graphQLErrors?: Array<{ extensions?: { code?: unknown } }>;
    }
  )?.graphQLErrors;
  return (
    graphqlErrors?.some(
      (graphqlError) =>
        graphqlError.extensions?.code === "REAUTHENTICATION_REQUIRED",
    ) ?? false
  );
}

type LinkAccountDraft = {
  provider: ExternalAccountProvider;
  connectionId: string;
  jellyfinUsername: string;
  jellyfinPassword: string;
  embyMode: "LOCAL" | "CONNECT";
};

const DEFAULT_EXTERNAL_AUTH_RUNTIME_SETTINGS: ExternalAuthRuntimeSettings = {
  loginProviders: [],
  linkingProviders: [],
  connections: [],
};

const TOTP_CODE_LENGTH = 6;

function connectionsForProvider(
  settings: ExternalAuthRuntimeSettings,
  provider: ExternalAccountProvider,
): ExternalAuthRuntimeConnection[] {
  return settings.connections.filter(
    (connection) => connection.provider === provider,
  );
}

function connectionLabelForDisplay(
  connection: ExternalAuthRuntimeConnection,
): string {
  return connection.displayName;
}

function isPasskeyFormLoginDisabledError(error: unknown): boolean {
  return hasGraphQlErrorReason(
    error,
    "SECURITY_PASSKEY_AUTHENTICATION_UNAVAILABLE_WHILE_FORM_LOGIN_DISABLED",
    "VALIDATION_ERROR",
  );
}

// Dismissing the browser's passkey prompt is a choice, not a failure, so it
// stays out of the toasts.
function passkeyFailureOptions(
  error: unknown,
): GlobalStatusOptions | undefined {
  return error instanceof PasskeyClientError && error.code === "cancelled"
    ? undefined
    : { level: "ERROR" };
}

export function SettingsProfileContainer({ userId, username }: Props) {
  const setGlobalStatus = useGlobalStatus();
  const t = useTranslate();
  const listsOffered = useSubsystemOffered("LISTS");
  const client = useClient();
  const {
    login,
    adoptSession,
    user: authUser,
    loading: authLoading,
    effectiveFormLoginEnabled,
    passkeyEnabled,
  } = useAuth();
  const {
    uiSettings,
    setUiSettings,
    saveUiSettings,
    changeAppearance,
    uiSettingsLoaded,
    uiSettingsLoading,
  } = useUiSettings();
  const [savingHighlightColor, setSavingHighlightColor] = useState<
    string | null
  >(null);
  const [savingSponsorPreference, setSavingSponsorPreference] = useState(false);
  const [savingHiddenFacets, setSavingHiddenFacets] = useState(false);
  const [savingDiscoveryShowAdult, setSavingDiscoveryShowAdult] =
    useState(false);
  const [currentPassword, setCurrentPassword] = useState("");
  const [newPassword, setNewPassword] = useState("");
  const [confirmPassword, setConfirmPassword] = useState("");
  const [saving, setSaving] = useState(false);
  const [passkeys, setPasskeys] = useState<PasskeySummary[]>([]);
  const passkeyLoadGenerationRef = useRef(0);
  const [oauthApps, setOauthApps] = useState<OAuthConnectedApp[]>([]);
  const [hasPassword, setHasPassword] = useState<boolean | null>(null);
  const [accountKind, setAccountKind] = useState<UserAccountKind | null>(null);
  const [totpStatus, setTotpStatus] = useState<TotpStatus | null>(null);
  const [totpEnrollment, setTotpEnrollment] =
    useState<TotpEnrollmentStart | null>(null);
  const [totpEnrollmentCode, setTotpEnrollmentCode] = useState("");
  const [totpActionCode, setTotpActionCode] = useState("");
  const [securityReauthenticationOpen, setSecurityReauthenticationOpen] =
    useState(false);
  const [securityReauthenticationMethod, setSecurityReauthenticationMethod] =
    useState<AccountSecurityReauthenticationMethod>("password");
  const [
    securityReauthenticationPassword,
    setSecurityReauthenticationPassword,
  ] = useState("");
  const [securityReauthenticationCode, setSecurityReauthenticationCode] =
    useState("");
  const [securityReauthenticationBusy, setSecurityReauthenticationBusy] =
    useState(false);
  const [pendingSecurityFactorAction, setPendingSecurityFactorAction] =
    useState<PendingReauthenticationAction<PendingSecurityFactorAction> | null>(
      null,
    );
  const [
    securityReauthenticationGeneration,
    setSecurityReauthenticationGeneration,
  ] = useState(0);
  const [totpRecoveryCodes, setTotpRecoveryCodes] = useState<string[]>([]);
  const [linkedAccounts, setLinkedAccounts] = useState<LinkedAccount[]>([]);
  const [externalAuthSettings, setExternalAuthSettings] =
    useState<ExternalAuthRuntimeSettings>(
      DEFAULT_EXTERNAL_AUTH_RUNTIME_SETTINGS,
    );
  const [loadingPasskeys, setLoadingPasskeys] = useState(false);
  const [loadingOauthApps, setLoadingOauthApps] = useState(false);
  const [loadingTotp, setLoadingTotp] = useState(false);
  const [loadingLinkedAccounts, setLoadingLinkedAccounts] = useState(false);
  const [loadingLinkOptions, setLoadingLinkOptions] = useState(false);
  const [addingPasskey, setAddingPasskey] = useState(false);
  const [totpBusy, setTotpBusy] = useState(false);
  const [deletingPasskeyId, setDeletingPasskeyId] = useState<string | null>(
    null,
  );
  const [revokingOauthGrantId, setRevokingOauthGrantId] = useState<
    string | null
  >(null);
  const [unlinkingAccountId, setUnlinkingAccountId] = useState<string | null>(
    null,
  );
  const [linkingProvider, setLinkingProvider] =
    useState<ExternalAccountProvider | null>(null);
  const [linkAccountDraft, setLinkAccountDraft] = useState<LinkAccountDraft>({
    provider: "JELLYFIN",
    connectionId: "",
    jellyfinUsername: "",
    jellyfinPassword: "",
    embyMode: "LOCAL",
  });
  const [linkAccountBusy, setLinkAccountBusy] = useState(false);
  const [oidcLinkBusy, setOidcLinkBusy] = useState(false);
  const [oidcLinkFailure, setOidcLinkFailure] = useState<{
    reason: string;
    message: string;
  } | null>(null);
  const [singleSignOnName, setSingleSignOnName] = useState<string | null>(null);
  const [linkAccountError, setLinkAccountError] = useState<string | null>(null);
  // The selected connection's accounts, keyed by the connection they were
  // read from so a list from an earlier selection is never offered.
  const [serverAccounts, setServerAccounts] = useState<{
    connectionId: string;
    accounts: MediaServerConnectionAccount[];
  } | null>(null);
  const canManageConnections = hasAppPermission(
    authUser,
    APP_PERMISSIONS.manageSystemSettings,
  );

  const formatPasskeyError = useCallback(
    (error: unknown) => {
      if (error instanceof PasskeyClientError) {
        if (error.code === "unsupported") {
          return t("auth.passkeyUnsupported");
        }
        if (error.code === "cancelled") {
          return t("auth.passkeyCancelled");
        }
        return userFacingGraphQlErrorMessage(
          error,
          t("profile.passkeyOperationFailed"),
          t,
        );
      }

      return userFacingGraphQlErrorMessage(
        error,
        t("profile.passkeyOperationFailed"),
        t,
      );
    },
    [t],
  );

  const finishSecurityReauthentication = useCallback(
    (replacementLogin: SecurityFactorLogin) => {
      adoptSession(
        replacementLogin.token,
        replacementLogin.user,
        replacementLogin.persistSession,
      );
      setSecurityReauthenticationPassword("");
      setSecurityReauthenticationCode("");
      setSecurityReauthenticationOpen(false);
      setSecurityReauthenticationGeneration((generation) => generation + 1);
    },
    [adoptSession],
  );

  const requestSecurityReauthentication = useCallback(
    (error: unknown, pendingAction?: PendingSecurityFactorAction): boolean => {
      if (!requiresAccountSecurityReauthentication(error)) {
        return false;
      }
      if (pendingAction) {
        setPendingSecurityFactorAction(
          queueReauthenticationAction(
            pendingAction,
            securityReauthenticationGeneration,
          ),
        );
      }
      setSecurityReauthenticationMethod(
        hasPassword ? "password" : passkeys.length > 0 ? "passkey" : "totp",
      );
      setSecurityReauthenticationOpen(true);
      return true;
    },
    [hasPassword, passkeys.length, securityReauthenticationGeneration],
  );

  const handleSecurityReauthenticationOpenChange = useCallback(
    (open: boolean) => {
      setSecurityReauthenticationOpen(open);
      if (!open) {
        setPendingSecurityFactorAction(dismissReauthenticationAction());
        setSecurityReauthenticationPassword("");
        setSecurityReauthenticationCode("");
      }
    },
    [],
  );

  const handlePasswordSecurityReauthentication = useCallback(async () => {
    if (!securityReauthenticationPassword) return;

    setSecurityReauthenticationBusy(true);
    try {
      const result = await client
        .mutation<
          { accountSecurityPasswordVerify?: SecurityFactorLogin },
          { currentPassword: string }
        >(accountSecurityPasswordVerifyMutation, {
          currentPassword: securityReauthenticationPassword,
        })
        .toPromise();
      const login = result.data?.accountSecurityPasswordVerify;
      if (result.error || !login) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(
            result.error,
            t("error.fallback.accountSecurityVerificationFailed"),
            t,
          ),
          { level: "ERROR" },
        );
        return;
      }
      finishSecurityReauthentication(login);
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(
          error,
          t("error.fallback.accountSecurityVerificationFailed"),
          t,
        ),
        { level: "ERROR" },
      );
    } finally {
      setSecurityReauthenticationBusy(false);
    }
  }, [
    client,
    finishSecurityReauthentication,
    securityReauthenticationPassword,
    setGlobalStatus,
    t,
  ]);

  const handlePasskeySecurityReauthentication = useCallback(async () => {
    setSecurityReauthenticationBusy(true);
    try {
      finishSecurityReauthentication(
        await reauthenticateAccountSecurityWithPasskey(client),
      );
    } catch (error) {
      if (requestSecurityReauthentication(error)) return;
      setGlobalStatus(formatPasskeyError(error), passkeyFailureOptions(error));
    } finally {
      setSecurityReauthenticationBusy(false);
    }
  }, [
    client,
    finishSecurityReauthentication,
    formatPasskeyError,
    requestSecurityReauthentication,
    setGlobalStatus,
  ]);

  const handleTotpSecurityReauthentication = useCallback(async () => {
    if (!securityReauthenticationCode.trim()) return;

    setSecurityReauthenticationBusy(true);
    try {
      const result = await client
        .mutation<
          { mfaVerifyStepUp?: SecurityFactorLogin },
          { input: { code: string } }
        >(mfaVerifyStepUpMutation, {
          input: { code: securityReauthenticationCode },
        })
        .toPromise();
      const login = result.data?.mfaVerifyStepUp;
      if (result.error || !login) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(
            result.error,
            t("error.fallback.accountSecurityVerificationFailed"),
            t,
          ),
          { level: "ERROR" },
        );
        return;
      }
      finishSecurityReauthentication(login);
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(
          error,
          t("error.fallback.accountSecurityVerificationFailed"),
          t,
        ),
        { level: "ERROR" },
      );
    } finally {
      setSecurityReauthenticationBusy(false);
    }
  }, [
    client,
    finishSecurityReauthentication,
    securityReauthenticationCode,
    setGlobalStatus,
    t,
  ]);

  const handleChangePassword = useCallback(async () => {
    if (!userId || !newPassword || newPassword !== confirmPassword) return;

    setSaving(true);
    // The change ends this page's session on the server; the socket waits for
    // the one the sign-in below starts.
    const releaseWsReconnects = holdWsReconnects();
    const sessionEnded = getAuthToken() !== null;
    try {
      const result = await client
        .mutation(setUserPasswordMutation, {
          input: {
            userId,
            password: newPassword,
            currentPassword: hasPassword === true ? currentPassword : undefined,
          },
        })
        .toPromise();

      if (result.error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(result.error, t("status.apiError"), t),
          { level: "ERROR" },
        );
        return;
      }

      setHasPassword(result.data?.setUserPassword?.hasPassword === true);
      setAccountKind(result.data?.setUserPassword?.accountKind ?? accountKind);
      const profileUsername = username ?? authUser?.username;
      if (profileUsername) {
        let refreshed: Awaited<ReturnType<typeof login>>;
        try {
          refreshed = await login(profileUsername, newPassword, {
            sessionEnded,
          });
        } catch (error) {
          if (!sessionEnded) throw error;
          // The password is saved and the old session is over. What is left,
          // such as a second factor, is asked for by the sign-in page.
          redirectToLogin();
          return;
        }
        setHasPassword(refreshed.user?.hasPassword === true);
        setAccountKind(refreshed.user?.accountKind ?? accountKind);
      }
      setCurrentPassword("");
      setNewPassword("");
      setConfirmPassword("");
      setGlobalStatus(t("profile.passwordUpdated"), { level: "SUCCESS" });
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToUpdate"), t),
        { level: "ERROR" },
      );
    } finally {
      releaseWsReconnects();
      setSaving(false);
    }
  }, [
    accountKind,
    authUser?.username,
    client,
    userId,
    username,
    hasPassword,
    currentPassword,
    newPassword,
    confirmPassword,
    login,
    setGlobalStatus,
    t,
  ]);

  const handleSelectHighlightColor = useCallback(
    async (highlightColor: string | null) => {
      setSavingHighlightColor(highlightColor ?? "default");
      try {
        const result = await changeAppearance({ highlightColor });
        if (result === "failed") {
          setGlobalStatus(t("profile.highlightColorSaveFailed"), {
            level: "ERROR",
          });
        } else if (result === "saved") {
          setGlobalStatus(t("profile.highlightColorSaved"), {
            level: "SUCCESS",
          });
        }
      } finally {
        setSavingHighlightColor(null);
      }
    },
    [changeAppearance, setGlobalStatus, t],
  );

  const handleHiddenFacetsChange = useCallback(
    async (hiddenFacets: UiSettingsFacet[]) => {
      if (!uiSettingsLoaded || uiSettingsLoading || savingHiddenFacets) {
        return;
      }

      const previous = uiSettings;
      setSavingHiddenFacets(true);
      setUiSettings({ ...uiSettings, hiddenFacets });
      const failed = (error: unknown) => {
        setUiSettings(previous);
        setGlobalStatus(
          userFacingGraphQlErrorMessage(
            error,
            t("error.fallback.failedToUpdateFacetVisibility"),
            t,
          ),
          { level: "ERROR" },
        );
      };
      try {
        // The shared input omits hiddenFacets so other saves keep it; this
        // save is the one that sends it.
        const result = await saveUiSettings((latest) => ({
          ...uiSettingsInputFromSettings(latest),
          hiddenFacets,
        }));
        if (result.error || !result.data?.setMyUiSettings) {
          failed(result.error);
          return;
        }
        setUiSettings(result.data.setMyUiSettings);
        setGlobalStatus(t("profile.facetVisibilitySaved"), {
          level: "SUCCESS",
        });
      } catch (error) {
        failed(error);
      } finally {
        setSavingHiddenFacets(false);
      }
    },
    [
      saveUiSettings,
      savingHiddenFacets,
      setGlobalStatus,
      setUiSettings,
      uiSettings,
      uiSettingsLoaded,
      uiSettingsLoading,
      t,
    ],
  );

  const handleDiscoveryShowAdultChange = useCallback(
    async (discoveryShowAdult: boolean) => {
      if (!uiSettingsLoaded || uiSettingsLoading || savingDiscoveryShowAdult) {
        return;
      }

      setSavingDiscoveryShowAdult(true);
      const failed = (error: unknown) => {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(
            error,
            t("error.fallback.failedToUpdateDiscoveryShowAdult"),
            t,
          ),
          { level: "ERROR" },
        );
      };
      try {
        // The server applies this choice to every discovery answer, so the
        // switch follows what was saved and is never ahead of it.
        const result = await saveUiSettings((latest) => ({
          ...uiSettingsInputFromSettings(latest),
          discoveryShowAdult,
        }));
        if (result.error || !result.data?.setMyUiSettings) {
          failed(result.error);
          return;
        }
        setUiSettings(result.data.setMyUiSettings);
        setGlobalStatus(t("profile.discoveryShowAdultSaved"), {
          level: "SUCCESS",
        });
      } catch (error) {
        failed(error);
      } finally {
        setSavingDiscoveryShowAdult(false);
      }
    },
    [
      saveUiSettings,
      savingDiscoveryShowAdult,
      setGlobalStatus,
      setUiSettings,
      uiSettingsLoaded,
      uiSettingsLoading,
      t,
    ],
  );

  const handleHideSponsorButtonChange = useCallback(
    async (hideSponsorButton: boolean) => {
      if (
        !uiSettingsLoaded ||
        uiSettingsLoading ||
        savingSponsorPreference ||
        uiSettings.hideSponsorButton === hideSponsorButton
      ) {
        return;
      }

      const previous = uiSettings;
      const next: UiSettings = { ...uiSettings, hideSponsorButton };
      setSavingSponsorPreference(true);
      setUiSettings(next);
      try {
        const result = await saveUiSettings((latest) =>
          uiSettingsInputFromSettings({ ...latest, hideSponsorButton }),
        );
        if (result.error || !result.data?.setMyUiSettings) {
          setUiSettings(previous);
          setGlobalStatus(
            userFacingGraphQlErrorMessage(
              result.error,
              t("error.fallback.failedToUpdateSponsorPreference"),
              t,
            ),
            { level: "ERROR" },
          );
          return;
        }
        setUiSettings(result.data.setMyUiSettings);
        setGlobalStatus("Sponsor preference saved.", { level: "SUCCESS" });
      } catch (error) {
        setUiSettings(previous);
        setGlobalStatus(
          userFacingGraphQlErrorMessage(
            error,
            t("error.fallback.failedToUpdateSponsorPreference"),
            t,
          ),
          { level: "ERROR" },
        );
      } finally {
        setSavingSponsorPreference(false);
      }
    },
    [
      saveUiSettings,
      savingSponsorPreference,
      setGlobalStatus,
      setUiSettings,
      uiSettings,
      uiSettingsLoaded,
      uiSettingsLoading,
      t,
    ],
  );

  useEffect(() => {
    if (!userId) {
      setHasPassword(false);
      setAccountKind(null);
      return;
    }

    let cancelled = false;

    (async () => {
      setHasPassword(null);
      setAccountKind(null);
      try {
        const result = await client
          .query<{
            me?: Pick<AuthUser, "id" | "hasPassword" | "accountKind"> | null;
          }>(meQuery, {})
          .toPromise();
        if (cancelled) return;

        if (result.error) {
          setGlobalStatus(
            userFacingGraphQlErrorMessage(
              result.error,
              t("status.apiError"),
              t,
            ),
            { level: "ERROR" },
          );
          setHasPassword(false);
          setAccountKind(null);
          return;
        }

        const currentUser = result.data?.me;
        const isProfileUser = currentUser?.id === userId;
        setHasPassword(isProfileUser && currentUser.hasPassword === true);
        setAccountKind(
          isProfileUser ? (currentUser.accountKind ?? "LOCAL") : null,
        );
      } catch (error) {
        if (!cancelled) {
          setHasPassword(false);
          setAccountKind(null);
          setGlobalStatus(
            userFacingGraphQlErrorMessage(
              error,
              t("profile.passkeyOperationFailed"),
              t,
            ),
            { level: "ERROR" },
          );
        }
      }
    })();

    return () => {
      cancelled = true;
    };
  }, [client, setGlobalStatus, t, userId]);

  const loadPasskeys = useCallback(async () => {
    const generation = ++passkeyLoadGenerationRef.current;
    if (
      !shouldLoadProfilePasskeys({
        authLoading,
        effectiveFormLoginEnabled: effectiveFormLoginEnabled === true,
        passkeyEnabled,
        userId,
      })
    ) {
      setPasskeys([]);
      setLoadingPasskeys(false);
      return;
    }

    setLoadingPasskeys(true);
    try {
      const result = await client
        .query<{ myPasskeys?: PasskeySummary[] }>(myPasskeysQuery, {})
        .toPromise();
      if (generation !== passkeyLoadGenerationRef.current) {
        return;
      }
      if (result.error) {
        if (isPasskeyFormLoginDisabledError(result.error)) {
          setPasskeys([]);
          return;
        }

        setGlobalStatus(
          userFacingGraphQlErrorMessage(result.error, t("status.apiError"), t),
          { level: "ERROR" },
        );
        return;
      }

      setPasskeys(result.data?.myPasskeys ?? []);
    } catch (error) {
      if (generation === passkeyLoadGenerationRef.current) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(
            error,
            t("profile.passkeyOperationFailed"),
            t,
          ),
          { level: "ERROR" },
        );
      }
    } finally {
      if (generation === passkeyLoadGenerationRef.current) {
        setLoadingPasskeys(false);
      }
    }
  }, [
    authLoading,
    client,
    effectiveFormLoginEnabled,
    passkeyEnabled,
    setGlobalStatus,
    t,
    userId,
  ]);

  useEffect(() => {
    void loadPasskeys();
    return () => {
      passkeyLoadGenerationRef.current += 1;
    };
  }, [loadPasskeys]);

  const loadOauthApps = useCallback(async () => {
    if (!userId) {
      setOauthApps([]);
      setLoadingOauthApps(false);
      return;
    }

    setLoadingOauthApps(true);
    try {
      const result = await client
        .query<{ myOauthApps?: OAuthConnectedApp[] }>(myOauthAppsQuery, {})
        .toPromise();
      if (result.error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(result.error, t("status.apiError"), t),
          { level: "ERROR" },
        );
        return;
      }
      setOauthApps(result.data?.myOauthApps ?? []);
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(
          error,
          t("error.fallback.connectedAppsCouldNotBeLoaded"),
          t,
        ),
        { level: "ERROR" },
      );
    } finally {
      setLoadingOauthApps(false);
    }
  }, [client, setGlobalStatus, userId, t]);

  useEffect(() => {
    void loadOauthApps();
  }, [loadOauthApps]);

  const loadTotp = useCallback(async () => {
    if (!userId) {
      setTotpStatus(null);
      setLoadingTotp(false);
      return;
    }

    setLoadingTotp(true);
    try {
      const result = await client
        .query<{ myTotp?: TotpStatus }>(myTotpQuery, {})
        .toPromise();
      if (result.error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(result.error, t("status.apiError"), t),
          { level: "ERROR" },
        );
        return;
      }
      setTotpStatus(result.data?.myTotp ?? null);
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(
          error,
          t("profile.totpOperationFailed"),
          t,
        ),
        { level: "ERROR" },
      );
    } finally {
      setLoadingTotp(false);
    }
  }, [client, setGlobalStatus, t, userId]);

  useEffect(() => {
    void loadTotp();
  }, [loadTotp]);

  const loadLinkedAccounts = useCallback(async () => {
    if (!userId) {
      setLinkedAccounts([]);
      setLoadingLinkedAccounts(false);
      return;
    }

    setLoadingLinkedAccounts(true);
    try {
      const result = await client
        .query<{ linkedAccounts?: LinkedAccount[] }>(linkedAccountsQuery, {
          userId,
        })
        .toPromise();
      if (result.error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(result.error, t("status.apiError"), t),
          { level: "ERROR" },
        );
        return;
      }
      setLinkedAccounts(
        (result.data?.linkedAccounts ?? []).filter(
          (account) =>
            account.provider === "OIDC" ||
            isVisibleExternalAccountProvider(account.provider),
        ),
      );
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(
          error,
          t("profile.linkedAccountsLoadFailed"),
          t,
        ),
        { level: "ERROR" },
      );
    } finally {
      setLoadingLinkedAccounts(false);
    }
  }, [client, setGlobalStatus, t, userId]);

  useEffect(() => {
    void loadLinkedAccounts();
  }, [loadLinkedAccounts]);

  const loadExternalAuthSettings = useCallback(async () => {
    if (!userId) {
      setExternalAuthSettings(DEFAULT_EXTERNAL_AUTH_RUNTIME_SETTINGS);
      setLoadingLinkOptions(false);
      return;
    }

    setLoadingLinkOptions(true);
    try {
      const result = await client
        .query<{ externalAuthRuntimeSettings?: ExternalAuthRuntimeSettings }>(
          externalAuthRuntimeSettingsQuery,
          {},
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (result.error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(result.error, t("status.apiError"), t),
          { level: "ERROR" },
        );
        return;
      }
      setExternalAuthSettings(
        result.data?.externalAuthRuntimeSettings ??
          DEFAULT_EXTERNAL_AUTH_RUNTIME_SETTINGS,
      );
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(
          error,
          t("profile.linkAccountLoadFailed"),
          t,
        ),
        { level: "ERROR" },
      );
    } finally {
      setLoadingLinkOptions(false);
    }
  }, [client, setGlobalStatus, t, userId]);

  useEffect(() => {
    void loadExternalAuthSettings();
  }, [loadExternalAuthSettings]);

  const linkableConnections = useMemo(() => {
    const linkedPairs = new Set(
      linkedAccounts.map(
        (account) => `${account.provider}:${account.connectionId}`,
      ),
    );

    const eligibleForProvider = (provider: ExternalAccountProvider) => {
      if (
        !isVisibleExternalAccountProvider(provider) ||
        !externalAuthSettings.linkingProviders.includes(provider)
      ) {
        return [];
      }

      return connectionsForProvider(externalAuthSettings, provider).filter(
        (connection) =>
          connection.linkingEnabled &&
          !linkedPairs.has(`${provider}:${connection.id}`),
      );
    };

    return {
      jellyfin: eligibleForProvider("JELLYFIN"),
      plex: eligibleForProvider("PLEX"),
      emby: eligibleForProvider("EMBY"),
    };
  }, [externalAuthSettings, linkedAccounts]);

  const linkedAccountConnectionLabels = useMemo(() => {
    const labels: Record<string, string> = {};
    VISIBLE_EXTERNAL_ACCOUNT_PROVIDERS.forEach((provider) => {
      connectionsForProvider(externalAuthSettings, provider).forEach(
        (connection) => {
          labels[`${provider}:${connection.id}`] =
            connectionLabelForDisplay(connection);
        },
      );
    });
    return labels;
  }, [externalAuthSettings]);

  const handleAddPasskey = useCallback(async () => {
    if (!userId) return;

    setAddingPasskey(true);
    try {
      const passkey = await registerPasskey(client);
      setPasskeys((current) => [...current, passkey]);
      setGlobalStatus(t("profile.passkeyAdded"));
    } catch (error) {
      if (requestSecurityReauthentication(error, { kind: "add-passkey" }))
        return;
      setGlobalStatus(formatPasskeyError(error), passkeyFailureOptions(error));
    } finally {
      setAddingPasskey(false);
    }
  }, [
    client,
    formatPasskeyError,
    requestSecurityReauthentication,
    setGlobalStatus,
    t,
    userId,
  ]);

  const handleDeletePasskey = useCallback(
    async (id: string) => {
      setDeletingPasskeyId(id);
      try {
        const result = await client
          .mutation<{ deleteMyPasskey?: { id?: string } }, { id: string }>(
            deleteMyPasskeyMutation,
            { id },
          )
          .toPromise();
        const deleted = result.data?.deleteMyPasskey;
        if (result.error || !deleted?.id) {
          if (
            requestSecurityReauthentication(result.error, {
              kind: "delete-passkey",
              id,
            })
          )
            return;
          setGlobalStatus(
            userFacingGraphQlErrorMessage(
              result.error,
              t("profile.passkeyDeleteFailed"),
              t,
            ),
            { level: "ERROR" },
          );
          return;
        }

        setPasskeys((current) =>
          current.filter((passkey) => passkey.id !== id),
        );
        setGlobalStatus(t("profile.passkeyDeleted"), { level: "SUCCESS" });
      } catch (error) {
        if (
          requestSecurityReauthentication(error, { kind: "delete-passkey", id })
        )
          return;
        setGlobalStatus(
          userFacingGraphQlErrorMessage(
            error,
            t("profile.passkeyDeleteFailed"),
            t,
          ),
          { level: "ERROR" },
        );
      } finally {
        setDeletingPasskeyId(null);
      }
    },
    [client, requestSecurityReauthentication, setGlobalStatus, t],
  );

  const handleRevokeOauthApp = useCallback(
    async (grantId: string) => {
      setRevokingOauthGrantId(grantId);
      try {
        const result = await client
          .mutation<
            { revokeMyOauthApp?: { grantId?: string; revoked?: boolean } },
            { grantId: string }
          >(revokeMyOauthAppMutation, { grantId })
          .toPromise();
        if (result.error || result.data?.revokeMyOauthApp?.revoked !== true) {
          setGlobalStatus(
            userFacingGraphQlErrorMessage(
              result.error,
              t("error.fallback.connectedAppCouldNotBeRevoked"),
              t,
            ),
            { level: "ERROR" },
          );
          return;
        }

        setOauthApps((current) =>
          current.filter((app) => app.grantId !== grantId),
        );
        setGlobalStatus("Connected app revoked.");
      } catch (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(
            error,
            t("error.fallback.connectedAppCouldNotBeRevoked"),
            t,
          ),
          { level: "ERROR" },
        );
      } finally {
        setRevokingOauthGrantId(null);
      }
    },
    [client, setGlobalStatus, t],
  );

  const handleStartTotpEnrollment = useCallback(async () => {
    setTotpBusy(true);
    setTotpRecoveryCodes([]);
    try {
      const result = await client
        .mutation<{ totpEnrollmentStart?: TotpEnrollmentStart }>(
          totpEnrollmentStartMutation,
          {},
        )
        .toPromise();
      if (result.error || !result.data?.totpEnrollmentStart) {
        if (
          requestSecurityReauthentication(result.error, {
            kind: "start-totp-enrollment",
          })
        )
          return;
        setGlobalStatus(
          userFacingGraphQlErrorMessage(
            result.error,
            t("profile.totpOperationFailed"),
            t,
          ),
          { level: "ERROR" },
        );
        return;
      }
      setTotpEnrollment(result.data.totpEnrollmentStart);
      setTotpEnrollmentCode("");
    } catch (error) {
      if (
        requestSecurityReauthentication(error, {
          kind: "start-totp-enrollment",
        })
      )
        return;
      setGlobalStatus(
        userFacingGraphQlErrorMessage(
          error,
          t("profile.totpOperationFailed"),
          t,
        ),
        { level: "ERROR" },
      );
    } finally {
      setTotpBusy(false);
    }
  }, [client, requestSecurityReauthentication, setGlobalStatus, t]);

  const handleCompleteTotpEnrollment = useCallback(async () => {
    if (!totpEnrollment || totpEnrollmentCode.length !== TOTP_CODE_LENGTH)
      return;

    setTotpBusy(true);
    try {
      const result = await client
        .mutation<
          { totpEnrollmentComplete?: TotpEnrollmentComplete },
          { input: { challengeId: string; code: string } }
        >(totpEnrollmentCompleteMutation, {
          input: {
            challengeId: totpEnrollment.challengeId,
            code: totpEnrollmentCode,
          },
        })
        .toPromise();
      const completed = result.data?.totpEnrollmentComplete;
      if (result.error || !completed) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(
            result.error,
            t("profile.totpOperationFailed"),
            t,
          ),
          { level: "ERROR" },
        );
        return;
      }
      setTotpStatus(completed.status);
      setTotpRecoveryCodes(completed.recoveryCodes);
      setTotpEnrollment(null);
      setTotpEnrollmentCode("");
      setGlobalStatus(t("profile.totpEnabled"));
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(
          error,
          t("profile.totpOperationFailed"),
          t,
        ),
        { level: "ERROR" },
      );
    } finally {
      setTotpBusy(false);
    }
  }, [client, setGlobalStatus, t, totpEnrollment, totpEnrollmentCode]);

  const handleDisableTotp = useCallback(async () => {
    if (totpActionCode.length !== TOTP_CODE_LENGTH) return;

    setTotpBusy(true);
    try {
      const result = await client
        .mutation<{ totpDisable?: TotpStatus }, { input: { code: string } }>(
          totpDisableMutation,
          { input: { code: totpActionCode } },
        )
        .toPromise();
      const disabled = result.data?.totpDisable;
      if (result.error || !disabled) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(
            result.error,
            t("profile.totpOperationFailed"),
            t,
          ),
          { level: "ERROR" },
        );
        return;
      }
      setTotpStatus(disabled);
      setTotpActionCode("");
      setTotpRecoveryCodes([]);
      setGlobalStatus(t("profile.totpDisabled"));
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(
          error,
          t("profile.totpOperationFailed"),
          t,
        ),
        { level: "ERROR" },
      );
    } finally {
      setTotpBusy(false);
    }
  }, [client, setGlobalStatus, t, totpActionCode]);

  const handleRegenerateTotpRecoveryCodes = useCallback(async () => {
    if (totpActionCode.length !== TOTP_CODE_LENGTH) return;

    setTotpBusy(true);
    try {
      const result = await client
        .mutation<
          { totpRegenerateRecoveryCodes?: TotpEnrollmentComplete },
          { input: { code: string } }
        >(totpRegenerateRecoveryCodesMutation, {
          input: { code: totpActionCode },
        })
        .toPromise();
      const regenerated = result.data?.totpRegenerateRecoveryCodes;
      if (result.error || !regenerated) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(
            result.error,
            t("profile.totpOperationFailed"),
            t,
          ),
          { level: "ERROR" },
        );
        return;
      }
      setTotpStatus(regenerated.status);
      setTotpRecoveryCodes(regenerated.recoveryCodes);
      setTotpActionCode("");
      setGlobalStatus(t("profile.totpRecoveryCodesRegenerated"));
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(
          error,
          t("profile.totpOperationFailed"),
          t,
        ),
        { level: "ERROR" },
      );
    } finally {
      setTotpBusy(false);
    }
  }, [client, setGlobalStatus, t, totpActionCode]);

  const handleStartOidcLink = useCallback(async () => {
    setOidcLinkBusy(true);
    setOidcLinkFailure(null);
    try {
      const { data, error } = await client
        .mutation<{ startOidcLink?: string }>(startOidcLinkMutation, {})
        .toPromise();
      if (error) {
        if (requestSecurityReauthentication(error, { kind: "link-oidc" })) {
          return;
        }
        throw error;
      }
      if (!data?.startOidcLink) throw new Error("link could not start");
      window.location.assign(
        `${getRuntimeBackendUrl("/auth/oidc/start")}?${new URLSearchParams({
          ticket: data.startOidcLink,
        }).toString()}`,
      );
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("sso.linkFailed"), t),
        { level: "ERROR" },
      );
    } finally {
      setOidcLinkBusy(false);
    }
  }, [client, requestSecurityReauthentication, setGlobalStatus, t]);

  useEffect(() => {
    if (typeof window === "undefined") return;
    // The provider can send the browser back to this page while it is already
    // open, so the address is read on arrival and on every fragment change.
    const readReturn = () => {
      const fragment = new URLSearchParams(
        window.location.hash.replace(/^#/, ""),
      );
      const query = new URLSearchParams(window.location.search);
      const code = fragment.get("oidc_link");
      const refusal = query.get("oidc_error");
      if (!code && !refusal) return;
      query.delete("oidc_error");
      const search = query.toString();
      // The code is a single-use secret; keep it out of the history entry.
      // Clearing it here also means a later read finds nothing to do.
      window.history.replaceState(
        window.history.state,
        "",
        `${window.location.pathname}${search ? `?${search}` : ""}`,
      );
      if (refusal) {
        const message = t(oidcRefusalKey(refusal));
        setOidcLinkFailure({ reason: refusal, message });
        setGlobalStatus(message, { level: "ERROR" });
        return;
      }
      if (!code) return;
      setOidcLinkFailure(null);
      // The provider confirmed who this is; the link is written only now,
      // for the person signed in here.
      void client
        .mutation<{ completeOidcLink?: boolean }>(completeOidcLinkMutation, {
          code,
        })
        .toPromise()
        .then(({ data, error }) => {
          if (error || !data?.completeOidcLink) {
            throw error ?? new Error("link could not complete");
          }
          setGlobalStatus(t("sso.linked"));
          void loadLinkedAccounts();
        })
        .catch((error: unknown) => {
          const message = userFacingGraphQlErrorMessage(
            error,
            t("sso.linkFailed"),
            t,
          );
          setOidcLinkFailure({
            reason: oidcRefusalReason(error) ?? "UNKNOWN",
            message,
          });
          setGlobalStatus(message, { level: "ERROR" });
        });
    };
    readReturn();
    window.addEventListener("hashchange", readReturn);
    return () => window.removeEventListener("hashchange", readReturn);
  }, [client, loadLinkedAccounts, setGlobalStatus, t]);

  useEffect(() => {
    let cancelled = false;
    void client
      .query<{ singleSignOnSignIn?: { displayName: string } | null }>(
        singleSignOnSignInQuery,
        {},
      )
      .toPromise()
      .then(({ data }) => {
        if (!cancelled) {
          setSingleSignOnName(data?.singleSignOnSignIn?.displayName ?? null);
        }
      })
      .catch(() => {
        // Linking stays hidden when this cannot load.
      });
    return () => {
      cancelled = true;
    };
  }, [client]);

  useEffect(() => {
    const resumed = consumeReauthenticatedAction(
      pendingSecurityFactorAction,
      securityReauthenticationGeneration,
    );
    if (!resumed.action) return;

    const action = resumed.action;
    setPendingSecurityFactorAction(resumed.pending);
    void (async () => {
      switch (action.kind) {
        case "add-passkey":
          await handleAddPasskey();
          break;
        case "start-totp-enrollment":
          await handleStartTotpEnrollment();
          break;
        case "delete-passkey":
          await handleDeletePasskey(action.id);
          break;
        case "link-oidc":
          await handleStartOidcLink();
          break;
      }
    })();
  }, [
    handleAddPasskey,
    handleDeletePasskey,
    handleStartOidcLink,
    handleStartTotpEnrollment,
    pendingSecurityFactorAction,
    securityReauthenticationGeneration,
  ]);

  const handleUnlinkExternalAccount = useCallback(
    async (id: string) => {
      setUnlinkingAccountId(id);
      try {
        const result = await client
          .mutation<
            { unlinkExternalAccount?: { linkedAccountId?: string } },
            { linkedAccountId: string }
          >(unlinkExternalAccountMutation, { linkedAccountId: id })
          .toPromise();
        if (
          result.error ||
          !result.data?.unlinkExternalAccount?.linkedAccountId
        ) {
          setGlobalStatus(
            userFacingGraphQlErrorMessage(
              result.error,
              t("profile.linkedAccountUnlinkFailed"),
              t,
            ),
            { level: "ERROR" },
          );
          return;
        }

        setLinkedAccounts((current) =>
          current.filter((account) => account.id !== id),
        );
        notifyExternalAccountInviteSourcesChanged();
        setGlobalStatus(t("profile.linkedAccountUnlinked"));
      } catch (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(
            error,
            t("profile.linkedAccountUnlinkFailed"),
            t,
          ),
          { level: "ERROR" },
        );
      } finally {
        setUnlinkingAccountId(null);
      }
    },
    [client, setGlobalStatus, t],
  );

  const handleStartLinkAccount = useCallback(
    (provider: ExternalAccountProvider) => {
      if (!isVisibleExternalAccountProvider(provider)) {
        return;
      }
      const connections =
        provider === "JELLYFIN"
          ? linkableConnections.jellyfin
          : provider === "EMBY"
            ? linkableConnections.emby
            : linkableConnections.plex;
      setLinkingProvider(provider);
      setLinkAccountError(null);
      setLinkAccountDraft({
        provider,
        connectionId: connections[0]?.id ?? "",
        jellyfinUsername: "",
        jellyfinPassword: "",
        embyMode: "LOCAL",
      });
    },
    [
      linkableConnections.emby,
      linkableConnections.jellyfin,
      linkableConnections.plex,
    ],
  );

  const handleCancelLinkAccount = useCallback(() => {
    setLinkingProvider(null);
    setLinkAccountError(null);
    setLinkAccountDraft((current) => ({
      ...current,
      jellyfinPassword: "",
    }));
  }, []);

  // Read the selected connection's accounts only while a username link form
  // is open for someone who manages connections, and again whenever the
  // selection changes. Any failure keeps the free-text username field.
  const serverAccountsConnectionId = shouldListServerAccounts({
    provider: linkingProvider,
    embyMode: linkAccountDraft.embyMode,
    connectionId: linkAccountDraft.connectionId,
    canManageConnections,
  })
    ? linkAccountDraft.connectionId
    : "";
  useEffect(() => {
    if (!serverAccountsConnectionId) {
      return undefined;
    }
    let current = true;
    const connectionId = serverAccountsConnectionId;
    client
      .query<{
        mediaServerConnectionAccounts?: MediaServerConnectionAccount[];
      }>(
        mediaServerConnectionAccountsQuery,
        { connectionId },
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then(
        (result) => {
          if (!current) {
            return;
          }
          const accounts = result.error
            ? null
            : (result.data?.mediaServerConnectionAccounts ?? null);
          if (!accounts) {
            setServerAccounts(null);
            return;
          }
          setServerAccounts({ connectionId, accounts });
          const options = serverAccountOptions(accounts);
          setLinkAccountDraft((draft) =>
            draft.connectionId === connectionId
              ? {
                  ...draft,
                  jellyfinUsername: selectableUsername(
                    draft.jellyfinUsername,
                    options,
                  ),
                }
              : draft,
          );
        },
        () => {
          if (current) {
            setServerAccounts(null);
          }
        },
      );
    return () => {
      current = false;
    };
  }, [client, serverAccountsConnectionId]);
  const linkAccountServerOptions = useMemo(
    () =>
      serverAccounts &&
      serverAccountsConnectionId &&
      serverAccounts.connectionId === serverAccountsConnectionId
        ? serverAccountOptions(serverAccounts.accounts)
        : null,
    [serverAccounts, serverAccountsConnectionId],
  );

  const handleLinkAccountConnectionChange = useCallback(
    (connectionId: string) => {
      const connection = linkableConnections.emby.find(
        (candidate) => candidate.id === connectionId,
      );
      setLinkAccountDraft((current) => ({
        ...current,
        connectionId,
        embyMode:
          current.provider === "EMBY"
            ? effectiveEmbyLinkMode(
                current.embyMode,
                connection?.embyConnectEnabled === true,
              )
            : current.embyMode,
      }));
    },
    [linkableConnections.emby],
  );

  const handleLinkAccountUsernameChange = useCallback(
    (jellyfinUsername: string) => {
      setLinkAccountDraft((current) => ({ ...current, jellyfinUsername }));
    },
    [],
  );

  const handleLinkAccountPasswordChange = useCallback(
    (jellyfinPassword: string) => {
      setLinkAccountDraft((current) => ({ ...current, jellyfinPassword }));
    },
    [],
  );

  const handleSubmitJellyfinLink = useCallback(
    async (event: FormEvent<HTMLFormElement>) => {
      event.preventDefault();
      // Same completeness rule the submit button uses, so the two cannot drift.
      // `busy` is false here because re-entrancy is already prevented by the
      // disabled button; this check is only about the draft being complete.
      if (
        linkingProvider !== "JELLYFIN" ||
        !canSubmitJellyfinLink({
          connectionId: linkAccountDraft.connectionId,
          username: linkAccountDraft.jellyfinUsername,
          busy: false,
        })
      ) {
        return;
      }
      setLinkAccountBusy(true);
      setLinkAccountError(null);
      try {
        const result = await client
          .mutation<
            { linkJellyfinAccount?: LinkedAccount },
            {
              input: {
                connectionId: string;
                username: string;
                password: string;
              };
            }
          >(linkJellyfinAccountMutation, {
            input: {
              connectionId: linkAccountDraft.connectionId,
              username: linkAccountDraft.jellyfinUsername.trim(),
              password: linkAccountDraft.jellyfinPassword,
            },
          })
          .toPromise();

        if (result.error || !result.data?.linkJellyfinAccount) {
          const message = userFacingGraphQlErrorMessage(
            result.error,
            t("profile.linkAccountFailed"),
            t,
          );
          setLinkAccountError(message);
          setGlobalStatus(message, { level: "ERROR" });
          return;
        }

        setLinkingProvider(null);
        setLinkAccountDraft((current) => ({
          ...current,
          jellyfinPassword: "",
        }));
        await loadLinkedAccounts();
        notifyExternalAccountInviteSourcesChanged();
        setGlobalStatus(t("profile.linkAccountLinked"));
      } catch (error) {
        const message = userFacingGraphQlErrorMessage(
          error,
          t("profile.linkAccountFailed"),
          t,
        );
        setLinkAccountError(message);
        setGlobalStatus(message, { level: "ERROR" });
      } finally {
        setLinkAccountDraft((current) => ({
          ...current,
          jellyfinPassword: "",
        }));
        setLinkAccountBusy(false);
      }
    },
    [
      client,
      linkAccountDraft,
      linkingProvider,
      loadLinkedAccounts,
      setGlobalStatus,
      t,
    ],
  );

  const handleSubmitEmbyLink = useCallback(
    async (event: FormEvent<HTMLFormElement>) => {
      event.preventDefault();
      if (
        linkingProvider !== "EMBY" ||
        !linkAccountDraft.connectionId ||
        !linkAccountDraft.jellyfinUsername.trim()
      ) {
        return;
      }
      const selectedConnection = linkableConnections.emby.find(
        (connection) => connection.id === linkAccountDraft.connectionId,
      );
      const embyMode = effectiveEmbyLinkMode(
        linkAccountDraft.embyMode,
        selectedConnection?.embyConnectEnabled === true,
      );

      setLinkAccountBusy(true);
      setLinkAccountError(null);
      try {
        const result = await client
          .mutation<
            { linkEmbyAccount?: LinkedAccount },
            {
              input: {
                connectionId: string;
                mode: "LOCAL" | "CONNECT";
                username: string;
                password: string;
              };
            }
          >(linkEmbyAccountMutation, {
            input: {
              connectionId: linkAccountDraft.connectionId,
              mode: embyMode,
              username: linkAccountDraft.jellyfinUsername.trim(),
              password: linkAccountDraft.jellyfinPassword,
            },
          })
          .toPromise();

        if (result.error || !result.data?.linkEmbyAccount) {
          throw result.error ?? new Error(t("profile.linkAccountFailed"));
        }
        setLinkingProvider(null);
        await loadLinkedAccounts();
        notifyExternalAccountInviteSourcesChanged();
        setGlobalStatus(t("profile.linkAccountLinked"));
      } catch (error) {
        const message = userFacingGraphQlErrorMessage(
          error,
          t("profile.linkAccountFailed"),
          t,
        );
        setLinkAccountError(message);
        setGlobalStatus(message, { level: "ERROR" });
      } finally {
        setLinkAccountDraft((current) => ({
          ...current,
          jellyfinPassword: "",
        }));
        setLinkAccountBusy(false);
      }
    },
    [
      client,
      linkAccountDraft,
      linkableConnections.emby,
      linkingProvider,
      loadLinkedAccounts,
      setGlobalStatus,
      t,
    ],
  );

  const handleSubmitPlexLink = useCallback(
    async (event: FormEvent<HTMLFormElement>) => {
      event.preventDefault();
      if (linkingProvider !== "PLEX" || !linkAccountDraft.connectionId) {
        return;
      }

      setLinkAccountBusy(true);
      setLinkAccountError(null);
      try {
        setGlobalStatus(t("auth.plexPinFlowPending"), { level: "SUCCESS" });
        const plexAuthToken = await authenticateWithPlexPin();
        const result = await client
          .mutation<
            { linkPlexAccount?: LinkedAccount },
            {
              input: { connectionId: string; plexAuthToken: string };
            }
          >(linkPlexAccountMutation, {
            input: {
              connectionId: linkAccountDraft.connectionId,
              plexAuthToken,
            },
          })
          .toPromise();

        if (result.error || !result.data?.linkPlexAccount) {
          const message = userFacingGraphQlErrorMessage(
            result.error,
            t("profile.linkAccountFailed"),
            t,
          );
          setLinkAccountError(message);
          setGlobalStatus(message, { level: "ERROR" });
          return;
        }

        setLinkingProvider(null);
        await loadLinkedAccounts();
        notifyExternalAccountInviteSourcesChanged();
        setGlobalStatus(t("profile.linkAccountLinked"));
      } catch (error) {
        const message = userFacingGraphQlErrorMessage(
          error,
          t("profile.linkAccountFailed"),
          t,
        );
        setLinkAccountError(message);
        setGlobalStatus(message, { level: "ERROR" });
      } finally {
        setLinkAccountBusy(false);
      }
    },
    [
      client,
      linkAccountDraft.connectionId,
      linkingProvider,
      loadLinkedAccounts,
      setGlobalStatus,
      t,
    ],
  );

  return (
    <>
      <SettingsProfileSection
        username={username}
        highlightColor={uiSettings.highlightColor}
        savingHighlightColor={savingHighlightColor}
        onSelectHighlightColor={handleSelectHighlightColor}
        hideSponsorButton={uiSettings.hideSponsorButton}
        savingSponsorPreference={savingSponsorPreference}
        onHideSponsorButtonChange={handleHideSponsorButtonChange}
        hiddenFacets={uiSettings.hiddenFacets}
        savingHiddenFacets={savingHiddenFacets}
        onHiddenFacetsChange={handleHiddenFacetsChange}
        discoveryShowAdult={uiSettings.discoveryShowAdult}
        discoveryShowAdultDisabled={!uiSettingsLoaded || uiSettingsLoading}
        savingDiscoveryShowAdult={savingDiscoveryShowAdult}
        onDiscoveryShowAdultChange={handleDiscoveryShowAdultChange}
        currentPassword={currentPassword}
        newPassword={newPassword}
        confirmPassword={confirmPassword}
        saving={saving}
        canChangePassword={accountKind === "LOCAL"}
        requiresCurrentPassword={hasPassword === true}
        onCurrentPasswordChange={setCurrentPassword}
        onNewPasswordChange={setNewPassword}
        onConfirmPasswordChange={setConfirmPassword}
        onChangePassword={handleChangePassword}
        showPasskeys={Boolean(userId)}
        canAddPasskey={Boolean(userId)}
        passkeys={passkeys}
        oauthApps={oauthApps}
        totpStatus={totpStatus}
        totpEnrollment={totpEnrollment}
        totpEnrollmentCode={totpEnrollmentCode}
        totpActionCode={totpActionCode}
        totpRecoveryCodes={totpRecoveryCodes}
        linkedAccounts={linkedAccounts}
        linkedAccountConnectionLabels={linkedAccountConnectionLabels}
        linkableJellyfinConnections={linkableConnections.jellyfin}
        linkablePlexConnections={linkableConnections.plex}
        linkableEmbyConnections={linkableConnections.emby}
        linkingProvider={linkingProvider}
        linkAccountConnectionId={linkAccountDraft.connectionId}
        linkAccountUsername={linkAccountDraft.jellyfinUsername}
        linkAccountServerOptions={linkAccountServerOptions}
        linkAccountPassword={linkAccountDraft.jellyfinPassword}
        linkAccountEmbyMode={linkAccountDraft.embyMode}
        linkAccountBusy={linkAccountBusy}
        linkAccountError={linkAccountError}
        loadingPasskeys={loadingPasskeys}
        loadingOauthApps={loadingOauthApps}
        loadingTotp={loadingTotp}
        loadingLinkedAccounts={loadingLinkedAccounts}
        loadingLinkOptions={loadingLinkOptions}
        addingPasskey={addingPasskey}
        totpBusy={totpBusy}
        deletingPasskeyId={deletingPasskeyId}
        revokingOauthGrantId={revokingOauthGrantId}
        unlinkingAccountId={unlinkingAccountId}
        onAddPasskey={handleAddPasskey}
        onDeletePasskey={handleDeletePasskey}
        onRevokeOauthApp={handleRevokeOauthApp}
        onStartTotpEnrollment={handleStartTotpEnrollment}
        onTotpEnrollmentCodeChange={(value) =>
          setTotpEnrollmentCode(sanitizeTotpCode(value))
        }
        onCompleteTotpEnrollment={handleCompleteTotpEnrollment}
        onTotpActionCodeChange={(value) =>
          setTotpActionCode(sanitizeTotpCode(value))
        }
        onDisableTotp={handleDisableTotp}
        onRegenerateTotpRecoveryCodes={handleRegenerateTotpRecoveryCodes}
        onStartLinkAccount={handleStartLinkAccount}
        onCancelLinkAccount={handleCancelLinkAccount}
        onLinkAccountConnectionChange={handleLinkAccountConnectionChange}
        onLinkAccountUsernameChange={handleLinkAccountUsernameChange}
        onLinkAccountPasswordChange={handleLinkAccountPasswordChange}
        onLinkAccountEmbyModeChange={(embyMode) =>
          setLinkAccountDraft((current) => ({ ...current, embyMode }))
        }
        onSubmitJellyfinLink={handleSubmitJellyfinLink}
        onSubmitEmbyLink={handleSubmitEmbyLink}
        onSubmitPlexLink={handleSubmitPlexLink}
        onUnlinkExternalAccount={handleUnlinkExternalAccount}
        singleSignOnName={singleSignOnName}
        oidcLinkBusy={oidcLinkBusy}
        oidcLinkFailure={oidcLinkFailure}
        onStartOidcLink={() => void handleStartOidcLink()}
      />
      {userId && listsOffered ? <ProfileListAccounts key={userId} /> : null}
      <ApiKeysPanel adoptSession={adoptSession} owner={authUser} />
      <Dialog
        open={securityReauthenticationOpen}
        onOpenChange={handleSecurityReauthenticationOpenChange}
      >
        <DialogContent id="settings-profile-reauth-dialog">
          <DialogHeader>
            <DialogTitle>{t("uiText.verifyAccountSecurity")}</DialogTitle>
            <DialogDescription>
              {t(
                "uiText.verifyACurrentFactorBeforeManagingPasskeysTOTPOrRecoveryCodes",
              )}
            </DialogDescription>
          </DialogHeader>
          <div className="flex flex-wrap gap-2">
            {hasPassword ? (
              <Button
                type="button"
                variant={
                  securityReauthenticationMethod === "password"
                    ? "default"
                    : "outline"
                }
                onClick={() => setSecurityReauthenticationMethod("password")}
                disabled={securityReauthenticationBusy}
              >
                {t("settings.securityConfirmPassword")}
              </Button>
            ) : null}
            {passkeys.length > 0 ? (
              <Button
                type="button"
                variant={
                  securityReauthenticationMethod === "passkey"
                    ? "default"
                    : "outline"
                }
                onClick={() => setSecurityReauthenticationMethod("passkey")}
                disabled={securityReauthenticationBusy}
              >
                {t("settings.passkey")}
              </Button>
            ) : null}
            {totpStatus?.enabled ? (
              <Button
                type="button"
                variant={
                  securityReauthenticationMethod === "totp"
                    ? "default"
                    : "outline"
                }
                onClick={() => setSecurityReauthenticationMethod("totp")}
                disabled={securityReauthenticationBusy}
              >
                {t("uiText.tOTPOrRecoveryCode")}
              </Button>
            ) : null}
          </div>
          {securityReauthenticationMethod === "password" && hasPassword ? (
            <>
              <Input
                id="settings-profile-reauth-password"
                type="password"
                value={securityReauthenticationPassword}
                onChange={(event) =>
                  setSecurityReauthenticationPassword(event.target.value)
                }
                autoComplete="current-password"
                ignorePasswordManagers
                placeholder={t("uiAttr.Current_password")}
                disabled={securityReauthenticationBusy}
              />
              <Button
                id="settings-profile-reauth-submit"
                type="button"
                onClick={handlePasswordSecurityReauthentication}
                disabled={
                  securityReauthenticationBusy ||
                  !securityReauthenticationPassword
                }
              >
                {t("uiText.verifyPassword")}
              </Button>
            </>
          ) : null}
          {securityReauthenticationMethod === "passkey" &&
          passkeys.length > 0 ? (
            <Button
              type="button"
              onClick={handlePasskeySecurityReauthentication}
              disabled={securityReauthenticationBusy}
            >
              {t("uiText.verifyWithPasskey")}
            </Button>
          ) : null}
          {securityReauthenticationMethod === "totp" && totpStatus?.enabled ? (
            <>
              {/* The label keeps Bitwarden from reading the recovery wording
                  above; see TotpCodeForm. */}
              <div>
                <Label
                  htmlFor="settings-profile-reauth-totp-code"
                  className="sr-only"
                >
                  {t("auth.totpCode")}
                </Label>
                <Input
                  id="settings-profile-reauth-totp-code"
                  value={securityReauthenticationCode}
                  onChange={(event) =>
                    setSecurityReauthenticationCode(event.target.value)
                  }
                  autoComplete="one-time-code"
                  placeholder={t("auth.totpCode")}
                  disabled={securityReauthenticationBusy}
                />
              </div>
              <Button
                type="button"
                onClick={handleTotpSecurityReauthentication}
                disabled={
                  securityReauthenticationBusy ||
                  !securityReauthenticationCode.trim()
                }
              >
                {t("uiText.verifyCode")}
              </Button>
            </>
          ) : null}
          {!hasPassword && passkeys.length === 0 && !totpStatus?.enabled ? (
            <p className="text-sm text-[var(--scry-muted3)]">
              {t(
                "uiText.thisAccountHasNoAvailableReauthenticationFactorSignOutAndSignInAgainThenRetryTheAccountSecurityChange",
              )}
            </p>
          ) : null}
        </DialogContent>
      </Dialog>
    </>
  );
}
