import { useCallback, useEffect, useState } from "react";
import { ExternalLink, Lock, Upload, ShieldCheck } from "lucide-react";
import { useClient } from "urql";
import { SettingsToggleSwitch } from "@/components/common/settings-toggle-switch";
import { Label } from "@/components/ui/label";
import { useRefreshInstanceFeatures } from "@/lib/context/instance-features-context";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import { setupPrivacySettingsQuery } from "@/lib/graphql/queries";
import { updateSetupPrivacySettingsMutation } from "@/lib/graphql/mutations";
import {
  SETUP_FOOTER_CLASS,
  SetupBackButton,
  SetupPanel,
  SetupPrimaryButton,
  SetupStepHeader,
} from "./setup-chrome";

export const SCRYER_PRIVACY_POLICY_URL = "https://www.scryer.media/privacy/";

type PrivacySettings = {
  personalizedDiscoveryEnabled: boolean;
  srrdbFilenameRecoveryEnabled: boolean;
  thediscdbLookupEnabled: boolean;
};

type PrivacySettingKey = keyof PrivacySettings;

/** The shipped defaults, shown until the saved values load. */
const DEFAULT_PRIVACY_SETTINGS: PrivacySettings = {
  personalizedDiscoveryEnabled: true,
  srrdbFilenameRecoveryEnabled: false,
  thediscdbLookupEnabled: false,
};

const PRIVACY_OPTIONS: {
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

interface SetupPrivacyViewProps {
  t: (key: string) => string;
  onNext: () => void;
  onBack: () => void;
}

/**
 * Instance-wide choices about what Scryer may send to outside services. Each
 * switch saves as it is flipped, like Settings → General, so leaving the step
 * by any route keeps what was chosen and an untouched step writes nothing.
 */
export function SetupPrivacyView({ t, onNext, onBack }: SetupPrivacyViewProps) {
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

  return (
    <SetupPanel id="setup-privacy-view" className="flex flex-col gap-6">
      <SetupStepHeader
        icon={ShieldCheck}
        title={t("setup.privacyTitle")}
        subtitle={t("setup.privacyDescription")}
      />

      <div className="flex justify-center">
        <a
          id="setup-privacy-policy-link"
          href={SCRYER_PRIVACY_POLICY_URL}
          target="_blank"
          rel="noopener noreferrer"
          className="inline-flex items-center gap-1.5 text-sm font-medium text-[var(--scry-accent-text)] underline-offset-4 hover:underline"
        >
          {t("setup.privacyPolicyLink")}
          <ExternalLink className="h-3.5 w-3.5" aria-hidden="true" />
        </a>
      </div>

      <div className="flex flex-col gap-3">
        {PRIVACY_OPTIONS.map((option) => (
          <div
            key={option.key}
            className="flex flex-col gap-3 rounded-[14px] border border-[var(--scry-line2)] bg-[var(--scry-card2)] p-4"
          >
            <div className="flex items-center justify-between gap-4">
              <Label
                htmlFor={option.id}
                className="text-[15px] font-semibold text-[var(--scry-ink2)]"
              >
                {t(option.labelKey)}
              </Label>
              <SettingsToggleSwitch
                id={option.id}
                checked={settings[option.key]}
                disabled={!loaded || savingKey !== null}
                onChange={(value) => void saveSetting(option.key, value)}
              />
            </div>
            <ul className="flex flex-col gap-2 text-sm">
              <li className="flex items-start gap-2 text-[var(--scry-text3)]">
                <Upload
                  className="mt-0.5 h-4 w-4 shrink-0 text-[var(--scry-accent-text)]"
                  aria-hidden="true"
                />
                <span>{t(option.isKey)}</span>
              </li>
              <li className="flex items-start gap-2 text-[var(--scry-text3)]">
                <Lock
                  className="mt-0.5 h-4 w-4 shrink-0 text-[var(--scry-success-text-soft)]"
                  aria-hidden="true"
                />
                <span>{t(option.isNotKey)}</span>
              </li>
            </ul>
          </div>
        ))}
      </div>

      {error ? (
        <p
          id="setup-privacy-error"
          role="alert"
          className="text-sm text-[var(--scry-danger-text)]"
        >
          {error}
        </p>
      ) : null}

      <div className={`${SETUP_FOOTER_CLASS} pt-2`}>
        <SetupBackButton id="setup-privacy-back" onClick={onBack}>
          {t("setup.back")}
        </SetupBackButton>
        <SetupPrimaryButton
          id="setup-privacy-next"
          onClick={onNext}
          disabled={savingKey !== null}
        >
          {t("setup.next")}
        </SetupPrimaryButton>
      </div>
    </SetupPanel>
  );
}
