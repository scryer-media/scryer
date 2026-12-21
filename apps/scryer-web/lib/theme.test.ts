import assert from "node:assert/strict";
import test from "node:test";
import { runInNewContext } from "node:vm";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { ThemeProvider } from "next-themes";
import {
  fromUiThemeValue,
  getNextTheme,
  isDarkTheme,
  SELECTABLE_THEMES,
  toUiThemeValue,
} from "./theme.ts";

test("active themes retain light, dark, and system behavior", () => {
  assert.deepEqual(SELECTABLE_THEMES, ["light", "dark"]);
  for (const theme of ["light", "dark", "system"] as const) {
    assert.equal(fromUiThemeValue(toUiThemeValue(theme)), theme);
  }
  assert.equal(getNextTheme("light"), "dark");
  assert.equal(getNextTheme("dark"), "system");
  assert.equal(getNextTheme("system"), "light");
  assert.equal(isDarkTheme("light"), false);
  assert.equal(isDarkTheme("dark"), true);
});

test("provider bootstrap applies the stored theme and follows the system", () => {
  const markup = renderToStaticMarkup(
    createElement(ThemeProvider, {
      attribute: "class",
      defaultTheme: "dark",
      enableSystem: true,
      themes: [...SELECTABLE_THEMES],
    }),
  );
  const script = markup.match(/<script[^>]*>([\s\S]*?)<\/script>/)?.[1];
  assert.ok(script, "provider must render its initial theme script");
  for (const [stored, systemDark, expected] of [
    ["light", true, "light"],
    ["dark", false, "dark"],
    ["system", true, "dark"],
    ["system", false, "light"],
    [null, false, "dark"],
  ] as const) {
    const classes = new Set(["light"]);
    runInNewContext(script, {
      localStorage: {
        getItem: () => stored,
        setItem: () => {
          throw new Error("read-only storage");
        },
      },
      window: { matchMedia: () => ({ matches: systemDark }) },
      document: {
        documentElement: {
          classList: {
            remove: (...names: string[]) =>
              names.forEach((name) => classes.delete(name)),
            add: (name: string) => classes.add(name),
          },
          style: {},
        },
      },
    });
    assert.deepEqual([...classes], [expected]);
  }
});
