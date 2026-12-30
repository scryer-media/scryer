import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

import {
  BADGE_KINDS,
  CONDITION_FIELDS,
  CONTENT_RATING_CONDITION_FIELDS,
  EPISODE_CANVAS_HEIGHT,
  EPISODE_CANVAS_WIDTH,
  OVERLAY_CANVAS_HEIGHT,
  OVERLAY_CANVAS_WIDTH,
  badgeKind,
  badgeKindsFor,
  canvasSize,
  clampElement,
  codeToken,
  conditionFieldsFor,
  contentRatingCountry,
  contentRatingToken,
  editionToken,
  genreToken,
  elementBounds,
  formatBadgeCondition,
  narrowedConditions,
  newElement,
  parseBadgeCondition,
  parseOverlay,
  serializeOverlay,
  type OverlayElement,
} from "./poster-overlay-builder.ts";

function keys(): () => string {
  let next = 0;
  return () => `k${next++}`;
}

function withoutKeys(elements: OverlayElement[] | null) {
  return elements?.map(({ key: _key, ...rest }) => rest) ?? null;
}

const BUILTIN = readFileSync(
  new URL(
    "../../../../crates/scryer-infrastructure-library/assets/overlays/default.svg",
    import.meta.url,
  ),
  "utf8",
);

const SHIPPED_EPISODE = readFileSync(
  new URL(
    "../../../../crates/scryer-infrastructure-library/assets/overlays/episode-default.svg",
    import.meta.url,
  ),
  "utf8",
);

test("the built-in template opens in the visual editor", () => {
  const elements = parseOverlay(BUILTIN, keys());
  assert.ok(elements, "built-in template must be editable");
  assert.deepEqual(
    elements.map((element) => badgeKind(element)),
    ["resolution", "hdr", "hdr", "edition", "audio"],
  );
  const resolution = elements[0]!;
  assert.deepEqual(
    [
      resolution.x,
      resolution.y,
      resolution.width,
      resolution.height,
      resolution.fontSize,
    ],
    [40, 40, 270, 110, 62],
  );
  assert.equal(resolution.text, "{{resolution_label}}");
  const edition = elements[3]!;
  assert.equal(edition.radius, 0, "a box without rx has square corners");
  assert.equal(edition.letterSpacing, 4);
  assert.equal(elements[4]!.hideWhen, "audio_codec=other");
  assert.deepEqual(
    elements.map((element) => element.logos),
    [false, true, true, true, true],
    "format badges draw their logos",
  );
});

test("serialising and parsing again preserves every badge", () => {
  const make = keys();
  const elements = BADGE_KINDS.map((kind) => newElement(kind, make()));
  elements[1] = {
    ...elements[1]!,
    align: "start",
    letterSpacing: 3,
    radius: 0,
  };
  elements[2] = { ...elements[2]!, align: "end", backgroundOpacity: 0 };
  const svg = serializeOverlay(elements);
  assert.deepEqual(
    withoutKeys(parseOverlay(svg, keys())),
    withoutKeys(elements),
  );
});

test("a new fact badge starts clear of the built-in badges and of every other kind", () => {
  const overlaps = (left: OverlayElement, right: OverlayElement) => {
    const a = elementBounds(left);
    const b = elementBounds(right);
    return (
      a.x < b.x + b.width &&
      b.x < a.x + a.width &&
      a.y < b.y + b.height &&
      b.y < a.y + a.height
    );
  };
  const factKinds = [
    "genre",
    "contentRating",
    "network",
    "studio",
    "streamingOriginal",
    "aspectRatio",
    "frameRate",
    "bitDepth",
  ] as const;
  for (const shape of ["POSTER", "EPISODE"] as const) {
    const offered = badgeKindsFor(shape);
    const shipped =
      parseOverlay(
        shape === "POSTER" ? BUILTIN : SHIPPED_EPISODE,
        keys(),
        shape,
      ) ?? [];
    for (const kind of factKinds.filter((kind) => offered.includes(kind))) {
      const added = newElement(kind, "added", shape);
      const others = [
        ...shipped,
        ...offered
          .filter((other) => other !== kind)
          .map((other) => newElement(other, other, shape)),
      ];
      for (const other of others) {
        assert.ok(
          !overlaps(added, other),
          `${shape} ${kind} covers ${badgeKind(other)}`,
        );
      }
    }
  }
});

test("text with XML special characters survives a round trip", () => {
  const element = { ...newElement("custom", "a"), text: `R&D <cut> "final"` };
  const parsed = parseOverlay(serializeOverlay([element]), keys());
  assert.equal(parsed?.[0]?.text, `R&D <cut> "final"`);
});

test("templates the visual editor cannot represent are left to the SVG editor", () => {
  const header = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1000 1500" data-scryer-version="1">`;
  const badge = `<g data-scryer-if="resolution"><rect x="0" y="0" width="10" height="10" fill="#000"/><text x="5" y="5" fill="#fff">{{resolution_label}}</text></g>`;
  assert.ok(
    parseOverlay(`${header}${badge}</svg>`, keys()),
    "baseline is editable",
  );
  for (const unsupported of [
    `${header}<circle cx="5" cy="5" r="5"/></svg>`,
    `${header}${badge}<path d="M0 0"/></svg>`,
    `${header}${badge.replace('fill="#000"', 'fill="url(#g)"')}</svg>`,
    `${header}${badge.replace("<rect", '<rect stroke="#fff"')}</svg>`,
    `${header}${badge.replace("{{resolution_label}}", "<tspan>4K</tspan>")}</svg>`,
    badge,
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 150" data-scryer-version="1">${badge}</svg>`,
  ]) {
    assert.equal(parseOverlay(unsupported, keys()), null, unsupported);
  }
});

test("comments are skipped, and a template whose comments do not close is left to the SVG editor", () => {
  const header = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1000 1500" data-scryer-version="1">`;
  const badge = `<g data-scryer-if="resolution"><rect x="0" y="0" width="10" height="10" fill="#000"/><text x="5" y="5" fill="#fff">{{resolution_label}}</text></g>`;
  const plain = withoutKeys(parseOverlay(`${header}${badge}</svg>`, keys()));
  assert.ok(plain);
  for (const commented of [
    `${header}<!-- one -->${badge}<!-- two --></svg>`,
    `${header}<!---->${badge}</svg>`,
    `${header}<!-- spans\nlines -->${badge}<!-- a > b --></svg>`,
  ]) {
    assert.deepEqual(
      withoutKeys(parseOverlay(commented, keys())),
      plain,
      commented,
    );
  }
  for (const broken of [
    `${header}${badge}<!-- never closed</svg>`,
    `${header}<!<!-- x -->-- y -->${badge}</svg>`,
    `${header}<!-->${badge}</svg>`,
  ]) {
    assert.equal(parseOverlay(broken, keys()), null, broken);
  }
});

test("badges are kept inside the poster with usable sizes", () => {
  const clamped = clampElement({
    ...newElement("custom", "a"),
    x: 980,
    y: -50,
    width: 300,
    height: 0,
    fontSize: 9000,
    radius: 500,
    backgroundOpacity: 3,
  });
  assert.equal(clamped.x, OVERLAY_CANVAS_WIDTH - 300);
  assert.equal(clamped.y, 0);
  assert.equal(clamped.height, 1);
  assert.ok(clamped.y + clamped.height <= OVERLAY_CANVAS_HEIGHT);
  assert.equal(clamped.fontSize, 400);
  assert.equal(clamped.radius, 0.5);
  assert.equal(clamped.backgroundOpacity, 1);
});

test("badge conditions round-trip through the dropdown model", () => {
  for (const [showWhen, hideWhen, expected] of [
    ["", "", { field: null, show: "all", hide: [] }],
    ["resolution", "", { field: "resolution", show: "all", hide: [] }],
    [
      "resolution",
      "resolution=2160p",
      { field: "resolution", show: "all", hide: ["2160p"] },
    ],
    [
      "hdr=hdr10plus|hdr10|hlg",
      "",
      { field: "hdr", show: ["hdr10plus", "hdr10", "hlg"], hide: [] },
    ],
    [
      "audio_codec",
      "audio_codec=other",
      { field: "audio_codec", show: "all", hide: ["other"] },
    ],
  ] as const) {
    const parsed = parseBadgeCondition(showWhen, hideWhen);
    assert.deepEqual(parsed, expected, `${showWhen} / ${hideWhen}`);
    assert.deepEqual(formatBadgeCondition(parsed!), { showWhen, hideWhen });
  }
});

test("a countdown condition shows a layer only while a title has a deletion date", () => {
  assert.deepEqual(
    parseBadgeCondition("lifecycle_days_left", "lifecycle_days_left=0"),
    {
      field: "lifecycle_days_left",
      show: "all",
      hide: ["0"],
    },
  );
  assert.deepEqual(
    formatBadgeCondition({
      field: "lifecycle_days_left",
      show: "all",
      hide: [],
    }),
    {
      showWhen: "lifecycle_days_left",
      hideWhen: "",
    },
  );
});

test("hide is written as a separate condition so it overrides show", () => {
  assert.deepEqual(
    formatBadgeCondition({ field: "resolution", show: "all", hide: ["2160p"] }),
    {
      showWhen: "resolution",
      hideWhen: "resolution=2160p",
    },
  );
  assert.deepEqual(
    formatBadgeCondition({ field: "hdr", show: ["dv", "hdr10"], hide: [] }),
    {
      showWhen: "hdr=dv|hdr10",
      hideWhen: "",
    },
  );
  // Nothing ticked under Show means every value, never "show nothing".
  assert.deepEqual(formatBadgeCondition({ field: "hdr", show: [], hide: [] }), {
    showWhen: "hdr",
    hideWhen: "",
  });
});

test("conditions the dropdowns cannot express stay as text", () => {
  for (const [showWhen, hideWhen] of [
    ["resolution=2160p;hdr=dv", ""],
    ["hdr!=sdr", ""],
    ["resolution", "hdr=sdr"],
    ["resolution_label=4K", ""],
    ["", "resolution"],
    ["", "edition=extended"],
  ]) {
    assert.equal(
      parseBadgeCondition(showWhen!, hideWhen!),
      null,
      `${showWhen} / ${hideWhen}`,
    );
  }
});

test("edition names become the same condition values the server uses", () => {
  assert.equal(editionToken("Director's Cut"), "directors_cut");
  assert.equal(editionToken("  Extended  Edition "), "extended_edition");
  assert.equal(editionToken("IMAX: Enhanced"), "imax_enhanced");
  assert.equal(editionToken("Director’s Cut"), "directors_cut");
});

test("genre names become the slugs the server matches", () => {
  assert.equal(genreToken(" Science Fiction "), "science-fiction");
  assert.equal(genreToken("Boys' Love"), "boys-love");
  assert.equal(genreToken("Action & Adventure"), "action-adventure");
  const genre = newElement("genre", "g");
  assert.equal(badgeKind(genre), "genre");
  assert.equal(genre.text, "{{genre_label}}");
});

test("series status badges open in the dropdowns", () => {
  const status = newElement("status", "s");
  assert.equal(badgeKind(status), "status");
  assert.deepEqual(parseBadgeCondition(status.showWhen, status.hideWhen), {
    field: "series_status",
    show: "all",
    hide: [],
  });
  assert.deepEqual(
    formatBadgeCondition({
      field: "series_status",
      show: ["ended", "canceled"],
      hide: [],
    }),
    { showWhen: "series_status=ended|canceled", hideWhen: "" },
  );
});

test("a ratings badge writes one tile per source and opens again", () => {
  const ratings = {
    ...newElement("ratings", "r"),
    ratings: {
      sources: ["imdb", "metacritic_user"],
      direction: "right",
      gap: 12,
      layout: "beside",
    },
  } satisfies OverlayElement;
  const svg = serializeOverlay([ratings]);
  assert.match(svg, /data-scryer-stack="right" data-scryer-step="212"/);
  assert.match(
    svg,
    /data-scryer-if="rating_imdb"[\s\S]*#scryer-logo-imdb[\s\S]*\{\{rating_imdb\}\}/,
  );
  // The user score shares the Metacritic logo but has its own score.
  assert.match(
    svg,
    /#scryer-logo-metacritic"[\s\S]*\{\{rating_metacritic_user\}\}/,
  );
  const [parsed] = parseOverlay(svg, keys()) ?? [];
  assert.deepEqual(
    withoutKeys(parsed ? [parsed] : null),
    withoutKeys([ratings]),
  );
});

test("a hand-edited ratings badge is left to the SVG editor", () => {
  const svg = serializeOverlay([newElement("ratings", "r")]);
  for (const edited of [
    svg.replace('fill-opacity="0.82"/>', 'fill-opacity="0.82" stroke="#fff"/>'),
    svg.replace("rating_tmdb", "rating_netflix"),
    svg.replace(/width="200" height="200"/, 'width="210" height="200"'),
  ]) {
    assert.notEqual(edited, svg);
    assert.equal(parseOverlay(edited, keys()), null, edited);
  }
});

test("a ratings badge covers every tile it can draw", () => {
  const element = newElement("ratings", "r");
  assert.deepEqual(elementBounds(element), {
    x: 40,
    y: 300,
    width: 200,
    height: 640,
  });
  assert.deepEqual(
    elementBounds({
      ...element,
      ratings: { ...element.ratings!, direction: "left" },
    }),
    { x: -400, y: 300, width: 640, height: 200 },
  );
});

test("fitted text is written as a box and opens again", () => {
  const edition = newElement("edition", "e");
  assert.equal(edition.fitLines, 2);
  const svg = serializeOverlay([edition]);
  assert.match(svg, /data-scryer-fit="[\d. ]+" data-scryer-fit-lines="2"/);
  assert.deepEqual(
    withoutKeys(parseOverlay(svg, keys())),
    withoutKeys([edition]),
  );

  const shrink = { ...edition, fitLines: 1 };
  const shrinkSvg = serializeOverlay([shrink]);
  assert.ok(
    shrinkSvg.includes("data-scryer-fit=") && !shrinkSvg.includes("fit-lines"),
  );
  assert.deepEqual(
    withoutKeys(parseOverlay(shrinkSvg, keys())),
    withoutKeys([shrink]),
  );

  // A box the editor would not write is left to the SVG editor.
  const moved = svg.replace(
    /data-scryer-fit="[^"]*"/,
    'data-scryer-fit="0 0 10 10"',
  );
  assert.equal(parseOverlay(moved, keys()), null);
});

test("the format logo switch is written on the text and opens again", () => {
  const make = keys();
  const audio = newElement("audio", make());
  const resolution = newElement("resolution", make());
  assert.equal(audio.logos, true, "new format badges start with logos");
  assert.equal(resolution.logos, false, "resolutions have no logos");
  const svg = serializeOverlay([audio, { ...resolution, logos: false }]);
  assert.equal(svg.match(/data-scryer-logos="true"/g)?.length, 1);
  assert.deepEqual(
    withoutKeys(parseOverlay(svg, keys())),
    withoutKeys([audio, resolution]),
  );
  const off = serializeOverlay([{ ...audio, logos: false }]);
  assert.ok(!off.includes("data-scryer-logos"));
  assert.equal(
    parseOverlay(
      svg.replace('data-scryer-logos="true"', 'data-scryer-logos="yes"'),
      keys(),
    ),
    null,
    "a value the editor did not write stays with the SVG editor",
  );
});

test("an episode template is a landscape canvas that round-trips", () => {
  assert.deepEqual(canvasSize("EPISODE"), {
    width: EPISODE_CANVAS_WIDTH,
    height: EPISODE_CANVAS_HEIGHT,
  });
  const elements = [
    newElement("resolution", "a", "EPISODE"),
    newElement("custom", "b", "EPISODE"),
  ];
  const svg = serializeOverlay(elements, "EPISODE");
  assert.match(svg, /viewBox="0 0 1280 720"/);
  assert.deepEqual(
    withoutKeys(parseOverlay(svg, keys(), "EPISODE")),
    withoutKeys(elements),
  );
});

test("poster and episode templates do not open as each other", () => {
  const poster = serializeOverlay([newElement("custom", "a")]);
  const episode = serializeOverlay(
    [newElement("custom", "a", "EPISODE")],
    "EPISODE",
  );
  assert.equal(parseOverlay(poster, keys(), "EPISODE"), null);
  assert.equal(parseOverlay(episode, keys()), null);
});

test("the shipped default episode template opens in the episode editor", () => {
  const parsed = parseOverlay(SHIPPED_EPISODE, keys(), "EPISODE");
  assert.ok(
    parsed && parsed.length > 0,
    "shipped default episode template must be editable",
  );
  assert.equal(parseOverlay(SHIPPED_EPISODE, keys()), null);
  for (const element of parsed) {
    assert.ok(element.x + element.width <= EPISODE_CANVAS_WIDTH);
    assert.ok(element.y + element.height <= EPISODE_CANVAS_HEIGHT);
  }
});

test("badges are kept inside the episode canvas", () => {
  const clamped = clampElement(
    {
      ...newElement("custom", "a", "EPISODE"),
      x: 1270,
      y: 700,
      width: 2000,
      height: 900,
    },
    "EPISODE",
  );
  assert.equal(clamped.width, EPISODE_CANVAS_WIDTH);
  assert.equal(clamped.height, EPISODE_CANVAS_HEIGHT);
  assert.equal(clamped.x, 0);
  assert.equal(clamped.y, 0);
  const added = newElement("resolution", "b", "EPISODE");
  assert.ok(added.x + added.width <= EPISODE_CANVAS_WIDTH);
  assert.ok(added.y + added.height <= EPISODE_CANVAS_HEIGHT);
});

test("an episode template offers no series status, genres, ratings or countdown", () => {
  const kinds = badgeKindsFor("EPISODE");
  assert.ok(!kinds.includes("status"));
  assert.ok(!kinds.includes("genre"));
  assert.ok(!kinds.includes("ratings"));
  assert.ok(kinds.includes("resolution"));
  assert.deepEqual(badgeKindsFor("POSTER"), BADGE_KINDS);
  const fields = conditionFieldsFor("EPISODE");
  assert.ok(!fields.includes("series_status"));
  assert.ok(!fields.includes("genre"));
  assert.ok(!fields.includes("lifecycle_days_left"));
  assert.ok(fields.includes("resolution"));
  assert.deepEqual(conditionFieldsFor("POSTER"), CONDITION_FIELDS);
});

test("title and video fact badges open as their own kinds", () => {
  for (const kind of [
    "contentRating",
    "network",
    "studio",
    "streamingOriginal",
    "aspectRatio",
    "frameRate",
    "bitDepth",
  ] as const) {
    assert.equal(badgeKind(newElement(kind, kind)), kind);
  }
  assert.equal(newElement("frameRate", "f").text, "{{frame_rate}} fps");
  assert.equal(newElement("contentRating", "c").showWhen, "content_rating_us");
});

test("an episode template offers file facts but no title facts", () => {
  const kinds = badgeKindsFor("EPISODE");
  for (const kind of [
    "contentRating",
    "network",
    "studio",
    "streamingOriginal",
  ] as const) {
    assert.ok(!kinds.includes(kind));
  }
  for (const kind of ["aspectRatio", "frameRate", "bitDepth"] as const) {
    assert.ok(kinds.includes(kind));
  }
  const fields = conditionFieldsFor("EPISODE");
  for (const field of [
    "network",
    "studio",
    "streaming_original",
    "original_language",
    "country",
    "user_tag",
    "list",
  ] as const) {
    assert.ok(!fields.includes(field));
  }
  for (const field of ["bit_depth", "frame_rate", "aspect_ratio"] as const) {
    assert.ok(fields.includes(field));
  }
});

test("language and country codes become lowercase condition values", () => {
  assert.equal(codeToken(" EN "), "en");
  assert.equal(codeToken("jpn"), "jpn");
  assert.equal(codeToken("english"), "");
  assert.equal(codeToken("e1"), "");
});

test("a poster badge can be conditioned on every country's content rating", () => {
  const facts = readFileSync(
    new URL(
      "../../../../crates/scryer-application/src/overlays/facts.rs",
      import.meta.url,
    ),
    "utf8",
  );
  const served = [...facts.matchAll(/=> "(content_rating_[a-z]{2})"/g)].map(
    (match) => match[1],
  );
  assert.deepEqual([...CONTENT_RATING_CONDITION_FIELDS], served);
  const episodeFields = conditionFieldsFor("EPISODE");
  for (const field of CONTENT_RATING_CONDITION_FIELDS) {
    assert.ok(conditionFieldsFor("POSTER").includes(field));
    assert.ok(!episodeFields.includes(field));
  }
  assert.equal(contentRatingCountry("content_rating_gb"), "GB");
});

test("content ratings keep the way the country writes them", () => {
  assert.equal(contentRatingToken(" PG-13 "), "PG-13");
  assert.equal(contentRatingToken("R15+"), "R15+");
  assert.equal(contentRatingToken("Not Rated"), "Not Rated");
  assert.equal(contentRatingToken("a|b"), "");
  assert.equal(contentRatingToken("a;b"), "");
  assert.equal(contentRatingToken("x".repeat(17)), "");
  const condition = {
    field: "content_rating_us",
    show: ["PG-13", "TV-14"],
    hide: ["Not Rated"],
  } as const;
  const written = formatBadgeCondition({
    ...condition,
    show: [...condition.show],
    hide: [...condition.hide],
  });
  assert.equal(written.showWhen, "content_rating_us=PG-13|TV-14");
  assert.deepEqual(
    parseBadgeCondition(written.showWhen, written.hideWhen),
    condition,
  );
});

test("a badge is named by the values its condition is narrowed to", () => {
  assert.deepEqual(narrowedConditions("hdr"), []);
  assert.deepEqual(narrowedConditions("hdr=dv|hdr10"), [
    { field: "hdr", values: ["dv", "hdr10"] },
  ]);
  assert.deepEqual(
    narrowedConditions("hdr=dv; resolution=2160p; source!=dvd; edition"),
    [
      { field: "hdr", values: ["dv"] },
      { field: "resolution", values: ["2160p"] },
    ],
  );
});
