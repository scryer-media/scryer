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
  useOverlayTemplateThumbnails,
  usePosterOverlays,
  usePosterPushTargets,
} from "@/lib/hooks/use-poster-overlays";
import type {
  OverlayDiskUsage,
  OverlayLibrary,
  OverlayPreviewFacet,
  OverlaySample,
  OverlaySwitch,
  OverlayTemplateDraft,
  OverlayTemplateShape,
  OverlayTemplateValidation,
} from "@/lib/types/poster-overlays";
import { formatBytes } from "@/lib/utils/activity-utils";
import { FORM_VALIDATION_STATUS } from "@/lib/utils/status-toast";

const SECONDS_PER_HOUR = 3600;

/**
 * The preview's genres: names as metadata stores them, which is how a poster
 * shows them, so conditions typed by name match the preview.
 */
const DEFAULT_SAMPLE_GENRE = "Science Fiction, Action";

const EMPTY_SAMPLE: OverlaySample = {
  resolution: "",
  hdr: "",
  audio: "",
  audioChannels: "",
  edition: "",
  genre: "",
  seriesStatus: "",
  videoCodec: "",
  source: "",
  lifecycleDaysLeft: "",
};

/** A switch waiting for its disk warning to be confirmed. */
type PendingEnable = {
  library: OverlayLibrary;
  which: OverlaySwitch;
  /** Undefined while it is read; null when it could not be. */
  estimate: OverlayDiskUsage | null | undefined;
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
    React.useState<OverlayTemplateDraft | null>(null);
  const [validation, setValidation] =
    React.useState<OverlayTemplateValidation | null>(null);
  const [sample, setSample] = React.useState<OverlaySample | null>(null);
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
    (library: OverlayLibrary, which: OverlaySwitch) => {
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
  const defaultEdition = t("settings.overlays.sampleEditionDefault");
  const defaultSample = React.useMemo<OverlaySample | null>(
    () =>
      sampleOptions
        ? {
            resolution: sampleOptions.resolutions[0]?.token ?? "",
            hdr: sampleOptions.hdr[0]?.token ?? "",
            audio: sampleOptions.audio[0]?.token ?? "",
            audioChannels: sampleOptions.audioChannels[0] ?? "",
            edition: defaultEdition,
            genre: DEFAULT_SAMPLE_GENRE,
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
          }
        : null,
    [defaultEdition, sampleOptions],
  );
  React.useEffect(() => {
    if (defaultSample) {
      setSample((current) => current ?? defaultSample);
    }
  }, [defaultSample]);
  // The lists always use the default sample, so changing the editor's
  // sample does not redraw them.
  const thumbnails = useOverlayTemplateThumbnails(
    pane === "templates" ? overview?.templates : undefined,
    defaultSample,
  );
  const activeSample = sample ?? EMPTY_SAMPLE;
  // Preview on a poster from the first enabled library's kind, so a series
  // template is checked against a series poster.
  const firstEnabledFacet = overview?.libraries.find(
    (library) => library.enabled,
  )?.facet;
  const [previewFacet, setPreviewFacet] =
    React.useState<OverlayPreviewFacet | null>(null);
  const draftShape: OverlayTemplateShape = templateDraft?.shape ?? "POSTER";
  // An episode template is previewed on an episode, so on a kind of library
  // with episodes: the first one with episode overlays on, else series.
  const firstEpisodeFacet = overview?.libraries.find(
    (library) => library.episodesEnabled,
  )?.facet;
  const posterPreviewFacet: OverlayPreviewFacet =
    previewFacet ??
    (firstEnabledFacet === "series" || firstEnabledFacet === "anime"
      ? firstEnabledFacet
      : "movie");
  const activePreviewFacet: OverlayPreviewFacet =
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
    templateDraft?.countdownStyle,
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
        showStatus(
          t("settings.overlays.settingsInvalid"),
          FORM_VALIDATION_STATUS,
        );
        return;
      }
      void overlays.saveSettings(Math.round(hours * SECONDS_PER_HOUR));
    },
    [overlays, settingsDraft, showStatus, t],
  );

  // A shape's default template as it ships, read only when a new template
  // starts from it or a default one is started again.
  const { loadShippedTemplate } = overlays;
  const startTemplate = React.useCallback(
    (shape: OverlayTemplateShape) => {
      void loadShippedTemplate(shape).then((shipped) => {
        if (shipped) {
          setTemplateDraft({
            id: "",
            name: "",
            svg: shipped.svg,
            shape,
            countdownStyle: shipped.countdownStyle,
          });
        }
      });
    },
    [loadShippedTemplate],
  );
  const resetTemplateToShipped = React.useCallback(() => {
    const shape = templateDraft?.shape ?? "POSTER";
    void loadShippedTemplate(shape).then((shipped) => {
      if (shipped) {
        setTemplateDraft((current) =>
          current
            ? {
                ...current,
                svg: shipped.svg,
                countdownStyle: shipped.countdownStyle,
              }
            : current,
        );
      }
    });
  }, [loadShippedTemplate, templateDraft?.shape]);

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
            name: t("settings.overlays.templateCopyName", {
              name: template.name,
            }),
            isDefault: false,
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
        return;
      }
      if (await overlays.saveTemplate(templateDraft)) {
        setTemplateDraft(null);
      }
    },
    [overlays, templateDraft],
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
        onEditTemplate={editTemplate}
        onDuplicateTemplate={duplicateTemplate}
        onRequestDeleteTemplate={setPendingDeleteId}
        onSaveTemplate={(event) => void saveTemplate(event)}
        onValidateTemplate={() => void validateTemplate()}
        onResetTemplateToShipped={resetTemplateToShipped}
        validation={validation}
        preview={preview}
        previewFacet={activePreviewFacet}
        onPreviewFacetChange={setPreviewFacet}
        onShufflePreview={shufflePreview}
        sample={activeSample}
        thumbnails={thumbnails}
        setSample={(update) =>
          setSample((current) => {
            const base = current ?? EMPTY_SAMPLE;
            return typeof update === "function" ? update(base) : update;
          })
        }
      />
      <ConfirmDialog
        open={confirmRevert}
        title={t("settings.overlays.revertConfirmTitle")}
        description={t("settings.overlays.revertConfirm")}
        confirmLabel={t("settings.overlays.revertAll")}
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
            ? "settings.overlays.enableEpisodesTitle"
            : "settings.overlays.enablePostersTitle",
        )}
        description={t(
          pendingEnable?.which === "episodes"
            ? "settings.overlays.enableEpisodesConfirm"
            : "settings.overlays.enablePostersConfirm",
          { library: pendingEnable?.library.libraryName ?? "" },
        )}
        confirmLabel={t("settings.overlays.turnOn")}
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
            ? t("settings.overlays.diskEstimateLoading")
            : pendingEnable.estimate === null
              ? t("settings.overlays.diskEstimateError")
              : t(
                  pendingEnable.which === "episodes"
                    ? "settings.overlays.diskEstimateEpisodes"
                    : "settings.overlays.diskEstimatePosters",
                  {
                    size: formatBytes(pendingEnable.estimate.bytes),
                    count: pendingEnable.estimate.items,
                  },
                )}
        </p>
      </ConfirmDialog>
      <ConfirmDialog
        open={pendingDeleteTemplate !== null}
        title={t("settings.overlays.deleteTemplateTitle")}
        description={t(
          pendingDeleteTemplate?.shape === "EPISODE"
            ? "settings.overlays.deleteEpisodeTemplateConfirm"
            : "settings.overlays.deleteTemplateConfirm",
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
