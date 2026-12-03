import assert from "node:assert/strict";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { createElement, type ComponentType, type Context } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { createServer } from "vite";
import type { Translate } from "@/components/root/types";
import type { PosterCountdown } from "../utils/poster-countdown.ts";

test("title posters carry the countdown band only for a title with a deletion date", async () => {
  const root = fileURLToPath(new URL("../..", import.meta.url));
  const server = await createServer({
    configFile: false,
    root,
    server: { middlewareMode: true },
    appType: "custom",
    optimizeDeps: { noDiscovery: true, include: [] },
    logLevel: "silent",
    resolve: { alias: { "@": root } },
  });
  try {
    const slot = await server.ssrLoadModule(
      "/components/title-poster-slot.tsx",
    );
    const translation = await server.ssrLoadModule(
      "/lib/context/translate-context.tsx",
    );
    const Slot = slot.TitlePosterSlot as ComponentType<{
      src?: string | null;
      alt?: string;
      emptyLabel: string;
      countdown?: PosterCountdown | null;
    }>;
    const TranslateContext =
      translation.TranslateContext as Context<Translate | null>;
    // Keys, with the count the band asked for, so the test reads which line
    // was chosen rather than any wording.
    const translate: Translate = (key, values) =>
      values?.count == null ? `[${key}]` : `[${key}#${values.count}]`;
    // A midnight far ahead keeps the count where the server left it.
    const rolloverAt = new Date(
      Date.now() + 365 * 24 * 3600 * 1000,
    ).toISOString();
    const render = (countdown: PosterCountdown | null, src: string | null) =>
      renderToStaticMarkup(
        createElement(
          TranslateContext.Provider,
          { value: translate },
          createElement(Slot, {
            src,
            alt: "Fixture Title",
            emptyLabel: "none",
            countdown,
          }),
        ),
      );
    const dated = (daysLeft: number) => ({
      dueDate: "2031-01-01",
      daysLeft,
      rolloverAt,
    });
    const band = (markup: string) =>
      markup.match(/data-poster-countdown-days="(\d+)"/)?.[1] ?? null;

    const today = render(dated(0), "/posters/fixture.avif");
    assert.equal(band(today), "0");
    assert.match(today, /\[media\.posterCountdown\.label\]/);
    assert.match(today, /\[media\.posterCountdown\.today\]/);
    assert.match(today, /<img/);

    const tomorrow = render(dated(1), "/posters/fixture.avif");
    assert.equal(band(tomorrow), "1");
    assert.match(tomorrow, /\[media\.posterCountdown\.tomorrow\]/);

    const later = render(dated(12), "/posters/fixture.avif");
    assert.equal(band(later), "12");
    assert.match(later, /\[media\.posterCountdown\.inDays#12\]/);

    // A title without art still shows when it leaves.
    assert.equal(band(render(dated(4), null)), "4");

    const undated = render(null, "/posters/fixture.avif");
    assert.equal(band(undated), null);
    assert.doesNotMatch(undated, /posterCountdown/);
    assert.match(undated, /<img/);

    // Episode title cards read as one line, with no label above it.
    const Band = slot.PosterCountdownBand as ComponentType<{
      countdown: PosterCountdown;
      shape?: "portrait" | "landscape";
    }>;
    const card = (daysLeft: number) =>
      renderToStaticMarkup(
        createElement(
          TranslateContext.Provider,
          { value: translate },
          createElement(Band, {
            countdown: dated(daysLeft),
            shape: "landscape",
          }),
        ),
      );
    const cardToday = card(0);
    assert.match(cardToday, /\[media\.posterCountdown\.leavingToday\]/);
    assert.doesNotMatch(cardToday, /posterCountdown\.label/);
    assert.match(card(1), /\[media\.posterCountdown\.leavingTomorrow\]/);
    assert.match(card(5), /\[media\.posterCountdown\.leavingInDays#5\]/);
  } finally {
    await server.close();
  }
});
