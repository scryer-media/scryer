import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import test from "node:test";

import { buildSchema, Kind, parse, validate, type DocumentNode } from "graphql";

import * as pendingImportConflicts from "../pending-import-conflicts.ts";
import * as indexerClients from "./indexer-clients.ts";
import * as libraryFiles from "./library-files.ts";
import * as mutations from "./mutations.ts";
import * as optical from "./optical.ts";
import * as queries from "./queries.ts";
import * as transcoding from "./transcoding.ts";

const schema = buildSchema(
  readFileSync(
    new URL("../../../../api/graphql/schema.graphql", import.meta.url),
    "utf8",
  ),
);

function collectDocuments(
  modules: Record<string, Record<string, unknown>>,
): Array<{ name: string; document: DocumentNode }> {
  const documents: Array<{ name: string; document: DocumentNode }> = [];
  for (const [moduleName, moduleExports] of Object.entries(modules)) {
    for (const [exportName, exported] of Object.entries(moduleExports)) {
      if (typeof exported !== "string") {
        continue;
      }
      let document: DocumentNode;
      try {
        document = parse(exported);
      } catch {
        // Shared field-selection constants are document fragments, not
        // standalone documents; they are validated where they are embedded.
        continue;
      }
      if (
        !document.definitions.some(
          (definition) => definition.kind === Kind.OPERATION_DEFINITION,
        )
      ) {
        continue;
      }
      documents.push({ name: `${moduleName}.${exportName}`, document });
    }
  }
  return documents;
}

const documents = collectDocuments({
  queries,
  mutations,
  optical,
  indexerClients,
  libraryFiles,
  pendingImportConflicts,
  transcoding,
});

test("pending import conflict documents validate against the API schema", () => {
  const operations = collectDocuments({ pendingImportConflicts });
  assert.equal(operations.length, 3);
  for (const { name, document } of operations) {
    assert.deepEqual(
      validate(schema, document).map((error) => error.message),
      [],
      name,
    );
  }
});

test("collects the hand-written operations", () => {
  assert.ok(
    documents.length >= 300,
    `only found ${documents.length} exported documents; the collection logic no longer matches the export style`,
  );
});

test("every exported GraphQL document validates against the API schema", () => {
  const failures: string[] = [];
  for (const { name, document } of documents) {
    for (const error of validate(schema, document)) {
      failures.push(`${name}: ${error.message}`);
    }
  }
  assert.deepEqual(failures, []);
});

test("background restore start and polling documents validate against the API schema", () => {
  const source = readFileSync(
    new URL("../../components/setup/setup-restore-view.tsx", import.meta.url),
    "utf8",
  );
  const operations =
    source.match(
      /(?:mutation (?:InspectRestoreBundle|ApplyRestoreBundle)|query RestoreInspectionStatus)\b[^`]+/g,
    ) ?? [];
  assert.equal(operations.length, 3);
  for (const operation of operations) {
    assert.deepEqual(validate(schema, parse(operation)), []);
  }
});

test("the optical disc skill's operation files validate against the API schema", () => {
  const folder = new URL(
    "../../../../skills/scryer-import-optical-discs/operations/",
    import.meta.url,
  );
  const files = readdirSync(folder).filter((name) => name.endsWith(".graphql"));
  assert.ok(files.length > 0);
  const failures = files.flatMap((name) =>
    validate(schema, parse(readFileSync(new URL(name, folder), "utf8"))).map(
      (error) => `${name}: ${error.message}`,
    ),
  );
  assert.deepEqual(failures, []);
});
