import assert from "node:assert/strict";
import test from "node:test";
import { fileURLToPath } from "node:url";
import type React from "react";
import { createElement, type ComponentType } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { Provider, type Client } from "urql";
import { createServer } from "vite";

const WEB_ROOT = fileURLToPath(new URL("../..", import.meta.url));

const member = {
  templateId: "rule",
  ruleSetId: "rule-set",
  removed: false,
  enabled: true,
  priority: 0,
  name: "Managed rule",
  description: "",
  appliedFacets: [],
  facetScope: [],
};

function pack(
  customizable?: boolean | null,
  members: Record<string, unknown>[] = [member],
) {
  return {
    packId: "pack",
    name: "Pack",
    version: "1.0.0",
    digest: "digest",
    revision: 1,
    availableVersion: null,
    autoUpdate: false,
    autoUpdateAvailable: false,
    lastError: null,
    lastUpdated: null,
    customizable,
    members,
  };
}

test("non-customizable packs hide Copy as custom while omitted metadata preserves it", async () => {
  const server = await createServer({
    root: WEB_ROOT,
    server: { middlewareMode: true },
    appType: "custom",
    logLevel: "silent",
  });
  try {
    const [
      module,
      uiSettingsModule,
      uiSettingsContextModule,
      translateModule,
      i18nModule,
    ] = await Promise.all([
      server.ssrLoadModule(
        "/components/views/settings/tracked-rule-packs-section.tsx",
      ),
      server.ssrLoadModule("/lib/context/ui-settings-context.tsx"),
      server.ssrLoadModule("/lib/context/ui-settings-react-context.ts"),
      server.ssrLoadModule("/lib/context/translate-context.tsx"),
      server.ssrLoadModule("/lib/i18n/index.ts"),
    ]);
    const Component = module.TrackedRulePacksSection as ComponentType<
      Record<string, unknown>
    >;
    const UiSettingsContext =
      uiSettingsContextModule.UiSettingsContext as React.Context<unknown>;
    const TranslateContext =
      translateModule.TranslateContext as React.Context<unknown>;
    let language = "eng";
    const translate = (key: string) => i18nModule.t(key, language);
    const uiSettingsValue = {
      uiSettings: uiSettingsModule.DEFAULT_UI_SETTINGS,
      uiSettingsLoading: false,
      uiSettingsLoaded: true,
      uiSettingsLoadError: null,
      setUiSettings: () => {},
      refreshUiSettings: async () => {},
    };
    const props = {
      packs: [pack(false)],
      canManage: true,
      mutatingPackId: null,
      mutatingRuleSetId: null,
      onPreviewUpdate: async () => null,
      onApplyUpdate: async () => {},
      onSetAutoUpdate: async () => true,
      onUninstall: async () => {},
      onToggleMember: async () => true,
      onCopyMember: () => {},
      onSetFacetScopes: async () => true,
      defaultExpandedPackIds: ["pack"],
    };
    const render = () =>
      renderToStaticMarkup(
        createElement(
          UiSettingsContext.Provider,
          { value: uiSettingsValue },
          // The section reads the tag registry for packs whose members take
          // a tag filter; none here do, so the client is never called.
          createElement(
            Provider,
            { value: {} as Client },
            createElement(
              TranslateContext.Provider,
              { value: translate },
              createElement(Component, props),
            ),
          ),
        ),
      );

    assert.match(render(), /Managed by the pack author/);
    assert.doesNotMatch(render(), /settings-tracked-rule-pack-copy-rule/);

    props.packs = [pack(undefined)];
    assert.match(render(), /settings-tracked-rule-pack-copy-rule/);

    const chips = (html: string) =>
      [
        ...html.matchAll(
          /<button[^>]*aria-checked="(true|false)"[^>]*id="settings-tracked-rule-pack-(facet-[^"]*|all-facets-[^"]*)"/g,
        ),
      ].map(([, checked, id]) => `${id}:${checked}`);
    props.packs = [
      pack(undefined, [{ ...member, facetScope: ["MOVIE", "SERIES"] }]),
    ];
    assert.deepEqual(chips(render()), [
      "facet-rule-movie:true",
      "facet-rule-series:true",
      "facet-rule-anime:false",
    ]);
    assert.match(render(), /role="group" aria-label="Media types for/);

    // A hidden facet is offered only while a saved scope names it.
    uiSettingsValue.uiSettings = {
      ...uiSettingsValue.uiSettings,
      hiddenFacets: ["ANIME"],
    };
    props.packs = [pack(undefined)];
    assert.deepEqual(chips(render()), [
      "facet-rule-movie:true",
      "facet-rule-series:true",
    ]);
    props.packs = [pack(undefined, [{ ...member, facetScope: ["ANIME"] }])];
    assert.deepEqual(chips(render()), [
      "facet-rule-movie:false",
      "facet-rule-series:false",
      "facet-rule-anime:true",
    ]);
    uiSettingsValue.uiSettings = uiSettingsModule.DEFAULT_UI_SETTINGS;

    // Rules that declare one facet show it and offer nothing to narrow.
    props.packs = [pack(undefined, [{ ...member, appliedFacets: ["anime"] }])];
    assert.deepEqual(chips(render()), []);
    assert.doesNotMatch(render(), /This rule applies to nothing/);
    props.packs = [
      pack(undefined, [
        { ...member, appliedFacets: ["anime"], facetScope: ["MOVIE"] },
      ]),
    ];
    assert.match(render(), /This rule applies to nothing/);

    props.packs = [
      pack(undefined, [
        member,
        { ...member, templateId: "other", facetScope: ["MOVIE"] },
      ]),
    ];
    assert.match(render(), /Apply the whole pack to/);
    props.canManage = false;
    assert.deepEqual(chips(render()), []);
    assert.doesNotMatch(render(), /Apply the whole pack to/);
    props.canManage = true;

    await i18nModule.loadLocaleDictionary("rus");
    language = "rus";
    props.packs = [pack(false)];
    assert.doesNotMatch(render(), /Managed by the pack author/);
    assert.doesNotMatch(render(), /settings-tracked-rule-pack-copy-rule/);
  } finally {
    await server.close();
  }
});
