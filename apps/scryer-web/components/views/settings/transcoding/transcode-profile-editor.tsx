import { ScanEye } from "lucide-react";
import { useState, type ReactNode } from "react";
import { InfoHelp } from "@/components/common/info-help";
import { SettingsToggleSwitch } from "@/components/common/settings-toggle-switch";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Slider } from "@/components/ui/range-slider";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Textarea } from "@/components/ui/textarea";
import { ActionTooltip } from "@/components/ui/tooltip";
import { useTranslate } from "@/lib/context/translate-context";
import type { Translate } from "@/components/root/types";
import {
  LOCAL_TRANSCODE_WORKER_ID,
  type TranscodeVideoChoices,
} from "@/lib/graphql/transcoding";
import { cn } from "@/lib/utils";
import { PANEL_INSET_CLASS } from "@/lib/utils/panel-styles";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  TRANSCODE_AUDIO_ACTIONS,
  TRANSCODE_AUDIO_BITRATES_PER_CHANNEL_KBPS,
  TRANSCODE_AUDIO_CHANNELS,
  TRANSCODE_AUDIO_LANGUAGES,
  TRANSCODE_EFFORTS,
  TRANSCODE_LEVELS,
  TRANSCODE_LOSSLESS_AUDIO,
  TRANSCODE_PROFILE_KINDS,
  TRANSCODE_PROFILE_NAME_MAX_CHARS,
  TRANSCODE_QUALITY_PRESETS,
  TRANSCODE_QUALITY_SCALE_MAX,
  TRANSCODE_QUALITY_SCALE_MIN,
  audioFormatsFor,
  bitDepthsFor,
  choicesOnHardware,
  gpuNoteKey,
  hdrChoicesFor,
  machinesFor,
  offeredOnHardware,
  reportedHardware,
  reportedVideoFormats,
  resolutionsFor,
  simpleGpuNoteKeys,
  toneMappingMachines,
  transcodeExpertAccess,
  transcodeExpertInput,
  type AudioDraft,
  type TranscodeGpuSetting,
  type TranscodeProfileDraft,
  type VideoDraft,
} from "@/lib/utils/transcode-profile-form";
import { TranscodeCompareDialog } from "./transcode-compare-dialog";
import { TranscodeExpertCommand } from "./transcode-expert-command";
import {
  SECTION_FOOTER_CLASS,
  TranscodeSectionCard,
} from "./transcode-section-card";

export const EDITOR_ID = "settings-transcoding-profile-editor";

/**
 * "Reported by …" for the machines that can encode a choice, or `null`
 * while no machine has reported.
 */
function reportedByNote(
  choices: TranscodeVideoChoices | null,
  ids: readonly string[],
  t: Translate,
): string | null {
  if (!choices?.machines.length || ids.length === 0) return null;
  const names = ids.map((machineId) =>
    machineId === LOCAL_TRANSCODE_WORKER_ID
      ? t("transcoding.localWorker.machineName")
      : (choices.machines.find((machine) => machine.id === machineId)?.name ??
        machineId),
  );
  return t("transcoding.profile.reportedBy", { machines: names.join(", ") });
}

/** The Expert side refused at Save for being on with no arguments. */
export type BlankArguments = "video" | "audio" | null;

const FIELD_LABEL_CLASS = "mb-2 flex h-5 items-center gap-2";
const ARGUMENTS_CLASS = "min-h-0 resize-y font-mono text-sm leading-[1.7]";

function Field({
  id,
  label,
  help,
  className,
  children,
}: {
  id: string;
  label: string;
  help?: string;
  className?: string;
  children: ReactNode;
}) {
  return (
    <div className={className}>
      <div className={FIELD_LABEL_CLASS}>
        <Label htmlFor={id}>{label}</Label>
        {help ? <InfoHelp text={help} ariaLabel={label} /> : null}
      </div>
      {children}
    </div>
  );
}

/** A field's help followed by a note, either of which may be missing. */
function joinHelp(
  help: string | undefined,
  note: string | null,
): string | undefined {
  return [help, note].filter(Boolean).join(" ") || undefined;
}

/** A select over a fixed set of values. */
function ChoiceField<T extends string | number>({
  id,
  label,
  help,
  value,
  options,
  optionLabel,
  optionNote,
  disabled,
  onChange,
}: {
  id: string;
  label: string;
  help?: string;
  value: T;
  options: readonly T[];
  optionLabel: (value: T) => string;
  /** A choice's tooltip; the chosen one's also joins the field's help. */
  optionNote?: (value: T) => string | null;
  disabled: boolean;
  onChange: (value: T) => void;
}) {
  const chosenNote = optionNote?.(value) ?? null;
  return (
    <Field id={id} label={label} help={joinHelp(help, chosenNote)}>
      <Select
        value={String(value)}
        disabled={disabled || options.length < 2}
        onValueChange={(next) => {
          const match = options.find((option) => String(option) === next);
          if (match !== undefined) onChange(match);
        }}
      >
        <SelectTrigger id={id}>
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          {options.map((option) => (
            <SelectItem
              key={String(option)}
              id={selectorId(id, "option", String(option))}
              value={String(option)}
              title={optionNote?.(option) ?? undefined}
            >
              {optionLabel(option)}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
    </Field>
  );
}

/** Two or three buttons of which one is chosen. */
function ToggleGroup<T extends string>({
  id,
  label,
  value,
  options,
  optionLabel,
  optionHelp,
  optionRefusal,
  disabled,
  onChange,
}: {
  id: string;
  label: string;
  value: T;
  options: readonly T[];
  optionLabel: (value: T) => string;
  optionHelp: (value: T) => string;
  /** Why an option cannot be chosen, or null when it can. */
  optionRefusal?: (value: T) => string | null;
  disabled: boolean;
  onChange: (value: T) => void;
}) {
  return (
    <div
      id={id}
      role="group"
      aria-label={label}
      className="inline-flex max-w-full flex-wrap gap-1 rounded-md border border-border p-1"
    >
      {options.map((option) => {
        const refusal = optionRefusal?.(option) ?? null;
        return (
          <ActionTooltip
            key={option}
            content={refusal ?? optionHelp(option)}
            // A refused option is disabled; its wrapper takes focus so the
            // reason can still be read from the keyboard.
            wrapperTabIndex={refusal ? 0 : undefined}
          >
            <Button
              id={selectorId(id, option)}
              type="button"
              variant={option === value ? "default" : "ghost"}
              aria-pressed={option === value}
              aria-describedby={selectorId(id, option, "help")}
              disabled={disabled || refusal !== null}
              onClick={() => onChange(option)}
            >
              {optionLabel(option)}
            </Button>
          </ActionTooltip>
        );
      })}
      {options.map((option) => (
        <span
          key={option}
          id={selectorId(id, option, "help")}
          className="sr-only"
        >
          {optionRefusal?.(option) ?? optionHelp(option)}
        </span>
      ))}
    </div>
  );
}

/**
 * A panel with an on/off switch in its header; off puts a line on what then
 * happens in place of the body.
 */
function SwitchPanel({
  id,
  title,
  help,
  whenOff,
  on,
  disabled,
  onChange,
  children,
}: {
  id: string;
  title: string;
  help: string;
  whenOff: string;
  on: boolean;
  disabled: boolean;
  onChange: (on: boolean) => void;
  children: ReactNode;
}) {
  return (
    <div id={id} className={`${PANEL_INSET_CLASS} overflow-hidden`}>
      <div className="flex items-center justify-between gap-3 px-4 py-3">
        <span className="inline-flex items-center gap-2 text-sm font-semibold text-[var(--scry-ink2)]">
          {title}
          <InfoHelp text={help} ariaLabel={title} />
        </span>
        <SettingsToggleSwitch
          id={selectorId(id, "on")}
          checked={on}
          disabled={disabled}
          ariaLabel={title}
          onChange={onChange}
        />
      </div>
      {on ? (
        <div className="space-y-4 border-t border-[var(--scry-border3)] p-4">
          {children}
        </div>
      ) : (
        <p
          id={selectorId(id, "off")}
          className="border-t border-[var(--scry-border3)] px-4 py-3 text-sm text-muted-foreground"
        >
          {whenOff}
        </p>
      )}
    </div>
  );
}

function FactsBlock({
  id,
  title,
  facts,
}: {
  id: string;
  title: string;
  facts: readonly (readonly [string, string])[];
}) {
  return (
    <div id={id} className={`${PANEL_INSET_CLASS} overflow-hidden`}>
      <div className="px-4 py-3 text-sm font-semibold text-[var(--scry-ink2)]">
        {title}
      </div>
      <div className="border-t border-[var(--scry-border3)] p-4">
        <dl className="grid grid-cols-1 gap-x-8 gap-y-3 sm:grid-cols-2 lg:grid-cols-4">
          {facts.map(([term, value]) => (
            <div key={term} className="min-w-0 space-y-1">
              <dt className="text-xs text-muted-foreground">{term}</dt>
              <dd className="text-sm text-[var(--scry-ink2)]">{value}</dd>
            </div>
          ))}
        </dl>
      </div>
    </div>
  );
}

export function TranscodeProfileEditor({
  draft,
  canManageSystem,
  blankArguments,
  videoChoices,
  disabled: editorDisabled,
  saving,
  error,
  onChange,
  onChangeVideo,
  onChangeAudio,
  onSave,
  onCancel,
}: {
  draft: TranscodeProfileDraft;
  /** Whether the viewer may write Expert ffmpeg arguments. */
  canManageSystem: boolean;
  blankArguments: BlankArguments;
  /** What this instance's machines reported they can encode. */
  videoChoices: TranscodeVideoChoices | null;
  disabled: boolean;
  saving: boolean;
  error: string | null;
  onChange: (patch: Partial<TranscodeProfileDraft>) => void;
  onChangeVideo: (patch: Partial<VideoDraft>) => void;
  onChangeAudio: (patch: Partial<AudioDraft>) => void;
  onSave: () => void;
  onCancel: () => void;
}) {
  const t = useTranslate();
  const id = (name: string) => selectorId(EDITOR_ID, name);
  const encode = draft.kind === "ENCODE";
  const { level, video, audio } = draft;
  const simple = level === "SIMPLE";
  const expert = level === "EXPERT";
  const nameLabel = t("label.name");
  const expertAccess = transcodeExpertAccess(draft, canManageSystem);
  // An Expert profile the viewer may not edit: only its level can change.
  const disabled = editorDisabled || expertAccess.readOnly;
  const [comparing, setComparing] = useState(false);

  return (
    <TranscodeSectionCard
      id={EDITOR_ID}
      title={
        draft.id
          ? t("transcoding.profile.editTitle")
          : t("transcoding.profile.new")
      }
    >
      <div className="space-y-4 p-4 sm:p-5">
        <div>
          <div className="flex flex-wrap items-start gap-x-8 gap-y-4">
            <Field id={id("name")} label={nameLabel}>
              <Input
                className="w-72 max-w-full"
                id={id("name")}
                value={draft.name}
                maxLength={TRANSCODE_PROFILE_NAME_MAX_CHARS}
                disabled={disabled}
                onChange={(event) => onChange({ name: event.target.value })}
              />
            </Field>
            <div>
              <div className={FIELD_LABEL_CLASS}>
                <Label>{t("transcoding.field.output")}</Label>
              </div>
              <ToggleGroup
                id={id("kind")}
                label={t("transcoding.field.output")}
                value={draft.kind}
                options={TRANSCODE_PROFILE_KINDS}
                optionLabel={(kind) => t(`transcoding.profile.kind.${kind}`)}
                optionHelp={(kind) => t(`transcoding.profile.kindHelp.${kind}`)}
                disabled={disabled}
                onChange={(kind) => onChange({ kind })}
              />
            </div>
            {encode ? (
              expert ? (
                <Field
                  id={id("hardware")}
                  label={t("transcoding.field.hardware")}
                >
                  <div className="pointer-events-none opacity-50">
                    <Select value="ARGUMENTS" disabled>
                      <SelectTrigger id={id("hardware")}>
                        <SelectValue />
                      </SelectTrigger>
                      <SelectContent>
                        <SelectItem value="ARGUMENTS">
                          {t("transcoding.hardware.setByArguments")}
                        </SelectItem>
                      </SelectContent>
                    </Select>
                  </div>
                </Field>
              ) : (
                <ChoiceField
                  id={id("hardware")}
                  label={t("transcoding.field.hardware")}
                  help={t("transcoding.help.hardware")}
                  value={video.hardware}
                  options={reportedHardware(
                    videoChoices,
                    video.format,
                    video.hardware,
                  )}
                  optionLabel={(value) => t(`transcoding.hardware.${value}`)}
                  optionNote={(value) =>
                    [
                      reportedByNote(
                        videoChoices,
                        videoChoices
                          ? machinesFor(videoChoices, video.format, value)
                          : [],
                        t,
                      ),
                      ...(simple
                        ? simpleGpuNoteKeys(value).map((key) => t(key))
                        : []),
                    ]
                      .filter(Boolean)
                      .join(" ") || null
                  }
                  disabled={disabled}
                  onChange={(hardware) => onChangeVideo({ hardware })}
                />
              )
            ) : null}
          </div>
        </div>

        {encode ? (
          <div className="space-y-4 border-t border-[var(--scry-border3)] pt-4">
            <div className="flex justify-center">
              <ToggleGroup
                id={id("level")}
                label={t("transcoding.field.level")}
                value={level}
                options={TRANSCODE_LEVELS}
                optionLabel={(value) => t(`transcoding.level.${value}`)}
                optionHelp={(value) => t(`transcoding.levelHelp.${value}`)}
                optionRefusal={(value) =>
                  value === "EXPERT" && !expertAccess.offered
                    ? t("transcoding.expert.needsPermission", {
                        permission: t("permissions.MANAGE_SYSTEM_SETTINGS"),
                      })
                    : null
                }
                disabled={editorDisabled}
                onChange={(next) => onChange({ level: next })}
              />
            </div>
            <div className="space-y-4">
              <SwitchPanel
                id={id("video")}
                title={t("transcoding.profile.video")}
                help={t("transcoding.profile.videoOffHelp")}
                whenOff={t("transcoding.profile.videoCopied")}
                on={draft.videoOn}
                disabled={disabled}
                onChange={(videoOn) => onChange({ videoOn })}
              >
                {expert ? (
                  <Field
                    id={id("video-arguments")}
                    label={t("transcoding.expert.videoArguments")}
                    help={t("transcoding.expert.videoArgumentsHelp")}
                  >
                    <Textarea
                      id={id("video-arguments")}
                      aria-invalid={blankArguments === "video" || undefined}
                      aria-describedby={
                        blankArguments === "video"
                          ? id("video-arguments-blank")
                          : undefined
                      }
                      className={ARGUMENTS_CLASS}
                      rows={3}
                      spellCheck={false}
                      value={draft.videoArguments}
                      disabled={disabled}
                      onChange={(event) =>
                        onChange({ videoArguments: event.target.value })
                      }
                    />
                    {blankArguments === "video" ? (
                      <p
                        id={id("video-arguments-blank")}
                        role="alert"
                        className="mt-2 text-sm text-destructive"
                      >
                        {t("transcoding.expert.argumentsBlank")}
                      </p>
                    ) : null}
                  </Field>
                ) : (
                  <VideoFields
                    draft={draft}
                    videoChoices={videoChoices}
                    disabled={disabled}
                    onChangeVideo={onChangeVideo}
                  />
                )}
              </SwitchPanel>
              <SwitchPanel
                id={id("audio")}
                title={t("transcoding.profile.audio")}
                help={t("transcoding.profile.audioOffHelp")}
                whenOff={t("transcoding.profile.audioCopied")}
                on={draft.audioOn}
                disabled={disabled}
                onChange={(audioOn) => onChange({ audioOn })}
              >
                {expert ? (
                  <Field
                    id={id("audio-arguments")}
                    label={t("transcoding.expert.audioArguments")}
                    help={t("transcoding.expert.audioArgumentsHelp")}
                  >
                    <Textarea
                      id={id("audio-arguments")}
                      aria-invalid={blankArguments === "audio" || undefined}
                      aria-describedby={
                        blankArguments === "audio"
                          ? id("audio-arguments-blank")
                          : undefined
                      }
                      className={ARGUMENTS_CLASS}
                      rows={1}
                      spellCheck={false}
                      value={draft.audioArguments}
                      disabled={disabled}
                      onChange={(event) =>
                        onChange({ audioArguments: event.target.value })
                      }
                    />
                    {blankArguments === "audio" ? (
                      <p
                        id={id("audio-arguments-blank")}
                        role="alert"
                        className="mt-2 text-sm text-destructive"
                      >
                        {t("transcoding.expert.argumentsBlank")}
                      </p>
                    ) : null}
                  </Field>
                ) : (
                  <AudioFields
                    audio={audio}
                    simple={simple}
                    disabled={disabled}
                    onChangeAudio={onChangeAudio}
                  />
                )}
              </SwitchPanel>
              {expert && !expertAccess.readOnly ? (
                <TranscodeExpertCommand
                  key={draft.id ?? "new"}
                  idPrefix={id("expert")}
                  expert={transcodeExpertInput(draft)}
                  disabled={disabled}
                />
              ) : null}
            </div>
          </div>
        ) : (
          <FactsBlock
            id={id("applies-to")}
            title={t("transcoding.profile.appliesTo")}
            facts={[
              [
                t("transcoding.profile.blurayDiscs"),
                t("transcoding.profile.remuxDiscs"),
              ],
              [
                t("transcoding.profile.otherFiles"),
                t("transcoding.profile.otherFilesLeft"),
              ],
            ]}
          />
        )}

        <FactsBlock
          id={id("bluray")}
          title={t("transcoding.profile.blurayDiscs")}
          facts={[
            [
              t("transcoding.profile.discFirst"),
              t("transcoding.profile.discFirstValue"),
            ],
            [
              t("transcoding.profile.discThen"),
              encode
                ? t("transcoding.profile.discThenEncode")
                : t("transcoding.profile.discThenRemux"),
            ],
            [
              t("transcoding.profile.discLpcm"),
              t("transcoding.profile.discLpcmValue"),
            ],
          ]}
        />

        {error ? (
          <p id={id("error")} role="alert" className="text-sm text-destructive">
            {error}
          </p>
        ) : null}
      </div>
      <div
        className={cn(SECTION_FOOTER_CLASS, "flex flex-wrap justify-end gap-2")}
      >
        {encode && canManageSystem ? (
          <Button
            id={id("compare")}
            type="button"
            variant="outline"
            className="mr-auto max-sm:w-full"
            disabled={saving}
            onClick={() => setComparing(true)}
          >
            <ScanEye className="h-4 w-4" />
            {t("transcoding.compare.action")}
          </Button>
        ) : null}
        <Button
          id={id("cancel")}
          type="button"
          variant="secondary"
          disabled={saving}
          onClick={onCancel}
        >
          {t("label.cancel")}
        </Button>
        <Button
          id={id("save")}
          type="button"
          disabled={disabled || draft.name.trim() === ""}
          onClick={onSave}
        >
          {t("label.save")}
        </Button>
      </div>
      {comparing ? (
        <TranscodeCompareDialog
          id={id("compare-dialog")}
          draft={draft}
          onOpenChange={setComparing}
        />
      ) : null}
    </TranscodeSectionCard>
  );
}

function VideoFields({
  draft,
  videoChoices,
  disabled,
  onChangeVideo,
}: {
  draft: TranscodeProfileDraft;
  videoChoices: TranscodeVideoChoices | null;
  disabled: boolean;
  onChangeVideo: (patch: Partial<VideoDraft>) => void;
}) {
  const t = useTranslate();
  const id = (name: string) => selectorId(EDITOR_ID, name);
  const { video, level } = draft;
  const simple = level === "SIMPLE";
  const qualityLabel = t("transcoding.field.qualityScale");
  const { hardware, format } = video;
  const note = (setting: TranscodeGpuSetting, choice: string | null = null) => {
    const key = gpuNoteKey(hardware, setting, choice, format);
    return key ? t(key) : null;
  };
  // Converting to SDR names the machines that can tone map an HDR source,
  // or says none can yet.
  const toneMappers = toneMappingMachines(videoChoices);
  const sdrNote = () =>
    toneMappers === null
      ? null
      : toneMappers.length === 0
        ? t("transcoding.profile.noToneMappingMachine")
        : reportedByNote(videoChoices, toneMappers, t);
  const hdrOptions = choicesOnHardware(
    hardware,
    "hdr",
    hdrChoicesFor(level, format),
    video.hdr,
    format,
  );
  return (
    <>
      <div className="flex flex-wrap items-start gap-x-8 gap-y-4">
        <ChoiceField
          id={id("format")}
          label={t("transcoding.field.format")}
          value={video.format}
          options={reportedVideoFormats(videoChoices, video.format)}
          optionLabel={(value) => t(`transcoding.videoFormat.${value}`)}
          optionNote={(value) =>
            reportedByNote(
              videoChoices,
              videoChoices
                ? machinesFor(videoChoices, value, "PREFER_GPU")
                : [],
              t,
            )
          }
          disabled={disabled}
          onChange={(format) => onChangeVideo({ format })}
        />
        <ChoiceField
          id={id("resolution")}
          label={t("transcoding.field.resolution")}
          help={t("transcoding.help.resolution")}
          value={video.resolution}
          options={resolutionsFor(level)}
          optionLabel={(value) => t(`transcoding.resolution.${value}`)}
          disabled={disabled}
          onChange={(resolution) => onChangeVideo({ resolution })}
        />
        <ChoiceField
          id={id("hdr")}
          label={t("transcoding.field.hdr")}
          help={t("transcoding.help.hdr")}
          value={video.hdr}
          options={hdrOptions}
          optionLabel={(value) => t(`transcoding.hdr.${value}`)}
          optionNote={(value) =>
            [note("hdr", value), value === "TO_SDR" ? sdrNote() : null]
              .filter(Boolean)
              .join(" ") || null
          }
          disabled={disabled || hdrOptions.length < 2}
          onChange={(hdr) => onChangeVideo({ hdr })}
        />
        {simple ? (
          <ChoiceField
            id={id("quality")}
            label={t("transcoding.field.quality")}
            help={t("transcoding.help.simpleVideo")}
            value={video.qualityPreset}
            options={TRANSCODE_QUALITY_PRESETS}
            optionLabel={(value) => t(`transcoding.qualityPreset.${value}`)}
            disabled={disabled}
            onChange={(qualityPreset) => onChangeVideo({ qualityPreset })}
          />
        ) : (
          <Field
            id={id("quality-scale")}
            label={qualityLabel}
            help={t("transcoding.help.qualityScale")}
          >
            <div className="flex h-10 w-64 max-w-full items-center gap-3">
              <Slider
                id={id("quality-scale")}
                ariaLabel={qualityLabel}
                valueText={t("transcoding.profile.qualityValue", {
                  value: video.qualityScale,
                })}
                min={TRANSCODE_QUALITY_SCALE_MIN}
                max={TRANSCODE_QUALITY_SCALE_MAX}
                value={video.qualityScale}
                disabled={disabled}
                onValueChange={(qualityScale) =>
                  onChangeVideo({ qualityScale })
                }
                className="flex-1"
              />
              <span
                aria-hidden="true"
                className="w-5 shrink-0 text-right text-sm font-medium text-[var(--scry-ink2)]"
              >
                {video.qualityScale}
              </span>
            </div>
          </Field>
        )}
        {simple ? null : (
          <>
            <ChoiceField
              id={id("bit-depth")}
              label={t("transcoding.field.bitDepth")}
              value={video.bitDepth}
              options={choicesOnHardware(
                hardware,
                "bitDepth",
                bitDepthsFor(format),
                video.bitDepth,
                format,
              )}
              optionLabel={(value) => t(`transcoding.bitDepth.${value}`)}
              optionNote={(value) => note("bitDepth", value)}
              disabled={disabled || bitDepthsFor(format).length < 2}
              onChange={(bitDepth) => onChangeVideo({ bitDepth })}
            />
            <ChoiceField
              id={id("effort")}
              label={t("transcoding.field.effort")}
              help={joinHelp(t("transcoding.help.effort"), note("effort"))}
              value={video.effort}
              options={TRANSCODE_EFFORTS}
              optionLabel={(value) => t(`transcoding.effort.${value}`)}
              disabled={disabled}
              onChange={(effort) => onChangeVideo({ effort })}
            />
          </>
        )}
        {simple ||
        !offeredOnHardware(hardware, "byContent", null, format) ? null : (
          <div className="flex min-w-0 basis-full items-center gap-3">
            <Checkbox
              id={id("by-content")}
              checked={video.byContent}
              disabled={disabled}
              onCheckedChange={(checked) =>
                onChangeVideo({ byContent: checked === true })
              }
            />
            <span className="inline-flex items-center gap-2 text-sm">
              <Label htmlFor={id("by-content")}>
                {t("transcoding.field.byContent")}
              </Label>
              <InfoHelp
                text={
                  joinHelp(
                    t("transcoding.help.byContent"),
                    note("byContent"),
                  ) ?? ""
                }
                ariaLabel={t("transcoding.field.byContent")}
              />
            </span>
          </div>
        )}
      </div>
    </>
  );
}

function AudioFields({
  audio,
  simple,
  disabled,
  onChangeAudio,
}: {
  audio: AudioDraft;
  simple: boolean;
  disabled: boolean;
  onChangeAudio: (patch: Partial<AudioDraft>) => void;
}) {
  const t = useTranslate();
  const id = (name: string) => selectorId(EDITOR_ID, name);
  return (
    <div className="flex flex-wrap items-start gap-x-8 gap-y-4">
      <ChoiceField
        id={id("audio-action")}
        label={t("transcoding.field.audioAction")}
        help={t(`transcoding.help.audioAction.${audio.action}`, {
          format: t(`transcoding.audioFormat.${audio.format}`),
        })}
        value={audio.action}
        options={TRANSCODE_AUDIO_ACTIONS}
        optionLabel={(value) => t(`transcoding.audioAction.${value}`)}
        disabled={disabled}
        onChange={(action) => onChangeAudio({ action })}
      />
      {audioFormatsFor(audio.format).length > 1 ? (
        <ChoiceField
          id={id("audio-format")}
          label={t("transcoding.field.format")}
          value={audio.format}
          options={audioFormatsFor(audio.format)}
          optionLabel={(value) => t(`transcoding.audioFormat.${value}`)}
          disabled={disabled}
          onChange={(format) => onChangeAudio({ format })}
        />
      ) : null}
      {simple ? (
        <ChoiceField
          id={id("audio-quality")}
          label={t("transcoding.field.quality")}
          value={audio.qualityPreset}
          options={TRANSCODE_QUALITY_PRESETS}
          optionLabel={(value) => t(`transcoding.qualityPreset.${value}`)}
          disabled={disabled}
          onChange={(qualityPreset) => onChangeAudio({ qualityPreset })}
        />
      ) : (
        <>
          <ChoiceField
            id={id("audio-bitrate")}
            label={t("transcoding.field.bitratePerChannel")}
            value={audio.bitratePerChannelKbps}
            options={TRANSCODE_AUDIO_BITRATES_PER_CHANNEL_KBPS}
            optionLabel={(value) => `${value} ${t("uiText.kbps")}`}
            disabled={disabled}
            onChange={(bitratePerChannelKbps) =>
              onChangeAudio({ bitratePerChannelKbps })
            }
          />
          <ChoiceField
            id={id("audio-channels")}
            label={t("transcoding.field.channels")}
            value={audio.channels}
            options={TRANSCODE_AUDIO_CHANNELS}
            optionLabel={(value) => t(`transcoding.audioChannels.${value}`)}
            disabled={disabled}
            onChange={(channels) => onChangeAudio({ channels })}
          />
          <ChoiceField
            id={id("audio-lossless")}
            label={t("transcoding.field.lossless")}
            value={audio.lossless}
            options={TRANSCODE_LOSSLESS_AUDIO}
            optionLabel={(value) => t(`transcoding.lossless.${value}`)}
            disabled={disabled}
            onChange={(lossless) => onChangeAudio({ lossless })}
          />
          <ChoiceField
            id={id("audio-languages")}
            label={t("transcoding.field.languages")}
            value={audio.languages}
            options={TRANSCODE_AUDIO_LANGUAGES}
            optionLabel={(value) => t(`transcoding.audioLanguages.${value}`)}
            disabled={disabled}
            onChange={(languages) => onChangeAudio({ languages })}
          />
        </>
      )}
    </div>
  );
}
