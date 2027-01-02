import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { createElement, type ComponentType } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { createServer } from "vite";

const WEB_ROOT = fileURLToPath(new URL("../..", import.meta.url));

// Bitwarden does not treat a field as a one-time code when its attributes or
// the text before it contain one of these words.
const RECOVERY_WORDS = /recovery|backup/i;

const CALLERS = [
  "src/pages/login.tsx",
  "components/containers/settings/api-keys-panel.tsx",
  "components/containers/settings/settings-indexer-clients-container.tsx",
];

test("recovery wording stays out of what a password manager reads for the code field", async () => {
  const server = await createServer({
    root: WEB_ROOT,
    server: { middlewareMode: true },
    appType: "custom",
    logLevel: "silent",
  });

  try {
    const { TotpCodeForm } = (await server.ssrLoadModule(
      "/components/auth/totp-code-form.tsx",
    )) as { TotpCodeForm: ComponentType<Record<string, unknown>> };
    const { default: en } = (await server.ssrLoadModule(
      "/lib/i18n/locales/en.ts",
    )) as { default: Record<string, string> };

    for (const caller of CALLERS) {
      const source = readFileSync(`${WEB_ROOT}/${caller}`, "utf8");
      const usage = source.match(/<TotpCodeForm[\s\S]*?\/>/)?.[0];
      assert.ok(usage, caller);
      assert.match(usage, /\ballowRecoveryCode\b/, caller);
      const text = (prop: string) => {
        const key = usage.match(
          new RegExp(`\\b${prop}=\\{t\\(\\s*"([^"]+)"`),
        )?.[1];
        assert.ok(key && en[key], `${caller} ${prop}`);
        return en[key];
      };
      const description = text("description");

      const markup = renderToStaticMarkup(
        createElement(TotpCodeForm, {
          inputId: usage.match(/\binputId="([^"]+)"/)?.[1],
          code: "",
          title: text("title"),
          description,
          submitLabel: "Verify",
          allowRecoveryCode: true,
          onCodeChange: () => {},
          onSubmit: () => {},
        }),
      );
      const buttonStart = markup.indexOf("<button");
      const upToButton = markup.slice(0, buttonStart);

      assert.match(upToButton, /autoComplete="one-time-code"/i, caller);
      assert.doesNotMatch(upToButton, RECOVERY_WORDS, caller);

      // The description still renders, and the field still refers to it.
      const describedBy = markup.match(/aria-describedby="([^"]+)"/)?.[1];
      assert.ok(describedBy, caller);
      assert.ok(
        markup.indexOf(`id="${describedBy}"`) > buttonStart &&
          markup.indexOf(description) > buttonStart,
        caller,
      );
    }
  } finally {
    await server.close();
  }
});
