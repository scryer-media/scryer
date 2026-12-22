import * as React from "react";
import { Eye, ListPlus } from "lucide-react";

import { LabeledFieldset } from "@/components/common/labeled-fieldset";
import { LoadingMark } from "@/components/common/loading-mark";
import { Button } from "@/components/ui/button";
import { CheckboxField } from "@/components/ui/checkbox";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import {
  Input,
  integerInputProps,
  sanitizeDigits,
} from "@/components/ui/input";
import { RadioGroup, RadioGroupItem } from "@/components/ui/radio-group";
import { SingleSelectField } from "@/components/ui/select";
import { ActionTooltip } from "@/components/ui/tooltip";
import { useTranslate } from "@/lib/context/translate-context";
import { useSessionUser, type AuthUser } from "@/lib/hooks/use-auth";
import {
  hasLibraryPermission,
  LIBRARY_PERMISSIONS,
} from "@/lib/utils/permissions";
import { defaultMonitorTypeForFacet } from "@/lib/facets/helpers";
import { useTitleTagDefinitions } from "@/lib/hooks/use-title-tag-definitions";
import type {
  ListMode,
  ListPreview,
  ListProviderItem,
  ListProviderManifest,
  ListSourceDraft,
  ListSubscription,
  ListSubscriptionDraft,
} from "@/lib/types/lists";
import type { Facet } from "@/lib/types/titles";
import {
  defaultListRoute,
  emptyListDraft,
  findProviderItem,
  followListOfferedKinds,
  isListMediaParam,
  isListOrderParam,
  LIST_ORDER_LABEL_KEYS,
  listKindsFromSourceParams,
  isListModeSelectable,
  LIST_KINDS,
  LIST_ON_LEAVE_OPTIONS,
  listDraftProblems,
  listKindLabelKey,
  listModeLabelKey,
  listOnLeaveLabelKey,
  missingSourceParams,
  PUBLIC_LIST_MODES,
  setListParam,
  subscriptionToDraft,
} from "@/lib/utils/lists";

import { ListFiltersFields } from "./list-filters-fields";
import { ListPreviewSummary } from "./list-preview-summary";
import { ListRouteCard } from "./list-route-card";
import { ProviderTile } from "./provider-tile";
import type { ListRouteOptions } from "./lists-view";
import { useFacets } from "@/lib/facets/use-facets";

export type FollowListTarget =
  | {
      kind: "new";
      source: ListSourceDraft;
      manifest: ListProviderManifest | null;
      item: ListProviderItem | null;
      name: string;
      kinds: Facet[];
      preview: ListPreview | null;
    }
  | {
      kind: "edit";
      subscription: ListSubscription;
      manifest: ListProviderManifest | null;
    };

type FollowListDialogProps = {
  target: FollowListTarget | null;
  routeOptions: ListRouteOptions;
  onClose: () => void;
  onPreviewSource: (source: ListSourceDraft) => Promise<ListPreview | null>;
  onPreviewSubscription: (
    id: string,
    draft?: ListSubscriptionDraft,
  ) => Promise<ListPreview | null>;
  onSubscribe: (
    source: ListSourceDraft,
    draft: ListSubscriptionDraft,
  ) => Promise<boolean>;
  onUpdate: (id: string, draft: ListSubscriptionDraft) => Promise<boolean>;
};

const ID = "follow-list";

function initialDraft(
  target: FollowListTarget,
  routeOptions: ListRouteOptions,
  user: AuthUser | null,
): ListSubscriptionDraft {
  if (target.kind === "edit") {
    const draft = subscriptionToDraft(target.subscription);
    const item =
      target.manifest &&
      findProviderItem(
        [target.manifest],
        target.subscription.source.provider,
        target.subscription.source.sourceType,
      )?.item;
    draft.kinds = listKindsFromSourceParams(
      draft.kinds,
      item?.params ?? [],
      target.subscription.source.params,
      true,
    );
    return draft;
  }
  const draft = emptyListDraft(
    target.name,
    listKindsFromSourceParams(
      target.kinds,
      target.item?.params ?? [],
      target.source.params,
    ),
  );
  if (target.source.credentialId) draft.mode = "REQUEST";
  draft.routes = target.kinds.map((kind) => {
    const route = defaultListRoute(
      kind,
      routeOptions.libraries,
      defaultMonitorTypeForFacet(kind),
    );
    const library = routeOptions.libraries.find(
      (entry) => entry.id === route.libraryId,
    );
    if (
      target.source.credentialId &&
      !hasLibraryPermission(
        user,
        route.libraryId,
        LIBRARY_PERMISSIONS.manageTitles,
      )
    ) {
      route.qualityProfileId =
        library?.requestQualityProfileDefaultId ??
        library?.requestQualityProfileIds?.[0] ??
        null;
      route.rootFolderId = null;
    }
    return route;
  });
  return draft;
}

export function FollowListDialog(props: FollowListDialogProps) {
  const { target, onClose } = props;
  return (
    <Dialog
      open={target !== null}
      onOpenChange={(open) => (!open ? onClose() : undefined)}
    >
      {target ? (
        <FollowListDialogBody
          key={dialogKey(target)}
          {...props}
          target={target}
        />
      ) : null}
    </Dialog>
  );
}

function dialogKey(target: FollowListTarget): string {
  return target.kind === "edit"
    ? `edit:${target.subscription.id}`
    : `new:${target.source.provider}:${target.source.sourceType}:${target.source.url ?? ""}`;
}

function FollowListDialogBody({
  target,
  routeOptions,
  onClose,
  onPreviewSource,
  onPreviewSubscription,
  onSubscribe,
  onUpdate,
}: FollowListDialogProps & { target: FollowListTarget }) {
  const t = useTranslate();
  const user = useSessionUser();
  const { values: visibleFacetValues } = useFacets();
  const { definitions: tagDefinitions, loading: tagsLoading } =
    useTitleTagDefinitions();
  const [draft, setDraft] = React.useState(() => {
    const initial = initialDraft(target, routeOptions, user);
    if (target.kind === "new") {
      // A new follow starts on the visible kinds only; an edit keeps what the
      // subscription already follows.
      const visibleKinds = visibleFacetValues(initial.kinds);
      if (visibleKinds.length > 0) initial.kinds = visibleKinds;
    }
    return initial;
  });
  const [source, setSource] = React.useState<ListSourceDraft | null>(
    target.kind === "new"
      ? {
          ...target.source,
          params: [
            ...target.source.params.filter(
              (param) =>
                !target.item?.params.some(
                  (definition) =>
                    definition.key === param.key &&
                    isListMediaParam(definition),
                ),
            ),
            ...(target.item?.params
              .filter(isListMediaParam)
              .map((param) => ({ key: param.key, value: "__include__" })) ??
              []),
          ],
        }
      : null,
  );
  const [preview, setPreview] = React.useState<ListPreview | null>(null);
  const [previewDraftKey, setPreviewDraftKey] = React.useState<string | null>(
    null,
  );
  const draftKey = JSON.stringify({ draft, source });
  const [previewing, setPreviewing] = React.useState(false);
  const [saving, setSaving] = React.useState(false);

  const manifest = target.manifest;
  const item = target.kind === "new" ? target.item : null;
  const paramDefinitions = (item?.params ?? []).filter(
    (param) => !isListMediaParam(param),
  );
  const sourceItem =
    target.kind === "new"
      ? target.item
      : manifest
        ? (findProviderItem(
            [manifest],
            manifest.providerType,
            target.subscription.source.sourceType,
          )?.item ?? null)
        : null;
  const offeredKinds: readonly Facet[] = visibleFacetValues(
    followListOfferedKinds({
      requestedKinds: target.kind === "new" ? target.kinds : null,
      sourceKinds: sourceItem?.kinds,
      providerCoverage: manifest?.coverage,
      savedKinds: target.kind === "edit" ? target.subscription.kinds : null,
    }),
    draft.kinds,
  );

  const missingParams = source
    ? missingSourceParams(paramDefinitions, source.params)
    : [];
  const personal =
    target.kind === "new"
      ? !!target.source.credentialId
      : target.subscription.scope === "PERSONAL";
  const canDirectAdd =
    draft.kinds.length > 0 &&
    draft.kinds.every((kind) =>
      hasLibraryPermission(
        user,
        draft.routes.find((route) => route.kind === kind)?.libraryId,
        LIBRARY_PERMISSIONS.manageTitles,
      ),
    );
  const modes: readonly ListMode[] = personal
    ? canDirectAdd
      ? ["ADD", "REQUEST"]
      : ["REQUEST"]
    : PUBLIC_LIST_MODES;
  const problems = listDraftProblems(draft);
  const canSave =
    !saving &&
    problems.length === 0 &&
    missingParams.length === 0 &&
    modes.includes(draft.mode);

  const toggleKind = (kind: Facet, checked: boolean) => {
    setDraft((current) => {
      const kinds = checked
        ? LIST_KINDS.filter(
            (entry) => entry === kind || current.kinds.includes(entry),
          )
        : current.kinds.filter((entry) => entry !== kind);
      const routes = current.routes.some((route) => route.kind === kind)
        ? current.routes
        : [
            ...current.routes,
            defaultListRoute(
              kind,
              routeOptions.libraries,
              defaultMonitorTypeForFacet(kind),
            ),
          ];
      return { ...current, kinds, routes };
    });
  };

  const runPreview = async () => {
    setPreviewing(true);
    try {
      setPreview(
        target.kind === "edit"
          ? await onPreviewSubscription(target.subscription.id, draft)
          : source
            ? await onPreviewSource({
                ...source,
                previewFilters: draft.filters,
                previewKinds: draft.kinds,
                previewMaxPerSync: draft.maxPerSync,
              })
            : null,
      );
      setPreviewDraftKey(draftKey);
    } finally {
      setPreviewing(false);
    }
  };

  const save = async () => {
    if (!canSave) return;
    setSaving(true);
    try {
      const ok =
        target.kind === "edit"
          ? await onUpdate(target.subscription.id, draft)
          : source
            ? await onSubscribe(source, draft)
            : false;
      if (ok) onClose();
    } finally {
      setSaving(false);
    }
  };

  const sourceLabel =
    target.kind === "edit"
      ? target.subscription.source.sourceType
      : (item?.name ?? target.source.sourceType);

  return (
    <DialogContent
      id={`${ID}-dialog`}
      className="max-h-[90vh] gap-0 overflow-y-auto p-0 sm:max-w-3xl"
    >
      <DialogHeader className="border-b border-[var(--scry-border3)] p-5 sm:p-6">
        <div className="flex items-center gap-3">
          <ProviderTile provider={manifest} />
          <div className="min-w-0">
            <DialogTitle className="font-display text-[19px]">
              {target.kind === "edit"
                ? t("lists.follow.editTitle")
                : t("lists.follow.title")}
            </DialogTitle>
            <DialogDescription className="truncate">
              {[manifest?.name, sourceLabel].filter(Boolean).join(" · ")}
            </DialogDescription>
          </div>
        </div>
      </DialogHeader>

      <div className="space-y-6 p-5 sm:p-6">
        {source && !source.fixedParams && paramDefinitions.length > 0 ? (
          <LabeledFieldset label={t("lists.follow.sourceHeading")}>
            <div className="grid gap-3 sm:grid-cols-2">
              {paramDefinitions.map((definition) => {
                const value =
                  source.params.find((param) => param.key === definition.key)
                    ?.value ?? "";
                const onValue = (next: string) => {
                  setSource((current) =>
                    current
                      ? {
                          ...current,
                          params: setListParam(
                            current.params,
                            definition.key,
                            next,
                          ),
                        }
                      : current,
                  );
                  setPreview(null);
                };
                const fieldId = `${ID}-param-${definition.key}`;
                // The order is the same choice on every provider, so it reads the same way here.
                const order = isListOrderParam(definition);
                return definition.options.length > 0 ? (
                  <SingleSelectField
                    key={definition.key}
                    id={fieldId}
                    label={order ? t("lists.follow.order") : definition.label}
                    description={
                      order ? t("lists.follow.orderHint") : undefined
                    }
                    placeholder={
                      order ? t("lists.follow.orderUnset") : undefined
                    }
                    required={definition.required}
                    value={value}
                    options={definition.options.map((option) => ({
                      value: option,
                      label:
                        order && LIST_ORDER_LABEL_KEYS[option]
                          ? t(LIST_ORDER_LABEL_KEYS[option])
                          : option,
                    }))}
                    onValueChange={onValue}
                  />
                ) : (
                  <label
                    key={definition.key}
                    className="space-y-1.5"
                    htmlFor={fieldId}
                  >
                    <span className="block text-sm font-medium text-[var(--scry-ink2)]">
                      {definition.label}
                      {definition.required ? (
                        <span aria-hidden="true"> *</span>
                      ) : null}
                    </span>
                    <Input
                      id={fieldId}
                      value={value}
                      inputMode={definition.type === "URL" ? "url" : undefined}
                      onChange={(event) => onValue(event.target.value)}
                    />
                  </label>
                );
              })}
            </div>
          </LabeledFieldset>
        ) : null}

        <label className="block space-y-1.5" htmlFor={`${ID}-name`}>
          <span className="block text-sm font-medium text-[var(--scry-ink2)]">
            {t("lists.follow.name")}
          </span>
          <Input
            id={`${ID}-name`}
            value={draft.name}
            onChange={(event) =>
              setDraft((current) => ({ ...current, name: event.target.value }))
            }
          />
        </label>

        <LabeledFieldset label={t("lists.follow.kinds")}>
          <div className="flex flex-wrap gap-x-6 gap-y-2">
            {offeredKinds.map((kind) => (
              <CheckboxField
                key={kind}
                id={`${ID}-kind-${kind.toLowerCase()}`}
                label={t(listKindLabelKey(kind))}
                checked={draft.kinds.includes(kind)}
                onCheckedChange={(checked) =>
                  toggleKind(kind, checked === true)
                }
              />
            ))}
          </div>
        </LabeledFieldset>

        <LabeledFieldset label={t("lists.follow.modeHeading")}>
          <RadioGroup
            value={draft.mode}
            onValueChange={(mode) =>
              setDraft((current) => ({ ...current, mode: mode as ListMode }))
            }
            className="grid gap-2 sm:grid-cols-2"
          >
            {modes.map((mode) => {
              const selectable = isListModeSelectable(mode);
              const option = (
                <label
                  key={mode}
                  htmlFor={`${ID}-mode-${mode.toLowerCase()}`}
                  className="flex w-full items-start gap-2 rounded-[10px] border border-[var(--scry-border3)] bg-[var(--scry-inset)] p-3 text-sm"
                >
                  <RadioGroupItem
                    id={`${ID}-mode-${mode.toLowerCase()}`}
                    value={mode}
                    disabled={!selectable}
                    className="mt-0.5"
                  />
                  <span className={selectable ? undefined : "opacity-60"}>
                    <span className="block font-medium text-[var(--scry-ink2)]">
                      {t(listModeLabelKey(mode))}
                    </span>
                  </span>
                </label>
              );
              return selectable ? (
                option
              ) : (
                <ActionTooltip
                  key={mode}
                  content={t("lists.mode.discoverUnavailable")}
                  wrapperClassName="flex"
                >
                  {option}
                </ActionTooltip>
              );
            })}
          </RadioGroup>
        </LabeledFieldset>

        {draft.kinds.length > 0 ? (
          // Each card's own header says what it routes, so the group needs no visible heading.
          <section
            className="space-y-3"
            aria-label={t("lists.follow.routesHeading")}
          >
            {draft.kinds.map((kind) => {
              const route =
                draft.routes.find((entry) => entry.kind === kind) ??
                defaultListRoute(
                  kind,
                  routeOptions.libraries,
                  defaultMonitorTypeForFacet(kind),
                );
              return (
                <ListRouteCard
                  filters={draft.filters}
                  onFiltersChange={(filters) =>
                    setDraft((current) => ({ ...current, filters }))
                  }
                  key={kind}
                  kind={kind}
                  route={route}
                  libraries={routeOptions.libraries}
                  seedMonitoringFromLibrary={target.kind === "new"}
                  requestOnly={
                    personal &&
                    !hasLibraryPermission(
                      user,
                      route.libraryId,
                      LIBRARY_PERMISSIONS.manageTitles,
                    )
                  }
                  qualityProfiles={
                    personal &&
                    !hasLibraryPermission(
                      user,
                      route.libraryId,
                      LIBRARY_PERMISSIONS.manageTitles,
                    )
                      ? routeOptions.qualityProfiles.filter((profile) => {
                          const library = routeOptions.libraries.find(
                            (entry) => entry.id === route.libraryId,
                          );
                          return (
                            library?.requestQualityProfileIds?.length
                              ? library.requestQualityProfileIds
                              : [library?.requestQualityProfileDefaultId]
                          ).includes(profile.id);
                        })
                      : routeOptions.qualityProfiles
                  }
                  tagDefinitions={tagDefinitions}
                  tagsLoading={tagsLoading}
                  idPrefix={ID}
                  onChange={(next) =>
                    setDraft((current) => {
                      const selectedLibrary = routeOptions.libraries.find(
                        (library) => library.id === next.libraryId,
                      );
                      const managesLibrary = hasLibraryPermission(
                        user,
                        next.libraryId,
                        LIBRARY_PERMISSIONS.manageTitles,
                      );
                      const allowedProfiles = selectedLibrary
                        ?.requestQualityProfileIds?.length
                        ? selectedLibrary.requestQualityProfileIds
                        : [selectedLibrary?.requestQualityProfileDefaultId];
                      const normalized =
                        personal && !managesLibrary
                          ? {
                              ...next,
                              rootFolderId: null,
                              qualityProfileId:
                                next.qualityProfileId &&
                                allowedProfiles.includes(next.qualityProfileId)
                                  ? next.qualityProfileId
                                  : (selectedLibrary?.requestQualityProfileDefaultId ??
                                    selectedLibrary
                                      ?.requestQualityProfileIds?.[0] ??
                                    null),
                            }
                          : next;
                      const routes = [
                        ...current.routes.filter(
                          (entry) => entry.kind !== kind,
                        ),
                        normalized,
                      ];
                      const direct = current.kinds.every((selectedKind) =>
                        hasLibraryPermission(
                          user,
                          routes.find((route) => route.kind === selectedKind)
                            ?.libraryId,
                          LIBRARY_PERMISSIONS.manageTitles,
                        ),
                      );
                      return {
                        ...current,
                        routes,
                        mode: personal && !direct ? "REQUEST" : current.mode,
                      };
                    })
                  }
                />
              );
            })}
          </section>
        ) : null}

        <LabeledFieldset label={t("lists.follow.filtersHeading")}>
          <ListFiltersFields
            filters={draft.filters}
            idPrefix={ID}
            onChange={(filters) =>
              setDraft((current) => ({ ...current, filters }))
            }
          />
        </LabeledFieldset>

        <LabeledFieldset label={t("lists.follow.syncHeading")}>
          <div className="grid gap-3 sm:grid-cols-2">
            <label className="space-y-1.5" htmlFor={`${ID}-max-per-sync`}>
              <span className="block text-sm font-medium text-[var(--scry-ink2)]">
                {t("lists.follow.maxPerSync")}
              </span>
              <Input
                id={`${ID}-max-per-sync`}
                {...integerInputProps}
                placeholder={t("lists.follow.maxPerSyncPlaceholder")}
                value={
                  draft.maxPerSync === null ? "" : String(draft.maxPerSync)
                }
                onChange={(event) => {
                  const digits = sanitizeDigits(event.target.value);
                  setDraft((current) => ({
                    ...current,
                    maxPerSync: digits ? Number(digits) : null,
                  }));
                }}
              />
            </label>
            <SingleSelectField
              id={`${ID}-on-leave`}
              label={t("lists.follow.onLeave")}
              value={draft.onLeave}
              options={LIST_ON_LEAVE_OPTIONS.filter(
                (value) =>
                  !personal ||
                  canDirectAdd ||
                  value === "KEEP" ||
                  value === "LOG",
              ).map((value) => ({
                value,
                label: t(listOnLeaveLabelKey(value)),
              }))}
              onValueChange={(value) =>
                setDraft((current) => ({
                  ...current,
                  onLeave: value as ListSubscriptionDraft["onLeave"],
                }))
              }
            />
          </div>
        </LabeledFieldset>

        {source || target.kind === "edit" ? (
          <section className="space-y-3">
            <div className="flex items-center justify-between gap-3">
              <h3 className="text-sm font-medium">
                {t("lists.preview.heading")}
              </h3>
              <Button
                id={`${ID}-preview-button`}
                type="button"
                variant="outline"
                size="sm"
                onClick={() => void runPreview()}
                disabled={previewing || missingParams.length > 0}
              >
                {previewing ? (
                  <LoadingMark className="h-4 w-4" />
                ) : (
                  <Eye className="h-4 w-4" />
                )}
                {t("lists.preview.run")}
              </Button>
            </div>
            {preview && previewDraftKey === draftKey ? (
              <ListPreviewSummary
                preview={preview}
                idPrefix={ID}
                providerType={
                  target.kind === "new"
                    ? target.source.provider
                    : target.subscription.source.provider
                }
              />
            ) : null}
          </section>
        ) : null}

        {problems.length > 0 || missingParams.length > 0 ? (
          <ul
            id={`${ID}-problems`}
            className="space-y-1 text-[12.5px] text-[var(--scry-warning-text)]"
          >
            {missingParams.length > 0 ? (
              <li>{t("lists.follow.problem.params")}</li>
            ) : null}
            {problems.map((key) => (
              <li key={key}>{t(key)}</li>
            ))}
          </ul>
        ) : null}
      </div>

      <DialogFooter className="border-t border-[var(--scry-border3)] p-5 sm:p-6">
        <Button
          id={`${ID}-cancel`}
          type="button"
          variant="outline"
          onClick={onClose}
          disabled={saving}
        >
          {t("label.cancel")}
        </Button>
        <Button
          id={`${ID}-submit`}
          type="button"
          onClick={() => void save()}
          disabled={!canSave}
        >
          {saving ? (
            <LoadingMark className="h-4 w-4" />
          ) : (
            <ListPlus className="h-4 w-4" />
          )}
          {target.kind === "edit" ? t("label.save") : t("lists.follow.submit")}
        </Button>
      </DialogFooter>
    </DialogContent>
  );
}
