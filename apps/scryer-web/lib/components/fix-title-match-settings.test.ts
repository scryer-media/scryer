import assert from "node:assert/strict";
import test from "node:test";
import { fileURLToPath } from "node:url";
import {
  createElement,
  type ComponentType,
  type Context,
  type ReactNode,
} from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { MemoryRouter } from "react-router";
import { Provider, type Client } from "urql";
import { createServer } from "vite";

import type { Translate } from "@/components/root/types";
import type { LibraryRecord, TitleRecord } from "@/lib/types/titles";

const WEB_ROOT = fileURLToPath(new URL("../..", import.meta.url));
const translate: Translate = (key) => key;

type MovieSettingsProps = {
  idPrefix: string;
  title: TitleRecord;
  libraries: LibraryRecord[];
  onUpdateTitleOptions: () => Promise<void>;
  onTitleChanged: () => Promise<void>;
  onOpenFixMatch: () => void;
};

type FixMatchCardProps = {
  facet: string;
  idPrefix: string;
  onOpen: () => void;
};

async function renderWithTranslation(
  modulePath: string,
  exportName: string,
  props: Record<string, unknown>,
  withGraphql = false,
): Promise<string> {
  const server = await createServer({
    root: WEB_ROOT,
    server: { middlewareMode: true },
    appType: "custom",
    logLevel: "silent",
  });

  try {
    const [
      componentModule,
      contextModule,
      globalStatusModule,
      uiSettingsModule,
    ] = await Promise.all([
      server.ssrLoadModule(modulePath),
      server.ssrLoadModule("/lib/context/translate-context.tsx"),
      server.ssrLoadModule("/lib/context/global-status-context.tsx"),
      server.ssrLoadModule("/lib/context/ui-settings-react-context.ts"),
    ]);
    const Component = componentModule[exportName] as ComponentType<
      Record<string, unknown>
    >;
    const TranslateContext =
      contextModule.TranslateContext as Context<Translate | null>;
    const GlobalStatusContext =
      globalStatusModule.GlobalStatusContext as Context<
        ((message: string) => void) | null
      >;
    const UiSettingsContext = uiSettingsModule.UiSettingsContext as Context<{
      uiSettings: { hiddenFacets: string[] };
    } | null>;
    let rendered: ReactNode = createElement(
      GlobalStatusContext.Provider,
      { value: () => {} },
      createElement(
        UiSettingsContext.Provider,
        { value: { uiSettings: { hiddenFacets: [] } } },
        createElement(Component, props),
      ),
    );
    if (withGraphql) {
      rendered = createElement(Provider, { value: {} as Client }, rendered);
    }
    // Views render inside the app router; the tag picker links to settings.
    return renderToStaticMarkup(
      createElement(
        MemoryRouter,
        null,
        createElement(
          TranslateContext.Provider,
          { value: translate },
          rendered,
        ),
      ),
    );
  } finally {
    await server.close();
  }
}

test("movie settings render the movie Fix Match control", async () => {
  const props: MovieSettingsProps = {
    idPrefix: "title-overview-settings",
    title: {
      id: "movie-1",
      name: "Wrong Movie",
      facet: "MOVIE",
      libraryId: "movies",
      monitored: true,
      tags: [],
      externalIds: [],
    },
    libraries: [],
    onUpdateTitleOptions: async () => {},
    onTitleChanged: async () => {},
    onOpenFixMatch: () => {},
  };
  const html = await renderWithTranslation(
    "/components/views/title-settings-panel.tsx",
    "TitleSettingsPanel",
    props,
    true,
  );

  // The settings table footer carries only the compact action, not the card copy.
  assert.match(html, /id="title-overview-settings-fix-match"/);
  assert.match(html, /title\.fixMatchAction/);
  assert.doesNotMatch(html, /title\.fixMatchDescriptionSeries/);
});

/** The opening tag of the element with this id. */
function openingTag(html: string, id: string): string {
  return html.match(new RegExp(`<[a-z]+[^>]* id="${id}"[^>]*>`))?.[0] ?? "";
}

async function renderSearchSettings(
  stored: Pick<TitleRecord, "searchLanguages" | "searchAliases">,
): Promise<string> {
  const props: MovieSettingsProps = {
    idPrefix: "title-overview-settings",
    title: {
      id: "movie-1",
      name: "Example Movie",
      facet: "MOVIE",
      libraryId: "movies",
      monitored: true,
      tags: [],
      externalIds: [],
      ...stored,
    },
    libraries: [],
    onUpdateTitleOptions: async () => {},
    onTitleChanged: async () => {},
    onOpenFixMatch: () => {},
  };
  return renderWithTranslation(
    "/components/views/title-settings-panel.tsx",
    "TitleSettingsPanel",
    props,
    true,
  );
}

test("search languages and aliases stay locked until the title's detail loads", async () => {
  // A catalog row carries neither field.
  const html = await renderSearchSettings({});

  assert.match(
    openingTag(html, "title-overview-settings-search-languages"),
    / aria-disabled="true"/,
  );
  assert.match(
    openingTag(html, "title-overview-settings-search-aliases"),
    / disabled=""/,
  );
  assert.equal(html.match(/label\.loading/g)?.length, 2);
});

test("search languages and aliases open with the stored lists", async () => {
  const html = await renderSearchSettings({
    searchLanguages: null,
    searchAliases: ["First Name", "Second Name"],
  });

  const languages = openingTag(
    html,
    "title-overview-settings-search-languages",
  );
  const aliases = openingTag(html, "title-overview-settings-search-aliases");
  assert.notEqual(languages, "");
  assert.match(languages, / aria-disabled="false"/);
  assert.match(aliases, /value="First Name; Second Name"/);
  assert.doesNotMatch(aliases, / disabled=""/);
  assert.doesNotMatch(html, /label\.loading/);
});

test("shared Fix Match card preserves the series control", async () => {
  const props: FixMatchCardProps = {
    facet: "SERIES",
    idPrefix: "series-overview-settings",
    onOpen: () => {},
  };
  const html = await renderWithTranslation(
    "/components/common/fix-title-match-settings-card.tsx",
    "FixTitleMatchSettingsCard",
    props,
  );

  assert.match(html, /id="series-overview-settings-fix-match"/);
  assert.match(html, /title\.fixMatchDescriptionSeries/);
  assert.doesNotMatch(html, /title\.fixMatchDescriptionMovie/);
});
