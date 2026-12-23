import { Palette } from "lucide-react";
import { PalettePicker } from "@/components/views/settings/palette-picker";
import {
  SETUP_FOOTER_CLASS,
  SetupBackButton,
  SetupPanel,
  SetupPrimaryButton,
  SetupStepHeader,
} from "./setup-chrome";

interface SetupAppearanceViewProps {
  t: (key: string) => string;
  onNext: () => void;
  onBack: () => void;
}

/**
 * The first step of each setup path. Choices save as they are made, so the
 * rest of setup already shows in the chosen look.
 */
export function SetupAppearanceView({
  t,
  onNext,
  onBack,
}: SetupAppearanceViewProps) {
  return (
    <SetupPanel id="setup-appearance-view" className="flex flex-col gap-6">
      <SetupStepHeader
        icon={Palette}
        title={t("setup.appearanceTitle")}
        subtitle={t("setup.appearanceDescription")}
      />

      <PalettePicker idPrefix="setup-palette" />

      <div className={`${SETUP_FOOTER_CLASS} pt-2`}>
        <SetupBackButton id="setup-appearance-back" onClick={onBack}>
          {t("setup.back")}
        </SetupBackButton>
        <SetupPrimaryButton id="setup-appearance-next" onClick={onNext}>
          {t("setup.next")}
        </SetupPrimaryButton>
      </div>
    </SetupPanel>
  );
}
