import { userFacingGraphQlErrorMessage } from "../../lib/graphql/error-message.ts";
import { useCallback, useEffect, useRef, useState } from "react";
import { useNavigate, useSearchParams } from "react-router";
import { toast } from "@/components/ui/sonner";
import { useClient } from "urql";

import {
  browsePathQuery,
  librariesQuery,
  qualityProfilesInitQuery,
  setupStatusQuery,
  setupWizardProviderTypesInitQuery,
} from "@/lib/graphql/queries";
import {
  saveQualityProfileSettingsMutation,
  updateLibraryMutation,
  completeSetupMutation,
} from "@/lib/graphql/mutations";
import {
  buildDownloadClientTypeOptions,
  setupWizardDownloadClientTypeOptions,
} from "@/lib/utils/download-clients";
import { useDownloadClientSetup } from "@/lib/hooks/use-download-client-setup";
import {
  useIndexerSetup,
  type SetupIndexerProviderOption,
} from "@/lib/hooks/use-indexer-setup";
import { dispatchNavigationBadgesRefresh } from "@/lib/events/navigation-badges";
import { usePluginManagement } from "@/lib/hooks/use-plugin-management";
import { useSetupRulePacks } from "@/lib/hooks/use-setup-rule-packs";
import { localPathStyleFromRuntimeValue } from "@/lib/utils/local-path-style";
import {
  addSetupRoot,
  emptySetupMediaRoots,
  plannedSetupRootSaves,
  removeSetupRoot,
  replaceSetupRoot,
  runAdvisorySetupMediaPathSave,
  SETUP_MEDIA_PATH_LABEL_KEYS,
  setDefaultSetupRoot,
  setupMediaLibraries,
  setupMediaRootsFromLibraries,
  setupRootsNeedStoredRoots,
  type SetupMediaLibraries,
  type SetupMediaPathField,
  type SetupMediaRoots,
  type SetupRoot,
} from "@/lib/utils/setup-media-paths";
import {
  qualityProfileSettingsToEntries,
  qualityProfileEntryToMutationInput,
} from "@/lib/utils/quality-profiles";
import type {
  FacetQualityPrefs,
  QualityTargetId,
  ViewCategoryId,
} from "@/lib/types/quality-profiles";
import type { ProviderTypeInfo } from "@/lib/types";

import ScryerLogo from "@/components/scryer-logo";
import { cn } from "@/lib/utils";
import { SetupProgressBar } from "./setup-progress-bar";
import { SetupWelcomeView } from "./setup-welcome-view";
import { SetupAppearanceView } from "./setup-appearance-view";
import { SetupPrivacyView } from "./setup-privacy-view";
import { SetupVisibilityView } from "./setup-visibility-view";
import { SetupPersonaView } from "./setup-persona-view";
import { SetupMediaPathsView } from "./setup-media-paths-view";
import { SetupDownloadClientView } from "./setup-download-client-view";
import { SetupIndexerView } from "./setup-indexer-view";
import { SetupSummaryView } from "./setup-summary-view";
import {
  withSetupStepOutcome,
  type SetupStepOutcomes,
  type SetupSummaryStep,
} from "@/lib/utils/setup-step-outcomes";
import SetupImportWizard from "./setup-import-wizard";
import { SetupPluginsView } from "./setup-plugins-view";
import { SetupRestoreView } from "./setup-restore-view";
import { useSetupIntroTarget } from "./setup-intro";
import { useGlassSetupDefault } from "./use-glass-setup-default";

/** Steps both paths show before the import wizard's own first step. */
const IMPORT_STEP_OFFSET = 3;

const FALLBACK_PROVIDER_OPTIONS: SetupIndexerProviderOption[] = [];

interface SetupWizardContainerProps {
  t: (
    key: string,
    values?: Record<string, string | number | boolean | null | undefined>,
  ) => string;
  isReentry?: boolean;
}

function formatQualityTarget(target: QualityTargetId): string {
  switch (target) {
    case "8k":
      return "8K";
    case "4k":
      return "4K";
    case "1080p":
      return "1080P";
  }
  return target;
}

export function SetupWizardContainer({
  t,
  isReentry,
}: SetupWizardContainerProps) {
  useGlassSetupDefault();
  const client = useClient();
  const navigate = useNavigate();

  const tImport = useCallback(
    (key: string, values?: Record<string, unknown>) =>
      t(
        key,
        values as
          | Record<string, string | number | boolean | null | undefined>
          | undefined,
      ),
    [t],
  );

  // ── Wizard path + step (URL-driven for browser back/forward) ──────
  const [searchParams, setSearchParams] = useSearchParams();
  const wizardPath: "fresh" | "import" | "restore" =
    searchParams.get("path") === "import"
      ? "import"
      : searchParams.get("path") === "restore"
        ? "restore"
        : "fresh";
  const currentStep = parseInt(searchParams.get("step") || "0", 10);
  const [canRestoreSetup, setCanRestoreSetup] = useState(false);

  const [restoreAvailabilityChecked, setRestoreAvailabilityChecked] =
    useState(false);
  const headerLogoRef = useSetupIntroTarget<HTMLDivElement>(
    restoreAvailabilityChecked,
  );

  const goToStep = useCallback(
    (step: number, path?: "fresh" | "import" | "restore") => {
      const p = path ?? wizardPath;
      // Only the wizard position changes; reentry, language and any other
      // parameter the page was opened with stay.
      setSearchParams((current) => {
        const next = new URLSearchParams(current);
        if (step === 0) {
          next.delete("path");
          next.delete("step");
        } else {
          next.set("path", p);
          next.set("step", String(step));
        }
        return next;
      });
    },
    [wizardPath, setSearchParams],
  );

  const [stepOutcomes, setStepOutcomes] = useState<SetupStepOutcomes>({});
  const leaveStep = useCallback(
    (step: SetupSummaryStep, outcome: "saved" | "skipped", next: number) => {
      setStepOutcomes((current) =>
        withSetupStepOutcome(current, step, outcome),
      );
      goToStep(next);
    },
    [goToStep],
  );

  // The import wizard numbers its own steps from Connect (1). The container
  // shows Appearance, What you see and Privacy first, so its steps sit three
  // later, and the wizard's "back to 0" returns to Privacy. The path parameter is widened because
  // the wizard only ever passes "import" or undefined.
  const goToImportStep = useCallback(
    (step: number, path?: string) =>
      goToStep(
        step + IMPORT_STEP_OFFSET,
        path as "fresh" | "import" | "restore" | undefined,
      ),
    [goToStep],
  );

  useEffect(() => {
    let cancelled = false;
    setCanRestoreSetup(false);
    setRestoreAvailabilityChecked(false);

    client
      .query(setupStatusQuery, {}, { requestPolicy: "network-only" })
      .toPromise()
      .then(({ data }) => {
        if (cancelled) return;
        setCanRestoreSetup(data?.setupStatus?.setupComplete === false);
      })
      .catch(() => {
        if (cancelled) return;
        setCanRestoreSetup(false);
      })
      .finally(() => {
        if (cancelled) return;
        setRestoreAvailabilityChecked(true);
      });

    return () => {
      cancelled = true;
    };
  }, [client]);

  useEffect(() => {
    if (
      wizardPath !== "restore" ||
      !restoreAvailabilityChecked ||
      canRestoreSetup
    ) {
      return;
    }

    setSearchParams(
      (current) => {
        const next = new URLSearchParams(current);
        next.delete("path");
        next.delete("step");
        return next;
      },
      { replace: true },
    );
  }, [
    canRestoreSetup,
    restoreAvailabilityChecked,
    setSearchParams,
    wizardPath,
  ]);

  // ── Step 4 (fresh) / Step 6 (import): Quality Preferences ─────────
  const [facetPrefs, setFacetPrefs] = useState<
    Record<ViewCategoryId, FacetQualityPrefs>
  >({
    MOVIE: { quality: "1080p", persona: "BALANCED" },
    SERIES: { quality: "1080p", persona: "BALANCED" },
    ANIME: { quality: "1080p", persona: "BALANCED" },
  });
  const [personaSaving, setPersonaSaving] = useState(false);

  // ── Step 5 (fresh): Media Paths ─────────────────────────────────────
  const [mediaRoots, setMediaRoots] =
    useState<SetupMediaRoots>(emptySetupMediaRoots);
  const [mediaPathsSaving, setMediaPathsSaving] = useState(false);
  const [mediaPathsError, setMediaPathsError] = useState<string | null>(null);
  const [invalidMediaPaths, setInvalidMediaPaths] = useState<string[]>([]);
  const [mediaPathValidationUnavailable, setMediaPathValidationUnavailable] =
    useState(false);
  // Each facet's default library as saved, so a re-run shows every root it
  // already has and saves only the libraries that were changed.
  const mediaLibraries = useRef<Promise<SetupMediaLibraries> | null>(null);
  const mediaRootsEdited = useRef(false);
  // Whether the rows show the stored roots. Until they do, saving them would
  // replace the stored roots.
  const mediaRootsSeeded = useRef(false);

  const loadMediaLibraries = useCallback(() => {
    mediaLibraries.current ??= client
      .query(librariesQuery, {}, { requestPolicy: "network-only" })
      .toPromise()
      .then(({ data, error }) => {
        if (error) throw error;
        return setupMediaLibraries(data?.libraries ?? []);
      })
      .catch((error: unknown) => {
        mediaLibraries.current = null;
        throw error;
      });
    return mediaLibraries.current;
  }, [client]);

  useEffect(() => {
    if (wizardPath !== "fresh") return;
    let cancelled = false;
    loadMediaLibraries()
      .then((libraries) => {
        if (cancelled || mediaRootsEdited.current) return;
        setMediaRoots(setupMediaRootsFromLibraries(libraries));
        mediaRootsSeeded.current = true;
      })
      .catch(() => {});
    return () => {
      cancelled = true;
    };
  }, [loadMediaLibraries, wizardPath]);

  // ── Step 7 (fresh): Download Client ─────────────────────────────────
  const {
    dcDraft,
    dcLocalPathStyle,
    setDcLocalPathStyle,
    setDcTypeOptions,
    availableDcTypeOptions,
    selectedDcConfigFields,
    dcTesting,
    dcTestResult,
    dcSaving,
    dcSaved,
    dcSavedName,
    dcError,
    handleDcDraftChange,
    testDownloadClient,
    handleDcTestAndSave,
  } = useDownloadClientSetup({ client, t });

  // ── Step 8 (fresh): Indexer ─────────────────────────────────────────
  const {
    idxName,
    idxProviderType,
    idxConfigValues,
    idxProviderOptions,
    setIdxProviderOptions,
    idxTesting,
    idxTestResult,
    idxSaving,
    idxSaved,
    idxError,
    handleIdxNameChange,
    handleIdxProviderTypeChange,
    handleIdxConfigValueChange,
    testIndexer,
    handleIdxTestAndSave,
  } = useIndexerSetup({ client, t });

  // ── Summary / Finish (fresh path) ───────────────────────────────────
  const [finishingAction, setFinishingAction] = useState<"finish" | null>(null);
  const finishing = finishingAction !== null;

  const refreshProviderOptions = useCallback(async () => {
    try {
      const { data, error } = await client
        .query(setupWizardProviderTypesInitQuery, {})
        .toPromise();
      if (
        error &&
        !data?.downloadClientProviderTypes &&
        !data?.indexerProviderTypes
      )
        throw error;

      setDcLocalPathStyle(
        localPathStyleFromRuntimeValue(data?.runtimeInfo?.runtimePathStyle),
      );
      setDcTypeOptions(
        setupWizardDownloadClientTypeOptions(
          buildDownloadClientTypeOptions(
            (data?.downloadClientProviderTypes as
              ProviderTypeInfo[] | undefined) ?? [],
          ),
        ),
      );

      if (data?.indexerProviderTypes?.length) {
        setIdxProviderOptions(
          data.indexerProviderTypes.map((provider: ProviderTypeInfo) => ({
            value: provider.providerType,
            label: provider.name,
            defaultBaseUrl: provider.defaultBaseUrl || undefined,
            configFields: provider.configFields ?? [],
          })),
        );
      } else {
        setIdxProviderOptions(FALLBACK_PROVIDER_OPTIONS);
      }
    } catch {
      setDcTypeOptions(
        setupWizardDownloadClientTypeOptions(
          buildDownloadClientTypeOptions([]),
        ),
      );
      setIdxProviderOptions(FALLBACK_PROVIDER_OPTIONS);
    }
  }, [client, setDcLocalPathStyle, setDcTypeOptions, setIdxProviderOptions]);

  const {
    plugins,
    pluginsLoading,
    pluginsRefreshing,
    mutatingPluginIds,
    pluginProgress,
    pluginErrors,
    pluginsError,
    refreshPluginsRegistry,
    installPlugin,
    uninstallPlugin,
  } = usePluginManagement({ client, t, refreshProviderOptions });
  const { rulePacks, rulePacksLoading, setRulePackEnabled } = useSetupRulePacks(
    {
      client,
      active: wizardPath === "fresh" && currentStep === 6,
      t,
    },
  );

  // ── Step labels per path ────────────────────────────────────────────
  const stepLabels =
    wizardPath === "import"
      ? [
          t("setup.stepAppearance"),
          t("setup.stepVisibility"),
          t("setup.stepPrivacy"),
          t("setup.stepConnect"),
          t("setup.stepLibraries"),
          t("setup.stepQuality"),
          t("setup.stepSources"),
          t("setup.stepSummary"),
        ]
      : wizardPath === "restore"
        ? [t("setup.stepRestore")]
        : [
            t("setup.stepAppearance"),
            t("setup.stepVisibility"),
            t("setup.stepPrivacy"),
            t("setup.stepPersona"),
            t("setup.stepMediaPaths"),
            t("setup.stepPlugins"),
            t("setup.stepDownloadClient"),
            t("setup.stepIndexer"),
            t("setup.stepSummary"),
          ];

  // ── Quality preferences save (per-facet) ────────────────────────────
  const saveFacetQualityPrefs = useCallback(
    async (nextStep: number) => {
      setPersonaSaving(true);
      try {
        const { data } = await client
          .query(qualityProfilesInitQuery, {})
          .toPromise();
        const existingProfiles = qualityProfileSettingsToEntries(
          data?.qualityProfileSettings,
        );

        // Build per-facet profiles from templates
        const WIZARD_FACETS: { facet: ViewCategoryId; name: string }[] = [
          { facet: "MOVIE", name: "Movies" },
          { facet: "SERIES", name: "Series" },
          { facet: "ANIME", name: "Anime" },
        ];
        const wizardProfileIds = WIZARD_FACETS.map((f) => `wizard-${f.facet}`);
        const builtinProfileIds = ["8k", "4k", "1080p"];
        const keptProfiles = existingProfiles.filter(
          (p) =>
            !wizardProfileIds.includes(p.id) &&
            !builtinProfileIds.includes(p.id),
        );

        for (const { facet, name } of WIZARD_FACETS) {
          const prefs = facetPrefs[facet];
          const template = existingProfiles.find((p) => p.id === prefs.quality);
          if (template) {
            const profileName = `${name} (${formatQualityTarget(prefs.quality)})`;
            keptProfiles.push({
              id: `wizard-${facet}`,
              name: profileName,
              criteria: { ...template.criteria },
            });
          }
        }

        await client
          .mutation(saveQualityProfileSettingsMutation, {
            input: {
              profiles: keptProfiles.map(qualityProfileEntryToMutationInput),
              globalProfileId: null,
              globalScoringPersona: null,
              categorySelections: WIZARD_FACETS.map(({ facet }) => ({
                scope: facet,
                profileId: `wizard-${facet}`,
                inheritGlobal: false,
              })),
              categoryPersonaSelections: WIZARD_FACETS.map(({ facet }) => ({
                scope: facet,
                persona: facetPrefs[facet].persona,
                inheritGlobal: false,
              })),
              replaceExisting: true,
            },
          })
          .toPromise();

        leaveStep("quality", "saved", nextStep);
      } catch (err) {
        console.warn("Failed to save quality preferences, continuing", err);
        goToStep(nextStep);
      } finally {
        setPersonaSaving(false);
      }
    },
    [client, facetPrefs, goToStep, leaveStep],
  );

  // ── Media paths save ────────────────────────────────────────────────
  const editMediaRoots = useCallback(
    (field: SetupMediaPathField, edit: (roots: SetupRoot[]) => SetupRoot[]) => {
      mediaRootsEdited.current = true;
      setMediaPathValidationUnavailable(false);
      setMediaRoots((current) => ({
        ...current,
        [field]: edit(current[field]),
      }));
    },
    [],
  );

  // Thrown by the save when it had to show the stored roots instead; compared
  // by identity, never by message.
  const storedRootsShownInstead = useRef(new Error("stored roots shown"));

  const saveMediaPaths = useCallback(async () => {
    setMediaPathsSaving(true);
    setMediaPathsError(null);
    let savingField: SetupMediaPathField | null = null;
    try {
      await runAdvisorySetupMediaPathSave({
        roots: mediaRoots,
        validatePath: async (path) => {
          const { error } = await client
            .query(browsePathQuery, { path }, { requestPolicy: "network-only" })
            .toPromise();
          return error;
        },
        onValidation: ({ invalidPaths, unavailable }) => {
          setInvalidMediaPaths(invalidPaths);
          setMediaPathValidationUnavailable(unavailable);
        },
        save: async () => {
          const libraries = await loadMediaLibraries();
          if (setupRootsNeedStoredRoots(mediaRootsSeeded.current, libraries)) {
            // The rows were edited before the stored roots loaded. Show the
            // stored roots for review rather than saving over them.
            setMediaRoots(setupMediaRootsFromLibraries(libraries));
            mediaRootsSeeded.current = true;
            throw storedRootsShownInstead.current;
          }
          for (const save of plannedSetupRootSaves(mediaRoots, libraries)) {
            savingField = save.field;
            const { data, error } = await client
              .mutation(updateLibraryMutation, {
                input: {
                  libraryId: save.libraryId,
                  roots: save.roots,
                  ...(save.removedRootIds.length > 0
                    ? { removedRootIds: save.removedRootIds }
                    : {}),
                },
              })
              .toPromise();
            if (error) throw error;
            // A retired root takes its pending imports off the badge.
            dispatchNavigationBadgesRefresh();
            // Saved, so going back and pressing Next again changes nothing.
            libraries[save.field] = setupMediaLibraries(
              data?.updateLibrary ? [data.updateLibrary] : [],
            )[save.field] ?? { id: save.libraryId, roots: save.roots };
          }
          savingField = null;
        },
        onSaved: ({ invalidPaths, unavailable }) => {
          if (invalidPaths.length > 0) {
            toast.warning(t("setup.mediaPathsNotReachableWarning"));
          } else if (unavailable) {
            toast.warning(t("setup.mediaPathsVerificationUnavailable"));
          }
          leaveStep("mediaPaths", "saved", 6);
        },
      });
    } catch (err) {
      if (err === storedRootsShownInstead.current) {
        setMediaPathsError(t("setup.mediaPathsStoredRootsLoaded"));
        return;
      }
      const message = userFacingGraphQlErrorMessage(
        err,
        t("error.fallback.failedToSave"),
        t,
      );
      setMediaPathsError(
        savingField
          ? `${t(SETUP_MEDIA_PATH_LABEL_KEYS[savingField])}: ${message}`
          : message,
      );
    } finally {
      setMediaPathsSaving(false);
    }
  }, [client, leaveStep, loadMediaLibraries, mediaRoots, t]);

  // ── Complete setup ──────────────────────────────────────────────────
  const navigateAfterSetup = useCallback(() => {
    navigate(isReentry ? "/settings" : "/movies", { replace: true });
  }, [isReentry, navigate]);

  const finishSetup = useCallback(async () => {
    setFinishingAction("finish");
    try {
      const { data, error } = await client
        .mutation(completeSetupMutation, {})
        .toPromise();
      if (error) {
        throw error;
      }
      if (!data?.completeSetup?.completed) {
        throw new Error(t("setup.connectError"));
      }
      navigateAfterSetup();
    } catch {
      navigateAfterSetup();
    } finally {
      setFinishingAction(null);
    }
  }, [client, navigateAfterSetup, t]);

  // ── Render ──────────────────────────────────────────────────────────

  // Step mapping for progress bar (step 0 = welcome, not shown in bar)
  const progressStep = currentStep > 0 ? currentStep - 1 : -1;
  const isWideImportStep =
    currentStep === 0 ||
    (wizardPath === "import" && (currentStep === 4 || currentStep === 5));
  // Quality (3) and Sources (4) are dense, multi-column tables — the narrow
  // shell crushes the library identity column. Give them a comfortable
  // mid-width so names and facet pills aren't truncated.
  const isMediumImportStep =
    wizardPath === "import" && (currentStep === 6 || currentStep === 7);
  const isAppearanceStep =
    (wizardPath === "fresh" || wizardPath === "import") && currentStep === 1;
  const isVisibilityStep =
    (wizardPath === "fresh" || wizardPath === "import") && currentStep === 2;
  const isPersonaStep = wizardPath === "fresh" && currentStep === 4;
  const isPluginsStep = wizardPath === "fresh" && currentStep === 6;
  const shellMaxWidth = isWideImportStep
    ? "max-w-6xl"
    : isMediumImportStep
      ? "max-w-4xl"
      : isPluginsStep
        ? "max-w-6xl"
        : isPersonaStep || isAppearanceStep || isVisibilityStep
          ? "max-w-3xl"
          : "max-w-2xl";

  return (
    <div
      className={cn(
        "mx-auto flex min-h-screen w-full flex-col items-center justify-center px-4 py-10 max-sm:px-3 max-sm:pt-[calc(env(safe-area-inset-top)+1.25rem)] max-sm:pb-[calc(env(safe-area-inset-bottom)+1.25rem)]",
        shellMaxWidth,
      )}
    >
      {wizardPath !== "import" ? (
        <div className="setup-intro-header mb-8 flex max-sm:mb-5 items-center">
          <div ref={headerLogoRef} className="setup-intro-logo">
            <ScryerLogo className="h-20 w-20 max-sm:h-14 max-sm:w-14" />
          </div>
        </div>
      ) : null}

      {currentStep > 0 && (
        <div className="mb-8 w-full max-sm:mb-5">
          <SetupProgressBar
            currentStep={progressStep}
            stepLabels={stepLabels}
            onStepClick={(i) => goToStep(i + 1, wizardPath)}
          />
        </div>
      )}

      {/* ── Step 0: Welcome (shared) ─────────────────────────────────── */}
      {currentStep === 0 && (
        <SetupWelcomeView
          t={t}
          onFreshSetup={() => goToStep(1, "fresh")}
          onImportSetup={() => goToStep(1, "import")}
          onRestoreSetup={() => goToStep(1, "restore")}
          onSkip={finishSetup}
          skipping={finishing}
          canRestoreSetup={canRestoreSetup}
        />
      )}

      {/* ════════════════════════════════════════════════════════════════ */}
      {/* FRESH PATH                                                      */}
      {/* ════════════════════════════════════════════════════════════════ */}

      {currentStep === 1 &&
        (wizardPath === "fresh" || wizardPath === "import") && (
          <SetupAppearanceView
            t={t}
            onNext={() => goToStep(2)}
            onBack={() => goToStep(0)}
          />
        )}

      {currentStep === 2 &&
        (wizardPath === "fresh" || wizardPath === "import") && (
          <SetupVisibilityView
            t={t}
            onNext={() => goToStep(3)}
            onBack={() => goToStep(1)}
          />
        )}

      {currentStep === 3 &&
        (wizardPath === "fresh" || wizardPath === "import") && (
          <SetupPrivacyView
            t={t}
            onNext={() => goToStep(4)}
            onBack={() => goToStep(2)}
          />
        )}

      {currentStep === 4 && wizardPath === "fresh" && (
        <SetupPersonaView
          t={t}
          facetPrefs={facetPrefs}
          onFacetPrefsChange={(facet, prefs) =>
            setFacetPrefs((prev) => ({ ...prev, [facet]: prefs }))
          }
          onNext={() => saveFacetQualityPrefs(5)}
          onBack={() => goToStep(3)}
          onSkip={() => leaveStep("quality", "skipped", 5)}
          saving={personaSaving}
        />
      )}

      {currentStep === 5 && wizardPath === "fresh" && (
        <SetupMediaPathsView
          t={t}
          roots={mediaRoots}
          onAddRoot={(field, path) =>
            editMediaRoots(field, (roots) => addSetupRoot(roots, path))
          }
          onReplaceRoot={(field, index, path) =>
            editMediaRoots(field, (roots) =>
              replaceSetupRoot(roots, index, path),
            )
          }
          onRemoveRoot={(field, index) =>
            editMediaRoots(field, (roots) => removeSetupRoot(roots, index))
          }
          onSetDefaultRoot={(field, index) =>
            editMediaRoots(field, (roots) => setDefaultSetupRoot(roots, index))
          }
          onNext={saveMediaPaths}
          onBack={() => goToStep(4)}
          onSkip={() => leaveStep("mediaPaths", "skipped", 6)}
          saving={mediaPathsSaving}
          error={mediaPathsError}
          invalidPaths={invalidMediaPaths}
          validationUnavailable={mediaPathValidationUnavailable}
        />
      )}

      {currentStep === 6 && wizardPath === "fresh" && (
        <SetupPluginsView
          t={t}
          plugins={plugins}
          loading={pluginsLoading}
          refreshing={pluginsRefreshing}
          mutatingPluginIds={mutatingPluginIds}
          pluginProgress={pluginProgress}
          pluginErrors={pluginErrors}
          error={pluginsError}
          rulePacks={rulePacks}
          rulePacksLoading={rulePacksLoading}
          onRefreshRegistry={refreshPluginsRegistry}
          onInstallPlugin={installPlugin}
          onUninstallPlugin={uninstallPlugin}
          onSetRulePackEnabled={(packId, enabled) =>
            void setRulePackEnabled(packId, enabled)
          }
          onNext={() => goToStep(7)}
          onBack={() => goToStep(5)}
        />
      )}

      {currentStep === 7 && wizardPath === "fresh" && (
        <SetupDownloadClientView
          t={t}
          draft={dcDraft}
          downloadClientTypeOptions={availableDcTypeOptions}
          configFields={selectedDcConfigFields}
          localPathStyle={dcLocalPathStyle}
          onDraftChange={handleDcDraftChange}
          onTestConnection={dcSaved ? testDownloadClient : handleDcTestAndSave}
          onNext={() => leaveStep("downloadClient", "saved", 8)}
          onBack={() => goToStep(6)}
          onSkip={() =>
            leaveStep("downloadClient", dcSaved ? "saved" : "skipped", 8)
          }
          testing={dcTesting}
          testResult={dcTestResult}
          saving={dcSaving}
          saved={dcSaved}
          error={dcError}
        />
      )}

      {currentStep === 8 && wizardPath === "fresh" && (
        <SetupIndexerView
          t={t}
          name={idxName}
          providerType={idxProviderType}
          configValues={idxConfigValues}
          providerOptions={idxProviderOptions}
          onNameChange={handleIdxNameChange}
          onProviderTypeChange={handleIdxProviderTypeChange}
          onConfigValueChange={handleIdxConfigValueChange}
          onTestConnection={idxSaved ? testIndexer : handleIdxTestAndSave}
          onNext={() => leaveStep("indexer", "saved", 9)}
          onBack={() => goToStep(7)}
          onSkip={() => leaveStep("indexer", idxSaved ? "saved" : "skipped", 9)}
          testing={idxTesting}
          testResult={idxTestResult}
          saving={idxSaving}
          saved={idxSaved}
          error={idxError}
        />
      )}

      {currentStep === 9 && wizardPath === "fresh" && (
        <SetupSummaryView
          t={t}
          facetPrefs={facetPrefs}
          moviesPaths={mediaRoots.movies.map((root) => root.path)}
          seriesPaths={mediaRoots.series.map((root) => root.path)}
          animePaths={mediaRoots.anime.map((root) => root.path)}
          downloadClientName={
            dcSavedName ?? (dcDraft.name || dcDraft.clientType)
          }
          indexerName={idxName || idxProviderType}
          stepOutcomes={stepOutcomes}
          onFinish={finishSetup}
          onBack={() => goToStep(8)}
          finishing={finishing}
          finishingAction={finishingAction}
        />
      )}

      {/* ════════════════════════════════════════════════════════════════ */}
      {/* IMPORT PATH                                                     */}
      {/* ════════════════════════════════════════════════════════════════ */}

      {currentStep === 1 && wizardPath === "restore" && canRestoreSetup && (
        <SetupRestoreView t={t} onBack={() => goToStep(0)} />
      )}

      {wizardPath === "import" && currentStep > IMPORT_STEP_OFFSET && (
        <SetupImportWizard
          client={client}
          t={tImport}
          currentStep={currentStep - IMPORT_STEP_OFFSET}
          goToStep={goToImportStep}
          onExit={navigateAfterSetup}
        />
      )}
    </div>
  );
}
