import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { crc32, inflateSync } from "node:zlib";

import {
  decodeRgbaPng,
  drawStartupImage,
  parseHexColor,
  STARTUP_IMAGES,
} from "./startup-images.ts";

const icon = decodeRgbaPng(
  readFileSync(new URL("../../public/scryer-icon-512.png", import.meta.url)),
);

test("each screen and orientation has one image of its exact size", () => {
  const media = STARTUP_IMAGES.map((image) => image.media);
  const files = STARTUP_IMAGES.map((image) => image.fileName);
  assert.equal(new Set(media).size, media.length);
  assert.equal(new Set(files).size, files.length);

  const phone = STARTUP_IMAGES.find((image) =>
    image.media.startsWith("(device-width: 393px)"),
  );
  assert.equal(phone?.fileName, "startup/1179x2556.png");
  const tablet = STARTUP_IMAGES.filter((image) =>
    image.media.startsWith("(device-width: 820px)"),
  );
  assert.deepEqual(
    tablet.map((image) => [image.width, image.height]),
    [
      [1640, 2360],
      [2360, 1640],
    ],
  );
});

test("a drawn image is a sound PNG of the asked size on the given color", () => {
  const image = STARTUP_IMAGES[0];
  const png = drawStartupImage(image, icon, [7, 11, 24]);
  assert.equal(png.readUInt32BE(16), image.width);
  assert.equal(png.readUInt32BE(20), image.height);

  let rows = 0;
  let palette: Uint8Array = new Uint8Array(0);
  let pixels: Uint8Array = new Uint8Array(0);
  for (let at = 8; at < png.length;) {
    const length = png.readUInt32BE(at);
    const end = at + 8 + length;
    assert.equal(png.readUInt32BE(end), crc32(png.subarray(at + 4, end)));
    const type = png.toString("latin1", at + 4, at + 8);
    if (type === "PLTE") {
      palette = png.subarray(at + 8, end);
    }
    if (type === "IDAT") {
      pixels = inflateSync(png.subarray(at + 8, end));
      rows = pixels.length / (image.width + 1);
    }
    at = end + 4;
  }
  assert.equal(rows, image.height);
  // A palette image: the corner pixel is entry 0, which is the color itself.
  assert.equal(png[25], 3);
  assert.ok(palette.length > 3 && palette.length <= 256 * 3);
  assert.equal(pixels[1], 0);
  assert.deepEqual([...palette.subarray(0, 3)], [7, 11, 24]);
});

test("the icon keeps its colors closely when reduced to a palette", () => {
  const image = STARTUP_IMAGES[0];
  const background = [7, 11, 24] as const;
  const png = drawStartupImage(image, icon, background);
  let palette: Uint8Array = new Uint8Array(0);
  let pixels: Uint8Array = new Uint8Array(0);
  for (let at = 8; at < png.length;) {
    const length = png.readUInt32BE(at);
    const type = png.toString("latin1", at + 4, at + 8);
    if (type === "PLTE") palette = png.subarray(at + 8, at + 8 + length);
    if (type === "IDAT")
      pixels = inflateSync(png.subarray(at + 8, at + 8 + length));
    at += length + 12;
  }
  // The pixel at the middle of the screen is the middle of the icon: the dark
  // pupil, which the icon file holds as this color.
  const middle =
    Math.floor(image.height / 2) * (image.width + 1) +
    1 +
    Math.floor(image.width / 2);
  const drawn = [
    ...palette.subarray(pixels[middle] * 3, pixels[middle] * 3 + 3),
  ];
  const at = (256 * icon.width + 256) * 4;
  const held = [...icon.data.subarray(at, at + 3)];
  for (let c = 0; c < 3; c += 1) {
    assert.ok(Math.abs(drawn[c] - held[c]) <= 6, `${drawn} against ${held}`);
  }
  // Used entries only, and more than a handful of them.
  assert.ok(new Set(pixels).size > 64);
});

test("the start screen color is read from its hex form", () => {
  assert.deepEqual(parseHexColor("#070b18"), [7, 11, 24]);
  assert.throws(() => parseHexColor("navy"));
});
