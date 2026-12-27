import type { ReactNode } from "react";
import { ActivityProgressBar } from "@/components/views/activity-progress-bar";
import {
  STATUS_TONE_CLASS,
  TranscodeSectionCard,
} from "@/components/views/settings/transcoding/transcode-section-card";
import { useTranslate } from "@/lib/context/translate-context";
import type { OpticalDrive } from "@/lib/graphql/optical";
import { cn } from "@/lib/utils";
import { getProgressBarColor } from "@/lib/utils/activity-utils";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  OPTICAL_DISC_FORMAT_KEYS,
  OPTICAL_DISC_KIND_KEYS,
  OPTICAL_DRIVE_STATE_KEYS,
  opticalDiscNoteKey,
  opticalDriveTone,
} from "@/lib/utils/optical-drives";
import type { OpticalReaderKind } from "@/lib/utils/optical-import-status";

/** One reader on a worker: ready, or what it is missing. */
export type OpticalReaderStatus = {
  kind: OpticalReaderKind;
  missing: "EXECUTABLE" | "KEYS" | "REGISTRATION" | null;
};

/** A read in flight on a drive. */
export type OpticalDriveRead = {
  /** 0 to 1, or null while the disc's size is unknown. */
  fraction: number | null;
  label: string;
};

const READER_NAME_KEYS: Record<OpticalReaderKind, string> = {
  FREE_MKV: "optical.reader.freemkv",
  MAKE_MKV: "optical.reader.makemkv",
};

const READER_MISSING_KEYS = {
  EXECUTABLE: "optical.reader.missingExecutable",
  KEYS: "optical.reader.missingKeys",
  REGISTRATION: "optical.reader.missingRegistration",
} as const;

/** The readers of a worker in one line: each ready, or what it lacks. */
export function OpticalReaderLine({
  readers,
}: {
  readers: readonly OpticalReaderStatus[];
}) {
  const t = useTranslate();
  if (readers.length === 0) return null;
  return (
    <p className="flex flex-wrap gap-x-3 gap-y-0.5 text-xs">
      {readers.map((reader) => {
        const name = t(READER_NAME_KEYS[reader.kind]);
        return (
          <span
            key={reader.kind}
            className={
              reader.missing ? STATUS_TONE_CLASS.warn : STATUS_TONE_CLASS.ok
            }
          >
            {reader.missing
              ? t(READER_MISSING_KEYS[reader.missing], { reader: name })
              : t("optical.reader.ready", { reader: name })}
          </span>
        );
      })}
    </p>
  );
}

/**
 * One drive: its label, state and formats, the read running on it, and the
 * actions that apply, which the caller supplies.
 */
export function OpticalDriveRow({
  id,
  drive,
  index,
  workerName,
  read,
  actions,
}: {
  id: string;
  /** The disc's kind and import are left out where only drives are listed. */
  drive: Pick<OpticalDrive, "label" | "state" | "formats"> &
    Partial<Pick<OpticalDrive, "discKind" | "finishedImportId">>;
  /** The drive's place on its worker, for a drive without a label. */
  index: number;
  /** The drive's worker, where the drives are not grouped by it. */
  workerName?: string;
  read?: OpticalDriveRead | null;
  actions?: ReactNode;
}) {
  const t = useTranslate();
  const tone = opticalDriveTone(drive.state);
  const kindKey = drive.discKind
    ? OPTICAL_DISC_KIND_KEYS[drive.discKind]
    : null;
  const noteKey = opticalDiscNoteKey({
    state: drive.state,
    discKind: drive.discKind ?? null,
    finishedImportId: drive.finishedImportId ?? null,
  });
  // The disc's own kind, else what the drive says it may be.
  const formats = kindKey
    ? t(kindKey)
    : noteKey
      ? ""
      : drive.formats
          .filter((format) => format !== "UNKNOWN")
          .map((format) => t(OPTICAL_DISC_FORMAT_KEYS[format]))
          .join(", ");
  return (
    <li
      id={id}
      data-state={drive.state}
      className="flex flex-wrap items-center justify-between gap-3 px-4 py-3"
    >
      <div className="min-w-0 flex-1 space-y-1">
        <div className="font-medium text-[var(--scry-ink2)]">
          {drive.label ?? t("optical.driveNumber", { number: index + 1 })}
        </div>
        <div className="flex flex-wrap gap-x-2 text-xs">
          <span
            className={cn(
              noteKey
                ? STATUS_TONE_CLASS.muted
                : tone
                  ? STATUS_TONE_CLASS[tone]
                  : null,
            )}
          >
            {t(noteKey ?? OPTICAL_DRIVE_STATE_KEYS[drive.state])}
          </span>
          {formats ? (
            <span className="text-muted-foreground">{formats}</span>
          ) : null}
          {workerName ? (
            <span className="text-muted-foreground">{workerName}</span>
          ) : null}
        </div>
        {read ? (
          <div id={selectorId(id, "read")} className="max-w-md">
            <ActivityProgressBar
              percent={Math.round((read.fraction ?? 0) * 100)}
              remainingLabel={read.label}
              colorClass={getProgressBarColor("DOWNLOADING")}
              compact
              indeterminate={read.fraction === null}
            />
          </div>
        ) : null}
      </div>
      {actions ? (
        <div className="flex flex-wrap items-center gap-2">{actions}</div>
      ) : null}
    </li>
  );
}

/** A worker's drives, under the worker's name and its readers. */
export function OpticalWorkerGroup({
  id,
  workerName,
  readers,
  children,
}: {
  id: string;
  workerName: string;
  readers?: readonly OpticalReaderStatus[];
  children: ReactNode;
}) {
  return (
    <TranscodeSectionCard id={id} title={workerName}>
      {readers && readers.length > 0 ? (
        <div className="border-b border-[var(--scry-border3)] px-4 py-2">
          <OpticalReaderLine readers={readers} />
        </div>
      ) : null}
      <ul className="divide-y divide-[var(--scry-border3)]">{children}</ul>
    </TranscodeSectionCard>
  );
}
