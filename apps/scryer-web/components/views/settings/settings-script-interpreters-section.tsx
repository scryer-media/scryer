import type * as React from "react";

import { Panel } from "@/components/common/panel";
import type { ScriptInterpreterDraft } from "@/components/containers/settings/settings-scripts-container";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { useTranslate } from "@/lib/context/translate-context";

const SCRIPTS_MUTED_TEXT_CLASS = "text-[var(--scry-muted3)]";

const INTERPRETER_FIELDS: ReadonlyArray<{
  key: keyof ScriptInterpreterDraft;
  placeholder: string;
}> = [
  { key: "python", placeholder: "/usr/bin/python3" },
  { key: "powershell", placeholder: "/usr/bin/pwsh" },
  { key: "batch", placeholder: "C:\\Windows\\System32\\cmd.exe" },
  { key: "go", placeholder: "/usr/local/go/bin/go" },
];

export function SettingsScriptInterpretersSection({
  draft,
  setDraft,
  isDirty,
  isSaving,
  onSave,
}: {
  draft: ScriptInterpreterDraft;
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
            {INTERPRETER_FIELDS.map(({ key, placeholder }) => {
              const inputId = `settings-script-interpreter-${key}`;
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
                  />
                  {key === "powershell" ? (
                    <p className={`text-xs ${SCRIPTS_MUTED_TEXT_CLASS}`}>
                      {t("settings.scriptInterpreters.powershellHelp")}
                    </p>
                  ) : null}
                </div>
              );
            })}
          </div>
          <p className={`text-xs ${SCRIPTS_MUTED_TEXT_CLASS}`}>
            {t("settings.scriptInterpreters.containerHelp")}
          </p>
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
