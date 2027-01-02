import * as React from "react";
import { Link } from "react-router";
import { useClient } from "urql";
import { Repeat2 } from "lucide-react";
import { LoadingMark } from "@/components/common/loading-mark";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { CheckboxField } from "@/components/ui/checkbox";
import { IconButton } from "@/components/ui/icon-button";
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
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import { buildTranscodingPath } from "@/lib/utils/routing";
import {
  queueTranscodeJobMutation,
  transcodeFileProfilesQuery,
  type TranscodeProfile,
} from "@/lib/graphql/transcoding";
import { transcodeJobErrorMessage } from "@/lib/utils/activity-jobs";
import { formatUiDateTime } from "@/lib/utils/date-format";
import { selectorId } from "@/lib/utils/dom-ids";

type FileProfileOption = Pick<TranscodeProfile, "id" | "name" | "kind">;

/**
 * The file row's Transcode action: queue the file to be encoded with a
 * transcode profile. The original is kept beside the encode unless the
 * person ticks replace. The row offers it to administrators while
 * transcoding is available.
 */
export function TranscodeFileButton({
  mediaFileId,
  id,
}: {
  mediaFileId: string;
  id: string;
}) {
  const t = useTranslate();
  const [open, setOpen] = React.useState(false);
  return (
    <>
      <IconButton
        id={id}
        label={t("transcoding.queue.action")}
        onClick={() => setOpen(true)}
      >
        <Repeat2 className="h-4 w-4" />
      </IconButton>
      {open ? (
        <TranscodeFileDialog
          id={`${id}-dialog`}
          mediaFileId={mediaFileId}
          onOpenChange={setOpen}
        />
      ) : null}
    </>
  );
}

/**
 * The mark on an encode kept beside its original once that original was
 * upgraded, replaced or deleted: the encode no longer matches the title's
 * current file.
 */
export function OriginalReplacedBadge({
  id,
  presentation = "default",
}: {
  id: string;
  presentation?: "default" | "selected-title";
}) {
  const t = useTranslate();
  return (
    <span
      id={id}
      title={t("transcoding.mediaInfo.originalReplacedHelp")}
      className={
        presentation === "selected-title"
          ? "inline-flex items-center rounded-[6px] bg-[var(--scry-warning-bg)] px-[9px] py-[3px] text-[10.5px] font-semibold text-[var(--scry-warning-text)]"
          : "inline-flex items-center rounded border border-[var(--scry-warning-border)] bg-[var(--scry-warning-bg)] px-1.5 py-0.5 text-[11px] font-medium text-[var(--scry-warning-text)]"
      }
    >
      {t("transcoding.mediaInfo.originalReplaced")}
    </span>
  );
}

/** Picks the profile and queues the job; the profiles are read when it opens. */
export function TranscodeFileDialog({
  id,
  mediaFileId,
  onOpenChange,
}: {
  id: string;
  mediaFileId: string;
  onOpenChange: (open: boolean) => void;
}) {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const dateTimeFormat = useUiDateTimeFormat();
  const [profiles, setProfiles] = React.useState<
    readonly FileProfileOption[] | null
  >(null);
  const [profileId, setProfileId] = React.useState("");
  const [replace, setReplace] = React.useState(false);
  const [queueing, setQueueing] = React.useState(false);

  React.useEffect(() => {
    let cancelled = false;
    void (async () => {
      const { data, error } = await client
        .query<{ transcodeProfiles?: FileProfileOption[] }>(
          transcodeFileProfilesQuery,
          {},
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (cancelled) return;
      if (error) {
        setGlobalStatus(
          transcodeJobErrorMessage(error, t, t("status.failedToLoad")),
          { level: "ERROR" },
        );
      }
      // Remux applies to discs only, never to a library file.
      const loaded = (data?.transcodeProfiles ?? []).filter(
        (profile) => profile.kind !== "REMUX",
      );
      setProfiles(loaded);
      if (loaded.length === 1) setProfileId(loaded[0].id);
    })();
    return () => {
      cancelled = true;
    };
  }, [client, setGlobalStatus, t]);

  const queue = async () => {
    setQueueing(true);
    try {
      const { error } = await client
        .mutation(queueTranscodeJobMutation, {
          mediaFileId,
          profileId,
          original: replace ? "DELETE" : "KEEP",
        })
        .toPromise();
      if (error) {
        setGlobalStatus(
          transcodeJobErrorMessage(
            error,
            t,
            t("transcoding.queue.failed"),
            (value) =>
              formatUiDateTime(value, dateTimeFormat, { fallback: value }),
          ),
          { level: "ERROR" },
        );
        return;
      }
      setGlobalStatus(t("transcoding.queue.queued"), { level: "SUCCESS" });
      onOpenChange(false);
    } finally {
      setQueueing(false);
    }
  };

  return (
    <Dialog open onOpenChange={onOpenChange}>
      <DialogContent id={id} className="sm:max-w-md">
        <DialogHeader>
          <DialogTitle>{t("transcoding.queue.title")}</DialogTitle>
          <DialogDescription>
            {t("transcoding.queue.description")}
          </DialogDescription>
        </DialogHeader>
        {profiles === null ? (
          <LoadingMark />
        ) : profiles.length === 0 ? (
          <p
            id={selectorId(id, "no-profiles")}
            className="text-sm text-muted-foreground"
          >
            {t("transcoding.qualityProfile.noProfiles")}{" "}
            <Link
              id={selectorId(id, "create-profile")}
              to={buildTranscodingPath("profiles")}
              className="touch-target font-medium text-[var(--scry-accent-text,inherit)] underline-offset-4 hover:underline"
            >
              {t("transcoding.qualityProfile.createProfile")}
            </Link>
          </p>
        ) : (
          <div className="space-y-1.5">
            <Label htmlFor={selectorId(id, "profile")}>
              {t("transcoding.qualityProfile.profile")}
            </Label>
            <Select value={profileId} onValueChange={setProfileId}>
              <SelectTrigger id={selectorId(id, "profile")}>
                <SelectValue placeholder={t("transcoding.queue.pickProfile")} />
              </SelectTrigger>
              <SelectContent>
                {profiles.map((profile) => (
                  <SelectItem
                    key={profile.id}
                    id={selectorId(id, "profile-option", profile.id)}
                    value={profile.id}
                  >
                    {profile.name}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </div>
        )}
        {profiles !== null && profiles.length > 0 ? (
          <CheckboxField
            id={selectorId(id, "replace")}
            checked={replace}
            onCheckedChange={(checked) => setReplace(checked === true)}
            label={t("transcoding.queue.replace")}
            description={t("transcoding.queue.replaceHelp")}
          />
        ) : null}
        <DialogFooter>
          <Button
            id={selectorId(id, "cancel")}
            variant="outline"
            onClick={() => onOpenChange(false)}
          >
            {t("label.cancel")}
          </Button>
          <Button
            id={selectorId(id, "queue")}
            disabled={profileId === "" || queueing}
            onClick={() => void queue()}
          >
            {t("transcoding.queue.action")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
