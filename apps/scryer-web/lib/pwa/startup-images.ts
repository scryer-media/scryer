/**
 * The images iOS shows while the installed app starts. Without them it shows a
 * blank screen. iOS takes only an image whose pixel size is exactly the
 * screen's, one link per size, so the build draws each of them from the app
 * icon. Build-time only: `vite.config.ts` calls this and nothing in the app
 * does.
 */
import { constants, crc32, deflateSync, inflateSync } from "node:zlib";

/** The app icon's width on the start screen, in CSS pixels. */
const ICON_WIDTH = 128;

type Screen = {
  /** CSS pixels, held upright. */
  width: number;
  height: number;
  ratio: 2 | 3;
  /** iPads start in either orientation; iPhones start upright. */
  turns: boolean;
};

const phone = (width: number, height: number, ratio: 2 | 3): Screen => ({
  width,
  height,
  ratio,
  turns: false,
});
const tablet = (width: number, height: number): Screen => ({
  width,
  height,
  ratio: 2,
  turns: true,
});

const SCREENS: readonly Screen[] = [
  phone(375, 667, 2), // iPhone 8, SE 2 and 3
  phone(414, 736, 3), // iPhone 8 Plus
  phone(375, 812, 3), // iPhone X, XS, 11 Pro, 12 mini, 13 mini
  phone(414, 896, 2), // iPhone XR, 11
  phone(414, 896, 3), // iPhone XS Max, 11 Pro Max
  phone(390, 844, 3), // iPhone 12, 13, 14, 16e
  phone(428, 926, 3), // iPhone 12 and 13 Pro Max, 14 Plus
  phone(393, 852, 3), // iPhone 14 Pro, 15, 15 Pro, 16
  phone(430, 932, 3), // iPhone 14 and 15 Pro Max, 15 Plus, 16 Plus
  phone(402, 874, 3), // iPhone 16 Pro, 17, 17 Pro
  phone(420, 912, 3), // iPhone Air
  phone(440, 956, 3), // iPhone 16 and 17 Pro Max
  tablet(744, 1133), // iPad mini, 8.3 inch
  tablet(768, 1024), // iPad and iPad mini, 9.7 and 7.9 inch
  tablet(810, 1080), // iPad, 10.2 inch
  tablet(820, 1180), // iPad and iPad Air, 10.9 and 11 inch
  tablet(834, 1112), // iPad Air and Pro, 10.5 inch
  tablet(834, 1194), // iPad Pro, 11 inch
  tablet(834, 1210), // iPad Pro, 11 inch, M4 and later
  tablet(1024, 1366), // iPad Pro and Air, 12.9 and 13 inch
  tablet(1032, 1376), // iPad Pro, 13 inch, M4 and later
];

export type StartupImage = {
  fileName: string;
  /** Matches the one screen and orientation the image is for. */
  media: string;
  /** Device pixels. */
  width: number;
  height: number;
  iconWidth: number;
};

export const STARTUP_IMAGES: readonly StartupImage[] = SCREENS.flatMap(
  (screen) => {
    const image = (landscape: boolean): StartupImage => {
      const long = screen.height * screen.ratio;
      const short = screen.width * screen.ratio;
      const width = landscape ? long : short;
      const height = landscape ? short : long;
      return {
        fileName: `startup/${width}x${height}.png`,
        // iOS reports the upright size in both orientations.
        media: [
          `(device-width: ${screen.width}px)`,
          `(device-height: ${screen.height}px)`,
          `(-webkit-device-pixel-ratio: ${screen.ratio})`,
          `(orientation: ${landscape ? "landscape" : "portrait"})`,
        ].join(" and "),
        width,
        height,
        iconWidth: ICON_WIDTH * screen.ratio,
      };
    };
    return screen.turns ? [image(false), image(true)] : [image(false)];
  },
);

type Rgb = readonly [number, number, number];
type Pixels = { width: number; height: number; data: Uint8Array };

const PNG_SIGNATURE = Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]);
const PALETTE = 3;
const RGBA = 6;

/** The byte a PNG row filter predicts from its neighbours. */
function predicted(filter: number, left: number, up: number, corner: number) {
  switch (filter) {
    case 0:
      return 0;
    case 1:
      return left;
    case 2:
      return up;
    case 3:
      return (left + up) >> 1;
    case 4: {
      const toLeft = Math.abs(up - corner);
      const toUp = Math.abs(left - corner);
      const toCorner = Math.abs(left + up - 2 * corner);
      if (toLeft <= toUp && toLeft <= toCorner) return left;
      return toUp <= toCorner ? up : corner;
    }
    default:
      throw new Error("The app icon uses an unknown PNG row filter");
  }
}

/** Reads the one PNG form the app icon is saved in: 8-bit RGBA. */
export function decodeRgbaPng(png: Buffer): Pixels {
  if (!png.subarray(0, 8).equals(PNG_SIGNATURE)) {
    throw new Error("The app icon is not a PNG");
  }
  const header = png.subarray(16, 29);
  const width = header.readUInt32BE(0);
  const height = header.readUInt32BE(4);
  const [depth, color, , , interlace] = header.subarray(8);
  if (depth !== 8 || color !== RGBA || interlace !== 0) {
    throw new Error("The app icon must be an 8-bit RGBA PNG, not interlaced");
  }

  const packed: Buffer[] = [];
  for (let at = 8; at < png.length;) {
    const length = png.readUInt32BE(at);
    if (png.toString("latin1", at + 4, at + 8) === "IDAT") {
      packed.push(png.subarray(at + 8, at + 8 + length));
    }
    at += length + 12;
  }

  const rows = inflateSync(Buffer.concat(packed));
  const stride = width * 4;
  const data = new Uint8Array(stride * height);
  for (let y = 0; y < height; y += 1) {
    const filter = rows[y * (stride + 1)];
    for (let x = 0; x < stride; x += 1) {
      const at = y * stride + x;
      const left = x >= 4 ? data[at - 4] : 0;
      const up = y > 0 ? data[at - stride] : 0;
      const corner = x >= 4 && y > 0 ? data[at - stride - 4] : 0;
      data[at] =
        rows[y * (stride + 1) + 1 + x] + predicted(filter, left, up, corner);
    }
  }
  return { width, height, data };
}

/**
 * The icon at `size` pixels square over a solid color. Each pixel is the
 * average of the part of the icon it covers, weighted by opacity.
 */
function iconOver(icon: Pixels, size: number, background: Rgb): Uint8Array {
  const out = new Uint8Array(size * size * 3);
  const scaleX = icon.width / size;
  const scaleY = icon.height / size;
  for (let y = 0; y < size; y += 1) {
    const top = y * scaleY;
    const bottom = Math.min(top + scaleY, icon.height);
    for (let x = 0; x < size; x += 1) {
      const start = x * scaleX;
      const end = Math.min(start + scaleX, icon.width);
      const sum = [0, 0, 0];
      let area = 0;
      let opacity = 0;
      for (let sy = Math.floor(top); sy < bottom; sy += 1) {
        const tall = Math.min(sy + 1, bottom) - Math.max(sy, top);
        for (let sx = Math.floor(start); sx < end; sx += 1) {
          const share = tall * (Math.min(sx + 1, end) - Math.max(sx, start));
          const at = (sy * icon.width + sx) * 4;
          const alpha = (icon.data[at + 3] / 255) * share;
          area += share;
          opacity += alpha;
          for (let c = 0; c < 3; c += 1) sum[c] += icon.data[at + c] * alpha;
        }
      }
      for (let c = 0; c < 3; c += 1) {
        out[(y * size + x) * 3 + c] = Math.round(
          (sum[c] + background[c] * (area - opacity)) / area,
        );
      }
    }
  }
  return out;
}

function chunk(type: string, body: Uint8Array): Buffer {
  const out = Buffer.alloc(body.length + 12);
  out.writeUInt32BE(body.length, 0);
  out.write(type, 4, "latin1");
  out.set(body, 8);
  out.writeUInt32BE(crc32(out.subarray(4, body.length + 8)), body.length + 8);
  return out;
}

/** The most colors a palette PNG holds. */
const PALETTE_SIZE = 256;

type Palette = {
  /** RGB triples; entry 0 is the background, exactly. */
  colors: Uint8Array;
  /** One palette entry per pixel of the art. */
  indexes: Uint8Array;
};

/**
 * Reduces the art to a palette by median cut: the colors are split, along the
 * channel they spread widest on and at the middle of their pixels, until
 * there are as many groups as the palette has room for. Each group becomes
 * its average color. The icon has a few thousand colors on a smooth
 * gradient, which 255 of them reproduce without visible steps, and a palette
 * image is about a third of the size of a full color one.
 */
function toPalette(art: Uint8Array, background: Rgb): Palette {
  const backgroundKey =
    (background[0] << 16) | (background[1] << 8) | background[2];
  const counts = new Map<number, number>();
  for (let at = 0; at < art.length; at += 3) {
    const key = (art[at] << 16) | (art[at + 1] << 8) | art[at + 2];
    if (key !== backgroundKey) counts.set(key, (counts.get(key) ?? 0) + 1);
  }

  const channel = (key: number, index: number) =>
    (key >> (16 - index * 8)) & 255;
  const widest = (keys: number[]) => {
    let best = { index: 0, range: -1 };
    for (let index = 0; index < 3; index += 1) {
      let low = 255;
      let high = 0;
      for (const key of keys) {
        const value = channel(key, index);
        if (value < low) low = value;
        if (value > high) high = value;
      }
      if (high - low > best.range) best = { index, range: high - low };
    }
    return best;
  };

  type Group = { keys: number[]; index: number; range: number };
  const group = (keys: number[]): Group => ({ keys, ...widest(keys) });
  const groups: Group[] = counts.size > 0 ? [group([...counts.keys()])] : [];
  while (groups.length < PALETTE_SIZE - 1) {
    let pick = -1;
    for (let at = 0; at < groups.length; at += 1) {
      if (
        groups[at].range > 0 &&
        (pick < 0 || groups[at].range > groups[pick].range)
      ) {
        pick = at;
      }
    }
    if (pick < 0) break;
    const { keys, index } = groups[pick];
    keys.sort((a, b) => channel(a, index) - channel(b, index));
    let pixels = 0;
    for (const key of keys) pixels += counts.get(key) ?? 0;
    let cut = 0;
    for (let seen = 0; cut < keys.length - 1; cut += 1) {
      seen += counts.get(keys[cut]) ?? 0;
      if (seen * 2 >= pixels) break;
    }
    // Colors that share the middle value stay on one side.
    const middle = channel(keys[cut], index);
    let split = keys.findIndex((key) => channel(key, index) > middle);
    if (split < 0)
      split = keys.findIndex((key) => channel(key, index) === middle);
    groups[pick] = group(keys.slice(0, split));
    groups.push(group(keys.slice(split)));
  }

  const colors = new Uint8Array((groups.length + 1) * 3);
  colors.set(background, 0);
  const entryOf = new Map<number, number>([[backgroundKey, 0]]);
  groups.forEach(({ keys }, at) => {
    const sum = [0, 0, 0];
    let pixels = 0;
    for (const key of keys) {
      const count = counts.get(key) ?? 0;
      pixels += count;
      for (let c = 0; c < 3; c += 1) sum[c] += channel(key, c) * count;
      entryOf.set(key, at + 1);
    }
    for (let c = 0; c < 3; c += 1) {
      colors[(at + 1) * 3 + c] = Math.round(sum[c] / pixels);
    }
  });

  const indexes = new Uint8Array(art.length / 3);
  for (let at = 0; at < indexes.length; at += 1) {
    const from = at * 3;
    indexes[at] =
      entryOf.get((art[from] << 16) | (art[from + 1] << 8) | art[from + 2]) ??
      0;
  }
  return { colors, indexes };
}

/** Draws one start screen: the icon in the middle of a solid color. */
export function drawStartupImage(
  image: StartupImage,
  icon: Pixels,
  background: Rgb,
): Buffer {
  const { width, height, iconWidth } = image;
  const { colors, indexes } = toPalette(
    iconOver(icon, iconWidth, background),
    background,
  );
  const left = Math.floor((width - iconWidth) / 2);
  const top = Math.floor((height - iconWidth) / 2);

  // One byte a pixel after each row's filter byte. Both start as zero: no
  // filter, and the background, which is palette entry 0.
  const rows = Buffer.alloc((width + 1) * height);
  for (let y = 0; y < iconWidth; y += 1) {
    rows.set(
      indexes.subarray(y * iconWidth, (y + 1) * iconWidth),
      (top + y) * (width + 1) + 1 + left,
    );
  }

  const header = Buffer.alloc(13);
  header.writeUInt32BE(width, 0);
  header.writeUInt32BE(height, 4);
  header[8] = 8;
  header[9] = PALETTE;
  return Buffer.concat([
    PNG_SIGNATURE,
    chunk("IHDR", header),
    chunk("PLTE", colors),
    chunk("IDAT", deflateSync(rows, { level: constants.Z_BEST_COMPRESSION })),
    chunk("IEND", new Uint8Array(0)),
  ]);
}

/** Reads a `#rrggbb` color. */
export function parseHexColor(color: string): Rgb {
  if (!/^#[\da-f]{6}$/i.test(color)) {
    throw new Error("The start screen color must be written as #rrggbb");
  }
  const value = Number.parseInt(color.slice(1), 16);
  return [value >> 16, (value >> 8) & 255, value & 255];
}
