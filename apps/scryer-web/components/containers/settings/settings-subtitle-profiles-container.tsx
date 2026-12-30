import * as React from "react";
import { useClient } from "urql";
import { ConfirmDialog } from "@/components/common/confirm-dialog";
import {
  SettingsSubtitleProfilesSection,
  SubtitleProfileEditorDialog,
  type ProfileLibrary,
  type SubtitleProfileDraft,
} from "@/components/views/settings/settings-subtitle-profiles-section";
import {
  userFacingGraphQlErrorMessage,
  type ErrorTranslate,
} from "@/lib/graphql/error-message";
import { subtitleProfileDeleteErrorMessage } from "@/lib/utils/subtitle-profile";
import {
  createSubtitleLanguageProfileMutation,
  deleteSubtitleLanguageProfileMutation,
  setLibrarySubtitleLanguageProfileMutation,
  updateSubtitleLanguageProfileMutation,
} from "@/lib/graphql/mutations";
import {
  moreSubtitleLanguageProfilesQuery,
  subtitleLanguageProfilesQuery,
} from "@/lib/graphql/queries";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  SUBTITLE_PROFILE_PAGE_SIZE,
  type LibrarySubtitleLanguageProfile,
  type SubtitleLanguagePreference,
  type SubtitleLanguageProfile,
} from "@/lib/types/settings";

type Props = {
  /** Changes when the subtitle settings saved new default languages. */
  reloadKey: number;
  /** Called with the default profile's languages after it is saved here. */
  onDefaultLanguagesSaved: (languages: SubtitleLanguagePreference[]) => void;
};

function draftOf(profile: SubtitleLanguageProfile): SubtitleProfileDraft {
  return {
    id: profile.id,
    name: profile.name,
    isDefault: profile.isDefault,
    items: profile.items,
    cutoff: profile.cutoff,
    cutoffPosition: profile.cutoffPosition,
  };
}

/** Lists, edits and assigns subtitle language profiles. */
export function SettingsSubtitleProfilesContainer({
  reloadKey,
  onDefaultLanguagesSaved,
}: Props) {
  const client = useClient();
  const t = useTranslate();
  const setGlobalStatus = useGlobalStatus();
  const [profiles, setProfiles] = React.useState<SubtitleLanguageProfile[]>([]);
  const [hasMore, setHasMore] = React.useState(false);
  const [libraries, setLibraries] = React.useState<ProfileLibrary[]>([]);
  const [libraryProfiles, setLibraryProfiles] = React.useState<
    LibrarySubtitleLanguageProfile[]
  >([]);
  const [draft, setDraft] = React.useState<SubtitleProfileDraft | null>(null);
  const [pendingDelete, setPendingDelete] =
    React.useState<SubtitleLanguageProfile | null>(null);
  const [busy, setBusy] = React.useState(false);

  const load = React.useCallback(async () => {
    const { data, error } = await client
      .query(
        subtitleLanguageProfilesQuery,
        { limit: SUBTITLE_PROFILE_PAGE_SIZE },
        { requestPolicy: "network-only" },
      )
      .toPromise();
    if (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
        { level: "ERROR" },
      );
      return;
    }
    const page = data?.subtitleLanguageProfiles;
    setProfiles((page?.items ?? []) as SubtitleLanguageProfile[]);
    setHasMore(page?.hasMore ?? false);
    setLibraryProfiles(
      (page?.libraryProfiles ?? []) as LibrarySubtitleLanguageProfile[],
    );
    setLibraries((data?.libraries ?? []) as ProfileLibrary[]);
  }, [client, setGlobalStatus, t]);

  const loadMore = React.useCallback(async () => {
    setBusy(true);
    const offset = profiles.length;
    const { data, error } = await client
      .query(
        moreSubtitleLanguageProfilesQuery,
        { limit: SUBTITLE_PROFILE_PAGE_SIZE, offset },
        { requestPolicy: "network-only" },
      )
      .toPromise();
    setBusy(false);
    if (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
        { level: "ERROR" },
      );
      return;
    }
    const page = data?.subtitleLanguageProfiles;
    const items = (page?.items ?? []) as SubtitleLanguageProfile[];
    setProfiles((loaded) => [...loaded.slice(0, offset), ...items]);
    setHasMore(page?.hasMore ?? false);
  }, [client, profiles.length, setGlobalStatus, t]);

  React.useEffect(() => {
    void load();
  }, [load, reloadKey]);

  const run = React.useCallback(
    async (
      action: () => Promise<{ error?: unknown }>,
      success: string,
      failure: string,
      messageOf: (
        error: unknown,
        fallback: string,
        translate: ErrorTranslate,
      ) => string = userFacingGraphQlErrorMessage,
    ): Promise<boolean> => {
      setBusy(true);
      try {
        const { error } = await action();
        if (error) {
          throw error;
        }
        setGlobalStatus(success, { level: "SUCCESS" });
        await load();
        return true;
      } catch (error: unknown) {
        setGlobalStatus(messageOf(error, failure, t), { level: "ERROR" });
        return false;
      } finally {
        setBusy(false);
      }
    },
    [load, setGlobalStatus, t],
  );

  const save = React.useCallback(async () => {
    if (!draft) {
      return;
    }
    const input = {
      name: draft.name.trim(),
      items: draft.items.map((item) => ({
        language: {
          code: item.language.code,
          hearingImpairedMode: item.language.hearingImpairedMode,
          forced: item.language.forced,
        },
        audioCondition: item.audioCondition,
      })),
      cutoff: draft.cutoff,
      cutoffPosition: draft.cutoff === "ITEM" ? draft.cutoffPosition : null,
    };
    const saved = await run(
      () =>
        (draft.id
          ? client.mutation(updateSubtitleLanguageProfileMutation, {
              id: draft.id,
              input,
            })
          : client.mutation(createSubtitleLanguageProfileMutation, { input })
        ).toPromise(),
      t("settings.sub.profileSaved", { name: input.name }),
      t("status.failedToUpdate"),
    );
    if (saved) {
      if (draft.isDefault) {
        onDefaultLanguagesSaved(draft.items.map((item) => item.language));
      }
      setDraft(null);
    }
  }, [client, draft, onDefaultLanguagesSaved, run, t]);

  const confirmDelete = React.useCallback(async () => {
    if (!pendingDelete) {
      return;
    }
    await run(
      () =>
        client
          .mutation(deleteSubtitleLanguageProfileMutation, {
            id: pendingDelete.id,
          })
          .toPromise(),
      t("settings.sub.profileDeleted", { name: pendingDelete.name }),
      t("status.failedToDelete"),
      subtitleProfileDeleteErrorMessage,
    );
    setPendingDelete(null);
  }, [client, pendingDelete, run, t]);

  const assignLibrary = React.useCallback(
    (libraryId: string, profileId: string | null) => {
      const library = libraries.find((entry) => entry.id === libraryId);
      void run(
        () =>
          client
            .mutation(setLibrarySubtitleLanguageProfileMutation, {
              libraryId,
              profileId,
            })
            .toPromise(),
        t("settings.sub.libraryProfileSaved", {
          library: library?.name ?? libraryId,
        }),
        t("status.failedToUpdate"),
      );
    },
    [client, libraries, run, t],
  );

  return (
    <>
      <SettingsSubtitleProfilesSection
        profiles={profiles}
        hasMore={hasMore}
        onLoadMore={() => void loadMore()}
        libraries={libraries}
        libraryProfiles={libraryProfiles}
        busy={busy}
        onCreate={() =>
          setDraft({
            id: null,
            name: "",
            isDefault: false,
            items: [],
            cutoff: "NONE",
            cutoffPosition: null,
          })
        }
        onEdit={(profile) => setDraft(draftOf(profile))}
        onDelete={setPendingDelete}
        onAssignLibrary={assignLibrary}
      />
      <SubtitleProfileEditorDialog
        draft={draft}
        saving={busy}
        onChange={setDraft}
        onSave={() => void save()}
        onClose={() => setDraft(null)}
      />
      <ConfirmDialog
        open={pendingDelete !== null}
        title={
          pendingDelete
            ? t("settings.sub.profileDeleteConfirm", {
                name: pendingDelete.name,
              })
            : ""
        }
        description={t("settings.sub.profileDeleteDescription")}
        confirmLabel={t("label.delete")}
        cancelLabel={t("label.cancel")}
        isBusy={busy}
        onConfirm={() => void confirmDelete()}
        onCancel={() => setPendingDelete(null)}
      />
    </>
  );
}
