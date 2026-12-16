import { Edit, Plus, Trash2 } from "lucide-react";
import { Fragment, useCallback, useEffect, useState } from "react";
import { Link } from "react-router";
import { useClient } from "urql";
import { AddNewButton } from "@/components/common/add-new-button";
import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { LoadingMark } from "@/components/common/loading-mark";
import { IconButton } from "@/components/ui/icon-button";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  createTranscodeProfileMutation,
  deleteTranscodeProfileMutation,
  transcodeProfilesQuery,
  updateTranscodeProfileMutation,
  type TranscodeEncoder,
  type TranscodeProfile,
  type TranscodeProfileRow,
  type TranscodeProfileUser,
} from "@/lib/graphql/transcoding";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  lifecycleRuleEditPath,
  qualityProfileEditPath,
} from "@/lib/utils/routing";
import { transcodeErrorMessage } from "@/lib/utils/transcode-error-message";
import {
  TRANSCODE_ENCODERS,
  draftFromTranscodeProfile,
  effectiveTranscodeProfileDraft,
  emptyTranscodeProfileDraft,
  transcodeAudioSummary,
  transcodeDraftChanged,
  transcodeProfileInput,
  transcodeVideoSummary,
  type AudioDraft,
  type TranscodeProfileDraft,
  type VideoDraft,
} from "@/lib/utils/transcode-profile-form";
import {
  TranscodeProfileEditor,
  type BlankArguments,
} from "./transcode-profile-editor";

const SECTION_CLASS =
  "overflow-hidden rounded-[14px] border border-[var(--scry-border)] bg-[var(--scry-surf)] shadow-[0_10px_24px_rgba(0,0,0,0.16)]";
const SECTION_HEAD_CLASS =
  "border-b border-[var(--scry-border3)] bg-[linear-gradient(180deg,rgba(255,255,255,0.035),rgba(255,255,255,0))] px-4 py-3";
const HEAD_ROW_CLASS =
  "border-[var(--scry-border3)] bg-[var(--scry-inset)] hover:bg-[var(--scry-inset)]";
const HEAD_CELL_CLASS = "font-semibold text-[var(--scry-muted3)]";
const ROW_CLASS =
  "border-[var(--scry-border3)] hover:bg-[var(--scry-rowHover)]";
const USER_LINK_CLASS =
  "text-[var(--scry-accent-text)] underline-offset-4 hover:underline";

type ProfilesResult = {
  transcodeProfiles?: TranscodeProfileRow[] | null;
  transcodeProfileEncoders?: TranscodeEncoder[] | null;
};

function UserLinks({
  users,
  pathOf,
}: {
  users: readonly TranscodeProfileUser[];
  pathOf: (id: string) => string;
}) {
  return users.map((user, index) => (
    <Fragment key={user.id}>
      {index > 0 ? ", " : null}
      <Link to={pathOf(user.id)} className={USER_LINK_CLASS}>
        {user.name}
      </Link>
    </Fragment>
  ));
}

function UsedBy({ usedBy }: { usedBy: TranscodeProfileRow["usedBy"] }) {
  const t = useTranslate();
  const { qualityProfiles, rules } = usedBy;
  if (qualityProfiles.length === 0 && rules.length === 0) {
    return (
      <span className="text-muted-foreground">
        {t("transcoding.profile.notUsed")}
      </span>
    );
  }
  return (
    <div className="space-y-1">
      {qualityProfiles.length > 0 ? (
        <div>
          <UserLinks users={qualityProfiles} pathOf={qualityProfileEditPath} />
        </div>
      ) : null}
      {rules.length > 0 ? (
        <div className="text-xs text-muted-foreground">
          {t("transcoding.profile.rules")}{" "}
          <UserLinks users={rules} pathOf={lifecycleRuleEditPath} />
        </div>
      ) : null}
    </div>
  );
}

export function TranscodeProfilesPane({ canManage }: { canManage: boolean }) {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const [profiles, setProfiles] = useState<TranscodeProfileRow[] | null>(null);
  // The encoders this host offers a new profile; all of them until loaded.
  const [encodersOffered, setEncodersOffered] =
    useState<readonly TranscodeEncoder[]>(TRANSCODE_ENCODERS);
  const [loading, setLoading] = useState(true);
  const [draft, setDraft] = useState<TranscodeProfileDraft | null>(null);
  // The draft as the editor opened it, to tell whether it was changed.
  const [draftStart, setDraftStart] = useState<TranscodeProfileDraft | null>(
    null,
  );
  // A draft waiting for the open one's changes to be discarded.
  const [pendingDraft, setPendingDraft] =
    useState<TranscodeProfileDraft | null>(null);
  const [blankArguments, setBlankArguments] = useState<BlankArguments>(null);
  const [saving, setSaving] = useState(false);
  const [editorError, setEditorError] = useState<string | null>(null);
  const [deleting, setDeleting] = useState<TranscodeProfile | null>(null);

  const load = useCallback(async () => {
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
        { level: "ERROR" },
      );
    } finally {
      setLoading(false);
    }
  }, [client, setGlobalStatus, t]);

  useEffect(() => {
    void load();
  }, [load]);

  // The stored draft keeps every level's values; the editor and the input
  // read it through `effectiveTranscodeProfileDraft`.
  const change = (patch: Partial<TranscodeProfileDraft>) => {
    setBlankArguments(null);
    setDraft((current) => (current ? { ...current, ...patch } : current));
  };
  const changeVideo = (patch: Partial<VideoDraft>) =>
    setDraft((current) =>
      current ? { ...current, video: { ...current.video, ...patch } } : current,
    );
  const changeAudio = (patch: Partial<AudioDraft>) =>
    setDraft((current) =>
      current ? { ...current, audio: { ...current.audio, ...patch } } : current,
    );

  const showEditor = (next: TranscodeProfileDraft | null) => {
    setEditorError(null);
    setBlankArguments(null);
    setDraft(next);
    setDraftStart(next);
  };
  const openEditor = (next: TranscodeProfileDraft) => {
    if (draft && draftStart && transcodeDraftChanged(draftStart, draft)) {
      setPendingDraft(next);
      return;
    }
    showEditor(next);
  };

  const save = async () => {
    if (!draft) return;
    const built = transcodeProfileInput(draft);
    if (!built.ok) {
      setBlankArguments(
        built.problem === "VIDEO_ARGUMENTS_BLANK"
          ? "video"
          : built.problem === "AUDIO_ARGUMENTS_BLANK"
            ? "audio"
            : null,
      );
      // A blank Expert side is named at its field.
      setEditorError(
        built.problem === "NOTHING_ENCODED"
          ? t("transcoding.profile.nothingEncoded")
          : null,
      );
      return;
    }
    setSaving(true);
    setEditorError(null);
    try {
      const { error } = draft.id
        ? await client
            .mutation(updateTranscodeProfileMutation, {
              id: draft.id,
              input: built.input,
            })
            .toPromise()
        : await client
            .mutation(createTranscodeProfileMutation, { input: built.input })
            .toPromise();
      if (error) throw error;
      showEditor(null);
      setGlobalStatus(t("transcoding.profile.saved"), { level: "SUCCESS" });
      // What uses each profile is only in the table's query.
      await load();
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
      // The profile being edited is gone; so is its editor.
      if (draft?.id === removedId) showEditor(null);
      if (pendingDraft?.id === removedId) setPendingDraft(null);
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
    <div id="settings-transcoding-profiles" className="space-y-4">
      <section className={SECTION_CLASS}>
        <div className={SECTION_HEAD_CLASS}>
          <h2 className="inline-flex items-center gap-2 text-[15px] font-semibold text-[var(--scry-ink2)]">
            {t("transcoding.profile.title")}
          </h2>
        </div>
        <Table id="settings-transcoding-profiles-table">
          <TableHeader>
            <TableRow className={HEAD_ROW_CLASS}>
              <TableHead className={HEAD_CELL_CLASS}>
                {t("label.name")}
              </TableHead>
              <TableHead className={HEAD_CELL_CLASS}>
                {t("transcoding.field.encoder")}
              </TableHead>
              <TableHead className={HEAD_CELL_CLASS}>
                {t("transcoding.field.level")}
              </TableHead>
              <TableHead className={HEAD_CELL_CLASS}>
                {t("transcoding.profile.video")}
              </TableHead>
              <TableHead className={HEAD_CELL_CLASS}>
                {t("transcoding.profile.audio")}
              </TableHead>
              <TableHead className={HEAD_CELL_CLASS}>
                {t("transcoding.profile.usedBy")}
              </TableHead>
              <TableHead className={`${HEAD_CELL_CLASS} w-28 text-right`}>
                {t("label.actions")}
              </TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {profiles.length === 0 ? (
              <TableRow className={ROW_CLASS}>
                <TableCell
                  id="settings-transcoding-no-profiles"
                  colSpan={7}
                  className="py-6 text-center text-muted-foreground"
                >
                  {t("transcoding.profile.empty")}
                </TableCell>
              </TableRow>
            ) : (
              profiles.map((profile) => {
                const idPrefix = selectorId(
                  "settings-transcoding-profile",
                  profile.id,
                );
                return (
                  <TableRow
                    key={profile.id}
                    id={idPrefix}
                    data-profile-name={profile.name}
                    className={ROW_CLASS}
                  >
                    <TableCell className="font-medium text-[var(--scry-ink2)]">
                      {profile.name}
                    </TableCell>
                    <TableCell>
                      {t(`transcoding.encoder.${profile.encoder}`)}
                    </TableCell>
                    <TableCell>
                      {profile.level
                        ? t(`transcoding.level.${profile.level}`)
                        : null}
                    </TableCell>
                    <TableCell className="whitespace-normal">
                      {transcodeVideoSummary(profile, t)}
                    </TableCell>
                    <TableCell className="whitespace-normal">
                      {transcodeAudioSummary(profile, t)}
                    </TableCell>
                    <TableCell className="whitespace-normal">
                      <UsedBy usedBy={profile.usedBy} />
                    </TableCell>
                    <TableCell className="text-right">
                      <div className="flex justify-end gap-2">
                        <IconButton
                          id={selectorId(idPrefix, "edit")}
                          label={t("label.edit")}
                          tone="edit"
                          disabled={disabled}
                          onClick={() =>
                            openEditor(draftFromTranscodeProfile(profile))
                          }
                        >
                          <Edit className="h-4 w-4" />
                        </IconButton>
                        <IconButton
                          id={selectorId(idPrefix, "delete")}
                          label={t("label.delete")}
                          tone="delete"
                          disabled={disabled}
                          onClick={() => setDeleting(profile)}
                        >
                          <Trash2 className="h-4 w-4" />
                        </IconButton>
                      </div>
                    </TableCell>
                  </TableRow>
                );
              })
            )}
          </TableBody>
        </Table>
      </section>

      {draft ? (
        <TranscodeProfileEditor
          draft={effectiveTranscodeProfileDraft(draft)}
          blankArguments={blankArguments}
          encoders={TRANSCODE_ENCODERS.filter(
            (encoder) =>
              encodersOffered.includes(encoder) ||
              // A saved profile keeps the encoder it already has.
              profiles.find((profile) => profile.id === draft.id)?.encoder ===
                encoder,
          )}
          disabled={disabled}
          saving={saving}
          error={editorError}
          onChange={change}
          onChangeVideo={changeVideo}
          onChangeAudio={changeAudio}
          onSave={() => void save()}
          onCancel={() => showEditor(null)}
        />
      ) : (
        <div className="flex justify-center">
          <AddNewButton
            id="settings-transcoding-new-profile"
            icon={Plus}
            label={t("transcoding.profile.new")}
            disabled={disabled}
            onClick={() => openEditor(emptyTranscodeProfileDraft())}
          />
        </div>
      )}

      <ConfirmDialog
        open={pendingDraft !== null}
        title={t("transcoding.profile.confirmDiscardTitle")}
        description={t("transcoding.profile.confirmDiscardDescription")}
        confirmLabel={t("label.discard")}
        cancelLabel={t("label.cancel")}
        contentId="settings-transcoding-profile-discard"
        confirmButtonId="settings-transcoding-profile-discard-confirm"
        cancelButtonId="settings-transcoding-profile-discard-cancel"
        onConfirm={() => {
          showEditor(pendingDraft);
          setPendingDraft(null);
        }}
        onCancel={() => setPendingDraft(null)}
      />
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
    </div>
  );
}
