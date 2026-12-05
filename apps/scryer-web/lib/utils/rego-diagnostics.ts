import { regoCodeAt } from "./rego-lexical.ts";

// Match the backend package/import insertion without inventing positions.
export function regoSourceLine(source: string, compiledLine: number): number {
  const lines = source.split("\n");
  const packageIndex = lines.findIndex((line) =>
    line.trim().startsWith("package "),
  );
  const hasImport = lines.some((line) => line.trim() === "import rego.v1");
  let line = compiledLine - (packageIndex < 0 ? 1 : 0);
  if (!hasImport && line > (packageIndex < 0 ? 0 : packageIndex + 1)) line--;
  return line;
}

export type RuleValidationDiagnostic = {
  code: string;
  message: string;
  line?: number | null;
  column?: number | null;
  path?: string | null;
};
export type RegoValidationResult = {
  valid: boolean;
  errors: string[];
  diagnostics?: RuleValidationDiagnostic[];
  /// Findings that never block saving. Lifecycle and request validation
  /// send them.
  warnings?: RuleValidationDiagnostic[];
  unavailable?: boolean;
};
export type RegoDiagnostic = { line: number; column: number; message: string };

const DIAGNOSTIC_KEYS: Readonly<Record<string, string>> = {
  RULE_UNKNOWN_INPUT_PATH: "error.ruleUnknownInputPath",
  RULE_DYNAMIC_INPUT_PATH: "error.ruleDynamicInputPath",
  RULE_PACKAGE_REQUIRED: "error.rulePackageRequired",
  RULE_INPUT_IMPORT_UNSUPPORTED: "error.ruleInputImportUnsupported",
  RULE_MATCH_REQUIRED: "error.ruleMatchRequired",
  RULE_VOTE_REQUIRED: "error.ruleVoteRequired",
  RULE_TARGETS_PERSON: "error.ruleTargetsPerson",
  RULE_ACTION_VALUE_NOT_LITERAL: "error.ruleActionValueNotLiteral",
  RULE_ACTION_VALUE_INVALID: "error.ruleActionValueInvalid",
  RULE_ACTION_UNKNOWN_QUALITY_PROFILE: "error.ruleActionUnknownQualityProfile",
  RULE_ACTION_UNDEFINED_TAG: "error.ruleActionUndefinedTag",
  RULE_HOST_HELPER_REDEFINED: "error.ruleHostHelperRedefined",
  RULE_UNREFERENCED_RULE: "error.ruleUnreferencedRule",
  RULE_ACTION_REQUIRED: "error.ruleActionRequired",
  RULE_ACTION_HEAD_FUNCTION: "error.ruleActionHeadFunction",
  RULE_FOREIGN_DATA_REFERENCE: "error.ruleForeignDataReference",
  RULE_WITH_TARGET_NOT_ALLOWED: "error.ruleWithTargetNotAllowed",
  RULE_HEAD_DEFINED_AS_FUNCTION: "error.ruleHeadDefinedAsFunction",
  RULE_QUALITY_PROFILE_UNKNOWN: "error.ruleQualityProfileUnknown",
  RULE_QUALITY_PROFILE_AMBIGUOUS: "error.ruleQualityProfileAmbiguous",
  RULE_ADDED_QUALITY_PROFILE_UNKNOWN: "error.ruleAddedQualityProfileUnknown",
  RULE_ADDED_QUALITY_PROFILE_AMBIGUOUS:
    "error.ruleAddedQualityProfileAmbiguous",
  RULE_MONITOR_UNSUPPORTED: "error.ruleMonitorUnsupported",
  RULE_AUDIO_LANGUAGE_UNKNOWN: "error.ruleAudioLanguageUnknown",
  RULE_MIXES_REPORT_AND_REQUEST_HEADS: "error.ruleMixesReportAndRequestHeads",
  // Lifecycle's live checks, reported by validation and by a refused save.
  CATALOG_NOT_DEFINED_TAG: "error.reason.CATALOG_NOT_DEFINED_TAG",
  LIFECYCLE_QUALITY_PROFILE_NOT_FOUND:
    "error.reason.LIFECYCLE_QUALITY_PROFILE_NOT_FOUND",
  LIFECYCLE_MOVE_LIBRARY_NOT_FOUND:
    "error.reason.LIFECYCLE_MOVE_LIBRARY_NOT_FOUND",
  LIFECYCLE_MOVE_LIBRARY_FACET_MISMATCH:
    "error.reason.LIFECYCLE_MOVE_LIBRARY_FACET_MISMATCH",
  LIFECYCLE_MOVE_ROOT_NOT_FOUND: "error.reason.LIFECYCLE_MOVE_ROOT_NOT_FOUND",
};

/** Compiler-owned diagnostics keep their detail; owned conditions use i18n. */
export function regoDiagnosticMessage(
  diagnostic: RuleValidationDiagnostic,
  translate: (
    key: string,
    values?: Record<string, string | number | boolean | null | undefined>,
  ) => string,
): string {
  const key = DIAGNOSTIC_KEYS[diagnostic.code];
  return key
    ? translate(key, { path: diagnostic.path ?? "" })
    : diagnostic.message;
}

export function regoDiagnostics(
  source: string,
  result: RegoValidationResult | null,
  translate?: Parameters<typeof regoDiagnosticMessage>[1],
): RegoDiagnostic[] {
  if (!result || result.valid || result.unavailable) return [];
  return (result.diagnostics ?? []).flatMap((diagnostic) => {
    const { path } = diagnostic;
    const message = translate
      ? regoDiagnosticMessage(diagnostic, translate)
      : diagnostic.message;
    if (diagnostic.line && diagnostic.column) {
      const line = regoSourceLine(source, diagnostic.line);
      const column = diagnostic.column;
      if (line > 0 && line <= source.split("\n").length && column > 0)
        return [
          { line, column, message: formatRegoValidationError(message, source) },
        ];
      return [];
    }
    if (!path) return [];
    const index = source.indexOf(path);
    if (
      index < 0 ||
      source.indexOf(path, index + 1) >= 0 ||
      !regoCodeAt(source, index)
    )
      return [];
    const before = source.slice(0, index);
    return [
      {
        line: before.split("\n").length,
        column: index - before.lastIndexOf("\n"),
        message,
      },
    ];
  });
}

function diagnosticRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** Save and validate mutations share the same structured diagnostic boundary. */
export function graphQlRuleValidationResult(
  error: unknown,
  message: string,
): RegoValidationResult {
  const diagnostics: RuleValidationDiagnostic[] = [];
  if (diagnosticRecord(error) && Array.isArray(error.graphQLErrors)) {
    for (const entry of error.graphQLErrors) {
      if (
        !diagnosticRecord(entry) ||
        !diagnosticRecord(entry.extensions) ||
        entry.extensions.code !== "VALIDATION_ERROR"
      )
        continue;
      const values = entry.extensions.diagnostics;
      if (Array.isArray(values)) {
        for (const value of values) {
          if (
            !diagnosticRecord(value) ||
            typeof value.code !== "string" ||
            typeof value.message !== "string"
          )
            continue;
          const coordinate = (v: unknown) =>
            typeof v === "number" && Number.isSafeInteger(v) && v > 0
              ? v
              : null;
          diagnostics.push({
            code: value.code,
            message: value.message,
            line: coordinate(value.line),
            column: coordinate(value.column),
            path: typeof value.path === "string" ? value.path : null,
          });
        }
      }
      if (
        !Array.isArray(values) &&
        typeof entry.extensions.reason === "string"
      ) {
        diagnostics.push({ code: entry.extensions.reason, message });
      }
    }
  }
  return { valid: false, errors: [message], diagnostics };
}

function adjustRegoErrorLocations(text: string, source: string): string {
  return text.replace(
    /(\S+\.rego:)(\d+)(:\d+)/g,
    (_, prefix: string, lineText: string, suffix: string) => {
      const line = Number.parseInt(lineText, 10);
      return Number.isFinite(line)
        ? `${prefix}${regoSourceLine(source, line)}${suffix}`
        : `${prefix}${lineText}${suffix}`;
    },
  );
}

export function formatRegoValidationError(
  error: string,
  source: string,
): string {
  const normalized = error.replace(/\r\n/g, "\n").trim();
  if (normalized.includes("\n")) {
    return adjustRegoErrorLocations(normalized, source).replace(
      /^(\s*)(\d+)(\s+\|)/gm,
      (match, prefix: string, lineText: string, suffix: string) => {
        const line = Number.parseInt(lineText, 10);
        return Number.isFinite(line)
          ? `${prefix}${regoSourceLine(source, line)}${suffix}`
          : match;
      },
    );
  }

  const parts = normalized.split(/\s+\|\s+/);
  if (parts.length < 4) {
    return normalized;
  }

  const [location, lineNumber, sourceText, ...hintParts] = parts;
  const rawLine = Number.parseInt(lineNumber, 10);
  const visibleLineNumber = Number.isFinite(rawLine)
    ? String(regoSourceLine(source, rawLine))
    : lineNumber;
  const gutterWidth = Math.max(visibleLineNumber.length, 1);
  const columnMatch = location.match(/:(\d+):(\d+)(?:\D*$|$)/);
  const column = columnMatch ? Number.parseInt(columnMatch[2] ?? "", 10) : null;
  const hint = hintParts.join(" | ").trim();
  const visibleLocation = adjustRegoErrorLocations(location.trim(), source);
  const locationMatch = visibleLocation.match(/^(.*?:)\s*(-->\s+.+)$/);
  const locationLines = locationMatch
    ? [locationMatch[1], locationMatch[2]]
    : [visibleLocation];
  const pointerErrorMatch = hint.match(
    /^(\^+)\s+((?:error|warning|note):\s*.+)$/,
  );
  const pointerMarker = pointerErrorMatch?.[1] ?? hint;
  const trailingDiagnostic = pointerErrorMatch?.[2];
  const pointer =
    column && Number.isFinite(column) && pointerMarker.startsWith("^")
      ? `${" ".repeat(Math.max(0, column - 1))}${pointerMarker}`
      : pointerMarker;

  return [
    ...locationLines,
    `${" ".repeat(gutterWidth)} |`,
    `${visibleLineNumber.padStart(gutterWidth)} | ${sourceText.trim()}`,
    `${" ".repeat(gutterWidth)} | ${pointer}`,
    trailingDiagnostic,
  ]
    .filter((line): line is string => Boolean(line))
    .join("\n");
}
