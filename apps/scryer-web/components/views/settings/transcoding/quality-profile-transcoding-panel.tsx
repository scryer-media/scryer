import { useCallback, useEffect, useState } from "react";
import { Link } from "react-router";
import { useClient } from "urql";
import { LoadingMark } from "@/components/common/loading-mark";
import { Badge } from "@/components/ui/badge";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { TranscodeSectionCard } from "@/components/views/settings/transcoding/transcode-section-card";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  qualityProfileTranscodingQuery,
  setQualityProfileTranscodingMutation,
  type QualityProfileTranscoding,
  type TranscodeOriginal,
  type TranscodeProfile,
} from "@/lib/graphql/transcoding";
import { useAuth } from "@/lib/hooks/use-auth";
import { useTranscodingAvailable } from "@/lib/hooks/use-transcoding-available";
import { buildTranscodingPath } from "@/lib/utils/routing";
import { APP_PERMISSIONS, hasAnyAppPermission } from "@/lib/utils/permissions";
import { transcodeErrorMessage } from "@/lib/utils/transcode-error-message";
import { transcodeProfileOptionLabel } from "@/lib/utils/transcode-profile-form";

const NO_PROFILE = "NONE";
const ORIGINALS: readonly TranscodeOriginal[] = ["KEEP", "DELETE"];
const PANEL_ID = "settings-quality-profile-transcoding";

type ProfileOption = Pick<TranscodeProfile, "id" | "name" | "kind">;

type ChoicesResult = {
  transcodeProfiles?: ProfileOption[] | null;
  qualityProfileTranscodings?: QualityProfileTranscoding[] | null;
};

type SetResult = {
  setQualityProfileTranscoding?: QualityProfileTranscoding | null;
};

/**
 * A quality profile's choice of transcode profile, and what happens to the
 * original. Each change saves at once. Renders nothing while transcoding is
 * not offered.
 */
export function QualityProfileTranscodingPanel({
  qualityProfileId,
}: {
  qualityProfileId: string;
}) {
  const available = useTranscodingAvailable();
  const { user } = useAuth();
  const canManage = hasAnyAppPermission(user, [
    APP_PERMISSIONS.manageCatalogSettings,
  ]);
  if (!available || !qualityProfileId) return null;
  return (
    <QualityProfileTranscodingChoice
      qualityProfileId={qualityProfileId}
      canManage={canManage}
    />
  );
}

function QualityProfileTranscodingChoice({
  qualityProfileId,
  canManage,
}: {
  qualityProfileId: string;
  canManage: boolean;
}) {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const [profiles, setProfiles] = useState<ProfileOption[]>([]);
  const [choice, setChoice] = useState<QualityProfileTranscoding | null>(null);
  // A transcode profile picked before keep or delete is chosen. It is saved
  // with the operator's choice: there is no default.
  const [pendingProfileId, setPendingProfileId] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);

  const load = useCallback(async () => {
    setLoading(true);
    try {
      const { data, error } = await client
        .query<ChoicesResult>(
          qualityProfileTranscodingQuery,
          {},
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (error) throw error;
      setProfiles(data?.transcodeProfiles ?? []);
      setPendingProfileId(null);
      setChoice(
        data?.qualityProfileTranscodings?.find(
          (entry) => entry.qualityProfileId === qualityProfileId,
        ) ?? null,
      );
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
  }, [client, qualityProfileId, setGlobalStatus, t]);

  useEffect(() => {
    void load();
  }, [load]);

  const save = async (
    transcodeProfileId: string | null,
    original: TranscodeOriginal | null,
  ) => {
    setSaving(true);
    try {
      const { data, error } = await client
        .mutation<SetResult>(setQualityProfileTranscodingMutation, {
          qualityProfileId,
          transcodeProfileId,
          original: transcodeProfileId ? original : null,
        })
        .toPromise();
      if (error) throw error;
      setPendingProfileId(null);
      setChoice(
        transcodeProfileId
          ? (data?.setQualityProfileTranscoding ?? null)
          : null,
      );
      setGlobalStatus(t("transcoding.qualityProfile.saved"), {
        level: "SUCCESS",
      });
    } catch (error) {
      setGlobalStatus(
        transcodeErrorMessage(error, t, t("status.failedToUpdate")),
        { level: "ERROR" },
      );
    } finally {
      setSaving(false);
    }
  };

  const disabled = !canManage || saving || loading;
  const profileId = pendingProfileId ?? choice?.transcodeProfileId ?? null;
  const selected = profileId ?? NO_PROFILE;
  const original = pendingProfileId ? null : (choice?.original ?? null);
  const pickedRemux =
    profiles.find((profile) => profile.id === profileId)?.kind === "REMUX";

  const pickProfile = (value: string) => {
    if (value === NO_PROFILE) {
      setPendingProfileId(null);
      if (choice) void save(null, null);
      return;
    }
    // Changing profile keeps the operator's keep or delete choice; with no
    // choice yet, the profile waits for one.
    if (original) {
      void save(value, original);
    } else {
      setPendingProfileId(value);
    }
  };

  return (
    <TranscodeSectionCard
      id={PANEL_ID}
      title={t("transcoding.title")}
      help={t("transcoding.qualityProfile.help")}
      aside={
        <Badge id={`${PANEL_ID}-beta`} tone="warning">
          {t("settings.pluginBeta")}
        </Badge>
      }
    >
      <div className="p-4 sm:p-5">
        {loading ? (
          <div className="flex items-center gap-2 text-sm text-muted-foreground">
            <LoadingMark className="h-4 w-4" />
            {t("label.loading")}
          </div>
        ) : (
          <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
            <div className="space-y-1.5">
              <Label htmlFor={`${PANEL_ID}-profile`}>
                {t("transcoding.qualityProfile.profile")}
              </Label>
              <Select
                value={selected}
                disabled={disabled}
                onValueChange={pickProfile}
              >
                <SelectTrigger id={`${PANEL_ID}-profile`}>
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem
                    id={`${PANEL_ID}-profile-option-none`}
                    value={NO_PROFILE}
                  >
                    {t("transcoding.qualityProfile.noTranscode")}
                  </SelectItem>
                  {profiles.map((profile) => (
                    <SelectItem
                      key={profile.id}
                      id={`${PANEL_ID}-profile-option-${profile.id}`}
                      value={profile.id}
                    >
                      {transcodeProfileOptionLabel(profile, t)}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
              {profiles.length === 0 ? (
                <p className="text-xs text-muted-foreground">
                  {t("transcoding.qualityProfile.noProfiles")}{" "}
                  <Link
                    id={`${PANEL_ID}-create-profile`}
                    to={buildTranscodingPath("profiles")}
                    className="touch-target font-medium text-[var(--scry-accent-text,inherit)] underline-offset-4 hover:underline"
                  >
                    {t("transcoding.qualityProfile.createProfile")}
                  </Link>
                </p>
              ) : pickedRemux ? (
                <p
                  id={`${PANEL_ID}-profile-remux-help`}
                  className="text-xs text-muted-foreground"
                >
                  {t("transcoding.profile.kindHelp.REMUX")}
                </p>
              ) : null}
            </div>
            {profileId ? (
              <div className="space-y-1.5">
                <Label htmlFor={`${PANEL_ID}-original`}>
                  {t("transcoding.qualityProfile.original")}
                </Label>
                <Select
                  value={original ?? undefined}
                  disabled={disabled}
                  onValueChange={(value) =>
                    void save(profileId, value as TranscodeOriginal)
                  }
                >
                  <SelectTrigger id={`${PANEL_ID}-original`}>
                    <SelectValue
                      placeholder={t("transcoding.original.placeholder")}
                    />
                  </SelectTrigger>
                  <SelectContent>
                    {ORIGINALS.map((value) => (
                      <SelectItem
                        key={value}
                        id={`${PANEL_ID}-original-option-${value}`}
                        value={value}
                      >
                        {t(`transcoding.original.${value}`)}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
                {original ? (
                  <p className="text-xs text-muted-foreground">
                    {t(`transcoding.originalHelp.${original}`)}
                  </p>
                ) : null}
              </div>
            ) : null}
          </div>
        )}
      </div>
    </TranscodeSectionCard>
  );
}
