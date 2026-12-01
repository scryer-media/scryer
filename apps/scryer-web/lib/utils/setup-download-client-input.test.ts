import assert from "node:assert/strict";
import test from "node:test";

import {
  buildDownloadClientSaveFields,
  buildDownloadClientTypeOptions,
  hasMissingRequiredDownloadClientConfigValue,
  localizedDownloadClientConfigFields,
  setupWizardDownloadClientTypeOptions,
} from "./download-clients.ts";
import { buildDownloadClientConnectionTestInput } from "./settings-mutation-inputs.ts";
import {
  setupDownloadClientCreateInput,
  setupDownloadClientTestInput,
} from "./setup-download-client-input.ts";
import type { DownloadClientDraft } from "../types/index.ts";

function torboxDraft(
  configValues: Record<string, string>,
): DownloadClientDraft {
  return {
    name: " Synthetic TorBox ",
    clientType: "TorBox",
    host: "",
    port: "8080",
    urlBase: "",
    useSsl: false,
    apiKey: "",
    username: "",
    password: "",
    remotePathMappings: "",
    configValues,
    proxyConfigId: null,
    isEnabled: true,
  };
}

function torboxFields() {
  const option = buildDownloadClientTypeOptions([]).find(
    (entry) => entry.value === "torbox",
  );
  assert.ok(option?.configFields, "torbox is a built-in type");
  return option.configFields;
}

test("the setup wizard offers TorBox and not the HTTP downloader", () => {
  const values = setupWizardDownloadClientTypeOptions(
    buildDownloadClientTypeOptions([]),
  ).map((option) => option.value);
  assert.ok(values.includes("torbox"));
  assert.ok(!values.includes("http"));
  for (const server of ["weaver", "sabnzbd", "nzbget"]) {
    assert.ok(values.includes(server), `${server} is still offered`);
  }
});

test("the wizard sends a TorBox client as Settings would save it", () => {
  const fields = torboxFields();
  const draft = torboxDraft({
    api_key: "synthetic-token",
    download_dir: "/srv/synthetic-downloads",
    cached_only: "true",
    max_concurrent_downloads: "2",
  });
  const settings = buildDownloadClientSaveFields(draft, fields);

  const create = setupDownloadClientCreateInput(draft, fields);
  assert.deepEqual(create, {
    name: settings.name,
    clientType: settings.clientType,
    config: settings.config,
    isEnabled: true,
  });
  assert.equal(create.name, "Synthetic TorBox");
  assert.equal(create.clientType, "torbox");
  const byKey = new Map(create.config.map((value) => [value.key, value]));
  assert.deepEqual(byKey.get("api_key"), {
    key: "api_key",
    secretValue: "synthetic-token",
  });
  assert.deepEqual(byKey.get("download_dir"), {
    key: "download_dir",
    stringValue: "/srv/synthetic-downloads",
  });
  assert.deepEqual(byKey.get("cached_only"), {
    key: "cached_only",
    boolValue: true,
  });
  assert.ok(!byKey.has("host"));

  assert.deepEqual(
    setupDownloadClientTestInput(draft, fields),
    buildDownloadClientConnectionTestInput(
      null,
      settings.clientType,
      settings.config,
    ),
  );
});

test("the wizard holds a TorBox test until its token and folder are given", () => {
  const fields = torboxFields();
  const folder = { download_dir: "/srv/synthetic-downloads" };
  assert.ok(
    hasMissingRequiredDownloadClientConfigValue(torboxDraft(folder), fields),
  );
  assert.ok(
    hasMissingRequiredDownloadClientConfigValue(
      torboxDraft({ ...folder, api_key: "  " }),
      fields,
    ),
  );
  assert.ok(
    hasMissingRequiredDownloadClientConfigValue(
      torboxDraft({ api_key: "synthetic-token" }),
      fields,
    ),
  );
  assert.ok(
    !hasMissingRequiredDownloadClientConfigValue(
      torboxDraft({ ...folder, api_key: "synthetic-token" }),
      fields,
    ),
  );
});

test("built-in field labels are translated and the address fields are left out", () => {
  const rendered = localizedDownloadClientConfigFields(
    "torbox",
    torboxFields(),
    (key) => `translated:${key}`,
  );
  const token = rendered.find((field) => field.key === "api_key");
  assert.equal(token?.label, "translated:settings.downloadClientTorboxApiKey");
  assert.equal(token?.fieldType, "PASSWORD");
  assert.ok(!rendered.some((field) => field.key === "host"));
});
