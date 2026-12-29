import assert from "node:assert/strict";
import test from "node:test";

import type {
  OpticalReaderRegistration,
  OpticalWorker,
} from "../graphql/optical.ts";
import en from "../i18n/locales/en.ts";
import {
  OPTICAL_KEY_UNUSED_KEY,
  OPTICAL_REGISTRATION_KEYS,
  opticalWorkerRows,
} from "./optical-workers.ts";

function worker(
  workerId: string,
  name: string | null,
  reading: OpticalWorker["reading"],
  {
    own = false,
    enabled = true,
    registration = "UNREGISTERED",
    doesDiscAndMenuWork = true,
    keyUnused = false,
  }: {
    own?: boolean;
    enabled?: boolean;
    registration?: OpticalReaderRegistration;
    doesDiscAndMenuWork?: boolean | null;
    keyUnused?: boolean;
  } = {},
): OpticalWorker {
  return {
    workerId,
    name,
    own,
    enabled,
    reading,
    doesDiscAndMenuWork,
    readers: [
      {
        kind: "FREE_MKV",
        missing: "NONE",
        registration: null,
        keyUnused: false,
      },
      { kind: "MAKE_MKV", missing: "REGISTRATION", registration, keyUnused },
    ],
  };
}

test("a worker whose ffmpeg does no disc work is marked, one not known is not", () => {
  const rows = opticalWorkerRows([
    worker("w-a", "a", "ON"),
    worker("w-b", "b", "ON", { doesDiscAndMenuWork: false }),
    worker("w-c", "c", "DISCONNECTED", { doesDiscAndMenuWork: null }),
  ]);
  assert.deepEqual(
    rows.map((row) => row.ffmpegUnsupported),
    [false, true, false],
  );
});

test("the disc reading list puts Scryer's own worker first, then names in order", () => {
  const rows = opticalWorkerRows([
    worker("w-zulu", "zulu", "ON"),
    worker("w-local", "scryer", "ON", { own: true }),
    worker("w-alpha", "alpha", "OFF", { enabled: false }),
    worker("w-old", "old", "NOT_UNDERSTOOD"),
    worker("w-gone", null, "DISCONNECTED"),
  ]);
  assert.deepEqual(
    rows.map((row) => [row.name, row.builtIn]),
    [
      ["scryer", true],
      [null, false],
      ["alpha", false],
      ["zulu", false],
    ],
  );
  const alpha = rows.find((row) => row.workerId === "w-alpha");
  assert.equal(alpha?.startedWithout, true);
  assert.equal(alpha?.enabled, false);
  assert.deepEqual(alpha?.readers, [
    { kind: "FREE_MKV", missing: null },
    { kind: "MAKE_MKV", missing: "REGISTRATION" },
  ]);
});

test("with no built-in worker running none is tagged", () => {
  const rows = opticalWorkerRows([worker("w-a", "a", "ON")]);
  assert.equal(rows[0].builtIn, false);
});

test("only a worker that can take the key from Scryer is pointed at it", () => {
  for (const registration of Object.keys(
    OPTICAL_REGISTRATION_KEYS,
  ) as OpticalReaderRegistration[]) {
    const [row] = opticalWorkerRows([worker("w", "w", "ON", { registration })]);
    assert.equal(row.registration, registration);
    assert.equal(row.takesKey, registration === "UNREGISTERED", registration);
    assert.ok(
      (en as Record<string, string>)[OPTICAL_REGISTRATION_KEYS[registration]],
      registration,
    );
  }
});

test("a key the worker holds and does not use is said so", () => {
  const rows = opticalWorkerRows([
    worker("w-a", "a", "ON", { registration: "WORKER", keyUnused: true }),
    worker("w-b", "b", "ON", { registration: "WORKER" }),
  ]);
  assert.deepEqual(
    rows.map((row) => row.keyUnused),
    [true, false],
  );
  assert.ok((en as Record<string, string>)[OPTICAL_KEY_UNUSED_KEY]);
});

test("a worker without MakeMKV names no registration", () => {
  const bare = worker("w", "w", "ON");
  bare.readers = bare.readers.filter((reader) => reader.kind === "FREE_MKV");
  const [row] = opticalWorkerRows([bare]);
  assert.equal(row.registration, null);
  assert.equal(row.takesKey, false);
});

test("libdvdcss is ready beside the others and is asked no registration", () => {
  const dvd = worker("w-a", "a", "ON", { registration: "UNREGISTERED" });
  const [row] = opticalWorkerRows([
    {
      ...dvd,
      readers: [
        {
          kind: "DVD_CSS",
          missing: "NONE",
          registration: null,
          keyUnused: false,
        },
        ...dvd.readers,
      ],
    },
  ]);
  assert.deepEqual(row.readers, [
    { kind: "DVD_CSS", missing: null },
    { kind: "FREE_MKV", missing: null },
    { kind: "MAKE_MKV", missing: "REGISTRATION" },
  ]);
  const [alone] = opticalWorkerRows([
    { ...dvd, readers: [{ ...dvd.readers[0], kind: "DVD_CSS" }] },
  ]);
  assert.equal(alone.registration, null);
});
