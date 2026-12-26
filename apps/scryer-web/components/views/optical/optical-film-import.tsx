import { Disc3, Film, Tv } from "lucide-react";
import { ManualDiscFolderSelectionControl } from "@/components/dialogs/manual-disc-selection";
import { useTranslate } from "@/lib/context/translate-context";
import type { OpticalImportProgressState } from "@/lib/graphql/optical";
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
}: {
  id: string;
  title: string;
  year: number | null;
  posterUrl: string | null;
  qualityProfile: string | null;
  /** A series or anime title, whose placeholder is not a film. */
  episodic?: boolean;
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
    </section>
  );
}

/**
 * Where the import stands, above the title list: as a whole, its read with
 * its attempts, and its chosen titles by stage. The operator can choose while
 * the disc is still read, and the titles go on once both are done.
 */
export function OpticalReadBanner({
  id,
  presentation,
  overall,
  progress,
  lines = [],
  needsTitle = false,
  message = null,
}: {
  id: string;
  presentation: OpticalImportPresentation;
  overall: OpticalImportProgressState;
  progress: OpticalReadProgress | null;
  /** What to say of the read's attempts and the titles, a line each. */
  lines?: readonly string[];
  /** No library title is chosen yet, so nothing can be chosen from the disc. */
  needsTitle?: boolean;
  /** What is said until the disc is read, instead of the usual sentence. */
  message?: string | null;
}) {
  const t = useTranslate();
  const attention = opticalAttentionMessage(presentation.attentionCode, t);
  const readDone =
    presentation.status === "awaitingSelection" ||
    presentation.status === "importing" ||
    presentation.status === "titleFailed" ||
    presentation.status === "titleHeld" ||
    presentation.status === "completed";
  // An import that ended offers nothing more to choose; its chip says how
  // it ended.
  const ended =
    presentation.status === "cancelled" ||
    presentation.status === "expired" ||
    presentation.status === "failed";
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
      {ended ? null : (
        <p className="text-[var(--scry-ink2)]">
          {readDone
            ? t("optical.film.readDone")
            : (message ??
              t(
                needsTitle
                  ? "optical.film.inspectingNoTitle"
                  : "optical.film.readBanner",
              ))}
        </p>
      )}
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
  value,
  onChange,
}: {
  id: string;
  folder: ManualDiscFolder;
  value: ManualDiscSelection | null;
  onChange: (value: ManualDiscSelection | null) => void;
}) {
  const t = useTranslate();
  return (
    <section id={id}>
      <ManualDiscFolderSelectionControl
        folder={folder}
        value={value}
        onChange={onChange}
        intro={t("optical.film.chooseTitle")}
      />
    </section>
  );
}
