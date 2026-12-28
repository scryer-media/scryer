import { Disc3, Film, Tv } from "lucide-react";
import { ManualDiscFolderSelectionControl } from "@/components/dialogs/manual-disc-selection";
import { Button } from "@/components/ui/button";
import { useTranslate } from "@/lib/context/translate-context";
import type {
  OpticalImportProgressState,
  OpticalTitleNotOffered,
} from "@/lib/graphql/optical";
import { cn } from "@/lib/utils";
import { selectorId } from "@/lib/utils/dom-ids";
import { PANEL_INSET_CLASS } from "@/lib/utils/panel-styles";
import type {
  ManualDiscFolder,
  ManualDiscSelection,
} from "@/lib/utils/manual-import-video-facts";
import {
  type OpticalImportPresentation,
  type OpticalReadProgress,
  type OpticalStatusTone,
  opticalAttentionMessage,
} from "@/lib/utils/optical-import-status";
import {
  OpticalImportChips,
  OpticalReadProgressBar,
} from "@/components/views/optical/optical-import-row";

/** The banner's surface, which follows where the import stands. */
const BANNER_TONE_CLASS: Record<OpticalStatusTone, string> = {
  info: "border-[var(--scry-info-border)] bg-[var(--scry-info-bg)]",
  warning: "border-[var(--scry-warning-border)] bg-[var(--scry-warning-bg)]",
  success: "border-[var(--scry-success-border)] bg-[var(--scry-success-bg)]",
  danger: "border-[var(--scry-danger-border)] bg-[var(--scry-danger-bg)]",
  accent: "border-[var(--scry-line2)] bg-[var(--scry-card2)]",
  neutral: "border-[var(--scry-line2)] bg-[var(--scry-card2)]",
};

/** The library title a disc is read for, at the head of the import. */
export function OpticalTargetSummary({
  id,
  title,
  year,
  posterUrl,
  qualityProfile,
  episodic = false,
  onChange,
}: {
  id: string;
  title: string;
  year: number | null;
  posterUrl: string | null;
  qualityProfile: string | null;
  /** A series or anime title, whose placeholder is not a film. */
  episodic?: boolean;
  /** Another title may still be chosen. */
  onChange?: () => void;
}) {
  const Placeholder = episodic ? Tv : Film;
  const t = useTranslate();
  return (
    <section
      id={id}
      className={cn(PANEL_INSET_CLASS, "flex items-center gap-3 p-3")}
    >
      {posterUrl ? (
        <img
          src={posterUrl}
          alt=""
          className="h-14 w-[2.375rem] shrink-0 rounded-sm object-cover"
        />
      ) : (
        <div className="flex h-14 w-[2.375rem] shrink-0 items-center justify-center rounded-sm bg-muted text-muted-foreground">
          <Placeholder className="h-5 w-5" aria-hidden="true" />
        </div>
      )}
      <div className="min-w-0 space-y-0.5">
        <div className="text-xs text-muted-foreground">
          {t("optical.film.target")}
        </div>
        <div className="truncate font-medium text-[var(--scry-ink2)]">
          {year ? `${title} (${year})` : title}
        </div>
        {qualityProfile ? (
          <div className="text-xs text-muted-foreground">
            {t("optical.film.qualityProfile", { profile: qualityProfile })}
          </div>
        ) : null}
      </div>
      {onChange ? (
        <Button
          id={selectorId(id, "change")}
          type="button"
          variant="outline"
          size="sm"
          className="ml-auto shrink-0"
          onClick={onChange}
        >
          {t("optical.mapping.change")}
        </Button>
      ) : null}
    </section>
  );
}

/**
 * Where the import stands, above the title list: as a whole, its read with
 * its attempts, and its chosen titles by stage.
 */
export function OpticalReadBanner({
  id,
  presentation,
  overall,
  progress,
  lines = [],
}: {
  id: string;
  presentation: OpticalImportPresentation;
  overall: OpticalImportProgressState;
  progress: OpticalReadProgress | null;
  /** What to say of the read's attempts and the titles, a line each. */
  lines?: readonly string[];
}) {
  const t = useTranslate();
  const attention = opticalAttentionMessage(presentation.attentionCode, t);
  return (
    <section
      id={id}
      aria-live="polite"
      className={cn(
        "flex flex-col justify-center gap-2 rounded-[12px] border p-3 text-sm",
        BANNER_TONE_CLASS[presentation.tone],
      )}
    >
      <div className="flex flex-wrap items-center gap-2">
        <Disc3 className="h-4 w-4 text-muted-foreground" aria-hidden="true" />
        <OpticalImportChips overall={overall} presentation={presentation} />
      </div>
      {progress ? <OpticalReadProgressBar progress={progress} /> : null}
      <OpticalStandingLines id={selectorId(id, "standing")} lines={lines} />
      {attention ? (
        <p className="text-xs text-[var(--scry-warning-text)]">{attention}</p>
      ) : null}
    </section>
  );
}

/** What there is to say of an import's read and its titles, a line each. */
export function OpticalStandingLines({
  id,
  lines,
}: {
  id: string;
  lines: readonly string[];
}) {
  if (lines.length === 0) return null;
  return (
    <div id={id} className="text-xs text-muted-foreground">
      {lines.map((line) => (
        <p key={line}>{line}</p>
      ))}
    </div>
  );
}

/** The disc's titles to pick the film from, as a folder import lists them. */
export function OpticalFilmTitleList({
  id,
  folder,
  withheld,
  value,
  onChange,
}: {
  id: string;
  folder: ManualDiscFolder;
  /** The titles Scryer does not offer: the list says why, no more. */
  withheld?: readonly OpticalTitleNotOffered[];
  value: ManualDiscSelection | null;
  onChange: (value: ManualDiscSelection | null) => void;
}) {
  const t = useTranslate();
  return (
    <section id={id}>
      <ManualDiscFolderSelectionControl
        folder={folder}
        withheld={withheld}
        withheldId={selectorId(id, "withheld")}
        value={value}
        onChange={onChange}
        intro={t("optical.film.chooseTitle")}
      />
    </section>
  );
}
