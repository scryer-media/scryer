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
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { useTranslate } from "@/lib/context/translate-context";
import {
  MAX_TRANSCODE_EXECUTOR_THREADS,
  setTranscodeExecutorThreadsMutation,
  type TranscodeExecutorKind,
  type TranscodeExecutorThreads,
} from "@/lib/graphql/transcoding";
import { selectorId } from "@/lib/utils/dom-ids";
import { transcodeErrorMessage } from "@/lib/utils/transcode-error-message";

/**
 * One worker's or SSH host's CPU thread setting: automatic, or a count the
 * passes it runs are given.
 */
export function TranscodeThreadsDialog({
  executorKind,
  executorId,
  executorName,
  threads,
  canManage,
  onSaved,
  onClose,
}: {
  executorKind: TranscodeExecutorKind;
  executorId: string;
  executorName: string;
  threads: TranscodeExecutorThreads;
  canManage: boolean;
  onSaved: (threads: TranscodeExecutorThreads) => void;
  onClose: () => void;
}) {
  const t = useTranslate();
  const client = useClient();
  const [automatic, setAutomatic] = useState(threads.mode === "AUTOMATIC");
  const [count, setCount] = useState(String(threads.count ?? ""));
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const idPrefix = selectorId("settings-transcoding-threads", executorId);

  const save = async () => {
    setBusy(true);
    setError(null);
    try {
      // A blank or fractional entry goes as no count, and one far out of
      // bounds just past a bound, so the server refuses each with its own
      // code rather than as a malformed request.
      const entered = Number(count.trim());
      const whole =
        count.trim() !== "" && Number.isSafeInteger(entered)
          ? Math.max(0, Math.min(entered, MAX_TRANSCODE_EXECUTOR_THREADS + 1))
          : null;
      const { data, error: saveError } = await client
        .mutation<{ setTranscodeExecutorThreads?: TranscodeExecutorThreads }>(
          setTranscodeExecutorThreadsMutation,
          {
            executorKind,
            executorId,
            threads: automatic
              ? { mode: "AUTOMATIC" }
              : { mode: "COUNT", count: whole },
          },
        )
        .toPromise();
      if (saveError) throw saveError;
      if (data?.setTranscodeExecutorThreads) {
        onSaved(data.setTranscodeExecutorThreads);
      }
      onClose();
    } catch (failure) {
      setError(transcodeErrorMessage(failure, t, t("status.failedToUpdate")));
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
      <DialogContent id={idPrefix} className="sm:max-w-[520px]">
        <DialogHeader>
          <DialogTitle>
            {t("transcoding.threads.title", { name: executorName })}
          </DialogTitle>
          <DialogDescription>{t("transcoding.threads.help")}</DialogDescription>
        </DialogHeader>
        {executorKind === "WORKER" ? (
          <p className="text-xs text-muted-foreground">
            {t("transcoding.threads.olderWorker")}
          </p>
        ) : null}
        <form
          className="space-y-3"
          onSubmit={(event) => {
            event.preventDefault();
            void save();
          }}
        >
          <fieldset className="space-y-2" disabled={disabled}>
            <label className="flex items-center gap-2 text-sm">
              <input
                id={selectorId(idPrefix, "automatic")}
                type="radio"
                name={selectorId(idPrefix, "mode")}
                checked={automatic}
                onChange={() => setAutomatic(true)}
              />
              {t("transcoding.threads.automatic")}
            </label>
            <label className="flex items-center gap-2 text-sm">
              <input
                id={selectorId(idPrefix, "count-mode")}
                type="radio"
                name={selectorId(idPrefix, "mode")}
                checked={!automatic}
                onChange={() => setAutomatic(false)}
              />
              {t("transcoding.threads.count")}
            </label>
          </fieldset>
          {!automatic ? (
            <div className="space-y-1">
              <Label htmlFor={selectorId(idPrefix, "count")}>
                {t("transcoding.threads.countLabel")}
              </Label>
              <Input
                id={selectorId(idPrefix, "count")}
                type="number"
                inputMode="numeric"
                min={1}
                max={MAX_TRANSCODE_EXECUTOR_THREADS}
                step={1}
                value={count}
                disabled={disabled}
                className="w-32"
                onChange={(event) => setCount(event.target.value)}
              />
            </div>
          ) : null}

          {error ? (
            <p
              id={selectorId(idPrefix, "error")}
              role="alert"
              className="text-sm text-[var(--scry-danger-text,inherit)]"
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
              {t("label.save")}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
