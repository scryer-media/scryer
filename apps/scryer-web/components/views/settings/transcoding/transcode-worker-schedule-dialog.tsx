import { useState } from "react";
import { useClient } from "urql";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import {
  SECTION_FRAME_CLASS,
  STATUS_TONE_CLASS,
} from "@/components/views/settings/transcoding/transcode-section-card";
import { TranscodeWindowsEditor } from "@/components/views/settings/transcoding/transcode-windows-editor";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import {
  setTranscodeWorkerScheduleMutation,
  type TranscodeWindow,
  type TranscodeWorkerSchedule,
  type TranscodeWorkerScheduleMode,
} from "@/lib/graphql/transcoding";
import { cn } from "@/lib/utils";
import { formatUiDateTime } from "@/lib/utils/date-format";
import { selectorId } from "@/lib/utils/dom-ids";
import { transcodeErrorMessage } from "@/lib/utils/transcode-error-message";
import {
  shownScheduleRefusal,
  type ScheduleRefusal,
} from "@/lib/utils/transcode-schedule-refusal";

const MODES: ReadonlyArray<{ mode: TranscodeWorkerScheduleMode; key: string }> =
  [
    {
      mode: "FOLLOW_INSTANCE",
      key: "transcoding.workerSchedule.followInstance",
    },
    { mode: "OWN_WINDOWS", key: "transcoding.workerSchedule.ownWindows" },
    { mode: "ALWAYS", key: "transcoding.workerSchedule.always" },
  ];

/** Says that a worker is outside its schedule now; nothing while it is not. */
export function TranscodeWorkerScheduleStatus({
  id,
  schedule,
}: {
  id: string;
  schedule: TranscodeWorkerSchedule;
}) {
  const t = useTranslate();
  const dateTimeFormat = useUiDateTimeFormat();
  if (schedule.blockedBy !== "OUTSIDE_WINDOW") return null;
  return (
    <div
      id={id}
      data-code={schedule.blockedBy}
      className={cn("text-xs", STATUS_TONE_CLASS.warn)}
    >
      {schedule.changesAt
        ? t("transcoding.workerSchedule.outsideUntil", {
            time: formatUiDateTime(schedule.changesAt, dateTimeFormat),
          })
        : t("transcoding.workerSchedule.outside")}
    </div>
  );
}

/**
 * When one worker may run jobs: on the instance schedule, in its own weekly
 * windows, or at any time.
 */
export function TranscodeWorkerScheduleDialog({
  workerName,
  schedule,
  canManage,
  onSaved,
  onClose,
}: {
  workerName: string;
  schedule: TranscodeWorkerSchedule;
  canManage: boolean;
  onSaved: (schedule: TranscodeWorkerSchedule) => void;
  onClose: () => void;
}) {
  const t = useTranslate();
  const client = useClient();
  const [mode, setMode] = useState(schedule.mode);
  const [windows, setWindows] = useState<TranscodeWindow[]>(schedule.windows);
  const [busy, setBusy] = useState(false);
  const [refusal, setRefusal] = useState<ScheduleRefusal | null>(null);
  const error = shownScheduleRefusal(refusal, { mode, windows });
  const idPrefix = selectorId(
    "settings-transcoding-schedule",
    schedule.workerId,
  );
  const title = t("transcoding.workerSchedule.title", { name: workerName });

  const save = async () => {
    setBusy(true);
    setRefusal(null);
    try {
      const { data, error: saveError } = await client
        .mutation<{ setTranscodeWorkerSchedule?: TranscodeWorkerSchedule }>(
          setTranscodeWorkerScheduleMutation,
          {
            workerId: schedule.workerId,
            schedule: {
              mode,
              windows:
                mode === "OWN_WINDOWS"
                  ? windows.map(({ days, startLocal, endLocal }) => ({
                      days,
                      startLocal,
                      endLocal,
                    }))
                  : null,
            },
          },
        )
        .toPromise();
      if (saveError) throw saveError;
      if (data?.setTranscodeWorkerSchedule) {
        onSaved(data.setTranscodeWorkerSchedule);
      }
      onClose();
    } catch (failure) {
      setRefusal({
        mode,
        windows,
        message: transcodeErrorMessage(failure, t, t("status.failedToUpdate")),
      });
    } finally {
      setBusy(false);
    }
  };

  const disabled = !canManage || busy;

  return (
    <Dialog
      open
      onOpenChange={(open) => {
        if (!open && !busy) onClose();
      }}
    >
      <DialogContent id={idPrefix} className="sm:max-w-[760px]">
        <DialogHeader>
          <DialogTitle>{title}</DialogTitle>
          <DialogDescription>
            {t("transcoding.workerSchedule.help")}
          </DialogDescription>
        </DialogHeader>
        <form
          className="space-y-4"
          onSubmit={(event) => {
            event.preventDefault();
            void save();
          }}
        >
          <fieldset className={SECTION_FRAME_CLASS} disabled={disabled}>
            <legend className="sr-only">{title}</legend>
            {MODES.map((choice, index) => (
              <label
                key={choice.mode}
                className={cn(
                  "flex min-h-12 items-center gap-3 px-4 py-3 text-sm",
                  index > 0 && "border-t border-[var(--scry-border3)]",
                )}
              >
                <input
                  id={selectorId(idPrefix, "mode", choice.mode)}
                  type="radio"
                  name={selectorId(idPrefix, "mode")}
                  checked={mode === choice.mode}
                  onChange={() => setMode(choice.mode)}
                />
                {t(choice.key)}
              </label>
            ))}
          </fieldset>

          {mode === "OWN_WINDOWS" ? (
            <div className={SECTION_FRAME_CLASS}>
              <TranscodeWindowsEditor
                idPrefix={idPrefix}
                windows={windows}
                onChange={setWindows}
                disabled={disabled}
                emptyText={t("transcoding.workerSchedule.noWindows")}
              />
            </div>
          ) : null}

          {error ? (
            <p
              id={selectorId(idPrefix, "error")}
              role="alert"
              className={cn("text-sm", STATUS_TONE_CLASS.bad)}
            >
              {error}
            </p>
          ) : null}

          <DialogFooter>
            <Button
              type="button"
              variant="ghost"
              disabled={busy}
              onClick={onClose}
            >
              {t("label.cancel")}
            </Button>
            <Button
              id={selectorId(idPrefix, "save")}
              type="submit"
              disabled={disabled}
            >
              {busy ? t("label.saving") : t("label.save")}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
