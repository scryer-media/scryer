import assert from "node:assert/strict";
import test from "node:test";

import {
  pickDiscoveryTrailer,
  TRAILER_PLAYER_SANDBOX,
  trailerEmbedUrl,
  trailerLinkUrl,
  type TitleTrailer,
} from "./discovery-trailer.ts";

function video(patch: Partial<TitleTrailer>): TitleTrailer {
  return {
    site: "YOUTUBE",
    key: "abcdefghijk",
    url: "https://videos.example/k",
    language: null,
    name: null,
    kind: null,
    official: null,
    ...patch,
  };
}

test("a video of unstated kind is offered when nothing is labelled", () => {
  const only = video({});
  assert.equal(pickDiscoveryTrailer([only]), only);
});

test("a labelled trailer is preferred to a video of unstated kind", () => {
  const plain = video({});
  const trailer = video({ kind: "TRAILER" });
  const official = video({ kind: "TRAILER", official: true });
  assert.equal(pickDiscoveryTrailer([plain, trailer, official]), official);
  assert.equal(pickDiscoveryTrailer([plain, trailer]), trailer);
});

test("an unofficial teaser and a video that cannot be opened are left out", () => {
  const picked = pickDiscoveryTrailer([
    video({ kind: "TEASER" }),
    video({ site: "OTHER", key: "", url: " " }),
    video({ site: "OTHER", key: "", url: "javascript:alert(1)" }),
  ]);
  assert.equal(picked, null);
});

test("among equals, one that plays in the panel comes first", () => {
  const link = video({ site: "OTHER", key: "", kind: "TRAILER" });
  const player = video({ kind: "TRAILER" });
  assert.equal(pickDiscoveryTrailer([link, player]), player);
  // Its kind still counts for more than where it plays.
  assert.equal(pickDiscoveryTrailer([video({}), link]), link);
});

test("a video with a key and no link is offered", () => {
  const keyed = video({ url: "" });
  assert.equal(pickDiscoveryTrailer([keyed]), keyed);
});

test("each site's player is addressed from the key", () => {
  assert.equal(
    trailerEmbedUrl({ site: "YOUTUBE", key: " video-key_A " }),
    "https://www.youtube-nocookie.com/embed/video-key_A?autoplay=1&rel=0",
  );
  assert.equal(
    trailerEmbedUrl({ site: "VIMEO", key: "76979871" }),
    "https://player.vimeo.com/video/76979871?autoplay=1&dnt=1",
  );
  assert.equal(
    trailerEmbedUrl({ site: "DAILYMOTION", key: "x84sh87" }),
    "https://www.dailymotion.com/embed/video/x84sh87?autoplay=1",
  );
});

test("another site or a key of another shape has no player", () => {
  for (const [site, key] of [
    ["OTHER", "abcdefghijk"],
    ["YOUTUBE", ""],
    ["YOUTUBE", "abc/../../evil"],
    ["YOUTUBE", "abcdefghijk?list=1"],
    ["VIMEO", "12x"],
    ["DAILYMOTION", "x84 sh87"],
  ] as const) {
    assert.equal(trailerEmbedUrl({ site, key }), null, `${site} ${key}`);
  }
});

test("a hostile key never reaches the player's address", () => {
  const sites = [
    ["YOUTUBE", "abcdefghijk"],
    ["VIMEO", "76979871"],
    ["DAILYMOTION", "x84sh87"],
  ] as const;
  const inserts = [
    ..."?&#/\\@:%.;=+ \n\r\t\0\"'<>",
    "..",
    "%2F",
    "%3F",
    "//evil.example/",
    "\u2028",
    "\u0430",
  ];
  for (const [site, key] of sites) {
    for (const insert of inserts) {
      const middle = `${key.slice(0, 4)}${insert}${key.slice(4)}`;
      const hostile = [middle, `${key}${insert}1`, `1${insert}${key}`];
      for (const value of hostile) {
        assert.equal(
          trailerEmbedUrl({ site, key: value }),
          null,
          `${site} ${JSON.stringify(value)}`,
        );
      }
    }
    assert.equal(
      trailerEmbedUrl({ site, key: `https://evil.example/${key}` }),
      null,
    );
    assert.equal(trailerEmbedUrl({ site, key: "7".repeat(200) }), null);
  }
});

test("the player's frame can run but not leave its box", () => {
  assert.deepEqual(TRAILER_PLAYER_SANDBOX.split(" ").sort(), [
    "allow-same-origin",
    "allow-scripts",
  ]);
});

test("only a web address is a link", () => {
  assert.equal(
    trailerLinkUrl({ url: " https://videos.example/k " }),
    "https://videos.example/k",
  );
  assert.equal(trailerLinkUrl({ url: "ftp://videos.example/k" }), null);
  assert.equal(trailerLinkUrl({ url: "" }), null);
});
