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
  PosterOverlayPreviewFacet,
  PosterOverlaySample,
  PosterOverlayTemplateDraft,
  PosterOverlayTemplateValidation,
} from "@/lib/types/poster-overlays";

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
  const activePreviewFacet: PosterOverlayPreviewFacet =
    previewFacet ??
    (firstEnabledFacet === "series" || firstEnabledFacet === "anime"
      ? firstEnabledFacet
      : "movie");
  const { preview, shuffle: shufflePreview } = usePosterOverlayPreview(
    templateDraft && sample ? templateDraft.svg : null,
    activeSample,
    activePreviewFacet,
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

  const startTemplate = React.useCallback(() => {
    setTemplateDraft({
      id: "",
      name: "",
      svg: overview?.builtinTemplate ?? "",
    });
  }, [overview?.builtinTemplate]);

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
        onSetLibrary={(libraryId, enabled, templateId) =>
          void overlays.setLibrary(libraryId, enabled, templateId)
        }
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
        open={pendingDeleteTemplate !== null}
        title={t("settings.posterOverlays.deleteTemplateTitle")}
        description={t("settings.posterOverlays.deleteTemplateConfirm", {
          name: pendingDeleteTemplate?.name ?? "",
        })}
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
