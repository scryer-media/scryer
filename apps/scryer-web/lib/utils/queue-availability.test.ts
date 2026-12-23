import assert from "node:assert/strict";
import test from "node:test";

import { MOVIE_AVAILABILITY_VALUES } from "../types/settings.ts";
import {
  LIBRARY_DEFAULT_AVAILABILITY,
  queueAvailabilityFromValue,
  requestedMinAvailability,
} from "./queue-availability.ts";

test("every availability is kept and sent as picked", () => {
  for (const value of MOVIE_AVAILABILITY_VALUES) {
    assert.equal(queueAvailabilityFromValue(value), value);
    assert.equal(requestedMinAvailability(value), value);
  }
});

test("the default and unknown values send no availability", () => {
  for (const value of ["default", "", "tba"]) {
    const picked = queueAvailabilityFromValue(value);
    assert.equal(picked, LIBRARY_DEFAULT_AVAILABILITY);
    assert.equal(requestedMinAvailability(picked), undefined);
  }
});
