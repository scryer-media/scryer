import * as React from "react";
import { Button } from "@/components/ui/button";
import {
  Input,
  integerInputProps,
  sanitizeDigits,
} from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { SingleSelectField } from "@/components/ui/select";
import { Plus, PackagePlus, CircleMinus } from "lucide-react";
import { SettingsToggleSwitch } from "@/components/common/settings-toggle-switch";
import {
  PluginInstallProgressBar,
  type PluginInstallProgressRecord,
} from "@/components/views/settings/settings-plugins-section";
import { useTranslate } from "@/lib/context/translate-context";
import { SubtitleLanguagePicker } from "@/components/common/subtitle-language-picker";
import type {
  SubtitleHearingImpairedMode,
  SubtitleLanguagePreference,
  SubtitleSettings,
} from "@/lib/types/settings";
import type { SubtitleOcrGenerator } from "@/lib/types/subtitles";
import { getSubtitleLanguage } from "@/lib/constants/subtitle-languages";
import { selectorId } from "@/lib/utils/dom-ids";
import { LoadingMark } from "@/components/common/loading-mark";
import { PANEL_INSET_CLASS } from "@/lib/utils/panel-styles";
import { isWholeNumberInRange } from "@/lib/utils/whole-number-range";

/** A plugin a block of settings needs, and how its install is going. */
export type RequiredPluginState = {
  active: boolean;
  /** The catalog offers it. */
  available: boolean;
  blockedReason: string | null;
  error: string | null;
  installing: boolean;
  name: string;
  progress: PluginInstallProgressRecord | null;
  onInstall: () => void;
};

type Props = {
  settings: SubtitleSettings;
  setSettings: (s: SubtitleSettings) => void;
  loading: boolean;
  pluginsLoading: boolean;
  syncPlugin: RequiredPluginState;
  ocrPlugin: RequiredPluginState;
  /** The plugin that cleans downloaded and uploaded text subtitles. */
  cleanupPlugin: RequiredPluginState;
  ocrGenerators: SubtitleOcrGenerator[];
};

const SUBTITLES_INSET_CLASS = `${PANEL_INSET_CLASS} p-4`;
const SUBTITLES_ROW_CLASS =
  "flex flex-col gap-2 rounded-[10px] border border-[var(--scry-border3)] bg-[var(--scry-inset)] px-3 py-2 sm:flex-row sm:items-center sm:justify-between";
const SUBTITLES_LABEL_CLASS = "text-[var(--scry-ink2)]";
const SUBTITLES_MUTED_CLASS = "text-[var(--scry-muted3)]";

function Toggle({
  id,
  checked,
  onChange,
  label,
  disabled,
}: {
  id: string;
  checked: boolean;
  onChange: (v: boolean) => void;
  label: string;
  disabled?: boolean;
}) {
  return (
    <div className="flex items-center gap-3">
      <Label
        htmlFor={id}
        className={disabled ? SUBTITLES_MUTED_CLASS : SUBTITLES_LABEL_CLASS}
      >
        {label}
      </Label>
      <SettingsToggleSwitch
        id={id}
        checked={checked}
        disabled={disabled}
        ariaLabel={label}
        onChange={onChange}
      />
    </div>
  );
}

/** Integer input that holds local state and only commits on blur. */
function BlurIntegerInput({
  id,
  value,
  onCommit,
  disabled,
  min = 0,
  max,
}: {
  id: string;
  value: number;
  onCommit: (v: number) => void;
  disabled?: boolean;
  min?: number;
  /** With a limit, the range is shown and a number outside it is refused. */
  max?: number;
}) {
  const t = useTranslate();
  const [local, setLocal] = React.useState(String(value));
  const [refused, setRefused] = React.useState(false);
  React.useEffect(() => {
    setLocal(String(value));
    setRefused(false);
  }, [value]);
  const input = (
    <Input
      id={id}
      {...integerInputProps}
      value={local}
      aria-invalid={refused || undefined}
      aria-describedby={max == null ? undefined : `${id}-range`}
      onChange={(e) => {
        setLocal(sanitizeDigits(e.target.value));
        setRefused(false);
      }}
      onBlur={() => {
        if (max != null && !isWholeNumberInRange(local, min, max)) {
          setRefused(true);
          return;
        }
        const parsed = Math.max(min, local === "" ? min : Number(local));
        setLocal(String(parsed));
        if (parsed !== value) onCommit(parsed);
      }}
      disabled={disabled}
    />
  );
  if (max == null) return input;
  return (
    <>
      {input}
      <p
        id={`${id}-range`}
        role={refused ? "alert" : undefined}
        className={`text-xs ${refused ? "text-[var(--scry-danger-text)]" : SUBTITLES_MUTED_CLASS}`}
      >
        {t("validation.wholeNumberRange", { min, max })}
      </p>
    </>
  );
}

/** Says a plugin is needed and installs it, with its progress. */
function PluginRequiredCard({
  id,
  partIds,
  title,
  description,
  plugin,
  loading,
}: {
  id: string;
  /** Ids of the install button, the error and the progress bar. */
  partIds?: { install: string; error: string; progress: string };
  title: string;
  description: string;
  plugin: RequiredPluginState;
  loading: boolean;
}) {
  const t = useTranslate();
  const ids = partIds ?? {
    install: `${id}-install`,
    error: `${id}-error`,
    progress: `${id}-progress`,
  };
  return (
    <div id={id} className={SUBTITLES_INSET_CLASS}>
      <div className="flex flex-col gap-3 sm:flex-row sm:items-start sm:justify-between">
        <div className="space-y-1">
          <p className="text-sm font-medium text-[var(--scry-ink2)]">{title}</p>
          <p className={`text-xs ${SUBTITLES_MUTED_CLASS}`}>{description}</p>
          {plugin.error ? (
            <p id={ids.error} className="text-xs text-destructive">
              {plugin.error}
            </p>
          ) : null}
          {plugin.progress ? (
            <PluginInstallProgressBar
              progress={plugin.progress}
              id={ids.progress}
            />
          ) : null}
        </div>
        <Button
          id={ids.install}
          type="button"
          size="sm"
          disabled={
            plugin.installing ||
            loading ||
            !plugin.available ||
            Boolean(plugin.blockedReason)
          }
          onClick={plugin.onInstall}
        >
          {plugin.installing || loading ? (
            <LoadingMark className="h-4 w-4" />
          ) : (
            <PackagePlus className="h-4 w-4" />
          )}
          {plugin.installing
            ? t("settings.sub.syncPluginInstalling")
            : t("settings.sub.syncPluginInstall")}
        </Button>
      </div>
    </div>
  );
}

/** Local time of day as HH:MM, committed when the field loses focus. */
function BlurTimeInput({
  id,
  value,
  onCommit,
  disabled,
}: {
  id: string;
  value: string;
  onCommit: (v: string) => void;
  disabled?: boolean;
}) {
  const [local, setLocal] = React.useState(value);
  React.useEffect(() => {
    setLocal(value);
  }, [value]);
  return (
    <Input
      id={id}
      type="time"
      value={local}
      onChange={(e) => setLocal(e.target.value)}
      onBlur={() => {
        if (/^\d{2}:\d{2}$/.test(local) && local !== value) {
          onCommit(local);
        } else {
          setLocal(value);
        }
      }}
      disabled={disabled}
    />
  );
}

export const HEARING_IMPAIRED_MODES: readonly SubtitleHearingImpairedMode[] = [
  "EXCLUDE",
  "ACCEPT",
  "REQUIRE",
];

export const HEARING_IMPAIRED_MODE_KEYS: Record<
  SubtitleHearingImpairedMode,
  string
> = {
  EXCLUDE: "settings.sub.hiExclude",
  ACCEPT: "settings.sub.hiAccept",
  REQUIRE: "settings.sub.hiRequire",
};

/** One wanted subtitle: a language, full or forced. */
function languageRowKey(language: SubtitleLanguagePreference): string {
  return `${language.code}:${language.forced ? "forced" : "full"}`;
}

export function SettingsSubtitlesSection({
  settings,
  setSettings,
  loading,
  pluginsLoading,
  syncPlugin,
  ocrPlugin,
  cleanupPlugin,
  ocrGenerators,
}: Props) {
  const t = useTranslate();
  const update = (patch: Partial<SubtitleSettings>) =>
    setSettings({ ...settings, ...patch });
  const languageCodes = Array.from(
    new Set(settings.languages.map((language) => language.code)),
  );
  // A language can be wanted twice, full and forced; the picker only adds
  // and removes languages, keeping every row of a language it keeps.
  const updateLanguageCodes = (codes: string[]) => {
    update({
      languages: codes.flatMap((code) => {
        const rows = settings.languages.filter(
          (language) => language.code === code,
        );
        return rows.length > 0
          ? rows
          : [{ code, hearingImpairedMode: "EXCLUDE" as const, forced: false }];
      }),
    });
  };
  const updateLanguageRow = (
    key: string,
    patch: Partial<SubtitleLanguagePreference>,
  ) =>
    update({
      languages: settings.languages.map((entry) =>
        languageRowKey(entry) === key ? { ...entry, ...patch } : entry,
      ),
    });
  const hasRow = (code: string, forced: boolean) =>
    settings.languages.some(
      (language) => language.code === code && language.forced === forced,
    );
  const rowCount = (code: string) =>
    settings.languages.filter((language) => language.code === code).length;

  const disabled = !settings.enabled;
  const syncDisabled = disabled || !settings.syncEnabled;
  const pluginDescription = (
    plugin: RequiredPluginState,
    requiredKey: string,
    unavailableKey: string,
  ) =>
    plugin.blockedReason ??
    (pluginsLoading
      ? t("settings.sub.syncPluginLoadingCatalog")
      : plugin.available
        ? t(requiredKey, { plugin: plugin.name })
        : t(unavailableKey));
  // A generator that names no languages takes any language.
  const ocrLanguages = ocrGenerators.some(
    (generator) => generator.languages.length === 0,
  )
    ? null
    : Array.from(
        new Set(ocrGenerators.flatMap((generator) => generator.languages)),
      ).map((code) => getSubtitleLanguage(code)?.name ?? code);

  if (loading) {
    return (
      <div
        className={`flex items-center gap-2 text-sm ${SUBTITLES_MUTED_CLASS}`}
      >
        <LoadingMark className="h-4 w-4" />
        {t("label.loading")}
      </div>
    );
  }

  return (
    <div className="space-y-4 text-sm">
      <div
        className={`space-y-4 ${disabled ? "pointer-events-none select-none opacity-40" : ""}`}
      >
        {/* Languages */}
        <div className={`${SUBTITLES_INSET_CLASS} space-y-3`}>
          <Label className={SUBTITLES_LABEL_CLASS}>
            {t("settings.sub.languages")}
          </Label>
          <div id="settings-subtitles-languages">
            <SubtitleLanguagePicker
              value={languageCodes}
              onChange={updateLanguageCodes}
            />
          </div>
          {settings.languages.length > 0 ? (
            <div className="space-y-2 pt-2">
              {settings.languages.map((language) => {
                const subtitleLanguage = getSubtitleLanguage(language.code);
                const rowKey = languageRowKey(language);
                const kind = language.forced ? "forced" : "full";
                const otherKindWanted = hasRow(language.code, !language.forced);
                return (
                  <div key={rowKey} className={SUBTITLES_ROW_CLASS}>
                    <div className="min-w-0">
                      <p className="text-sm font-medium text-[var(--scry-ink2)]">
                        {subtitleLanguage?.name ?? language.code}
                        {language.forced
                          ? ` · ${t("settings.sub.forcedRow")}`
                          : null}
                      </p>
                      <p className={`text-xs ${SUBTITLES_MUTED_CLASS}`}>
                        {subtitleLanguage?.nativeName ?? language.code} ·{" "}
                        {language.code}
                      </p>
                    </div>
                    <div className="flex flex-wrap items-center gap-3">
                      <SingleSelectField
                        id={selectorId(
                          "settings-subtitles-language",
                          language.code,
                          kind,
                          "hearing-impaired",
                        )}
                        size="compact"
                        label={t("settings.sub.hiPreference")}
                        labelClassName="sr-only"
                        value={language.hearingImpairedMode}
                        disabled={disabled}
                        onValueChange={(value) =>
                          updateLanguageRow(rowKey, {
                            hearingImpairedMode:
                              value as SubtitleHearingImpairedMode,
                          })
                        }
                        options={HEARING_IMPAIRED_MODES.map((mode) => ({
                          value: mode,
                          label: t(HEARING_IMPAIRED_MODE_KEYS[mode]),
                        }))}
                      />
                      {otherKindWanted ? null : (
                        <Toggle
                          id={selectorId(
                            "settings-subtitles-language",
                            language.code,
                            kind,
                            "forced",
                          )}
                          checked={language.forced}
                          onChange={(value) =>
                            updateLanguageRow(rowKey, { forced: value })
                          }
                          label={t("settings.sub.forcedOnly")}
                          disabled={disabled}
                        />
                      )}
                      {otherKindWanted ? null : (
                        <Button
                          id={selectorId(
                            "settings-subtitles-language",
                            language.code,
                            kind,
                            "add-other",
                          )}
                          type="button"
                          variant="ghost"
                          size="sm"
                          disabled={disabled}
                          onClick={() =>
                            update({
                              languages: [
                                ...settings.languages,
                                {
                                  code: language.code,
                                  hearingImpairedMode: "EXCLUDE",
                                  forced: !language.forced,
                                },
                              ],
                            })
                          }
                        >
                          <Plus className="h-4 w-4" />
                          {language.forced
                            ? t("settings.sub.addFullRow")
                            : t("settings.sub.addForcedRow")}
                        </Button>
                      )}
                      {rowCount(language.code) > 1 ? (
                        <Button
                          id={selectorId(
                            "settings-subtitles-language",
                            language.code,
                            kind,
                            "remove",
                          )}
                          type="button"
                          variant="ghost"
                          size="sm"
                          disabled={disabled}
                          aria-label={t("settings.sub.removeLanguageRow")}
                          title={t("settings.sub.removeLanguageRow")}
                          onClick={() =>
                            update({
                              languages: settings.languages.filter(
                                (entry) => languageRowKey(entry) !== rowKey,
                              ),
                            })
                          }
                        >
                          <CircleMinus className="h-4 w-4" />
                        </Button>
                      ) : null}
                    </div>
                  </div>
                );
              })}
            </div>
          ) : null}
        </div>

        {/* Score Thresholds & Search */}
        <div className={`${SUBTITLES_INSET_CLASS} space-y-3`}>
          <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
            <div className="space-y-1">
              <Label className={SUBTITLES_LABEL_CLASS}>
                {t("settings.sub.minScoreSeries")}
              </Label>
              <BlurIntegerInput
                id="settings-subtitles-min-score-series"
                value={settings.minimumScoreSeries}
                onCommit={(v) => update({ minimumScoreSeries: v })}
                max={100}
                disabled={disabled}
              />
            </div>
            <div className="space-y-1">
              <Label className={SUBTITLES_LABEL_CLASS}>
                {t("settings.sub.minScoreMovie")}
              </Label>
              <BlurIntegerInput
                id="settings-subtitles-min-score-movie"
                value={settings.minimumScoreMovie}
                onCommit={(v) => update({ minimumScoreMovie: v })}
                max={100}
                disabled={disabled}
              />
            </div>
            <div className="space-y-1">
              <Label className={SUBTITLES_LABEL_CLASS}>
                {t("settings.sub.searchInterval")}
              </Label>
              <BlurIntegerInput
                id="settings-subtitles-search-interval-hours"
                value={settings.searchIntervalHours}
                onCommit={(v) => update({ searchIntervalHours: v })}
                disabled={disabled}
              />
            </div>
          </div>
          <p className={`text-xs ${SUBTITLES_MUTED_CLASS}`}>
            {t("settings.sub.minScoreHelp")}
          </p>
        </div>

        {/* Toggles */}
        <div className={`${SUBTITLES_INSET_CLASS} space-y-3`}>
          <Toggle
            id="settings-subtitles-auto-download-on-import"
            checked={settings.autoDownloadOnImport}
            onChange={(v) => update({ autoDownloadOnImport: v })}
            label={t("settings.sub.autoDownload")}
            disabled={disabled}
          />
          <Toggle
            id="settings-subtitles-exclude-ai-translated"
            checked={!settings.includeAiTranslated}
            onChange={(v) => update({ includeAiTranslated: !v })}
            label={t("settings.sub.excludeAi")}
            disabled={disabled}
          />
          <Toggle
            id="settings-subtitles-exclude-machine-translated"
            checked={!settings.includeMachineTranslated}
            onChange={(v) => update({ includeMachineTranslated: !v })}
            label={t("settings.sub.excludeMachine")}
            disabled={disabled}
          />
          <div className="space-y-1">
            <Toggle
              id="settings-subtitles-count-embedded-image-subtitles"
              checked={settings.countEmbeddedImageSubtitles}
              onChange={(v) => update({ countEmbeddedImageSubtitles: v })}
              label={t("settings.sub.countImageSubtitles")}
              disabled={disabled}
            />
            <p className={`text-xs ${SUBTITLES_MUTED_CLASS}`}>
              {t("settings.sub.countImageSubtitlesHelp")}
            </p>
          </div>
          <div className="space-y-1">
            <Toggle
              id="settings-subtitles-clean-downloaded"
              checked={settings.cleanDownloadedSubtitles}
              onChange={(v) => update({ cleanDownloadedSubtitles: v })}
              label={t("settings.sub.cleanDownloaded")}
              disabled={disabled}
            />
            <p className={`text-xs ${SUBTITLES_MUTED_CLASS}`}>
              {t("settings.sub.cleanDownloadedHelp")}
            </p>
            {settings.cleanDownloadedSubtitles && !cleanupPlugin.active ? (
              <PluginRequiredCard
                id="settings-subtitles-cleanup-plugin-required"
                title={t("settings.sub.cleanupPluginRequiredTitle")}
                description={pluginDescription(
                  cleanupPlugin,
                  "settings.sub.cleanupPluginRequiredDescription",
                  "settings.sub.cleanupPluginUnavailable",
                )}
                plugin={cleanupPlugin}
                loading={pluginsLoading}
              />
            ) : null}
          </div>
          <div className="space-y-1">
            <Toggle
              id="settings-subtitles-upgrade-enabled"
              checked={settings.upgradeEnabled}
              onChange={(v) => update({ upgradeEnabled: v })}
              label={t("settings.sub.upgradeEnabled")}
              disabled={disabled}
            />
            <p className={`text-xs ${SUBTITLES_MUTED_CLASS}`}>
              {t("settings.sub.upgradeEnabledHelp")}
            </p>
          </div>
          {settings.upgradeEnabled ? (
            <div className="space-y-1">
              <Label className={SUBTITLES_LABEL_CLASS}>
                {t("settings.sub.upgradeWindowDays")}
              </Label>
              <BlurIntegerInput
                id="settings-subtitles-upgrade-window-days"
                value={settings.upgradeWindowDays}
                onCommit={(v) => update({ upgradeWindowDays: v })}
                min={1}
                max={30}
                disabled={disabled}
              />
            </div>
          ) : null}
        </div>

        {/* Image subtitle OCR */}
        <div
          id="settings-subtitles-ocr"
          className={`${SUBTITLES_INSET_CLASS} space-y-3`}
        >
          <p className="text-sm font-medium text-[var(--scry-ink2)]">
            {t("settings.sub.ocrTitle")}
          </p>
          <Toggle
            id="settings-subtitles-ocr-enabled"
            checked={settings.ocrEnabled}
            onChange={(v) => update({ ocrEnabled: v })}
            label={t("settings.sub.ocrEnabled")}
            disabled={disabled}
          />
          <p className={`text-xs ${SUBTITLES_MUTED_CLASS}`}>
            {t("settings.sub.ocrEnabledHelp")}
          </p>
          {settings.ocrEnabled && !ocrPlugin.active ? (
            <PluginRequiredCard
              id="settings-subtitles-ocr-plugin-required"
              title={t("settings.sub.ocrPluginRequiredTitle")}
              description={pluginDescription(
                ocrPlugin,
                "settings.sub.ocrPluginRequiredDescription",
                "settings.sub.ocrPluginUnavailable",
              )}
              plugin={ocrPlugin}
              loading={pluginsLoading}
            />
          ) : null}
          {settings.ocrEnabled && ocrPlugin.active ? (
            <>
              <p
                id="settings-subtitles-ocr-languages"
                className={`text-xs ${SUBTITLES_MUTED_CLASS}`}
              >
                {ocrLanguages === null
                  ? t("settings.sub.ocrLanguagesAny")
                  : t("settings.sub.ocrLanguages", {
                      languages: ocrLanguages.join(", "),
                    })}
              </p>
              <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
                <div className="space-y-1">
                  <Label
                    htmlFor="settings-subtitles-ocr-backlog-time"
                    className={SUBTITLES_LABEL_CLASS}
                  >
                    {t("settings.sub.ocrBacklogTime")}
                  </Label>
                  <BlurTimeInput
                    id="settings-subtitles-ocr-backlog-time"
                    value={settings.ocrBacklogTime}
                    onCommit={(v) => update({ ocrBacklogTime: v })}
                    disabled={disabled}
                  />
                </div>
                <div className="space-y-1">
                  <Label
                    htmlFor="settings-subtitles-ocr-backlog-hours"
                    className={SUBTITLES_LABEL_CLASS}
                  >
                    {t("settings.sub.ocrBacklogHours")}
                  </Label>
                  <BlurIntegerInput
                    id="settings-subtitles-ocr-backlog-hours"
                    value={settings.ocrBacklogHours}
                    onCommit={(v) => update({ ocrBacklogHours: v })}
                    min={1}
                    max={24}
                    disabled={disabled}
                  />
                </div>
              </div>
              <p className={`text-xs ${SUBTITLES_MUTED_CLASS}`}>
                {t("settings.sub.ocrBacklogHelp")}
              </p>
              <p className={`text-xs ${SUBTITLES_MUTED_CLASS}`}>
                {t("settings.sub.ocrModelNote")}
              </p>
            </>
          ) : null}
        </div>
      </div>

      {/* Sync */}
      {syncPlugin.active ? (
        <div
          className={`${SUBTITLES_INSET_CLASS} space-y-3 ${disabled ? "pointer-events-none select-none opacity-40" : ""}`}
        >
          <Toggle
            id="settings-subtitles-sync-enabled"
            checked={settings.syncEnabled}
            onChange={(v) => update({ syncEnabled: v })}
            label={t("settings.sub.syncEnabled")}
            disabled={disabled}
          />
          <p className={`text-xs ${SUBTITLES_MUTED_CLASS}`}>
            {t("settings.sub.syncEnabledHelp")}
          </p>
          <div className="grid grid-cols-1 gap-4 sm:grid-cols-3">
            <div className="space-y-1">
              <Label className={SUBTITLES_LABEL_CLASS}>
                {t("settings.sub.syncThresholdSeries")}
              </Label>
              <BlurIntegerInput
                id="settings-subtitles-sync-threshold-series"
                value={settings.syncThresholdSeries}
                onCommit={(v) => update({ syncThresholdSeries: v })}
                max={100}
                disabled={syncDisabled}
              />
            </div>
            <div className="space-y-1">
              <Label className={SUBTITLES_LABEL_CLASS}>
                {t("settings.sub.syncThresholdMovie")}
              </Label>
              <BlurIntegerInput
                id="settings-subtitles-sync-threshold-movie"
                value={settings.syncThresholdMovie}
                onCommit={(v) => update({ syncThresholdMovie: v })}
                max={100}
                disabled={syncDisabled}
              />
            </div>
            <div className="space-y-1">
              <Label className={SUBTITLES_LABEL_CLASS}>
                {t("settings.sub.syncMaxOffset")}
              </Label>
              <BlurIntegerInput
                id="settings-subtitles-sync-max-offset-seconds"
                value={settings.syncMaxOffsetSeconds}
                onCommit={(v) => update({ syncMaxOffsetSeconds: v })}
                disabled={syncDisabled}
              />
            </div>
          </div>
          <p className={`text-xs ${SUBTITLES_MUTED_CLASS}`}>
            {t("settings.sub.syncThresholdHelp")}
          </p>
          <p className={`text-xs ${SUBTITLES_MUTED_CLASS}`}>
            {t("settings.sub.syncMaxOffsetHelp")}
          </p>
        </div>
      ) : (
        <PluginRequiredCard
          id="settings-subtitles-sync-plugin-required"
          partIds={{
            install: "settings-subtitles-install-sync-plugin",
            error: "settings-subtitles-sync-plugin-error",
            progress: "settings-subtitles-sync-plugin-progress",
          }}
          title={t("settings.sub.syncPluginRequiredTitle")}
          description={pluginDescription(
            syncPlugin,
            "settings.sub.syncPluginRequiredDescription",
            "settings.sub.syncPluginUnavailable",
          )}
          plugin={syncPlugin}
          loading={pluginsLoading}
        />
      )}
    </div>
  );
}
