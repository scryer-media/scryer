import assert from "node:assert/strict";
import test from "node:test";

import { PUBLIC_ERROR_REASON_KEYS } from "../graphql/public-error-reason-keys.ts";
import {
  WEAVER_LINK_REFUSAL_KEYS,
  readWeaverLinkReturn,
  weaverLinkRefusalKey,
} from "./weaver-link.ts";
import {
  buildDownloadClientSaveFields,
  buildDownloadClientTypeOptions,
} from "./download-clients.ts";
import { DEFAULT_DOWNLOAD_CLIENT_DRAFT } from "../constants/download-clients.ts";

test("a finished connection is read once and leaves the address", () => {
  assert.deepEqual(
    readWeaverLinkReturn("?weaver_link=connected&weaver_link_client=a1&tab=x"),
    { clientId: "a1", refusal: null, search: "?tab=x" },
  );
  assert.deepEqual(
    readWeaverLinkReturn("?weaver_link_error=WEAVER_LINK_DENIED"),
    { clientId: null, refusal: "WEAVER_LINK_DENIED", search: "" },
  );
  assert.equal(readWeaverLinkReturn("?tab=x"), null);
});

test("every reason has a message, and an unknown one a general message", () => {
  for (const [reason, key] of Object.entries(WEAVER_LINK_REFUSAL_KEYS)) {
    assert.equal(weaverLinkRefusalKey(reason), key);
    assert.equal(PUBLIC_ERROR_REASON_KEYS[reason], key);
  }
  for (const unknown of ["WEAVER_LINK_NEW", "toString"]) {
    assert.equal(
      weaverLinkRefusalKey(unknown),
      "error.reason.WEAVER_LINK_FAILED",
    );
  }
});

test("the browser address is saved, and cleared when emptied", () => {
  const fields =
    buildDownloadClientTypeOptions([]).find(
      (option) => option.value === "weaver",
    )?.configFields ?? [];
  const save = (browserUrl: string, saved: Record<string, string>) =>
    buildDownloadClientSaveFields(
      {
        ...DEFAULT_DOWNLOAD_CLIENT_DRAFT,
        host: "weaver",
        configValues: { browser_url: browserUrl },
      },
      fields,
      new Set(),
      saved,
    ).config.filter((value) => value.key === "browser_url");
  assert.deepEqual(save("https://weaver.example", {}), [
    { key: "browser_url", stringValue: "https://weaver.example" },
  ]);
  assert.deepEqual(save("", { browser_url: "https://weaver.example" }), [
    { key: "browser_url", stringValue: "" },
  ]);
  assert.deepEqual(save("", {}), []);
});
