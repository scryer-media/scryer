import { PUBLIC_ERROR_REASON_CODES } from "./public-error-reason-codes.ts";
import { AVAILABLE_LANGUAGES, t, loadLocaleDictionary } from "../i18n/index.ts";
import { MEDIA_FILES_REFUSAL_KEYS } from "../utils/media-files-refusal-keys.ts";
import { formatByteCount } from "../utils/byte-size.ts";
import test from "node:test";
import assert from "node:assert/strict";

import {
  ERROR_REASON_KEYS,
  isLostWarmupSessionError,
  hasGraphQlErrorReason,
  graphQlErrorNumberExtension,
  isMfaStepUpRequiredError,
  normalizeGraphQlErrorMessage,
  userFacingGraphQlErrorMessage,
} from "./error-message.ts";

function coded(
  reason: string,
  code = "VALIDATION_ERROR",
  message = "This sentence was reworded",
) {
  return { graphQLErrors: [{ message, extensions: { code, reason } }] };
}

test("manual blocklist refusal preserves a localized explanation", async () => {
  const error = coded("INTEGRATION_DOWNLOAD_NOT_GRABBED");
  assert.equal(
    userFacingGraphQlErrorMessage(error, "Failed"),
    "This download has no verified Scryer grab history. It was not blocklisted or deleted, and no replacement search was requested.",
  );
  await loadLocaleDictionary("rus");
  assert.equal(
    userFacingGraphQlErrorMessage(error, "Failed", (key, values) =>
      t(key, "rus", values),
    ),
    "У загрузки нет подтверждённой истории добавления Scryer. Релиз не заблокирован, данные не удалены, повторный поиск не запрошен.",
  );
});

test("metadata gateway clock skew uses its translated reason, not server text", async () => {
  const error = coded("METADATA_GATEWAY_CLOCK_SKEW");
  assert.equal(
    userFacingGraphQlErrorMessage(error, "Failed"),
    "Scryer cannot connect to the metadata gateway because your system clock is off by more than 5 minutes. Synchronize your system clock and restart Scryer.",
  );
  for (const language of [
    "fra",
    "deu",
    "spa",
    "ita",
    "por",
    "kor",
    "zho",
    "zh-HK",
    "zh-TW",
    "jpn",
    "rus",
    "nld",
    "ces",
    "dan",
    "ell",
    "fin",
    "hun",
    "nor",
    "pol",
    "ron",
    "srp",
    "swe",
    "tur",
    "ukr",
  ]) {
    await loadLocaleDictionary(language);
    const translated = userFacingGraphQlErrorMessage(
      error,
      "Failed",
      (key, values) => t(key, language, values),
    );
    assert.notEqual(translated, "This sentence was reworded");
    assert.notEqual(translated, userFacingGraphQlErrorMessage(error, "Failed"));
    assert.ok(translated.includes("Scryer"));
  }
  assert.equal(
    hasGraphQlErrorReason(
      error,
      "METADATA_GATEWAY_CLOCK_SKEW",
      "VALIDATION_ERROR",
    ),
    true,
  );
  assert.equal(
    hasGraphQlErrorReason(
      coded("OTHER_AUTH_FAILURE"),
      "METADATA_GATEWAY_CLOCK_SKEW",
      "VALIDATION_ERROR",
    ),
    false,
  );
});

test("initial authentication refusals use localized codes rather than server wording", async () => {
  await loadLocaleDictionary("fr");
  assert.equal(
    userFacingGraphQlErrorMessage(
      coded("INITIAL_AUTH_CODE_INVALID"),
      "Failed",
      (key, values) => t(key, "fr", values),
    ),
    "Saisissez le code de configuration affiché dans la console du serveur ou, sur l’application de bureau, dans logs/console.log du dossier de données de Scryer.",
  );
  assert.equal(
    userFacingGraphQlErrorMessage(
      coded("INITIAL_AUTH_ALREADY_COMPLETED"),
      "Failed",
    ),
    "Authentication setup has already been completed. Refresh to continue.",
  );
});

test("a missing-drive refusal names the folder and the drive from its facts", () => {
  const refusal = (facts: Record<string, unknown>) => ({
    graphQLErrors: [
      {
        message: "server sentence",
        extensions: {
          code: "VALIDATION_ERROR",
          reason: "FOLDER_OWNERSHIP_TITLE_FOLDER_NO_EXISTING_ANCESTOR",
          ...facts,
        },
      },
    ],
  });
  assert.equal(
    userFacingGraphQlErrorMessage(
      refusal({
        titleFolder: "O:\\Videos\\Movies\\Fixture (1992)",
        missingDrive: "O:\\",
      }),
      "Failed",
    ),
    "Title folder O:\\Videos\\Movies\\Fixture (1992) cannot be reached: drive or volume O:\\ is missing.",
  );
  for (const facts of [
    {},
    { titleFolder: "/Videos/Fixture" },
    { missingDrive: 7 },
  ]) {
    assert.equal(
      userFacingGraphQlErrorMessage(refusal(facts), "Failed"),
      "The drive or volume of the title folder is missing.",
    );
  }
});

test("a Weaver version refusal names the required and reported versions from its facts", () => {
  const refusal = (facts: Record<string, unknown>) => ({
    graphQLErrors: [
      {
        message: "server sentence",
        extensions: {
          code: "VALIDATION_ERROR",
          reason: "ACQUISITION_WEAVER_VERSION_UNSUPPORTED",
          ...facts,
        },
      },
    ],
  });
  assert.equal(
    userFacingGraphQlErrorMessage(
      refusal({ requiredVersion: "0.17.6", reportedVersion: "0.17.5" }),
      "Failed",
    ),
    "Torrents need Weaver 0.17.6 or newer; this Weaver reports version 0.17.5.",
  );
  for (const facts of [
    {},
    { requiredVersion: "0.17.6" },
    { reportedVersion: 5 },
  ]) {
    assert.equal(
      userFacingGraphQlErrorMessage(refusal(facts), "Failed"),
      "This Weaver is too old for torrents. Update Weaver to use it for torrents.",
    );
  }
});

test("an unreachable download-client folder names the folder from its facts", () => {
  const refusal = (facts: Record<string, unknown>) => ({
    graphQLErrors: [
      {
        message: "server sentence",
        extensions: {
          code: "VALIDATION_ERROR",
          reason: "INTEGRATION_DOWNLOAD_CLIENT_FOLDER_UNREACHABLE",
          ...facts,
        },
      },
    ],
  });
  assert.equal(
    userFacingGraphQlErrorMessage(
      refusal({ fieldKey: "watch_folder", folder: "/fixture/watch" }),
      "Failed",
    ),
    "The folder /fixture/watch in the download client's settings cannot be used. Check that it is the full path of an existing folder that Scryer can access.",
  );
  for (const facts of [{}, { folder: "" }, { folder: 7 }]) {
    assert.equal(
      userFacingGraphQlErrorMessage(refusal(facts), "Failed"),
      "A folder in the download client's settings cannot be used. Check that it is the full path of an existing folder that Scryer can access.",
    );
  }
});

test("a download-client folder behind a link names the path to enter from its facts", () => {
  const refusal = (facts: Record<string, unknown>) => ({
    graphQLErrors: [
      {
        message: "server sentence",
        extensions: {
          code: "VALIDATION_ERROR",
          reason: "INTEGRATION_DOWNLOAD_CLIENT_FOLDER_BEHIND_LINK",
          ...facts,
        },
      },
    ],
  });
  assert.equal(
    userFacingGraphQlErrorMessage(
      refusal({
        fieldKey: "watch_folder",
        folder: "/fixture/watch",
        link: "/fixture/watch",
        realPath: "/fixture/real",
      }),
      "Failed",
    ),
    "A folder in the download client's settings is a link, or is reached through one. Enter this path instead: /fixture/real",
  );
  for (const facts of [{}, { realPath: "" }, { realPath: 7 }]) {
    assert.equal(
      userFacingGraphQlErrorMessage(refusal(facts), "Failed"),
      "A folder in the download client's settings is a link, or is reached through one. Enter the real path the link leads to.",
    );
  }
});

test("a payload too large for a download client names the client and both sizes", () => {
  const refusal = (facts: Record<string, unknown>) => ({
    graphQLErrors: [
      {
        message: "server sentence",
        extensions: {
          code: "VALIDATION_ERROR",
          reason: "DOWNLOAD_SUBMIT_PAYLOAD_TOO_LARGE_FOR_CLIENT",
          ...facts,
        },
      },
    ],
  });
  const facts = {
    clientName: "Seedbox",
    requestBytes: "20971520",
    limitBytes: "17825792",
  };
  assert.equal(
    userFacingGraphQlErrorMessage(refusal(facts), "Failed"),
    `The download client Seedbox cannot take this release: it needs a request of ${formatByteCount(20971520)}, and the limit for this client is ${formatByteCount(17825792)}.`,
  );
  for (const broken of [
    {},
    { ...facts, clientName: "" },
    { ...facts, requestBytes: "many" },
    { ...facts, limitBytes: null },
  ]) {
    assert.equal(
      userFacingGraphQlErrorMessage(refusal(broken), "Failed"),
      "This download client cannot take this release: the request it needs is larger than Scryer sends for this client.",
    );
  }
});

test("held payload refusals use their own copy", () => {
  for (const reason of [
    "PLUGIN_HELD_PAYLOAD_NOT_IMPORTED",
    "PLUGIN_HELD_PAYLOAD_NOT_DECLARED",
  ]) {
    assert.equal(
      userFacingGraphQlErrorMessage(
        {
          graphQLErrors: [
            {
              message: "server sentence",
              extensions: { code: "VALIDATION_ERROR", reason },
            },
          ],
        },
        "Failed",
      ),
      t(`error.reason.${reason}`, "en"),
    );
  }
});

test("password refusals interpolate validated minima and localize missing or malformed facts", async () => {
  await loadLocaleDictionary("fr");
  for (const minLength of [8, 24, "16"]) {
    const error = {
      graphQLErrors: [
        {
          message: "server requirement",
          extensions: {
            code: "VALIDATION_ERROR",
            reason: "SECURITY_PASSWORD_OUT_OF_RANGE",
            minLength,
          },
        },
      ],
    };
    assert.equal(
      userFacingGraphQlErrorMessage(error, "Failed"),
      `Password must be at least ${minLength} characters.`,
    );
    assert.equal(
      userFacingGraphQlErrorMessage(
        error,
        "Failed",
        (_key, facts) => `Mindestens ${facts?.minLength} Zeichen`,
      ),
      `Mindestens ${minLength} Zeichen`,
    );
  }
  for (const minLength of [
    undefined,
    null,
    true,
    "",
    "eight",
    0,
    -1,
    1.5,
    Infinity,
    "8e2",
  ]) {
    const error = {
      graphQLErrors: [
        {
          message: "Password must have the configured minimum",
          extensions: {
            code: "VALIDATION_ERROR",
            reason: "SECURITY_PASSWORD_OUT_OF_RANGE",
            minLength,
          },
        },
      ],
    };
    assert.equal(
      userFacingGraphQlErrorMessage(error, "Failed"),
      "Password does not meet the configured length requirement.",
    );
    assert.equal(
      userFacingGraphQlErrorMessage(error, "Failed", (key, values) =>
        t(key, "fr", values),
      ),
      "Le mot de passe ne respecte pas la longueur requise par la configuration.",
    );
  }
});

test("missing titles use their reason even after the sentence changes", () => {
  assert.equal(
    userFacingGraphQlErrorMessage(
      coded("TITLE_NOT_FOUND", "NOT_FOUND"),
      "Failed",
    ),
    "Title not found.",
  );
  assert.equal(
    userFacingGraphQlErrorMessage(
      new Error("not found: title missing-id"),
      "Failed",
    ),
    "not found: title missing-id",
  );
});

test("normalizeGraphQlErrorMessage strips GraphQL validation prefixes", () => {
  assert.equal(
    normalizeGraphQlErrorMessage(
      "[GraphQL] validation: no download client enabled for library movie_default_library",
    ),
    "no download client enabled for library movie_default_library",
  );
});

test("uncoded prose is display cleanup only", () => {
  assert.equal(
    normalizeGraphQlErrorMessage("[GraphQL] repository: validation: old words"),
    "repository: validation: old words",
  );
});

test("normalizeGraphQlErrorMessage strips plain GraphQL prefixes", () => {
  assert.equal(
    normalizeGraphQlErrorMessage(
      "[GraphQL] enable TOTP for your account before requiring TOTP for system configuration",
    ),
    "enable TOTP for your account before requiring TOTP for system configuration",
  );
});

test("expired release candidates use a reason rather than JWT diagnostic text", () => {
  assert.equal(
    userFacingGraphQlErrorMessage(
      coded("RELEASE_TOKEN_EXPIRED", "UNAUTHORIZED"),
      "queue failed",
    ),
    "Search results expired, please search again",
  );
});

test("other token errors are not described as expired search results", () => {
  for (const message of [
    "unauthorized: invalid release candidate token: InvalidSignature",
    "unauthorized: invalid token: ExpiredSignature",
  ]) {
    assert.equal(normalizeGraphQlErrorMessage(message), message);
  }
});

test("configuration verification uses the existing MFA code", () => {
  assert.equal(
    userFacingGraphQlErrorMessage(coded("", "MFA_STEP_UP_REQUIRED"), "Failed"),
    "Settings verification expired. Enter an authenticator code to continue.",
  );
});

test("known reasons use the current translator and unknown reasons keep their sentence", () => {
  assert.equal(
    userFacingGraphQlErrorMessage(
      coded("TAG_ALREADY_EXISTS"),
      "Failed",
      (key) => `translated:${key}`,
    ),
    "translated:error.tagAlreadyExists",
  );
  assert.equal(
    userFacingGraphQlErrorMessage(coded("FUTURE_UNKNOWN"), "Failed"),
    "This sentence was reworded",
  );
});

test("a search no indexer answered says so instead of an internal error", () => {
  for (const [reason, sentence] of [
    [
      "INDEXER_SEARCH_ALL_FAILED",
      "No selected indexer could answer this search.",
    ],
    [
      "INDEXER_SEARCH_DEFERRED",
      "All selected indexers are cooling down. Try again later.",
    ],
  ] as const) {
    assert.equal(
      userFacingGraphQlErrorMessage(
        coded(reason, "TEMPORARY_UNAVAILABLE"),
        "Failed",
      ),
      sentence,
    );
  }
});

test("network failures are identified by the network field", () => {
  assert.equal(
    userFacingGraphQlErrorMessage(
      { networkError: new Error("different browser wording") },
      "Failed",
    ),
    "Disconnected",
  );
  assert.equal(
    userFacingGraphQlErrorMessage(
      new Error("[Network] Failed to fetch"),
      "Failed",
    ),
    "[Network] Failed to fetch",
  );
});

test("isMfaStepUpRequiredError detects GraphQL extension codes", () => {
  assert.equal(
    isMfaStepUpRequiredError({
      graphQLErrors: [
        {
          message:
            "MFA verification is required before changing system configuration",
          extensions: { code: "MFA_STEP_UP_REQUIRED" },
        },
      ],
    }),
    true,
  );
});

test("userFacingGraphQlErrorMessage passes plain Error.message through", () => {
  assert.equal(
    userFacingGraphQlErrorMessage(new Error("queue failed"), "fallback"),
    "queue failed",
  );
});

test("userFacingGraphQlErrorMessage normalizes prefixed Error.message values", () => {
  assert.equal(
    userFacingGraphQlErrorMessage(
      new Error(
        "[GraphQL] enable TOTP for your account before requiring TOTP for system configuration",
      ),
      "fallback",
    ),
    "enable TOTP for your account before requiring TOTP for system configuration",
  );
});

test("userFacingGraphQlErrorMessage uses fallback when no message exists", () => {
  assert.equal(
    userFacingGraphQlErrorMessage({ graphQLErrors: [] }, "queue failed"),
    "queue failed",
  );
});

test("queue validation failure normalizes into the global status text", () => {
  const message = userFacingGraphQlErrorMessage(
    {
      graphQLErrors: [
        {
          message:
            "[GraphQL] validation: no download client enabled for library movie_default_library",
        },
      ],
    },
    "queue failed",
  );

  assert.equal(
    message,
    "no download client enabled for library movie_default_library",
  );
});

test("GraphQL internal errors mask repository details and include the reference id", () => {
  const message = userFacingGraphQlErrorMessage(
    {
      graphQLErrors: [
        {
          message:
            "[GraphQL] repository: metadata gateway request failed (502 Bad Gateway): <!DOCTYPE html><html><body>Bad gateway</body></html>",
          extensions: { code: "INTERNAL_ERROR", errorId: "err-123" },
        },
      ],
    },
    "metadata search failed",
  );

  assert.equal(message, "Internal server error. Reference ID: err-123");
});

test("every known public reason has a real base localization entry", () => {
  for (const [reason, key] of Object.entries(ERROR_REASON_KEYS)) {
    assert.notEqual(t(key, "eng"), key, `${reason} has no base copy`);
    assert.ok(
      PUBLIC_ERROR_REASON_CODES.get(reason)?.length,
      `${reason} has no coarse-code contract`,
    );
  }
});

test("reworded conditions drive scan, import, tag, and rule decisions", () => {
  for (const reason of [
    "LIBRARY_SCAN_ALREADY_RUNNING",
    "EXTERNAL_IMPORT_SESSION_GONE",
    "TAG_ALREADY_EXISTS",
    "RULE_PACK_UP_TO_DATE",
    "RULE_TARGETS_PERSON",
  ]) {
    const code =
      reason === "EXTERNAL_IMPORT_SESSION_GONE"
        ? "NOT_FOUND"
        : "VALIDATION_ERROR";
    assert.equal(
      hasGraphQlErrorReason(coded(reason, code), reason, code),
      true,
    );
    assert.equal(
      hasGraphQlErrorReason(coded(reason, "PLUGIN_FAILED"), reason, code),
      false,
    );
    assert.equal(hasGraphQlErrorReason(new Error(reason), reason, code), false);
  }
  assert.equal(
    isLostWarmupSessionError(
      coded("EXTERNAL_IMPORT_SESSION_GONE", "NOT_FOUND"),
    ),
    true,
  );
  assert.equal(isLostWarmupSessionError(new Error("no warmup session")), false);
});

test("public account-link failures never recover private relationship detail", () => {
  const error = coded(
    "EXTERNAL_ACCOUNT_LINK_FAILED",
    "REQUEST_CONFLICT",
    "Jellyfin account could not be linked",
  );
  assert.equal(
    userFacingGraphQlErrorMessage(error, "Failed"),
    "The external account could not be linked.",
  );
});

test("a reason never changes its broad error family", () => {
  assert.equal(
    userFacingGraphQlErrorMessage(
      coded("TAG_ALREADY_EXISTS", "REPOSITORY_ERROR"),
      "Failed",
    ),
    "This sentence was reworded",
  );
  assert.equal(
    userFacingGraphQlErrorMessage(
      coded("PLUGIN_AUTH_FAILED", "VALIDATION_ERROR"),
      "Failed",
    ),
    "This sentence was reworded",
  );
  assert.notEqual(
    userFacingGraphQlErrorMessage(
      coded("PLUGIN_AUTH_FAILED", "PLUGIN_FAILED"),
      "Failed",
    ),
    "This sentence was reworded",
  );
});

test("behavior helpers require the expected broad code and reason together", () => {
  assert.equal(
    isLostWarmupSessionError(
      coded("EXTERNAL_IMPORT_SESSION_GONE", "PLUGIN_FAILED"),
    ),
    false,
  );
  assert.equal(
    isLostWarmupSessionError(
      coded("EXTERNAL_IMPORT_SESSION_GONE", "VALIDATION_ERROR"),
    ),
    false,
  );
  const countError = (code: string) => ({
    graphQLErrors: [
      {
        message: "arbitrary",
        extensions: {
          code,
          reason: "LIFECYCLE_ARM_COUNT_MISMATCH",
          currentCount: 12,
        },
      },
    ],
  });
  assert.equal(
    graphQlErrorNumberExtension(
      countError("PLUGIN_FAILED"),
      "VALIDATION_ERROR",
      "LIFECYCLE_ARM_COUNT_MISMATCH",
      "currentCount",
    ),
    null,
  );
  assert.equal(
    graphQlErrorNumberExtension(
      countError("VALIDATION_ERROR"),
      "VALIDATION_ERROR",
      "LIFECYCLE_ARM_COUNT_MISMATCH",
      "currentCount",
    ),
    12,
  );
  for (const code of ["VALIDATION_ERROR", "PLUGIN_FAILED", "UNKNOWN_FAMILY"])
    assert.equal(
      userFacingGraphQlErrorMessage(coded("TITLE_NOT_FOUND", code), "Failed"),
      "This sentence was reworded",
    );
  assert.equal(
    userFacingGraphQlErrorMessage(
      coded("RELEASE_TOKEN_EXPIRED", "NOT_FOUND"),
      "Failed",
    ),
    "This sentence was reworded",
  );
});

test("folder conflict refusals use stable reasons when server sentences change", () => {
  for (const reason of [
    "LOCATION_CONFLICT_PLAN_CHANGED",
    "LOCATION_CONFLICT_PERMANENT_CONFIRMATION_REQUIRED",
    "LOCATION_CONFLICT_FILE_CHANGED",
  ]) {
    const translate = (key: string) => `translated:${key}`;
    assert.equal(
      userFacingGraphQlErrorMessage(
        coded(reason, "VALIDATION_ERROR", "changed sentence"),
        "fallback",
        translate,
      ),
      `translated:error.reason.${reason}`,
    );
    assert.equal(
      hasGraphQlErrorReason(coded(reason), reason, "VALIDATION_ERROR"),
      true,
    );
    assert.equal(
      hasGraphQlErrorReason(
        coded(reason, "INTERNAL_ERROR"),
        reason,
        "VALIDATION_ERROR",
      ),
      false,
    );
  }
});

test("a refused disc pick shows the disc's own reason, not the server sentence", async () => {
  for (const reason of [
    "IMPORT_DISC_TITLE_ALREADY_PLACED",
    "IMPORT_DISC_OTHER_TITLE_QUEUED",
  ]) {
    const expected = t(`error.reason.${reason}`, "eng");
    assert.notEqual(expected, `error.reason.${reason}`);
    assert.equal(
      userFacingGraphQlErrorMessage(coded(reason), "Failed"),
      expected,
    );
    await loadLocaleDictionary("deu");
    assert.equal(
      userFacingGraphQlErrorMessage(coded(reason), "Failed", (key) =>
        t(key, "deu"),
      ),
      t(`error.reason.${reason}`, "deu"),
    );
  }
});

test("media review conditions translate in every supported language without parsing prose", async () => {
  const reasons = [
    "MEDIA_UNVERIFIED_REPLACEMENT",
    "MEDIA_REFERENCES_REQUIRE_REVIEW",
    "MEDIA_PROBE_IO_FAILED",
    "MEDIA_PROBE_MALFORMED",
    "MEDIA_PROBE_ENCRYPTED",
  ];
  for (const language of [
    "eng",
    "fra",
    "deu",
    "spa",
    "ita",
    "por",
    "kor",
    "zho",
    "zh-HK",
    "zh-TW",
    "jpn",
    "rus",
    "nld",
    "ces",
    "dan",
    "ell",
    "fin",
    "hun",
    "nor",
    "pol",
    "ron",
    "srp",
    "swe",
    "tur",
    "ukr",
  ]) {
    await loadLocaleDictionary(language);
    for (const reason of reasons) {
      const key = `error.reason.${reason}`;
      const expected = t(key, language);
      assert.notEqual(expected, key);
      assert.equal(
        userFacingGraphQlErrorMessage(coded(reason), "Failed", (key) =>
          t(key, language),
        ),
        expected,
      );
      assert.equal(
        userFacingGraphQlErrorMessage(
          coded(reason, "REPOSITORY_ERROR"),
          "Failed",
        ),
        "This sentence was reworded",
      );
    }
  }
});

test("a missing per-run maximum names the delete actions that need it", () => {
  const refusal = (destructiveActions: unknown) => ({
    graphQLErrors: [
      {
        message: "server sentence",
        extensions: {
          code: "VALIDATION_ERROR",
          reason: "LIFECYCLE_RULE_MAX_TITLES_PER_RUN_REQUIRED",
          destructiveActions,
        },
      },
    ],
  });
  assert.equal(
    userFacingGraphQlErrorMessage(
      refusal(["delete_files", "delete_title", "delete_shelf"]),
      "Failed",
    ),
    "Set titles per run. These actions of the rule need it: Delete files, Delete title and files, delete_shelf.",
  );
  for (const destructiveActions of [undefined, [], [3], "delete_files"]) {
    assert.equal(
      userFacingGraphQlErrorMessage(refusal(destructiveActions), "Failed"),
      "Set titles per run: this rule can delete.",
    );
  }
});

test("a proxy an SSH transcode host uses names the host from the facts", () => {
  const error = {
    graphQLErrors: [
      {
        message:
          "validation: proxy config is how 2 SSH transcode host(s) are reached",
        extensions: {
          code: "VALIDATION_ERROR",
          reason: "INTEGRATION_PROXY_CONFIG_USED_BY_TRANSCODE_SSH_HOSTS",
          hostName: "Render box",
          hostCount: "2",
        },
      },
    ],
  };
  assert.equal(
    userFacingGraphQlErrorMessage(error, "Failed"),
    "The SSH transcode host Render box is reached through this proxy. Pick another proxy for it, or remove it, first.",
  );
  assert.equal(
    userFacingGraphQlErrorMessage(
      coded("INTEGRATION_PROXY_CONFIG_USED_BY_ENABLED_TRANSCODE_SSH_HOSTS"),
      "Failed",
    ),
    "Enabled SSH transcode hosts are reached through this proxy.",
  );
});

test("each media files refusal translates from its code in every language", async () => {
  const refusals = Object.entries(MEDIA_FILES_REFUSAL_KEYS);
  assert.equal(refusals.length, 6);
  for (const { code } of AVAILABLE_LANGUAGES) {
    await loadLocaleDictionary(code);
    for (const [reason, key] of refusals) {
      const expected = t(key, code);
      assert.notEqual(expected, key, `${code}: ${key}`);
      assert.equal(
        userFacingGraphQlErrorMessage(coded(reason), "Failed", (wanted) =>
          t(wanted, code),
        ),
        expected,
      );
    }
  }
});
