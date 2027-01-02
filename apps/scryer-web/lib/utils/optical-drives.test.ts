import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

import {
  OPTICAL_DISC_KIND_KEYS,
  opticalDiscNoteKey,
  opticalDriveCanInspect,
  opticalDrivesWithDisc,
  opticalImportIsOfDisc,
  opticalOpenImportsByDrive,
} from "./optical-drives.ts";
import en from "../i18n/locales/en.ts";
import type { OpticalDrive, OpticalImport } from "../graphql/optical.ts";

type Disc = Pick<
  OpticalDrive,
  "id" | "state" | "label" | "discKind" | "finishedImportId"
>;
type Import = Pick<
  OpticalImport,
  "driveId" | "state" | "readPhase" | "discLabel"
>;

const drive = (over: Partial<Disc> = {}): Disc => ({
  id: "drive-1",
  state: "READY",
  label: "SAMPLE_DISC",
  discKind: "DVD_VIDEO",
  finishedImportId: null,
  ...over,
});
const open = (over: Partial<Import> = {}): Import => ({
  driveId: "drive-1",
  state: "OPEN",
  readPhase: "READY",
  discLabel: "SAMPLE_DISC",
  ...over,
});
const withDisc = (drives: Disc[], imports: Import[]) =>
  opticalDrivesWithDisc(drives, opticalOpenImportsByDrive(imports, drives)).map(
    ({ id }) => id,
  );

test("a disc that can be inspected is offered, with an import or without", () => {
  assert.deepEqual(withDisc([drive()], []), ["drive-1"]);
  assert.deepEqual(withDisc([drive()], [open()]), ["drive-1"]);
});

test("a disc being read is offered only for the import that reads it", () => {
  const reading = drive({ state: "READING" });
  assert.deepEqual(withDisc([reading], []), []);
  assert.deepEqual(withDisc([reading], [open({ readPhase: "READING" })]), [
    "drive-1",
  ]);
});

test("an empty drive offers nothing, even when its last disc has an import", () => {
  assert.deepEqual(
    withDisc([drive({ state: "EMPTY", label: null })], [open()]),
    [],
  );
});

test("a disc is not taken for the one an earlier import was read from", () => {
  const drives = [drive({ label: "OTHER_DISC" })];
  assert.equal(opticalOpenImportsByDrive([open()], drives).size, 0);
  assert.deepEqual(withDisc(drives, [open()]), ["drive-1"]);
});

test("a disc Scryer cannot import, or has imported, is listed but not inspected", () => {
  for (const [over, note] of [
    [{ discKind: "AUDIO_CD" }, "optical.drive.notVideo"],
    [{ discKind: "OTHER" }, "optical.drive.notVideo"],
    [{ finishedImportId: "import-1" }, "optical.drive.imported"],
  ] as const) {
    const disc = drive(over);
    assert.deepEqual(withDisc([disc], []), ["drive-1"]);
    assert.equal(opticalDriveCanInspect(disc), false);
    assert.equal(opticalDiscNoteKey(disc), note);
  }
  // A worker that does not say what the disc is still has it inspected.
  for (const discKind of [
    "DVD_VIDEO",
    "BLURAY_VIDEO",
    "UHD_BLURAY_VIDEO",
    "UNKNOWN",
    null,
  ] as const) {
    assert.equal(opticalDriveCanInspect(drive({ discKind })), true);
    assert.equal(opticalDiscNoteKey(drive({ discKind })), null);
  }
});

test("every kind of disc that has a name has it in English", () => {
  for (const key of Object.values(OPTICAL_DISC_KIND_KEYS)) {
    if (key !== null) assert.ok((en as Record<string, string>)[key], key);
  }
});

test("an open import is of the disc in its drive as the server tells it", () => {
  const cases = JSON.parse(
    readFileSync(
      new URL(
        "../../../../crates/scryer-domain/src/optical_import_of_disc_cases.json",
        import.meta.url,
      ),
      "utf8",
    ),
  ) as {
    readPhase: OpticalImport["readPhase"];
    importLabel: string | null;
    driveLabel: string | null;
    ofDisc: boolean;
  }[];
  assert.ok(cases.length > 0);
  for (const { readPhase, importLabel, driveLabel, ofDisc } of cases) {
    assert.equal(
      opticalImportIsOfDisc(
        { label: driveLabel },
        { state: "OPEN", readPhase, discLabel: importLabel },
      ),
      ofDisc,
      `${readPhase} ${importLabel} ${driveLabel}`,
    );
  }
});
