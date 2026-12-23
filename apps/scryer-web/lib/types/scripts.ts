export type ScriptLanguageValue =
  "SHELL" | "PYTHON" | "POWERSHELL" | "BATCH" | "GO";

export const SCRIPT_LANGUAGES: readonly ScriptLanguageValue[] = [
  "SHELL",
  "PYTHON",
  "POWERSHELL",
  "BATCH",
  "GO",
];

/** What starts a script: an import finishing, or its own schedule. */
export type ScriptTriggerValue = "POST_IMPORT" | "SCHEDULE";

export type ScriptScheduleKindValue =
  "MANUAL" | "INTERVAL" | "DAILY" | "WEEKLY" | "CRON";

export type ScheduleWeekdayValue =
  | "MONDAY"
  | "TUESDAY"
  | "WEDNESDAY"
  | "THURSDAY"
  | "FRIDAY"
  | "SATURDAY"
  | "SUNDAY";

export const SCHEDULE_WEEKDAYS: readonly ScheduleWeekdayValue[] = [
  "MONDAY",
  "TUESDAY",
  "WEDNESDAY",
  "THURSDAY",
  "FRIDAY",
  "SATURDAY",
  "SUNDAY",
];

/**
 * A script's schedule, the shape of both `ScriptScheduleInput` and
 * `ScriptSchedulePayload`. Only the fields the kind uses are meaningful.
 */
export type ScriptSchedule = {
  kind: ScriptScheduleKindValue;
  everySeconds: number | null;
  /** Local wall-clock time as `HH:MM`. */
  timeLocal: string | null;
  days: ScheduleWeekdayValue[] | null;
  expression: string | null;
};

export type ScriptScheduleValidation = {
  valid: boolean;
  error: string | null;
  description: string | null;
  nextRuns: string[];
};

export type ScriptInterpreterSettings = {
  python: string | null;
  powershell: string | null;
  batch: string | null;
  go: string | null;
};

export type ScriptInterpreterStatusValue =
  "AVAILABLE" | "NOT_FOUND" | "UNSUPPORTED_PLATFORM";

/** One script language's interpreter as the server's host sees it. */
export type ScriptInterpreterAvailability = {
  language: ScriptLanguageValue;
  command: string;
  status: ScriptInterpreterStatusValue;
  resolvedPath: string | null;
};

/** Which script languages the server's host can run. */
export type ScriptInterpreterAvailabilityReport = {
  containerized: boolean;
  interpreters: ScriptInterpreterAvailability[];
};

export type PostProcessingScript = {
  id: string;
  name: string;
  description: string;
  scriptType: string;
  scriptContent: string;
  appliedFacets: string[];
  /** The stored facets cannot be read, so the empty list is not every facet. */
  facetsUnreadable: boolean;
  executionMode: string;
  timeoutSecs: number;
  priority: number;
  enabled: boolean;
  debug: boolean;
  language: ScriptLanguageValue;
  trigger: ScriptTriggerValue;
  schedule: ScriptSchedule | null;
  runOnStartup: boolean;
  scheduleDescription: string | null;
  createdAt: string;
  updatedAt: string;
};

export type PostProcessingScriptRun = {
  id: string;
  scriptId: string;
  scriptName: string;
  titleId: string | null;
  titleName: string | null;
  facet: string | null;
  filePath: string | null;
  status: string;
  exitCode: number | null;
  stdoutTail: string | null;
  stderrTail: string | null;
  durationMs: number | null;
  startedAt: string;
  completedAt: string | null;
};

export type PostProcessingScriptDraft = {
  name: string;
  description: string;
  scriptType: string;
  scriptContent: string;
  /** The other script type's text; only `scriptContent` is ever saved. */
  parkedScriptContent: string;
  appliedFacets: string[];
  /** The stored facets cannot be read, so the empty list is not every facet. */
  facetsUnreadable: boolean;
  executionMode: string;
  timeoutSecs: number;
  priority: number;
  enabled: boolean;
  debug: boolean;
  language: ScriptLanguageValue;
  trigger: ScriptTriggerValue;
  schedule: ScriptSchedule | null;
  runOnStartup: boolean;
};
