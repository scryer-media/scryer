import { FileKey, Plus, Trash2 } from "lucide-react";
import { useRef, useState } from "react";
import { Button } from "@/components/ui/button";
import { Progress } from "@/components/ui/progress";
import {
  STATUS_TONE_CLASS,
  TranscodeSectionCard,
} from "@/components/views/settings/transcoding/transcode-section-card";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import type { OpticalKeyFileRecord } from "@/lib/graphql/optical";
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
export type OpticalKeyFile = Pick<
  OpticalKeyFileRecord,
  "id" | "state" | "name" | "sizeBytes" | "createdAt" | "heldBy"
>;

/**
 * Settings → Transcoding → Optical discs → Your key files. Optional files
 * sent to every worker that reads discs, on top of any a worker has already.
 */
export function OpticalKeyFilesSection({
  id = "optical-key-files",
  files,
  busy = false,
  uploadProgress = null,
  canManage,
  onAdd,
  onRemove,
}: {
  id?: string;
  files: readonly OpticalKeyFile[];
  busy?: boolean;
  /** How much of the key file being added has been sent, from 0 to 1. */
  uploadProgress?: number | null;
  canManage: boolean;
  onAdd: (file: File) => void;
  onRemove: (file: OpticalKeyFile) => void;
}) {
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  const input = useRef<HTMLInputElement>(null);
  // A file the server would refuse is never sent; why stays shown here.
  const [refused, setRefused] = useState<string | null>(null);
  // The limit counts the files workers are sent, not those without a record.
  const recorded = files.filter((file) => file.state === "RECORDED").length;
  const full = recorded >= OPTICAL_KEY_FILE_MAX_COUNT;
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
                const reason = opticalKeyFileRefusal(file, recorded);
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
      {uploadProgress !== null ? (
        <div id={selectorId(id, "upload")} className="space-y-1 px-4 pt-2">
          <div className="text-xs text-muted-foreground">
            {t("optical.keyFiles.uploading", {
              percent: Math.round(uploadProgress * 100),
            })}
          </div>
          <Progress
            value={uploadProgress * 100}
            aria-label={t("optical.keyFiles.add")}
          />
        </div>
      ) : null}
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
            const held = file.heldBy > 0;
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
                      {file.name ?? t("optical.keyFiles.unrecorded")}
                    </div>
                    <div className="flex flex-wrap gap-x-3 text-xs text-muted-foreground">
                      {file.sizeBytes !== null ? (
                        <span>{formatByteCount(file.sizeBytes)}</span>
                      ) : null}
                      {file.createdAt ? (
                        <span>
                          {t("optical.keyFiles.added", {
                            date: formatUiDate(file.createdAt, dateTimeFormat),
                          })}
                        </span>
                      ) : null}
                      {file.state === "RECORDED" ? (
                        <span
                          className={
                            held ? STATUS_TONE_CLASS.ok : STATUS_TONE_CLASS.warn
                          }
                        >
                          {t("optical.keyFiles.heldBy", {
                            count: file.heldBy,
                          })}
                        </span>
                      ) : null}
                    </div>
                    {file.state === "UNRECORDED" ? (
                      <p className="text-xs text-muted-foreground">
                        {t("optical.keyFiles.unrecordedHelp")}
                      </p>
                    ) : null}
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
