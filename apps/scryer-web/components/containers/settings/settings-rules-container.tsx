import { graphQlRuleValidationResult } from "@/lib/utils/rego-diagnostics";
import { revealFirstRuleBuilderProblem } from "@/components/views/settings/rule-builder";
import { userFacingGraphQlErrorMessage } from "../../../lib/graphql/error-message.ts";
import {
  hasGraphQlErrorCode,
  hasGraphQlErrorReason,
} from "@/lib/graphql/error-message";
import { useRegoValidation } from "@/lib/hooks/use-rego-validation";
import {
  type FormEvent,
  useCallback,
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { RuleSetTestPanel } from "@/components/containers/settings/rule-set-test-panel";
import { SettingsRulesSection } from "@/components/views/settings/settings-rules-section";
import {
  TrackedRulePacksSection,
  type TrackedRulePackMember,
  type TrackedRulePackPreview,
  type TrackedRulePackRecord,
} from "@/components/views/settings/tracked-rule-packs-section";
import type { ArrCustomFormatDraft } from "@/components/views/settings/arr-custom-format-import-dialog";
import { useClient } from "urql";
import { useNavigate } from "react-router";
import type { ScoringRulesSection } from "@/components/root/types";
import { buildRulesPath } from "@/lib/utils/routing";
import { useTranslate } from "@/lib/context/translate-context";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import type { RuleSetRecord, RuleSetDraft } from "@/lib/types/rule-sets";
import {
  RULE_SET_INITIAL_DRAFT,
  copyRuleSetDraft,
  createRuleSetInput,
  isMissingRuleSetFacets,
  newScoringRuleBuilderDraft,
  ruleSetDraftFromRecord,
  scoringRuleBuilder,
  updateRuleSetInput,
} from "@/lib/utils/rule-sets";
import { useRuleBuilderEditor } from "@/lib/hooks/use-rule-builder-editor";
import {
  loadQualityProfileIdOptions,
  loadQualityProfileNames,
} from "@/lib/utils/rule-builder-catalogs";
import {
  isIncompleteRuleBuilderDraft,
  openRuleTemplateDraft,
} from "@/lib/utils/rule-builder-mode";
import { ruleTemplateBuilderModel } from "@/lib/constants/rule-template-builder-models";
import { useRuleBuilderSchema } from "@/lib/hooks/use-rule-builder-schema";
import { AUDIO_LANGUAGES } from "@/lib/constants/audio-languages";
import {
  SCORING_RULE_BUILDER_BASE,
  SCORING_RULE_BUILDER_SCHEMA,
} from "@/lib/utils/scoring-rule-builder-schema";
import { conflictingFrenchPack } from "@/lib/utils/trash-packs";
import {
  copiedFacets,
  type FacetScopeChange,
} from "@/lib/utils/rule-pack-facet-scope";
import { resolveRuleDetailRequest } from "@/lib/utils/rule-detail-request";
import {
  ruleSetQuery,
  ruleSetsQuery,
  trackedRulePacksQuery,
} from "@/lib/graphql/queries";
import {
  copyTrackedRulePackRuleMutation,
  createRuleSetMutation,
  deleteRuleSetMutation,
  installTrackedRulePackMutation,
  previewTrackedRulePackUpdateMutation,
  setTrackedRulePackSettingsMutation,
  toggleRuleSetMutation,
  uninstallTrackedRulePackMutation,
  updateTrackedRulePackMutation,
  updateRuleSetMutation,
} from "@/lib/graphql/mutations";
import { FORM_VALIDATION_STATUS } from "@/lib/utils/status-toast";

type PendingRuleEditorAction =
  | { type: "create" }
  | { type: "copy"; record: RuleSetRecord }
  | { type: "tracked-copy"; record: RuleSetRecord }
  | { type: "edit"; record: RuleSetRecord }
  | { type: "close" }
  | {
      type: "template";
      template: {
        id?: string;
        title: string;
        description: string;
        regoSource: string;
        appliedFacets?: string[];
      };
    }
  | { type: "import"; draft: ArrCustomFormatDraft }
  | null;

/// Audio languages as the scoring facts report them, picked by name.
const SCORING_BUILDER_STATIC_OPTIONS = {
  audioLanguageCodes: AUDIO_LANGUAGES.map((language) => ({
    value: language.code,
    label: language.name,
  })),
};

export function SettingsRulesContainer({
  canManageCatalogSettings,
  canManageSystemSettings,
  section = "rules",
}: {
  canManageCatalogSettings: boolean;
  canManageSystemSettings: boolean;
  section?: ScoringRulesSection;
}) {
  const navigate = useNavigate();
  const setGlobalStatus = useGlobalStatus();
  const t = useTranslate();
  const client = useClient();
  const canManageTrackedPacks =
    canManageCatalogSettings && canManageSystemSettings;
  const [ruleSetRecords, setRuleSetRecords] = useState<RuleSetRecord[]>([]);
  const [trackedRulePacks, setTrackedRulePacks] = useState<
    TrackedRulePackRecord[]
  >([]);
  const [trackedRulePacksLoaded, setTrackedRulePacksLoaded] = useState(false);
  const [mutatingRuleSetId, setMutatingRuleSetId] = useState<string | null>(
    null,
  );
  const [mutatingRulePackId, setMutatingRulePackId] = useState<string | null>(
    null,
  );
  const [editingRuleSetId, setEditingRuleSetId] = useState<string | null>(null);
  const [copyingTrackedRuleSetId, setCopyingTrackedRuleSetId] = useState<
    string | null
  >(null);
  const [isEditorOpen, setIsEditorOpen] = useState(false);
  const [pendingDeleteRuleSet, setPendingDeleteRuleSet] =
    useState<RuleSetRecord | null>(null);
  const [pendingEditorAction, setPendingEditorAction] =
    useState<PendingRuleEditorAction>(null);
  const [ruleSetDraft, setRuleSetDraft] = useState<RuleSetDraft>(() => ({
    ...RULE_SET_INITIAL_DRAFT,
  }));
  const [ruleSetDraftBaseline, setRuleSetDraftBaseline] =
    useState<RuleSetDraft>(() => ({
      ...RULE_SET_INITIAL_DRAFT,
    }));
  const { validating, validationResult, setValidationResult, validateDraft } =
    useRegoValidation(
      "release",
      ruleSetDraft.regoSource,
      editingRuleSetId,
      isEditorOpen,
    );
  const [translationDiagnostics, setTranslationDiagnostics] = useState<
    string[]
  >([]);
  const [focusImportedEditor, setFocusImportedEditor] = useState(false);
  const detailRequestRef = useRef(0);
  const reportLoadError = useCallback(
    (error: unknown) =>
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
        { level: "ERROR" },
      ),
    [setGlobalStatus, t],
  );
  const builderOptionLoaders = useMemo(
    () => ({
      qualityProfiles: () => loadQualityProfileNames(client),
      qualityProfileIds: () => loadQualityProfileIdOptions(client),
    }),
    [client],
  );
  const servedSchema = useRuleBuilderSchema(
    SCORING_RULE_BUILDER_BASE,
    SCORING_RULE_BUILDER_SCHEMA,
  );
  const builderBinding = useMemo(
    () => scoringRuleBuilder(servedSchema.schema),
    [servedSchema.schema],
  );
  const whenSchemaReady = servedSchema.whenReady;
  /// The draft the editor shows, for a template open that settles later.
  const shownDraftRef = useRef(ruleSetDraft);
  useLayoutEffect(() => {
    shownDraftRef.current = ruleSetDraft;
  }, [ruleSetDraft]);
  const builderEditor = useRuleBuilderEditor({
    binding: builderBinding,
    draft: ruleSetDraft,
    setDraft: setRuleSetDraft,
    isEditorOpen,
    optionLoaders: builderOptionLoaders,
    staticOptions: SCORING_BUILDER_STATIC_OPTIONS,
    onLoadError: reportLoadError,
  });
  const beginBuilderSession = builderEditor.beginSession;

  const closeRuleSetEditor = useCallback(() => {
    detailRequestRef.current += 1;
    setIsEditorOpen(false);
    setEditingRuleSetId(null);
    setCopyingTrackedRuleSetId(null);
    setRuleSetDraft(() => ({ ...RULE_SET_INITIAL_DRAFT }));
    setRuleSetDraftBaseline(() => ({ ...RULE_SET_INITIAL_DRAFT }));
    setValidationResult(null);
    setTranslationDiagnostics([]);
    setFocusImportedEditor(false);
  }, [setValidationResult]);

  const isRuleDraftDirty =
    JSON.stringify(ruleSetDraft) !== JSON.stringify(ruleSetDraftBaseline);

  const editorStateRef = useRef({
    isOpen: isEditorOpen,
    isDirty: isRuleDraftDirty,
  });
  useLayoutEffect(() => {
    editorStateRef.current = {
      isOpen: isEditorOpen,
      isDirty: isRuleDraftDirty,
    };
  }, [isEditorOpen, isRuleDraftDirty]);

  const openCreateRuleEditor = useCallback(async () => {
    const request = (detailRequestRef.current += 1);
    const binding = scoringRuleBuilder(await whenSchemaReady());
    if (request !== detailRequestRef.current) return;
    const nextDraft = newScoringRuleBuilderDraft(binding);
    setEditingRuleSetId(null);
    setCopyingTrackedRuleSetId(null);
    setRuleSetDraft(nextDraft);
    setRuleSetDraftBaseline(nextDraft);
    beginBuilderSession(nextDraft);
    setValidationResult(null);
    setTranslationDiagnostics([]);
    setFocusImportedEditor(false);
    setIsEditorOpen(true);
  }, [beginBuilderSession, setValidationResult, whenSchemaReady]);

  const openEditRuleEditor = useCallback(
    async (record: RuleSetRecord) => {
      const request = (detailRequestRef.current += 1);
      const binding = scoringRuleBuilder(await whenSchemaReady());
      if (request !== detailRequestRef.current) return;
      const nextDraft = ruleSetDraftFromRecord(record, binding);
      setEditingRuleSetId(record.id);
      setCopyingTrackedRuleSetId(null);
      setRuleSetDraft(nextDraft);
      setRuleSetDraftBaseline(nextDraft);
      beginBuilderSession(nextDraft);
      setValidationResult(null);
      setTranslationDiagnostics([]);
      setFocusImportedEditor(false);
      setIsEditorOpen(true);
      setGlobalStatus(t("status.editingRule", { name: record.name }));
    },
    [
      beginBuilderSession,
      setValidationResult,
      setGlobalStatus,
      t,
      whenSchemaReady,
    ],
  );

  const openCopyRuleEditor = useCallback(
    async (record: RuleSetRecord) => {
      const request = (detailRequestRef.current += 1);
      const binding = scoringRuleBuilder(await whenSchemaReady());
      if (request !== detailRequestRef.current) return;
      const nextDraft = copyRuleSetDraft(record, binding);
      setEditingRuleSetId(null);
      setCopyingTrackedRuleSetId(null);
      setRuleSetDraft(nextDraft);
      setRuleSetDraftBaseline(nextDraft);
      beginBuilderSession(nextDraft);
      setValidationResult(null);
      setTranslationDiagnostics([]);
      setFocusImportedEditor(false);
      setIsEditorOpen(true);
    },
    [beginBuilderSession, setValidationResult, whenSchemaReady],
  );

  const openTrackedRuleCopyEditor = useCallback(
    async (record: RuleSetRecord) => {
      const request = (detailRequestRef.current += 1);
      const binding = scoringRuleBuilder(await whenSchemaReady());
      if (request !== detailRequestRef.current) return;
      const nextDraft = copyRuleSetDraft(record, binding);
      setEditingRuleSetId(null);
      setCopyingTrackedRuleSetId(record.id);
      setRuleSetDraft(nextDraft);
      setRuleSetDraftBaseline(nextDraft);
      beginBuilderSession(nextDraft);
      setValidationResult(null);
      setTranslationDiagnostics([]);
      setFocusImportedEditor(false);
      setIsEditorOpen(true);
    },
    [beginBuilderSession, setValidationResult, whenSchemaReady],
  );

  const openTemplateRuleEditor = useCallback(
    (template: {
      id?: string;
      title: string;
      description: string;
      regoSource: string;
      appliedFacets?: string[];
    }) => {
      const request = (detailRequestRef.current += 1);
      return openRuleTemplateDraft<RuleSetDraft>({
        schema: servedSchema.schema,
        whenSchemaReady,
        binding: scoringRuleBuilder,
        draft: {
          ...RULE_SET_INITIAL_DRAFT,
          name: template.title.toLowerCase().replace(/[^a-z0-9]+/g, "_"),
          description: template.description,
          regoSource: template.regoSource,
          appliedFacets: template.appliedFacets ?? [],
        },
        model: (schema) =>
          template.id ? ruleTemplateBuilderModel(schema, template.id) : null,
        open: (nextDraft) => {
          shownDraftRef.current = nextDraft;
          setEditingRuleSetId(null);
          setCopyingTrackedRuleSetId(null);
          setRuleSetDraft(nextDraft);
          setRuleSetDraftBaseline(nextDraft);
          beginBuilderSession(nextDraft);
          setValidationResult(null);
          setTranslationDiagnostics([]);
          setFocusImportedEditor(false);
          setIsEditorOpen(true);
        },
        isShowing: (draft) =>
          request === detailRequestRef.current &&
          shownDraftRef.current === draft,
      });
    },
    [
      beginBuilderSession,
      servedSchema.schema,
      setValidationResult,
      whenSchemaReady,
    ],
  );

  const openImportedRuleEditor = useCallback(
    (imported: ArrCustomFormatDraft) => {
      detailRequestRef.current += 1;
      const nextDraft = {
        ...RULE_SET_INITIAL_DRAFT,
        name: imported.name.trim() || t("settings.arrImportDraftName"),
        description: imported.description,
        regoSource: imported.regoSource,
        appliedFacets: imported.appliedFacets,
      };
      setEditingRuleSetId(null);
      setCopyingTrackedRuleSetId(null);
      setRuleSetDraft(nextDraft);
      setRuleSetDraftBaseline(nextDraft);
      beginBuilderSession(nextDraft);
      setValidationResult(null);
      setTranslationDiagnostics(imported.translationDiagnostics);
      setFocusImportedEditor(true);
      setIsEditorOpen(true);
    },
    [beginBuilderSession, setValidationResult, t],
  );

  const loadRuleSetDetail = useCallback(
    async (id: string, request: number): Promise<RuleSetRecord | null> => {
      try {
        const { data, error } = await client
          .query(ruleSetQuery, { id })
          .toPromise();
        if (error) throw error;
        return data.ruleSet as RuleSetRecord | null;
      } catch (error) {
        if (request === detailRequestRef.current) {
          setGlobalStatus(
            userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
            { level: "ERROR" },
          );
        }
        return null;
      }
    },
    [client, setGlobalStatus, t],
  );

  const requestCreateRuleEditor = useCallback(() => {
    if (!isEditorOpen || !isRuleDraftDirty) {
      openCreateRuleEditor();
      return;
    }
    detailRequestRef.current += 1;
    setPendingEditorAction({ type: "create" });
  }, [isEditorOpen, isRuleDraftDirty, openCreateRuleEditor]);

  const requestEditRuleSet = useCallback(
    async (record: RuleSetRecord) => {
      const request = ++detailRequestRef.current;
      const result = await resolveRuleDetailRequest(
        request,
        () => detailRequestRef.current,
        () => loadRuleSetDetail(record.id, request),
        () => editorStateRef.current,
      );
      if (result.type === "ignore") return;
      if (result.type === "open") {
        openEditRuleEditor(result.detail);
        return;
      }
      setPendingEditorAction({ type: "edit", record: result.detail });
    },
    [loadRuleSetDetail, openEditRuleEditor],
  );

  const requestCopyRuleSet = useCallback(
    async (record: RuleSetRecord) => {
      const request = ++detailRequestRef.current;
      const result = await resolveRuleDetailRequest(
        request,
        () => detailRequestRef.current,
        () => loadRuleSetDetail(record.id, request),
        () => editorStateRef.current,
      );
      if (result.type === "ignore") return;
      if (result.type === "open") {
        openCopyRuleEditor(result.detail);
        return;
      }
      setPendingEditorAction({ type: "copy", record: result.detail });
    },
    [loadRuleSetDetail, openCopyRuleEditor],
  );

  const requestTrackedRuleCopy = useCallback(
    async (member: TrackedRulePackMember) => {
      if (!member.ruleSetId) return;
      const request = ++detailRequestRef.current;
      const result = await resolveRuleDetailRequest(
        request,
        () => detailRequestRef.current,
        () => loadRuleSetDetail(member.ruleSetId, request),
        () => editorStateRef.current,
      );
      if (result.type === "ignore") return;
      const record = {
        ...result.detail,
        appliedFacets: copiedFacets(member),
      };
      if (result.type === "open") {
        openTrackedRuleCopyEditor(record);
      } else {
        setPendingEditorAction({ type: "tracked-copy", record });
      }
    },
    [loadRuleSetDetail, openTrackedRuleCopyEditor],
  );

  const requestCloseRuleEditor = useCallback(() => {
    if (!isEditorOpen) return;
    if (!isRuleDraftDirty) {
      closeRuleSetEditor();
      return;
    }
    detailRequestRef.current += 1;
    setPendingEditorAction({ type: "close" });
  }, [closeRuleSetEditor, isEditorOpen, isRuleDraftDirty]);

  const requestApplyTemplate = useCallback(
    (template: {
      id?: string;
      title: string;
      description: string;
      regoSource: string;
      appliedFacets?: string[];
    }) => {
      if (!isEditorOpen || !isRuleDraftDirty) {
        openTemplateRuleEditor(template);
        return;
      }
      detailRequestRef.current += 1;
      setPendingEditorAction({ type: "template", template });
    },
    [isEditorOpen, isRuleDraftDirty, openTemplateRuleEditor],
  );

  const requestImportCustomFormats = useCallback(
    (draft: ArrCustomFormatDraft) => {
      if (!isEditorOpen || !isRuleDraftDirty) {
        openImportedRuleEditor(draft);
        return;
      }
      detailRequestRef.current += 1;
      setPendingEditorAction({ type: "import", draft });
    },
    [isEditorOpen, isRuleDraftDirty, openImportedRuleEditor],
  );

  const refreshRuleSets = useCallback(async () => {
    try {
      const { data, error } = await client.query(ruleSetsQuery, {}).toPromise();
      if (error) throw error;
      setRuleSetRecords(data.ruleSets || []);
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
        { level: "ERROR" },
      );
    }
  }, [client, setGlobalStatus, t]);

  const refreshTrackedRulePacks = useCallback(async () => {
    try {
      const { data, error } = await client
        .query(trackedRulePacksQuery, {})
        .toPromise();
      if (error) throw error;
      setTrackedRulePacks(data.trackedRulePacks || []);
      setTrackedRulePacksLoaded(true);
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToLoad"), t),
        { level: "ERROR" },
      );
    }
  }, [client, setGlobalStatus, t]);

  useEffect(() => {
    void refreshRuleSets();
    void refreshTrackedRulePacks();
  }, [refreshRuleSets, refreshTrackedRulePacks]);

  const updateTrackedRulePackSettings = useCallback(
    async (
      pack: TrackedRulePackRecord,
      changes: Partial<
        Pick<TrackedRulePackRecord, "autoUpdate" | "members">
      > & {
        tagFilters?: { templateId: string; tags: string[] }[];
        facetScopes?: FacetScopeChange[];
      },
      ruleSetId?: string | null,
    ) => {
      const members = changes.members ?? pack.members;
      setMutatingRulePackId(pack.packId);
      if (ruleSetId) setMutatingRuleSetId(ruleSetId);
      try {
        const { error } = await client
          .mutation(setTrackedRulePackSettingsMutation, {
            packId: pack.packId,
            enabledTemplateIds: members
              .filter((member) => !member.removed && member.enabled)
              .map((member) => member.templateId),
            priorities: members.flatMap((member) =>
              !member.removed && member.priority !== null
                ? [{ templateId: member.templateId, priority: member.priority }]
                : [],
            ),
            autoUpdate: changes.autoUpdate ?? pack.autoUpdate,
            expectedRevision: pack.revision,
            tagFilters: changes.tagFilters ?? [],
            facetScopes: changes.facetScopes ?? [],
          })
          .toPromise();
        if (error) throw error;
        await Promise.all([refreshRuleSets(), refreshTrackedRulePacks()]);
        return true;
      } catch (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.failedToUpdate"), t),
          { level: "ERROR" },
        );
        return false;
      } finally {
        setMutatingRulePackId(null);
        if (ruleSetId) setMutatingRuleSetId(null);
      }
    },
    [client, refreshRuleSets, refreshTrackedRulePacks, setGlobalStatus, t],
  );

  const installTrackedRulePack = useCallback(
    async (packId: string, templateIds: string[]) => {
      setMutatingRulePackId(packId);
      try {
        const { error } = await client
          .mutation(installTrackedRulePackMutation, { packId, templateIds })
          .toPromise();
        if (error) throw error;
        await Promise.all([refreshRuleSets(), refreshTrackedRulePacks()]);
      } catch (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.failedToUpdate"), t),
          { level: "ERROR" },
        );
      } finally {
        setMutatingRulePackId(null);
      }
    },
    [client, refreshRuleSets, refreshTrackedRulePacks, setGlobalStatus, t],
  );

  const previewTrackedRulePackUpdate = useCallback(
    async (
      pack: TrackedRulePackRecord,
    ): Promise<TrackedRulePackPreview | null> => {
      setMutatingRulePackId(pack.packId);
      try {
        const { data, error } = await client
          .mutation(previewTrackedRulePackUpdateMutation, {
            packId: pack.packId,
          })
          .toPromise();
        if (error) throw error;
        return data.previewTrackedRulePackUpdate;
      } catch (error) {
        const message = userFacingGraphQlErrorMessage(error, "", t);
        const alreadyCurrent = hasGraphQlErrorReason(
          error,
          "RULE_PACK_UP_TO_DATE",
          "VALIDATION_ERROR",
        );
        setGlobalStatus(
          alreadyCurrent
            ? t("error.rulePackUpToDate")
            : message || t("status.failedToUpdate"),
          alreadyCurrent ? undefined : { level: "ERROR" },
        );
        return null;
      } finally {
        setMutatingRulePackId(null);
      }
    },
    [client, setGlobalStatus, t],
  );

  const applyTrackedRulePackUpdate = useCallback(
    async (pack: TrackedRulePackRecord, preview: TrackedRulePackPreview) => {
      setMutatingRulePackId(pack.packId);
      try {
        const { error } = await client
          .mutation(updateTrackedRulePackMutation, {
            packId: pack.packId,
            version: preview.version,
            digest: preview.digest,
            revision: preview.revision,
          })
          .toPromise();
        if (error) throw error;
        await Promise.all([refreshRuleSets(), refreshTrackedRulePacks()]);
      } catch (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.failedToUpdate"), t),
          { level: "ERROR" },
        );
      } finally {
        setMutatingRulePackId(null);
      }
    },
    [client, refreshRuleSets, refreshTrackedRulePacks, setGlobalStatus, t],
  );

  const uninstallTrackedRulePack = useCallback(
    async (pack: TrackedRulePackRecord) => {
      setMutatingRulePackId(pack.packId);
      try {
        const { error } = await client
          .mutation(uninstallTrackedRulePackMutation, {
            packId: pack.packId,
            revision: pack.revision,
          })
          .toPromise();
        if (error) throw error;
        await Promise.all([refreshRuleSets(), refreshTrackedRulePacks()]);
      } catch (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.failedToUpdate"), t),
          { level: "ERROR" },
        );
      } finally {
        setMutatingRulePackId(null);
      }
    },
    [client, refreshRuleSets, refreshTrackedRulePacks, setGlobalStatus, t],
  );

  const setTrackedRulePackMemberTagFilter = useCallback(
    async (
      pack: TrackedRulePackRecord,
      member: TrackedRulePackMember,
      tags: string[],
    ) => {
      if (member.removed || !member.ruleSetId) return false;
      return updateTrackedRulePackSettings(
        pack,
        { tagFilters: [{ templateId: member.templateId, tags }] },
        member.ruleSetId,
      );
    },
    [updateTrackedRulePackSettings],
  );

  const setTrackedRulePackFacetScopes = useCallback(
    async (
      pack: TrackedRulePackRecord,
      facetScopes: FacetScopeChange[] | null,
      member?: TrackedRulePackMember,
    ) => {
      if (facetScopes === null) {
        setGlobalStatus(t("settings.rulePackFacetScopeLast"), {
          ...FORM_VALIDATION_STATUS,
          level: "WARNING",
        });
        return false;
      }
      return updateTrackedRulePackSettings(
        pack,
        { facetScopes },
        member?.ruleSetId,
      );
    },
    [setGlobalStatus, t, updateTrackedRulePackSettings],
  );

  const toggleTrackedRulePackMember = useCallback(
    async (pack: TrackedRulePackRecord, member: TrackedRulePackMember) => {
      if (member.removed || !member.ruleSetId) return false;
      return updateTrackedRulePackSettings(
        pack,
        {
          members: pack.members.map((current) =>
            current.templateId === member.templateId
              ? { ...current, enabled: !current.enabled }
              : current,
          ),
        },
        member.ruleSetId,
      );
    },
    [updateTrackedRulePackSettings],
  );

  const deleteRuleSet = async (record: RuleSetRecord) => {
    setPendingDeleteRuleSet(record);
  };

  const toggleRuleSetEnabled = useCallback(
    async (record: RuleSetRecord) => {
      // The French locale packs read contradictory score sets, so the backend
      // refuses to enable a second one; catch it here for a translated message.
      if (!record.enabled) {
        const conflict = conflictingFrenchPack(ruleSetRecords, record);
        if (conflict) {
          setGlobalStatus(
            t("settings.trashPackFrenchConflict", { name: conflict.name }),
          );
          return;
        }
      }
      setMutatingRuleSetId(record.id);
      try {
        const { error } = await client
          .mutation(toggleRuleSetMutation, {
            input: { id: record.id, enabled: !record.enabled },
          })
          .toPromise();
        if (error) throw error;
        setGlobalStatus(
          t("status.ruleToggled", {
            name: record.name,
            state: record.enabled ? t("label.disabled") : t("label.enabled"),
          }),
        );
        await refreshRuleSets();
      } catch (error) {
        setGlobalStatus(
          userFacingGraphQlErrorMessage(error, t("status.failedToUpdate"), t),
          { level: "ERROR" },
        );
      } finally {
        setMutatingRuleSetId(null);
      }
    },
    [client, refreshRuleSets, ruleSetRecords, setGlobalStatus, t],
  );

  const confirmDeleteRuleSet = async () => {
    if (!pendingDeleteRuleSet) return;
    const record = pendingDeleteRuleSet;
    setMutatingRuleSetId(record.id);
    try {
      const { error } = await client
        .mutation(deleteRuleSetMutation, { id: record.id })
        .toPromise();
      if (error) throw error;
      setGlobalStatus(t("status.ruleDeleted", { name: record.name }), {
        level: "SUCCESS",
      });
      await refreshRuleSets();
      if (editingRuleSetId === record.id) {
        closeRuleSetEditor();
      }
    } catch (error) {
      setGlobalStatus(
        userFacingGraphQlErrorMessage(error, t("status.failedToDelete"), t),
        { level: "ERROR" },
      );
    } finally {
      setMutatingRuleSetId(null);
      setPendingDeleteRuleSet(null);
    }
  };

  const confirmPendingEditorAction = useCallback(() => {
    if (!pendingEditorAction) return;
    if (pendingEditorAction.type === "create") {
      openCreateRuleEditor();
    } else if (pendingEditorAction.type === "copy") {
      openCopyRuleEditor(pendingEditorAction.record);
    } else if (pendingEditorAction.type === "tracked-copy") {
      openTrackedRuleCopyEditor(pendingEditorAction.record);
    } else if (pendingEditorAction.type === "edit") {
      openEditRuleEditor(pendingEditorAction.record);
    } else if (pendingEditorAction.type === "template") {
      openTemplateRuleEditor(pendingEditorAction.template);
    } else if (pendingEditorAction.type === "import") {
      openImportedRuleEditor(pendingEditorAction.draft);
    } else {
      closeRuleSetEditor();
    }
    setPendingEditorAction(null);
  }, [
    closeRuleSetEditor,
    openCreateRuleEditor,
    openCopyRuleEditor,
    openEditRuleEditor,
    openImportedRuleEditor,
    openTrackedRuleCopyEditor,
    openTemplateRuleEditor,
    pendingEditorAction,
  ]);

  const submitRuleSet = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (
      builderEditor.attached &&
      isIncompleteRuleBuilderDraft(builderBinding, ruleSetDraft)
    ) {
      setValidationResult({
        valid: false,
        errors: [t("settings.ruleBuilderIncomplete")],
      });
      // The problems are marked in the builder: show it and go to the first.
      builderEditor.setMode("simple");
      if (builderBinding.schema)
        revealFirstRuleBuilderProblem(builderBinding.schema);
      return;
    }
    const payload = {
      name: ruleSetDraft.name.trim(),
      description: ruleSetDraft.description.trim(),
      regoSource: ruleSetDraft.regoSource,
      enabled: ruleSetDraft.enabled,
      priority: ruleSetDraft.priority,
      appliedFacets: ruleSetDraft.appliedFacets,
      builderModel: ruleSetDraft.builderModel,
    };

    if (!payload.name || !payload.regoSource.trim()) {
      setValidationResult({
        valid: false,
        errors: [t("settings.ruleValidationRequired")],
      });
      return;
    }

    if (isMissingRuleSetFacets(ruleSetDraft)) {
      setValidationResult({
        valid: false,
        errors: [t("error.reason.RULE_FACETS_UNREADABLE")],
      });
      return;
    }

    const validation = await validateDraft();
    if (!validation?.valid) {
      return;
    }

    setMutatingRuleSetId(editingRuleSetId || copyingTrackedRuleSetId || "new");
    try {
      if (editingRuleSetId) {
        const { error } = await client
          .mutation(updateRuleSetMutation, {
            input: updateRuleSetInput(
              editingRuleSetId,
              payload,
              builderBinding,
            ),
          })
          .toPromise();
        if (error) throw error;
        if (payload.enabled !== ruleSetDraftBaseline.enabled) {
          const { error: toggleError } = await client
            .mutation(toggleRuleSetMutation, {
              input: { id: editingRuleSetId, enabled: payload.enabled },
            })
            .toPromise();
          if (toggleError) throw toggleError;
        }
        setGlobalStatus(t("status.ruleUpdated"), { level: "SUCCESS" });
      } else if (copyingTrackedRuleSetId) {
        const { error } = await client
          .mutation(copyTrackedRulePackRuleMutation, {
            ruleSetId: copyingTrackedRuleSetId,
            name: payload.name,
            description: payload.description,
            regoSource: payload.regoSource,
            appliedFacets: payload.appliedFacets,
            priority: payload.priority,
          })
          .toPromise();
        if (error) throw error;
        setGlobalStatus(t("status.ruleCreated"), { level: "SUCCESS" });
      } else {
        const { error } = await client
          .mutation(createRuleSetMutation, {
            input: createRuleSetInput(payload, builderBinding),
          })
          .toPromise();
        if (error) throw error;
        setGlobalStatus(t("status.ruleCreated"), { level: "SUCCESS" });
      }
      closeRuleSetEditor();
      await Promise.all([refreshRuleSets(), refreshTrackedRulePacks()]);
    } catch (error) {
      const message = userFacingGraphQlErrorMessage(
        error,
        t("status.failedToUpdate"),
        t,
      );
      if (hasGraphQlErrorCode(error, "VALIDATION_ERROR")) {
        setValidationResult(graphQlRuleValidationResult(error, message));
        return;
      }
      setGlobalStatus(message || t("status.failedToUpdate"), {
        level: "ERROR",
      });
    } finally {
      setMutatingRuleSetId(null);
    }
  };

  const trackedRuleSetIds = new Set(
    trackedRulePacks.flatMap((pack) =>
      pack.members
        .map((member) => member.ruleSetId)
        .filter((id): id is string => Boolean(id)),
    ),
  );
  const editableRuleSetRecords = (
    trackedRulePacksLoaded ? ruleSetRecords : []
  ).filter((record) => !trackedRuleSetIds.has(record.id));

  return (
    <>
      <SettingsRulesSection
        section={section}
        canManageTrackedPacks={canManageTrackedPacks}
        isEditorOpen={isEditorOpen}
        editorMode={
          copyingTrackedRuleSetId
            ? "copy"
            : editingRuleSetId
              ? "edit"
              : "create"
        }
        editingRuleSetId={editingRuleSetId}
        ruleSetDraft={ruleSetDraft}
        setRuleSetDraft={setRuleSetDraft}
        builderMode={builderEditor.mode}
        setBuilderMode={builderEditor.setMode}
        editRegoSource={builderEditor.editSource}
        setBuilderModel={builderEditor.setModel}
        editAsRego={builderEditor.editAsRego}
        builderOptions={builderEditor.options}
        builderSchema={servedSchema.schema}
        builderStatus={servedSchema.status}
        submitRuleSet={submitRuleSet}
        mutatingRuleSetId={mutatingRuleSetId}
        resetRuleSetDraft={requestCloseRuleEditor}
        startCreateRuleSet={requestCreateRuleEditor}
        ruleSetRecords={editableRuleSetRecords}
        copyRuleSet={requestCopyRuleSet}
        editRuleSet={requestEditRuleSet}
        toggleRuleSetEnabled={toggleRuleSetEnabled}
        deleteRuleSet={deleteRuleSet}
        validating={validating}
        validationResult={validationResult}
        applyTemplate={requestApplyTemplate}
        importCustomFormats={requestImportCustomFormats}
        refreshRuleSets={refreshRuleSets}
        translationDiagnostics={translationDiagnostics}
        focusEditor={focusImportedEditor}
        onEditorFocused={() => setFocusImportedEditor(false)}
        testScoring={({ open, onOpenChange }) => (
          <RuleSetTestPanel
            draft={ruleSetDraft}
            editRuleSetId={editingRuleSetId}
            copySourceRuleSetId={copyingTrackedRuleSetId}
            open={open}
            onOpenChange={onOpenChange}
          />
        )}
        trackedRulePacks={
          <TrackedRulePacksSection
            packs={trackedRulePacks}
            canManage={canManageTrackedPacks}
            mutatingPackId={mutatingRulePackId}
            mutatingRuleSetId={mutatingRuleSetId}
            onPreviewUpdate={previewTrackedRulePackUpdate}
            onApplyUpdate={applyTrackedRulePackUpdate}
            onSetAutoUpdate={(pack, enabled) =>
              updateTrackedRulePackSettings(pack, { autoUpdate: enabled })
            }
            onUninstall={uninstallTrackedRulePack}
            onToggleMember={toggleTrackedRulePackMember}
            onSetMemberTagFilter={setTrackedRulePackMemberTagFilter}
            onSetFacetScopes={setTrackedRulePackFacetScopes}
            onCopyMember={(member) => {
              // The editor lives on the Rules pane, so the copy opens there.
              navigate(buildRulesPath("scoring", "rules"));
              void requestTrackedRuleCopy(member);
            }}
          />
        }
        installedRulePackIds={trackedRulePacks.map((pack) => pack.packId)}
        installTrackedRulePack={installTrackedRulePack}
        installingRulePackId={mutatingRulePackId}
      />
      <ConfirmDialog
        open={pendingDeleteRuleSet !== null}
        title={t("label.delete")}
        description={
          pendingDeleteRuleSet
            ? t("status.deletingRule", { name: pendingDeleteRuleSet.name })
            : ""
        }
        confirmLabel={t("label.delete")}
        cancelLabel={t("label.cancel")}
        isBusy={mutatingRuleSetId !== null}
        onConfirm={confirmDeleteRuleSet}
        onCancel={() => setPendingDeleteRuleSet(null)}
      />
      <ConfirmDialog
        open={pendingEditorAction !== null}
        title={t("settings.ruleConfirmDiscardTitle")}
        description={t("settings.ruleConfirmDiscardDescription")}
        confirmLabel={
          pendingEditorAction?.type === "create"
            ? t("settings.ruleCreateNew")
            : pendingEditorAction?.type === "copy"
              ? t("settings.ruleCopyAsCustom")
              : pendingEditorAction?.type === "template"
                ? t("settings.ruleApplyTemplate")
                : pendingEditorAction?.type === "import"
                  ? t("settings.arrImportApply")
                  : pendingEditorAction?.type === "edit"
                    ? t("label.edit")
                    : t("label.discard")
        }
        cancelLabel={t("label.cancel")}
        isBusy={mutatingRuleSetId !== null}
        onConfirm={confirmPendingEditorAction}
        onCancel={() => setPendingEditorAction(null)}
      />
    </>
  );
}
