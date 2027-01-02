import assert from "node:assert/strict";
import test from "node:test";

import type {
  OpticalEjectCode,
  OpticalReaderPhase,
} from "../graphql/optical.ts";
import en from "../i18n/locales/en.ts";
import {
  type OpticalImportFacts,
  opticalAttentionMessage,
  opticalImportAwaitsStart,
  opticalImportCanCancel,
  opticalImportChangeConcerns,
  opticalImportFacts,
  opticalImportOpens,
  opticalImportPresentation,
  opticalImportMapsEpisodes,
  opticalDiscReleaseMessage,
  opticalReadProgress,
  opticalReadProgressLabel,
  opticalReadStoppedAt,
  opticalImportRunsUnattended,
} from "./optical-import-status.ts";
import {
  opticalDriveCanEject,
  opticalDriveChoices,
  opticalDrivesWithoutImport,
  opticalOpenImportsByDrive,
} from "./optical-drives.ts";
import {
  assignOpticalEpisodes,
  opticalMappingFlags,
} from "./optical-mapping.ts";

const dictionary = en as Record<string, string>;
const t = (
  key: string,
  values?: Record<string, string | number | boolean | null | undefined>,
) => {
  let text = dictionary[key] ?? key;
  for (const [name, value] of Object.entries(values ?? {})) {
    text = text.replace(`{{${name}}}`, String(value));
  }
  return text;
};

function facts(overrides: Partial<OpticalImportFacts>): OpticalImportFacts {
  return {
    state: "OPEN",
    readPhase: "NONE",
    selectionPhase: "AWAITING",
    attentionCode: null,
    totalBytes: 0,
    receivedBytes: 0,
    discPlace: "SCRYER",
    readerProgress: null,
    titleStages: [],
    startWaiting: false,
    ...overrides,
  };
}

test("every status has an English label", () => {
  const phases = [
    "NONE",
    "NAVIGATING",
    "NAVIGATION_FAILED",
    "QUEUED",
    "READING",
    "HELD_FOR_DISC",
    "WAITING_FOR_WORKER",
    "READY",
    "FAILED",
    "PAUSED",
  ] as const;
  const states = ["OPEN", "COMPLETED", "CANCELLED", "EXPIRED", "FAILED"];
  for (const state of states) {
    for (const readPhase of phases) {
      for (const titleStages of [
        [],
        ["FAILED"],
        ["HELD"],
        ["PLACED"],
        ["ENCODING"],
        ["CANCELLED"],
      ]) {
        for (const selectionPhase of ["AWAITING", "CONFIRMED"] as const) {
          const shown = opticalImportPresentation(
            facts({
              state: state as OpticalImportFacts["state"],
              readPhase,
              selectionPhase,
              titleStages: titleStages as OpticalImportFacts["titleStages"],
            }),
          );
          assert.ok(dictionary[shown.labelKey], shown.labelKey);
        }
      }
    }
  }
});

test("an inspected disc says so", () => {
  const shown = opticalImportPresentation(facts({ readPhase: "NONE" }));
  assert.equal(shown.status, "inspected");
});

test("a started import whose disc is still scanned says it is starting", () => {
  const shown = opticalImportPresentation(facts({ startWaiting: true }));
  assert.equal(shown.status, "starting");
  assert.ok(dictionary[shown.labelKey]);
});

test("after the read, the titles decide the status", () => {
  const ready = facts({ readPhase: "READY", selectionPhase: "CONFIRMED" });
  assert.equal(
    opticalImportPresentation({ ...ready, titleStages: ["PLACED", "ENCODING"] })
      .status,
    "importing",
  );
  const failed = opticalImportPresentation({
    ...ready,
    titleStages: ["PLACED", "FAILED"],
  });
  assert.equal(failed.status, "titleFailed");
  const status = (
    ...titleStages: OpticalImportFacts["titleStages"]
  ): ReturnType<typeof opticalImportPresentation>["status"] =>
    opticalImportPresentation({ ...ready, titleStages }).status;
  assert.equal(status("FAILED"), "titleFailed");
  assert.equal(status("COPYING", "FAILED", "HELD"), "titleFailed");
  assert.equal(status("COPYING", "HELD"), "titleHeld");
  assert.equal(status("WAITING_FOR_DISC", "PLACED"), "importing");
  assert.equal(status("PLACED", "CANCELLED"), "completed");
  assert.equal(status("CANCELLED"), "cancelled");
  assert.equal(
    opticalImportPresentation({ ...ready, titleStages: ["PLACED", "PLACED"] })
      .status,
    "completed",
  );
  assert.equal(
    opticalImportPresentation(facts({ readPhase: "READY" })).status,
    "awaitingSelection",
  );
});

test("a row goes on with an open import, and shows how one ended", () => {
  assert.equal(opticalImportOpens("OPEN"), "CONTINUE");
  assert.equal(opticalImportOpens("COMPLETED"), "VIEW");
  assert.equal(opticalImportOpens("FAILED"), "VIEW");
  // Nothing of a cancelled or lapsed import is left to show.
  assert.equal(opticalImportOpens("CANCELLED"), null);
  assert.equal(opticalImportOpens("EXPIRED"), null);
});

test("a lapsed import says why it ended", () => {
  const expired = opticalImportPresentation(
    facts({ state: "EXPIRED", attentionCode: "OPTICAL_COPY_EXPIRED" }),
  );
  assert.equal(expired.status, "expired");
  assert.equal(
    opticalAttentionMessage(expired.attentionCode, t),
    dictionary["optical.refusal.copyExpired"],
  );
});

test("a stored code this client does not know gets the general text", () => {
  assert.equal(
    opticalAttentionMessage("OPTICAL_SOMETHING_NEW", t),
    dictionary["optical.status.attentionUnknown"],
  );
  assert.equal(opticalAttentionMessage(null, t), null);
});

test("a disc that stays on its worker is never said to be copied", () => {
  const reader = { readBytes: 10, totalBytes: 40, phase: "READING" } as const;
  const reading = facts({
    readPhase: "READING",
    totalBytes: 40,
    discPlace: "WORKER",
    readerProgress: reader,
  });
  assert.equal(opticalReadProgress(reading)?.fraction, 0.25);
  assert.deepEqual(
    opticalReadProgress({
      ...reading,
      receivedBytes: 40,
      readerProgress: { ...reader, readBytes: 38, phase: "FINISHED" },
    }),
    { stage: "WORKER_READ", fraction: 1, doneBytes: 40, totalBytes: 40 },
  );
});

test("progress is bytes read of the disc's size, while the read runs", () => {
  const reading = facts({
    readPhase: "READING",
    totalBytes: 40_000_000_000,
    receivedBytes: 10_000_000_000,
    readerProgress: {
      readBytes: 40_000_000_000,
      totalBytes: 40_000_000_000,
      phase: "FINISHED",
    },
  });
  const progress = opticalReadProgress(reading);
  assert.equal(progress?.fraction, 0.25);
  assert.equal(progress?.stage, "COPY_TO_SCRYER");
  assert.match(
    opticalReadProgressLabel(progress!, t),
    /^Copying to Scryer: \S+ \S+ of \S+ \S+$/,
  );
  assert.equal(
    opticalReadProgress({ ...reading, receivedBytes: 50_000_000_000 })
      ?.fraction,
    1,
  );
  assert.equal(opticalReadProgress({ ...reading, readPhase: "READY" }), null);
  // Neither the disc's size nor the reader's is known.
  const unknown = opticalReadProgress({
    ...reading,
    totalBytes: 0,
    readerProgress: null,
  });
  assert.equal(unknown?.fraction, null);
  assert.equal(unknown?.totalBytes, null);
});

test("a reader reading on the worker shows its stage, then the copy", () => {
  // MakeMKV reads the disc on the worker before Scryer receives a byte.
  const reading = facts({
    readPhase: "READING",
    totalBytes: 40_000_000_000,
    receivedBytes: 0,
    readerProgress: {
      readBytes: 10_000_000_000,
      totalBytes: 50_000_000_000,
      phase: "READING",
    },
  });
  const worker = opticalReadProgress(reading);
  assert.equal(worker?.stage, "WORKER_READ");
  assert.equal(worker?.fraction, 0.2);
  assert.match(
    opticalReadProgressLabel(worker!, t),
    /^Reading the disc on the worker: \S+ \S+ of \S+ \S+$/,
  );
  // A reader that sends as it reads: its own stage, the bytes not added.
  const streaming = opticalReadProgress({
    ...reading,
    receivedBytes: 8_000_000_000,
  });
  assert.equal(streaming?.fraction, 0.2);
  // The reader is done: the copy to Scryer.
  const copy = opticalReadProgress({
    ...reading,
    receivedBytes: 20_000_000_000,
    readerProgress: {
      readBytes: 50_000_000_000,
      totalBytes: 50_000_000_000,
      phase: "FINISHED",
    },
  });
  assert.equal(copy?.stage, "COPY_TO_SCRYER");
  // Of what the reader read, not of the disc's size.
  assert.equal(copy?.fraction, 0.4);
});

test("a read going on with an earlier one says so until its reader reports", () => {
  const reading = facts({
    readPhase: "READING",
    totalBytes: 40_000_000_000,
    receivedBytes: 30_000_000_000,
    readerProgress: null,
  });
  const resuming = opticalReadProgress(reading);
  assert.equal(resuming?.stage, "RESUMING");
  assert.equal(resuming?.fraction, 0.75);
  assert.match(
    opticalReadProgressLabel(resuming!, t),
    /^Going on with the earlier read: \S+ \S+ of \S+ \S+ already received$/,
  );
  // Nothing held: a read that begins from nothing.
  assert.equal(
    opticalReadProgress({ ...reading, receivedBytes: 0 })?.stage,
    "STARTING",
  );
  assert.equal(
    opticalReadProgress({
      ...reading,
      readerProgress: { readBytes: 1, totalBytes: 2, phase: "READING" },
    })?.stage,
    "WORKER_READ",
  );
});

test("a read is starting until its reader reports, with no bytes to show", () => {
  const starting = opticalReadProgress(
    facts({
      readPhase: "READING",
      totalBytes: 40_000_000_000,
      receivedBytes: 0,
      readerProgress: null,
    }),
  );
  assert.equal(starting?.stage, "STARTING");
  assert.equal(starting?.fraction, null);
  assert.equal(
    opticalReadProgressLabel(starting!, t),
    en["optical.progress.starting"],
  );
});

test("a reader that is still opening the disc shows as starting", () => {
  const at = (receivedBytes: number, discPlace: "SCRYER" | "WORKER") =>
    opticalReadProgress(
      facts({
        readPhase: "READING",
        totalBytes: 40_000_000_000,
        receivedBytes,
        discPlace,
        readerProgress: {
          readBytes: 0,
          totalBytes: 40_000_000_000,
          phase: "PREPARING",
        },
      }),
    );
  assert.equal(at(0, "SCRYER")?.stage, "STARTING");
  assert.equal(at(0, "SCRYER")?.fraction, null);
  assert.equal(at(0, "WORKER")?.stage, "STARTING");
  // What an earlier read left is still said.
  assert.equal(at(1_000_000_000, "SCRYER")?.stage, "RESUMING");
});

test("the copy shows its own progress once the reader has finished", () => {
  const at = (readBytes: number, phase: OpticalReaderPhase) =>
    opticalReadProgress(
      facts({
        readPhase: "READING",
        totalBytes: 50_000_000_000,
        receivedBytes: 15_000_000_000,
        readerProgress: { readBytes, totalBytes: 50_000_000_000, phase },
      }),
    );
  // The reader ended short of the size it announced.
  const copying = at(48_000_000_000, "FINISHED");
  assert.equal(copying?.stage, "COPY_TO_SCRYER");
  assert.equal(copying?.doneBytes, 15_000_000_000);
  assert.equal(copying?.totalBytes, 50_000_000_000);
  assert.equal(copying?.fraction, 0.3);
  // A reader whose bar is full still reads the disc until it has finished.
  for (const readBytes of [49_975_000_000, 50_000_000_000]) {
    const reading = at(readBytes, "READING");
    assert.equal(reading?.stage, "WORKER_READ");
    assert.equal(reading?.doneBytes, readBytes);
  }
});

test("what was read is shown being checked before it is copied", () => {
  const at = (readBytes: number, discPlace: "SCRYER" | "WORKER") =>
    opticalReadProgress(
      facts({
        readPhase: "READING",
        totalBytes: 8_000_000_000,
        receivedBytes: 0,
        discPlace,
        readerProgress: {
          readBytes,
          totalBytes: 6_000_000_000,
          phase: "CHECKING",
        },
      }),
    );
  for (const discPlace of ["SCRYER", "WORKER"] as const) {
    assert.deepEqual(at(0, discPlace), {
      stage: "WORKER_CHECK",
      fraction: 0,
      doneBytes: 0,
      totalBytes: 6_000_000_000,
    });
    assert.equal(at(3_000_000_000, discPlace)?.fraction, 0.5);
  }
  assert.match(
    opticalReadProgressLabel(at(3_000_000_000, "SCRYER")!, t),
    /^Checking what was read on the worker: \S+ \S+ of \S+ \S+$/,
  );
});

test("titles without an episode and episodes held twice are flagged", () => {
  let assignments = assignOpticalEpisodes(new Map(), "t1", ["e1", "e2"]);
  assignments = assignOpticalEpisodes(assignments, "t2", ["e2"]);
  assignments = assignOpticalEpisodes(assignments, "t3", []);
  const flags = opticalMappingFlags(
    ["t1", "t2", "t3", "t4", "playall"],
    assignments,
    new Set(["playall"]),
  );
  assert.deepEqual([...flags.needsEpisode].sort(), ["t3", "t4"]);
  assert.deepEqual([...flags.overlapping].sort(), ["t1", "t2"]);
  assert.deepEqual([...flags.overlappingEpisodes], ["e2"]);
  assert.equal(assignments.has("t3"), false);
});

test("an episode repeated within one title is not an overlap", () => {
  const assignments = assignOpticalEpisodes(new Map(), "t1", ["e1", "e1"]);
  assert.deepEqual(assignments.get("t1"), ["e1"]);
  assert.equal(opticalMappingFlags(["t1"], assignments).overlapping.size, 0);
});

test("an import as the API serves it reads as its facts", () => {
  const row: Parameters<typeof opticalImportFacts>[0] = {
    state: "OPEN",
    readPhase: "READING",
    selectionPhase: "AWAITING",
    attentionCode: null,
    totalBytes: "50000000000",
    receivedBytes: 12_500_000_000,
    discPlace: "SCRYER",
    readerReadBytes: null,
    readerTotalBytes: null,
    readerPhase: null,
    startWaiting: false,
    progress: { state: "RUNNING", stageCounts: [] },
  };
  const read = opticalImportFacts(row);
  assert.equal(read.totalBytes, 50_000_000_000);
  assert.equal(read.receivedBytes, 12_500_000_000);
  assert.equal(opticalReadProgress(read)?.fraction, 0.25);
  assert.equal(opticalImportPresentation(read).status, "reading");
  const finished = opticalImportFacts({
    ...row,
    readerReadBytes: "48000000000",
    readerTotalBytes: 50_000_000_000,
    readerPhase: "FINISHED",
  });
  assert.deepEqual(finished.readerProgress, {
    readBytes: 48_000_000_000,
    totalBytes: 50_000_000_000,
    phase: "FINISHED",
  });
});

test("an import whose titles all failed says so, not that it imports", () => {
  const row: Parameters<typeof opticalImportFacts>[0] = {
    state: "OPEN",
    readPhase: "READY",
    selectionPhase: "CONFIRMED",
    attentionCode: null,
    totalBytes: 0,
    receivedBytes: 0,
    discPlace: "SCRYER",
    readerReadBytes: null,
    readerTotalBytes: null,
    readerPhase: null,
    startWaiting: false,
    progress: {
      state: "NEEDS_YOU",
      stageCounts: [{ stage: "FAILED", count: 6 }],
    },
  };
  const shown = opticalImportPresentation(opticalImportFacts(row));
  assert.equal(shown.status, "titleFailed");
  assert.equal(shown.tone, "danger");
});

test("an open or failed import can be cancelled by who may", () => {
  assert.equal(
    opticalImportCanCancel({ state: "OPEN", viewerCanCancel: true }),
    true,
  );
  assert.equal(
    opticalImportCanCancel({ state: "OPEN", viewerCanCancel: false }),
    false,
  );
  assert.equal(
    opticalImportCanCancel({ state: "FAILED", viewerCanCancel: true }),
    true,
  );
  for (const state of ["COMPLETED", "CANCELLED", "EXPIRED"] as const) {
    assert.equal(
      opticalImportCanCancel({ state, viewerCanCancel: true }),
      false,
    );
  }
});

test("a drive is shown on its own only while no import is of its disc", () => {
  const row = (
    id: string,
    driveId: string,
    state: "OPEN" | "CANCELLED",
    readPhase: "NONE" | "READING" = "NONE",
    discLabel: string | null = "DISC",
  ) => ({ id, driveId, state, readPhase, discLabel });
  const drive = (
    id: string,
    state: "READY" | "READING" | "EMPTY",
    label: string | null = "DISC",
  ) => ({
    id,
    state,
    label,
    discKind: null,
    finishedImportId: null,
  });
  const drives = [
    drive("w:1", "READING"),
    drive("w:2", "READY"),
    drive("w:3", "READY"),
    drive("w:4", "READY", "NEW DISC"),
    drive("w:5", "EMPTY", null),
    drive("w:6", "READY", null),
  ];
  const open = opticalOpenImportsByDrive(
    [
      row("ended", "w:1", "CANCELLED"),
      row("waits", "w:1", "OPEN"),
      row("reads", "w:1", "OPEN", "READING"),
      row("cancelled", "w:2", "CANCELLED"),
      row("inspected", "w:3", "OPEN"),
      row("earlier", "w:4", "OPEN"),
      row("ejected", "w:5", "OPEN"),
      row("unnamed", "w:6", "OPEN"),
    ],
    drives,
  );
  // The import that holds the drive comes before one that waits.
  assert.equal(open.get("w:1")?.id, "reads");
  // One whose import ended, one with a new disc, and an empty one.
  assert.deepEqual(
    opticalDrivesWithoutImport(drives, open).map((each) => each.id),
    ["w:2", "w:4", "w:5"],
  );
});

test("a tray opens while its disc is neither inspected nor read", () => {
  const row = (readPhase: "READY" | "READING" | "NAVIGATING" | "QUEUED") => ({
    state: "OPEN" as const,
    readPhase,
  });
  assert.equal(opticalDriveCanEject({ state: "READY" }, null), true);
  assert.equal(opticalDriveCanEject({ state: "EMPTY" }, null), true);
  assert.equal(opticalDriveCanEject({ state: "FAULTED" }, null), false);
  assert.equal(opticalDriveCanEject({ state: "READING" }, null), false);
  assert.equal(opticalDriveCanEject({ state: "READY" }, row("READY")), true);
  for (const phase of ["READING", "NAVIGATING", "QUEUED"] as const) {
    assert.equal(opticalDriveCanEject({ state: "READY" }, row(phase)), false);
  }
});

test("a drive offers the open import of its disc and no second one", () => {
  const row = (
    id: string,
    driveId: string,
    readPhase: "READING" | "QUEUED" | "READY" | "HELD_FOR_DISC",
    titleId: string,
    discLabel = "DISC",
  ) => ({
    id,
    driveId,
    readPhase,
    titleId,
    discLabel,
    state: "OPEN" as const,
  });
  const drives = [
    { id: "w:1", state: "READY" as const, label: "DISC" },
    { id: "w:2", state: "READING" as const, label: "DISC" },
    { id: "w:3", state: "EMPTY" as const, label: null },
    { id: "w:4", state: "READY" as const, label: "NEW DISC" },
  ].map((each) => ({ ...each, discKind: null, finishedImportId: null }));
  const { byDrive, elsewhere } = opticalDriveChoices(
    drives,
    [
      row("other", "w:1", "READY", "t2"),
      row("own", "w:1", "READY", "t1"),
      row("own-second", "w:1", "READY", "t1"),
      row("waiting", "w:2", "READY", "t1"),
      row("reading", "w:2", "READING", "t2"),
      row("held", "w:3", "HELD_FOR_DISC", "t1"),
      row("earlier", "w:4", "READY", "t1"),
      row("gone", "w:9", "READY", "t1"),
      row("gone-other", "w:9", "READY", "t2"),
    ],
    "t1",
  );
  const offered = (drive: string) => {
    const choice = byDrive.get(drive);
    return [choice?.inspect, choice?.view?.id ?? null];
  };
  // Its disc is imported already: this title's own import first.
  assert.deepEqual(offered("w:1"), [false, "own"]);
  // The import that reads the disc holds the drive.
  assert.deepEqual(offered("w:2"), [false, "reading"]);
  assert.deepEqual(offered("w:3"), [false, "held"]);
  // Another disc went in after the import's left.
  assert.deepEqual(offered("w:4"), [true, null]);
  // This title's other imports are still offered.
  assert.deepEqual(
    elsewhere.map((each) => each.id),
    ["own-second", "waiting", "earlier", "gone"],
  );
});

test("only an inspected import without a title waits for its read to start", () => {
  const row = {
    state: "OPEN" as const,
    readPhase: "NONE" as const,
    titleId: null,
    startWaiting: false,
  };
  assert.equal(opticalImportAwaitsStart(row), true);
  assert.equal(opticalImportAwaitsStart({ ...row, startWaiting: true }), false);
  assert.equal(opticalImportAwaitsStart({ ...row, titleId: "t1" }), false);
  assert.equal(
    opticalImportAwaitsStart({ ...row, readPhase: "NAVIGATING" }),
    false,
  );
  assert.equal(opticalImportAwaitsStart({ ...row, state: "CANCELLED" }), false);
});

test("a series or anime disc maps its titles to episodes; a film's picks one title", () => {
  assert.equal(opticalImportMapsEpisodes("MOVIE"), false);
  assert.equal(opticalImportMapsEpisodes("SERIES"), true);
  assert.equal(opticalImportMapsEpisodes("ANIME"), true);
  assert.equal(opticalImportMapsEpisodes(null), false);
});

test("a change ring for another import is not this import's", () => {
  const ring = (id: unknown) => ({ data: { opticalImportChanged: id } });
  assert.equal(opticalImportChangeConcerns(ring("import-a"), "import-a"), true);
  assert.equal(
    opticalImportChangeConcerns(ring("import-b"), "import-a"),
    false,
  );
  // A ring that names no import is read as this one's.
  assert.equal(opticalImportChangeConcerns(ring(null), "import-a"), true);
  assert.equal(opticalImportChangeConcerns(undefined, "import-a"), true);
});

test("an open import says when its disc can leave the drive", () => {
  const release = (
    discRelease: "NEEDED" | "REMOVABLE" | "EJECTED" | "EJECT_FAILED",
    state: "OPEN" | "COMPLETED" = "OPEN",
    discEjectCode: OpticalEjectCode | null = null,
  ) => opticalDiscReleaseMessage({ state, discRelease, discEjectCode }, t);
  assert.equal(release("NEEDED"), null);
  assert.equal(release("REMOVABLE"), en["optical.disc.removable"]);
  assert.equal(release("EJECTED"), en["optical.disc.ejected"]);
  assert.equal(release("REMOVABLE", "COMPLETED"), null);
  const failed = release("EJECT_FAILED", "OPEN", "OPTICAL_DRIVE_BUSY");
  assert.ok(failed?.includes(en["optical.refusal.driveBusy"]));
  assert.ok(!failed?.includes("{{"));
});

test("a failed read says how much of it had arrived, when any had", () => {
  const said: unknown[] = [];
  const say = (key: string, values?: Record<string, unknown>) => {
    said.push(values);
    return key;
  };
  const failed = {
    readPhase: "FAILED",
    receivedBytes: "1024",
    totalBytes: "4096",
  } as const;
  assert.equal(opticalReadStoppedAt(failed, say), "optical.read.gotAsFar");
  assert.equal(said.length, 1);
  assert.equal(
    opticalReadStoppedAt({ ...failed, receivedBytes: 0 }, say),
    null,
  );
  assert.equal(
    opticalReadStoppedAt({ ...failed, readPhase: "READING" }, say),
    null,
  );
});

test("an import at work by itself is told from one that waits or is over", () => {
  const unattended = [
    "starting",
    "queued",
    "reading",
    "waitingForWorker",
    "importing",
  ] as const;
  const attended = [
    "inspecting",
    "inspectionFailed",
    "inspected",
    "heldForDisc",
    "readFailed",
    "readPaused",
    "awaitingSelection",
    "titleFailed",
    "titleHeld",
    "completed",
    "cancelled",
    "expired",
    "failed",
  ] as const;
  for (const status of unattended)
    assert.equal(opticalImportRunsUnattended(status), true, status);
  for (const status of attended)
    assert.equal(opticalImportRunsUnattended(status), false, status);
});

test("the copy of selected titles is measured against what was read, not the disc", () => {
  const copy = opticalReadProgress(
    facts({
      readPhase: "READING",
      totalBytes: 49_379_059_820,
      receivedBytes: 3_874_544_640,
      readerProgress: {
        readBytes: 7_749_089_280,
        totalBytes: 7_749_089_280,
        phase: "FINISHED",
      },
    }),
  );
  assert.equal(copy?.stage, "COPY_TO_SCRYER");
  assert.equal(copy?.fraction, 0.5);
  assert.equal(copy?.totalBytes, 7_749_089_280);
});
