import { useId, useMemo } from "react";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { useTranslate } from "@/lib/context/translate-context";
import { DiscTitleDetails } from "@/components/common/media-analysis-details";
import { Badge } from "@/components/ui/badge";
import {
  discFolderAudioTracks,
  discFolderLanguages,
  discFolderSameClipsNote,
  discFolderTitleLabel,
  discTitleLabel,
  formatDiscDuration,
} from "@/lib/utils/disc-review";
import { useTranscodingAvailable } from "@/lib/hooks/use-transcoding-available";
import type { OpticalTitleNotOffered } from "@/lib/graphql/optical";
import { selectorId } from "@/lib/utils/dom-ids";
import { importHoldReasonKey } from "@/lib/utils/download-queue";
import { discTitleName } from "@/lib/utils/optical-pieces";
import { withheldTitleReason } from "@/lib/utils/optical-withheld-reason";
import {
  longestFirst,
  withWithheldTitles,
} from "@/lib/utils/optical-withheld-rows";
import { probeWarningText } from "@/lib/utils/probe-warning";
import type {
  ManualDiscFolder,
  ManualDiscInventory,
  ManualDiscSelection,
  ManualImportVideoFacts,
} from "@/lib/utils/manual-import-video-facts";

type Props = {
  disc: ManualDiscInventory | null;
  report: ManualImportVideoFacts["report"];
  isMovie: boolean;
  episodes: { id: string; label: string }[];
  value: ManualDiscSelection | null;
  onChange: (value: ManualDiscSelection | null) => void;
};

export function ManualDiscSelectionControl({
  disc,
  report,
  isMovie,
  episodes,
  value,
  onChange,
}: Props) {
  const t = useTranslate();
  const titles = disc?.titles ?? [];
  return (
    <div className="min-w-64 space-y-2 text-xs">
      <p>{t("mediaInfo.discIntactImport")}</p>
      {report && report.status.toLowerCase() !== "complete" && (
        <p className="text-[var(--scry-warning-text)]">
          {t("mediaInfo.discReviewRequired")} ({report.status})
        </p>
      )}
      {report?.warnings.map((warning, index) => (
        <p key={`${warning.code}-${index}`} className="text-muted-foreground">
          {probeWarningText(warning, t)}
        </p>
      ))}
      {isMovie ? (
        <label className="flex flex-col gap-1">
          {t("mediaInfo.discImportMovie")}
          <select
            className="rounded border bg-background p-2"
            value={value ? (value.titleId ?? "__automatic__") : ""}
            onChange={(event) =>
              onChange(
                event.target.value
                  ? {
                      titleId:
                        event.target.value === "__automatic__"
                          ? null
                          : event.target.value,
                      episodeMappings: [],
                    }
                  : null,
              )
            }
          >
            <option value="">{t("mediaInfo.discSkip")}</option>
            {titles.some(
              (title) => title.report.status.toLowerCase() === "complete",
            ) && (
              <option value="__automatic__">
                {t("mediaInfo.discAutomaticChoice")} (
                {disc?.selectedTitleId ?? "?"})
              </option>
            )}
            {titles.map((title) => (
              <option key={title.id} value={title.id}>
                {discTitleLabel(title, t)}
              </option>
            ))}
          </select>
        </label>
      ) : (
        titles.map((title) => {
          const episodeId =
            value?.episodeMappings.find(
              (mapping) => mapping.discTitleId === title.id,
            )?.episodeId ?? "";
          return (
            <label key={title.id} className="flex flex-col gap-1">
              <span>{discTitleLabel(title, t)}</span>
              <select
                className="rounded border bg-background p-2"
                value={episodeId}
                onChange={(event) => {
                  const episodeMappings = (value?.episodeMappings ?? []).filter(
                    (mapping) => mapping.discTitleId !== title.id,
                  );
                  if (event.target.value)
                    episodeMappings.push({
                      discTitleId: title.id,
                      episodeId: event.target.value,
                    });
                  onChange(
                    episodeMappings.length
                      ? { titleId: value?.titleId ?? null, episodeMappings }
                      : null,
                  );
                }}
              >
                <option value="">{t("mediaInfo.discSkip")}</option>
                {episodes.map((episode) => (
                  <option
                    key={episode.id}
                    value={episode.id}
                    disabled={
                      episode.id !== episodeId &&
                      value?.episodeMappings.some(
                        (mapping) => mapping.episodeId === episode.id,
                      )
                    }
                  >
                    {episode.label}
                  </option>
                ))}
              </select>
            </label>
          );
        })
      )}
      {!titles.length && <p>{t("mediaInfo.discNoTitles")}</p>}
      {titles.length > 0 && (
        <details className="border-t pt-2">
          <summary className="cursor-pointer font-medium">
            {t("mediaFile.discInspectTitles")}
          </summary>
          {titles.map((title) => (
            <DiscTitleDetails key={title.id} title={title} />
          ))}
        </details>
      )}
    </div>
  );
}

/** The value of the choice that imports nothing: an item cannot be empty. */
const SKIP_TITLE = "__skip__";

const NONE_WITHHELD: readonly OpticalTitleNotOffered[] = [];

type FolderProps = {
  folder: ManualDiscFolder;
  value: ManualDiscSelection | null;
  onChange: (value: ManualDiscSelection | null) => void;
  /**
   * What the pick is for, in place of the Blu-ray folder sentence: a disc in
   * a drive is a DVD as often as a Blu-ray, and was not downloaded.
   */
  intro?: string;
  /** Titles that cannot be picked: they are listed at their place with why. */
  withheld?: readonly OpticalTitleNotOffered[];
  /** The start of the id of each withheld title's line. */
  withheldId?: string;
};

/**
 * The film pick for a Blu-ray folder. The folder is imported as one film, so
 * one title is chosen; the server lists the titles that could be the film, by
 * the rules automatic import applies, and marks the one it would choose.
 */
export function ManualDiscFolderSelectionControl({
  folder,
  value,
  onChange,
  intro,
  withheld = NONE_WITHHELD,
  withheldId = "disc-title-withheld",
}: FolderProps) {
  const t = useTranslate();
  const entries = useMemo(
    () => withWithheldTitles(folder.titles, withheld, longestFirst),
    [folder.titles, withheld],
  );
  // A disc folder becomes a movie file through a transcode job, so its title
  // is picked only while transcoding is offered.
  const transcodingAvailable = useTranscodingAvailable();
  const pickId = useId();
  const holdKey = folder.holdReasonCode
    ? importHoldReasonKey(folder.holdReasonCode)
    : null;
  return (
    <div className="min-w-64 space-y-2 text-xs">
      <p>{intro ?? t("mediaInfo.discFolderImport")}</p>
      {folder.holdReasonCode && (
        <p className="text-[var(--scry-warning-text)]">
          {t("mediaInfo.discFolderHeld", {
            reason: holdKey ? t(holdKey) : folder.holdReasonCode,
          })}
        </p>
      )}
      {transcodingAvailable ? (
        <div className="flex flex-col gap-1">
          <label htmlFor={pickId}>{t("mediaInfo.discImportMovie")}</label>
          <Select
            value={value?.titleId ?? SKIP_TITLE}
            onValueChange={(titleId) =>
              onChange(
                titleId === SKIP_TITLE
                  ? null
                  : { titleId, episodeMappings: [] },
              )
            }
          >
            <SelectTrigger id={pickId} size="compact" className="w-full">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value={SKIP_TITLE}>
                {t("mediaInfo.discSkip")}
              </SelectItem>
              {entries.map((entry) =>
                entry.kind === "WITHHELD" ? (
                  <SelectItem
                    key={`withheld:${entry.title.discTitleId}`}
                    id={selectorId(
                      withheldId,
                      "option",
                      entry.title.discTitleId,
                    )}
                    value={entry.title.discTitleId}
                    disabled
                  >
                    <span className="block">
                      {discTitleName(entry.title.discTitleId, t)}
                      {" · "}
                      {formatDiscDuration(entry.title.durationSeconds) ??
                        t("label.unknown")}
                      <span className="block text-xs">
                        {withheldTitleReason(entry.title, t)}
                      </span>
                    </span>
                  </SelectItem>
                ) : (
                  <SelectItem key={entry.title.id} value={entry.title.id}>
                    {discFolderTitleLabel(entry.title, folder, t)}
                  </SelectItem>
                ),
              )}
            </SelectContent>
          </Select>
        </div>
      ) : (
        <p>{t("mediaInfo.discFolderTranscodingOff")}</p>
      )}
      {!folder.titles.length && <p>{t("mediaInfo.discNoTitles")}</p>}
      {folder.titleCount > folder.titles.length && (
        <p className="text-muted-foreground">
          {t("mediaInfo.discFolderListedTitles", {
            count: folder.titles.length,
            total: folder.titleCount,
          })}
        </p>
      )}
      {entries.length > 0 && (
        <details className="border-t pt-2">
          <summary className="cursor-pointer font-medium">
            {t("mediaFile.discInspectTitles")}
          </summary>
          <ul className="mt-1 space-y-1">
            {entries.map((entry) => {
              if (entry.kind === "WITHHELD") {
                const { discTitleId, durationSeconds } = entry.title;
                return (
                  <li
                    key={`withheld:${discTitleId}`}
                    id={selectorId(withheldId, discTitleId)}
                    className="text-muted-foreground"
                  >
                    <span className="font-medium">
                      {discTitleName(discTitleId, t)}
                    </span>{" "}
                    {formatDiscDuration(durationSeconds) ?? t("label.unknown")}
                    <span className="block">
                      {withheldTitleReason(entry.title, t)}
                    </span>
                  </li>
                );
              }
              const { title } = entry;
              const audio = discFolderAudioTracks(title.audioTracks, t);
              const subtitles = discFolderLanguages(title.subtitleTracks);
              const sameClips = discFolderSameClipsNote(title, t);
              return (
                <li key={title.id}>
                  <span className="font-medium">
                    {t("mediaFile.discTitleIdentity", { id: title.id })}
                  </span>{" "}
                  {formatDiscDuration(title.durationSeconds) ??
                    t("label.unknown")}
                  {title.dolbyVision && (
                    <Badge tone="info" className="ml-1.5 px-1.5 text-[10px]">
                      {t("mediaInfo.discFolderDolbyVision")}
                    </Badge>
                  )}
                  <span className="block text-muted-foreground">
                    {t("mediaInfo.discFolderTitleFacts", {
                      chapters: title.chapterCount,
                      clips: title.clipCount,
                      angles: title.angleCount,
                    })}
                  </span>
                  {audio && (
                    <span className="block text-muted-foreground">
                      {t("mediaInfo.discFolderAudio", { tracks: audio })}
                    </span>
                  )}
                  {subtitles && (
                    <span className="block text-muted-foreground">
                      {t("mediaInfo.discFolderSubtitles", {
                        languages: subtitles,
                      })}
                    </span>
                  )}
                  {sameClips && (
                    <span className="block text-muted-foreground">
                      {sameClips.text}
                      {sameClips.fullest && (
                        <Badge
                          tone="positive"
                          className="ml-1.5 px-1.5 text-[10px]"
                        >
                          {t("mediaInfo.discFolderFullestStreams")}
                        </Badge>
                      )}
                    </span>
                  )}
                </li>
              );
            })}
          </ul>
        </details>
      )}
    </div>
  );
}
