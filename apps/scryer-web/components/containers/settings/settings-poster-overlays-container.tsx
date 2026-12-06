import * as React from "react";

import { ConfirmDialog } from "@/components/common/confirm-dialog";
import {
  type PosterOverlaysPane,
  SettingsPosterOverlaysSection,
} from "@/components/views/settings/settings-poster-overlays-section";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  usePosterOverlayPreview,
  usePosterOverlays,
  usePosterPushTargets,
} from "@/lib/hooks/use-poster-overlays";
import type {
  PosterOverlayDiskUsage,
  PosterOverlayLibrary,
  PosterOverlayPreviewFacet,
  PosterOverlaySample,
  PosterOverlaySwitch,
  PosterOverlayTemplateDraft,
  PosterOverlayTemplateShape,
  PosterOverlayTemplateValidation,
} from "@/lib/types/poster-overlays";
import { formatBytes } from "@/lib/utils/activity-utils";

const SECONDS_PER_HOUR = 3600;

const EMPTY_SAMPLE: PosterOverlaySample = {
  resolution: "",
  hdr: "",
  audio: "",
  audioChannels: "",
  edition: "",
  seriesStatus: "",
  videoCodec: "",
  source: "",
  lifecycleDaysLeft: "",
};

/** A switch waiting for its disk warning to be confirmed. */
type PendingEnable = {
  library: PosterOverlayLibrary;
  which: PosterOverlaySwitch;
  /** Undefined while it is read; null when it could not be. */
  estimate: PosterOverlayDiskUsage | null | undefined;
};

type SettingsPosterOverlaysContainerProps = {
  /** Overlay configuration is catalog configuration. */
  canManageCatalogSettings: boolean;
  /** Which of the page's subpages to show. */
  pane: PosterOverlaysPane;
};

export function SettingsPosterOverlaysContainer({
  canManageCatalogSettings,
  pane,
}: SettingsPosterOverlaysContainerProps) {
  const t = useTranslate();
  const showStatus = useGlobalStatus();
  const overlays = usePosterOverlays();
  const { overview } = overlays;
  const push = usePosterPushTargets(pane === "sync");

  const [settingsDraft, setSettingsDraft] = React.useState({
    reconcileHours: "",
  });
  const [templateDraft, setTemplateDraft] =
    React.useState<PosterOverlayTemplateDraft | null>(null);
  const [validation, setValidation] =
    React.useState<PosterOverlayTemplateValidation | null>(null);
  const [sample, setSample] = React.useState<PosterOverlaySample | null>(null);
  const [confirmRevert, setConfirmRevert] = React.useState(false);
  const [pendingDeleteId, setPendingDeleteId] = React.useState<string | null>(
    null,
  );
  const [pendingEnable, setPendingEnable] =
    React.useState<PendingEnable | null>(null);

  // Turning a switch on shows the disk it is estimated to take first. A
  // reply for a request the viewer has since closed or replaced is dropped.
  const { estimateDisk } = overlays;
  const latestEstimate = React.useRef(0);
  const requestEnable = React.useCallback(
    (library: PosterOverlayLibrary, which: PosterOverlaySwitch) => {
      const request = ++latestEstimate.current;
      setPendingEnable({ library, which, estimate: undefined });
      void estimateDisk(library.libraryId, which).then((estimate) => {
        if (request === latestEstimate.current) {
          setPendingEnable((current) =>
            current ? { ...current, estimate } : current,
          );
        }
      });
    },
    [estimateDisk],
  );
  const closePendingEnable = React.useCallback(() => {
    latestEstimate.current += 1;
    setPendingEnable(null);
  }, []);

  // Mirror stored settings into the form whenever the server copy changes.
  const storedInterval = overview?.settings.reconcileIntervalSeconds;
  React.useEffect(() => {
    if (storedInterval === undefined) {
      return;
    }
    setSettingsDraft({
      reconcileHours: String(storedInterval / SECONDS_PER_HOUR),
    });
  }, [storedInterval]);

  // Preview with the best value of every field, so every badge shows.
  const sampleOptions = overview?.sampleOptions;
  const defaultEdition = t("settings.posterOverlays.sampleEditionDefault");
  React.useEffect(() => {
    if (!sampleOptions) {
      return;
    }
    setSample(
      (current) =>
        current ?? {
          resolution: sampleOptions.resolutions[0]?.token ?? "",
          hdr: sampleOptions.hdr[0]?.token ?? "",
          audio: sampleOptions.audio[0]?.token ?? "",
          audioChannels: sampleOptions.audioChannels[0] ?? "",
          edition: defaultEdition,
          seriesStatus: sampleOptions.seriesStatus[0]?.token ?? "",
          // The commonest values rather than the newest, so the first
          // preview looks like a typical library title.
          videoCodec:
            sampleOptions.videoCodec.find((option) => option.token === "h265")
              ?.token ??
            sampleOptions.videoCodec[0]?.token ??
            "",
          source:
            sampleOptions.source.find((option) => option.token === "bluray")
              ?.token ??
            sampleOptions.source[0]?.token ??
            "",
          lifecycleDaysLeft: "",
        },
    );
  }, [defaultEdition, sampleOptions]);
  const activeSample = sample ?? EMPTY_SAMPLE;
  // Preview on a poster from the first enabled library's kind, so a series
  // template is checked against a series poster.
  const firstEnabledFacet = overview?.libraries.find(
    (library) => library.enabled,
  )?.facet;
  const [previewFacet, setPreviewFacet] =
    React.useState<PosterOverlayPreviewFacet | null>(null);
  const draftShape: PosterOverlayTemplateShape =
    templateDraft?.shape ?? "POSTER";
  // An episode template is previewed on an episode, so on a kind of library
  // with episodes: the first one with episode overlays on, else series.
  const firstEpisodeFacet = overview?.libraries.find(
    (library) => library.episodesEnabled,
  )?.facet;
  const posterPreviewFacet: PosterOverlayPreviewFacet =
    previewFacet ??
    (firstEnabledFacet === "series" || firstEnabledFacet === "anime"
      ? firstEnabledFacet
      : "movie");
  const activePreviewFacet: PosterOverlayPreviewFacet =
    draftShape === "EPISODE"
      ? previewFacet === "series" || previewFacet === "anime"
        ? previewFacet
        : firstEpisodeFacet === "anime"
          ? "anime"
          : "series"
      : posterPreviewFacet;
  const { preview, shuffle: shufflePreview } = usePosterOverlayPreview(
    templateDraft && sample ? templateDraft.svg : null,
    activeSample,
    activePreviewFacet,
    draftShape,
  );

  // A template edit invalidates the last validation result.
  const draftSvg = templateDraft?.svg;
  React.useEffect(() => {
    setValidation(null);
  }, [draftSvg]);

  const saveSettings = React.useCallback(
    (event: React.FormEvent<HTMLFormElement>) => {
      event.preventDefault();
      const hours = Number.parseFloat(settingsDraft.reconcileHours);
      if (!Number.isFinite(hours)) {
        showStatus(t("settings.posterOverlays.settingsInvalid"));
        return;
      }
      void overlays.saveSettings(Math.round(hours * SECONDS_PER_HOUR));
    },
    [overlays, settingsDraft, showStatus, t],
  );

  const builtinTemplate = overview?.builtinTemplate;
  const builtinEpisodeTemplate = overview?.builtinEpisodeTemplate;
  const startTemplate = React.useCallback(
    (shape: PosterOverlayTemplateShape) => {
      setTemplateDraft({
        id: "",
        name: "",
        svg:
          (shape === "EPISODE" ? builtinEpisodeTemplate : builtinTemplate) ??
          "",
        shape,
      });
    },
    [builtinEpisodeTemplate, builtinTemplate],
  );

  // A new countdown template starts from the style chosen now, and starting
  // again goes back to it.
  const chosenStyle = overview?.settings.countdownStyle;
  const countdownStyles = overview?.countdownStyles;
  const startCountdownTemplate = React.useCallback(() => {
    const svg =
      countdownStyles?.find((option) => option.style === chosenStyle)?.svg ??
      countdownStyles?.[0]?.svg ??
      "";
    setTemplateDraft({ id: "", name: "", svg, startSvg: svg });
  }, [chosenStyle, countdownStyles]);

  // The list carries no SVGs; the one opened is read when it is opened.
  const { loadTemplate } = overlays;
  const editTemplate = React.useCallback(
    (templateId: string) => {
      void loadTemplate(templateId).then((template) => {
        if (template) {
          setTemplateDraft(template);
        }
      });
    },
    [loadTemplate],
  );

  // A copy opens as a new template of the same shape; nothing is saved
  // until the operator saves it.
  const duplicateTemplate = React.useCallback(
    (templateId: string) => {
      void loadTemplate(templateId).then((template) => {
        if (template) {
          setTemplateDraft({
            ...template,
            id: "",
            name: t("settings.posterOverlays.templateCopyName", {
              name: template.name,
            }),
            startSvg: template.svg,
          });
        }
      });
    },
    [loadTemplate, t],
  );

  const saveTemplate = React.useCallback(
    async (event: React.FormEvent<HTMLFormElement>) => {
      event.preventDefault();
      if (!templateDraft) {
        return;
      }
      if (!templateDraft.name.trim()) {
        showStatus(t("settings.posterOverlays.templateNameRequired"));
        return;
      }
      if (await overlays.saveTemplate(templateDraft)) {
        setTemplateDraft(null);
      }
    },
    [overlays, showStatus, t, templateDraft],
  );

  const validateTemplate = React.useCallback(async () => {
    if (templateDraft) {
      setValidation(await overlays.validateTemplate(templateDraft.svg));
    }
  }, [overlays, templateDraft]);

  const pendingDeleteTemplate = React.useMemo(
    () =>
      pendingDeleteId
        ? (overview?.templates.find(
            (template) => template.id === pendingDeleteId,
          ) ?? null)
        : null,
    [overview?.templates, pendingDeleteId],
  );

  return (
    <>
      <SettingsPosterOverlaysSection
        pane={pane}
        overview={overview}
        loading={overlays.loading}
        loadError={overlays.loadError}
        busy={overlays.busy}
        canManage={canManageCatalogSettings}
        onSetLibrary={(
          libraryId,
          enabled,
          templateId,
          episodesEnabled,
          episodeTemplateId,
        ) =>
          void overlays.setLibrary(
            libraryId,
            enabled,
            templateId,
            episodesEnabled,
            episodeTemplateId,
          )
        }
        onRequestEnable={requestEnable}
        settingsDraft={settingsDraft}
        setSettingsDraft={setSettingsDraft}
        onSaveSettings={saveSettings}
        onSetShowDeletionDates={(show) =>
          void overlays.setShowDeletionDates(show)
        }
        pushTargets={push.targets}
        pushLoadError={push.loadError}
        pushBusy={push.busy}
        onSetPush={(target, enabled) => void push.setPush(target, enabled)}
        onRebuild={() => void overlays.rebuild()}
        onRequestRevertAll={() => setConfirmRevert(true)}
        templateDraft={templateDraft}
        setTemplateDraft={setTemplateDraft}
        onStartTemplate={startTemplate}
        onStartCountdownTemplate={startCountdownTemplate}
        onSetCountdown={(choice) => void overlays.setCountdown(choice)}
        onEditTemplate={editTemplate}
        onDuplicateTemplate={duplicateTemplate}
        onRequestDeleteTemplate={setPendingDeleteId}
        onSaveTemplate={(event) => void saveTemplate(event)}
        onValidateTemplate={() => void validateTemplate()}
        validation={validation}
        preview={preview}
        previewFacet={activePreviewFacet}
        onPreviewFacetChange={setPreviewFacet}
        onShufflePreview={shufflePreview}
        sample={activeSample}
        setSample={(update) =>
          setSample((current) => {
            const base = current ?? EMPTY_SAMPLE;
            return typeof update === "function" ? update(base) : update;
          })
        }
      />
      <ConfirmDialog
        open={confirmRevert}
        title={t("settings.posterOverlays.revertConfirmTitle")}
        description={t("settings.posterOverlays.revertConfirm")}
        confirmLabel={t("settings.posterOverlays.revertAll")}
        cancelLabel={t("label.cancel")}
        confirmButtonId="settings-poster-overlays-revert-confirm"
        isBusy={overlays.busy}
        onConfirm={async () => {
          if (await overlays.revertAll()) {
            setConfirmRevert(false);
          }
        }}
        onCancel={() => setConfirmRevert(false)}
      />
      <ConfirmDialog
        open={pendingEnable !== null}
        title={t(
          pendingEnable?.which === "episodes"
            ? "settings.posterOverlays.enableEpisodesTitle"
            : "settings.posterOverlays.enablePostersTitle",
        )}
        description={t(
          pendingEnable?.which === "episodes"
            ? "settings.posterOverlays.enableEpisodesConfirm"
            : "settings.posterOverlays.enablePostersConfirm",
          { library: pendingEnable?.library.libraryName ?? "" },
        )}
        confirmLabel={t("settings.posterOverlays.turnOn")}
        cancelLabel={t("label.cancel")}
        confirmButtonId="settings-poster-overlays-enable-confirm"
        confirmButtonVariant="default"
        isBusy={overlays.busy}
        // The estimate is read before the switch can be turned on.
        confirmDisabled={pendingEnable?.estimate === undefined}
        onConfirm={async () => {
          if (!pendingEnable) {
            return;
          }
          const { library, which } = pendingEnable;
          const saved =
            which === "episodes"
              ? await overlays.setLibrary(
                  library.libraryId,
                  library.enabled,
                  library.templateId,
                  true,
                )
              : await overlays.setLibrary(
                  library.libraryId,
                  true,
                  library.templateId,
                );
          if (saved) {
            closePendingEnable();
          }
        }}
        onCancel={closePendingEnable}
      >
        <p
          id="settings-poster-overlays-disk-estimate"
          className="text-sm font-medium"
        >
          {pendingEnable?.estimate === undefined
            ? t("settings.posterOverlays.diskEstimateLoading")
            : pendingEnable.estimate === null
              ? t("settings.posterOverlays.diskEstimateError")
              : t(
                  pendingEnable.which === "episodes"
                    ? "settings.posterOverlays.diskEstimateEpisodes"
                    : "settings.posterOverlays.diskEstimatePosters",
                  {
                    size: formatBytes(pendingEnable.estimate.bytes),
                    count: pendingEnable.estimate.items,
                  },
                )}
        </p>
      </ConfirmDialog>
      <ConfirmDialog
        open={pendingDeleteTemplate !== null}
        title={t("settings.posterOverlays.deleteTemplateTitle")}
        description={t(
          pendingDeleteTemplate?.shape === "EPISODE"
            ? "settings.posterOverlays.deleteEpisodeTemplateConfirm"
            : "settings.posterOverlays.deleteTemplateConfirm",
          { name: pendingDeleteTemplate?.name ?? "" },
        )}
        confirmLabel={t("label.delete")}
        cancelLabel={t("label.cancel")}
        confirmButtonId="settings-poster-overlays-template-delete-confirm"
        isBusy={overlays.busy}
        onConfirm={async () => {
          if (
            pendingDeleteId &&
            (await overlays.deleteTemplate(pendingDeleteId))
          ) {
            if (templateDraft?.id === pendingDeleteId) {
              setTemplateDraft(null);
            }
          }
          setPendingDeleteId(null);
        }}
        onCancel={() => setPendingDeleteId(null)}
      />
    </>
  );
}
