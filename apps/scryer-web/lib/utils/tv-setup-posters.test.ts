import assert from "node:assert/strict";
import { test } from "node:test";

import {
  SETUP_FAN_SIZE,
  SETUP_WALL_SIZE,
  setupPosters,
  type SetupPosterItem,
} from "./tv-setup-posters.ts";

const item = (
  key: string,
  facet: SetupPosterItem["facet"],
  more: Partial<SetupPosterItem> = {},
): SetupPosterItem => ({
  targetKey: key,
  posterUrl: `https://img.example/${key}.jpg`,
  isAdult: false,
  facet,
  ...more,
});

test("posters are grouped by media type, each title once", () => {
  const picked = setupPosters([
    item("m1", "MOVIE"),
    item("s1", "SERIES"),
    item("m1", "MOVIE"),
    item("a1", "ANIME"),
  ]);
  assert.deepEqual(picked.byField, {
    movies: ["https://img.example/m1.jpg"],
    series: ["https://img.example/s1.jpg"],
    anime: ["https://img.example/a1.jpg"],
  });
});

test("adult titles, missing posters and unknown types are left out", () => {
  const picked = setupPosters([
    item("m1", "MOVIE", { isAdult: true }),
    item("m2", "MOVIE", { posterUrl: null }),
    item("m3", "MOVIE", { posterUrl: "  " }),
    item("x1", null),
  ]);
  assert.deepEqual(picked.byField.movies, []);
  assert.deepEqual(picked.wall, []);
});

test("the wall takes the types in turn and skips the cards' posters", () => {
  const many = (prefix: string, facet: SetupPosterItem["facet"]) =>
    Array.from({ length: 12 }, (_, index) => item(`${prefix}${index}`, facet));
  const picked = setupPosters([
    ...many("m", "MOVIE"),
    ...many("s", "SERIES"),
    ...many("a", "ANIME"),
  ]);
  assert.equal(picked.wall.length, SETUP_WALL_SIZE);
  assert.deepEqual(picked.wall.slice(0, 4), [
    `https://img.example/m${SETUP_FAN_SIZE}.jpg`,
    `https://img.example/s${SETUP_FAN_SIZE}.jpg`,
    `https://img.example/a${SETUP_FAN_SIZE}.jpg`,
    `https://img.example/m${SETUP_FAN_SIZE + 1}.jpg`,
  ]);
  for (const poster of picked.wall) {
    assert.ok(!picked.byField.movies.slice(0, SETUP_FAN_SIZE).includes(poster));
  }
});

test("a short list gives a short wall", () => {
  const picked = setupPosters(
    Array.from({ length: 5 }, (_, index) => item(`m${index}`, "MOVIE")),
  );
  assert.deepEqual(picked.wall, [
    "https://img.example/m3.jpg",
    "https://img.example/m4.jpg",
  ]);
});
