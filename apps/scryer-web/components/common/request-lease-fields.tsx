import { InfoHelp } from "@/components/common/info-help";
import {
  Input,
  integerInputProps,
  sanitizeDigits,
} from "@/components/ui/input";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { useTranslate } from "@/lib/context/translate-context";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  clampRequestLeaseDays,
  REQUEST_LEASE_DAY_CHOICES,
  REQUEST_LEASE_DAYS_MAX,
  REQUEST_LEASE_DAYS_MIN,
  type RequestLeaseChoice,
  type RequestLeaseDraft,
} from "@/lib/utils/request-rule-sets";

/** How long a requester wants a title kept: forever, or a number of days. */
export function RequestLeaseFields({
  idPrefix,
  value,
  onChange,
  disabled,
}: {
  idPrefix: string;
  value: RequestLeaseDraft;
  onChange: (value: RequestLeaseDraft) => void;
  disabled?: boolean;
}) {
  const t = useTranslate();
  const leaseId = selectorId(idPrefix, "lease");
  const optionId = (choice: string) =>
    selectorId(idPrefix, "lease-option", choice);

  return (
    <>
      <div className="space-y-1">
        <span className="flex items-center gap-1 text-xs font-medium text-card-foreground">
          <label htmlFor={leaseId}>{t("search.keepFor")}</label>
          <InfoHelp
            text={t("search.keepForHelp")}
            ariaLabel={t("search.keepFor")}
          />
        </span>
        <Select
          value={value.choice}
          onValueChange={(choice) =>
            onChange({ ...value, choice: choice as RequestLeaseChoice })
          }
          disabled={disabled}
        >
          <SelectTrigger id={leaseId} className="h-12 w-full">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem id={optionId("forever")} value="forever">
              {t("search.keepForForever")}
            </SelectItem>
            {REQUEST_LEASE_DAY_CHOICES.map((days) => (
              <SelectItem
                id={optionId(String(days))}
                key={days}
                value={String(days)}
              >
                {t("search.keepForDays", { count: days })}
              </SelectItem>
            ))}
            <SelectItem id={optionId("custom")} value="custom">
              {t("search.keepForCustom")}
            </SelectItem>
          </SelectContent>
        </Select>
      </div>

      {value.choice === "custom" ? (
        <label className="space-y-1">
          <span className="block text-xs font-medium text-card-foreground">
            {t("search.keepForCustomLabel")}
          </span>
          <Input
            id={selectorId(idPrefix, "lease-days")}
            {...integerInputProps}
            min={REQUEST_LEASE_DAYS_MIN}
            max={REQUEST_LEASE_DAYS_MAX}
            className="h-12"
            value={value.customDays}
            disabled={disabled}
            onChange={(event) =>
              onChange({
                ...value,
                customDays: Number(sanitizeDigits(event.target.value)) || 0,
              })
            }
            onBlur={() =>
              onChange({
                ...value,
                customDays: clampRequestLeaseDays(value.customDays),
              })
            }
          />
        </label>
      ) : null}
    </>
  );
}
