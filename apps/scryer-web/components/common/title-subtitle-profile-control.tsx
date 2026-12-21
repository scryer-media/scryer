import * as React from "react";
import { useClient } from "urql";
import { Captions } from "lucide-react";

import { SettingsRow } from "@/components/common/title-options-settings-grid";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { useTranslate } from "@/lib/context/translate-context";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useSessionUser } from "@/lib/hooks/use-auth";
import { useSubsystemOffered } from "@/lib/subsystems/use-subsystems";
import { setTitleSubtitleLanguageProfileMutation } from "@/lib/graphql/mutations";
import { titleSubtitleLanguageProfileQuery } from "@/lib/graphql/queries";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import { selectorId } from "@/lib/utils/dom-ids";
import { canManageLibrarySubtitles } from "@/lib/utils/permissions";

type ProfileOption = { id: string; name: string };

type TitleProfile = {
  assignedProfileId: string | null;
  effectiveProfileId: string;
};

/** Stands for "no profile of its own" in the picker. */
const LIBRARY_CHOICE = "__library__";

/**
 * The title settings row for the subtitle language profile one title uses:
 * its own, or its library's. Shown only to a viewer who may manage subtitles
 * in the title's library, which is what the server asks to read the profiles
 * and to change them.
 */
export function TitleSubtitleProfileSettingsRow({
  titleId,
  libraryId,
}: {
  titleId: string;
  libraryId: string | null;
}) {
  const user = useSessionUser();
  const offered = useSubsystemOffered("SUBTITLES");
  if (!offered || !canManageLibrarySubtitles(user, libraryId)) return null;
  return <TitleSubtitleProfileRow titleId={titleId} />;
}

function TitleSubtitleProfileRow({ titleId }: { titleId: string }) {
  const client = useClient();
  const t = useTranslate();
  const setStatus = useGlobalStatus();
  const [profiles, setProfiles] = React.useState<ProfileOption[]>([]);
  const [current, setCurrent] = React.useState<TitleProfile | null>(null);
  const [saving, setSaving] = React.useState(false);

  React.useEffect(() => {
    let cancelled = false;
    void client
      .query(
        titleSubtitleLanguageProfileQuery,
        { titleId },
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then(({ data, error }) => {
        if (cancelled || error) return;
        setProfiles((data?.subtitleLanguageProfiles ?? []) as ProfileOption[]);
        setCurrent(
          (data?.titleSubtitleLanguageProfile as TitleProfile | null) ?? null,
        );
      });
    return () => {
      cancelled = true;
    };
  }, [client, titleId]);

  if (!current || profiles.length === 0) return null;

  const effectiveName =
    profiles.find((profile) => profile.id === current.effectiveProfileId)
      ?.name ?? "";
  const options = [
    {
      value: LIBRARY_CHOICE,
      label: current.assignedProfileId
        ? t("subtitle.titleProfileFromLibrary")
        : t("subtitle.titleProfileFromLibraryNamed", { name: effectiveName }),
    },
    ...profiles.map((profile) => ({ value: profile.id, label: profile.name })),
  ];

  const change = async (value: string) => {
    const profileId = value === LIBRARY_CHOICE ? null : value;
    if (profileId === current.assignedProfileId) return;
    setSaving(true);
    const { data, error } = await client
      .mutation(setTitleSubtitleLanguageProfileMutation, {
        titleId,
        profileId,
      })
      .toPromise();
    setSaving(false);
    if (error) {
      setStatus(
        userFacingGraphQlErrorMessage(
          error,
          t("subtitle.titleProfileSaveFailed"),
          t,
        ),
        { level: "ERROR" },
      );
      return;
    }
    setCurrent(
      (data?.setTitleSubtitleLanguageProfile as TitleProfile | null) ?? current,
    );
  };

  return (
    <SettingsRow
      id={selectorId("title-subtitle-profile", titleId)}
      icon={Captions}
      label={t("subtitle.titleProfileHeading")}
      help={t("subtitle.titleProfileHelp")}
      effective={
        current.assignedProfileId
          ? effectiveName
          : `${effectiveName} (${t("title.inheritDefault")})`
      }
    >
      <Select
        value={current.assignedProfileId ?? LIBRARY_CHOICE}
        onValueChange={(value) => void change(value)}
        disabled={saving}
      >
        <SelectTrigger
          id={selectorId("title-subtitle-profile-select", titleId)}
          aria-label={t("subtitle.titleProfileHeading")}
          className="ml-auto h-9 w-full max-w-72"
        >
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          {options.map((option) => (
            <SelectItem key={option.value} value={option.value}>
              {option.label}
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
    </SettingsRow>
  );
}
