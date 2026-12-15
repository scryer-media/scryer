import { Pencil, Plus, Trash2 } from "lucide-react";
import { useCallback, useEffect, useState, type ReactNode } from "react";
import { useClient } from "urql";
import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { LoadingMark } from "@/components/common/loading-mark";
import { SettingsToggleSwitch } from "@/components/common/settings-toggle-switch";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  createTranscodeProfileMutation,
  deleteTranscodeProfileMutation,
  transcodeProfilesQuery,
  updateTranscodeProfileMutation,
  type TranscodeEncoder,
  type TranscodeProfile,
} from "@/lib/graphql/transcoding";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  transcodeErrorMessage,
  transcodeFieldLabel,
} from "@/lib/utils/transcode-error-message";
import {
  FFMPEG_AUDIO_FIELDS,
  FFMPEG_VIDEO_FIELDS,
  RAV1E_NUMBER_FIELDS,
  RAV1E_TUNES,
  TRANSCODE_AUDIO_ACTIONS,
  TRANSCODE_AUDIO_BITRATES_PER_CHANNEL_KBPS,
  TRANSCODE_AUDIO_CHANNELS,
  TRANSCODE_AUDIO_LANGUAGES,
  TRANSCODE_BIT_DEPTHS,
  TRANSCODE_EFFORTS,
  TRANSCODE_ENCODERS,
  TRANSCODE_LEVELS,
  TRANSCODE_LOSSLESS_AUDIO,
  TRANSCODE_PROFILE_NAME_MAX_CHARS,
  TRANSCODE_QUALITY_PRESETS,
  TRANSCODE_QUALITY_SCALE_MAX,
  TRANSCODE_QUALITY_SCALE_MIN,
  TranscodeDraftNumberError,
  draftFromTranscodeProfile,
  emptyTranscodeProfileDraft,
  hardwareChoicesFor,
  audioFormatsFor,
  hdrChoicesFor,
  normalizeTranscodeProfileDraft,
  resolutionsFor,
  shownExpertFields,
  transcodeSettingCarriedOut,
  transcodeProfileInput,
  videoFormatsFor,
  type AudioDraft,
  type TranscodeProfileDraft,
  type VideoDraft,
} from "@/lib/utils/transcode-profile-form";

const EDITOR_ID = "settings-transcoding-profile-editor";
const QUALITY_SCALE = Array.from(
  { length: TRANSCODE_QUALITY_SCALE_MAX - TRANSCODE_QUALITY_SCALE_MIN + 1 },
  (_, index) => TRANSCODE_QUALITY_SCALE_MIN + index,
);
/** Free-text expert settings, which take a wider field. */
const EXPERT_TEXT_FIELDS = new Set([
  "encoderParams",
  "extraArgs",
  "loudness",
  "trackRule",
]);

/** The select value for "leave it to the encoder"; a select item cannot be empty. */
const ENCODER_DEFAULT = "ENCODER_DEFAULT";

type ProfilesResult = {
  transcodeProfiles?: TranscodeProfile[] | null;
  transcodeProfileEncoders?: TranscodeEncoder[] | null;
};

function Field({
  id,
  label,
  help,
  children,
}: {
  id: string;
  label: string;
  help?: string;
  children: ReactNode;
}) {
  return (
    <div className="space-y-1.5">
      <Label htmlFor={id}>{label}</Label>
      {children}
      {help ? (
        <p className="max-w-[560px] text-xs text-muted-foreground">{help}</p>
      ) : null}
    </div>
  );
}

/** A select over a fixed set of values, each labelled `${labelPrefix}.${value}`. */
function ChoiceField<T extends string | number>({
  id,
  label,
  help,
  value,
  options,
  optionLabel,
  disabled,
  onChange,
}: {
  id: string;
  label: string;
  help?: string;
  value: T;
  options: readonly T[];
  optionLabel: (value: T) => string;
  disabled: boolean;
  onChange: (value: T) => void;
}) {
  return (
    <Field id={id} label={label} help={help}>
      <Select
        value={String(value)}
        disabled={disabled || options.length < 2}
        onValueChange={(next) => {
          const match = options.find((option) => String(option) === next);
          if (match !== undefined) onChange(match);
        }}
      >
        <SelectTrigger id={id} className="max-w-[420px]">
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          {options.map((option) => (
            <SelectItem
              key={String(option)}
              id={selectorId(id, "option", String(option))}
              value={String(option)}
            >
              {optionLabel(option)}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
    </Field>
  );
}

function ExpertTextField({
  id,
  name,
  value,
  disabled,
  onChange,
}: {
  id: string;
  name: string;
  value: string;
  disabled: boolean;
  onChange: (value: string) => void;
}) {
  const t = useTranslate();
  return (
    <div
      className={
        EXPERT_TEXT_FIELDS.has(name)
          ? "space-y-1.5 sm:col-span-2"
          : "space-y-1.5"
      }
    >
      <Label htmlFor={id}>{t(`transcoding.expert.${name}`)}</Label>
      <Input
        id={id}
        value={value}
        disabled={disabled}
        className="font-mono text-xs"
        onChange={(event) => onChange(event.target.value)}
      />
    </div>
  );
}

function profileSummary(
  profile: TranscodeProfile,
  t: ReturnType<typeof useTranslate>,
): string {
  const video = profile.video
    ? `${t(`transcoding.videoFormat.${profile.video.format}`)} · ${t(
        `transcoding.resolution.${profile.video.resolution}`,
      )}`
    : t("transcoding.profile.videoCopied");
  const audio = profile.audio
    ? t(`transcoding.audioFormat.${profile.audio.format}`)
    : t("transcoding.profile.audioCopied");
  return `${video} · ${audio}`;
}

/** The saved transcode profiles, and the editor for one. */
export function TranscodeProfilesPane({ canManage }: { canManage: boolean }) {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const [profiles, setProfiles] = useState<TranscodeProfile[] | null>(null);
  // The encoders this host offers a new profile; all of them until loaded.
  const [encodersOffered, setEncodersOffered] =
    useState<readonly TranscodeEncoder[]>(TRANSCODE_ENCODERS);
  const [loading, setLoading] = useState(true);
  const [draft, setDraft] = useState<TranscodeProfileDraft | null>(null);
  const [saving, setSaving] = useState(false);
  const [editorError, setEditorError] = useState<string | null>(null);
  const [deleting, setDeleting] = useState<TranscodeProfile | null>(null);

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const { data, error } = await client
        .query<ProfilesResult>(
          transcodeProfilesQuery,
          {},
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (error) throw error;
      setProfiles(data?.transcodeProfiles ?? []);
      setEncodersOffered(data?.transcodeProfileEncoders ?? TRANSCODE_ENCODERS);
    } catch (error) {
      setGlobalStatus(
        transcodeErrorMessage(error, t, t("status.failedToLoad")),
        {
          level: "ERROR",
        },
      );
    } finally {
      setLoading(false);
    }
  }, [client, setGlobalStatus, t]);

  useEffect(() => {
    void load();
  }, [load]);

  const change = (patch: Partial<TranscodeProfileDraft>) =>
    setDraft((current) =>
      current
        ? normalizeTranscodeProfileDraft({ ...current, ...patch })
        : current,
    );
  const changeVideo = (patch: Partial<VideoDraft>) =>
    setDraft((current) =>
      current
        ? normalizeTranscodeProfileDraft({
            ...current,
            video: { ...current.video, ...patch },
          })
        : current,
    );
  const changeAudio = (patch: Partial<AudioDraft>) =>
    setDraft((current) =>
      current
        ? normalizeTranscodeProfileDraft({
            ...current,
            audio: { ...current.audio, ...patch },
          })
        : current,
    );

  const save = async () => {
    if (!draft) return;
    let input: Record<string, unknown>;
    try {
      input = transcodeProfileInput(draft);
    } catch (error) {
      if (error instanceof TranscodeDraftNumberError) {
        setEditorError(
          t("transcoding.profile.notWholeNumber", {
            field: transcodeFieldLabel(error.field, t),
          }),
        );
        return;
      }
      throw error;
    }
    setSaving(true);
    setEditorError(null);
    try {
      const editing = draft.id;
      const { data, error } = editing
        ? await client
            .mutation<{ updateTranscodeProfile?: TranscodeProfile | null }>(
              updateTranscodeProfileMutation,
              { id: editing, input },
            )
            .toPromise()
        : await client
            .mutation<{ createTranscodeProfile?: TranscodeProfile | null }>(
              createTranscodeProfileMutation,
              { input },
            )
            .toPromise();
      if (error) throw error;
      const saved =
        (
          data as
            { updateTranscodeProfile?: TranscodeProfile | null } | undefined
        )?.updateTranscodeProfile ??
        (
          data as
            { createTranscodeProfile?: TranscodeProfile | null } | undefined
        )?.createTranscodeProfile ??
        null;
      if (saved) {
        setProfiles((current) =>
          [
            ...(current ?? []).filter((profile) => profile.id !== saved.id),
            saved,
          ].sort((a, b) => a.name.localeCompare(b.name)),
        );
      }
      setDraft(null);
      setGlobalStatus(t("transcoding.profile.saved"), { level: "SUCCESS" });
    } catch (error) {
      setEditorError(
        transcodeErrorMessage(error, t, t("status.failedToUpdate")),
      );
    } finally {
      setSaving(false);
    }
  };

  const remove = async () => {
    if (!deleting) return;
    setSaving(true);
    try {
      const { error } = await client
        .mutation(deleteTranscodeProfileMutation, { id: deleting.id })
        .toPromise();
      if (error) throw error;
      const removedId = deleting.id;
      setProfiles((current) =>
        (current ?? []).filter((profile) => profile.id !== removedId),
      );
      setDeleting(null);
    } catch (error) {
      setDeleting(null);
      setGlobalStatus(
        transcodeErrorMessage(error, t, t("status.failedToUpdate")),
        { level: "ERROR" },
      );
    } finally {
      setSaving(false);
    }
  };

  if (loading || !profiles) {
    return (
      <div className="flex items-center gap-2 text-sm text-muted-foreground">
        <LoadingMark className="h-4 w-4" />
        {t("label.loading")}
      </div>
    );
  }

  const disabled = !canManage || saving;

  return (
    <section
      id="settings-transcoding-profiles"
      className="max-w-[960px] space-y-4"
    >
      <div className="flex flex-wrap items-start justify-between gap-3">
        <p className="max-w-[640px] text-sm text-muted-foreground">
          {t("transcoding.profile.intro")}
        </p>
        {draft ? null : (
          <Button
            id="settings-transcoding-new-profile"
            type="button"
            size="sm"
            disabled={disabled}
            onClick={() => {
              setEditorError(null);
              setDraft(emptyTranscodeProfileDraft());
            }}
          >
            <Plus className="h-4 w-4" />
            {t("transcoding.profile.new")}
          </Button>
        )}
      </div>

      {draft ? (
        <ProfileEditor
          draft={draft}
          encoders={TRANSCODE_ENCODERS.filter(
            (encoder) =>
              encodersOffered.includes(encoder) ||
              // A saved profile keeps the encoder it already has.
              profiles?.find((profile) => profile.id === draft.id)?.encoder ===
                encoder,
          )}
          disabled={disabled}
          saving={saving}
          error={editorError}
          onChange={change}
          onChangeVideo={changeVideo}
          onChangeAudio={changeAudio}
          onSave={() => void save()}
          onCancel={() => {
            setDraft(null);
            setEditorError(null);
          }}
        />
      ) : profiles.length === 0 ? (
        <p
          id="settings-transcoding-no-profiles"
          className="text-sm text-muted-foreground"
        >
          {t("transcoding.profile.empty")}
        </p>
      ) : (
        <ul className="divide-y divide-border rounded-md border border-border">
          {profiles.map((profile) => {
            const idPrefix = selectorId(
              "settings-transcoding-profile",
              profile.id,
            );
            return (
              <li
                key={profile.id}
                id={idPrefix}
                data-profile-name={profile.name}
                className="flex flex-wrap items-center justify-between gap-3 px-4 py-3"
              >
                <div className="min-w-0 space-y-0.5">
                  <p className="font-medium text-foreground">{profile.name}</p>
                  <p className="text-xs text-muted-foreground">
                    {t(`transcoding.encoder.${profile.encoder}`)} ·{" "}
                    {t(`transcoding.level.${profile.level}`)} ·{" "}
                    {profileSummary(profile, t)}
                  </p>
                </div>
                <div className="flex gap-1">
                  <Button
                    id={selectorId(idPrefix, "edit")}
                    type="button"
                    variant="ghost"
                    size="sm"
                    disabled={disabled}
                    onClick={() => {
                      setEditorError(null);
                      setDraft(draftFromTranscodeProfile(profile));
                    }}
                  >
                    <Pencil className="h-4 w-4" />
                    {t("label.edit")}
                  </Button>
                  <Button
                    id={selectorId(idPrefix, "delete")}
                    type="button"
                    variant="ghost"
                    size="sm"
                    disabled={disabled}
                    onClick={() => setDeleting(profile)}
                  >
                    <Trash2 className="h-4 w-4" />
                    {t("label.delete")}
                  </Button>
                </div>
              </li>
            );
          })}
        </ul>
      )}

      <ConfirmDialog
        open={deleting !== null}
        title={t("transcoding.profile.deleteTitle", {
          name: deleting?.name ?? "",
        })}
        description={t("transcoding.profile.deleteHelp")}
        confirmLabel={t("label.delete")}
        cancelLabel={t("label.cancel")}
        contentId="settings-transcoding-profile-delete"
        confirmButtonId="settings-transcoding-profile-delete-confirm"
        isBusy={saving}
        onConfirm={remove}
        onCancel={() => setDeleting(null)}
      />
    </section>
  );
}

function ProfileEditor({
  draft,
  encoders,
  disabled,
  saving,
  error,
  onChange,
  onChangeVideo,
  onChangeAudio,
  onSave,
  onCancel,
}: {
  draft: TranscodeProfileDraft;
  encoders: readonly TranscodeEncoder[];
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
  const { encoder, level, video, audio } = draft;
  const simple = level === "SIMPLE";
  const expert = level === "EXPERT";
  const inScryer = encoder === "IN_SCRYER";
  const id = (...parts: string[]) => selectorId(EDITOR_ID, ...parts);
  // A setting with one choice is not offered as a picker; a saved value no
  // transcode carries out adds its own choice, so it can be changed.
  const resolutions = resolutionsFor(level, video.resolution);
  const audioFormats = audioFormatsFor(audio.format);

  return (
    <form
      id={EDITOR_ID}
      className="space-y-6 rounded-md border border-border p-4"
      onSubmit={(event) => {
        event.preventDefault();
        onSave();
      }}
    >
      <h2 className="text-sm font-semibold text-foreground">
        {draft.id
          ? t("transcoding.profile.edit")
          : t("transcoding.profile.new")}
      </h2>

      <div className="grid gap-4 sm:grid-cols-2">
        {/* With one encoder on offer there is nothing to choose. */}
        {encoders.length > 1 ? (
          <ChoiceField
            id={id("encoder")}
            label={t("transcoding.field.encoder")}
            help={t(`transcoding.encoderHelp.${encoder}`)}
            value={encoder}
            options={encoders}
            optionLabel={(value) => t(`transcoding.encoder.${value}`)}
            disabled={disabled}
            onChange={(value) => onChange({ encoder: value })}
          />
        ) : null}
        <Field id={id("name")} label={t("label.name")}>
          <Input
            id={id("name")}
            value={draft.name}
            maxLength={TRANSCODE_PROFILE_NAME_MAX_CHARS}
            disabled={disabled}
            onChange={(event) => onChange({ name: event.target.value })}
          />
        </Field>
        <ChoiceField
          id={id("level")}
          label={t("transcoding.field.level")}
          help={t(`transcoding.levelHelp.${level}`)}
          value={level}
          options={TRANSCODE_LEVELS}
          optionLabel={(value) => t(`transcoding.level.${value}`)}
          disabled={disabled}
          onChange={(value) => onChange({ level: value })}
        />
      </div>

      {!draft.videoOn && !draft.audioOn ? (
        <p className="text-sm text-muted-foreground">
          {t("transcoding.profile.remux")}
        </p>
      ) : null}

      <fieldset className="space-y-4 border-t border-border pt-4">
        <div className="flex items-center justify-between gap-3">
          <legend className="text-sm font-semibold text-foreground">
            {t("transcoding.profile.video")}
          </legend>
          <SettingsToggleSwitch
            id={id("video-on")}
            checked={draft.videoOn}
            disabled={disabled}
            onChange={(videoOn) => onChange({ videoOn })}
          />
        </div>
        {!draft.videoOn ? (
          <p className="text-sm text-muted-foreground">
            {t("transcoding.profile.videoCopied")}
          </p>
        ) : (
          <div className="grid gap-4 sm:grid-cols-2">
            <ChoiceField
              id={id("video-format")}
              label={t("transcoding.field.format")}
              value={video.format}
              options={videoFormatsFor(encoder)}
              optionLabel={(value) => t(`transcoding.videoFormat.${value}`)}
              disabled={disabled}
              onChange={(format) => onChangeVideo({ format })}
            />
            {resolutions.length > 1 ? (
              <ChoiceField
                id={id("video-resolution")}
                label={t("transcoding.field.resolution")}
                help={t("transcoding.help.resolution")}
                value={video.resolution}
                options={resolutions}
                optionLabel={(value) => t(`transcoding.resolution.${value}`)}
                disabled={disabled}
                onChange={(resolution) => onChangeVideo({ resolution })}
              />
            ) : (
              <p className="text-sm text-muted-foreground sm:col-span-2">
                {t("transcoding.help.resolution")}
              </p>
            )}
            {simple ? (
              <ChoiceField
                id={id("video-quality")}
                label={t("transcoding.field.quality")}
                value={video.qualityPreset}
                options={TRANSCODE_QUALITY_PRESETS}
                optionLabel={(value) => t(`transcoding.qualityPreset.${value}`)}
                disabled={disabled}
                onChange={(qualityPreset) => onChangeVideo({ qualityPreset })}
              />
            ) : (
              <>
                <ChoiceField
                  id={id("video-quality-scale")}
                  label={t("transcoding.field.qualityScale")}
                  help={t("transcoding.help.qualityScale")}
                  value={video.qualityScale}
                  options={QUALITY_SCALE}
                  optionLabel={(value) => String(value)}
                  disabled={disabled}
                  onChange={(qualityScale) => onChangeVideo({ qualityScale })}
                />
                <ChoiceField
                  id={id("video-hdr")}
                  label={t("transcoding.field.hdr")}
                  value={video.hdr}
                  options={hdrChoicesFor(level, video.hdr)}
                  optionLabel={(value) => t(`transcoding.hdr.${value}`)}
                  disabled={disabled}
                  onChange={(hdr) => onChangeVideo({ hdr })}
                />
                <ChoiceField
                  id={id("video-bit-depth")}
                  label={t("transcoding.field.bitDepth")}
                  value={video.bitDepth}
                  options={TRANSCODE_BIT_DEPTHS}
                  optionLabel={(value) => t(`transcoding.bitDepth.${value}`)}
                  disabled={disabled}
                  onChange={(bitDepth) => onChangeVideo({ bitDepth })}
                />
                <ChoiceField
                  id={id("video-effort")}
                  label={t("transcoding.field.effort")}
                  help={t("transcoding.help.effort")}
                  value={video.effort}
                  options={TRANSCODE_EFFORTS}
                  optionLabel={(value) => t(`transcoding.effort.${value}`)}
                  disabled={disabled}
                  onChange={(effort) => onChangeVideo({ effort })}
                />
                {inScryer ? null : (
                  <ChoiceField
                    id={id("video-hardware")}
                    label={t("transcoding.field.hardware")}
                    value={video.hardware}
                    options={hardwareChoicesFor(encoder, level)}
                    optionLabel={(value) => t(`transcoding.hardware.${value}`)}
                    disabled={disabled}
                    onChange={(hardware) => onChangeVideo({ hardware })}
                  />
                )}
                {expert ? null : (
                  <div className="space-y-1 sm:col-span-2">
                    <label className="flex items-center gap-2 text-sm">
                      <Checkbox
                        id={id("video-by-content")}
                        checked={video.byContent}
                        disabled={disabled}
                        onCheckedChange={(checked) =>
                          onChangeVideo({ byContent: checked === true })
                        }
                      />
                      {t("transcoding.field.byContent")}
                    </label>
                    <p className="text-xs text-muted-foreground">
                      {t("transcoding.help.byContent")}
                    </p>
                  </div>
                )}
              </>
            )}
            {simple ? (
              <p className="text-xs text-muted-foreground sm:col-span-2">
                {t("transcoding.help.simpleVideo")}
              </p>
            ) : null}
          </div>
        )}
        {draft.videoOn && expert ? (
          <div className="space-y-3 rounded-md bg-muted/30 p-3">
            <h3 className="text-xs font-semibold uppercase tracking-wide text-muted-foreground">
              {inScryer
                ? t("transcoding.field.rav1e")
                : t("transcoding.field.ffmpegVideo")}
            </h3>
            <p className="text-xs text-muted-foreground">
              {t("transcoding.help.expertBlank")}
            </p>
            {inScryer ? (
              <div className="grid gap-3 sm:grid-cols-2">
                {RAV1E_NUMBER_FIELDS.map((name) => (
                  <ExpertTextField
                    key={name}
                    id={id("rav1e", name)}
                    name={name}
                    value={video.rav1e[name]}
                    disabled={disabled}
                    onChange={(value) =>
                      onChangeVideo({
                        rav1e: { ...video.rav1e, [name]: value },
                      })
                    }
                  />
                ))}
                <ChoiceField<string>
                  id={id("rav1e", "tune")}
                  label={t("transcoding.expert.tune")}
                  value={video.rav1eTune || ENCODER_DEFAULT}
                  options={[ENCODER_DEFAULT, ...RAV1E_TUNES]}
                  optionLabel={(value) =>
                    value === ENCODER_DEFAULT
                      ? t("transcoding.expert.encoderDefault")
                      : t(`transcoding.rav1eTune.${value}`)
                  }
                  disabled={disabled}
                  onChange={(value) =>
                    onChangeVideo({
                      rav1eTune:
                        value === ENCODER_DEFAULT
                          ? ""
                          : (value as VideoDraft["rav1eTune"]),
                    })
                  }
                />
                <label className="flex items-center gap-2 text-sm">
                  <Checkbox
                    id={id("rav1e", "low-latency")}
                    checked={video.rav1eLowLatency}
                    disabled={disabled}
                    onCheckedChange={(checked) =>
                      onChangeVideo({ rav1eLowLatency: checked === true })
                    }
                  />
                  {t("transcoding.expert.lowLatency")}
                </label>
              </div>
            ) : (
              <div className="grid gap-3 sm:grid-cols-2">
                {shownExpertFields(
                  "video.ffmpeg",
                  FFMPEG_VIDEO_FIELDS,
                  video.ffmpeg,
                ).map((name) => (
                  <ExpertTextField
                    key={name}
                    id={id("ffmpeg-video", name)}
                    name={name}
                    value={video.ffmpeg[name]}
                    disabled={disabled}
                    onChange={(value) =>
                      onChangeVideo({
                        ffmpeg: { ...video.ffmpeg, [name]: value },
                      })
                    }
                  />
                ))}
                {transcodeSettingCarriedOut("video.ffmpeg.deinterlace") ||
                video.deinterlace ? (
                  <label className="flex items-center gap-2 text-sm">
                    <Checkbox
                      id={id("ffmpeg-video", "deinterlace")}
                      checked={video.deinterlace}
                      disabled={disabled}
                      onCheckedChange={(checked) =>
                        onChangeVideo({ deinterlace: checked === true })
                      }
                    />
                    {t("transcoding.expert.deinterlace")}
                  </label>
                ) : null}
              </div>
            )}
          </div>
        ) : null}
      </fieldset>

      <fieldset className="space-y-4 border-t border-border pt-4">
        <div className="flex items-center justify-between gap-3">
          <legend className="text-sm font-semibold text-foreground">
            {t("transcoding.profile.audio")}
          </legend>
          <SettingsToggleSwitch
            id={id("audio-on")}
            checked={draft.audioOn}
            disabled={disabled}
            onChange={(audioOn) => onChange({ audioOn })}
          />
        </div>
        {!draft.audioOn ? (
          <p className="text-sm text-muted-foreground">
            {t("transcoding.profile.audioCopied")}
          </p>
        ) : (
          <div className="grid gap-4 sm:grid-cols-2">
            <ChoiceField
              id={id("audio-action")}
              label={t("transcoding.field.audioAction")}
              value={audio.action}
              options={TRANSCODE_AUDIO_ACTIONS}
              optionLabel={(value) => t(`transcoding.audioAction.${value}`)}
              disabled={disabled}
              onChange={(action) => onChangeAudio({ action })}
            />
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
                {audioFormats.length > 1 ? (
                  <ChoiceField
                    id={id("audio-format")}
                    label={t("transcoding.field.format")}
                    value={audio.format}
                    options={audioFormats}
                    optionLabel={(value) =>
                      t(`transcoding.audioFormat.${value}`)
                    }
                    disabled={disabled}
                    onChange={(format) => onChangeAudio({ format })}
                  />
                ) : (
                  <p className="text-sm text-muted-foreground sm:col-span-2">
                    {t("transcoding.help.audioOpus")}
                  </p>
                )}
                <ChoiceField<number>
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
                  optionLabel={(value) =>
                    t(`transcoding.audioChannels.${value}`)
                  }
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
                  optionLabel={(value) =>
                    t(`transcoding.audioLanguages.${value}`)
                  }
                  disabled={disabled}
                  onChange={(languages) => onChangeAudio({ languages })}
                />
              </>
            )}
          </div>
        )}
        {draft.audioOn && expert && !inScryer ? (
          <div className="space-y-3 rounded-md bg-muted/30 p-3">
            <h3 className="text-xs font-semibold uppercase tracking-wide text-muted-foreground">
              {t("transcoding.field.ffmpegAudio")}
            </h3>
            <p className="text-xs text-muted-foreground">
              {t("transcoding.help.expertBlank")}
            </p>
            <div className="grid gap-3 sm:grid-cols-2">
              {shownExpertFields(
                "audio.ffmpeg",
                FFMPEG_AUDIO_FIELDS,
                audio.ffmpeg,
              ).map((name) => (
                <ExpertTextField
                  key={name}
                  id={id("ffmpeg-audio", name)}
                  name={name}
                  value={audio.ffmpeg[name]}
                  disabled={disabled}
                  onChange={(value) =>
                    onChangeAudio({
                      ffmpeg: { ...audio.ffmpeg, [name]: value },
                    })
                  }
                />
              ))}
            </div>
          </div>
        ) : null}
      </fieldset>

      <p className="text-xs text-muted-foreground">
        {t("transcoding.profile.mkvNote")}
      </p>

      {error ? (
        <p id={id("error")} role="alert" className="text-sm text-destructive">
          {error}
        </p>
      ) : null}

      <div className="flex gap-2">
        <Button id={id("save")} type="submit" disabled={disabled}>
          {saving ? t("label.saving") : t("label.save")}
        </Button>
        <Button
          id={id("cancel")}
          type="button"
          variant="ghost"
          disabled={saving}
          onClick={onCancel}
        >
          {t("label.cancel")}
        </Button>
      </div>
    </form>
  );
}
