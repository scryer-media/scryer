import { KeyRound, Trash2 } from "lucide-react";
import { useEffect, useRef, useState, type FormEvent } from "react";
import { useClient } from "urql";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import {
  STATUS_TONE_CLASS,
  TranscodeSectionCard,
} from "@/components/views/settings/transcoding/transcode-section-card";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  removeOpticalMakemkvKeyMutation,
  setOpticalMakemkvKeyMutation,
  type OpticalSettingsRecord,
} from "@/lib/graphql/optical";
import { cn } from "@/lib/utils";
import { selectorId } from "@/lib/utils/dom-ids";
import { opticalErrorMessage } from "@/lib/utils/optical-error-message";

type KeyRecord = Pick<OpticalSettingsRecord, "makemkvKeySet">;

/**
 * Settings → Transcoding → Optical discs → MakeMKV registration key. The
 * key is only ever sent: once saved, the section shows that one is kept,
 * with Replace and Remove.
 */
export function OpticalMakemkvKeySection({
  id = "optical-makemkv-key",
  keySet,
  entryRequest,
  onRequestEntry,
  onChanged,
}: {
  id?: string;
  /** Whether Scryer keeps a key. */
  keySet: boolean;
  /**
   * Counts the requests to enter a key; each opens the field and moves the
   * focus to it. Zero before the first.
   */
  entryRequest: number;
  onRequestEntry: () => void;
  /** Whether a key is kept after the change. */
  onChanged: (keySet: boolean) => void;
}) {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const input = useRef<HTMLInputElement>(null);
  const [typed, setTyped] = useState("");
  // The request the field was last closed after.
  const [closedAt, setClosedAt] = useState(entryRequest);
  const [busy, setBusy] = useState<"save" | "remove" | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const entering = !keySet || entryRequest !== closedAt;

  useEffect(() => {
    if (entryRequest > 0) input.current?.focus();
  }, [entryRequest]);

  const close = () => {
    setTyped("");
    setProblem(null);
    setClosedAt(entryRequest);
  };

  const save = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    setBusy("save");
    setProblem(null);
    try {
      const { data, error } = await client
        .mutation<{ setOpticalMakemkvKey?: KeyRecord | null }>(
          setOpticalMakemkvKeyMutation,
          { registrationKey: typed },
        )
        .toPromise();
      if (error) throw error;
      close();
      if (data?.setOpticalMakemkvKey)
        onChanged(data.setOpticalMakemkvKey.makemkvKeySet);
      setGlobalStatus(t("optical.makemkvKey.savedStatus"), {
        level: "SUCCESS",
      });
    } catch (error) {
      setProblem(opticalErrorMessage(error, t, t("status.failedToUpdate")));
      input.current?.focus();
    } finally {
      setBusy(null);
    }
  };

  const remove = async () => {
    setBusy("remove");
    setProblem(null);
    try {
      const { data, error } = await client
        .mutation<{ removeOpticalMakemkvKey?: KeyRecord | null }>(
          removeOpticalMakemkvKeyMutation,
          {},
        )
        .toPromise();
      if (error) throw error;
      if (data?.removeOpticalMakemkvKey) {
        onChanged(data.removeOpticalMakemkvKey.makemkvKeySet);
      }
      setGlobalStatus(t("optical.makemkvKey.removedStatus"), {
        level: "SUCCESS",
      });
    } catch (error) {
      setProblem(opticalErrorMessage(error, t, t("status.failedToUpdate")));
    } finally {
      setBusy(null);
    }
  };

  const inputId = selectorId(id, "input");
  const noteId = selectorId(id, "note");
  const problemId = selectorId(id, "problem");
  const alert = problem ? (
    <p
      id={problemId}
      role="alert"
      className={cn("text-xs", STATUS_TONE_CLASS.warn)}
    >
      {problem}
    </p>
  ) : null;
  return (
    <TranscodeSectionCard
      id={id}
      title={t("optical.makemkvKey.title")}
      help={`${t("optical.makemkvKey.help")} ${t("optical.reader.makemkvNetwork")}`}
    >
      {entering ? (
        <form
          id={selectorId(id, "form")}
          className="space-y-2 px-4 py-3"
          onSubmit={(event) => void save(event)}
        >
          <label htmlFor={inputId} className="block text-sm">
            {t("optical.makemkvKey.label")}
          </label>
          <div className="flex flex-wrap items-center gap-2">
            <Input
              id={inputId}
              ref={input}
              type="password"
              ignorePasswordManagers
              className="max-w-md flex-1"
              value={typed}
              readOnly={busy !== null}
              aria-invalid={problem !== null || undefined}
              aria-describedby={problem ? `${problemId} ${noteId}` : noteId}
              onChange={(event) => {
                setTyped(event.target.value);
                setProblem(null);
              }}
            />
            <Button
              id={selectorId(id, "save")}
              type="submit"
              size="sm"
              disabled={busy !== null || typed.trim() === ""}
            >
              {busy === "save" ? t("label.saving") : t("label.save")}
            </Button>
            {keySet ? (
              <Button
                id={selectorId(id, "cancel")}
                type="button"
                variant="ghost"
                size="sm"
                disabled={busy !== null}
                onClick={close}
              >
                {t("label.cancel")}
              </Button>
            ) : null}
          </div>
          {alert}
          <p id={noteId} className="text-xs text-muted-foreground">
            {t("optical.makemkvKey.note")}
          </p>
        </form>
      ) : (
        <div className="space-y-2 px-4 py-3">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <p
              id={selectorId(id, "set")}
              className="flex items-center gap-2 text-sm"
            >
              <KeyRound
                className="h-4 w-4 shrink-0 text-muted-foreground"
                aria-hidden="true"
              />
              {t("optical.makemkvKey.set")}
            </p>
            <div className="flex items-center gap-2">
              <Button
                id={selectorId(id, "replace")}
                type="button"
                variant="outline"
                size="sm"
                disabled={busy !== null}
                onClick={() => {
                  setProblem(null);
                  onRequestEntry();
                }}
              >
                {t("optical.makemkvKey.replace")}
              </Button>
              <Button
                id={selectorId(id, "remove")}
                type="button"
                variant="ghost"
                size="sm"
                disabled={busy !== null}
                onClick={() => void remove()}
              >
                <Trash2 aria-hidden="true" />
                {t("label.remove")}
              </Button>
            </div>
          </div>
          {alert}
        </div>
      )}
    </TranscodeSectionCard>
  );
}
