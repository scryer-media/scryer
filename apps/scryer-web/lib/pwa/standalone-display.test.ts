import assert from "node:assert/strict";
import test from "node:test";

import { isStandaloneDisplay } from "./standalone-display.ts";

function windowWith(displayMode: string, standalone?: boolean) {
  return {
    matchMedia: (query: string) =>
      ({
        matches: query === `(display-mode: ${displayMode})`,
      }) as MediaQueryList,
    navigator: { standalone },
  };
}

test("an installed app is recognised by its display mode or the iOS flag", () => {
  assert.equal(isStandaloneDisplay(windowWith("standalone")), true);
  assert.equal(isStandaloneDisplay(windowWith("browser", true)), true);
});

test("a browser tab is not an installed app", () => {
  assert.equal(isStandaloneDisplay(windowWith("browser")), false);
  assert.equal(isStandaloneDisplay(windowWith("browser", false)), false);
});
