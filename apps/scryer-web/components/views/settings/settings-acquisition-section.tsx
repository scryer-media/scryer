import { useState } from "react";
import { Panel } from "@/components/common/panel";
import { SettingsToggleSwitch } from "@/components/common/settings-toggle-switch";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import {
  Input,
  integerInputProps,
  sanitizeDigits,
} from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { useTranslate } from "@/lib/context/translate-context";
import { LoadingMark } from "@/components/common/loading-mark";
import type { AcquisitionWalkIntensity } from "@/lib/types/settings";
import {
  settingsAcquisitionWalkIntensityId,
  settingsAcquisitionWalkIntensityOptionId,
} from "@/lib/utils/dom-ids";
import { PANEL_TITLE_CLASS } from "@/lib/utils/panel-styles";
import { isWholeNumberInRange } from "@/lib/utils/whole-number-range";

const WALK_INTENSITIES: AcquisitionWalkIntensity[] = [
  "QUIET",
  "NORMAL",
  "EAGER",
];

export type AcquisitionSettings = {
  enabled: boolean;
  pollIntervalSeconds: number;
  walkIntervalSeconds: number;
  walkIntensity: AcquisitionWalkIntensity;
  longTailBackfillMaxScopesPerCycle: number;
  longTailReconvergeDays: number;
  stalledTorrentRecoveryEnabled: boolean;
  stalledTorrentTimeoutHours: number;
};

type Props = {
  settings: AcquisitionSettings | null;
  loading: boolean;
  saving: boolean;
  canManage: boolean;
  /** Resolves to whether the settings were saved. */
  onSave: (next: AcquisitionSettings) => Promise<boolean>;
};

/** The hours a torrent may stall, as the server accepts them. */
const STALLED_TIMEOUT_HOURS = { min: 1, max: 720 };

const HELP_CLASS = "text-xs leading-relaxed text-muted-foreground";

function NumberField({
  id,
  label,
  help,
  unit,
  range,
  value,
  disabled,
  onChange,
}: {
  id: string;
  label: string;
  help: string;
  unit?: string;
  /** The accepted numbers; one outside them is refused under the field. */
  range?: { min: number; max: number };
  value: number;
  disabled: boolean;
  onChange: (value: number) => void;
}) {
  const t = useTranslate();
  const invalid =
    range !== undefined &&
    !isWholeNumberInRange(String(value), range.min, range.max);
  return (
    <div className="space-y-1.5">
      <Label htmlFor={id}>{label}</Label>
      <div className="relative w-40">
        <Input
          id={id}
          {...integerInputProps}
          value={Number.isFinite(value) ? value : 0}
          disabled={disabled}
          aria-invalid={invalid || undefined}
          aria-describedby={invalid ? `${id}-error` : undefined}
          onChange={(event) => {
            const digits = sanitizeDigits(event.target.value);
            onChange(digits === "" ? 0 : Number(digits));
          }}
          className={unit ? "pr-20" : undefined}
        />
        {unit ? (
          <span className="pointer-events-none absolute inset-y-0 right-3 flex items-center text-xs text-muted-foreground">
            {unit}
          </span>
        ) : null}
      </div>
      <p className={HELP_CLASS}>{help}</p>
      {invalid ? (
        <p
          id={`${id}-error`}
          role="alert"
          className="text-xs leading-relaxed text-[var(--scry-danger-text)]"
        >
          {t("validation.wholeNumberRange", range)}
        </p>
      ) : null}
    </div>
  );
}

export function SettingsAcquisitionSection({
  settings,
  loading,
  saving,
  canManage,
  onSave,
}: Props) {
  const t = useTranslate();
  // Only what was changed here, so a control that saves on its own does not
  // discard the other fields' unsaved edits.
  const [edits, setEdits] = useState<Partial<AcquisitionSettings>>({});

  if (loading || !settings) {
    return (
      <div className="flex items-center gap-2 text-sm text-muted-foreground">
        <LoadingMark className="h-4 w-4" />
        {t("label.loading")}
      </div>
    );
  }

  const disabled = !canManage || saving;
  const update = (patch: Partial<AcquisitionSettings>) =>
    setEdits((current) => ({ ...current, ...patch }));
  const draft: AcquisitionSettings = { ...settings, ...edits };
  const save = async () => {
    if (await onSave(draft)) setEdits({});
  };

  return (
    <div id="settings-acquisition-section" className="space-y-4">
      <Panel
        title={
          <Label
            htmlFor="settings-acquisition-enabled-toggle"
            className={PANEL_TITLE_CLASS}
          >
            {t("settings.acquisitionEnabled")}
          </Label>
        }
        description={t("settings.acquisitionEnabledHelp")}
        actions={
          <SettingsToggleSwitch
            id="settings-acquisition-enabled-toggle"
            checked={draft.enabled}
            disabled={disabled}
            onChange={(enabled) => update({ enabled })}
          />
        }
      />

      <Panel
        title={t("settings.acquisitionConvergence")}
        bodyClassName="grid grid-cols-1 gap-x-10 gap-y-6 md:grid-cols-2"
      >
        <NumberField
          id="settings-acquisition-poll-interval"
          label={t("settings.acquisitionPollIntervalSeconds")}
          help={t("settings.acquisitionPollIntervalSecondsHelp")}
          unit={t("unit.seconds")}
          value={draft.pollIntervalSeconds}
          disabled={disabled}
          onChange={(pollIntervalSeconds) => update({ pollIntervalSeconds })}
        />
        <NumberField
          id="settings-acquisition-walk-interval"
          label={t("settings.acquisitionWalkIntervalSeconds")}
          help={t("settings.acquisitionWalkIntervalSecondsHelp")}
          unit={t("unit.seconds")}
          value={draft.walkIntervalSeconds}
          disabled={disabled}
          onChange={(walkIntervalSeconds) => update({ walkIntervalSeconds })}
        />
        <div className="space-y-1.5">
          <Label htmlFor={settingsAcquisitionWalkIntensityId()}>
            {t("settings.acquisitionWalkIntensity")}
          </Label>
          <Select
            value={draft.walkIntensity}
            disabled={disabled}
            onValueChange={(value) =>
              update({ walkIntensity: value as AcquisitionWalkIntensity })
            }
          >
            <SelectTrigger
              id={settingsAcquisitionWalkIntensityId()}
              className="w-full max-w-[420px]"
            >
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {WALK_INTENSITIES.map((intensity) => (
                <SelectItem
                  key={intensity}
                  id={settingsAcquisitionWalkIntensityOptionId(intensity)}
                  value={intensity}
                >
                  {t(`settings.acquisitionWalkIntensity.${intensity}`)}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
          <p className={HELP_CLASS}>
            {t("settings.acquisitionWalkIntensityHelp")}
          </p>
        </div>
        <NumberField
          id="settings-acquisition-max-scopes"
          label={t("settings.acquisitionMaxScopesPerCycle")}
          help={t("settings.acquisitionMaxScopesPerCycleHelp")}
          value={draft.longTailBackfillMaxScopesPerCycle}
          disabled={disabled}
          onChange={(longTailBackfillMaxScopesPerCycle) =>
            update({ longTailBackfillMaxScopesPerCycle })
          }
        />
        <NumberField
          id="settings-acquisition-reconverge-days"
          label={t("settings.acquisitionReconvergeDays")}
          help={t("settings.acquisitionReconvergeDaysHelp")}
          unit={t("unit.days")}
          value={draft.longTailReconvergeDays}
          disabled={disabled}
          onChange={(longTailReconvergeDays) =>
            update({ longTailReconvergeDays })
          }
        />
      </Panel>

      <Panel
        title={t("settings.stalledTorrentRecovery")}
        description={t("settings.stalledTorrentRecoveryHelp")}
        actions={
          <label className="flex shrink-0 items-center gap-3">
            <Checkbox
              id="settings-acquisition-stalled-torrent-enabled"
              size="large"
              checked={settings.stalledTorrentRecoveryEnabled}
              disabled={disabled}
              onCheckedChange={(checked) =>
                void onSave({
                  ...settings,
                  stalledTorrentRecoveryEnabled: checked === true,
                })
              }
            />
            <span className="text-sm font-medium">{t("label.enabled")}</span>
          </label>
        }
      >
        <NumberField
          id="settings-acquisition-stalled-torrent-timeout"
          label={t("settings.stalledTorrentTimeout")}
          help={t("settings.stalledTorrentTimeoutHelp")}
          unit={t("unit.hours")}
          range={STALLED_TIMEOUT_HOURS}
          value={draft.stalledTorrentTimeoutHours}
          disabled={disabled}
          onChange={(stalledTorrentTimeoutHours) =>
            update({ stalledTorrentTimeoutHours })
          }
        />
      </Panel>

      <div>
        <Button
          id="settings-acquisition-save"
          disabled={
            disabled ||
            !isWholeNumberInRange(
              String(draft.stalledTorrentTimeoutHours),
              STALLED_TIMEOUT_HOURS.min,
              STALLED_TIMEOUT_HOURS.max,
            )
          }
          onClick={() => void save()}
        >
          {saving ? <LoadingMark className="mr-1 h-4 w-4" /> : null}
          {t("label.save")}
        </Button>
      </div>
    </div>
  );
}
