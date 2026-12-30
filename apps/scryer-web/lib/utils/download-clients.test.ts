import assert from "node:assert/strict";
import test from "node:test";

import {
  buildDownloadClientBaseUrl,
  buildDownloadClientConfigValues,
  buildDownloadClientSaveFields,
  buildDownloadClientTypeOptions,
  defaultDownloadClientConfigValuesForFields,
  downloadClientConfigFieldValue,
  downloadClientConnectionTestBlocker,
  downloadClientDraftForType,
  downloadClientIsTestedOnSave,
  downloadClientTakesArchivePassword,
  downloadClientTypeLabel,
  findMissingRequiredDownloadClientConfigField,
  isFileBackedDownloadClientConfigField,
  isApiKeyDownloadClientType,
  isBetaDownloadClientType,
  isHostlessDownloadClient,
  isHostlessDownloadClientType,
  normalizeDownloadClientDraft,
} from "./download-clients.ts";
import { providerConfigValuesToRecord } from "./provider-config.ts";
import {
  DEFAULT_PORT_FOR_CLIENT_TYPE,
  KNOWN_DOWNLOAD_CLIENT_TYPES,
} from "../constants/download-clients.ts";
import en from "../i18n/locales/en.ts";
import type { ConfigFieldDef, DownloadClientDraft } from "../types/index.ts";

function configField(
  overrides: Partial<ConfigFieldDef> & Pick<ConfigFieldDef, "key">,
): ConfigFieldDef {
  return {
    key: overrides.key,
    label: overrides.label ?? overrides.key,
    fieldType: overrides.fieldType ?? "STRING",
    required: overrides.required ?? false,
    defaultValue: overrides.defaultValue ?? null,
    valueSource: overrides.valueSource ?? "USER",
    role: overrides.role ?? null,
    hostBinding: overrides.hostBinding ?? null,
    options: overrides.options ?? [],
    helpText: overrides.helpText ?? null,
    visibleWhen: overrides.visibleWhen ?? null,
    requiredWhen: overrides.requiredWhen ?? null,
    advanced: overrides.advanced ?? false,
  };
}

function draft(overrides: Partial<DownloadClientDraft>): DownloadClientDraft {
  return {
    name: "Test client",
    clientType: "nzbget",
    host: "download-client",
    port: "6789",
    urlBase: "",
    useSsl: false,
    apiKey: "",
    username: "",
    password: "",
    remotePathMappings: "",
    configValues: {},
    proxyConfigId: null,
    isEnabled: true,
    ...overrides,
  };
}

function valuesByKey(
  values: ReturnType<typeof buildDownloadClientConfigValues>,
) {
  return new Map(values.map((value) => [value.key, value]));
}

test("descriptor credentials are not overwritten by blank fixed fields", () => {
  const values = valuesByKey(
    buildDownloadClientConfigValues(
      draft({
        clientType: "qbittorrent",
        username: "",
        password: "",
        configValues: {
          username: "qbit-user",
          password: "qbit-pass",
        },
      }),
      [
        configField({ key: "username" }),
        configField({ key: "password", fieldType: "PASSWORD" }),
      ],
    ),
  );

  assert.equal(values.get("username")?.secretValue, "qbit-user");
  assert.equal(values.get("password")?.secretValue, "qbit-pass");
});

test("fixed credentials serialize when descriptors do not own those keys", () => {
  const values = valuesByKey(
    buildDownloadClientConfigValues(
      draft({
        username: "nzbget-user",
        password: "nzbget-pass",
      }),
    ),
  );

  assert.equal(values.get("username")?.secretValue, "nzbget-user");
  assert.equal(values.get("password")?.secretValue, "nzbget-pass");
});

test("descriptor api key is not overwritten by blank fixed api key", () => {
  const values = valuesByKey(
    buildDownloadClientConfigValues(
      draft({
        clientType: "sabnzbd",
        apiKey: "",
        configValues: {
          api_key: "descriptor-api-key",
        },
      }),
      [configField({ key: "api_key", fieldType: "PASSWORD" })],
    ),
  );

  assert.equal(values.get("api_key")?.secretValue, "descriptor-api-key");
});

test("blank optional descriptor secrets are omitted", () => {
  const values = valuesByKey(
    buildDownloadClientConfigValues(
      draft({
        clientType: "qbittorrent",
        configValues: {
          password: "",
        },
      }),
      [configField({ key: "password", fieldType: "PASSWORD" })],
    ),
  );

  assert.equal(values.has("password"), false);
});

test("a cleared saved descriptor text field is sent as an empty string and shows empty again", () => {
  const fields = [
    configField({ key: "category", defaultValue: "synthetic-default" }),
    configField({ key: "directory", fieldType: "PATH" }),
    configField({ key: "tag", defaultValue: "synthetic-tag" }),
    configField({ key: "limit", fieldType: "NUMBER", defaultValue: "5" }),
    configField({ key: "token", fieldType: "PASSWORD" }),
  ];
  const values = valuesByKey(
    buildDownloadClientConfigValues(
      draft({
        clientType: "transmission",
        configValues: {
          category: "",
          directory: "  ",
          limit: "",
          token: "",
        },
      }),
      fields,
      new Set(),
      {
        category: "synthetic-saved",
        directory: "/synthetic/saved",
        limit: "3",
      },
    ),
  );

  assert.deepEqual(values.get("category"), {
    key: "category",
    stringValue: "",
  });
  assert.deepEqual(values.get("directory"), {
    key: "directory",
    stringValue: "",
  });
  // Never saved: not sent, so the plugin keeps its default.
  assert.equal(values.has("tag"), false);
  // Numbers and secrets keep their own handling.
  assert.equal(values.has("limit"), false);
  assert.equal(values.has("token"), false);

  // Read back, the stored empty value shows empty, not the default; a key
  // that was never saved still shows the default.
  const stored = providerConfigValuesToRecord([
    {
      key: "category",
      value: { __typename: "StringConfigValuePayload", stringValue: "" },
    },
  ]);
  const reloaded = draft({ clientType: "transmission", configValues: stored });
  assert.equal(downloadClientConfigFieldValue(reloaded, fields[0]), "");
  assert.equal(
    downloadClientConfigFieldValue(reloaded, fields[2]),
    "synthetic-tag",
  );
});

test("a new client omits blank descriptor fields, defaults filled or not", () => {
  const fields = [
    configField({ key: "category" }),
    configField({
      key: "priority",
      fieldType: "SELECT",
      options: [
        { value: "low", label: "Low" },
        { value: "high", label: "High" },
      ],
    }),
    configField({ key: "directory", fieldType: "PATH" }),
    configField({ key: "tag", defaultValue: "synthetic-tag" }),
  ];
  const values = valuesByKey(
    buildDownloadClientConfigValues(
      draft({
        clientType: "transmission",
        configValues: defaultDownloadClientConfigValuesForFields(fields),
      }),
      fields,
    ),
  );

  assert.equal(values.has("category"), false);
  assert.equal(values.has("priority"), false);
  assert.equal(values.has("directory"), false);
  assert.equal(values.get("tag")?.stringValue, "synthetic-tag");
});

test("an edit sends empty only for a saved value the operator cleared", () => {
  const fields = [
    configField({ key: "category" }),
    configField({ key: "directory", fieldType: "PATH" }),
  ];
  const values = valuesByKey(
    buildDownloadClientConfigValues(
      draft({
        clientType: "transmission",
        configValues: { category: "", directory: "" },
      }),
      fields,
      new Set(),
      { category: "synthetic-saved", directory: "" },
    ),
  );

  assert.deepEqual(values.get("category"), {
    key: "category",
    stringValue: "",
  });
  // Saved empty, still empty: nothing changed, nothing sent.
  assert.equal(values.has("directory"), false);
});

const typeOptions = [
  { value: "weaver", label: "Weaver", configFields: [] },
  {
    value: "transmission",
    label: "Transmission",
    configFields: [configField({ key: "tag", defaultValue: "synthetic-tag" })],
  },
];

test("another client type starts without the previous type's address", () => {
  const next = downloadClientDraftForType(
    draft({
      name: "Weaver",
      clientType: "weaver",
      host: "weaver.invalid",
      port: "1234",
      urlBase: "/weaver",
      useSsl: true,
      configValues: { leftover: "value" },
    }),
    "transmission",
    typeOptions,
  );

  assert.equal(next.clientType, "transmission");
  assert.equal(next.name, "Transmission");
  assert.equal(next.host, "");
  assert.equal(next.port, DEFAULT_PORT_FOR_CLIENT_TYPE.transmission ?? "8080");
  assert.equal(next.urlBase, "");
  assert.equal(next.useSsl, false);
  assert.deepEqual(next.configValues, { tag: "synthetic-tag" });
});

test("a name the operator typed survives a type change", () => {
  const next = downloadClientDraftForType(
    draft({ name: "Synthetic client", clientType: "weaver" }),
    "transmission",
    typeOptions,
  );
  assert.equal(next.name, "Synthetic client");
});

test("a blank required field is found, and an untouched stored secret is not one", () => {
  const fields = [
    configField({ key: "token", fieldType: "PASSWORD", required: true }),
    configField({ key: "folder", required: true }),
  ];
  const stored = new Set(["token"]);
  assert.equal(
    findMissingRequiredDownloadClientConfigField(
      draft({ configValues: {} }),
      fields,
      stored,
    )?.key,
    "folder",
  );
  assert.equal(
    findMissingRequiredDownloadClientConfigField(
      draft({ configValues: { token: "", folder: "/synthetic" } }),
      fields,
      stored,
    )?.key,
    "token",
  );
  assert.equal(
    findMissingRequiredDownloadClientConfigField(
      draft({ configValues: { folder: "/synthetic" } }),
      fields,
      stored,
    ),
    null,
  );
});

test("stored descriptor secrets can be explicitly cleared", () => {
  const values = valuesByKey(
    buildDownloadClientConfigValues(
      draft({
        clientType: "qbittorrent",
        configValues: { api_key: "" },
      }),
      [configField({ key: "api_key", fieldType: "PASSWORD" })],
      new Set(["api_key"]),
    ),
  );

  assert.equal(values.get("api_key")?.clearSecret, true);
});

test("only a field declared as a path offers the folder picker", () => {
  assert.equal(
    isFileBackedDownloadClientConfigField(
      configField({ key: "output", fieldType: "PATH" }),
    ),
    true,
  );
  // A key that names a file or folder is not a declaration: a text value
  // such as a file extension gets no picker.
  for (const key of ["magnet_file_extension", "save_path", "watch_folder"]) {
    assert.equal(
      isFileBackedDownloadClientConfigField(configField({ key })),
      false,
      key,
    );
  }
  assert.equal(
    isFileBackedDownloadClientConfigField(
      configField({
        key: "target",
        valueSource: "HOST_BINDING",
        hostBinding: "download_directory",
      }),
    ),
    false,
  );
  assert.equal(
    isFileBackedDownloadClientConfigField(configField({ key: "username" })),
    false,
  );
});

test("a plugin client that works through host folders takes no address", () => {
  const options = buildDownloadClientTypeOptions([
    {
      providerType: "synthetic-blackhole",
      name: "Synthetic Blackhole",
      defaultBaseUrl: null,
      configFields: [
        configField({ key: "drop_folder", fieldType: "PATH" }),
        configField({ key: "magnet_file_extension" }),
      ],
      availableHostBindings: [],
      recommendedFacets: [],
      hostFsRequired: true,
    },
    {
      providerType: "synthetic-server",
      name: "Synthetic Server",
      defaultBaseUrl: null,
      configFields: [],
      availableHostBindings: [],
      recommendedFacets: [],
      hostFsRequired: false,
    },
  ]);
  assert.ok(isHostlessDownloadClient("Synthetic-Blackhole", options));
  assert.ok(!isHostlessDownloadClient("synthetic-server", options));
  // Built-in types keep their own rule.
  assert.ok(isHostlessDownloadClient("http", options));
  assert.ok(isHostlessDownloadClient("torbox", options));
  assert.ok(!isHostlessDownloadClient("weaver", options));
  assert.ok(!isHostlessDownloadClient("unknown-type", options));

  // A saved client still carries the address an older form asked for;
  // a save neither requires nor sends it.
  const saved = draft({
    clientType: "synthetic-blackhole",
    host: "localhost",
    port: "8080",
    useSsl: true,
    urlBase: "/blackhole",
    configValues: { drop_folder: "/srv/synthetic-drop" },
  });
  assert.equal(downloadClientConnectionTestBlocker(saved, true), null);
  assert.equal(
    downloadClientConnectionTestBlocker({ ...saved, host: "" }, true),
    null,
  );
  const fields = buildDownloadClientSaveFields(
    saved,
    options[options.length - 2].configFields ?? [],
    undefined,
    undefined,
    true,
  );
  assert.equal(fields.host, "");
  assert.equal(fields.port, "");
  const keys = fields.config.map((value) => value.key);
  for (const key of ["host", "port", "use_ssl", "url_base"]) {
    assert.ok(!keys.includes(key), key);
  }
  assert.deepEqual(
    fields.config.find((value) => value.key === "drop_folder"),
    { key: "drop_folder", stringValue: "/srv/synthetic-drop" },
  );

  // A server client still sends its address.
  const server = buildDownloadClientConfigValues(
    draft({ clientType: "synthetic-server", host: "h.invalid", port: "9" }),
  );
  assert.ok(server.some((value) => value.key === "host"));
  assert.ok(server.some((value) => value.key === "use_ssl"));
});

test("a URL pasted into the host box is put where it belongs", () => {
  const pasted = normalizeDownloadClientDraft(
    draft({ host: "http://192.168.1.5:8080/qbt/", port: "", urlBase: "" }),
  );
  assert.equal(pasted.host, "192.168.1.5");
  assert.equal(pasted.port, "8080");
  assert.equal(pasted.urlBase, "/qbt");
  assert.equal(pasted.useSsl, false);

  // A scheme the operator wrote sets the SSL box, both ways.
  assert.equal(
    normalizeDownloadClientDraft(draft({ host: "https://qbit.example.com" }))
      .useSsl,
    true,
  );
  assert.equal(
    normalizeDownloadClientDraft(
      draft({ host: "http://qbit.example.com", useSsl: true }),
    ).useSsl,
    false,
  );
  // Without a scheme the checkbox is the operator's own statement and stands.
  assert.equal(
    normalizeDownloadClientDraft(
      draft({ host: "qbit.example.com", useSsl: true }),
    ).useSsl,
    true,
  );

  // A port in the address wins over a stale one in the port box; without one,
  // the port box is kept.
  assert.equal(
    normalizeDownloadClientDraft(
      draft({ host: "192.168.1.5:9091", port: "6789" }),
    ).port,
    "9091",
  );
  assert.equal(
    normalizeDownloadClientDraft(draft({ host: "192.168.1.5", port: "6789" }))
      .port,
    "6789",
  );

  // Nothing to do means the same object back, and a value we should not touch
  // is left exactly as typed.
  const plain = draft({ host: "download-client", port: "6789" });
  assert.equal(normalizeDownloadClientDraft(plain), plain);
  const credentials = draft({ host: "http://admin:pw@nzbget.lan:6789" });
  assert.equal(normalizeDownloadClientDraft(credentials), credentials);
});

test("the connection test dials what a save would store", () => {
  assert.equal(
    buildDownloadClientBaseUrl(
      draft({ host: "http://192.168.1.5:8080/qbt", port: "", urlBase: "" }),
    ),
    "http://192.168.1.5:8080/qbt",
  );
  assert.equal(
    buildDownloadClientBaseUrl(
      draft({ host: "https://qbit.example.com", port: "", urlBase: "" }),
    ),
    "https://qbit.example.com",
  );
});

test("the connection test runs for a hostless client and still needs an address otherwise", () => {
  assert.equal(
    downloadClientConnectionTestBlocker(
      draft({ clientType: "http", host: "", port: "" }),
    ),
    null,
  );
  assert.equal(
    downloadClientConnectionTestBlocker(
      draft({ clientType: "HTTP", host: "", port: "" }),
    ),
    null,
  );
  assert.equal(
    downloadClientConnectionTestBlocker(
      draft({ clientType: "http", name: "  ", host: "" }),
    ),
    "settings.downloadClientValidation",
  );
  assert.equal(
    downloadClientConnectionTestBlocker(
      draft({ clientType: "nzbget", host: "" }),
    ),
    "settings.downloadClientValidation",
  );
  assert.equal(
    downloadClientConnectionTestBlocker(draft({ clientType: "nzbget" })),
    null,
  );
});

test("the built-in HTTP downloader is offered with its own settings and no address", () => {
  const option = buildDownloadClientTypeOptions([]).find(
    (entry) => entry.value === "http",
  );
  assert.ok(option, "http is a built-in type");
  assert.ok(isHostlessDownloadClientType("HTTP"));
  assert.ok(!isHostlessDownloadClientType("weaver"));
  const fields = option.configFields ?? [];
  assert.deepEqual(
    fields.map((field) => field.key),
    [
      "download_dir",
      "max_concurrent_downloads",
      "max_connections_per_host",
      "bandwidth_limit_kbps",
    ],
  );

  const values = buildDownloadClientConfigValues(
    draft({
      clientType: "http",
      host: "",
      port: "",
      configValues: {
        download_dir: "/srv/synthetic-downloads",
        max_concurrent_downloads: "3",
      },
    }),
    fields,
  );
  assert.deepEqual(
    values.find((value) => value.key === "download_dir"),
    { key: "download_dir", stringValue: "/srv/synthetic-downloads" },
  );
  assert.deepEqual(
    values.find((value) => value.key === "max_concurrent_downloads"),
    { key: "max_concurrent_downloads", intValue: 3 },
  );
});

test("TorBox is offered with a token, a download folder and the downloader limits, and no address", () => {
  const option = buildDownloadClientTypeOptions([]).find(
    (entry) => entry.value === "torbox",
  );
  assert.ok(option, "torbox is a built-in type");
  assert.ok(isHostlessDownloadClientType("TorBox"));
  assert.ok(isBetaDownloadClientType("TorBox"));
  assert.ok(!isBetaDownloadClientType("weaver"));
  assert.equal(
    downloadClientConnectionTestBlocker(
      draft({ clientType: "torbox", host: "", port: "" }),
    ),
    null,
  );
  const fields = option.configFields ?? [];
  assert.deepEqual(
    fields.map((field) => field.key),
    [
      "api_key",
      "download_dir",
      "cached_only",
      "max_concurrent_downloads",
      "max_connections_per_host",
      "bandwidth_limit_kbps",
    ],
  );
  const cachedOnly = fields.find((field) => field.key === "cached_only");
  assert.equal(cachedOnly?.fieldType, "BOOL");
  assert.equal(cachedOnly?.defaultValue, "false");

  const values = buildDownloadClientConfigValues(
    draft({
      clientType: "torbox",
      host: "",
      port: "",
      configValues: {
        api_key: "synthetic-token",
        download_dir: "/srv/synthetic-downloads",
        cached_only: "true",
      },
    }),
    fields,
  );
  assert.deepEqual(
    values.find((value) => value.key === "api_key"),
    { key: "api_key", secretValue: "synthetic-token" },
  );
  assert.deepEqual(
    values.find((value) => value.key === "cached_only"),
    { key: "cached_only", boolValue: true },
  );
  assert.ok(!values.some((value) => value.key === "host"));

  const cleared = buildDownloadClientConfigValues(
    draft({ clientType: "torbox", configValues: { api_key: "" } }),
    fields,
    new Set(["api_key"]),
  );
  assert.deepEqual(
    cleared.find((value) => value.key === "api_key" && "clearSecret" in value),
    { key: "api_key", clearSecret: true },
  );
});

test("the bandwidth limit is labelled in KiB/s and says it limits the local download", () => {
  for (const clientType of ["http", "torbox"]) {
    const field = buildDownloadClientTypeOptions([])
      .find((entry) => entry.value === clientType)
      ?.configFields?.find((entry) => entry.key === "bandwidth_limit_kbps");
    assert.ok(field, `${clientType} offers the bandwidth limit`);
    assert.match(en[field.label] ?? "", /\(KiB\/s\)/);
    assert.match(en[field.helpText ?? ""] ?? "", /download to this machine/);
  }
});

test("InfiniDysk is offered as a server client that saves its API key", () => {
  const option = buildDownloadClientTypeOptions([]).find(
    (entry) => entry.value === "infinidysk",
  );
  assert.ok(option, "infinidysk is a built-in type");
  assert.equal(option.label, "InfiniDysk");
  assert.equal(option.configFields, undefined);
  assert.ok(!isHostlessDownloadClientType("infinidysk"));
  assert.ok(isApiKeyDownloadClientType("InfiniDysk"));
  assert.ok(!isApiKeyDownloadClientType("nzbget"));
  assert.equal(DEFAULT_PORT_FOR_CLIENT_TYPE.infinidysk, "3000");
  assert.ok(en["settings.downloadClientInfinidyskApiKeyHelp"]);

  const values = valuesByKey(
    buildDownloadClientConfigValues(
      draft({
        clientType: "infinidysk",
        host: "infinidysk.invalid",
        port: "3000",
        apiKey: " synthetic-infinidysk-key ",
      }),
    ),
  );
  assert.equal(values.get("api_key")?.secretValue, "synthetic-infinidysk-key");
  assert.equal(values.get("client_type")?.stringValue, "infinidysk");
});

test("a Weaver with no API key is saved without a connection test", () => {
  const none = new Set<string>();
  assert.equal(downloadClientIsTestedOnSave("weaver", "  ", none), false);
  assert.equal(downloadClientIsTestedOnSave("Weaver", "", none), false);
  assert.equal(downloadClientIsTestedOnSave("weaver", "key", none), true);
  assert.equal(
    downloadClientIsTestedOnSave("weaver", "", new Set(["api_key"])),
    true,
  );
  assert.equal(downloadClientIsTestedOnSave("sabnzbd", "", none), true);
});

test("a client type reads as its product name, and any other plugin type as itself", () => {
  assert.equal(downloadClientTypeLabel("qbittorrent"), "qBittorrent");
  assert.equal(downloadClientTypeLabel("SABnzbd"), "SABnzbd");
  assert.equal(downloadClientTypeLabel("rtorrent"), "rTorrent");
  assert.equal(downloadClientTypeLabel("some-plugin"), "some-plugin");
});

test("only the usenet clients that accept one are offered an archive password", () => {
  assert.deepEqual(
    KNOWN_DOWNLOAD_CLIENT_TYPES.filter(downloadClientTakesArchivePassword),
    ["weaver", "sabnzbd", "nzbget"],
  );
  assert.equal(downloadClientTakesArchivePassword("some-plugin"), false);
});
