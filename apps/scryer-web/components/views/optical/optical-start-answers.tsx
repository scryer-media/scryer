import { AlertTriangle } from "lucide-react";
import { Button } from "@/components/ui/button";
import { CheckboxField } from "@/components/ui/checkbox";
import { RadioGroup, RadioGroupItem } from "@/components/ui/radio-group";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import type {
  OpticalCopyMode,
  OpticalExistingFiles,
  OpticalImportAnswers,
  OpticalImportAnswersInput,
  OpticalStartCheck,
} from "@/lib/graphql/optical";
import { cn } from "@/lib/utils";
import { formatUiDateTime } from "@/lib/utils/date-format";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  opticalAsksUnvouched,
  opticalRefusalIsAsked,
  opticalStartPlan,
  opticalStartRefusalMessage,
  opticalStartWarningMessage,
} from "@/lib/utils/optical-start";
import { PANEL_INSET_CLASS } from "@/lib/utils/panel-styles";

/** A quality profile the disc's titles can be copied with. */
export type OpticalProfileOption = { id: string; name: string };

/** The select's value for the profile the library title uses. */
const OWN_PROFILE = "__title__";

const EXISTING_FILES: readonly {
  value: OpticalExistingFiles;
  labelKey: string;
  helpKey: string;
}[] = [
  {
    value: "REPLACE",
    labelKey: "optical.answers.replace",
    helpKey: "optical.answers.replaceHelp",
  },
  {
    value: "KEEP",
    labelKey: "optical.answers.keep",
    helpKey: "optical.answers.keepHelp",
  },
];

/**
 * What an import will need answered, asked before it is left alone: the
 * quality profile, whether to use a read the reader cannot vouch for, and
 * what becomes of files the library already has. Below them, what would
 * stop the start and what would make its encodes wait.
 */
export function OpticalStartAnswers({
  id,
  profiles,
  profileId,
  onProfileChange,
  answers,
  onAnswersChange,
  check,
  copyMode,
  beforeStart,
  chosen,
  labelOf,
  disabled,
}: {
  id: string;
  /** The profiles to choose from; null when none can be chosen here. */
  profiles: readonly OpticalProfileOption[] | null;
  /** The chosen profile; null is the one the library title uses. */
  profileId: string | null;
  onProfileChange: (profileId: string | null) => void;
  answers: OpticalImportAnswersInput;
  onAnswersChange: (answers: OpticalImportAnswersInput) => void;
  check: OpticalStartCheck | null;
  /** What the read copies; null while that is not known. */
  copyMode: OpticalCopyMode | null;
  /** The read has not started, so what stops the start is said. */
  beforeStart: boolean;
  /** How many titles of the disc are chosen. */
  chosen: number;
  /** The disc title's label, or null when it is not listed. */
  labelOf: (discTitleId: string) => string | null;
  disabled: boolean;
}) {
  const t = useTranslate();
  const names = (ids: readonly string[]) =>
    ids
      .map((each) => labelOf(each) ?? t("optical.import.unlistedTitle"))
      .join(", ");
  const withFiles = check?.titleIdsWithFiles ?? [];
  const losing = check?.titleIdsLosingDolbyVision ?? [];
  const profileLabelId = selectorId(id, "profile", "label");
  const existingId = selectorId(id, "existing");
  return (
    <section id={id} className={cn(PANEL_INSET_CLASS, "space-y-3 p-3 text-sm")}>
      <h3 className="font-semibold text-[var(--scry-ink2)]">
        {t("optical.answers.heading")}
      </h3>
      {profiles !== null && profiles.length > 0 ? (
        <div className="space-y-1">
          <div id={profileLabelId} className="text-[var(--scry-ink2)]">
            {t("settings.qualityProfileSection")}
          </div>
          <Select
            value={profileId ?? OWN_PROFILE}
            disabled={disabled}
            onValueChange={(value) =>
              onProfileChange(value === OWN_PROFILE ? null : value)
            }
          >
            <SelectTrigger
              id={selectorId(id, "profile")}
              aria-labelledby={profileLabelId}
              className="w-full sm:max-w-sm"
            >
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value={OWN_PROFILE}>
                {t("optical.answers.profileOfTitle")}
              </SelectItem>
              {profiles.map((profile) => (
                <SelectItem key={profile.id} value={profile.id}>
                  {profile.name}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </div>
      ) : null}
      {losing.length > 0 ? (
        <p
          id={selectorId(id, "dolby-vision")}
          role="alert"
          className="text-xs text-[var(--scry-warning-text)]"
        >
          {t("optical.answers.dolbyVision", { titles: names(losing) })}
        </p>
      ) : null}
      {opticalAsksUnvouched(copyMode) ? (
        <CheckboxField
          id={selectorId(id, "unvouched")}
          size="compact"
          checked={answers.acceptUnvouched}
          disabled={disabled}
          label={t("optical.answers.unvouched")}
          description={t("optical.answers.unvouchedHelp")}
          descriptionClassName="text-xs"
          onCheckedChange={(checked) =>
            onAnswersChange({ ...answers, acceptUnvouched: checked === true })
          }
        />
      ) : null}
      {withFiles.length > 0 ? (
        <fieldset id={existingId} className="space-y-2">
          <legend className="mb-1 text-[var(--scry-ink2)]">
            {t("optical.answers.existing", { titles: names(withFiles) })}
          </legend>
          <RadioGroup
            className="gap-2"
            // An unanswered question keeps the group controlled.
            value={answers.existingFiles ?? ""}
            disabled={disabled}
            onValueChange={(value) => {
              const chosen = EXISTING_FILES.find(
                (each) => each.value === value,
              );
              if (chosen) {
                onAnswersChange({ ...answers, existingFiles: chosen.value });
              }
            }}
          >
            {EXISTING_FILES.map(({ value, labelKey, helpKey }) => {
              const optionId = selectorId(existingId, value.toLowerCase());
              return (
                <div key={value} className="flex items-start gap-2">
                  <RadioGroupItem
                    id={optionId}
                    value={value}
                    className="mt-0.5"
                  />
                  <label htmlFor={optionId} className="min-w-0 space-y-0.5">
                    <span className="block text-[var(--scry-ink2)]">
                      {t(labelKey)}
                    </span>
                    <span className="block text-xs text-muted-foreground">
                      {t(helpKey)}
                    </span>
                  </label>
                </div>
              );
            })}
          </RadioGroup>
        </fieldset>
      ) : null}
      {check && beforeStart ? (
        <OpticalStartNotices id={id} check={check} chosen={chosen} />
      ) : null}
    </section>
  );
}

/** What a start reads, what stops it, and what only makes its encodes wait. */
export function OpticalStartNotices({
  id,
  check,
  chosen,
}: {
  id: string;
  check: OpticalStartCheck;
  chosen: number;
}) {
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const refusal =
    check.refusalCode !== null && !opticalRefusalIsAsked(check.refusalCode)
      ? opticalStartRefusalMessage(check, t)
      : null;
  const plan = opticalStartPlan(check, chosen, t);
  if (plan === null && refusal === null && check.warnings.length === 0) {
    return null;
  }
  return (
    <div className="space-y-1 text-xs text-[var(--scry-warning-text)]">
      {plan ? (
        <p id={selectorId(id, "plan")} className="text-[var(--scry-ink2)]">
          {plan}
        </p>
      ) : null}
      {refusal ? (
        <p id={selectorId(id, "refused")} role="alert" className="flex gap-1.5">
          <AlertTriangle
            className="mt-0.5 h-3.5 w-3.5 shrink-0"
            aria-hidden="true"
          />
          <span>{t("optical.start.cannot", { reason: refusal })}</span>
        </p>
      ) : null}
      {check.warnings.map((warning) => (
        <p
          key={warning.kind}
          id={selectorId(id, "warning", warning.kind.toLowerCase())}
        >
          {opticalStartWarningMessage(warning, t, (at) =>
            formatUiDateTime(at, dateTimeFormat),
          )}
        </p>
      ))}
    </div>
  );
}

/** What was answered for an import, and changing it while that is possible. */
export function OpticalAnswersSummary({
  id,
  answers,
  copyMode,
  onChange,
}: {
  id: string;
  answers: OpticalImportAnswers;
  /** What the import's read copies. */
  copyMode: OpticalCopyMode;
  /** Absent once the answers can no longer change. */
  onChange?: () => void;
}) {
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const asksUnvouched = opticalAsksUnvouched(copyMode);
  const accepted = !answers.acceptUnvouched
    ? t("optical.answers.unvouchedHeld")
    : answers.acceptedBy !== null && answers.acceptedAt !== null
      ? t("optical.answers.unvouchedUsedBy", {
          name: answers.acceptedBy,
          time: formatUiDateTime(answers.acceptedAt, dateTimeFormat),
        })
      : t("optical.answers.unvouchedUsed");
  return (
    <section
      id={id}
      className={cn(
        PANEL_INSET_CLASS,
        "flex flex-wrap items-start justify-between gap-2 p-3 text-sm",
      )}
    >
      <div className="min-w-0 flex-1 space-y-1">
        <h3 className="font-semibold text-[var(--scry-ink2)]">
          {t("optical.answers.given")}
        </h3>
        {asksUnvouched ? (
          <p
            id={selectorId(id, "unvouched")}
            className="text-xs text-muted-foreground"
          >
            {accepted}
          </p>
        ) : null}
        {!asksUnvouched && answers.existingFiles === null ? (
          <p
            id={selectorId(id, "none")}
            className="text-xs text-muted-foreground"
          >
            {t("optical.answers.nothingAsked")}
          </p>
        ) : null}
        {answers.existingFiles !== null ? (
          <p
            id={selectorId(id, "existing")}
            className="text-xs text-muted-foreground"
          >
            {answers.existingFiles === "REPLACE"
              ? t("optical.answers.existingReplaced")
              : t("optical.answers.existingKept")}
          </p>
        ) : null}
      </div>
      {onChange ? (
        <Button
          id={selectorId(id, "change")}
          type="button"
          variant="outline"
          size="sm"
          onClick={onChange}
        >
          {t("optical.mapping.change")}
        </Button>
      ) : null}
    </section>
  );
}

/** Saving or leaving a change of the answers of an import under way. */
export function OpticalAnswersActions({
  id,
  saving,
  onSave,
  onDiscard,
}: {
  id: string;
  saving: boolean;
  onSave: () => void;
  onDiscard: () => void;
}) {
  const t = useTranslate();
  return (
    <div className="flex justify-end gap-2">
      <Button
        id={selectorId(id, "discard")}
        type="button"
        variant="outline"
        size="sm"
        disabled={saving}
        onClick={onDiscard}
      >
        {t("label.cancel")}
      </Button>
      <Button
        id={selectorId(id, "save")}
        type="button"
        variant="primary"
        size="sm"
        disabled={saving}
        onClick={onSave}
      >
        {t("optical.answers.save")}
      </Button>
    </div>
  );
}
