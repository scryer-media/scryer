import { PalettePicker } from "./palette-picker";
import { getPalette } from "@/lib/palettes";
import { Button } from "@/components/ui/button";
import { TotpCodeForm } from "@/components/auth/totp-code-form";
import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { InfoHelp } from "@/components/common/info-help";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { SettingsToggleSwitch } from "@/components/common/settings-toggle-switch";
import { AuthenticatedAvatar } from "@/components/common/authenticated-avatar";
import { Input, integerInputProps } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Check, Palette } from "lucide-react";
import { useEffect, useState, type FormEvent, type ReactNode } from "react";
import { useTheme } from "next-themes";
import { TotpQrCode } from "@/components/common/totp-qr-code";
import {
  externalAccountProviderLabel as providerLabel,
  isVisibleExternalAccountProvider,
} from "@/lib/constants/integration-providers";
import { useItemMenu } from "@/components/ui/item-menu";
import {
  RECORD_MENU_CLASS,
  recordMenuItem,
  useRecordMenuGesture,
} from "@/components/views/settings/record-menu";
import { useTranslate } from "@/lib/context/translate-context";
import {
  useUiDateTimeFormat,
  useUiSettings,
} from "@/lib/context/ui-settings-context";
import type {
  ExternalAccountProvider,
  ExternalAuthRuntimeConnection,
  LinkedAccount,
  OAuthConnectedApp,
  PasskeySummary,
  TotpEnrollmentStart,
  TotpStatus,
  UiDateTimeFormat,
} from "@/lib/types/settings";
import { formatUiDateTime } from "@/lib/utils/date-format";
import { selectorId } from "@/lib/utils/dom-ids";
import { cn } from "@/lib/utils";
import {
  applyHighlightColor,
  HIGHLIGHT_COLOR_PRESETS,
  isDarkTheme,
} from "@/lib/theme";
import {
  canSubmitJellyfinLink as canSubmitJellyfinLinkDraft,
  type ServerAccountOption,
} from "@/lib/utils/external-account-link-gate";
import { ColorPickerPopover } from "@/components/common/color-picker-popover";
import { LoadingMark } from "@/components/common/loading-mark";
import { SavedFiltersProfileCard } from "@/components/views/settings/saved-filters-profile-card";
// eslint-disable-next-line no-restricted-imports -- the hidden-facets switch lists every facet so a hidden one can be shown again
import { FACET_REGISTRY } from "@/lib/facets/registry";
import {
  hiddenFacetsFromUiSettings,
  hiddenFacetsToUiSettings,
} from "@/lib/facets/visibility";
import { useInstanceDisabledFacets } from "@/lib/facets/use-facets";
import {
  useInstanceFeatures,
  useInstanceFeaturesLoaded,
} from "@/lib/context/instance-features-context";
import type { UiSettingsFacet } from "@/lib/types/settings";
import {
  PANEL_CLASS,
  PANEL_INSET_CLASS,
  PANEL_TITLE_CLASS,
} from "@/lib/utils/panel-styles";

const TOTP_CODE_LENGTH = 6;

type TotpProfileAction = "regenerateRecoveryCodes" | "disable" | null;

type Props = {
  username?: string;
  highlightColor: string | null;
  savingHighlightColor: string | null;
  onSelectHighlightColor: (value: string | null) => void;
  hideSponsorButton: boolean;
  savingSponsorPreference: boolean;
  onHideSponsorButtonChange: (value: boolean) => void;
  hiddenFacets: UiSettingsFacet[];
  savingHiddenFacets: boolean;
  onHiddenFacetsChange: (value: UiSettingsFacet[]) => void;
  discoveryShowAdult: boolean;
  /** True until the saved settings are known. */
  discoveryShowAdultDisabled: boolean;
  savingDiscoveryShowAdult: boolean;
  onDiscoveryShowAdultChange: (value: boolean) => void;
  currentPassword: string;
  newPassword: string;
  confirmPassword: string;
  saving: boolean;
  canChangePassword: boolean;
  requiresCurrentPassword: boolean;
  onCurrentPasswordChange: (value: string) => void;
  onNewPasswordChange: (value: string) => void;
  onConfirmPasswordChange: (value: string) => void;
  onChangePassword: () => void;
  showPasskeys: boolean;
  canAddPasskey: boolean;
  passkeys: PasskeySummary[];
  oauthApps: OAuthConnectedApp[];
  totpStatus: TotpStatus | null;
  totpEnrollment: TotpEnrollmentStart | null;
  totpEnrollmentCode: string;
  totpActionCode: string;
  totpRecoveryCodes: string[];
  linkedAccounts: LinkedAccount[];
  linkedAccountConnectionLabels: Record<string, string>;
  linkableJellyfinConnections: ExternalAuthRuntimeConnection[];
  linkablePlexConnections: ExternalAuthRuntimeConnection[];
  linkableEmbyConnections: ExternalAuthRuntimeConnection[];
  linkingProvider: ExternalAccountProvider | null;
  linkAccountConnectionId: string;
  linkAccountUsername: string;
  /** The server's accounts to pick from, or null to keep free text. */
  linkAccountServerOptions: ServerAccountOption[] | null;
  linkAccountPassword: string;
  linkAccountEmbyMode: "LOCAL" | "CONNECT";
  linkAccountBusy: boolean;
  linkAccountError: string | null;
  loadingPasskeys: boolean;
  loadingOauthApps: boolean;
  loadingTotp: boolean;
  loadingLinkedAccounts: boolean;
  loadingLinkOptions: boolean;
  addingPasskey: boolean;
  totpBusy: boolean;
  deletingPasskeyId: string | null;
  revokingOauthGrantId: string | null;
  unlinkingAccountId: string | null;
  onAddPasskey: () => void;
  onDeletePasskey: (id: string) => Promise<void> | void;
  onRevokeOauthApp: (grantId: string) => void;
  onStartTotpEnrollment: () => void;
  onTotpEnrollmentCodeChange: (value: string) => void;
  onCompleteTotpEnrollment: () => void;
  onTotpActionCodeChange: (value: string) => void;
  onDisableTotp: () => void;
  onRegenerateTotpRecoveryCodes: () => void;
  onStartLinkAccount: (provider: ExternalAccountProvider) => void;
  onCancelLinkAccount: () => void;
  onLinkAccountConnectionChange: (value: string) => void;
  onLinkAccountUsernameChange: (value: string) => void;
  onLinkAccountPasswordChange: (value: string) => void;
  onLinkAccountEmbyModeChange: (value: "LOCAL" | "CONNECT") => void;
  onSubmitJellyfinLink: (event: FormEvent<HTMLFormElement>) => void;
  onSubmitEmbyLink: (event: FormEvent<HTMLFormElement>) => void;
  onSubmitPlexLink: (event: FormEvent<HTMLFormElement>) => void;
  onUnlinkExternalAccount: (id: string) => void;
  singleSignOnName?: string | null;
  oidcLinkBusy?: boolean;
  /** Why the last single sign-on link did not complete. */
  oidcLinkFailure?: { reason: string; message: string } | null;
  onStartOidcLink?: () => void;
};

function formatTimestamp(
  value: string | null | undefined,
  dateTimeFormat: UiDateTimeFormat,
): string {
  return formatUiDateTime(value, dateTimeFormat, { fallback: "—" });
}

function connectionLabel(connection: ExternalAuthRuntimeConnection): string {
  return connection.displayName;
}

function LinkedAccountAvatar({ account }: { account: LinkedAccount }) {
  const label = account.displayName || account.username;
  return (
    <AuthenticatedAvatar
      avatarUrl={account.avatarUrl}
      label={label}
      imageClassName="h-9 w-9 shrink-0 rounded-full border border-[var(--scry-border2)] object-cover"
      fallbackClassName="flex h-9 w-9 shrink-0 items-center justify-center rounded-full border border-[var(--scry-border2)] bg-[var(--scry-inset)] text-sm font-medium text-[var(--scry-muted2)]"
    />
  );
}

/**
 * The username as a choice of the server's accounts. An account someone has
 * already linked is listed but cannot be picked. Picking fills the username
 * only; the password field still proves the account is the user's.
 */
function ServerAccountUsernameSelect({
  id,
  value,
  options,
  disabled,
  onChange,
}: {
  id: string;
  value: string;
  options: ServerAccountOption[];
  disabled: boolean;
  onChange: (value: string) => void;
}) {
  const t = useTranslate();
  return (
    <Select value={value} onValueChange={onChange} disabled={disabled}>
      <SelectTrigger id={id} className="w-full">
        <SelectValue placeholder={t("profile.linkAccountChooseAccount")} />
      </SelectTrigger>
      <SelectContent>
        {options.map((option) => (
          <SelectItem
            id={selectorId(`${id}-option`, option.value)}
            key={option.value}
            value={option.value}
            disabled={option.linked}
          >
            {option.linked
              ? t("profile.linkAccountAlreadyLinked", {
                  username: option.label,
                })
              : option.label}
          </SelectItem>
        ))}
      </SelectContent>
    </Select>
  );
}

const PROFILE_CARD_CLASS = `${PANEL_CLASS} space-y-4 p-5`;
const PROFILE_MUTED_TEXT_CLASS = "text-sm text-[var(--scry-muted3)]";
const passkeyId = (passkey: PasskeySummary) => passkey.id;
const oauthGrantId = (app: OAuthConnectedApp) => app.grantId;
const linkedAccountId = (account: LinkedAccount) => account.id;

const PROFILE_ROW_CARD_CLASS = `${PANEL_INSET_CLASS} flex flex-col gap-3 p-4 md:flex-row md:items-center md:justify-between`;

export function SettingsProfileCard({
  id,
  title,
  action,
  children,
}: {
  id?: string;
  title: string;
  action?: ReactNode;
  children: ReactNode;
}) {
  return (
    <section id={id} className={PROFILE_CARD_CLASS}>
      <div className="flex flex-wrap items-center justify-between gap-2">
        <h3 className={PANEL_TITLE_CLASS}>{title}</h3>
        {action}
      </div>
      {children}
    </section>
  );
}

export function SettingsProfileSection({
  username,
  highlightColor,
  savingHighlightColor,
  onSelectHighlightColor,
  hideSponsorButton,
  savingSponsorPreference,
  onHideSponsorButtonChange,
  hiddenFacets,
  savingHiddenFacets,
  onHiddenFacetsChange,
  discoveryShowAdult,
  discoveryShowAdultDisabled,
  savingDiscoveryShowAdult,
  onDiscoveryShowAdultChange,
  currentPassword,
  newPassword,
  confirmPassword,
  saving,
  canChangePassword,
  requiresCurrentPassword,
  onCurrentPasswordChange,
  onNewPasswordChange,
  onConfirmPasswordChange,
  onChangePassword,
  showPasskeys,
  canAddPasskey,
  passkeys,
  oauthApps,
  totpStatus,
  totpEnrollment,
  totpEnrollmentCode,
  totpActionCode,
  totpRecoveryCodes,
  linkedAccounts,
  linkedAccountConnectionLabels,
  linkableJellyfinConnections,
  linkablePlexConnections,
  linkableEmbyConnections,
  linkingProvider,
  linkAccountConnectionId,
  linkAccountUsername,
  linkAccountServerOptions,
  linkAccountPassword,
  linkAccountEmbyMode,
  linkAccountBusy,
  linkAccountError,
  loadingPasskeys,
  loadingOauthApps,
  loadingTotp,
  loadingLinkedAccounts,
  loadingLinkOptions,
  addingPasskey,
  totpBusy,
  deletingPasskeyId,
  revokingOauthGrantId,
  unlinkingAccountId,
  onAddPasskey,
  onDeletePasskey,
  onRevokeOauthApp,
  onStartTotpEnrollment,
  onTotpEnrollmentCodeChange,
  onCompleteTotpEnrollment,
  onTotpActionCodeChange,
  onDisableTotp,
  onRegenerateTotpRecoveryCodes,
  onStartLinkAccount,
  onCancelLinkAccount,
  onLinkAccountConnectionChange,
  onLinkAccountUsernameChange,
  onLinkAccountPasswordChange,
  onLinkAccountEmbyModeChange,
  onSubmitJellyfinLink,
  onSubmitEmbyLink,
  onSubmitPlexLink,
  onUnlinkExternalAccount,
  singleSignOnName = null,
  oidcLinkBusy = false,
  oidcLinkFailure = null,
  onStartOidcLink,
}: Props) {
  const t = useTranslate();
  // While an administrator does not allow adult content the choice shows as off
  // and cannot be turned on. What the user saved is kept.
  const { adultContentAllowed } = useInstanceFeatures();
  const instanceFeaturesLoaded = useInstanceFeaturesLoaded();
  const dateTimeFormat = useUiDateTimeFormat();
  const { resolvedTheme, theme } = useTheme();
  const [pendingTotpAction, setPendingTotpAction] =
    useState<TotpProfileAction>(null);
  const [submittedTotpAction, setSubmittedTotpAction] = useState(false);
  const [pendingPasskeyDeletionId, setPendingPasskeyDeletionId] = useState<
    string | null
  >(null);
  const [previewHighlightColor, setPreviewHighlightColor] = useState<
    string | null
  >(null);
  const { uiSettings, appearanceSaving } = useUiSettings();
  const darkThemeActive = isDarkTheme(resolvedTheme ?? theme);
  const savedHighlightColor =
    highlightColor ?? getPalette(uiSettings.palette).accent;
  const selectedHighlightColor = previewHighlightColor ?? savedHighlightColor;

  useEffect(() => {
    if (previewHighlightColor === null || typeof document === "undefined") {
      return undefined;
    }

    applyHighlightColor(
      document.documentElement,
      previewHighlightColor,
      darkThemeActive,
    );
    return () => {
      applyHighlightColor(
        document.documentElement,
        highlightColor,
        darkThemeActive,
      );
    };
  }, [darkThemeActive, highlightColor, previewHighlightColor]);

  const passwordMismatch =
    confirmPassword.length > 0 && newPassword !== confirmPassword;
  const showSponsorButton = !hideSponsorButton;
  const canSubmit =
    (!requiresCurrentPassword || currentPassword.length > 0) &&
    newPassword.length > 0 &&
    !passwordMismatch &&
    !saving;
  const selectedLinkConnections =
    linkingProvider === "JELLYFIN"
      ? linkableJellyfinConnections
      : linkingProvider === "EMBY"
        ? linkableEmbyConnections
        : isVisibleExternalAccountProvider("PLEX")
          ? linkablePlexConnections
          : [];
  const selectedLinkConnection = selectedLinkConnections.find(
    (connection) => connection.id === linkAccountConnectionId,
  );
  const visibleLinkedAccounts = linkedAccounts.filter(
    (account) =>
      account.provider === "OIDC" ||
      isVisibleExternalAccountProvider(account.provider),
  );
  const oidcLinked = linkedAccounts.some(
    (account) => account.provider === "OIDC",
  );
  const accountProviderLabel = (account: LinkedAccount) =>
    account.provider === "OIDC"
      ? (singleSignOnName ?? t("sso.title"))
      : providerLabel(account.provider);
  const canSubmitJellyfinLink = canSubmitJellyfinLinkDraft({
    connectionId: linkAccountConnectionId,
    username: linkAccountUsername,
    busy: linkAccountBusy,
  });
  const canSubmitPlexLink =
    Boolean(linkAccountConnectionId) && !linkAccountBusy;
  const closeTotpActionDialog = () => {
    setPendingTotpAction(null);
    setSubmittedTotpAction(false);
    onTotpActionCodeChange("");
  };
  const openTotpActionDialog = (action: Exclude<TotpProfileAction, null>) => {
    setPendingTotpAction(action);
    setSubmittedTotpAction(false);
    onTotpActionCodeChange("");
  };
  const handleSubmitTotpAction = () => {
    if (!pendingTotpAction || totpActionCode.length !== TOTP_CODE_LENGTH) {
      return;
    }

    setSubmittedTotpAction(true);
    if (pendingTotpAction === "regenerateRecoveryCodes") {
      onRegenerateTotpRecoveryCodes();
      return;
    }

    onDisableTotp();
  };

  useEffect(() => {
    if (
      pendingTotpAction &&
      submittedTotpAction &&
      !totpBusy &&
      totpActionCode.length === 0
    ) {
      setPendingTotpAction(null);
      setSubmittedTotpAction(false);
    }
  }, [pendingTotpAction, submittedTotpAction, totpActionCode.length, totpBusy]);

  const itemMenu = useItemMenu();
  const passkeyMenuGesture = useRecordMenuGesture({
    menu: itemMenu,
    records: passkeys,
    recordId: passkeyId,
    contents: (passkey) => ({
      name: passkey.friendlyName || t("profile.passkeyLabel"),
      entries: [
        {
          kind: "action",
          id: "delete",
          label: t("label.delete"),
          tone: "danger",
          disabled: deletingPasskeyId === passkey.id,
          onSelect: () => setPendingPasskeyDeletionId(passkey.id),
        },
      ],
    }),
  });
  const oauthAppMenuGesture = useRecordMenuGesture({
    menu: itemMenu,
    records: oauthApps,
    recordId: oauthGrantId,
    contents: (app) => ({
      name: app.clientName,
      entries: [
        {
          kind: "action",
          id: "revoke",
          label: t("uiText.revoke"),
          tone: "danger",
          disabled: revokingOauthGrantId === app.grantId,
          onSelect: () => onRevokeOauthApp(app.grantId),
        },
      ],
    }),
  });
  const linkedAccountMenuGesture = useRecordMenuGesture({
    menu: itemMenu,
    records: visibleLinkedAccounts,
    recordId: linkedAccountId,
    contents: (account) => ({
      name: `${accountProviderLabel(account)} · ${account.displayName || account.username}`,
      entries: [
        {
          kind: "action",
          id: "unlink",
          label: t("profile.unlinkAccount"),
          tone: "danger",
          disabled: unlinkingAccountId === account.id,
          onSelect: () => onUnlinkExternalAccount(account.id),
        },
      ],
    }),
  });

  return (
    <div
      id="settings-profile-section"
      className="space-y-4 text-sm text-[var(--scry-body)]"
    >
      <SettingsProfileCard title={t("profile.accountInfo")}>
        <div className="flex items-center gap-2 text-[var(--scry-muted3)]">
          <span>{t("settings.username")}:</span>
          <span
            id="settings-profile-username"
            className="font-medium text-[var(--scry-ink2)]"
          >
            {username ?? "—"}
          </span>
        </div>
      </SettingsProfileCard>

      <div className={PROFILE_CARD_CLASS}>
        <div className="space-y-1">
          <h3 className={PANEL_TITLE_CLASS}>{t("profile.appearance")}</h3>
          <p className={PROFILE_MUTED_TEXT_CLASS}>
            {t("profile.appearanceDescription")}
          </p>
        </div>
        <div className="space-y-3">
          <p className={PROFILE_MUTED_TEXT_CLASS}>{t("palette.description")}</p>
          <PalettePicker idPrefix="profile-palette" />
        </div>
        <div className={PROFILE_ROW_CARD_CLASS}>
          <div className="space-y-1">
            <div className="font-medium text-[var(--scry-ink2)]">
              {t("profile.highlightColor")}
            </div>
            <p className={`${PROFILE_MUTED_TEXT_CLASS} max-w-xs`}>
              {t("profile.highlightColorHelp")}
            </p>
          </div>
          <div
            id="settings-profile-highlight-colors"
            role="group"
            aria-label={t("profile.highlightColor")}
            className="flex flex-wrap items-center gap-2.5"
          >
            <Button
              type="button"
              variant="outline"
              size="sm"
              disabled={
                savingHighlightColor !== null ||
                appearanceSaving ||
                highlightColor === null
              }
              onClick={() => onSelectHighlightColor(null)}
            >
              {t("label.default")}
            </Button>
            {HIGHLIGHT_COLOR_PRESETS.map((preset) => {
              const selected = selectedHighlightColor === preset.value;
              const savingThis = savingHighlightColor === preset.value;
              return (
                <button
                  key={preset.value}
                  id={selectorId(
                    "settings-profile-highlight-color",
                    preset.value.replace("#", ""),
                  )}
                  type="button"
                  title={t(preset.labelKey)}
                  aria-label={t(preset.labelKey)}
                  aria-pressed={selected}
                  disabled={savingHighlightColor !== null || appearanceSaving}
                  onClick={() => onSelectHighlightColor(preset.value)}
                  className={cn(
                    "touch-target relative size-8 shrink-0 rounded-[9px] border-0 outline-none transition",
                    "focus-visible:ring-2 focus-visible:ring-[var(--scry-accent-ring)] focus-visible:ring-offset-2 focus-visible:ring-offset-[var(--scry-card2)]",
                    "disabled:cursor-not-allowed",
                    selected
                      ? "scale-105"
                      : "enabled:hover:scale-105 disabled:opacity-60",
                  )}
                  style={{ backgroundColor: preset.value }}
                >
                  {savingThis ? (
                    <LoadingMark className="absolute inset-0 m-auto h-3.5 w-3.5 text-white" />
                  ) : selected ? (
                    <Check className="absolute inset-0 m-auto h-4 w-4 text-white drop-shadow-[0_1px_2px_rgba(0,0,0,0.8)]" />
                  ) : null}
                </button>
              );
            })}
            <ColorPickerPopover
              title={t("profile.highlightColorCustom")}
              idPrefix="settings-profile-highlight"
              value={selectedHighlightColor}
              onPreview={setPreviewHighlightColor}
              onApply={(value) => {
                setPreviewHighlightColor(null);
                onSelectHighlightColor(value);
              }}
              onCancel={() => setPreviewHighlightColor(null)}
            >
              <Button
                id="settings-profile-highlight-color-custom"
                type="button"
                variant="outline"
                size="icon-sm"
                title={`${t("profile.highlightColorCustom")}: ${selectedHighlightColor}`}
                aria-label={`${t("profile.highlightColorCustom")}: ${selectedHighlightColor}`}
                disabled={savingHighlightColor !== null || appearanceSaving}
                className="rounded-[9px] border-0 p-0 text-white shadow-none hover:brightness-110 hover:text-white"
                style={{ backgroundColor: selectedHighlightColor }}
              >
                <Palette className="size-5 drop-shadow-[0_1px_2px_rgba(0,0,0,0.9)]" />
              </Button>
            </ColorPickerPopover>
          </div>
        </div>
        <div className={PROFILE_ROW_CARD_CLASS}>
          <div className="space-y-1">
            <div className="font-medium text-[var(--scry-ink2)]">
              {t("uiText.sponsorButton")}
            </div>
            <p className={`${PROFILE_MUTED_TEXT_CLASS} max-w-xs`}>
              {t("uiText.showTheSponsorLinkInTheNavigationFooter")}
            </p>
          </div>
          <div className="flex items-center gap-2">
            {savingSponsorPreference ? (
              <LoadingMark className="h-4 w-4 text-[var(--scry-muted3)]" />
            ) : null}
            <SettingsToggleSwitch
              id="settings-profile-hide-sponsor-button"
              checked={showSponsorButton}
              disabled={savingSponsorPreference}
              onChange={(visible) => onHideSponsorButtonChange(!visible)}
              ariaLabel={t("uiAttr.Show_Sponsor_button")}
            />
          </div>
        </div>
        <ProfileFacetVisibility
          hiddenFacets={hiddenFacets}
          saving={savingHiddenFacets}
          onChange={onHiddenFacetsChange}
        />
        <div className={PROFILE_ROW_CARD_CLASS}>
          <div className="space-y-1">
            <div className="font-medium text-[var(--scry-ink2)]">
              {t("profile.discoveryShowAdult")}
            </div>
            <p className={`${PROFILE_MUTED_TEXT_CLASS} max-w-xs`}>
              {adultContentAllowed || !instanceFeaturesLoaded
                ? t("profile.discoveryShowAdultDescription")
                : t("profile.discoveryShowAdultNotAllowed")}
            </p>
          </div>
          <div className="flex items-center gap-2">
            {savingDiscoveryShowAdult ? (
              <LoadingMark className="h-4 w-4 text-[var(--scry-muted3)]" />
            ) : null}
            <SettingsToggleSwitch
              id="settings-profile-discovery-show-adult"
              checked={adultContentAllowed && discoveryShowAdult}
              disabled={
                !adultContentAllowed ||
                discoveryShowAdultDisabled ||
                savingDiscoveryShowAdult
              }
              onChange={onDiscoveryShowAdultChange}
              ariaLabel={t("profile.discoveryShowAdult")}
            />
          </div>
        </div>
      </div>

      <SavedFiltersProfileCard />

      {canChangePassword ? (
        <div className={PROFILE_CARD_CLASS}>
          <div className="space-y-4">
            <h3 className={PANEL_TITLE_CLASS}>{t("profile.changePassword")}</h3>
            <div className="grid max-w-sm gap-3">
              {requiresCurrentPassword ? (
                <div className="space-y-1.5">
                  <Label htmlFor="current-password">
                    {t("profile.currentPassword")}
                  </Label>
                  <Input
                    id="current-password"
                    type="password"
                    autoComplete="current-password"
                    ignorePasswordManagers
                    value={currentPassword}
                    onChange={(e) => onCurrentPasswordChange(e.target.value)}
                  />
                </div>
              ) : null}
              <div className="space-y-1.5">
                <Label htmlFor="new-password">{t("profile.newPassword")}</Label>
                <Input
                  id="new-password"
                  type="password"
                  autoComplete="new-password"
                  ignorePasswordManagers
                  value={newPassword}
                  onChange={(e) => onNewPasswordChange(e.target.value)}
                />
              </div>
              <div className="space-y-1.5">
                <Label htmlFor="confirm-password">
                  {t("profile.confirmPassword")}
                </Label>
                <Input
                  id="confirm-password"
                  type="password"
                  autoComplete="new-password"
                  ignorePasswordManagers
                  value={confirmPassword}
                  onChange={(e) => onConfirmPasswordChange(e.target.value)}
                />
                {passwordMismatch ? (
                  <p className="text-xs text-destructive">
                    {t("profile.passwordMismatch")}
                  </p>
                ) : null}
              </div>
              <Button
                id={selectorId("settings-profile-change-password")}
                onClick={onChangePassword}
                disabled={!canSubmit}
                className="w-fit"
              >
                {saving ? <LoadingMark className="mr-2 h-4 w-4" /> : null}
                {t("profile.changePassword")}
              </Button>
            </div>
          </div>
        </div>
      ) : null}

      <div className={cn("grid gap-4", showPasskeys && "xl:grid-cols-2")}>
        {showPasskeys ? (
          <div className={PROFILE_CARD_CLASS}>
            <div className="space-y-4">
              <div className="flex items-center gap-1.5">
                <h3 className={PANEL_TITLE_CLASS}>{t("profile.passkeys")}</h3>
                <InfoHelp
                  ariaLabel={t("profile.passkeys")}
                  text={t("profile.passkeysDescription")}
                />
              </div>

              {canAddPasskey ? (
                <Button
                  id={selectorId("settings-profile-add-passkey")}
                  onClick={onAddPasskey}
                  disabled={addingPasskey}
                  className="w-fit"
                >
                  {addingPasskey ? (
                    <LoadingMark className="mr-2 h-4 w-4" />
                  ) : null}
                  {addingPasskey
                    ? t("profile.passkeyAdding")
                    : t("profile.passkeyAdd")}
                </Button>
              ) : null}

              {loadingPasskeys ? (
                <div className="flex items-center gap-2 text-sm text-[var(--scry-muted3)]">
                  <LoadingMark className="h-4 w-4" />
                  <span>{t("label.loading")}</span>
                </div>
              ) : passkeys.length > 0 ? (
                <div className="space-y-3" {...passkeyMenuGesture}>
                  {passkeys.map((passkey) => (
                    <div
                      key={passkey.id}
                      {...recordMenuItem(passkey.id)}
                      className={cn(PROFILE_ROW_CARD_CLASS, RECORD_MENU_CLASS)}
                    >
                      <div className="space-y-1">
                        <div className="font-medium text-[var(--scry-ink2)]">
                          {passkey.friendlyName || t("profile.passkeyLabel")}
                        </div>
                        <div className={PROFILE_MUTED_TEXT_CLASS}>
                          {t("profile.passkeyCreatedAt")}:{" "}
                          {formatTimestamp(passkey.createdAt, dateTimeFormat)}
                        </div>
                        <div className={PROFILE_MUTED_TEXT_CLASS}>
                          {t("profile.passkeyLastUsedAt")}:{" "}
                          {passkey.lastUsedAt
                            ? formatTimestamp(
                                passkey.lastUsedAt,
                                dateTimeFormat,
                              )
                            : t("profile.passkeyNeverUsed")}
                        </div>
                      </div>
                      <Button
                        id={selectorId(
                          `settings-profile-delete-passkey-${passkey.id}`,
                        )}
                        variant="destructive"
                        onClick={() => setPendingPasskeyDeletionId(passkey.id)}
                        disabled={deletingPasskeyId === passkey.id}
                        className="w-fit"
                      >
                        {deletingPasskeyId === passkey.id ? (
                          <LoadingMark className="mr-2 h-4 w-4" />
                        ) : null}
                        {t("label.delete")}
                      </Button>
                    </div>
                  ))}
                </div>
              ) : null}
            </div>
          </div>
        ) : null}

        <div className={PROFILE_CARD_CLASS}>
          <div className="flex items-center gap-1.5">
            <h3 className={PANEL_TITLE_CLASS}>{t("profile.totp")}</h3>
            <InfoHelp
              ariaLabel={t("profile.totp")}
              text={t("profile.totpDescription")}
            />
          </div>

          {loadingTotp ? (
            <div className="flex items-center gap-2 text-sm text-[var(--scry-muted3)]">
              <LoadingMark className="h-4 w-4" />
              <span>{t("label.loading")}</span>
            </div>
          ) : totpStatus?.enabled ? (
            <div className={`${PANEL_INSET_CLASS} space-y-3 p-4`}>
              <div className="grid grid-cols-1 gap-2 text-sm text-[var(--scry-muted3)] sm:grid-cols-3">
                <div>
                  <span className="text-[var(--scry-ink2)]">
                    {t("profile.totpEnabledAt")}:{" "}
                  </span>
                  {formatTimestamp(totpStatus.createdAt, dateTimeFormat)}
                </div>
                <div>
                  <span className="text-[var(--scry-ink2)]">
                    {t("profile.totpLastUsedAt")}:{" "}
                  </span>
                  {formatTimestamp(totpStatus.lastUsedAt, dateTimeFormat)}
                </div>
                <div>
                  <span className="text-[var(--scry-ink2)]">
                    {t("profile.totpRecoveryRemaining")}:{" "}
                  </span>
                  {totpStatus.recoveryCodesRemaining}
                </div>
              </div>

              {totpRecoveryCodes.length > 0 ? (
                <div className="rounded-md border border-[var(--scry-warning-border)] bg-[var(--scry-warning-bg)] p-3">
                  <div className="mb-2 text-sm font-medium">
                    {t("profile.totpRecoveryCodes")}
                  </div>
                  <div className="grid grid-cols-1 gap-2 sm:grid-cols-2">
                    {totpRecoveryCodes.map((code) => (
                      <code
                        id={selectorId(
                          "settings-profile-totp-recovery-code",
                          code,
                        )}
                        key={code}
                        className="rounded bg-background/70 px-2 py-1 font-[family-name:var(--font-code)] text-xs"
                      >
                        {code}
                      </code>
                    ))}
                  </div>
                </div>
              ) : null}

              <div className="flex flex-wrap gap-2">
                <Button
                  id={selectorId(
                    "settings-profile-totp-regenerate-recovery-codes",
                  )}
                  type="button"
                  variant="outline"
                  disabled={totpBusy}
                  onClick={() =>
                    openTotpActionDialog("regenerateRecoveryCodes")
                  }
                >
                  {totpBusy ? <LoadingMark className="mr-2 h-4 w-4" /> : null}
                  {t("profile.totpRegenerateRecoveryCodes")}
                </Button>
                <Button
                  id={selectorId("settings-profile-totp-disable")}
                  type="button"
                  variant="destructive"
                  disabled={totpBusy}
                  onClick={() => openTotpActionDialog("disable")}
                >
                  {totpBusy ? <LoadingMark className="mr-2 h-4 w-4" /> : null}
                  {t("profile.totpDisable")}
                </Button>
              </div>

              <Dialog
                open={pendingTotpAction !== null}
                onOpenChange={(open) => {
                  if (!open) {
                    closeTotpActionDialog();
                  }
                }}
              >
                <DialogContent
                  id="settings-profile-totp-action-dialog"
                  className="sm:max-w-md"
                  onInteractOutside={(event) => event.preventDefault()}
                >
                  <DialogHeader>
                    <DialogTitle>
                      {pendingTotpAction === "regenerateRecoveryCodes"
                        ? t("profile.totpRegenerateRecoveryCodes")
                        : t("profile.totpDisable")}
                    </DialogTitle>
                    <DialogDescription>
                      {t("profile.totpActionDescription")}
                    </DialogDescription>
                  </DialogHeader>
                  <TotpCodeForm
                    inputId="totp-action-code"
                    submitId={
                      pendingTotpAction === "regenerateRecoveryCodes"
                        ? selectorId(
                            "settings-profile-totp-regenerate-recovery-codes-confirm",
                          )
                        : selectorId("settings-profile-totp-disable-confirm")
                    }
                    cancelId={selectorId("settings-profile-totp-action-cancel")}
                    code={totpActionCode}
                    title={t("profile.totpCode")}
                    description={t("profile.totpActionDescription")}
                    submitLabel={
                      pendingTotpAction === "regenerateRecoveryCodes"
                        ? t("profile.totpRegenerateRecoveryCodes")
                        : t("profile.totpDisable")
                    }
                    cancelLabel={t("label.cancel")}
                    busy={totpBusy}
                    onCodeChange={onTotpActionCodeChange}
                    onSubmit={handleSubmitTotpAction}
                    onCancel={closeTotpActionDialog}
                  />
                </DialogContent>
              </Dialog>
            </div>
          ) : totpEnrollment ? (
            <div className={`${PANEL_INSET_CLASS} space-y-4 p-4`}>
              <div className="flex flex-col gap-4 sm:flex-row">
                <TotpQrCode
                  id={selectorId("settings-profile-totp-qr-code")}
                  value={totpEnrollment.otpauthUrl}
                />
                <div className="min-w-0 space-y-3">
                  <a
                    id={selectorId("settings-profile-totp-setup-link")}
                    className="break-all text-sm font-medium text-primary underline-offset-4 hover:underline"
                    href={totpEnrollment.otpauthUrl}
                  >
                    {t("profile.totpOpenSetupLink")}
                  </a>
                  <div className="space-y-1">
                    <div className="text-xs text-muted-foreground">
                      {t("profile.totpSecret")}
                    </div>
                    <code
                      id={selectorId("settings-profile-totp-secret")}
                      className="block break-all rounded bg-background/70 px-2 py-1 font-[family-name:var(--font-code)] text-xs"
                    >
                      {totpEnrollment.secretBase32}
                    </code>
                  </div>
                </div>
              </div>
              <div className="grid max-w-sm gap-2">
                <Label htmlFor="totp-enrollment-code">
                  {t("profile.totpCode")}
                </Label>
                <Input
                  id="totp-enrollment-code"
                  {...integerInputProps}
                  inputMode="numeric"
                  maxLength={TOTP_CODE_LENGTH}
                  autoComplete="one-time-code"
                  value={totpEnrollmentCode}
                  onChange={(event) =>
                    onTotpEnrollmentCodeChange(event.target.value)
                  }
                />
                <Button
                  id={selectorId("settings-profile-totp-verify-enable")}
                  type="button"
                  disabled={
                    totpBusy || totpEnrollmentCode.length !== TOTP_CODE_LENGTH
                  }
                  onClick={onCompleteTotpEnrollment}
                  className="w-fit"
                >
                  {totpBusy ? <LoadingMark className="mr-2 h-4 w-4" /> : null}
                  {t("profile.totpVerifyAndEnable")}
                </Button>
              </div>
            </div>
          ) : (
            <Button
              id={selectorId("settings-profile-start-totp")}
              type="button"
              onClick={onStartTotpEnrollment}
              disabled={totpBusy}
              className="w-fit"
            >
              {totpBusy ? <LoadingMark className="mr-2 h-4 w-4" /> : null}
              {t("profile.totpStartEnrollment")}
            </Button>
          )}
        </div>
      </div>

      <div className={PROFILE_CARD_CLASS}>
        <div className="space-y-1">
          <h3 className={PANEL_TITLE_CLASS}>{t("uiText.connectedApps")}</h3>
          <p className={PROFILE_MUTED_TEXT_CLASS}>
            {t("uiText.oAuthIntegrationsAuthorizedToAccessScryerAsYou")}
          </p>
        </div>

        {loadingOauthApps ? (
          <div className="flex items-center gap-2 text-sm text-[var(--scry-muted3)]">
            <LoadingMark className="h-4 w-4" />
            <span>{t("label.loading")}</span>
          </div>
        ) : oauthApps.length === 0 ? (
          <p
            id="settings-profile-oauth-apps-empty"
            className={PROFILE_MUTED_TEXT_CLASS}
          >
            {t("uiText.noConnectedApps")}
          </p>
        ) : (
          <div className="space-y-3" {...oauthAppMenuGesture}>
            {oauthApps.map((app) => (
              <div
                id={selectorId("settings-profile-oauth-app-row", app.clientId)}
                key={app.grantId}
                {...recordMenuItem(app.grantId)}
                className={cn(PROFILE_ROW_CARD_CLASS, RECORD_MENU_CLASS)}
              >
                <div className="space-y-1">
                  <div className="font-medium text-[var(--scry-ink2)]">
                    {app.clientName}
                  </div>
                  <div
                    id={selectorId(
                      "settings-profile-oauth-app-authorized-at",
                      app.clientId,
                    )}
                    className={PROFILE_MUTED_TEXT_CLASS}
                  >
                    {t("uiText.authorized")}{" "}
                    {formatTimestamp(app.authorizedAt, dateTimeFormat)}
                  </div>
                  <div
                    id={selectorId(
                      "settings-profile-oauth-app-last-used",
                      app.clientId,
                    )}
                    className={PROFILE_MUTED_TEXT_CLASS}
                  >
                    {t("uiText.lastUsed")}{" "}
                    {formatTimestamp(app.lastUsedAt, dateTimeFormat)}
                  </div>
                </div>
                <Button
                  id={selectorId(
                    "settings-profile-revoke-oauth-app",
                    app.clientId,
                  )}
                  variant="outline"
                  onClick={() => onRevokeOauthApp(app.grantId)}
                  disabled={revokingOauthGrantId === app.grantId}
                  className="w-fit"
                >
                  {revokingOauthGrantId === app.grantId ? (
                    <LoadingMark className="mr-2 h-4 w-4" />
                  ) : null}
                  {t("uiText.revoke")}
                </Button>
              </div>
            ))}
          </div>
        )}
      </div>

      <div className={PROFILE_CARD_CLASS}>
        <div className="flex flex-col gap-3 md:flex-row md:items-start md:justify-between">
          <div className="space-y-1">
            <h3 className={PANEL_TITLE_CLASS}>
              {t("profile.mediaServerAccounts")}
            </h3>
          </div>
          <div className="flex flex-wrap items-center gap-2">
            {loadingLinkOptions ? (
              <div className="flex items-center gap-2 text-sm text-[var(--scry-muted3)]">
                <LoadingMark className="h-4 w-4" />
                <span>{t("label.loading")}</span>
              </div>
            ) : null}
            {linkableJellyfinConnections.length > 0 ? (
              <Button
                id="settings-profile-link-jellyfin-start"
                type="button"
                variant={
                  linkingProvider === "JELLYFIN" ? "secondary" : "outline"
                }
                onClick={() => onStartLinkAccount("JELLYFIN")}
                disabled={linkAccountBusy}
              >
                {t("profile.linkJellyfinAccount")}
              </Button>
            ) : null}
            {linkableEmbyConnections.length > 0 ? (
              <Button
                id="profile-link-emby"
                type="button"
                variant={linkingProvider === "EMBY" ? "secondary" : "outline"}
                onClick={() => onStartLinkAccount("EMBY")}
                disabled={linkAccountBusy}
              >
                {t("uiText.linkEmbyAccount")}
              </Button>
            ) : null}
            {isVisibleExternalAccountProvider("PLEX") &&
            linkablePlexConnections.length > 0 ? (
              <Button
                id="settings-profile-link-plex-start"
                type="button"
                variant={linkingProvider === "PLEX" ? "secondary" : "outline"}
                onClick={() => onStartLinkAccount("PLEX")}
                disabled={linkAccountBusy}
              >
                {t("profile.linkPlexAccount")}
              </Button>
            ) : null}
            {singleSignOnName && !oidcLinked && onStartOidcLink ? (
              <Button
                id="settings-profile-link-oidc-start"
                type="button"
                variant="outline"
                onClick={onStartOidcLink}
                disabled={oidcLinkBusy}
              >
                {oidcLinkBusy ? <LoadingMark className="mr-2 h-4 w-4" /> : null}
                {t("sso.linkWith", { name: singleSignOnName })}
              </Button>
            ) : null}
          </div>
          {oidcLinkFailure ? (
            <p
              id="settings-profile-link-oidc-error"
              role="alert"
              data-reason={oidcLinkFailure.reason}
              className="text-sm text-destructive"
            >
              {oidcLinkFailure.message}
            </p>
          ) : null}
        </div>

        {linkingProvider === "JELLYFIN" ? (
          <form
            className={`${PANEL_INSET_CLASS} grid gap-3 p-4 md:max-w-xl`}
            onSubmit={onSubmitJellyfinLink}
          >
            <div className="space-y-1.5">
              <Label htmlFor="profile-link-jellyfin-connection">
                {t("profile.linkAccountConnection")}
              </Label>
              {selectedLinkConnections.length > 1 ? (
                <Select
                  value={linkAccountConnectionId}
                  onValueChange={onLinkAccountConnectionChange}
                  disabled={linkAccountBusy}
                >
                  <SelectTrigger
                    id="profile-link-jellyfin-connection"
                    className="w-full"
                  >
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    {selectedLinkConnections.map((connection) => (
                      <SelectItem
                        id={selectorId(
                          "profile-link-jellyfin-connection-option",
                          connection.id,
                        )}
                        key={connection.id}
                        value={connection.id}
                      >
                        {connectionLabel(connection)}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              ) : (
                <div className="rounded-md border border-input bg-muted/40 px-3 py-2 text-sm">
                  {selectedLinkConnection
                    ? connectionLabel(selectedLinkConnection)
                    : t("profile.linkAccountNoConnections")}
                </div>
              )}
            </div>
            <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
              <div className="space-y-1.5">
                <Label htmlFor="profile-link-jellyfin-username">
                  {t("profile.linkAccountUsername")}
                </Label>
                {linkAccountServerOptions ? (
                  <ServerAccountUsernameSelect
                    id="profile-link-jellyfin-username"
                    value={linkAccountUsername}
                    options={linkAccountServerOptions}
                    onChange={onLinkAccountUsernameChange}
                    disabled={linkAccountBusy}
                  />
                ) : (
                  <Input
                    id="profile-link-jellyfin-username"
                    type="text"
                    autoComplete="username"
                    value={linkAccountUsername}
                    onChange={(event) =>
                      onLinkAccountUsernameChange(event.target.value)
                    }
                    disabled={linkAccountBusy}
                  />
                )}
              </div>
              <div className="space-y-1.5">
                <div className="flex items-center gap-1.5">
                  <Label htmlFor="profile-link-jellyfin-password">
                    {t("profile.linkAccountPassword")}
                  </Label>
                  <InfoHelp
                    ariaLabel={t("profile.linkAccountPassword")}
                    text={t("profile.linkAccountPasswordlessHint")}
                  />
                </div>
                <Input
                  id="profile-link-jellyfin-password"
                  type="password"
                  autoComplete="current-password"
                  ignorePasswordManagers
                  value={linkAccountPassword}
                  onChange={(event) =>
                    onLinkAccountPasswordChange(event.target.value)
                  }
                  disabled={linkAccountBusy}
                />
              </div>
            </div>
            {linkAccountError ? (
              <p
                id="settings-profile-link-jellyfin-error"
                className="text-sm text-destructive"
              >
                {linkAccountError}
              </p>
            ) : null}
            <div className="flex flex-wrap gap-2">
              <Button
                id="settings-profile-link-jellyfin-submit"
                type="submit"
                disabled={!canSubmitJellyfinLink}
                className="w-fit"
              >
                {linkAccountBusy ? (
                  <LoadingMark className="mr-2 h-4 w-4" />
                ) : null}
                {t("profile.linkAccountSubmit")}
              </Button>
              <Button
                type="button"
                variant="outline"
                onClick={onCancelLinkAccount}
                disabled={linkAccountBusy}
                className="w-fit"
              >
                {t("profile.linkAccountCancel")}
              </Button>
            </div>
          </form>
        ) : null}

        {linkingProvider === "EMBY" ? (
          <form
            className={`${PANEL_INSET_CLASS} grid gap-3 p-4 md:max-w-xl`}
            onSubmit={onSubmitEmbyLink}
          >
            <div className="space-y-1.5">
              <Label htmlFor="profile-link-emby-connection">
                {t("profile.linkAccountConnection")}
              </Label>
              <Select
                value={linkAccountConnectionId}
                onValueChange={onLinkAccountConnectionChange}
                disabled={linkAccountBusy}
              >
                <SelectTrigger
                  id="profile-link-emby-connection"
                  className="w-full"
                >
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  {selectedLinkConnections.map((connection) => (
                    <SelectItem
                      id={selectorId(
                        "profile-link-emby-connection-option",
                        connection.id,
                      )}
                      key={connection.id}
                      value={connection.id}
                    >
                      {connectionLabel(connection)}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>
            {selectedLinkConnection?.embyConnectEnabled ? (
              <div className="grid grid-cols-2 gap-2">
                <Button
                  id="profile-link-emby-mode-local"
                  type="button"
                  variant={
                    linkAccountEmbyMode === "LOCAL" ? "secondary" : "outline"
                  }
                  onClick={() => onLinkAccountEmbyModeChange("LOCAL")}
                >
                  {t("uiText.local")}
                </Button>
                <Button
                  id="profile-link-emby-mode-connect"
                  type="button"
                  variant={
                    linkAccountEmbyMode === "CONNECT" ? "secondary" : "outline"
                  }
                  onClick={() => onLinkAccountEmbyModeChange("CONNECT")}
                >
                  {t("auth.embyConnectMode")}
                </Button>
              </div>
            ) : null}
            <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
              <div className="space-y-1.5">
                <Label htmlFor="profile-link-emby-username">
                  {linkAccountEmbyMode === "CONNECT"
                    ? "Emby Connect username or email"
                    : t("profile.linkAccountUsername")}
                </Label>
                {linkAccountEmbyMode === "LOCAL" && linkAccountServerOptions ? (
                  <ServerAccountUsernameSelect
                    id="profile-link-emby-username"
                    value={linkAccountUsername}
                    options={linkAccountServerOptions}
                    onChange={onLinkAccountUsernameChange}
                    disabled={linkAccountBusy}
                  />
                ) : (
                  <Input
                    id="profile-link-emby-username"
                    value={linkAccountUsername}
                    onChange={(event) =>
                      onLinkAccountUsernameChange(event.target.value)
                    }
                    disabled={linkAccountBusy}
                  />
                )}
              </div>
              <div className="space-y-1.5">
                <Label htmlFor="profile-link-emby-password">
                  {t("profile.linkAccountPassword")}
                </Label>
                <Input
                  id="profile-link-emby-password"
                  type="password"
                  ignorePasswordManagers
                  value={linkAccountPassword}
                  onChange={(event) =>
                    onLinkAccountPasswordChange(event.target.value)
                  }
                  disabled={linkAccountBusy}
                />
              </div>
            </div>
            {linkAccountError ? (
              <p
                id="profile-link-emby-error"
                className="text-sm text-destructive"
              >
                {linkAccountError}
              </p>
            ) : null}
            <div className="flex flex-wrap gap-2">
              <Button
                id="profile-link-emby-submit"
                type="submit"
                disabled={
                  linkAccountBusy ||
                  !linkAccountConnectionId ||
                  !linkAccountUsername.trim()
                }
              >
                {linkAccountBusy ? (
                  <LoadingMark className="mr-2 h-4 w-4" />
                ) : null}
                {t("profile.linkAccountSubmit")}
              </Button>
              <Button
                type="button"
                variant="outline"
                onClick={onCancelLinkAccount}
                disabled={linkAccountBusy}
              >
                {t("profile.linkAccountCancel")}
              </Button>
            </div>
          </form>
        ) : null}

        {isVisibleExternalAccountProvider("PLEX") &&
        linkingProvider === "PLEX" ? (
          <form
            className={`${PANEL_INSET_CLASS} grid gap-3 p-4 md:max-w-xl`}
            onSubmit={onSubmitPlexLink}
          >
            <div className="space-y-1.5">
              <Label htmlFor="profile-link-plex-connection">
                {t("profile.linkAccountConnection")}
              </Label>
              {selectedLinkConnections.length > 1 ? (
                <Select
                  value={linkAccountConnectionId}
                  onValueChange={onLinkAccountConnectionChange}
                  disabled={linkAccountBusy}
                >
                  <SelectTrigger
                    id="profile-link-plex-connection"
                    className="w-full"
                  >
                    <SelectValue />
                  </SelectTrigger>
                  <SelectContent>
                    {selectedLinkConnections.map((connection) => (
                      <SelectItem
                        id={selectorId(
                          "profile-link-plex-connection-option",
                          connection.id,
                        )}
                        key={connection.id}
                        value={connection.id}
                      >
                        {connectionLabel(connection)}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              ) : (
                <div className="rounded-md border border-input bg-muted/40 px-3 py-2 text-sm">
                  {selectedLinkConnection
                    ? connectionLabel(selectedLinkConnection)
                    : t("profile.linkAccountNoConnections")}
                </div>
              )}
            </div>
            {linkAccountError ? (
              <p
                id="settings-profile-link-plex-error"
                className="text-sm text-destructive"
              >
                {linkAccountError}
              </p>
            ) : null}
            <div className="flex flex-wrap gap-2">
              <Button
                id="settings-profile-link-plex-submit"
                type="submit"
                disabled={!canSubmitPlexLink}
                className="w-fit"
              >
                {linkAccountBusy ? (
                  <LoadingMark className="mr-2 h-4 w-4" />
                ) : null}
                {t("profile.signInWithPlexToLink")}
              </Button>
              <Button
                type="button"
                variant="outline"
                onClick={onCancelLinkAccount}
                disabled={linkAccountBusy}
                className="w-fit"
              >
                {t("profile.linkAccountCancel")}
              </Button>
            </div>
          </form>
        ) : null}

        {loadingLinkedAccounts ? (
          <div className="flex items-center gap-2 text-sm text-[var(--scry-muted3)]">
            <LoadingMark className="h-4 w-4" />
            <span>{t("label.loading")}</span>
          </div>
        ) : visibleLinkedAccounts.length === 0 ? (
          <p className={PROFILE_MUTED_TEXT_CLASS}>
            {t("profile.linkedAccountsEmpty")}
          </p>
        ) : (
          <div className="space-y-3" {...linkedAccountMenuGesture}>
            {visibleLinkedAccounts.map((account) => (
              <div
                id={selectorId(
                  "settings-profile-linked-account",
                  account.provider,
                  account.username,
                )}
                key={account.id}
                {...recordMenuItem(account.id)}
                className={cn(PROFILE_ROW_CARD_CLASS, RECORD_MENU_CLASS)}
              >
                <div className="flex min-w-0 items-start gap-3">
                  <LinkedAccountAvatar account={account} />
                  <div className="min-w-0 space-y-1">
                    <div className="truncate font-medium text-[var(--scry-ink2)]">
                      {accountProviderLabel(account)} ·{" "}
                      {account.displayName || account.username}
                    </div>
                    {account.provider === "OIDC" ? null : (
                      <div className={PROFILE_MUTED_TEXT_CLASS}>
                        {t("profile.linkedAccountConnection")}:{" "}
                        {linkedAccountConnectionLabels[
                          `${account.provider}:${account.connectionId}`
                        ] ?? t("profile.linkedAccountUnknownConnection")}
                      </div>
                    )}
                    <div className={PROFILE_MUTED_TEXT_CLASS}>
                      {t("profile.linkedAccountStatus")}: {account.status}
                    </div>
                  </div>
                </div>
                <Button
                  id={selectorId(
                    "settings-profile-unlink-account",
                    account.provider,
                    account.username,
                  )}
                  variant="outline"
                  onClick={() => onUnlinkExternalAccount(account.id)}
                  disabled={unlinkingAccountId === account.id}
                  className="w-fit"
                >
                  {unlinkingAccountId === account.id ? (
                    <LoadingMark className="mr-2 h-4 w-4" />
                  ) : null}
                  {t("profile.unlinkAccount")}
                </Button>
              </div>
            ))}
          </div>
        )}
      </div>
      <ConfirmDialog
        open={pendingPasskeyDeletionId !== null}
        title={t("profile.passkeyDeleteConfirmTitle")}
        description={t("profile.passkeyDeleteConfirmDescription")}
        confirmLabel={t("label.delete")}
        cancelLabel={t("label.cancel")}
        confirmButtonId="settings-profile-delete-passkey-confirm"
        confirmButtonVariant="destructive"
        isBusy={deletingPasskeyId === pendingPasskeyDeletionId}
        onConfirm={async () => {
          if (!pendingPasskeyDeletionId) return;
          await onDeletePasskey(pendingPasskeyDeletionId);
          setPendingPasskeyDeletionId(null);
        }}
        onCancel={() => setPendingPasskeyDeletionId(null)}
      />
      {itemMenu.element}
    </div>
  );
}

/**
 * The switch behind `useFacets()`: one toggle per facet. This is the one place
 * that lists every facet, hidden or not, since it is where they are unhidden.
 */
function ProfileFacetVisibility({
  hiddenFacets,
  saving,
  onChange,
}: {
  hiddenFacets: UiSettingsFacet[];
  saving: boolean;
  onChange: (value: UiSettingsFacet[]) => void;
}) {
  const t = useTranslate();
  const hidden = hiddenFacetsFromUiSettings(hiddenFacets);
  // A facet an administrator turned off shows as off and cannot be turned on.
  const instanceDisabled = useInstanceDisabledFacets();
  const visibleCount = FACET_REGISTRY.filter(
    (facet) => !hidden.has(facet.id) && !instanceDisabled.has(facet.id),
  ).length;
  return (
    <div className={PROFILE_ROW_CARD_CLASS}>
      <div className="space-y-1">
        <div className="font-medium text-[var(--scry-ink2)]">
          {t("profile.facetVisibility")}
        </div>
        <p className={`${PROFILE_MUTED_TEXT_CLASS} max-w-xs`}>
          {t("profile.facetVisibilityDescription")}
        </p>
      </div>
      <div className="flex flex-col items-end gap-2 max-sm:gap-5">
        {FACET_REGISTRY.map((facet) => {
          const disabledByInstance = instanceDisabled.has(facet.id);
          const visible = !hidden.has(facet.id) && !disabledByInstance;
          const lastVisible = visible && visibleCount <= 1;
          const lockedReason = disabledByInstance
            ? t("profile.facetVisibilityDisabledByAdmin")
            : lastVisible
              ? t("profile.facetVisibilityLastVisible")
              : null;
          return (
            <div key={facet.id} className="flex flex-col items-end gap-1">
              <div className="flex items-center gap-2">
                <span className="text-sm text-[var(--scry-body)]">
                  {t(facet.navLabelKey)}
                </span>
                <SettingsToggleSwitch
                  id={`settings-profile-facet-${facet.viewId}`}
                  checked={visible}
                  disabled={saving || lastVisible || disabledByInstance}
                  onChange={(show) => {
                    const next = new Set(hidden);
                    if (show) next.delete(facet.id);
                    else next.add(facet.id);
                    onChange(hiddenFacetsToUiSettings(next));
                  }}
                  ariaLabel={t(facet.navLabelKey)}
                />
              </div>
              {lockedReason ? (
                <p
                  id={`settings-profile-facet-${facet.viewId}-locked`}
                  className={`${PROFILE_MUTED_TEXT_CLASS} max-w-xs text-right`}
                >
                  {lockedReason}
                </p>
              ) : null}
            </div>
          );
        })}
      </div>
    </div>
  );
}
