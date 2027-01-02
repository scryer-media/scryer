import { ActionTooltip } from "@/components/ui/tooltip";
import { formatHdrLabel } from "@/components/views/media-content/title-table-shared";
import { useTranslate } from "@/lib/context/translate-context";
import type {
  LibraryMediaFile,
  MediaFileRole,
} from "@/lib/types/library-files";
import { cn } from "@/lib/utils";
import { fileEpisodeCode } from "@/lib/utils/library-files";
import {
  formatLanguage,
  mediaFileBaseName,
  resolveAudioChannels,
  resolveAudioCodec,
  resolveResolution,
  resolveVideoCodec,
} from "@/lib/utils/media-info-format";

/** Stands in for a value the file does not have. */
export const EMPTY_VALUE = "—";

const ROLE_LABEL_KEY = {
  PRIMARY: "mediaFile.primary",
  ADDITIONAL: "mediaFile.additional",
} satisfies Record<MediaFileRole, string>;

const ROLE_TONE_CLASS = {
  PRIMARY: "bg-[var(--scry-success-bg)] text-[var(--scry-success-text)]",
  ADDITIONAL: "bg-[var(--scry-info-bg)] text-[var(--scry-info-text)]",
} satisfies Record<MediaFileRole, string>;

const PILL_CLASS =
  "inline-block max-w-full truncate rounded-[6px] px-2 py-0.5 align-middle text-xs font-medium";

export function mediaFileRoleLabelKey(role: MediaFileRole): string {
  return ROLE_LABEL_KEY[role];
}

export function libraryFileName(file: LibraryMediaFile): string {
  return mediaFileBaseName(file.filePath) ?? file.titleName;
}

export function RolePill({ role }: { role: MediaFileRole }) {
  const t = useTranslate();
  return (
    <span className={cn(PILL_CLASS, ROLE_TONE_CLASS[role])}>
      {t(ROLE_LABEL_KEY[role])}
    </span>
  );
}

export function QualityPill({ label }: { label: string | null }) {
  return label ? (
    <span
      className={cn(
        PILL_CLASS,
        "bg-[var(--scry-chip)] text-[var(--scry-muted2)]",
      )}
    >
      {label}
    </span>
  ) : (
    EMPTY_VALUE
  );
}

/** The title and year, with the file's name below and its path on hover. */
export function FileTitle({
  file,
  showPath,
}: {
  file: LibraryMediaFile;
  showPath: boolean;
}) {
  return (
    <div className="min-w-0">
      <p
        className="truncate font-medium text-[var(--scry-ink2)]"
        title={file.titleName}
      >
        {file.titleName}
        {file.titleYear === null ? null : (
          <span className="font-normal text-[var(--scry-muted)]">
            {" "}
            ({file.titleYear})
          </span>
        )}
      </p>
      <ActionTooltip
        content={showPath ? file.filePath : false}
        className="max-w-[min(40rem,90vw)] break-all"
        wrapperClassName="flex min-w-0 max-w-full"
        useProvider={false}
      >
        <span className="block min-w-0 truncate text-xs text-[var(--scry-muted3)]">
          {libraryFileName(file)}
        </span>
      </ActionTooltip>
    </div>
  );
}

export function FileEpisode({ file }: { file: LibraryMediaFile }) {
  const code = fileEpisodeCode(file);
  if (code === null && !file.episodeTitle) return EMPTY_VALUE;
  return (
    <div className="min-w-0">
      {code ? <p className="tabular-nums">{code}</p> : null}
      {file.episodeTitle ? (
        <p className="truncate text-xs text-[var(--scry-muted3)]">
          {file.episodeTitle}
        </p>
      ) : null}
    </div>
  );
}

function joined(parts: (string | null)[]): string {
  return parts.filter(Boolean).join(" · ") || EMPTY_VALUE;
}

export function fileVideoLabel(file: LibraryMediaFile): string {
  return joined([
    resolveVideoCodec(file.videoCodec),
    resolveResolution(file.videoWidth, file.videoHeight),
    file.videoHdrFormat?.trim() ? formatHdrLabel(file.videoHdrFormat) : null,
  ]);
}

export function fileAudioLabel(file: LibraryMediaFile): string {
  return joined([
    resolveAudioCodec(file.audioCodec),
    resolveAudioChannels(file.audioChannels),
  ]);
}

export function fileLanguagesLabel(file: LibraryMediaFile): string {
  return (
    [...new Set(file.audioLanguages)].map(formatLanguage).join(", ") ||
    EMPTY_VALUE
  );
}
