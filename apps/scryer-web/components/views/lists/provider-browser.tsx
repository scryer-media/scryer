import * as React from "react";
import { Link2 } from "lucide-react";

import { Badge } from "@/components/ui/badge";
import type { ItemMenuRequest } from "@/components/ui/item-menu";
import { useTranslate } from "@/lib/context/translate-context";
import type {
  ListAuthBadge,
  ListPreview,
  ListProviderItem,
  ListProviderManifest,
  ListProviderSettingChange,
  ListProviderSettings,
  ListSourceDraft,
  ListSubscription,
} from "@/lib/types/lists";
import { isListSourceFollowed, publicProviders } from "@/lib/utils/lists";

import { AddByUrlCard } from "./add-by-url-card";
import { CatalogListTable } from "./catalog-list-table";
import { ProviderSettingsCard } from "./provider-settings-card";
import { ProviderRail, ProviderRailEntry } from "./provider-rail";
import { ProviderTile } from "./provider-tile";

/** What a group of lists needs before it can be followed; nothing is said when it needs nothing. */
const AUTH_BADGE_KEY: Partial<Record<ListAuthBadge, string>> = {
  MEMBER_ACCOUNT: "lists.catalog.auth.memberAccount",
  SERVER_API_KEY: "lists.catalog.auth.serverKey",
};

/** The rail entry for lists that come from an address the reader supplies. */
const CUSTOM = "__custom__";
/** The provider whose lists are feeds at any address; it has no rail entry of its own. */
const CUSTOM_PROVIDER_TYPE = "custom";

type ProviderBrowserProps = {
  providers: ListProviderManifest[];
  /** The followed public lists, so a list already followed is not offered again. */
  subscriptions: ListSubscription[];
  onFollow: (manifest: ListProviderManifest, item: ListProviderItem) => void;
  onPreviewUrl: (url: string) => Promise<ListPreview | null>;
  onFollowUrl: (url: string, preview: ListPreview) => void;
  /** Reads a list as it stands, for the preview in its row. */
  onPreviewSource: (source: ListSourceDraft) => Promise<ListPreview | null>;
  /** Stored server-wide settings, with non-secret values; null until loaded. */
  providerSettings?: ListProviderSettings[] | null;
  onSaveProviderSettings?: (
    provider: string,
    changes: ListProviderSettingChange[],
  ) => Promise<boolean>;
  /** Opens the screen's one item menu; omitted = lists have no menu. */
  onOpenItemMenu?: (request: ItemMenuRequest) => void;
};

/**
 * The catalog of public lists: a provider rail and that provider's followable
 * lists, plus a custom entry that follows a list by its address and holds the
 * custom provider's lists.
 */
export function ProviderBrowser({
  providers,
  subscriptions,
  onFollow,
  onPreviewUrl,
  onFollowUrl,
  onPreviewSource,
  providerSettings,
  onSaveProviderSettings,
  onOpenItemMenu,
}: ProviderBrowserProps) {
  const t = useTranslate();
  const catalog = React.useMemo(() => publicProviders(providers), [providers]);
  const [selectedType, setSelectedType] = React.useState<string | null>(null);
  const rail = catalog.filter(
    (provider) => provider.providerType !== CUSTOM_PROVIDER_TYPE,
  );
  const selected =
    selectedType === CUSTOM
      ? null
      : (rail.find((provider) => provider.providerType === selectedType) ??
        rail[0] ??
        null);
  // The provider whose lists the pane offers: the custom entry offers the custom provider's.
  const shown =
    selected ??
    catalog.find(
      (provider) => provider.providerType === CUSTOM_PROVIDER_TYPE,
    ) ??
    null;
  const settingFields = shown
    ? (providerSettings?.find(
        (entry) => entry.providerType === shown.providerType,
      )?.fields ?? shown.configFields)
    : [];

  return (
    <div
      id="lists-catalog"
      className="grid grid-cols-1 gap-4 md:grid-cols-[220px_minmax(0,1fr)]"
    >
      {catalog.length === 0 ? (
        <p
          id="lists-catalog-empty"
          className="text-[13px] text-[var(--scry-muted)] md:col-span-2"
        >
          {t("lists.catalog.empty")}
        </p>
      ) : null}
      <ProviderRail label={t("lists.catalog.providers")}>
        {rail.map((provider) => (
          <ProviderRailEntry
            key={provider.providerType}
            id={`lists-catalog-provider-${provider.providerType}`}
            active={provider.providerType === selected?.providerType}
            onSelect={() => setSelectedType(provider.providerType)}
            icon={<ProviderTile provider={provider} size="sm" />}
            name={provider.name}
          />
        ))}
        <ProviderRailEntry
          id="lists-catalog-custom"
          active={!selected}
          onSelect={() => setSelectedType(CUSTOM)}
          icon={
            <span
              aria-hidden="true"
              className="inline-flex h-8 w-8 flex-none items-center justify-center text-[var(--scry-ink2)]"
            >
              <Link2 className="h-5 w-5" />
            </span>
          }
          name={t("label.custom")}
        />
      </ProviderRail>

      <div className="min-w-0 space-y-4">
        {/* The rail already says which provider is open, so the pane starts with its lists. */}
        {selected ? null : (
          <AddByUrlCard
            providers={providers}
            onPreviewUrl={onPreviewUrl}
            onRecognized={onFollowUrl}
          />
        )}
        {shown && onSaveProviderSettings && settingFields.length > 0 ? (
          <ProviderSettingsCard
            key={shown.providerType}
            providerType={shown.providerType}
            fields={settingFields}
            onSave={onSaveProviderSettings}
          />
        ) : null}
        {shown?.groups.map((group) => {
          const authBadgeKey = AUTH_BADGE_KEY[group.authBadge];
          return (
            // The group's name is not shown; it names the group to a screen reader.
            <section
              key={group.label}
              aria-label={group.label}
              className="space-y-2"
            >
              {authBadgeKey ? (
                <Badge tone="outline" className="text-[10.5px]">
                  {t(authBadgeKey)}
                </Badge>
              ) : null}
              <CatalogListTable
                // Previews are kept per row key; a new provider or group starts
                // with none, even when its row keys repeat.
                key={`lists-catalog-${shown.providerType}-${group.items[0]?.id ?? "group"}`}
                id={`lists-catalog-${shown.providerType}-${group.items[0]?.id ?? "group"}`}
                providerType={shown.providerType}
                onOpenItemMenu={onOpenItemMenu}
                rows={group.items.map((item) => ({
                  key: item.id,
                  name: item.name,
                  description: item.description,
                  kinds: item.kinds,
                  intervalSeconds: item.defaultIntervalSeconds,
                  // Only a list that takes no value is one fixed source; the rest
                  // can be followed again with a different value.
                  followed:
                    item.params.length === 0 &&
                    isListSourceFollowed(subscriptions, {
                      provider: shown.providerType,
                      sourceType: item.sourceType,
                      params: [],
                    }),
                  followId: `lists-catalog-follow-${shown.providerType}-${item.id}`,
                  onFollow: () => onFollow(shown, item),
                  // A list that needs a value has nothing to read until it is given one.
                  onPreview: item.params.some((param) => param.required)
                    ? undefined
                    : () =>
                        onPreviewSource({
                          provider: shown.providerType,
                          sourceType: item.sourceType,
                          params: [],
                          url: null,
                        }),
                }))}
              />
            </section>
          );
        })}
      </div>
    </div>
  );
}
