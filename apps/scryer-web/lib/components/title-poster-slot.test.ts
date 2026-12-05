import assert from "node:assert/strict";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { createElement, type ComponentType, type Context } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { createServer } from "vite";
import type { Translate } from "@/components/root/types";
import type { PosterCountdown } from "../utils/poster-countdown.ts";

test("a dated title shows the poster a media server is sent", async () => {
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
    // Keys, with the count asked for, so the test reads which line was
    // chosen rather than any wording.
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
    const note = (markup: string) =>
      markup.match(/data-poster-countdown-days="(\d+)"/)?.[1] ?? null;
    const imageSrc = (markup: string) =>
      markup.match(/<img[^>]* src="([^"]*)"/)?.[1] ?? null;

    // A dated title shows the poster a media server is sent: the image
    // route's dated copy, a new one each day. Its words are for screen
    // readers only; the image draws the countdown.
    const today = render(dated(0), "/posters/fixture.avif");
    assert.equal(
      imageSrc(today),
      "/posters/fixture.avif?countdown=2031-01-01.0",
    );
    assert.equal(note(today), "0");
    assert.match(today, /\[media\.posterCountdown\.leavingToday\]/);
    assert.match(today, /class="sr-only"/);

    const later = render(dated(12), "/posters/fixture.avif?v=3");
    assert.equal(
      imageSrc(later),
      "/posters/fixture.avif?v=3&amp;countdown=2031-01-01.12",
    );
    assert.match(later, /\[media\.posterCountdown\.leavingInDays#12\]/);
    assert.match(
      render(dated(1), "/posters/fixture.avif"),
      /\[media\.posterCountdown\.leavingTomorrow\]/,
    );

    // Without art nothing is pushed either; the date is still read out.
    const noArt = render(dated(4), null);
    assert.equal(note(noArt), "4");
    assert.doesNotMatch(noArt, /<img/);

    const undated = render(null, "/posters/fixture.avif");
    assert.equal(note(undated), null);
    assert.equal(imageSrc(undated), "/posters/fixture.avif");
    assert.doesNotMatch(undated, /posterCountdown/);

    // Episode title cards lay the renderer's countdown over the still.
    const layerUrl = slot.countdownLayerUrl as (
      shape: "portrait" | "landscape",
      countdown: PosterCountdown,
      days: number,
      width: number,
      height: number,
    ) => string;
    assert.equal(
      layerUrl("landscape", dated(5), 5, 300, 168.7),
      "/images/countdowns/landscape?due=2031-01-01&days=5&w=300&h=169",
    );
  } finally {
    await server.close();
  }
});
