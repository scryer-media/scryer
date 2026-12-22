import { Disc3, Film, Tv } from "lucide-react";
import { ManualDiscFolderSelectionControl } from "@/components/dialogs/manual-disc-selection";
import { useTranslate } from "@/lib/context/translate-context";
import type {
  ManualDiscFolder,
  ManualDiscSelection,
} from "@/lib/utils/manual-import-video-facts";
import {
  type OpticalImportPresentation,
  type OpticalReadProgress,
  opticalAttentionMessage,
} from "@/lib/utils/optical-import-status";
import {
  OpticalReadProgressBar,
  OpticalStatusChip,
} from "@/components/views/optical/optical-import-row";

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
      className="flex items-center gap-3 rounded-md border border-[var(--scry-border2)] bg-[var(--scry-inset)] p-3"
    >
      {posterUrl ? (
        <img
          src={posterUrl}
          alt=""
          className="h-16 w-11 shrink-0 rounded-sm object-cover"
        />
      ) : (
        <div className="flex h-16 w-11 shrink-0 items-center justify-center rounded-sm bg-muted text-muted-foreground">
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
 * Where the read stands, above the title list: the operator can choose while
 * the disc is still read, and the import starts once both are done.
 */
export function OpticalReadBanner({
  id,
  presentation,
  progress,
  needsTitle = false,
  message = null,
}: {
  id: string;
  presentation: OpticalImportPresentation;
  progress: OpticalReadProgress | null;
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
      className="space-y-2 rounded-md border border-[var(--scry-info-border)] bg-[var(--scry-info-bg)] p-3 text-sm"
    >
      <div className="flex flex-wrap items-center gap-2">
        <Disc3
          className="h-4 w-4 text-[var(--scry-info-text)]"
          aria-hidden="true"
        />
        <OpticalStatusChip presentation={presentation} />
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
      {attention ? (
        <p className="text-xs text-[var(--scry-warning-text)]">{attention}</p>
      ) : null}
    </section>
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
