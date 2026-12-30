import * as React from "react";
import { Star } from "lucide-react";
import { toast } from "@/components/ui/sonner";
import { useClient } from "urql";

import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { Input } from "@/components/ui/input";
import { useItemMenu, type ItemMenuEntry } from "@/components/ui/item-menu";
import { joinMenuGroups } from "@/components/views/series-overview/series-item-menu";
import {
  RECORD_MENU_CLASS,
  recordMenuItem,
  useRecordMenuGesture,
  focusWentToItemMenu,
} from "@/components/views/settings/record-menu";
import { useSearchContext } from "@/lib/context/search-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  uiSettingsInputFromSettings,
  useUiSettings,
} from "@/lib/context/ui-settings-context";
import { useFacets } from "@/lib/facets/use-facets";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import {
  SAVED_FILTER_SCOPES,
  deleteSavedFilter,
  isSavedFilterDefaultFor,
  savedFilterFilesScopeForFacet,
  savedFilterScopeForFacet,
  savedFilterScopeLabelKey,
  setDefaultSavedFilter,
  updateSavedFilter,
  useAllSavedFilters,
} from "@/lib/hooks/use-saved-filters";
import type { SavedFilterRecord, SavedFilterScope } from "@/lib/types/settings";
import { cn } from "@/lib/utils";
import { profileSavedFilterId } from "@/lib/utils/dom-ids";
import { savedFilterConditionCount } from "@/lib/utils/saved-filter-conditions";
import { PANEL_CLASS, PANEL_INSET_CLASS } from "@/lib/utils/panel-styles";
import { focusesFieldOnOpen } from "@/lib/utils/open-focus";

/** Longest name the server accepts for a saved filter. */
const MAX_SAVED_FILTER_NAME_CHARS = 120;

const CARD_CLASS = `${PANEL_CLASS} space-y-4 p-5`;

const savedFilterId = (item: SavedFilterRecord) => item.id;

/** Settings > Profile card that lists and manages the user's saved filters. */
const SECTION_ID = "settings-profile-saved-filters";

export function SavedFiltersProfileCard() {
  const t = useTranslate();
  const client = useClient();
  const { facets } = useFacets();
  const { catalogConfigLoaded, librariesByFacet, requestableLibrariesByFacet } =
    useSearchContext();
  const { uiSettings, uiSettingsLoaded, setUiSettings, saveUiSettings } =
    useUiSettings();
  // Discover filters are listed unless the user can discover nothing: no
  // visible facet has a library they manage or can request into.
  const discoverable =
    !catalogConfigLoaded ||
    facets.some(
      (facet) =>
        (librariesByFacet[facet.id] ?? []).length > 0 ||
        (requestableLibrariesByFacet[facet.id] ?? []).length > 0,
    );
  // The pages a filter can be made the default of: those the user sees.
  const pages = React.useMemo<SavedFilterScope[]>(
    () => [
      ...facets.map((facet) => savedFilterScopeForFacet(facet.id)),
      ...(discoverable ? (["DISCOVER"] as const) : []),
      "WANTED",
      "CALENDAR",
      "HISTORY",
      ...facets.map((facet) => savedFilterFilesScopeForFacet(facet.id)),
    ],
    [discoverable, facets],
  );
  const snapshot = useAllSavedFilters();
  // Filters grouped by the page they were saved on, in the pages' order.
  const groups = React.useMemo(
    () =>
      SAVED_FILTER_SCOPES.map((scope) => ({
        scope,
        items: snapshot.items.filter((item) => item.scope === scope),
      })).filter((group) => group.items.length > 0),
    [snapshot.items],
  );
  const [renaming, setRenaming] = React.useState<string | null>(null);
  // The filter whose rename is still open. Enter, Escape and the blur that
  // follows each close it, and only the first of them counts.
  const openRename = React.useRef<string | null>(null);
  const [draft, setDraft] = React.useState("");
  const [confirmingDelete, setConfirmingDelete] = React.useState<string | null>(
    null,
  );
  const [busyId, setBusyId] = React.useState<string | null>(null);
  const [savingRestore, setSavingRestore] = React.useState(false);

  const fail = (error: unknown, fallbackKey: string) =>
    toast.error(userFacingGraphQlErrorMessage(error, t(fallbackKey), t));

  const changeRestore = async (restoreLastCatalogFilters: boolean) => {
    if (!uiSettingsLoaded || savingRestore) return;
    const previous = uiSettings;
    setSavingRestore(true);
    setUiSettings({ ...uiSettings, restoreLastCatalogFilters });
    try {
      const result = await saveUiSettings((latest) => ({
        ...uiSettingsInputFromSettings(latest),
        restoreLastCatalogFilters,
      }));
      if (result.error || !result.data?.setMyUiSettings) {
        setUiSettings(previous);
        fail(result.error, "savedFilters.restoreFailed");
      }
    } catch (error) {
      setUiSettings(previous);
      fail(error, "savedFilters.restoreFailed");
    } finally {
      setSavingRestore(false);
    }
  };

  const startRename = (item: SavedFilterRecord) => {
    openRename.current = item.id;
    setDraft(item.name);
    setRenaming(item.id);
  };

  const cancelRename = () => {
    openRename.current = null;
    setRenaming(null);
  };

  const commitRename = async (item: SavedFilterRecord) => {
    if (openRename.current !== item.id) return;
    openRename.current = null;
    const trimmed = draft.trim();
    setRenaming(null);
    if (!trimmed || trimmed === item.name) return;
    setBusyId(item.id);
    const result = await updateSavedFilter(client, {
      id: item.id,
      name: trimmed,
    });
    setBusyId(null);
    if (!result.ok && !result.superseded) {
      fail(result.error, "savedFilters.saveFailed");
    }
  };

  const toggleDefault = async (
    item: SavedFilterRecord,
    scope: SavedFilterScope,
  ) => {
    setBusyId(item.id);
    const result = await setDefaultSavedFilter(
      client,
      scope,
      isSavedFilterDefaultFor(item, scope) ? null : item.id,
    );
    setBusyId(null);
    if (!result.ok && !result.superseded) {
      fail(result.error, "savedFilters.defaultFailed");
    }
  };

  const remove = async (item: SavedFilterRecord) => {
    setConfirmingDelete(null);
    setBusyId(item.id);
    const result = await deleteSavedFilter(client, item);
    setBusyId(null);
    if (!result.ok && !result.superseded) {
      fail(result.error, "savedFilters.deleteFailed");
    }
  };

  // A page the user no longer sees stays listed while the filter is its
  // default, so that default can be cleared.
  const defaultPagesOf = (item: SavedFilterRecord) => [
    ...pages,
    ...item.defaultFor.filter((scope) => !pages.includes(scope)),
  ];

  const itemMenu = useItemMenu();
  const menuGesture = useRecordMenuGesture({
    menu: itemMenu,
    records: snapshot.items,
    recordId: savedFilterId,
    contents: (item) => {
      const disabled = busyId === item.id;
      const actions: ItemMenuEntry[] = [
        {
          kind: "group",
          id: "default-for",
          label: t("savedFilters.defaultFor"),
          disabled,
          entries: defaultPagesOf(item).map((scope) => ({
            kind: "action",
            id: scope,
            label: t(savedFilterScopeLabelKey(scope)),
            icon: isSavedFilterDefaultFor(item, scope) ? Star : undefined,
            onSelect: () => void toggleDefault(item, scope),
          })),
        },
        {
          kind: "action",
          id: "rename",
          label: t("savedFilters.rename"),
          disabled,
          onSelect: () => startRename(item),
        },
      ];
      const confirming = confirmingDelete === item.id;
      if (confirming) {
        actions.push({
          kind: "action",
          id: "delete-cancel",
          label: t("label.cancel"),
          onSelect: () => setConfirmingDelete(null),
        });
      }
      return {
        name: item.name,
        entries: joinMenuGroups([
          actions,
          [
            {
              kind: "action",
              id: confirming ? "delete-confirm" : "delete",
              label: t(
                confirming ? "savedFilters.confirmDelete" : "label.delete",
              ),
              tone: "danger",
              disabled,
              onSelect: () =>
                confirming ? void remove(item) : setConfirmingDelete(item.id),
            },
          ],
        ]),
      };
    },
  });

  // A link to this card opens the profile page at it.
  const section = React.useRef<HTMLElement>(null);
  React.useEffect(() => {
    if (window.location.hash !== `#${SECTION_ID}`) return;
    section.current?.scrollIntoView({ block: "start" });
  }, []);

  return (
    <section
      ref={section}
      id={SECTION_ID}
      className={CARD_CLASS}
      {...menuGesture}
    >
      <div className="space-y-1">
        <h3 className="text-[15px] font-semibold text-[var(--scry-ink2)]">
          {t("savedFilters.title")}
        </h3>
        <p className="text-sm text-[var(--scry-muted3)]">
          {t("savedFilters.description")}
        </p>
      </div>
      <label className="flex items-start gap-2.5 text-sm text-[var(--scry-body)]">
        <Checkbox
          id="settings-profile-saved-filters-restore-last"
          checked={uiSettings.restoreLastCatalogFilters}
          disabled={!uiSettingsLoaded || savingRestore}
          onCheckedChange={(value) => void changeRestore(value === true)}
        />
        <span>{t("savedFilters.restoreLast")}</span>
      </label>
      {snapshot.status === "error" ? (
        <p role="alert" className="text-sm text-[var(--scry-danger-text)]">
          {t("savedFilters.loadFailed")}
        </p>
      ) : null}
      {groups.map((group) => {
        return (
          <div key={group.scope} className="space-y-2">
            <div className="text-xs font-bold uppercase tracking-[0.05em] text-[var(--scry-muted2)]">
              {t("savedFilters.savedOn", {
                page: t(savedFilterScopeLabelKey(group.scope)),
              })}
            </div>
            {group.items.map((item) => {
              const count = savedFilterConditionCount(
                item.conditions,
                item.scope,
              );
              const busy = busyId === item.id;
              return (
                <div
                  key={item.id}
                  id={profileSavedFilterId(item.id)}
                  {...recordMenuItem(item.id)}
                  className={cn(
                    PANEL_INSET_CLASS,
                    "flex flex-col gap-3 p-4 md:flex-row md:items-center md:justify-between",
                    RECORD_MENU_CLASS,
                  )}
                >
                  <div className="min-w-0 space-y-1">
                    {renaming === item.id ? (
                      <Input
                        id={profileSavedFilterId(item.id, "name")}
                        autoFocus={focusesFieldOnOpen()}
                        value={draft}
                        maxLength={MAX_SAVED_FILTER_NAME_CHARS}
                        aria-label={t("savedFilters.renameAria")}
                        className="max-w-xs"
                        onChange={(event) => setDraft(event.target.value)}
                        onBlur={(event) => {
                          if (focusWentToItemMenu(event.relatedTarget)) {
                            const input = event.currentTarget;
                            window.requestAnimationFrame(() => input.focus());
                            return;
                          }
                          void commitRename(item);
                        }}
                        onKeyDown={(event) => {
                          if (event.key === "Enter") void commitRename(item);
                          if (event.key === "Escape") cancelRename();
                        }}
                      />
                    ) : (
                      <div className="flex flex-wrap items-center gap-2 font-medium text-[var(--scry-ink2)]">
                        <span className="break-words">{item.name}</span>
                      </div>
                    )}
                    <div className="text-sm text-[var(--scry-muted3)]">
                      {count === null
                        ? t("savedFilters.unreadable")
                        : count > 0
                          ? t("savedFilters.conditionCount", { count })
                          : t("savedFilters.noConditions")}
                      {item.view ? ` · ${t("savedFilters.keepsView")}` : ""}
                    </div>
                    <div
                      role="group"
                      aria-label={t("savedFilters.defaultFor")}
                      className="flex flex-wrap items-center gap-1.5 pt-1"
                    >
                      <span className="text-xs text-[var(--scry-muted3)]">
                        {t("savedFilters.defaultFor")}
                      </span>
                      {defaultPagesOf(item).map((scope) => {
                        const on = isSavedFilterDefaultFor(item, scope);
                        return (
                          <button
                            key={scope}
                            id={profileSavedFilterId(item.id, "default", scope)}
                            type="button"
                            aria-pressed={on}
                            disabled={busy}
                            onClick={() => void toggleDefault(item, scope)}
                            className={cn(
                              "touch-target inline-flex items-center gap-1 rounded-md border px-1.5 py-0.5 text-[11px] font-semibold transition disabled:opacity-50",
                              on
                                ? "border-[rgba(var(--scry-accent-rgb),0.48)] bg-[rgba(var(--scry-accent-rgb),0.2)] text-[var(--scry-accent-text)]"
                                : "border-[var(--scry-border2)] text-[var(--scry-text2)] hover:border-[rgba(var(--scry-accent-rgb),0.34)]",
                            )}
                          >
                            {on ? (
                              <Star
                                className="h-3 w-3 fill-current"
                                aria-hidden="true"
                              />
                            ) : null}
                            {t(savedFilterScopeLabelKey(scope))}
                          </button>
                        );
                      })}
                    </div>
                  </div>
                  <div className="flex shrink-0 flex-wrap gap-2">
                    <Button
                      id={profileSavedFilterId(item.id, "rename")}
                      type="button"
                      variant="outline"
                      size="sm"
                      disabled={busy}
                      onClick={() => startRename(item)}
                    >
                      {t("savedFilters.rename")}
                    </Button>
                    {confirmingDelete === item.id ? (
                      <>
                        <Button
                          id={profileSavedFilterId(item.id, "delete-confirm")}
                          type="button"
                          variant="destructive"
                          size="sm"
                          disabled={busy}
                          onClick={() => void remove(item)}
                        >
                          {t("savedFilters.confirmDelete")}
                        </Button>
                        <Button
                          id={profileSavedFilterId(item.id, "delete-cancel")}
                          type="button"
                          variant="outline"
                          size="sm"
                          onClick={() => setConfirmingDelete(null)}
                        >
                          {t("label.cancel")}
                        </Button>
                      </>
                    ) : (
                      <Button
                        id={profileSavedFilterId(item.id, "delete")}
                        type="button"
                        variant="destructive"
                        size="sm"
                        disabled={busy}
                        onClick={() => setConfirmingDelete(item.id)}
                      >
                        {t("label.delete")}
                      </Button>
                    )}
                  </div>
                </div>
              );
            })}
          </div>
        );
      })}
      {snapshot.items.length === 0 && snapshot.status === "loaded" ? (
        <p className="text-sm text-[var(--scry-muted3)]">
          {t("savedFilters.empty")}
        </p>
      ) : null}
      {itemMenu.element}
    </section>
  );
}
