import { FileKey, Plus, Trash2 } from "lucide-react";
import { useRef, useState } from "react";
import { SettingsToggleSwitch } from "@/components/common/settings-toggle-switch";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  OpticalReaderLine,
  type OpticalReaderStatus,
} from "@/components/views/optical/optical-drive-row";
import {
  STATUS_TONE_CLASS,
  TranscodeSectionCard,
} from "@/components/views/settings/transcoding/transcode-section-card";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import { formatByteCount } from "@/lib/utils/byte-size";
import { formatUiDate } from "@/lib/utils/date-format";
import { cn } from "@/lib/utils";
import {
  OPTICAL_KEY_FILE_MAX_COUNT,
  opticalKeyFileRefusal,
} from "@/lib/utils/optical-key-files";
import { opticalReasonMessage } from "@/lib/utils/optical-error-message";
import { selectorId } from "@/lib/utils/dom-ids";

/** A key file the operator added for every worker that reads discs. */
export type OpticalKeyFile = {
  id: string;
  name: string;
  sizeBytes: number;
  addedAt: string;
  /** Workers that read discs and hold this file now. */
  heldBy: number;
  /** Workers that read discs. */
  workerCount: number;
};

/**
 * Settings → Transcoding → Optical discs → Your key files. Optional files
 * sent to every worker that reads discs, on top of any a worker has already.
 */
export function OpticalKeyFilesSection({
  id = "optical-key-files",
  files,
  busy = false,
  canManage,
  onAdd,
  onRemove,
}: {
  id?: string;
  files: readonly OpticalKeyFile[];
  busy?: boolean;
  canManage: boolean;
  onAdd: (file: File) => void;
  onRemove: (file: OpticalKeyFile) => void;
}) {
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const input = useRef<HTMLInputElement>(null);
  // A file the server would refuse is never sent; why stays shown here.
  const [refused, setRefused] = useState<string | null>(null);
  const full = files.length >= OPTICAL_KEY_FILE_MAX_COUNT;
  const notice =
    refused ??
    (canManage && full
      ? opticalReasonMessage("OPTICAL_KEY_FILE_LIMIT", t)
      : null);
  return (
    <TranscodeSectionCard
      id={id}
      title={t("optical.keyFiles.title")}
      help={t("optical.keyFiles.help")}
      aside={
        canManage ? (
          <>
            <input
              id={selectorId(id, "input")}
              ref={input}
              type="file"
              className="hidden"
              onChange={(event) => {
                const file = event.target.files?.[0];
                event.target.value = "";
                if (!file) return;
                const reason = opticalKeyFileRefusal(file, files.length);
                setRefused(reason && opticalReasonMessage(reason, t));
                if (!reason) onAdd(file);
              }}
            />
            <Button
              id={selectorId(id, "add")}
              type="button"
              variant="outline"
              size="sm"
              disabled={busy || full}
              onClick={() => input.current?.click()}
            >
              <Plus aria-hidden="true" />
              {t("optical.keyFiles.add")}
            </Button>
          </>
        ) : null
      }
    >
      <p className="px-4 pt-3 text-xs text-muted-foreground">
        {t("optical.keyFiles.never")}
      </p>
      {notice ? (
        <p
          id={selectorId(id, "refused")}
          role="alert"
          className={cn("px-4 pt-2 text-xs", STATUS_TONE_CLASS.warn)}
        >
          {notice}
        </p>
      ) : null}
      {files.length === 0 ? (
        <p
          id={selectorId(id, "empty")}
          className="px-4 py-3 text-sm text-muted-foreground"
        >
          {t("optical.keyFiles.empty")}
        </p>
      ) : (
        <ul className="divide-y divide-[var(--scry-border3)]">
          {files.map((file, index) => {
            const rowId = selectorId(id, "file", index);
            const everywhere =
              file.workerCount > 0 && file.heldBy >= file.workerCount;
            return (
              <li
                key={file.id}
                id={rowId}
                className="flex flex-wrap items-center justify-between gap-3 px-4 py-3"
              >
                <div className="flex min-w-0 items-start gap-2">
                  <FileKey
                    className="mt-0.5 h-4 w-4 shrink-0 text-muted-foreground"
                    aria-hidden="true"
                  />
                  <div className="min-w-0 space-y-0.5">
                    <div className="truncate font-medium text-[var(--scry-ink2)]">
                      {file.name}
                    </div>
                    <div className="flex flex-wrap gap-x-3 text-xs text-muted-foreground">
                      <span>{formatByteCount(file.sizeBytes)}</span>
                      <span>
                        {t("optical.keyFiles.added", {
                          date: formatUiDate(file.addedAt, dateTimeFormat),
                        })}
                      </span>
                      <span
                        className={
                          everywhere
                            ? STATUS_TONE_CLASS.ok
                            : STATUS_TONE_CLASS.warn
                        }
                      >
                        {t("optical.keyFiles.heldBy", {
                          held: file.heldBy,
                          total: file.workerCount,
                        })}
                      </span>
                    </div>
                  </div>
                </div>
                {canManage ? (
                  <Button
                    id={selectorId(rowId, "remove")}
                    type="button"
                    variant="ghost"
                    size="sm"
                    disabled={busy}
                    onClick={() => onRemove(file)}
                  >
                    <Trash2 aria-hidden="true" />
                    {t("label.remove")}
                  </Button>
                ) : null}
              </li>
            );
          })}
        </ul>
      )}
    </TranscodeSectionCard>
  );
}

/** A worker as the optical settings list it, Scryer's own among them. */
export type OpticalSettingsWorker = {
  id: string;
  name: string;
  /** Scryer's own worker: listed like any other, with a tag. */
  builtIn: boolean;
  connected: boolean;
  driveCount: number;
  readers: readonly OpticalReaderStatus[];
  /** Scryer's own switch for this worker. */
  readDiscs: boolean;
  /** False when the worker itself was started without disc reading. */
  readingAvailable: boolean;
};

/**
 * Settings → Transcoding → Optical discs → Workers: every worker with a
 * drive in one list, each with one switch for reading discs.
 */
export function OpticalWorkersSection({
  id = "optical-workers",
  workers,
  busyWorkerId = null,
  canManage,
  onReadDiscsChange,
}: {
  id?: string;
  workers: readonly OpticalSettingsWorker[];
  busyWorkerId?: string | null;
  canManage: boolean;
  onReadDiscsChange: (worker: OpticalSettingsWorker, on: boolean) => void;
}) {
  const t = useTranslate();
  return (
    <TranscodeSectionCard
      id={id}
      title={t("optical.workers.title")}
      help={t("optical.workers.help")}
    >
      {workers.length === 0 ? (
        <p
          id={selectorId(id, "empty")}
          className="px-4 py-3 text-sm text-muted-foreground"
        >
          {t("optical.workers.empty")}
        </p>
      ) : (
        <ul className="divide-y divide-[var(--scry-border3)]">
          {workers.map((worker, index) => {
            const rowId = selectorId(id, "worker", index);
            const switchId = selectorId(rowId, "read-discs");
            return (
              <li
                key={worker.id}
                id={rowId}
                className="flex flex-wrap items-start justify-between gap-3 px-4 py-3"
              >
                <div className="min-w-0 flex-1 space-y-1">
                  <div className="flex flex-wrap items-center gap-2">
                    <span className="font-medium text-[var(--scry-ink2)]">
                      {worker.name}
                    </span>
                    {worker.builtIn ? (
                      <Badge tone="neutral">
                        {t("optical.workers.builtIn")}
                      </Badge>
                    ) : null}
                  </div>
                  <div className="flex flex-wrap gap-x-3 text-xs">
                    <span
                      className={
                        worker.connected
                          ? STATUS_TONE_CLASS.ok
                          : STATUS_TONE_CLASS.muted
                      }
                    >
                      {worker.connected
                        ? t("optical.workers.connected")
                        : t("transcoding.workers.disconnected")}
                    </span>
                    <span className="text-muted-foreground">
                      {t("optical.workers.drives", {
                        count: worker.driveCount,
                      })}
                    </span>
                  </div>
                  <OpticalReaderLine readers={worker.readers} />
                  {worker.readingAvailable ? null : (
                    <p className={cn("text-xs", STATUS_TONE_CLASS.warn)}>
                      {t("optical.workers.startedWithout")}
                    </p>
                  )}
                </div>
                <div className="flex items-center gap-2">
                  <label htmlFor={switchId} className="text-sm">
                    {t("optical.workers.readDiscs")}
                  </label>
                  <SettingsToggleSwitch
                    id={switchId}
                    checked={worker.readingAvailable && worker.readDiscs}
                    disabled={
                      !canManage ||
                      !worker.readingAvailable ||
                      busyWorkerId === worker.id
                    }
                    onChange={(on) => onReadDiscsChange(worker, on)}
                  />
                </div>
              </li>
            );
          })}
        </ul>
      )}
    </TranscodeSectionCard>
  );
}
