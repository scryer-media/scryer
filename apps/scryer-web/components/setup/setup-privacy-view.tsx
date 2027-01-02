import { ExternalLink, Lock, Upload, ShieldCheck } from "lucide-react";
import { SettingsToggleSwitch } from "@/components/common/settings-toggle-switch";
import { Label } from "@/components/ui/label";
import {
  SETUP_FOOTER_CLASS,
  SetupBackButton,
  SetupPanel,
  SetupPrimaryButton,
  SetupStepHeader,
} from "./setup-chrome";
import {
  PRIVACY_OPTIONS,
  SCRYER_PRIVACY_POLICY_URL,
  useSetupPrivacy,
} from "./use-setup-privacy";

interface SetupPrivacyViewProps {
  t: (key: string) => string;
  onNext: () => void;
  onBack: () => void;
}

/** Setup's privacy step: what Scryer may send to outside services. */
export function SetupPrivacyView({ t, onNext, onBack }: SetupPrivacyViewProps) {
  const { settings, loaded, savingKey, error, saveSetting } =
    useSetupPrivacy(t);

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
