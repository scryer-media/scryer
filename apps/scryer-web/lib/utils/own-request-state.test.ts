import assert from "node:assert/strict";
import test from "node:test";

import type { LibraryRecord } from "../types/index.ts";
import {
  indexOwnRequests,
  liveRequestState,
  openedRequestLocationState,
  nextPanelLocationState,
  openedFromRequestsLocationState,
  openedRequestState,
  requestsStepsBack,
  ownRequestPresentation,
  requestKeyForTargetKey,
  requestKeysForExternalIds,
  type OwnMediaRequest,
} from "./own-request-state.ts";

const libraries = [{ id: "one" }, { id: "two" }] as LibraryRecord[];

function request(overrides: Partial<OwnMediaRequest> = {}): OwnMediaRequest {
  return {
    id: "request",
    libraryId: "one",
    facet: "MOVIE",
    status: "PENDING",
    createdTitleId: null,
    externalIds: [{ source: "tmdb", value: "201" }],
    ...overrides,
  };
}

function presentation(
  requests: OwnMediaRequest[],
  targetKey = "tmdb:movie:201",
) {
  const { state, requestableLibraries } = ownRequestPresentation(
    indexOwnRequests(requests),
    [requestKeyForTargetKey(targetKey)],
    libraries,
  );
  return { state, libraryIds: requestableLibraries.map(({ id }) => id) };
}

test("external ids key as the server keys discovery targets", () => {
  const ids = [
    { source: "TMDB", value: "7" },
    { source: "tvdb", value: "8" },
    { source: "mal", value: "9" },
    { source: "imdb", value: "TT0000010" },
    { source: "smg", value: "11" },
  ];
  assert.deepEqual(requestKeysForExternalIds(ids, "MOVIE"), [
    "tmdb:movie:7",
    "tvdb:movie:8",
    "mal:anime:9",
    "imdb:title:tt0000010",
  ]);
  assert.deepEqual(requestKeysForExternalIds(ids, "ANIME").slice(0, 2), [
    "tmdb:series:7",
    "tvdb:series:8",
  ]);
  assert.deepEqual(
    requestKeysForExternalIds(
      [{ source: "tmdb", kind: "movie", value: "7" }],
      "ANIME",
    ),
    ["tmdb:movie:7"],
  );
});

test("a title opened from a request tells how that request stands", () => {
  const state = liveRequestState(request());
  assert.equal(state, "PENDING");
  const carried = openedRequestLocationState({
    targetKey: "tmdb:movie:201",
    state: "PENDING",
  });
  assert.equal(openedRequestState(carried, "tmdb:movie:201"), "PENDING");
  assert.equal(openedRequestState(carried, "tmdb:movie:202"), null);
});

test("a title opened any other way tells of no request", () => {
  for (const carried of [
    null,
    undefined,
    "PENDING",
    {},
    { openedRequest: null },
    { openedRequest: { targetKey: "tmdb:movie:201", state: "LATER" } },
  ]) {
    assert.equal(openedRequestState(carried, "tmdb:movie:201"), null);
  }
});

test("a movie request does not mark a series with the same number", () => {
  assert.equal(presentation([request()], "tmdb:series:201").state, null);
});

test("a pending or approved request takes its library off the offer", () => {
  assert.deepEqual(presentation([request()]), {
    state: "PENDING",
    libraryIds: ["two"],
  });
  assert.deepEqual(
    presentation([request({ status: "APPROVED", createdTitleId: "title" })]),
    { state: "APPROVED", libraryIds: ["two"] },
  );
});

test("a declined request shows and leaves every library on the offer", () => {
  assert.deepEqual(presentation([request({ status: "REJECTED" })]), {
    state: "REJECTED",
    libraryIds: ["one", "two"],
  });
});

test("a canceled request, or an approved one whose title is gone, is silent", () => {
  assert.deepEqual(
    presentation([
      request({ status: "CANCELED" }),
      request({ status: "APPROVED", createdTitleId: null }),
    ]),
    { state: null, libraryIds: ["one", "two"] },
  );
});

test("an open request outranks an older declined one", () => {
  assert.deepEqual(
    presentation([
      request({ id: "old", status: "REJECTED" }),
      request({ id: "new", libraryId: "two" }),
    ]),
    { state: "PENDING", libraryIds: ["one"] },
  );
});

test("a title panel opened from Requests knows the way back through a walk", () => {
  const opened = openedFromRequestsLocationState();
  assert.equal(requestsStepsBack(opened), 1);
  const second = nextPanelLocationState(opened);
  assert.equal(requestsStepsBack(second), 2);
  assert.equal(requestsStepsBack(nextPanelLocationState(second)), 3);

  for (const elsewhere of [
    null,
    undefined,
    "requests",
    {},
    { requestsStepsBack: 0 },
    { requestsStepsBack: 1.5 },
    { requestsStepsBack: "1" },
  ]) {
    assert.equal(requestsStepsBack(elsewhere), null);
    assert.equal(nextPanelLocationState(elsewhere), null);
  }
});
