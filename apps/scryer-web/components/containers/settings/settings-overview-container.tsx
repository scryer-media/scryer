import { userFacingGraphQlErrorMessage } from "../../../lib/graphql/error-message.ts";
import * as React from "react";
import { SettingsOverviewSection } from "@/components/views/settings/settings-overview-section";
import { ConfirmDialog } from "@/components/common/confirm-dialog";
import {
  generalSettingsQuery,
  verificationSettingsQuery,
} from "@/lib/graphql/queries";
import {
  clearTitleImageCacheMutation,
  rehydrateAllMetadataMutation,
  updateGeneralSettingsMutation,
  updateVerificationSettingsMutation,
} from "@/lib/graphql/mutations";
import { useClient } from "urql";
import { useTranslate } from "@/lib/context/translate-context";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import {
  uiSettingsInputFromSettings,
  useUiSettings,
} from "@/lib/context/ui-settings-context";
import { useRefreshInstanceFeatures } from "@/lib/context/instance-features-context";
import {
  getLanguageLabel,
  metadataLanguageForUi,
  type LocaleCode,
  type LanguageOption,
} from "@/lib/i18n";
import { languageSelectAction } from "@/lib/utils/language-change";
import type {
  GeneralSettings,
  GeneralSettingsUpdate,
  UiDateTimeFormat,
  UiSettings,
  VerificationDepth,
} from "@/lib/types/settings";
import { FORM_VALIDATION_STATUS } from "@/lib/utils/status-toast";

const DEFAULT_GENERAL_SETTINGS: GeneralSettings = {
  apiExplorerEnabled: false,
  experimentalFeaturesEnabled: false,
  personalizedDiscoveryEnabled: true,
  discoveryCountry: "",
  srrdbFilenameRecoveryEnabled: false,
  thediscdbLookupEnabled: false,
  keepHistoryForever: false,
  historyRetentionDays: 180,
  imageCacheMaxSizeMb: 256,
  effectiveImageCacheMaxSizeBytes: 256 * 1024 * 1024,
  effectiveImageCacheMaxSizeMb: 256,
  imageCacheMaxSizeEnvOverrideActive: false,
  pluginHttpCaBundlePem: "",
  pluginHttpTrustedCertificates: [],
  disabledFacets: [],
  adultContentAllowed: false,
  localNetworkAnnounceEnabled: true,
  hiddenSubsystems: [],
  metadataLanguage: "",
};

type SettingsOverviewContainerProps = {
  availableLanguages: LanguageOption[];
  selectedLanguage: LanguageOption | null;
  uiLanguage: LocaleCode;
  onSelectLanguage: (code: string) => void;
};

export function SettingsOverviewContainer({
  availableLanguages,
  selectedLanguage,
  uiLanguage,
  onSelectLanguage,
}: SettingsOverviewContainerProps) {
  const setGlobalStatus = useGlobalStatus();
  const t = useTranslate();
  const client = useClient();
  const {
    uiSettings,
    uiSettingsLoaded,
    uiSettingsLoading,
    setUiSettings,
    saveUiSettings,
  } = useUiSettings();
  const refreshInstanceFeatures = useRefreshInstanceFeatures();
  const [pendingLanguage, setPendingLanguage] = React.useState<string | null>(
    null,
  );
  const [
    experimentalFeaturesConfirmationOpen,
    setExperimentalFeaturesConfirmationOpen,
  ] = React.useState(false);
  const [rehydrating, setRehydrating] = React.useState(false);
  const [uiSettingsSaving, setUiSettingsSaving] = React.useState(false);
  const [generalSettings, setGeneralSettings] = React.useState<GeneralSettings>(
    DEFAULT_GENERAL_SETTINGS,
  );
  const [generalLoading, setGeneralLoading] = React.useState(true);
  const [discoveryCountrySaveFailed, setDiscoveryCountrySaveFailed] =
    React.useState(false);
  const [generalSaving, setGeneralSaving] = React.useState(false);
  const [imageCacheClearing, setImageCacheClearing] = React.useState(false);
  // The copy verification depth for imports and library moves. Its own query and
  // mutation, so it loads and saves independently of the general settings blob.
  const [verificationDepth, setVerificationDepth] =
    React.useState<VerificationDepth>("QUICK");
  const [verificationLoading, setVerificationLoading] = React.useState(true);
  const [verificationSaving, setVerificationSaving] = React.useState(false);

  React.useEffect(() => {
    let cancelled = false;
    (async () => {
      try {
        const { data, error } = await client
          .query(generalSettingsQuery, {})
          .toPromise();
        if (error) throw error;
        if (cancelled) return;
        setGeneralSettings({
          ...DEFAULT_GENERAL_SETTINGS,
          ...data?.generalSettings,
        });
      } catch {
        if (!cancelled) {
          setGeneralSettings(DEFAULT_GENERAL_SETTINGS);
        }
      } finally {
        if (!cancelled) setGeneralLoading(false);
      }
    })();

    return () => {
      cancelled = true;
    };
  }, [client]);

  React.useEffect(() => {
    let cancelled = false;
    (async () => {
      try {
        const { data, error } = await client
          .query<{ verificationSettings: { depth: VerificationDepth } }>(
            verificationSettingsQuery,
            {},
          )
          .toPromise();
        if (error) throw error;
        if (cancelled) return;
        setVerificationDepth(data?.verificationSettings.depth ?? "QUICK");
      } catch {
        // A failed read shows the server's default for an unset preference;
        // nothing is saved unless the operator picks a depth.
        if (!cancelled) setVerificationDepth("QUICK");
      } finally {
        if (!cancelled) setVerificationLoading(false);
      }
    })();

    return () => {
      cancelled = true;
    };
  }, [client]);

  const handleVerificationDepthChange = React.useCallback(
    async (depth: VerificationDepth) => {
      if (
        verificationLoading ||
        verificationSaving ||
        depth === verificationDepth
      ) {
        return;
      }
      const previous = verificationDepth;
      setVerificationDepth(depth);
      setVerificationSaving(true);
      try {
        const { data, error } = await client
          .mutation<{
            updateVerificationSettings: { depth: VerificationDepth };
          }>(updateVerificationSettingsMutation, { input: { depth } })
          .toPromise();
        if (error) throw error;
        setVerificationDepth(data?.updateVerificationSettings.depth ?? depth);
        setGlobalStatus(t("settings.verificationDepthSaved"), {
          level: "SUCCESS",
        });
      } catch (error) {
        setVerificationDepth(previous);
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.failedToUpdate"), t),
          { level: "ERROR" },
        );
      } finally {
        setVerificationSaving(false);
      }
    },
    [
      client,
      setGlobalStatus,
      t,
      verificationDepth,
      verificationLoading,
      verificationSaving,
    ],
  );

  // Unknown until general settings load; "" is the placeholder default.
  const instanceMetadataLanguage =
    generalLoading || !generalSettings.metadataLanguage
      ? null
      : generalSettings.metadataLanguage;

  const handleLanguageSelect = React.useCallback(
    (code: string) => {
      switch (
        languageSelectAction(code, uiLanguage, instanceMetadataLanguage)
      ) {
        case "none":
          return;
        case "ui-only":
          onSelectLanguage(code);
          return;
        case "rehydrate":
          setPendingLanguage(code);
      }
    },
    [instanceMetadataLanguage, onSelectLanguage, uiLanguage],
  );

  // The interface language can follow the browser while metadata stays in
  // another language; offer to bring metadata in line with the interface.
  const metadataLanguageMismatch =
    instanceMetadataLanguage !== null &&
    languageSelectAction(uiLanguage, uiLanguage, instanceMetadataLanguage) ===
      "rehydrate"
      ? {
          current: getLanguageLabel(instanceMetadataLanguage),
          target: getLanguageLabel(uiLanguage),
        }
      : null;

  const handleConfirmLanguageChange = React.useCallback(async () => {
    if (!pendingLanguage) return;
    setRehydrating(true);
    try {
      // Change UI language immediately
      if (pendingLanguage !== uiLanguage) {
        onSelectLanguage(pendingLanguage);
      }

      // Trigger backend metadata rehydration. Regional interface languages
      // (zh-HK, zh-TW) map to the generic metadata code the backend accepts.
      const metadataLanguage = metadataLanguageForUi(pendingLanguage);
      const { error } = await client
        .mutation(rehydrateAllMetadataMutation, {
          input: { language: metadataLanguage },
        })
        .toPromise();

      if (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.apiError"), t),
          { level: "ERROR" },
        );
      } else {
        setGeneralSettings((current) => ({ ...current, metadataLanguage }));
        setGlobalStatus(t("settings.metadataRehydrationStarted"));
      }
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToUpdate"), t),
        { level: "ERROR" },
      );
    } finally {
      setRehydrating(false);
      setPendingLanguage(null);
    }
  }, [
    client,
    onSelectLanguage,
    pendingLanguage,
    setGlobalStatus,
    t,
    uiLanguage,
  ]);

  const pendingLanguageLabel = pendingLanguage
    ? (availableLanguages.find((l) => l.code === pendingLanguage)?.label ??
      pendingLanguage)
    : "";

  const handleDateTimeFormatChange = React.useCallback(
    async (dateTimeFormat: UiDateTimeFormat) => {
      if (
        !uiSettingsLoaded ||
        uiSettingsLoading ||
        uiSettingsSaving ||
        dateTimeFormat === uiSettings.dateTimeFormat
      ) {
        return;
      }

      const nextSettings: UiSettings = {
        ...uiSettings,
        dateTimeFormat,
      };
      setUiSettingsSaving(true);
      try {
        const { data, error } = await saveUiSettings((latest) =>
          uiSettingsInputFromSettings({ ...latest, dateTimeFormat }),
        );
        if (error) throw error;
        setUiSettings(data?.setMyUiSettings ?? nextSettings);
        setGlobalStatus(t("settings.uiSaved"), { level: "SUCCESS" });
      } catch (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.failedToUpdate"), t),
          { level: "ERROR" },
        );
      } finally {
        setUiSettingsSaving(false);
      }
    },
    [
      saveUiSettings,
      setGlobalStatus,
      setUiSettings,
      t,
      uiSettings,
      uiSettingsLoaded,
      uiSettingsLoading,
      uiSettingsSaving,
    ],
  );

  const handleSaveGeneralSettings = React.useCallback(
    async (update: GeneralSettingsUpdate): Promise<boolean> => {
      if (
        update.historyRetentionDays !== undefined &&
        update.historyRetentionDays < 1
      ) {
        setGlobalStatus(
          t("settings.historyRetentionValidation"),
          FORM_VALIDATION_STATUS,
        );
        return false;
      }
      if (
        update.imageCacheMaxSizeMb !== undefined &&
        update.imageCacheMaxSizeMb < 1
      ) {
        setGlobalStatus(
          t("settings.imageCacheMaxSizeValidation"),
          FORM_VALIDATION_STATUS,
        );
        return false;
      }

      setGeneralSaving(true);
      try {
        const { data, error } = await client
          .mutation(updateGeneralSettingsMutation, {
            input: update,
          })
          .toPromise();
        if (error) throw error;
        setGeneralSettings({
          ...DEFAULT_GENERAL_SETTINGS,
          ...data?.updateGeneralSettings,
        });
        setGlobalStatus(t("settings.generalSaved"), { level: "SUCCESS" });
        // The instance-wide switches are read app-wide through their own
        // actor-only query, so a save has to push the new value into the
        // provider for the gated surfaces to react without a reload.
        if (
          update.disabledFacets !== undefined ||
          update.adultContentAllowed !== undefined ||
          update.hiddenSubsystems !== undefined ||
          update.apiExplorerEnabled !== undefined ||
          update.experimentalFeaturesEnabled !== undefined ||
          update.personalizedDiscoveryEnabled !== undefined
        ) {
          await refreshInstanceFeatures();
        }
        return true;
      } catch (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.failedToUpdate"), t),
          { level: "ERROR" },
        );
        return false;
      } finally {
        setGeneralSaving(false);
      }
    },
    [client, refreshInstanceFeatures, setGlobalStatus, t],
  );

  // Shown only once the server has accepted it, so the picker never names a
  // country that is not in use.
  const handleDiscoveryCountryChange = React.useCallback(
    async (discoveryCountry: string) => {
      setDiscoveryCountrySaveFailed(false);
      setDiscoveryCountrySaveFailed(
        !(await handleSaveGeneralSettings({ discoveryCountry })),
      );
    },
    [handleSaveGeneralSettings],
  );

  const handleExperimentalFeaturesChange = React.useCallback(
    (enabled: boolean) => {
      if (enabled) {
        setExperimentalFeaturesConfirmationOpen(true);
        return;
      }
      setGeneralSettings((current) => ({
        ...current,
        experimentalFeaturesEnabled: false,
      }));
      void handleSaveGeneralSettings({ experimentalFeaturesEnabled: false });
    },
    [handleSaveGeneralSettings],
  );

  const handleConfirmExperimentalFeatures = React.useCallback(async () => {
    setGeneralSettings((current) => ({
      ...current,
      experimentalFeaturesEnabled: true,
    }));
    await handleSaveGeneralSettings({ experimentalFeaturesEnabled: true });
    setExperimentalFeaturesConfirmationOpen(false);
  }, [handleSaveGeneralSettings]);

  const handleClearImageCache = React.useCallback(async () => {
    if (imageCacheClearing) return;
    setImageCacheClearing(true);
    try {
      const { error } = await client
        .mutation(clearTitleImageCacheMutation, {})
        .toPromise();
      if (error) throw error;
      setGlobalStatus(t("settings.imageCacheClearQueued"), {
        level: "SUCCESS",
      });
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToUpdate"), t),
        { level: "ERROR" },
      );
    } finally {
      setImageCacheClearing(false);
    }
  }, [client, imageCacheClearing, setGlobalStatus, t]);

  return (
    <>
      <SettingsOverviewSection
        availableLanguages={availableLanguages}
        selectedLanguage={selectedLanguage}
        uiLanguage={uiLanguage}
        onSelectLanguage={handleLanguageSelect}
        metadataLanguageMismatch={metadataLanguageMismatch}
        onApplyMetadataLanguage={() => handleLanguageSelect(uiLanguage)}
        dateTimeFormat={uiSettings.dateTimeFormat}
        dateTimeFormatLoading={uiSettingsLoading || !uiSettingsLoaded}
        dateTimeFormatSaving={uiSettingsSaving}
        onDateTimeFormatChange={handleDateTimeFormatChange}
        generalSettings={generalSettings}
        onGeneralSettingsChange={setGeneralSettings}
        generalLoading={generalLoading}
        generalSaving={generalSaving}
        imageCacheClearing={imageCacheClearing}
        onExperimentalFeaturesChange={handleExperimentalFeaturesChange}
        onGeneralSettingsCommit={handleSaveGeneralSettings}
        discoveryCountrySaveFailed={discoveryCountrySaveFailed}
        onDiscoveryCountryChange={handleDiscoveryCountryChange}
        onClearImageCache={handleClearImageCache}
        verificationDepth={verificationDepth}
        verificationLoading={verificationLoading}
        verificationSaving={verificationSaving}
        onVerificationDepthChange={handleVerificationDepthChange}
      />
      <ConfirmDialog
        open={experimentalFeaturesConfirmationOpen}
        contentId="settings-general-experimental-features-dialog"
        confirmButtonId="settings-general-experimental-features-confirm"
        cancelButtonId="settings-general-experimental-features-cancel"
        title={t("settings.experimentalFeaturesLabel")}
        description={t("settings.experimentalFeaturesHelp")}
        confirmLabel={t("label.enable")}
        cancelLabel={t("label.cancel")}
        confirmButtonVariant="default"
        isBusy={generalSaving}
        onConfirm={handleConfirmExperimentalFeatures}
        onCancel={() => setExperimentalFeaturesConfirmationOpen(false)}
      />
      <ConfirmDialog
        open={pendingLanguage !== null}
        title={t("settings.languageChangeTitle")}
        description={t("settings.languageChangeWarning", {
          language: pendingLanguageLabel,
        })}
        confirmLabel={t("settings.languageChangeConfirm")}
        cancelLabel={t("label.cancel")}
        isBusy={rehydrating}
        onConfirm={handleConfirmLanguageChange}
        onCancel={() => setPendingLanguage(null)}
      />
    </>
  );
}
