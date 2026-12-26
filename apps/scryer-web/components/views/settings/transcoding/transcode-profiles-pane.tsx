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
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useItemMenu } from "@/components/ui/item-menu";
import {
  RECORD_MENU_CLASS,
  recordMenuItem,
  useRecordMenuGesture,
} from "@/components/views/settings/record-menu";
import { cn } from "@/lib/utils";
import { useTranslate } from "@/lib/context/translate-context";
import {
  createTranscodeProfileMutation,
  deleteTranscodeProfileMutation,
  transcodeProfilesQuery,
  updateTranscodeProfileMutation,
  type TranscodeVideoChoices,
  type TranscodeProfile,
  type TranscodeProfileRow,
  type TranscodeProfileUser,
} from "@/lib/graphql/transcoding";
import { selectorId } from "@/lib/utils/dom-ids";
import { lifecycleRulePath, qualityProfilePath } from "@/lib/utils/routing";
import { transcodeErrorMessage } from "@/lib/utils/transcode-error-message";
import {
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
import {
  SECTION_TABLE_ROW_CLASS,
  SectionTableHead,
  SectionTableHeadRow,
  TranscodeSectionCard,
} from "./transcode-section-card";

const USER_LINK_CLASS =
  "text-[var(--scry-accent-text)] underline-offset-4 hover:underline";

type ProfilesResult = {
  transcodeProfiles?: TranscodeProfileRow[] | null;
  transcodeProfileVideoChoices?: TranscodeVideoChoices | null;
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
          <UserLinks users={qualityProfiles} pathOf={qualityProfilePath} />
        </div>
      ) : null}
      {rules.length > 0 ? (
        <div className="text-xs text-muted-foreground">
          {t("transcoding.profile.rules")}{" "}
          <UserLinks users={rules} pathOf={lifecycleRulePath} />
        </div>
      ) : null}
    </div>
  );
}

const transcodeProfileId = (profile: TranscodeProfileRow) => profile.id;
const NO_PROFILES: readonly TranscodeProfileRow[] = [];

export function TranscodeProfilesPane({
  canManage,
  canManageSystem,
}: {
  canManage: boolean;
  /** Whether the viewer may write Expert ffmpeg arguments. */
  canManageSystem: boolean;
}) {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const [profiles, setProfiles] = useState<TranscodeProfileRow[] | null>(null);
  // What this instance's machines reported they can encode, read with the
  // profiles.
  const [videoChoices, setVideoChoices] =
    useState<TranscodeVideoChoices | null>(null);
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
      setVideoChoices(data?.transcodeProfileVideoChoices ?? null);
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

  const disabled = !canManage || saving;

  const itemMenu = useItemMenu();
  const menuGesture = useRecordMenuGesture({
    menu: itemMenu,
    records: profiles ?? NO_PROFILES,
    recordId: transcodeProfileId,
    contents: (profile) => ({
      name: profile.name,
      entries: [
        {
          kind: "action",
          id: "edit",
          label: t("label.edit"),
          icon: Edit,
          disabled: disabled,
          onSelect: () => openEditor(draftFromTranscodeProfile(profile)),
        },
        { kind: "separator" },
        {
          kind: "action",
          id: "delete",
          label: t("label.delete"),
          icon: Trash2,
          tone: "danger",
          disabled: disabled,
          onSelect: () => setDeleting(profile),
        },
      ],
    }),
  });

  if (loading || !profiles) {
    return (
      <div className="flex items-center gap-2 text-sm text-muted-foreground">
        <LoadingMark className="h-4 w-4" />
        {t("label.loading")}
      </div>
    );
  }

  return (
    <div id="settings-transcoding-profiles" className="space-y-4">
      <TranscodeSectionCard
        id="settings-transcoding-profiles-section"
        title={t("transcoding.profile.title")}
        aside={
          draft ? null : (
            <AddNewButton
              id="settings-transcoding-new-profile"
              size="header"
              icon={Plus}
              label={t("transcoding.profile.new")}
              disabled={disabled}
              onClick={() => openEditor(emptyTranscodeProfileDraft())}
            />
          )
        }
      >
        <Table
          stacked
          id="settings-transcoding-profiles-table"
          {...menuGesture}
        >
          <TableHeader>
            <SectionTableHeadRow>
              <SectionTableHead>{t("label.name")}</SectionTableHead>
              <SectionTableHead>
                {t("transcoding.field.output")}
              </SectionTableHead>
              <SectionTableHead>
                {t("transcoding.field.level")}
              </SectionTableHead>
              <SectionTableHead>
                {t("transcoding.profile.video")}
              </SectionTableHead>
              <SectionTableHead>
                {t("transcoding.profile.audio")}
              </SectionTableHead>
              <SectionTableHead>
                {t("transcoding.profile.usedBy")}
              </SectionTableHead>
              <SectionTableHead className="w-28 text-right">
                {t("label.actions")}
              </SectionTableHead>
            </SectionTableHeadRow>
          </TableHeader>
          <TableBody>
            {profiles.length === 0 ? (
              <TableRow className={SECTION_TABLE_ROW_CLASS}>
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
                    {...recordMenuItem(profile.id)}
                    className={cn(SECTION_TABLE_ROW_CLASS, RECORD_MENU_CLASS)}
                  >
                    <TableCell className="font-medium text-[var(--scry-ink2)]">
                      {profile.name}
                    </TableCell>
                    <TableCell
                      data-label={t("transcoding.field.output")}
                      id={selectorId(idPrefix, "kind")}
                    >
                      {t(`transcoding.profile.kind.${profile.kind}`)}
                    </TableCell>
                    <TableCell data-label={t("transcoding.field.level")}>
                      {profile.level
                        ? t(`transcoding.level.${profile.level}`)
                        : null}
                    </TableCell>
                    <TableCell
                      data-label={t("transcoding.profile.video")}
                      className="whitespace-normal"
                    >
                      {transcodeVideoSummary(profile, t)}
                    </TableCell>
                    <TableCell
                      data-label={t("transcoding.profile.audio")}
                      className="whitespace-normal"
                    >
                      {transcodeAudioSummary(profile, t)}
                    </TableCell>
                    <TableCell
                      data-label={t("transcoding.profile.usedBy")}
                      className="whitespace-normal"
                    >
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
      </TranscodeSectionCard>

      {draft ? (
        <TranscodeProfileEditor
          draft={effectiveTranscodeProfileDraft(draft)}
          canManageSystem={canManageSystem}
          blankArguments={blankArguments}
          videoChoices={videoChoices}
          disabled={disabled}
          saving={saving}
          error={editorError}
          onChange={change}
          onChangeVideo={changeVideo}
          onChangeAudio={changeAudio}
          onSave={() => void save()}
          onCancel={() => showEditor(null)}
        />
      ) : null}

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
      {itemMenu.element}
    </div>
  );
}
