import { CheckboxField } from "@/components/ui/checkbox";
import { useTranslate } from "@/lib/context/translate-context";
import {
  stopMonitoringCheckedState,
  type StopMonitoringDefault,
} from "@/lib/types/delete-preview";

/**
 * The delete dialogs' "Stop monitoring" checkbox. It starts from what the
 * libraries' settings do, partly ticked when they differ, and `choice` stays
 * null until the user sets it.
 */
export function StopMonitoringField({
  id,
  settingsDefault,
  choice,
  onChoiceChange,
  disabled,
}: {
  id: string;
  settingsDefault: StopMonitoringDefault;
  choice: boolean | null;
  onChoiceChange: (choice: boolean) => void;
  disabled: boolean;
}) {
  const t = useTranslate();
  return (
    <CheckboxField
      id={id}
      label={t("settings.afterFileDeleteStopMonitoring")}
      checked={stopMonitoringCheckedState(settingsDefault, choice)}
      onCheckedChange={(checked) => onChoiceChange(checked === true)}
      disabled={disabled}
    />
  );
}
