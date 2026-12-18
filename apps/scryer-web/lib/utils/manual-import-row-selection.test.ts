import test from "node:test";
import assert from "node:assert/strict";
import {
  afterSkippingRows,
  allRowsSelected,
  invertedRowSelection,
  mappingsToQueue,
  rowsForBulkAction,
  toggledRowSelection,
  withRowTargets,
  withRowsMatching,
} from "./manual-import-row-selection.ts";

const ROWS = [
  { candidateId: "c1", fileName: "Synthetic.Show.S01E01.mkv" },
  { candidateId: "c2", fileName: "Synthetic.Show.S01E02.mkv" },
  { candidateId: "c3", fileName: "Other.Download.Sample.mkv" },
];

test("rows are selected, cleared, inverted and matched by file name", () => {
  let selected = toggledRowSelection(new Set(), "c1");
  assert.deepEqual([...selected], ["c1"]);
  assert.deepEqual([...toggledRowSelection(selected, "c1")], []);

  assert.deepEqual([...allRowsSelected(ROWS)], ["c1", "c2", "c3"]);
  assert.deepEqual([...invertedRowSelection(ROWS, selected)], ["c2", "c3"]);

  selected = withRowsMatching(ROWS, new Set(), "  SAMPLE ");
  assert.deepEqual([...selected], ["c3"]);
  assert.deepEqual([...withRowsMatching(ROWS, selected, "   ")], ["c3"]);
});

test("a bulk action works on the selected rows, or every row when none is", () => {
  assert.deepEqual(
    rowsForBulkAction(ROWS, new Set()).map((row) => row.candidateId),
    ["c1", "c2", "c3"],
  );
  assert.deepEqual(
    rowsForBulkAction(ROWS, new Set(["c3", "c1"])).map(
      (row) => row.candidateId,
    ),
    ["c1", "c3"],
  );
});

test("applying targets to the selected rows leaves the other rows' choices", () => {
  const mappings = { c1: "skip", c2: "episode:e9", c3: "episode:e7" };
  const next = withRowTargets(
    mappings,
    rowsForBulkAction(ROWS, new Set(["c1"])),
    () => "episode:e1",
  );
  assert.deepEqual(next, {
    c1: "episode:e1",
    c2: "episode:e9",
    c3: "episode:e7",
  });

  const kept = withRowTargets(mappings, ROWS, (row) =>
    row.candidateId === "c2" ? "episode:e9" : null,
  );
  assert.equal(kept, mappings);
});

test("the Queue button sends only the selected rows with a target, or every row with one when none is selected", () => {
  const mappings = { c1: "episode:e1", c2: "__unassigned__", c3: "episode:e3" };
  assert.deepEqual(mappingsToQueue(mappings, new Set(), "__unassigned__"), [
    ["c1", "episode:e1"],
    ["c3", "episode:e3"],
  ]);
  assert.deepEqual(
    mappingsToQueue(mappings, new Set(["c3"]), "__unassigned__"),
    [["c3", "episode:e3"]],
  );
  // A selected row without a target is not queued.
  assert.deepEqual(
    mappingsToQueue(mappings, new Set(["c2"]), "__unassigned__"),
    [],
  );
});

test("skipping the selected rows clears the selection so the rest can be queued", () => {
  const mappings = { c1: "episode:e1", c2: "episode:e2", c3: "episode:e3" };
  const skipped = afterSkippingRows(
    mappings,
    rowsForBulkAction(ROWS, new Set(["c2"])),
    "__unassigned__",
  );
  assert.equal(skipped.selected.size, 0);
  assert.deepEqual(
    mappingsToQueue(skipped.mappings, skipped.selected, "__unassigned__"),
    [
      ["c1", "episode:e1"],
      ["c3", "episode:e3"],
    ],
  );
});
