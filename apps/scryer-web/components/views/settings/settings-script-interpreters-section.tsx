import type * as React from "react";

import { Panel } from "@/components/common/panel";
import type { ScriptInterpreterDraft } from "@/components/containers/settings/settings-scripts-container";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { useTranslate } from "@/lib/context/translate-context";
import { scriptInterpreterFor } from "@/lib/hooks/use-script-interpreter-availability";
import type {
  ScriptInterpreterAvailabilityReport,
  ScriptLanguageValue,
} from "@/lib/types/scripts";

const SCRIPTS_MUTED_TEXT_CLASS = "text-[var(--scry-muted3)]";

const INTERPRETER_FIELDS: ReadonlyArray<{
  key: keyof ScriptInterpreterDraft;
  language: ScriptLanguageValue;
  placeholder: string;
}> = [
  { key: "python", language: "PYTHON", placeholder: "/usr/bin/python3" },
  { key: "powershell", language: "POWERSHELL", placeholder: "/usr/bin/pwsh" },
  {
    key: "batch",
    language: "BATCH",
    placeholder: "C:\\Windows\\System32\\cmd.exe",
  },
  { key: "go", language: "GO", placeholder: "/usr/local/go/bin/go" },
];

/** A derived image that adds Python to Scryer's; shown as written, never translated. */
const CONTAINER_PYTHON_DOCKERFILE = `FROM ghcr.io/scryer-media/scryer:latest
RUN apk add --no-cache python3`;

/**
 * What the host says about one language's interpreter. It describes the saved
 * path, so it is left out while the field holds an unsaved edit.
 */
function InterpreterStatus({
  id,
  availability,
  language,
}: {
  id: string;
  availability: ScriptInterpreterAvailabilityReport | null;
  language: ScriptLanguageValue;
}) {
  const t = useTranslate();
  const entry = scriptInterpreterFor(availability, language);
  if (!entry) return null;
  if (entry.status === "AVAILABLE") {
    return (
      <p id={id} className="text-xs text-[var(--scry-success-text)]">
        {t("settings.scriptInterpreters.statusAvailable", {
          path: entry.resolvedPath ?? entry.command,
        })}
      </p>
    );
  }
  return (
    <p id={id} className="text-xs text-[var(--scry-warning-text)]">
      {entry.status === "UNSUPPORTED_PLATFORM"
        ? t("settings.scriptInterpreters.statusUnsupported")
        : t("settings.scriptInterpreters.statusNotFound", {
            command: entry.command,
          })}
    </p>
  );
}

export function SettingsScriptInterpretersSection({
  draft,
  baseline,
  availability,
  setDraft,
  isDirty,
  isSaving,
  onSave,
}: {
  draft: ScriptInterpreterDraft;
  /** The saved paths, which the availability report describes. */
  baseline: ScriptInterpreterDraft;
  availability: ScriptInterpreterAvailabilityReport | null;
  setDraft: React.Dispatch<React.SetStateAction<ScriptInterpreterDraft>>;
  isDirty: boolean;
  isSaving: boolean;
  onSave: () => Promise<void> | void;
}) {
  const t = useTranslate();
  return (
    <div id="settings-scripts-section" className="space-y-4 text-sm">
      <Panel
        id="settings-script-interpreters"
        title={t("settings.scriptInterpreters.title")}
        description={t("settings.scriptInterpreters.description")}
      >
        <form
          className="space-y-4"
          onSubmit={(event) => {
            event.preventDefault();
            void onSave();
          }}
        >
          {/* Paths are short, so the fields stop well before a wide panel does. */}
          <div className="max-w-xl space-y-4">
            {INTERPRETER_FIELDS.map(({ key, language, placeholder }) => {
              const inputId = `settings-script-interpreter-${key}`;
              const statusId = `${inputId}-status`;
              const showStatus = draft[key].trim() === baseline[key].trim();
              return (
                <div key={key} className="space-y-1.5">
                  <Label className="text-[var(--scry-ink2)]" htmlFor={inputId}>
                    {t(`settings.scriptInterpreters.${key}`)}
                  </Label>
                  <Input
                    id={inputId}
                    value={draft[key]}
                    onChange={(event) =>
                      setDraft((prev) => ({
                        ...prev,
                        [key]: event.target.value,
                      }))
                    }
                    className="font-[family-name:var(--font-code)]"
                    placeholder={placeholder}
                    autoComplete="off"
                    spellCheck={false}
                    aria-describedby={showStatus ? statusId : undefined}
                  />
                  {showStatus ? (
                    <InterpreterStatus
                      id={statusId}
                      availability={availability}
                      language={language}
                    />
                  ) : null}
                  {key === "powershell" ? (
                    <p className={`text-xs ${SCRIPTS_MUTED_TEXT_CLASS}`}>
                      {t("settings.scriptInterpreters.powershellHelp")}
                    </p>
                  ) : null}
                </div>
              );
            })}
          </div>
          {availability?.containerized ? (
            <div
              id="settings-script-interpreters-container-help"
              className="max-w-xl space-y-2 rounded-[10px] border border-[var(--scry-border2)] p-3"
            >
              <p className={`text-xs ${SCRIPTS_MUTED_TEXT_CLASS}`}>
                {t("settings.scriptInterpreters.containerHelp")}
              </p>
              <p className="text-xs font-medium text-[var(--scry-ink2)]">
                {t("settings.scriptInterpreters.containerPythonTitle")}
              </p>
              <p className={`text-xs ${SCRIPTS_MUTED_TEXT_CLASS}`}>
                {t("settings.scriptInterpreters.containerPythonSteps")}
              </p>
              <pre className="overflow-x-auto rounded-[8px] bg-[var(--scry-inset)] p-2 font-[family-name:var(--font-code)] text-xs text-[var(--scry-ink2)]">
                <code>{CONTAINER_PYTHON_DOCKERFILE}</code>
              </pre>
              <p className={`text-xs ${SCRIPTS_MUTED_TEXT_CLASS}`}>
                {t("settings.scriptInterpreters.containerPythonAfter")}
              </p>
            </div>
          ) : null}
          <div className="flex flex-wrap gap-2 pt-2">
            <Button
              id="settings-script-interpreters-save"
              type="submit"
              disabled={isSaving || !isDirty}
            >
              {isSaving ? t("label.saving") : t("label.save")}
            </Button>
          </div>
        </form>
      </Panel>
    </div>
  );
}
