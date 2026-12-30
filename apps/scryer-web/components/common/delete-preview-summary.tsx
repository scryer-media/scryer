import { useId, type ReactNode } from "react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { LinkedFilmDeleteChoice } from "@/components/common/linked-film-delete-choice";
import { useTranslate } from "@/lib/context/translate-context";
import {
  mediaFileDisposalChoices,
  type DeletePreview,
  type LinkedFilmChoice,
} from "@/lib/types/delete-preview";

type DeletePreviewSummaryProps = {
  preview: DeletePreview | null;
  loading: boolean;
  error: string | null;
  /** The condition a refused preview names. */
  errorReason?: string | null;
  /**
   * Offered when the title's folder is unknown: the title can still leave the
   * catalog with its files left where they are.
   */
  onRemoveFromCatalogOnly?: () => void;
  typedConfirmation: string;
  onTypedConfirmationChange: (value: string) => void;
  typedConfirmationPromptId?: string;
  typedConfirmationInputId?: string;
  /** Shown when the preview's film file is shared with another title. */
  linkedFilm?: {
    target: "file" | "title";
    choice: LinkedFilmChoice | null;
    onChoiceChange: (choice: LinkedFilmChoice) => void;
  };
};

/** The server cannot tell which folder is the title's. */
const TITLE_FOLDER_UNKNOWN = "title_folder_unknown";

export function DeletePreviewSummary({
  preview,
  loading,
  error,
  errorReason,
  onRemoveFromCatalogOnly,
  typedConfirmation,
  onTypedConfirmationChange,
  typedConfirmationPromptId,
  typedConfirmationInputId,
  linkedFilm,
}: DeletePreviewSummaryProps) {
  const t = useTranslate();
  const defaultPromptId = useId();
  const promptId = typedConfirmationPromptId ?? defaultPromptId;

  if (loading) {
    return (
      <p className="rounded border border-border bg-muted/40 px-3 py-2 text-xs text-muted-foreground">
        {t("deletePreview.counting")}
      </p>
    );
  }

  if (
    error &&
    errorReason === TITLE_FOLDER_UNKNOWN &&
    onRemoveFromCatalogOnly
  ) {
    return (
      <div className="space-y-2 rounded border border-border bg-muted/40 px-3 py-2">
        <p className="text-xs font-medium text-foreground">
          {t("deletePreview.folderUnknown")}
        </p>
        <p className="text-xs text-muted-foreground">{error}</p>
        <Button
          type="button"
          size="sm"
          variant="secondary"
          onClick={onRemoveFromCatalogOnly}
        >
          {t("deletePreview.removeFromCatalogOnly")}
        </Button>
      </div>
    );
  }

  if (error) {
    return (
      <div className="space-y-2 rounded border border-destructive/40 bg-destructive/10 px-3 py-2">
        <p className="text-xs font-medium text-destructive">
          {t("deletePreview.error")}
        </p>
        <p className="text-xs text-destructive/80">{error}</p>
      </div>
    );
  }

  if (!preview) {
    return null;
  }

  const mediaFiles = preview.mediaFiles;
  // With a recycle on offer the two choices remove different files, so each is
  // shown apart.
  const recycled =
    mediaFileDisposalChoices(preview).primary === "RECYCLE" ? mediaFiles : null;

  return (
    <div className="space-y-3 rounded border border-border bg-muted/20 p-3">
      {recycled ? (
        <section className="space-y-2">
          <PreviewChoiceHeading>{t("label.delete")}</PreviewChoiceHeading>
          <p className="text-xs text-foreground">
            {t("deletePreview.movedToRecycleBin", {
              count: recycled.recycledCount,
            })}
          </p>
          <SamplePaths paths={recycled.recycledSamplePaths} />
        </section>
      ) : null}
      <section
        className={
          recycled ? "space-y-2 border-t border-border pt-3" : "space-y-3"
        }
      >
        {recycled ? (
          <PreviewChoiceHeading>
            {t("mediaFile.deletePermanently")}
          </PreviewChoiceHeading>
        ) : null}
        <div className="grid grid-cols-2 gap-2 text-xs sm:grid-cols-3">
          <PreviewCount
            label={t("deletePreview.files")}
            value={preview.totalFileCount}
          />
          <PreviewCount
            label={t("deletePreview.media")}
            value={preview.mediaCount}
          />
          <PreviewCount
            label={t("deletePreview.subtitles")}
            value={preview.subtitleCount}
          />
          <PreviewCount
            label={t("deletePreview.images")}
            value={preview.imageCount}
          />
          <PreviewCount
            label={t("deletePreview.other")}
            value={preview.otherCount}
          />
          <PreviewCount
            label={t("deletePreview.folders")}
            value={preview.directoryCount}
          />
        </div>
        <SamplePaths paths={preview.samplePaths} />
      </section>
      {mediaFiles && mediaFiles.missingCount > 0 ? (
        <p className="text-xs text-foreground">
          {t("deletePreview.missingOnDisk", {
            count: mediaFiles.missingCount,
          })}
        </p>
      ) : null}
      {linkedFilm && preview.linkedFilm ? (
        <LinkedFilmDeleteChoice
          linked={preview.linkedFilm}
          target={linkedFilm.target}
          choice={linkedFilm.choice}
          onChoiceChange={linkedFilm.onChoiceChange}
        />
      ) : null}
      {preview.requiresTypedConfirmation ? (
        <div className="space-y-2">
          <p id={promptId} className="text-xs font-medium text-foreground">
            {preview.typedConfirmationPrompt ??
              t("deletePreview.confirmPrompt")}
          </p>
          <Input
            id={typedConfirmationInputId}
            aria-labelledby={promptId}
            value={typedConfirmation}
            onChange={(event) => onTypedConfirmationChange(event.target.value)}
            placeholder="DELETE"
            autoCapitalize="characters"
            autoCorrect="off"
            spellCheck={false}
          />
        </div>
      ) : null}
    </div>
  );
}

function PreviewChoiceHeading({ children }: { children: ReactNode }) {
  return <p className="text-xs font-semibold text-foreground">{children}</p>;
}

function SamplePaths({ paths }: { paths: string[] }) {
  const t = useTranslate();
  if (paths.length === 0) return null;
  return (
    <div className="space-y-1">
      <p className="text-[11px] font-medium uppercase tracking-wide text-muted-foreground">
        {t("deletePreview.samplePaths")}
      </p>
      <div className="space-y-1">
        {paths.map((path) => (
          <p
            key={path}
            className="break-all font-[family-name:var(--font-code)] text-[11px] text-muted-foreground"
          >
            {path}
          </p>
        ))}
      </div>
    </div>
  );
}

function PreviewCount({ label, value }: { label: string; value: number }) {
  return (
    <div className="rounded border border-border bg-background/80 px-2 py-1.5">
      <p className="text-[11px] uppercase tracking-wide text-muted-foreground">
        {label}
      </p>
      <p className="text-sm font-semibold">{value}</p>
    </div>
  );
}
