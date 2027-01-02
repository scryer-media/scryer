import * as React from "react";
import { useLocation, useNavigate } from "react-router";
import { useClient } from "urql";
import { toast } from "@/components/ui/sonner";
import { NetworkSharesPanel } from "@/components/containers/settings/network-shares-panel";
import { NetworkSettingsGroup } from "@/components/containers/settings/network-settings-group";
import { PairedDevicesPanel } from "@/components/containers/settings/paired-devices-panel";
import { OAuthClientRegistrationsPanel } from "@/components/containers/settings/oauth-client-registrations-panel";
import { SingleSignOnSettingsPanel } from "@/components/containers/settings/single-sign-on-settings-panel";
import { SettingsSecuritySection } from "@/components/views/settings/settings-security-section";
import { disposeWsClient } from "@/lib/graphql/ws-client";
import {
  setUserPasswordMutation,
  updateSecuritySettingsMutation,
} from "@/lib/graphql/mutations";
import { securitySettingsQuery } from "@/lib/graphql/queries";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import { useTranslate } from "@/lib/context/translate-context";
import { useAuth } from "@/lib/hooks/use-auth";
import type { SecuritySettings } from "@/lib/types/settings";
import { APP_PERMISSIONS, hasAppPermission } from "@/lib/utils/permissions";
import { readEnableFormLoginIntent } from "@/lib/utils/routing";
import { LatestWinsSaveQueue } from "@/lib/utils/latest-wins-save-queue";

const MIN_PASSWORD_LENGTH = 8;
const DEFAULT_ADMIN_PASSWORD_FORM_LOGIN_ERROR =
  "change the default admin password before enabling form login";

const DEFAULT_SECURITY_SETTINGS: SecuritySettings = {
  sessionDurationDays: 3,
  formLoginEnabled: false,
  passwordMinLength: MIN_PASSWORD_LENGTH,
  skipLoginForLocalIps: false,
  apiKeysRestrictToSystemSettingsUsers: false,
  mcpEnabled: true,
  mcpEnabledEnvOverride: null,
  mfaRequireConfigStepUp: false,
  mfaRequirePasswordLogin: false,
  mfaRequireJellyfinLogin: false,
  mfaRequireEmbyLogin: false,
  localTrustAllowedHosts: [],
  restrictLocalTrustToTrustedProxies: false,
  effectiveFormLoginEnabled: false,
  envOverrideActive: false,
  envOverrideDescription: null,
};

function errorMessage(
  error: unknown,
  fallback: string,
  translate?: Parameters<typeof userFacingGraphQlErrorMessage>[2],
) {
  return userFacingGraphQlErrorMessage(error, fallback, translate);
}

type LocalTrustChange = {
  allowedHosts?: string[];
  restrictToTrustedProxies?: boolean;
};

function parseAllowedHostsDraft(value: string): string[] {
  return value
    .split(/[\n,]/)
    .map((entry) => entry.trim())
    .filter(Boolean);
}

function parsePasswordMinLengthDraft(value: string): number | null {
  const trimmed = value.trim();
  if (!/^\d+$/.test(trimmed)) {
    return null;
  }

  const parsed = Number.parseInt(trimmed, 10);
  if (Number.isNaN(parsed) || parsed < MIN_PASSWORD_LENGTH) {
    return null;
  }

  return parsed;
}

export function SettingsSecurityContainer() {
  const navigate = useNavigate();
  const location = useLocation();
  const client = useClient();
  const t = useTranslate();
  const { token, user, login, adoptSession, logout } = useAuth();
  const [settings, setSettings] = React.useState<SecuritySettings>(
    DEFAULT_SECURITY_SETTINGS,
  );
  const [loading, setLoading] = React.useState(true);
  const [enableConfirmOpen, setEnableConfirmOpen] = React.useState(false);
  const [disableConfirmOpen, setDisableConfirmOpen] = React.useState(false);
  const [setPasswordOpen, setSetPasswordOpen] = React.useState(false);
  const [newPassword, setNewPassword] = React.useState("");
  const [newPasswordConfirm, setNewPasswordConfirm] = React.useState("");
  const [setPasswordError, setSetPasswordError] = React.useState<string | null>(
    null,
  );
  const enableIntentConsumedRef = React.useRef(false);
  const [confirmBusy, setConfirmBusy] = React.useState(false);
  const [saveBusy, setSaveBusy] = React.useState(false);
  const [confirmPassword, setConfirmPassword] = React.useState("");
  const [confirmError, setConfirmError] = React.useState<string | null>(null);
  const [passwordMinLengthDraft, setPasswordMinLengthDraft] = React.useState(
    String(DEFAULT_SECURITY_SETTINGS.passwordMinLength),
  );
  const settingsRef = React.useRef(settings);
  const [allowedHostsDraft, setAllowedHostsDraft] = React.useState("");
  const [sessionDurationDraft, setSessionDurationDraft] = React.useState(
    String(DEFAULT_SECURITY_SETTINGS.sessionDurationDays),
  );
  const [sessionSaveQueue] = React.useState(
    () => new LatestWinsSaveQueue<string>(),
  );
  const passwordMinLengthSaveQueueRef =
    React.useRef<LatestWinsSaveQueue<string> | null>(null);
  if (passwordMinLengthSaveQueueRef.current == null) {
    passwordMinLengthSaveQueueRef.current = new LatestWinsSaveQueue<string>();
  }
  const passwordMinLengthSaveToastRequestedRef = React.useRef(false);
  const canManageOAuthApplications =
    user != null &&
    hasAppPermission(user, APP_PERMISSIONS.manageSystemSettings);
  const canManageSingleSignOn =
    user != null &&
    hasAppPermission(user, APP_PERMISSIONS.manageUsers) &&
    hasAppPermission(user, APP_PERMISSIONS.managePermissions);

  React.useEffect(() => {
    settingsRef.current = settings;
  }, [settings]);

  React.useEffect(() => {
    setPasswordMinLengthDraft(String(settings.passwordMinLength));
  }, [settings.passwordMinLength]);
  React.useEffect(() => {
    setSessionDurationDraft(String(settings.sessionDurationDays));
  }, [settings.sessionDurationDays]);
  React.useEffect(() => {
    setAllowedHostsDraft(settings.localTrustAllowedHosts.join("\n"));
  }, [settings.localTrustAllowedHosts]);

  const draftPasswordMinLength = React.useMemo(
    () => parsePasswordMinLengthDraft(passwordMinLengthDraft),
    [passwordMinLengthDraft],
  );
  const effectivePasswordMinLength =
    draftPasswordMinLength ?? settings.passwordMinLength;

  const openSetPasswordDialog = React.useCallback(() => {
    setEnableConfirmOpen(false);
    setConfirmPassword("");
    setConfirmError(null);
    setNewPassword("");
    setNewPasswordConfirm("");
    setSetPasswordError(null);
    setSetPasswordOpen(true);
  }, []);

  React.useEffect(() => {
    let cancelled = false;

    (async () => {
      try {
        const securityResult = await client
          .query(securitySettingsQuery, {})
          .toPromise();
        if (securityResult.error) throw securityResult.error;
        if (cancelled) return;
        setSettings({
          ...DEFAULT_SECURITY_SETTINGS,
          ...securityResult.data?.securitySettings,
        });
      } catch (error) {
        if (!cancelled) {
          setSettings(DEFAULT_SECURITY_SETTINGS);
          toast.error(errorMessage(error, t("settings.securityLoadFailed"), t));
        }
      } finally {
        if (!cancelled) {
          setLoading(false);
        }
      }
    })();

    return () => {
      cancelled = true;
    };
  }, [client, t]);

  const applySecuritySettings = React.useCallback(
    async (
      formLoginEnabled: boolean,
      passwordMinLength: number,
      skipLoginForLocalIps: boolean,
      mfaRequireConfigStepUp: boolean,
      mfaRequirePasswordLogin: boolean,
      mfaRequireJellyfinLogin: boolean,
      mfaRequireEmbyLogin: boolean = settingsRef.current.mfaRequireEmbyLogin,
      apiKeysRestrictToSystemSettingsUsers?: boolean,
      sessionDurationDays?: number,
      mcpEnabled?: boolean,
      localTrust?: LocalTrustChange,
    ) => {
      const { data, error } = await client
        .mutation(updateSecuritySettingsMutation, {
          input: {
            formLoginEnabled,
            passwordMinLength,
            ...(sessionDurationDays === undefined
              ? {}
              : { sessionDurationDays }),
            skipLoginForLocalIps,
            mfaRequireConfigStepUp,
            mfaRequirePasswordLogin,
            mfaRequireJellyfinLogin,
            mfaRequireEmbyLogin,
            ...(apiKeysRestrictToSystemSettingsUsers === undefined
              ? {}
              : { apiKeysRestrictToSystemSettingsUsers }),
            ...(mcpEnabled === undefined ? {} : { mcpEnabled }),
            ...(localTrust?.allowedHosts === undefined
              ? {}
              : { localTrustAllowedHosts: localTrust.allowedHosts }),
            ...(localTrust?.restrictToTrustedProxies === undefined
              ? {}
              : {
                  restrictLocalTrustToTrustedProxies:
                    localTrust.restrictToTrustedProxies,
                }),
          },
        })
        .toPromise();

      if (error || !data?.updateSecuritySettings) {
        throw error ?? new Error(t("settings.securitySaveFailed"));
      }

      const nextSettings = {
        ...DEFAULT_SECURITY_SETTINGS,
        ...data.updateSecuritySettings,
      } as SecuritySettings;
      settingsRef.current = nextSettings;
      return nextSettings;
    },
    [client, t],
  );

  const runPasswordMinLengthSave = React.useCallback(
    async (submittedDraft: string) => {
      const currentSettings = settingsRef.current;
      const submittedPasswordMinLength =
        parsePasswordMinLengthDraft(submittedDraft);

      if (submittedPasswordMinLength == null) {
        setPasswordMinLengthDraft(String(currentSettings.passwordMinLength));
        passwordMinLengthSaveToastRequestedRef.current = false;
        toast.error(
          t("settings.securityPasswordMinLengthInvalid", {
            min: MIN_PASSWORD_LENGTH,
          }),
        );
        return;
      }

      if (submittedPasswordMinLength === currentSettings.passwordMinLength) {
        setPasswordMinLengthDraft(String(submittedPasswordMinLength));
        passwordMinLengthSaveToastRequestedRef.current = false;
        return;
      }

      setSaveBusy(true);
      try {
        const nextSettings = await applySecuritySettings(
          currentSettings.formLoginEnabled,
          submittedPasswordMinLength,
          currentSettings.skipLoginForLocalIps,
          currentSettings.mfaRequireConfigStepUp,
          currentSettings.mfaRequirePasswordLogin,
          currentSettings.mfaRequireJellyfinLogin,
        );
        settingsRef.current = nextSettings;
        setSettings(nextSettings);
        setPasswordMinLengthDraft(String(nextSettings.passwordMinLength));
        if (passwordMinLengthSaveToastRequestedRef.current) {
          toast.success(t("settings.securityPreferenceSaved"));
        }
      } catch (error) {
        setPasswordMinLengthDraft(
          String(settingsRef.current.passwordMinLength),
        );
        toast.error(errorMessage(error, t("settings.securitySaveFailed"), t));
      } finally {
        passwordMinLengthSaveToastRequestedRef.current = false;
        setSaveBusy(false);
      }
    },
    [applySecuritySettings, t],
  );

  const submitPasswordMinLength = React.useCallback(
    async (
      showSuccessToast: boolean,
      draftOverride?: string,
    ): Promise<SecuritySettings | null> => {
      if (showSuccessToast) {
        passwordMinLengthSaveToastRequestedRef.current = true;
      }

      if (loading || confirmBusy) {
        return null;
      }

      const submittedDraft = draftOverride ?? passwordMinLengthDraft;
      await passwordMinLengthSaveQueueRef.current?.enqueue(
        submittedDraft,
        runPasswordMinLengthSave,
      );
      return settingsRef.current;
    },
    [confirmBusy, loading, passwordMinLengthDraft, runPasswordMinLengthSave],
  );

  const handleToggle = React.useCallback(
    (enabled: boolean) => {
      if (enabled === settings.formLoginEnabled || confirmBusy || saveBusy) {
        return;
      }

      if (enabled) {
        if (user?.hasPassword === false) {
          openSetPasswordDialog();
          return;
        }

        setConfirmError(null);
        setConfirmPassword("");
        setEnableConfirmOpen(true);
        return;
      }

      setDisableConfirmOpen(true);
    },
    [
      confirmBusy,
      openSetPasswordDialog,
      saveBusy,
      settings.formLoginEnabled,
      user?.hasPassword,
    ],
  );

  // The header's "Enable login" entry lands here with a navigation-state
  // intent so the user sees the same dialog they would get from the button.
  // The ref only guards re-renders between consuming the intent and the
  // replace-navigation that clears it; once the state is clear it re-arms,
  // so a second header click while already on Security opens the dialog
  // again instead of being swallowed.
  React.useEffect(() => {
    if (!readEnableFormLoginIntent(location.state)) {
      enableIntentConsumedRef.current = false;
      return;
    }
    if (loading || enableIntentConsumedRef.current) {
      return;
    }
    enableIntentConsumedRef.current = true;
    navigate(location.pathname, { replace: true, state: null });
    handleToggle(true);
  }, [handleToggle, loading, location.pathname, location.state, navigate]);

  // Shared tail of both enable paths: prove the password, then flip the
  // setting and adopt the verified session. Failures land in the confirm
  // dialog either way, because by then the account has a password.
  const runEnableFormLogin = React.useCallback(
    async (password: string) => {
      const showError = (message: string) => {
        setEnableConfirmOpen(true);
        setConfirmError(message);
      };
      const effectiveChangesNow =
        !settings.envOverrideActive && !settings.effectiveFormLoginEnabled;

      setConfirmBusy(true);
      setConfirmError(null);

      let verifiedSession: Awaited<ReturnType<typeof login>>;
      const currentUsername = user?.username.trim();
      if (!currentUsername) {
        showError(t("settings.securityCredentialsInvalid"));
        setConfirmBusy(false);
        return;
      }

      try {
        verifiedSession = await login(currentUsername, password, {
          persistSession: false,
        });
      } catch {
        showError(t("settings.securityCredentialsInvalid"));
        setConfirmBusy(false);
        return;
      }

      if (
        !hasAppPermission(verifiedSession.user, APP_PERMISSIONS.manageUsers)
      ) {
        showError(t("settings.securityCredentialsInsufficient"));
        setConfirmBusy(false);
        return;
      }

      setEnableConfirmOpen(false);
      try {
        await submitPasswordMinLength(false);
        const nextSettings = await applySecuritySettings(
          true,
          effectivePasswordMinLength,
          settings.skipLoginForLocalIps,
          settings.mfaRequireConfigStepUp,
          settings.mfaRequirePasswordLogin,
          settings.mfaRequireJellyfinLogin,
        );
        setSettings(nextSettings);
        toast.success(
          effectiveChangesNow
            ? t("settings.securityEnabledSuccess")
            : t("settings.securityPreferenceSaved"),
        );

        if (effectiveChangesNow) {
          adoptSession(verifiedSession.token, verifiedSession.user);
          disposeWsClient();
          window.location.reload();
          return;
        }

        setEnableConfirmOpen(false);
        setConfirmPassword("");
        setConfirmError(null);
      } catch (error) {
        const saveErrorMessage = errorMessage(
          error,
          t("settings.securitySaveFailed"),
          t,
        );
        if (saveErrorMessage === DEFAULT_ADMIN_PASSWORD_FORM_LOGIN_ERROR) {
          openSetPasswordDialog();
          return;
        }

        showError(saveErrorMessage);
        toast.error(saveErrorMessage);
      } finally {
        setConfirmBusy(false);
      }
    },
    [
      adoptSession,
      applySecuritySettings,
      login,
      openSetPasswordDialog,
      settings.effectiveFormLoginEnabled,
      settings.envOverrideActive,
      settings.skipLoginForLocalIps,
      submitPasswordMinLength,
      settings.mfaRequireConfigStepUp,
      settings.mfaRequirePasswordLogin,
      settings.mfaRequireJellyfinLogin,
      t,
      effectivePasswordMinLength,
      user?.username,
    ],
  );

  const handleConfirmEnable = React.useCallback(
    () => runEnableFormLogin(confirmPassword),
    [confirmPassword, runEnableFormLogin],
  );

  const handleCancelEnable = React.useCallback(() => {
    if (confirmBusy) {
      return;
    }

    setEnableConfirmOpen(false);
    setConfirmPassword("");
    setConfirmError(null);
  }, [confirmBusy]);

  const handleConfirmSetPassword = React.useCallback(async () => {
    const password = newPassword;
    if (password.length < effectivePasswordMinLength) {
      setSetPasswordError(
        t("settings.securityPasswordTooShort", {
          count: effectivePasswordMinLength,
        }),
      );
      return;
    }
    if (password !== newPasswordConfirm) {
      setSetPasswordError(t("profile.passwordMismatch"));
      return;
    }
    const userId = user?.id;
    if (!userId) {
      setSetPasswordError(t("settings.securityCredentialsInvalid"));
      return;
    }

    setConfirmBusy(true);
    setSetPasswordError(null);
    try {
      const result = await client
        .mutation(setUserPasswordMutation, { input: { userId, password } })
        .toPromise();
      if (result.error) throw result.error;
    } catch (error) {
      setSetPasswordError(errorMessage(error, t("status.failedToUpdate"), t));
      setConfirmBusy(false);
      return;
    }

    setSetPasswordOpen(false);
    setConfirmPassword(password);
    await runEnableFormLogin(password);
  }, [
    client,
    effectivePasswordMinLength,
    newPassword,
    newPasswordConfirm,
    runEnableFormLogin,
    t,
    user?.id,
  ]);

  const handleCancelSetPassword = React.useCallback(() => {
    if (confirmBusy) {
      return;
    }
    setSetPasswordOpen(false);
    setNewPassword("");
    setNewPasswordConfirm("");
    setSetPasswordError(null);
  }, [confirmBusy]);

  const handleConfirmDisable = React.useCallback(async () => {
    const effectiveChangesNow =
      !settings.envOverrideActive && settings.effectiveFormLoginEnabled;

    setDisableConfirmOpen(false);
    setConfirmBusy(true);
    try {
      await submitPasswordMinLength(false);
      const nextSettings = await applySecuritySettings(
        false,
        effectivePasswordMinLength,
        settings.skipLoginForLocalIps,
        settings.mfaRequireConfigStepUp,
        settings.mfaRequirePasswordLogin,
        settings.mfaRequireJellyfinLogin,
      );
      setSettings(nextSettings);
      toast.success(
        effectiveChangesNow
          ? t("settings.securityDisabledSuccess")
          : t("settings.securityPreferenceSaved"),
      );

      if (effectiveChangesNow) {
        logout();
        disposeWsClient();
        window.location.reload();
        return;
      }

      setDisableConfirmOpen(false);
    } catch (error) {
      setDisableConfirmOpen(true);
      toast.error(errorMessage(error, t("settings.securitySaveFailed"), t));
    } finally {
      setConfirmBusy(false);
    }
  }, [
    applySecuritySettings,
    effectivePasswordMinLength,
    logout,
    settings.effectiveFormLoginEnabled,
    settings.envOverrideActive,
    settings.skipLoginForLocalIps,
    submitPasswordMinLength,
    settings.mfaRequireConfigStepUp,
    settings.mfaRequirePasswordLogin,
    settings.mfaRequireJellyfinLogin,
    t,
  ]);

  const handleCancelDisable = React.useCallback(() => {
    if (confirmBusy) {
      return;
    }

    setDisableConfirmOpen(false);
  }, [confirmBusy]);

  const handleSkipLocalIpsChange = React.useCallback(
    async (enabled: boolean) => {
      if (
        confirmBusy ||
        saveBusy ||
        enabled === settings.skipLoginForLocalIps
      ) {
        return;
      }

      await submitPasswordMinLength(false);
      setSaveBusy(true);
      try {
        const nextSettings = await applySecuritySettings(
          settings.formLoginEnabled,
          effectivePasswordMinLength,
          enabled,
          settings.mfaRequireConfigStepUp,
          settings.mfaRequirePasswordLogin,
          settings.mfaRequireJellyfinLogin,
        );
        setSettings(nextSettings);
        toast.success(t("settings.securityPreferenceSaved"));

        const bypassWasRevoked =
          settings.effectiveFormLoginEnabled &&
          settings.skipLoginForLocalIps &&
          !nextSettings.skipLoginForLocalIps;
        if (bypassWasRevoked && !token) {
          logout();
          disposeWsClient();
          window.location.reload();
        }
      } catch (error) {
        toast.error(errorMessage(error, t("settings.securitySaveFailed"), t));
      } finally {
        setSaveBusy(false);
      }
    },
    [
      applySecuritySettings,
      confirmBusy,
      effectivePasswordMinLength,
      saveBusy,
      logout,
      settings.effectiveFormLoginEnabled,
      settings.formLoginEnabled,
      settings.skipLoginForLocalIps,
      submitPasswordMinLength,
      settings.mfaRequireConfigStepUp,
      settings.mfaRequirePasswordLogin,
      settings.mfaRequireJellyfinLogin,
      t,
      token,
    ],
  );

  const handleMfaConfigStepUpChange = React.useCallback(
    async (enabled: boolean) => {
      if (
        confirmBusy ||
        saveBusy ||
        enabled === settings.mfaRequireConfigStepUp
      ) {
        return;
      }

      await submitPasswordMinLength(false);
      setSaveBusy(true);
      try {
        const nextSettings = await applySecuritySettings(
          settings.formLoginEnabled,
          effectivePasswordMinLength,
          settings.skipLoginForLocalIps,
          enabled,
          settings.mfaRequirePasswordLogin,
          settings.mfaRequireJellyfinLogin,
        );
        setSettings(nextSettings);
        toast.success(t("settings.securityPreferenceSaved"));
      } catch (error) {
        toast.error(errorMessage(error, t("settings.securitySaveFailed"), t));
      } finally {
        setSaveBusy(false);
      }
    },
    [
      applySecuritySettings,
      confirmBusy,
      effectivePasswordMinLength,
      saveBusy,
      settings.formLoginEnabled,
      settings.skipLoginForLocalIps,
      submitPasswordMinLength,
      settings.mfaRequireConfigStepUp,
      settings.mfaRequirePasswordLogin,
      settings.mfaRequireJellyfinLogin,
      t,
    ],
  );

  const handleApiKeysRestrictionChange = React.useCallback(
    async (enabled: boolean) => {
      if (
        confirmBusy ||
        saveBusy ||
        enabled === settings.apiKeysRestrictToSystemSettingsUsers
      ) {
        return;
      }

      await submitPasswordMinLength(false);
      setSaveBusy(true);
      try {
        const nextSettings = await applySecuritySettings(
          settings.formLoginEnabled,
          effectivePasswordMinLength,
          settings.skipLoginForLocalIps,
          settings.mfaRequireConfigStepUp,
          settings.mfaRequirePasswordLogin,
          settings.mfaRequireJellyfinLogin,
          settings.mfaRequireEmbyLogin,
          enabled,
        );
        setSettings(nextSettings);
        toast.success(t("settings.securityPreferenceSaved"));
      } catch (error) {
        toast.error(errorMessage(error, t("settings.securitySaveFailed"), t));
      } finally {
        setSaveBusy(false);
      }
    },
    [
      applySecuritySettings,
      confirmBusy,
      effectivePasswordMinLength,
      saveBusy,
      settings.apiKeysRestrictToSystemSettingsUsers,
      settings.formLoginEnabled,
      settings.mfaRequireConfigStepUp,
      settings.mfaRequireEmbyLogin,
      settings.mfaRequireJellyfinLogin,
      settings.mfaRequirePasswordLogin,
      settings.skipLoginForLocalIps,
      submitPasswordMinLength,
      t,
    ],
  );

  const handleMcpEnabledChange = React.useCallback(
    async (enabled: boolean) => {
      if (confirmBusy || saveBusy || enabled === settings.mcpEnabled) {
        return;
      }

      await submitPasswordMinLength(false);
      setSaveBusy(true);
      try {
        const nextSettings = await applySecuritySettings(
          settings.formLoginEnabled,
          effectivePasswordMinLength,
          settings.skipLoginForLocalIps,
          settings.mfaRequireConfigStepUp,
          settings.mfaRequirePasswordLogin,
          settings.mfaRequireJellyfinLogin,
          settings.mfaRequireEmbyLogin,
          undefined,
          undefined,
          enabled,
        );
        setSettings(nextSettings);
        toast.success(t("settings.securityPreferenceSaved"));
      } catch (error) {
        toast.error(errorMessage(error, t("settings.securitySaveFailed"), t));
      } finally {
        setSaveBusy(false);
      }
    },
    [
      applySecuritySettings,
      confirmBusy,
      effectivePasswordMinLength,
      saveBusy,
      settings.formLoginEnabled,
      settings.mcpEnabled,
      settings.mfaRequireConfigStepUp,
      settings.mfaRequireEmbyLogin,
      settings.mfaRequireJellyfinLogin,
      settings.mfaRequirePasswordLogin,
      settings.skipLoginForLocalIps,
      submitPasswordMinLength,
      t,
    ],
  );

  const handleMfaPasswordLoginChange = React.useCallback(
    async (enabled: boolean) => {
      if (
        confirmBusy ||
        saveBusy ||
        enabled === settings.mfaRequirePasswordLogin
      ) {
        return;
      }

      await submitPasswordMinLength(false);
      setSaveBusy(true);
      try {
        const nextSettings = await applySecuritySettings(
          settings.formLoginEnabled,
          effectivePasswordMinLength,
          settings.skipLoginForLocalIps,
          settings.mfaRequireConfigStepUp,
          enabled,
          settings.mfaRequireJellyfinLogin,
        );
        setSettings(nextSettings);
        toast.success(t("settings.securityPreferenceSaved"));
      } catch (error) {
        toast.error(errorMessage(error, t("settings.securitySaveFailed"), t));
      } finally {
        setSaveBusy(false);
      }
    },
    [
      applySecuritySettings,
      confirmBusy,
      effectivePasswordMinLength,
      saveBusy,
      settings.formLoginEnabled,
      settings.skipLoginForLocalIps,
      submitPasswordMinLength,
      settings.mfaRequireConfigStepUp,
      settings.mfaRequirePasswordLogin,
      settings.mfaRequireJellyfinLogin,
      t,
    ],
  );

  const handleTotpJellyfinLoginChange = React.useCallback(
    async (enabled: boolean) => {
      if (
        confirmBusy ||
        saveBusy ||
        enabled === settings.mfaRequireJellyfinLogin
      ) {
        return;
      }

      await submitPasswordMinLength(false);
      setSaveBusy(true);
      try {
        const nextSettings = await applySecuritySettings(
          settings.formLoginEnabled,
          effectivePasswordMinLength,
          settings.skipLoginForLocalIps,
          settings.mfaRequireConfigStepUp,
          settings.mfaRequirePasswordLogin,
          enabled,
        );
        setSettings(nextSettings);
        toast.success(t("settings.securityPreferenceSaved"));
      } catch (error) {
        toast.error(errorMessage(error, t("settings.securitySaveFailed"), t));
      } finally {
        setSaveBusy(false);
      }
    },
    [
      applySecuritySettings,
      confirmBusy,
      effectivePasswordMinLength,
      saveBusy,
      settings.formLoginEnabled,
      settings.skipLoginForLocalIps,
      submitPasswordMinLength,
      settings.mfaRequireConfigStepUp,
      settings.mfaRequirePasswordLogin,
      settings.mfaRequireJellyfinLogin,
      t,
    ],
  );

  const handleTotpEmbyLoginChange = React.useCallback(
    async (enabled: boolean) => {
      if (confirmBusy || saveBusy || enabled === settings.mfaRequireEmbyLogin) {
        return;
      }

      await submitPasswordMinLength(false);
      setSaveBusy(true);
      try {
        const nextSettings = await applySecuritySettings(
          settings.formLoginEnabled,
          effectivePasswordMinLength,
          settings.skipLoginForLocalIps,
          settings.mfaRequireConfigStepUp,
          settings.mfaRequirePasswordLogin,
          settings.mfaRequireJellyfinLogin,
          enabled,
        );
        setSettings(nextSettings);
        toast.success(t("settings.securityPreferenceSaved"));
      } catch (error) {
        toast.error(errorMessage(error, t("settings.securitySaveFailed"), t));
      } finally {
        setSaveBusy(false);
      }
    },
    [
      applySecuritySettings,
      confirmBusy,
      effectivePasswordMinLength,
      saveBusy,
      settings.formLoginEnabled,
      settings.skipLoginForLocalIps,
      submitPasswordMinLength,
      settings.mfaRequireConfigStepUp,
      settings.mfaRequirePasswordLogin,
      settings.mfaRequireEmbyLogin,
      settings.mfaRequireJellyfinLogin,
      t,
    ],
  );

  const saveLocalTrust = React.useCallback(
    async (change: LocalTrustChange) => {
      if (loading || confirmBusy || saveBusy) {
        return;
      }

      await submitPasswordMinLength(false);
      const current = settingsRef.current;
      setSaveBusy(true);
      try {
        const nextSettings = await applySecuritySettings(
          current.formLoginEnabled,
          current.passwordMinLength,
          current.skipLoginForLocalIps,
          current.mfaRequireConfigStepUp,
          current.mfaRequirePasswordLogin,
          current.mfaRequireJellyfinLogin,
          current.mfaRequireEmbyLogin,
          undefined,
          undefined,
          undefined,
          change,
        );
        setSettings(nextSettings);
        setAllowedHostsDraft(nextSettings.localTrustAllowedHosts.join("\n"));
        toast.success(t("settings.securityPreferenceSaved"));
      } catch (error) {
        toast.error(errorMessage(error, t("settings.securitySaveFailed"), t));
      } finally {
        setSaveBusy(false);
      }
    },
    [
      applySecuritySettings,
      confirmBusy,
      loading,
      saveBusy,
      submitPasswordMinLength,
      t,
    ],
  );

  const handleRestrictLocalTrustChange = React.useCallback(
    (enabled: boolean) => {
      if (enabled === settings.restrictLocalTrustToTrustedProxies) {
        return;
      }
      void saveLocalTrust({ restrictToTrustedProxies: enabled });
    },
    [saveLocalTrust, settings.restrictLocalTrustToTrustedProxies],
  );

  const handleAllowedHostsSubmit = React.useCallback(async () => {
    const allowedHosts = parseAllowedHostsDraft(allowedHostsDraft);
    const saved = settingsRef.current.localTrustAllowedHosts;
    if (
      allowedHosts.length === saved.length &&
      allowedHosts.every((host, index) => host === saved[index])
    ) {
      return;
    }
    await saveLocalTrust({ allowedHosts });
  }, [allowedHostsDraft, saveLocalTrust]);

  const handlePasswordMinLengthSubmit = React.useCallback(
    async (value?: string) => {
      await submitPasswordMinLength(true, value);
    },
    [submitPasswordMinLength],
  );

  const handleSessionDurationSubmit = React.useCallback(
    async (draft: string) => {
      if (loading || confirmBusy) return;
      await sessionSaveQueue.enqueue(draft, async (value) => {
        const days = Number(value);
        if (
          !/^\d+$/.test(value.trim()) ||
          !Number.isInteger(days) ||
          days < 1 ||
          days > 365
        ) {
          setSessionDurationDraft(
            String(settingsRef.current.sessionDurationDays),
          );
          toast.error(t("settings.securitySessionDurationInvalid"));
          return;
        }
        if (days === settingsRef.current.sessionDurationDays) return;
        await submitPasswordMinLength(false);
        const current = settingsRef.current;
        setSaveBusy(true);
        try {
          const next = await applySecuritySettings(
            current.formLoginEnabled,
            current.passwordMinLength,
            current.skipLoginForLocalIps,
            current.mfaRequireConfigStepUp,
            current.mfaRequirePasswordLogin,
            current.mfaRequireJellyfinLogin,
            current.mfaRequireEmbyLogin,
            undefined,
            days,
          );
          settingsRef.current = next;
          setSettings(next);
          setSessionDurationDraft(String(next.sessionDurationDays));
          toast.success(t("settings.securityPreferenceSaved"));
        } catch (error) {
          setSessionDurationDraft(
            String(settingsRef.current.sessionDurationDays),
          );
          toast.error(errorMessage(error, t("settings.securitySaveFailed"), t));
        } finally {
          setSaveBusy(false);
        }
      });
    },
    [
      applySecuritySettings,
      confirmBusy,
      loading,
      sessionSaveQueue,
      submitPasswordMinLength,
      t,
    ],
  );

  return (
    <SettingsSecuritySection
      settings={settings}
      sessionDurationDraft={sessionDurationDraft}
      onSessionDurationDraftChange={setSessionDurationDraft}
      onSessionDurationSubmit={handleSessionDurationSubmit}
      loading={loading}
      enableConfirmOpen={enableConfirmOpen}
      disableConfirmOpen={disableConfirmOpen}
      setPasswordOpen={setPasswordOpen}
      newPassword={newPassword}
      newPasswordConfirm={newPasswordConfirm}
      setPasswordError={setPasswordError}
      confirmBusy={confirmBusy}
      saveBusy={saveBusy}
      confirmPassword={confirmPassword}
      confirmError={confirmError}
      passwordMinLengthDraft={passwordMinLengthDraft}
      onToggle={handleToggle}
      onConfirmPasswordChange={setConfirmPassword}
      onConfirmEnable={handleConfirmEnable}
      onCancelEnable={handleCancelEnable}
      onConfirmDisable={handleConfirmDisable}
      onCancelDisable={handleCancelDisable}
      onNewPasswordChange={setNewPassword}
      onNewPasswordConfirmChange={setNewPasswordConfirm}
      onConfirmSetPassword={handleConfirmSetPassword}
      onCancelSetPassword={handleCancelSetPassword}
      onPasswordMinLengthDraftChange={setPasswordMinLengthDraft}
      onPasswordMinLengthSubmit={handlePasswordMinLengthSubmit}
      onSkipLocalIpsChange={handleSkipLocalIpsChange}
      onApiKeysRestrictionChange={handleApiKeysRestrictionChange}
      canManageApiKeysRestriction={canManageOAuthApplications}
      onMcpEnabledChange={handleMcpEnabledChange}
      onMfaConfigStepUpChange={handleMfaConfigStepUpChange}
      onMfaPasswordLoginChange={handleMfaPasswordLoginChange}
      onTotpJellyfinLoginChange={handleTotpJellyfinLoginChange}
      onTotpEmbyLoginChange={handleTotpEmbyLoginChange}
      onRestrictLocalTrustChange={handleRestrictLocalTrustChange}
      allowedHostsDraft={allowedHostsDraft}
      onAllowedHostsDraftChange={setAllowedHostsDraft}
      onAllowedHostsSubmit={handleAllowedHostsSubmit}
      canManageLocalTrust={canManageOAuthApplications}
      networkPanel={
        <>
          <PairedDevicesPanel />
          <NetworkSettingsGroup />
          <NetworkSharesPanel />
        </>
      }
      oauthApplicationsPanel={
        canManageOAuthApplications ? <OAuthClientRegistrationsPanel /> : null
      }
      singleSignOnPanel={
        canManageSingleSignOn ? <SingleSignOnSettingsPanel /> : null
      }
    />
  );
}
