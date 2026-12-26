import { ListVideo } from "lucide-react";
import type { ReactNode } from "react";
import { LoadingMark } from "@/components/common/loading-mark";
import { Button } from "@/components/ui/button";
import { RadioGroup, RadioGroupItem } from "@/components/ui/radio-group";
import { useTranslate } from "@/lib/context/translate-context";
import type {
  OpticalCopyMode,
  OpticalImport,
  OpticalTitleNotOffered,
} from "@/lib/graphql/optical";
import { cn } from "@/lib/utils";
import { selectorId } from "@/lib/utils/dom-ids";
import { opticalAttentionMessage } from "@/lib/utils/optical-import-status";
import { opticalRefusalMessage } from "@/lib/utils/optical-error-message";
import { discTitleName } from "@/lib/utils/optical-pieces";
import { formatDiscDuration } from "@/lib/utils/disc-review";
import { PANEL_INSET_CLASS } from "@/lib/utils/panel-styles";
import { dvdNavigationWarningKey } from "@/lib/utils/probe-warning";

const MODES: readonly {
  mode: OpticalCopyMode;
  labelKey: string;
  helpKey: string;
}[] = [
  {
    mode: "WHOLE_DISC",
    labelKey: "optical.copy.wholeDisc",
    helpKey: "optical.copy.wholeDiscHelp",
  },
  {
    mode: "SELECTED_TITLES",
    labelKey: "optical.copy.selectedTitles",
    helpKey: "optical.copy.selectedTitlesHelp",
  },
];

/** What to copy from a disc: the whole of it, or only chosen titles. */
export function OpticalCopyModeChoice({
  id,
  value,
  disabled,
  help,
  onChange,
}: {
  id: string;
  value: OpticalCopyMode;
  disabled: boolean;
  help?: ReactNode;
  onChange: (mode: OpticalCopyMode) => void;
}) {
  const t = useTranslate();
  return (
    <fieldset className="space-y-2 text-sm">
      <legend className="mb-1 font-medium text-[var(--scry-ink2)]">
        {t("optical.copy.heading")}
      </legend>
      {help ? <p className="text-xs text-muted-foreground">{help}</p> : null}
      <RadioGroup
        id={id}
        className="gap-2"
        value={value}
        disabled={disabled}
        onValueChange={(next) => {
          const chosen = MODES.find((each) => each.mode === next);
          if (chosen) onChange(chosen.mode);
        }}
      >
        {MODES.map(({ mode, labelKey, helpKey }) => {
          const optionId = selectorId(id, mode.toLowerCase());
          return (
            <div key={mode} className="flex items-start gap-2">
              <RadioGroupItem id={optionId} value={mode} className="mt-0.5" />
              <label htmlFor={optionId} className="min-w-0 space-y-0.5">
                <span className="block text-[var(--scry-ink2)]">
                  {t(labelKey)}
                </span>
                <span className="block text-xs text-muted-foreground">
                  {t(helpKey)}
                </span>
                {mode === "SELECTED_TITLES" ? (
                  <span className="block text-xs text-muted-foreground">
                    {t("optical.reader.makemkvNetwork")}
                  </span>
                ) : null}
              </label>
            </div>
          );
        })}
      </RadioGroup>
    </fieldset>
  );
}

/**
 * The step before titles are chosen for a read of their own: MakeMKV lists
 * the disc's titles, which opens the disc. Nothing once they are listed.
 */
export function OpticalTitleScanStep({
  id,
  row,
  starting,
  onScan,
}: {
  id: string;
  row: Pick<OpticalImport, "titleScan" | "titleScanCode">;
  /** The scan is being asked for. */
  starting: boolean;
  onScan: () => void;
}) {
  const t = useTranslate();
  if (row.titleScan === "READY") return null;
  if (row.titleScan === "SCANNING") {
    return (
      <p
        id={id}
        role="status"
        className="flex items-center gap-2 text-muted-foreground"
      >
        <LoadingMark className="h-4 w-4" />
        {t("optical.copy.scanning")}
      </p>
    );
  }
  const failed =
    row.titleScan === "FAILED"
      ? opticalAttentionMessage(row.titleScanCode, t)
      : null;
  return (
    <section id={id} className="space-y-2">
      {failed ? (
        <p
          id={selectorId(id, "failed")}
          role="alert"
          className="text-xs text-[var(--scry-warning-text)]"
        >
          {t("optical.copy.scanFailed", { reason: failed })}
        </p>
      ) : null}
      <p className="text-xs text-muted-foreground">
        {t("optical.copy.scanIntro")} {t("optical.reader.makemkvNetwork")}
      </p>
      <div className="flex justify-end">
        <Button
          id={selectorId(id, "start")}
          type="button"
          variant="primary"
          size="sm"
          disabled={starting}
          onClick={onScan}
        >
          {starting ? (
            <LoadingMark className="h-3.5 w-3.5" />
          ) : (
            <ListVideo aria-hidden="true" />
          )}
          {t("optical.copy.scan")}
        </Button>
      </div>
    </section>
  );
}

/** The titles MakeMKV cannot read alone, each with why. */
export function OpticalTitlesNotOffered({
  id,
  titles,
  noneOffered,
}: {
  id: string;
  titles: readonly {
    id: string;
    label: string;
    reason: OpticalTitleNotOffered["reason"];
  }[];
  /** Not one title of the disc can be read alone. */
  noneOffered: boolean;
}) {
  const t = useTranslate();
  if (titles.length === 0) return null;
  return (
    <section id={id} className={cn(PANEL_INSET_CLASS, "space-y-1 p-3 text-xs")}>
      <h3 className="font-medium text-[var(--scry-ink2)]">
        {t("optical.copy.notOffered")}
      </h3>
      <ul className="space-y-1">
        {titles.map((title, index) => (
          <li key={title.id} id={selectorId(id, "title", index)}>
            <span className="text-[var(--scry-ink2)]">{title.label}</span>
            <span className="block text-muted-foreground">
              {opticalRefusalMessage(title.reason, t)}
            </span>
          </li>
        ))}
      </ul>
      <p className="text-muted-foreground">
        {t(
          noneOffered
            ? "optical.copy.noneOffered"
            : "optical.copy.notOfferedHelp",
        )}
      </p>
    </section>
  );
}

/**
 * The titles as long as an episode that Scryer leaves out of the disc's
 * list, each with why.
 */
export function OpticalTitlesWithheld({
  id,
  titles,
}: {
  id: string;
  titles: readonly OpticalTitleNotOffered[];
}) {
  const t = useTranslate();
  if (titles.length === 0) return null;
  const headingId = selectorId(id, "heading");
  return (
    <section
      id={id}
      aria-labelledby={headingId}
      className={cn(PANEL_INSET_CLASS, "space-y-1 p-3 text-xs")}
    >
      <h3 id={headingId} className="font-medium text-[var(--scry-ink2)]">
        {t("optical.withheld.title")}
      </h3>
      <ul
        aria-labelledby={headingId}
        tabIndex={0}
        className="max-h-60 space-y-1 overflow-y-auto"
      >
        {titles.map((title, index) => {
          const duration = formatDiscDuration(title.durationSeconds);
          const causes = title.navigation.flatMap((warning) => {
            const key = dvdNavigationWarningKey(warning);
            return key ? [t(key)] : [];
          });
          return (
            <li key={title.discTitleId} id={selectorId(id, "title", index)}>
              <span className="text-[var(--scry-ink2)]">
                {discTitleName(title.discTitleId, t)}
                {duration ? ` · ${duration}` : null}
              </span>
              <span className="block text-muted-foreground">
                {causes.length > 0
                  ? causes.join(" ")
                  : opticalRefusalMessage(title.reason, t)}
              </span>
            </li>
          );
        })}
      </ul>
      <p className="text-muted-foreground">{t("optical.withheld.help")}</p>
    </section>
  );
}
