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
  for (let at = 8; at < png.length;) {
    const length = png.readUInt32BE(at);
    const end = at + 8 + length;
    assert.equal(png.readUInt32BE(end), crc32(png.subarray(at + 4, end)));
    if (png.toString("latin1", at + 4, at + 8) === "IDAT") {
      const data = inflateSync(png.subarray(at + 8, end));
      rows = data.length / (image.width * 3 + 1);
      // The first row differs from nothing above it, so its first pixel is
      // the color itself.
      assert.deepEqual([...data.subarray(1, 4)], [7, 11, 24]);
    }
    at = end + 4;
  }
  assert.equal(rows, image.height);
});

test("the start screen color is read from its hex form", () => {
  assert.deepEqual(parseHexColor("#070b18"), [7, 11, 24]);
  assert.throws(() => parseHexColor("navy"));
});
