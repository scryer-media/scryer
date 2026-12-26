import * as React from "react";
import {
  AlertTriangle,
  ChevronDown,
  Rocket,
  ShieldPlus,
  Upload,
  Eraser,
  CircleMinus,
} from "lucide-react";
import { Link } from "react-router";
import {
  FeatureToggleCard,
  FeatureToggleGrid,
} from "@/components/common/feature-toggle-card";
import { InfoHelp } from "@/components/common/info-help";
import { Panel } from "@/components/common/panel";
import { SubtitleLanguagePicker } from "@/components/common/subtitle-language-picker";
import { SettingsToggleSwitch } from "@/components/common/settings-toggle-switch";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { IconButton } from "@/components/ui/icon-button";
import {
  Collapsible,
  CollapsibleContent,
  CollapsibleTrigger,
} from "@/components/ui/collapsible";
import {
  Input,
  integerInputProps,
  sanitizeDigits,
} from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { SingleSelectField } from "@/components/ui/select";
import { useItemMenu } from "@/components/ui/item-menu";
import {
  RECORD_MENU_CLASS,
  recordMenuItem,
  useRecordMenuGesture,
} from "@/components/views/settings/record-menu";
import { cn } from "@/lib/utils";
import { countryOptions } from "@/lib/constants/countries";
import { useTranslate } from "@/lib/context/translate-context";
// eslint-disable-next-line no-restricted-imports -- the instance switch lists every facet so a turned-off one can be turned back on
import { FACET_REGISTRY } from "@/lib/facets/registry";
import { useTranscodingDisabledByEnvironment } from "@/lib/hooks/use-transcoding-available";
import { facetStyle } from "@/lib/facets/style";
import { SUBSYSTEM_ICONS } from "@/lib/subsystems/subsystem-icons";
import { SUBSYSTEM_REGISTRY } from "@/lib/subsystems/subsystems";
import type { LocaleCode, LanguageOption } from "@/lib/i18n";
import {
  TrustedCertificateUploadError,
  bundlePemFromTrustedCertificateEntries,
  mergeTrustedCertificateEntries,
  readTrustedCertificateEntriesFromFiles,
} from "@/lib/utils/certificates";
import {
  parseUiDateTimeFormat,
  parseVerificationDepth,
} from "@/lib/utils/settings-mutation-inputs";
import type {
  GeneralSettings,
  GeneralSettingsUpdate,
  TrustedCertificateEntry,
  UiDateTimeFormat,
  VerificationDepth,
} from "@/lib/types/settings";
import { LoadingMark } from "@/components/common/loading-mark";

type SettingsOverviewSectionProps = {
  availableLanguages: LanguageOption[];
  selectedLanguage: LanguageOption | null;
  uiLanguage: LocaleCode;
  onSelectLanguage: (code: string) => void;
  /** Set when the instance fetches metadata in another language than the interface. */
  metadataLanguageMismatch: { current: string; target: string } | null;
  onApplyMetadataLanguage: () => void;
  dateTimeFormat: UiDateTimeFormat;
  dateTimeFormatLoading: boolean;
  dateTimeFormatSaving: boolean;
  onDateTimeFormatChange: (format: UiDateTimeFormat) => void;
  generalSettings: GeneralSettings;
  onGeneralSettingsChange: (settings: GeneralSettings) => void;
  generalLoading: boolean;
  generalSaving: boolean;
  imageCacheClearing: boolean;
  onClearImageCache: () => void;
  onExperimentalFeaturesChange: (enabled: boolean) => void;
  onGeneralSettingsCommit: (update: GeneralSettingsUpdate) => void;
  discoveryCountrySaveFailed: boolean;
  onDiscoveryCountryChange: (country: string) => void;
  verificationDepth: VerificationDepth;
  verificationLoading: boolean;
  verificationSaving: boolean;
  onVerificationDepthChange: (depth: VerificationDepth) => void;
};

const certificateId = (entry: TrustedCertificateEntry) =>
  entry.fingerprintSha256;

export function SettingsOverviewSection({
  availableLanguages,
  uiLanguage,
  onSelectLanguage,
  metadataLanguageMismatch,
  onApplyMetadataLanguage,
  dateTimeFormat,
  dateTimeFormatLoading,
  dateTimeFormatSaving,
  onDateTimeFormatChange,
  generalSettings,
  onGeneralSettingsChange,
  generalLoading,
  generalSaving,
  imageCacheClearing,
  onClearImageCache,
  onExperimentalFeaturesChange,
  onGeneralSettingsCommit,
  discoveryCountrySaveFailed,
  onDiscoveryCountryChange,
  verificationDepth,
  verificationLoading,
  verificationSaving,
  onVerificationDepthChange,
}: SettingsOverviewSectionProps) {
  const t = useTranslate();
  const countries = React.useMemo(
    () => countryOptions(uiLanguage),
    [uiLanguage],
  );
  const transcodingDisabledByEnvironment =
    useTranscodingDisabledByEnvironment();
  const [advancedTrustOpen, setAdvancedTrustOpen] = React.useState(false);
  const [trustedCertUploadError, setTrustedCertUploadError] = React.useState<
    string | null
  >(null);
  const [trustedCertUploading, setTrustedCertUploading] = React.useState(false);
  const trustedCertInputRef = React.useRef<HTMLInputElement | null>(null);
  const updateGeneralSettings = React.useCallback(
    (patch: Partial<GeneralSettings>) =>
      onGeneralSettingsChange({ ...generalSettings, ...patch }),
    [generalSettings, onGeneralSettingsChange],
  );
  const applyTrustedCertificateEntries = React.useCallback(
    (entries: TrustedCertificateEntry[]) => {
      const pluginHttpCaBundlePem =
        bundlePemFromTrustedCertificateEntries(entries);
      updateGeneralSettings({
        pluginHttpTrustedCertificates: entries,
        pluginHttpCaBundlePem,
      });
      onGeneralSettingsCommit({ pluginHttpCaBundlePem });
    },
    [onGeneralSettingsCommit, updateGeneralSettings],
  );
  const mapTrustedCertUploadError = React.useCallback(
    (error: unknown) => {
      if (error instanceof TrustedCertificateUploadError) {
        switch (error.code) {
          case "pem_bundle_missing_certificate":
            return t("settings.pluginHttpTrustUploadMissingCertificate");
          case "pem_bundle_trailing_text":
            return t("settings.pluginHttpTrustUploadTrailingText");
          case "pem_bundle_invalid_certificate":
            return t("settings.pluginHttpTrustUploadInvalidCertificate");
        }
      }
      return t("settings.pluginHttpTrustUploadReadError");
    },
    [t],
  );
  const handleTrustedCertificateUpload = React.useCallback(
    async (event: React.ChangeEvent<HTMLInputElement>) => {
      const files = event.target.files ? [...event.target.files] : [];
      event.target.value = "";
      if (files.length === 0) {
        return;
      }

      setTrustedCertUploading(true);
      setTrustedCertUploadError(null);
      try {
        const incoming = await readTrustedCertificateEntriesFromFiles(files);
        const merged = mergeTrustedCertificateEntries(
          generalSettings.pluginHttpTrustedCertificates,
          incoming,
        );
        applyTrustedCertificateEntries(merged);
      } catch (error) {
        setTrustedCertUploadError(mapTrustedCertUploadError(error));
      } finally {
        setTrustedCertUploading(false);
      }
    },
    [
      applyTrustedCertificateEntries,
      generalSettings.pluginHttpTrustedCertificates,
      mapTrustedCertUploadError,
    ],
  );
  const handleRemoveTrustedCertificate = React.useCallback(
    (fingerprintSha256: string) => {
      setTrustedCertUploadError(null);
      applyTrustedCertificateEntries(
        generalSettings.pluginHttpTrustedCertificates.filter(
          (entry) => entry.fingerprintSha256 !== fingerprintSha256,
        ),
      );
    },
    [
      applyTrustedCertificateEntries,
      generalSettings.pluginHttpTrustedCertificates,
    ],
  );
  const handleClearTrustedCertificates = React.useCallback(() => {
    setTrustedCertUploadError(null);
    applyTrustedCertificateEntries([]);
  }, [applyTrustedCertificateEntries]);
  const itemMenu = useItemMenu();
  const certificateMenuGesture = useRecordMenuGesture({
    menu: itemMenu,
    records: generalSettings.pluginHttpTrustedCertificates,
    recordId: certificateId,
    contents: (entry) => ({
      name: entry.fingerprintSha256,
      entries: [
        {
          kind: "action",
          id: "remove",
          label: t("label.remove"),
          icon: CircleMinus,
          tone: "danger",
          disabled: generalSaving,
          onSelect: () =>
            handleRemoveTrustedCertificate(entry.fingerprintSha256),
        },
      ],
    }),
  });

  return (
    <div className="space-y-4 text-sm">
      <Panel
        title={t("settings.languageAndFormatTitle")}
        description={t("settings.generalPlaceholder")}
        bodyClassName="space-y-6"
      >
        <SingleSelectField
          label={t("label.language")}
          value={uiLanguage}
          onValueChange={onSelectLanguage}
          placeholder={t("label.language")}
          triggerClassName="w-56"
          options={availableLanguages.map((language) => ({
            value: language.code,
            label: language.label,
          }))}
        />
        {metadataLanguageMismatch ? (
          <div
            className="flex flex-wrap items-center gap-3"
            data-testid="settings-metadata-language-mismatch"
          >
            <p className="text-muted-foreground">
              {t("settings.metadataLanguageMismatch", {
                current: metadataLanguageMismatch.current,
              })}
            </p>
            <Button
              type="button"
              size="sm"
              variant="secondary"
              onClick={onApplyMetadataLanguage}
            >
              {t("settings.metadataLanguageApply", {
                language: metadataLanguageMismatch.target,
              })}
            </Button>
          </div>
        ) : null}

        <SingleSelectField
          id="settings-ui-date-time-format"
          label={t("settings.dateTimeFormatLabel")}
          value={dateTimeFormat}
          disabled={dateTimeFormatLoading || dateTimeFormatSaving}
          onValueChange={(value) => {
            const format = parseUiDateTimeFormat(value);
            if (format) {
              onDateTimeFormatChange(format);
            }
          }}
          placeholder={t("settings.dateTimeFormatLabel")}
          description={t("settings.dateTimeFormatHelp")}
          triggerClassName="w-64"
          options={[
            {
              value: "LOCALE",
              label: t("settings.dateTimeFormatLocale"),
            },
            {
              value: "ISO24H",
              label: t("settings.dateTimeFormatIso24h"),
            },
          ]}
        />
      </Panel>

      <Panel title={t("settings.featuresHeader")} bodyClassName="space-y-4">
        {generalLoading ? (
          <div className="flex items-center gap-2 text-sm text-muted-foreground">
            <LoadingMark className="h-4 w-4" />
            {t("label.loading")}
          </div>
        ) : (
          <>
            <div className="flex items-center gap-3">
              <Label>{t("settings.experimentalFeaturesLabel")}</Label>
              <SettingsToggleSwitch
                id="settings-general-experimental-features"
                checked={generalSettings.experimentalFeaturesEnabled}
                ariaLabel={t("settings.experimentalFeaturesLabel")}
                disabled={generalSaving}
                onChange={onExperimentalFeaturesChange}
              />
            </div>

            <div className="flex items-center gap-3">
              <Label>{t("settings.apiExplorerLabel")}</Label>
              <InfoHelp
                text={t("settings.apiExplorerHelp")}
                ariaLabel={t("settings.apiExplorerLabel")}
              />
              <SettingsToggleSwitch
                checked={generalSettings.apiExplorerEnabled}
                ariaLabel={t("settings.apiExplorerLabel")}
                disabled={generalSaving}
                onChange={(nextValue) => {
                  updateGeneralSettings({ apiExplorerEnabled: nextValue });
                  onGeneralSettingsCommit({ apiExplorerEnabled: nextValue });
                }}
              />
            </div>

            <div className="flex items-center gap-3">
              <div className="flex min-w-0 items-center gap-1.5">
                <Label>{t("settings.personalizedDiscoveryLabel")}</Label>
                <InfoHelp
                  text={t("settings.personalizedDiscoveryHelp")}
                  ariaLabel={t("settings.personalizedDiscoveryLabel")}
                />
              </div>
              <SettingsToggleSwitch
                checked={generalSettings.personalizedDiscoveryEnabled}
                ariaLabel={t("settings.personalizedDiscoveryLabel")}
                disabled={generalSaving}
                onChange={(nextValue) => {
                  updateGeneralSettings({
                    personalizedDiscoveryEnabled: nextValue,
                  });
                  onGeneralSettingsCommit({
                    personalizedDiscoveryEnabled: nextValue,
                  });
                }}
              />
            </div>

            <div className="space-y-1.5">
              <div className="flex min-w-0 items-center gap-1.5">
                <Label>{t("settings.discoveryCountryLabel")}</Label>
                <InfoHelp
                  text={t("settings.discoveryCountryHelp")}
                  ariaLabel={t("settings.discoveryCountryLabel")}
                />
              </div>
              {/* Empty only when the settings could not be read. */}
              {generalSettings.discoveryCountry ? (
                <SubtitleLanguagePicker
                  singleSelect
                  compact
                  className="max-w-xs"
                  triggerId="settings-general-discovery-country"
                  panelId="settings-general-discovery-country-panel"
                  searchInputId="settings-general-discovery-country-search"
                  optionIdPrefix="settings-general-discovery-country"
                  ariaLabel={t("settings.discoveryCountryLabel")}
                  searchPlaceholder={t("settings.discoveryCountrySearch")}
                  emptyMessage={t("settings.discoveryCountryNoMatch")}
                  languageOptions={countries}
                  value={[generalSettings.discoveryCountry]}
                  disabled={generalSaving}
                  onChange={([country]) => {
                    if (
                      country &&
                      country !== generalSettings.discoveryCountry
                    ) {
                      onDiscoveryCountryChange(country);
                    }
                  }}
                />
              ) : (
                <p role="alert" className="text-destructive">
                  {t("settings.discoveryCountryLoadFailed")}
                </p>
              )}
              {discoveryCountrySaveFailed ? (
                <p role="alert" className="text-destructive">
                  {t("settings.discoveryCountrySaveFailed")}
                </p>
              ) : null}
            </div>

            <div className="flex items-center gap-3">
              <div className="flex min-w-0 items-center gap-1.5">
                <Label>{t("settings.adultContentAllowedLabel")}</Label>
                <InfoHelp
                  text={t("settings.adultContentAllowedHelp")}
                  ariaLabel={t("settings.adultContentAllowedLabel")}
                />
              </div>
              <SettingsToggleSwitch
                id="settings-general-adult-content-allowed"
                checked={generalSettings.adultContentAllowed}
                ariaLabel={t("settings.adultContentAllowedLabel")}
                disabled={generalSaving}
                // Shown only once the server has accepted it.
                onChange={(nextValue) =>
                  onGeneralSettingsCommit({ adultContentAllowed: nextValue })
                }
              />
            </div>

            <div className="space-y-3">
              <div className="flex min-w-0 items-center gap-1.5">
                <Label>{t("settings.disabledFacetsLabel")}</Label>
                <InfoHelp
                  text={t("settings.disabledFacetsHelp")}
                  ariaLabel={t("settings.disabledFacetsLabel")}
                />
              </div>
              <FeatureToggleGrid>
                {FACET_REGISTRY.map((facet) => {
                  const disabledFacets = generalSettings.disabledFacets;
                  const enabled = !disabledFacets.includes(facet.id);
                  const lastEnabled =
                    enabled &&
                    FACET_REGISTRY.length - disabledFacets.length <= 1;
                  const style = facetStyle(facet.id);
                  return (
                    <FeatureToggleCard
                      key={facet.id}
                      id={`settings-general-facet-${facet.viewId}`}
                      icon={facet.icon}
                      label={t(facet.navLabelKey)}
                      checked={enabled}
                      disabled={generalSaving || lastEnabled}
                      lockedReason={
                        lastEnabled
                          ? t("settings.disabledFacetsLastEnabled")
                          : undefined
                      }
                      tone={{
                        color: style.dot,
                        background: style.bg,
                        border: style.border,
                      }}
                      onChange={(nextValue) => {
                        const next = FACET_REGISTRY.map(
                          (item) => item.id,
                        ).filter((id) =>
                          id === facet.id
                            ? !nextValue
                            : disabledFacets.includes(id),
                        );
                        updateGeneralSettings({ disabledFacets: next });
                        onGeneralSettingsCommit({ disabledFacets: next });
                      }}
                    />
                  );
                })}
              </FeatureToggleGrid>
            </div>

            <div className="space-y-3">
              <div className="flex min-w-0 items-center gap-1.5">
                <Label>{t("settings.hiddenSubsystemsLabel")}</Label>
                <InfoHelp
                  text={t("settings.hiddenSubsystemsHelp")}
                  ariaLabel={t("settings.hiddenSubsystemsLabel")}
                />
              </div>
              <FeatureToggleGrid>
                {SUBSYSTEM_REGISTRY.map((subsystem) => {
                  const hiddenSubsystems = generalSettings.hiddenSubsystems;
                  // The host's switch wins: while it is set, transcoding
                  // shows as off here and cannot be turned on.
                  const lockedOff =
                    subsystem.id === "TRANSCODING" &&
                    transcodingDisabledByEnvironment;
                  return (
                    <FeatureToggleCard
                      key={subsystem.id}
                      id={`settings-general-subsystem-${subsystem.id.toLowerCase()}`}
                      icon={SUBSYSTEM_ICONS[subsystem.id]}
                      label={t(subsystem.labelKey)}
                      checked={
                        !lockedOff && !hiddenSubsystems.includes(subsystem.id)
                      }
                      disabled={generalSaving || lockedOff}
                      lockedReason={
                        lockedOff
                          ? t("transcoding.disabledByEnvironment", {
                              variable: "SCRYER_DISABLE_TRANSCODING",
                            })
                          : undefined
                      }
                      onChange={(nextValue) => {
                        const next = SUBSYSTEM_REGISTRY.map(
                          (item) => item.id,
                        ).filter((id) =>
                          id === subsystem.id
                            ? !nextValue
                            : hiddenSubsystems.includes(id),
                        );
                        updateGeneralSettings({ hiddenSubsystems: next });
                        onGeneralSettingsCommit({ hiddenSubsystems: next });
                      }}
                    />
                  );
                })}
              </FeatureToggleGrid>
            </div>

            <div className="flex items-center gap-3">
              <div className="flex min-w-0 items-center gap-1.5">
                <Label>{t("settings.localNetworkAnnounceLabel")}</Label>
                <InfoHelp
                  text={t("settings.localNetworkAnnounceHelp")}
                  ariaLabel={t("settings.localNetworkAnnounceLabel")}
                />
              </div>
              <SettingsToggleSwitch
                id="settings-general-local-network-announce"
                checked={generalSettings.localNetworkAnnounceEnabled}
                ariaLabel={t("settings.localNetworkAnnounceLabel")}
                disabled={generalSaving}
                onChange={(nextValue) => {
                  updateGeneralSettings({
                    localNetworkAnnounceEnabled: nextValue,
                  });
                  onGeneralSettingsCommit({
                    localNetworkAnnounceEnabled: nextValue,
                  });
                }}
              />
            </div>

            <div className="flex items-center gap-3">
              <div className="flex min-w-0 items-center gap-1.5">
                <Label>{t("settings.srrdbFilenameRecoveryLabel")}</Label>
                <InfoHelp
                  text={t("settings.srrdbFilenameRecoveryHelp")}
                  ariaLabel={t("settings.srrdbFilenameRecoveryLabel")}
                />
              </div>
              <SettingsToggleSwitch
                checked={generalSettings.srrdbFilenameRecoveryEnabled}
                ariaLabel={t("settings.srrdbFilenameRecoveryLabel")}
                disabled={generalSaving}
                onChange={(nextValue) => {
                  updateGeneralSettings({
                    srrdbFilenameRecoveryEnabled: nextValue,
                  });
                  onGeneralSettingsCommit({
                    srrdbFilenameRecoveryEnabled: nextValue,
                  });
                }}
              />
            </div>

            <div className="flex items-center gap-3">
              <div className="flex min-w-0 items-center gap-1.5">
                <Label>{t("settings.thediscdbLookupLabel")}</Label>
                <InfoHelp
                  text={t("settings.thediscdbLookupHelp")}
                  ariaLabel={t("settings.thediscdbLookupLabel")}
                />
              </div>
              <SettingsToggleSwitch
                checked={generalSettings.thediscdbLookupEnabled}
                ariaLabel={t("settings.thediscdbLookupLabel")}
                disabled={generalSaving}
                onChange={(nextValue) => {
                  updateGeneralSettings({
                    thediscdbLookupEnabled: nextValue,
                  });
                  onGeneralSettingsCommit({
                    thediscdbLookupEnabled: nextValue,
                  });
                }}
              />
            </div>
          </>
        )}
      </Panel>

      <Panel
        title={t("settings.historyRetentionTitle")}
        description={
          <>
            <p>{t("settings.historyRetentionHelp")}</p>
            <p>{t("settings.historyRetentionExternalHelp")}</p>
          </>
        }
        bodyClassName="space-y-4"
      >
        {generalLoading ? (
          <div className="flex items-center gap-2 text-sm text-muted-foreground">
            <LoadingMark className="h-4 w-4" />
            {t("label.loading")}
          </div>
        ) : (
          <>
            <div className="flex items-center gap-3">
              <Label>{t("settings.keepHistoryForever")}</Label>
              <SettingsToggleSwitch
                checked={generalSettings.keepHistoryForever}
                ariaLabel={t("settings.keepHistoryForever")}
                disabled={generalSaving}
                onChange={(nextValue) => {
                  updateGeneralSettings({ keepHistoryForever: nextValue });
                  onGeneralSettingsCommit({ keepHistoryForever: nextValue });
                }}
              />
            </div>

            <div className="space-y-1">
              <Label>{t("settings.historyRetentionDaysHeader")}</Label>
              <div className="relative w-36">
                <Input
                  {...integerInputProps}
                  className="pr-16"
                  disabled={generalSettings.keepHistoryForever || generalSaving}
                  value={generalSettings.historyRetentionDays}
                  onChange={(event) => {
                    const nextValue = sanitizeDigits(event.target.value);
                    updateGeneralSettings({
                      historyRetentionDays:
                        nextValue === "" ? 0 : Number(nextValue),
                    });
                  }}
                  onBlur={() =>
                    onGeneralSettingsCommit({
                      historyRetentionDays:
                        generalSettings.historyRetentionDays,
                    })
                  }
                />
                <span className="pointer-events-none absolute inset-y-0 right-3 flex items-center text-xs text-muted-foreground">
                  {t("settings.historyRetentionDaysSuffix")}
                </span>
              </div>
            </div>

            <div className="space-y-3 border-t border-border/60 pt-4">
              <h3 className="text-sm font-semibold">
                {t("settings.imageCacheTitle")}
              </h3>
              <div className="space-y-1">
                <Label>{t("settings.imageCacheMaxSizeLabel")}</Label>
                <div className="flex items-center gap-2">
                  <div className="relative w-40">
                    <Input
                      {...integerInputProps}
                      className="pr-14"
                      disabled={generalSaving}
                      value={generalSettings.imageCacheMaxSizeMb}
                      onChange={(event) => {
                        const nextValue = sanitizeDigits(event.target.value);
                        updateGeneralSettings({
                          imageCacheMaxSizeMb:
                            nextValue === "" ? 0 : Number(nextValue),
                        });
                      }}
                      onBlur={() =>
                        onGeneralSettingsCommit({
                          imageCacheMaxSizeMb:
                            generalSettings.imageCacheMaxSizeMb,
                        })
                      }
                    />
                    <span className="pointer-events-none absolute inset-y-0 right-3 flex items-center text-xs text-muted-foreground">
                      {t("settings.imageCacheMbSuffix")}
                    </span>
                  </div>
                  <IconButton
                    id="settings-general-clear-image-cache"
                    label={
                      imageCacheClearing
                        ? t("settings.clearingImageCache")
                        : t("settings.clearImageCache")
                    }
                    tone="delete"
                    onClick={onClearImageCache}
                    disabled={imageCacheClearing}
                  >
                    {imageCacheClearing ? (
                      <LoadingMark className="h-4 w-4" />
                    ) : (
                      <Eraser className="h-4 w-4" />
                    )}
                  </IconButton>
                </div>
              </div>
              {generalSettings.imageCacheMaxSizeEnvOverrideActive ? (
                <div className="rounded-lg border border-[var(--scry-warning-border)] bg-[var(--scry-warning-bg)] p-3 text-xs text-muted-foreground">
                  {t("settings.imageCacheEnvOverride")}
                </div>
              ) : null}
            </div>
          </>
        )}
      </Panel>

      <Panel
        id="settings-general-verification-depth-section"
        title={t("settings.copyVerificationTitle")}
        description={
          <>
            <p>{t("settings.verificationDepthHelp")}</p>
            <p>{t("settings.copyVerificationScope")}</p>
          </>
        }
      >
        <SingleSelectField
          id="settings-general-verification-depth"
          label={t("settings.verificationDepthLabel")}
          value={verificationDepth}
          disabled={verificationLoading || verificationSaving}
          onValueChange={(value) => {
            const depth = parseVerificationDepth(value);
            if (depth) {
              onVerificationDepthChange(depth);
            }
          }}
          placeholder={t("settings.verificationDepthLabel")}
          description={
            verificationDepth === "QUICK"
              ? t("settings.verificationDepthQuickHelp")
              : t("settings.verificationDepthFullHelp")
          }
          triggerClassName="w-72"
          options={[
            {
              value: "FULL",
              label: t("settings.verificationDepthFull"),
            },
            {
              value: "QUICK",
              label: t("settings.verificationDepthQuick"),
            },
          ]}
        />
      </Panel>

      <Panel id="settings-general-plugin-http-trust-section">
        <Collapsible
          open={advancedTrustOpen}
          onOpenChange={setAdvancedTrustOpen}
        >
          <CollapsibleTrigger asChild>
            <Button
              id="settings-general-plugin-http-trust-toggle"
              type="button"
              variant="outline"
              className="flex h-auto min-h-9 w-full flex-wrap items-center justify-between gap-x-3 gap-y-1.5 whitespace-normal py-2"
            >
              <span className="flex min-w-0 flex-wrap items-center gap-2">
                <ShieldPlus className="h-4 w-4" />
                <span className="text-left">
                  {t("settings.pluginHttpTrustTitle")}
                </span>
                <Badge
                  tone="warning"
                  className="rounded-full text-[10px] max-sm:text-[11px] font-semibold uppercase tracking-wide"
                >
                  {t("settings.pluginHttpTrustAdvancedLabel")}
                </Badge>
              </span>
              <span className="ml-auto flex items-center gap-2 text-xs text-muted-foreground">
                <span>
                  {generalSettings.pluginHttpTrustedCertificates.length > 0
                    ? t("settings.pluginHttpTrustStoredCount", {
                        count:
                          generalSettings.pluginHttpTrustedCertificates.length,
                      })
                    : t("settings.pluginHttpTrustEmpty")}
                </span>
                <ChevronDown
                  className={`h-4 w-4 transition-transform ${advancedTrustOpen ? "rotate-180" : ""}`}
                />
              </span>
            </Button>
          </CollapsibleTrigger>
          <CollapsibleContent className="space-y-4 pt-4">
            <div className="rounded-lg border border-[var(--scry-warning-border)] bg-[var(--scry-warning-bg)] p-3 text-sm">
              <div className="flex items-start gap-2">
                <AlertTriangle className="mt-0.5 h-4 w-4 shrink-0 text-[var(--scry-warning-text)]" />
                <div className="space-y-1">
                  <p className="font-medium">
                    {t("settings.pluginHttpTrustWarningTitle")}
                  </p>
                  <p className="text-muted-foreground">
                    {t("settings.pluginHttpTrustWarningBody")}
                  </p>
                </div>
              </div>
            </div>

            <div className="space-y-2">
              <p className="text-muted-foreground">
                {t("settings.pluginHttpTrustDescription")}
              </p>
              <input
                id="settings-general-plugin-http-trust-upload-input"
                ref={trustedCertInputRef}
                type="file"
                accept=".pem,.crt,.cer,.der"
                multiple
                className="hidden"
                onChange={handleTrustedCertificateUpload}
              />
              <div className="flex flex-wrap items-center gap-2">
                <Button
                  id="settings-general-plugin-http-trust-upload-button"
                  type="button"
                  variant="outline"
                  disabled={trustedCertUploading || generalSaving}
                  onClick={() => trustedCertInputRef.current?.click()}
                >
                  {trustedCertUploading ? (
                    <>
                      <LoadingMark className="mr-2 h-4 w-4" />
                      {t("label.loading")}
                    </>
                  ) : (
                    <>
                      <Upload className="mr-2 h-4 w-4" />
                      {t("settings.pluginHttpTrustUploadButton")}
                    </>
                  )}
                </Button>
                <Button
                  id="settings-general-plugin-http-trust-clear"
                  type="button"
                  variant="ghost"
                  disabled={
                    generalSaving ||
                    generalSettings.pluginHttpTrustedCertificates.length === 0
                  }
                  onClick={handleClearTrustedCertificates}
                >
                  {t("settings.pluginHttpTrustClearButton")}
                </Button>
              </div>
              {trustedCertUploadError ? (
                <p className="text-sm text-destructive">
                  {trustedCertUploadError}
                </p>
              ) : null}
            </div>

            <div className="space-y-2" {...certificateMenuGesture}>
              {generalSettings.pluginHttpTrustedCertificates.length === 0 ? (
                <p className="text-sm text-muted-foreground">
                  {t("settings.pluginHttpTrustEmpty")}
                </p>
              ) : (
                generalSettings.pluginHttpTrustedCertificates.map((entry) => (
                  <div
                    id={`settings-general-plugin-http-trust-entry-${entry.fingerprintSha256}`}
                    key={entry.fingerprintSha256}
                    {...recordMenuItem(entry.fingerprintSha256)}
                    className={cn(
                      "flex items-center justify-between gap-3 rounded-lg border border-border/60 bg-muted/30 px-3 py-2",
                      RECORD_MENU_CLASS,
                    )}
                  >
                    <div className="space-y-1">
                      <p className="font-medium">
                        {t("settings.pluginHttpTrustEntryLabel")}
                      </p>
                      <code className="text-xs text-muted-foreground">
                        {entry.fingerprintSha256}
                      </code>
                    </div>
                    <IconButton
                      id={`settings-general-plugin-http-trust-remove-${entry.fingerprintSha256}`}
                      label={t("label.remove")}
                      appearance="ghost"
                      disabled={generalSaving}
                      onClick={() =>
                        handleRemoveTrustedCertificate(entry.fingerprintSha256)
                      }
                    >
                      <CircleMinus className="h-4 w-4" />
                    </IconButton>
                  </div>
                ))
              )}
            </div>
          </CollapsibleContent>
        </Collapsible>
      </Panel>

      <div className="pt-2">
        <Button asChild variant="primary" className="gap-2">
          <Link to={{ pathname: "/setup", search: "?reentry=1" }}>
            <Rocket className="h-4 w-4" />
            {t("settings.runSetupWizard")}
          </Link>
        </Button>
      </div>
      {itemMenu.element}
    </div>
  );
}
