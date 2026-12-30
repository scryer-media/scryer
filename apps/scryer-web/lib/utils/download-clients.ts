import type {
  DownloadClientConfigPayloadRecord,
  DownloadClientDraft,
  DownloadClientRecord,
  DownloadClientTypeOption,
  ConfigFieldDef,
  ProviderTypeInfo,
} from "../types/index.ts";
import {
  API_KEY_DOWNLOAD_CLIENT_TYPES,
  BUILT_IN_DOWNLOAD_CLIENT_CONFIG_FIELDS,
  KNOWN_DOWNLOAD_CLIENT_TYPE_LABELS,
  BUILT_IN_DOWNLOAD_CLIENT_TYPES,
  HOSTLESS_DOWNLOAD_CLIENT_TYPES,
  SETUP_WIZARD_HOSTLESS_DOWNLOAD_CLIENT_TYPES,
  BETA_DOWNLOAD_CLIENT_TYPES,
  DEFAULT_DOWNLOAD_CLIENT_TYPE,
  DEFAULT_DOWNLOAD_CLIENT_DRAFT,
  DEFAULT_PORT_FOR_CLIENT_TYPE,
  KNOWN_DOWNLOAD_CLIENT_TYPES,
  type KnownDownloadClientType,
  WEAVER_API_KEY_SETUP_PATH,
} from "../constants/download-clients.ts";
import {
  type ProviderConfigValueInput,
  providerConfigValuesToRecord,
} from "./provider-config.ts";
import { parseHostInput } from "./url-input.ts";

type BuiltInDownloadClientType =
  (typeof BUILT_IN_DOWNLOAD_CLIENT_TYPES)[number];

export function isBuiltInDownloadClientType(
  value: string,
): value is BuiltInDownloadClientType {
  const normalized = value.trim().toLowerCase();
  return BUILT_IN_DOWNLOAD_CLIENT_TYPES.includes(
    normalized as BuiltInDownloadClientType,
  );
}

/**
 * The client type as one the web knows by name, or `null` for any other
 * plugin client. The one place a stored or typed client type becomes a known
 * type; code that treats a client specially compares the result.
 */
export function knownDownloadClientType(
  value: string,
): KnownDownloadClientType | null {
  const normalized = value.trim().toLowerCase();
  return (
    KNOWN_DOWNLOAD_CLIENT_TYPES.find((known) => known === normalized) ?? null
  );
}

/**
 * What to call a client of this type: its name for a type the web knows, and
 * the type itself for any other plugin client.
 */
export function downloadClientTypeLabel(clientType: string): string {
  const known = knownDownloadClientType(clientType);
  return known ? KNOWN_DOWNLOAD_CLIENT_TYPE_LABELS[known] : clientType.trim();
}

/** Whether Scryer can hand a client an archive password for a failed download. */
const CLIENT_TAKES_ARCHIVE_PASSWORD: Record<KnownDownloadClientType, boolean> =
  {
    weaver: true,
    sabnzbd: true,
    nzbget: true,
    infinidysk: false,
    http: false,
    torbox: false,
    qbittorrent: false,
    deluge: false,
    transmission: false,
    rtorrent: false,
  };

/** A client type the web does not know takes no password. */
export function downloadClientTakesArchivePassword(
  clientType: string,
): boolean {
  const known = knownDownloadClientType(clientType);
  return known !== null && CLIENT_TAKES_ARCHIVE_PASSWORD[known];
}

/** How a known client asks for a username and password beside its own fields. */
export type DownloadClientCredentialUse = "none" | "optional" | "required";

/**
 * Whether the editor adds username and password fields for a client whose
 * descriptor does not declare them, and whether they may be left empty.
 */
export function downloadClientCredentialUse(
  clientType: KnownDownloadClientType | null,
): DownloadClientCredentialUse {
  switch (clientType) {
    case "nzbget":
    case "sabnzbd":
      return "optional";
    case "qbittorrent":
      return "required";
    case "weaver":
    case "infinidysk":
    case "http":
    case "torbox":
    case "deluge":
    case "transmission":
    case "rtorrent":
    case null:
      return "none";
  }
}

/**
 * Download clients whose routing takes a seeding profile: every torrent
 * client, and the clients that take torrents beside NZBs.
 */
export function supportsRoutingSeedingProfile(clientType: string): boolean {
  switch (knownDownloadClientType(clientType)) {
    case "qbittorrent":
    case "deluge":
    case "transmission":
    case "rtorrent":
    case "torbox":
    case "weaver":
      return true;
    case "sabnzbd":
    case "nzbget":
    case "infinidysk":
    case "http":
    case null:
      return false;
  }
}

/// A built-in client with no server address (Scryer's own HTTP downloader).
export function isHostlessDownloadClientType(value: string): boolean {
  return HOSTLESS_DOWNLOAD_CLIENT_TYPES.has(value.trim().toLowerCase());
}

/// A client with no server address: a hostless built-in, or a plugin client
/// whose descriptor says it works through folders on Scryer's host. Such a
/// client shows no Host, Port, URL Base or SSL, and a save neither requires
/// nor sends them.
///
/// A plugin's `hostFsRequired` is read as "works through host folders and has
/// no server address". A plugin that needs both host folders and a server
/// address must not set it.
export function isHostlessDownloadClient(
  clientType: string,
  options: readonly DownloadClientTypeOption[],
): boolean {
  const normalized = normalizeDownloadClientType(clientType, "");
  return (
    isHostlessDownloadClientType(normalized) ||
    options.some(
      (option) => option.value === normalized && option.hostFsRequired === true,
    )
  );
}

/// A built-in server client that takes an API key.
export function isApiKeyDownloadClientType(value: string): boolean {
  return API_KEY_DOWNLOAD_CLIENT_TYPES.has(value.trim().toLowerCase());
}

/// A built-in client still in beta.
export function isBetaDownloadClientType(value: string): boolean {
  return BETA_DOWNLOAD_CLIENT_TYPES.has(value.trim().toLowerCase());
}

/// The type options the setup wizard offers: every server client, and of the
/// hostless ones only those it can set up.
export function setupWizardDownloadClientTypeOptions(
  options: DownloadClientTypeOption[],
): DownloadClientTypeOption[] {
  return options.filter(
    (option) =>
      !isHostlessDownloadClientType(option.value) ||
      SETUP_WIZARD_HOSTLESS_DOWNLOAD_CLIENT_TYPES.has(
        option.value.trim().toLowerCase(),
      ),
  );
}

/// Whether a field's label and help text are translation keys rather than
/// text a plugin supplied.
export function isBuiltInDownloadClientConfigField(
  clientType: string,
  field: ConfigFieldDef,
): boolean {
  return (
    BUILT_IN_DOWNLOAD_CLIENT_CONFIG_FIELDS[
      clientType.trim().toLowerCase()
    ]?.some(
      (builtIn) => builtIn.key === field.key && builtIn.label === field.label,
    ) ?? false
  );
}

/// The fields a form renders for a type, beside its fixed address fields,
/// with a built-in field's label and help text translated.
export function localizedDownloadClientConfigFields(
  clientType: string,
  fields: ConfigFieldDef[],
  t: (key: string) => string,
): ConfigFieldDef[] {
  return fields
    .filter((field) => !FIXED_DOWNLOAD_CLIENT_CONFIG_FIELD_KEYS.has(field.key))
    .map((field) =>
      isBuiltInDownloadClientConfigField(clientType, field)
        ? {
            ...field,
            label: t(field.label),
            helpText: field.helpText ? t(field.helpText) : null,
          }
        : field,
    );
}

/// The first required field other than a checkbox that is still blank in the
/// draft. A stored secret the operator has not touched counts as filled in.
export function findMissingRequiredDownloadClientConfigField(
  draft: DownloadClientDraft,
  fields: ConfigFieldDef[],
  storedSecretKeys: ReadonlySet<string> = new Set(),
): ConfigFieldDef | null {
  return (
    fields.find(
      (field) =>
        field.required &&
        field.fieldType !== "BOOL" &&
        !FIXED_DOWNLOAD_CLIENT_CONFIG_FIELD_KEYS.has(field.key) &&
        !(
          storedSecretKeys.has(field.key) &&
          !Object.hasOwn(draft.configValues, field.key)
        ) &&
        downloadClientConfigFieldValue(draft, field).trim().length === 0,
    ) ?? null
  );
}

/// Whether a required field other than a checkbox is still blank in a new
/// client's draft.
export function hasMissingRequiredDownloadClientConfigValue(
  draft: DownloadClientDraft,
  fields: ConfigFieldDef[],
): boolean {
  return findMissingRequiredDownloadClientConfigField(draft, fields) !== null;
}

/// The draft after its type changes. The address belonged to the previous
/// type and goes; a name the operator typed stays, and one that was only the
/// previous type's own name follows the new type.
export function downloadClientDraftForType(
  draft: DownloadClientDraft,
  clientType: string,
  options: readonly DownloadClientTypeOption[],
): DownloadClientDraft {
  const optionFor = (type: string) => {
    const normalized = normalizeDownloadClientType(type, "");
    return options.find((option) => option.value === normalized);
  };
  const previousLabel =
    optionFor(draft.clientType)?.label ?? draft.clientType.trim();
  const nextOption = optionFor(clientType);
  const nameIsUntouched =
    draft.name.trim().length === 0 || draft.name === previousLabel;
  return {
    ...draft,
    clientType,
    name: nameIsUntouched ? (nextOption?.label ?? clientType) : draft.name,
    host: "",
    port: DEFAULT_PORT_FOR_CLIENT_TYPE[clientType] ?? "8080",
    urlBase: "",
    useSsl: false,
    configValues: defaultDownloadClientConfigValuesForFields(
      nextOption?.configFields ?? [],
    ),
  };
}

/// The name, type and config a save sends, from the draft as normalized on
/// save. Settings and the setup wizard both build their inputs from this.
export function buildDownloadClientSaveFields(
  rawDraft: DownloadClientDraft,
  fields: ConfigFieldDef[],
  storedSecretKeys: ReadonlySet<string> = new Set(),
  savedConfigValues: Readonly<Record<string, string>> = {},
  hostless = isHostlessDownloadClientType(rawDraft.clientType),
) {
  const draft = normalizeDownloadClientDraft(rawDraft);
  return {
    draft,
    name: draft.name.trim(),
    clientType: normalizeDownloadClientType(draft.clientType),
    host: hostless ? "" : draft.host.trim(),
    port: hostless ? "" : draft.port.trim(),
    config: buildDownloadClientConfigValues(
      draft,
      fields,
      storedSecretKeys,
      savedConfigValues,
      hostless,
    ),
  };
}

/**
 * Whether saving a client waits for a connection test. A Weaver with no API
 * key, typed or stored, is saved untested: it is connected from its saved
 * form instead, and a test without a key can only be refused.
 */
export function downloadClientIsTestedOnSave(
  clientType: string,
  typedApiKey: string,
  storedSecretKeys: ReadonlySet<string>,
): boolean {
  return !(
    normalizeDownloadClientType(clientType) === "weaver" &&
    typedApiKey.trim() === "" &&
    !storedSecretKeys.has("api_key")
  );
}

export function normalizeDownloadClientType(
  value: string,
  fallback = DEFAULT_DOWNLOAD_CLIENT_TYPE,
): string {
  const normalized = value.trim().toLowerCase();
  return normalized || fallback;
}

export function buildDownloadClientTypeOptions(
  providerTypes: ProviderTypeInfo[],
): DownloadClientTypeOption[] {
  const options: DownloadClientTypeOption[] =
    BUILT_IN_DOWNLOAD_CLIENT_TYPES.map((value) => ({
      value,
      label: KNOWN_DOWNLOAD_CLIENT_TYPE_LABELS[value],
      ...(BUILT_IN_DOWNLOAD_CLIENT_CONFIG_FIELDS[value]
        ? { configFields: BUILT_IN_DOWNLOAD_CLIENT_CONFIG_FIELDS[value] }
        : {}),
    }));
  const seenValues = new Set(options.map((option) => option.value));

  for (const providerType of providerTypes) {
    const value = normalizeDownloadClientType(providerType.providerType, "");
    if (!value || seenValues.has(value)) {
      continue;
    }

    options.push({
      value,
      label: providerType.name?.trim() || value,
      configFields: providerType.configFields,
      defaultBaseUrl: providerType.defaultBaseUrl,
      ...(providerType.hostFsRequired ? { hostFsRequired: true } : {}),
    });
    seenValues.add(value);
  }

  return options;
}

export function ensureDownloadClientTypeOption(
  options: DownloadClientTypeOption[],
  clientType: string,
): DownloadClientTypeOption[] {
  const normalized = normalizeDownloadClientType(clientType, "");
  if (!normalized || options.some((option) => option.value === normalized)) {
    return options;
  }

  return [
    ...options,
    {
      value: normalized,
      label: clientType.trim() || normalized,
    },
  ];
}

export const FIXED_DOWNLOAD_CLIENT_CONFIG_FIELD_KEYS = new Set([
  "host",
  "port",
  "use_ssl",
  "useSsl",
  "url_base",
  "urlBase",
  "base_url",
  "baseUrl",
  "remote_path_mappings",
  "remotePathMappings",
  "client_type",
]);

export function defaultDownloadClientConfigValuesForFields(
  fields: ConfigFieldDef[],
) {
  return Object.fromEntries(
    fields.map((field) => [
      field.key,
      field.defaultValue ?? (field.fieldType === "BOOL" ? "false" : ""),
    ]),
  );
}

export function downloadClientConfigFieldValue(
  draft: DownloadClientDraft,
  field: ConfigFieldDef,
  hasStoredSecretValue = false,
) {
  return (
    draft.configValues[field.key] ??
    (hasStoredSecretValue ? "" : field.defaultValue) ??
    (field.fieldType === "BOOL" ? "false" : "")
  );
}

function configFieldByKey(fields: ConfigFieldDef[]) {
  return new Map(fields.map((field) => [field.key, field]));
}

function normalizedConfigFieldKeys(fields: ConfigFieldDef[]) {
  return new Set(fields.map((field) => field.key.trim().toLowerCase()));
}

function descriptorOwnsAnyField(
  fieldKeys: Set<string>,
  candidates: string[],
): boolean {
  return candidates.some((candidate) =>
    fieldKeys.has(candidate.trim().toLowerCase()),
  );
}

function looksLikeSecretConfigKey(key: string): boolean {
  const normalizedKey = key.trim().toLowerCase();
  return (
    normalizedKey === "api_key" ||
    normalizedKey === "apikey" ||
    normalizedKey === "username" ||
    normalizedKey === "user_name" ||
    normalizedKey.includes("api_key") ||
    normalizedKey.includes("password") ||
    normalizedKey.includes("secret") ||
    normalizedKey.includes("token")
  );
}

/** Field types whose empty value is a choice the plugin can read as "none". */
const CLEARABLE_TEXT_FIELD_TYPES = new Set([
  "STRING",
  "MULTILINE",
  "SELECT",
  "FILTERED_SELECT",
  "PATH",
  "TAG",
]);

/**
 * Descriptor text fields the operator cleared: a saved non-empty value that
 * is now blank. They are sent as an empty string so the host stores the
 * choice; omitting them would keep the saved value. A key with no saved
 * value, including every key of a new client, is omitted as before, so the
 * plugin still falls back to its own default. Secret fields keep their own
 * clear path.
 */
function clearedTextConfigValues(
  draft: DownloadClientDraft,
  fields: ConfigFieldDef[],
  sentKeys: ReadonlySet<string>,
  savedConfigValues: Readonly<Record<string, string>>,
): ProviderConfigValueInput[] {
  return fields
    .filter(
      (field) =>
        CLEARABLE_TEXT_FIELD_TYPES.has(field.fieldType) &&
        !FIXED_DOWNLOAD_CLIENT_CONFIG_FIELD_KEYS.has(field.key) &&
        !looksLikeSecretConfigKey(field.key) &&
        !sentKeys.has(field.key) &&
        Object.hasOwn(draft.configValues, field.key) &&
        String(draft.configValues[field.key] ?? "").trim() === "" &&
        String(savedConfigValues[field.key] ?? "").trim() !== "",
    )
    .map((field): ProviderConfigValueInput => ({
      key: field.key,
      stringValue: "",
    }));
}

function configValueInput(
  key: string,
  value: unknown,
  field: ConfigFieldDef | undefined,
): ProviderConfigValueInput {
  const isSecretKey = looksLikeSecretConfigKey(key);

  if (field?.fieldType === "BOOL") {
    return { key, boolValue: String(value).trim().toLowerCase() === "true" };
  }

  if (field?.fieldType === "NUMBER") {
    const parsed = Number(String(value).trim());
    if (Number.isNaN(parsed)) {
      return { key, stringValue: String(value) };
    }
    if (Number.isInteger(parsed)) {
      return { key, intValue: parsed };
    }
    return { key, floatValue: parsed };
  }

  if (typeof value === "boolean") {
    return { key, boolValue: value };
  }
  if (typeof value === "number" && Number.isInteger(value)) {
    return { key, intValue: value };
  }
  if (typeof value === "number") {
    return { key, floatValue: value };
  }
  if (isSecretKey) {
    return { key, secretValue: String(value) };
  }
  return { key, stringValue: String(value) };
}

export function readConfigValueAsString(rawValue: unknown): string {
  if (typeof rawValue === "string") {
    return rawValue.trim();
  }
  if (typeof rawValue === "number" && Number.isFinite(rawValue)) {
    return String(rawValue);
  }
  if (typeof rawValue === "boolean") {
    return rawValue ? "true" : "false";
  }
  return "";
}

export function readConfigValueAsBoolean(rawValue: unknown): boolean {
  if (typeof rawValue === "boolean") {
    return rawValue;
  }
  if (typeof rawValue === "number" && Number.isFinite(rawValue)) {
    return rawValue !== 0;
  }
  if (typeof rawValue === "string") {
    const normalized = rawValue.trim().toLowerCase();
    if (normalized === "false") {
      return false;
    }
    return normalized === "1" || normalized === "true" || normalized === "yes";
  }
  return false;
}

function parseJsonPayloadObject(raw: string | null | undefined) {
  if (!raw) {
    return null;
  }
  try {
    const parsed = JSON.parse(raw);
    return parsed && typeof parsed === "object" && !Array.isArray(parsed)
      ? parsed
      : null;
  } catch (error) {
    if (process.env.NODE_ENV !== "production") {
      console.warn("Failed to parse download client config JSON", {
        raw,
        error,
      });
    }
    return null;
  }
}

export function parseJsonPayload(
  raw: string | null | undefined,
): DownloadClientConfigPayloadRecord {
  const parsed = parseJsonPayloadObject(raw);
  return parsed ? (parsed as DownloadClientConfigPayloadRecord) : {};
}

export function readConfigStringValue(
  payload: DownloadClientConfigPayloadRecord,
  keys: string[],
  fallback = "",
) {
  for (const key of keys) {
    const readValue = readConfigValueAsString(payload[key]);
    if (readValue) {
      return readValue;
    }
  }
  return fallback;
}

export function readConfigBooleanValue(
  payload: DownloadClientConfigPayloadRecord,
  keys: string[],
  fallback = false,
) {
  for (const key of keys) {
    if (!Object.prototype.hasOwnProperty.call(payload, key)) {
      continue;
    }
    const rawValue = payload[key];
    if (
      typeof rawValue === "string" ||
      typeof rawValue === "number" ||
      typeof rawValue === "boolean"
    ) {
      return readConfigValueAsBoolean(rawValue);
    }
  }
  return fallback;
}

export function splitBaseUrlForDraft(rawBaseUrl: string | null | undefined): {
  host: string;
  port: string;
  urlBase: string;
  useSsl: boolean;
} {
  const raw = (rawBaseUrl ?? "").trim();
  if (!raw) {
    return {
      host: "",
      port: "",
      urlBase: "",
      useSsl: false,
    };
  }

  const withScheme = raw.includes("://") ? raw : `https://${raw}`;
  try {
    const parsed = new URL(withScheme);
    const host = parsed.hostname.trim();
    const port = parsed.port.trim();
    const normalizedPath =
      parsed.pathname === "/" ? "" : parsed.pathname.trim();
    return {
      host,
      port,
      urlBase: normalizedPath,
      useSsl: parsed.protocol.toLowerCase() === "https:",
    };
  } catch (error) {
    if (process.env.NODE_ENV !== "production") {
      console.warn("Failed to parse download client base URL", {
        rawBaseUrl: raw,
        error,
      });
    }
    return {
      host: "",
      port: "",
      urlBase: "",
      useSsl: false,
    };
  }
}

/**
 * The draft as it will be stored, with whatever the operator typed into the
 * host box put where it belongs.
 *
 * Nobody types a bare hostname into a host box when they have a URL in front of
 * them: they paste `http://192.168.1.5:8080/qbt`, because that is what their
 * browser is showing. So a scheme sets the SSL box, a port fills the port box,
 * and a path fills the URL-base box, rather than all three being refused as
 * "not a host". A scheme-less value leaves the SSL box alone, because that
 * checkbox is the operator's own statement and nothing here should overrule it.
 */
export function normalizeDownloadClientDraft(
  draft: DownloadClientDraft,
): DownloadClientDraft {
  const parsed = parseHostInput(draft.host);
  if (!parsed) {
    return draft;
  }
  const port = parsed.port !== "" ? parsed.port : draft.port.trim();
  const urlBase =
    parsed.path !== "" ? parsed.path : draft.urlBase.trim().replace(/\/+$/, "");
  const useSsl =
    parsed.scheme === null ? draft.useSsl : parsed.scheme === "https";
  if (
    parsed.host === draft.host &&
    port === draft.port &&
    urlBase === draft.urlBase &&
    useSsl === draft.useSsl
  ) {
    return draft;
  }
  return { ...draft, host: parsed.host, port, urlBase, useSsl };
}

export function buildDownloadClientBaseUrl(rawDraft: DownloadClientDraft) {
  // Normalized here as well as on save, so every caller — the connection test
  // included — addresses the same server the operator meant.
  const draft = normalizeDownloadClientDraft(rawDraft);
  const host = draft.host.trim();
  if (!host) {
    return "";
  }
  const normalizedPort = draft.port.trim().length
    ? `:${draft.port.trim()}`
    : "";
  const protocol = draft.useSsl ? "https" : "http";
  const basePath = draft.urlBase.trim();
  const normalizedPath = basePath ? `/${basePath.replace(/^\/+/, "")}` : "";
  return `${protocol}://${host}${normalizedPort}${normalizedPath}`;
}

/// The translation key of the reason a connection test cannot run yet, or
/// null when it can. A hostless client is tested without an address, the same
/// way a save accepts it.
export function downloadClientConnectionTestBlocker(
  rawDraft: DownloadClientDraft,
  hostless = isHostlessDownloadClientType(rawDraft.clientType),
):
  | "settings.downloadClientValidation"
  | "settings.downloadClientBaseUrlRequired"
  | null {
  const draft = normalizeDownloadClientDraft(rawDraft);
  if (!draft.name.trim() || (!draft.host.trim() && !hostless)) {
    return "settings.downloadClientValidation";
  }
  if (!hostless && !buildDownloadClientBaseUrl(draft)) {
    return "settings.downloadClientBaseUrlRequired";
  }
  return null;
}

export function cleanPayloadObject(payload: Record<string, unknown>) {
  return Object.entries(payload).reduce<Record<string, unknown>>(
    (accumulator, [key, value]) => {
      if (typeof value === "undefined" || value === null) {
        return accumulator;
      }
      if (typeof value === "string" && !value.trim()) {
        return accumulator;
      }
      accumulator[key] = value;
      return accumulator;
    },
    {},
  );
}

/// Whether a field should offer the folder browser: only a field declared as
/// a `PATH`. A key is never read for this, so a text value such as a file
/// extension does not get a picker because of its name.
export function isFileBackedDownloadClientConfigField(
  field: ConfigFieldDef,
): boolean {
  return field.fieldType === "PATH";
}

export function buildDownloadClientConfigValues(
  rawDraft: DownloadClientDraft,
  fields: ConfigFieldDef[] = [],
  storedSecretKeys: ReadonlySet<string> = new Set(),
  savedConfigValues: Readonly<Record<string, string>> = {},
  hostless = isHostlessDownloadClientType(rawDraft.clientType),
) {
  const draft = normalizeDownloadClientDraft(rawDraft);
  const normalizedClientType = normalizeDownloadClientType(draft.clientType);
  const descriptorFieldKeys = normalizedConfigFieldKeys(fields);
  const payload: DownloadClientConfigPayloadRecord = {
    ...draft.configValues,
    // A client without a server address takes none of these.
    ...(hostless
      ? {}
      : {
          host: draft.host.trim(),
          port: draft.port.trim(),
          use_ssl: draft.useSsl,
          url_base: draft.urlBase.trim(),
        }),
    remote_path_mappings: draft.remotePathMappings,
    client_type: normalizedClientType,
  };

  if (!descriptorOwnsAnyField(descriptorFieldKeys, ["username", "user_name"])) {
    payload.username = draft.username.trim();
  }
  if (!descriptorOwnsAnyField(descriptorFieldKeys, ["password"])) {
    payload.password = draft.password.trim();
  }
  if (
    isApiKeyDownloadClientType(normalizedClientType) &&
    !descriptorOwnsAnyField(descriptorFieldKeys, [
      "api_key",
      "apiKey",
      "apikey",
    ])
  ) {
    payload.api_key = draft.apiKey.trim();
  }

  const fieldsByKey = configFieldByKey(fields);
  const cleaned = cleanPayloadObject(payload);
  const values = Object.entries(cleaned).map(
    ([key, value]): ProviderConfigValueInput =>
      configValueInput(key, value, fieldsByKey.get(key)),
  );
  const explicitSecretClears = fields
    .filter(
      (field) =>
        field.fieldType === "PASSWORD" &&
        storedSecretKeys.has(field.key) &&
        Object.hasOwn(draft.configValues, field.key) &&
        draft.configValues[field.key] === "",
    )
    .map((field): ProviderConfigValueInput => ({
      key: field.key,
      clearSecret: true,
    }));
  const clearedText = clearedTextConfigValues(
    draft,
    fields,
    new Set(Object.keys(cleaned)),
    savedConfigValues,
  );
  return [...values, ...clearedText, ...explicitSecretClears];
}

export function buildDownloadClientDraftFromRecord(
  record: DownloadClientRecord,
): DownloadClientDraft {
  const baseUrlParts = splitBaseUrlForDraft(record.baseUrl);
  const config = providerConfigValuesToRecord(record.config);

  // Fall back to config JSON fields when baseUrl is absent (e.g. weaver
  // entries that resolve host/port/ssl from config rather than a full URL).
  const host = baseUrlParts.host || readConfigStringValue(config, ["host"]);
  const port = baseUrlParts.port || readConfigStringValue(config, ["port"]);
  const urlBase =
    baseUrlParts.urlBase ||
    readConfigStringValue(config, ["url_base", "urlBase"]);

  return {
    ...DEFAULT_DOWNLOAD_CLIENT_DRAFT,
    name: record.name,
    clientType: normalizeDownloadClientType(record.clientType),
    host,
    port,
    urlBase,
    isEnabled: record.isEnabled,
    proxyConfigId: record.proxyConfigId ?? null,
    apiKey: readConfigStringValue(config, ["api_key", "apiKey", "apikey"]),
    username: readConfigStringValue(config, ["username"]),
    password: "",
    remotePathMappings: readConfigStringValue(config, [
      "remote_path_mappings",
      "remotePathMappings",
    ]),
    configValues: config,
    useSsl: readConfigBooleanValue(
      config,
      ["use_ssl", "useSsl"],
      baseUrlParts.useSsl,
    ),
  };
}

export function buildUrlPreview(draft: DownloadClientDraft): string {
  return buildDownloadClientBaseUrl(draft);
}

export function buildWeaverApiKeyUrl(draft: DownloadClientDraft): string {
  const baseUrl = buildDownloadClientBaseUrl(draft).replace(/\/+$/, "");
  if (!baseUrl) {
    return "";
  }
  return `${baseUrl}${WEAVER_API_KEY_SETUP_PATH}`;
}
