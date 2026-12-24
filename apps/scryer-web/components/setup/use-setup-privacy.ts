import { useCallback, useEffect, useState } from "react";
import { useClient } from "urql";

import { useRefreshInstanceFeatures } from "@/lib/context/instance-features-context";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import { updateSetupPrivacySettingsMutation } from "@/lib/graphql/mutations";
import { setupPrivacySettingsQuery } from "@/lib/graphql/queries";

export const SCRYER_PRIVACY_POLICY_URL = "https://www.scryer.media/privacy/";

export type PrivacySettings = {
  personalizedDiscoveryEnabled: boolean;
  srrdbFilenameRecoveryEnabled: boolean;
  thediscdbLookupEnabled: boolean;
};

export type PrivacySettingKey = keyof PrivacySettings;

/** The shipped defaults, shown until the saved values load. */
const DEFAULT_PRIVACY_SETTINGS: PrivacySettings = {
  personalizedDiscoveryEnabled: true,
  srrdbFilenameRecoveryEnabled: false,
  thediscdbLookupEnabled: false,
};

/** The choices setup asks about, with what each one does and does not send. */
export const PRIVACY_OPTIONS: {
  key: PrivacySettingKey;
  id: string;
  labelKey: string;
  isKey: string;
  isNotKey: string;
}[] = [
  {
    key: "personalizedDiscoveryEnabled",
    id: "setup-privacy-personalized-discovery",
    labelKey: "settings.personalizedDiscoveryLabel",
    isKey: "setup.privacyDiscoveryIs",
    isNotKey: "setup.privacyDiscoveryIsNot",
  },
  {
    key: "srrdbFilenameRecoveryEnabled",
    id: "setup-privacy-srrdb",
    labelKey: "settings.srrdbFilenameRecoveryLabel",
    isKey: "setup.privacySrrdbIs",
    isNotKey: "setup.privacySrrdbIsNot",
  },
  {
    key: "thediscdbLookupEnabled",
    id: "setup-privacy-thediscdb",
    labelKey: "settings.thediscdbLookupLabel",
    isKey: "setup.privacyDiscdbIs",
    isNotKey: "setup.privacyDiscdbIsNot",
  },
];

/**
 * Instance-wide choices about what Scryer may send to outside services, as
 * setup asks them. Each one saves as it is changed, like Settings → General,
 * so leaving the step by any route keeps what was chosen and an untouched
 * step writes nothing.
 */
export function useSetupPrivacy(t: (key: string) => string) {
  const client = useClient();
  const refreshInstanceFeatures = useRefreshInstanceFeatures();
  const [settings, setSettings] = useState<PrivacySettings>(
    DEFAULT_PRIVACY_SETTINGS,
  );
  const [loaded, setLoaded] = useState(false);
  const [savingKey, setSavingKey] = useState<PrivacySettingKey | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    client
      .query(setupPrivacySettingsQuery, {}, { requestPolicy: "network-only" })
      .toPromise()
      .then(({ data }) => {
        if (cancelled) return;
        const saved = data?.generalSettings;
        if (saved) {
          setSettings({
            personalizedDiscoveryEnabled: saved.personalizedDiscoveryEnabled,
            srrdbFilenameRecoveryEnabled: saved.srrdbFilenameRecoveryEnabled,
            thediscdbLookupEnabled: saved.thediscdbLookupEnabled,
          });
        }
      })
      .finally(() => {
        if (!cancelled) setLoaded(true);
      });
    return () => {
      cancelled = true;
    };
  }, [client]);

  const saveSetting = useCallback(
    async (key: PrivacySettingKey, value: boolean) => {
      const previous = settings[key];
      setSettings((current) => ({ ...current, [key]: value }));
      setSavingKey(key);
      setError(null);
      try {
        const { error: mutationError } = await client
          .mutation(updateSetupPrivacySettingsMutation, {
            input: { [key]: value },
          })
          .toPromise();
        if (mutationError) throw mutationError;
        if (key === "personalizedDiscoveryEnabled") {
          await refreshInstanceFeatures();
        }
      } catch (err) {
        setSettings((current) => ({ ...current, [key]: previous }));
        setError(
          userFacingGraphQlErrorMessage(err, t("status.failedToUpdate"), t),
        );
      } finally {
        setSavingKey(null);
      }
    },
    [client, refreshInstanceFeatures, settings, t],
  );

  return { settings, loaded, savingKey, error, saveSetting };
}
