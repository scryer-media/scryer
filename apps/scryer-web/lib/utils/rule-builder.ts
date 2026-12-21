/// The simple rule builder writes a rule's Rego for an operator who never
/// writes Rego. Everything that differs between rule families lives in a
/// schema: which input fields a condition can read, how each comparison is
/// written, which outputs a rule can declare and how they combine. The model
/// is what the builder edits and what the server stores beside the rule; the
/// source generated from it is what actually runs.

export const RULE_BUILDER_MODEL_VERSION = 2;

// ── Model ─────────────────────────────────────────────────────────────

export type RuleBuilderJoin = "ALL" | "ANY";

/// One condition. `field` is a full input path such as `input.facts.tags`;
/// `value` is the text the operator typed, kept as text so the model is
/// exactly what was entered and the generator is the one place that decides
/// whether it can be written. An empty `field` or `operator` is a row the
/// operator has not finished.
export type RuleBuilderCondition = {
  field: string;
  operator: string;
  value: string;
};

/// A chosen output's value: `true` for a flag, the typed text for a text,
/// choice or number output, a list for a list output, and one typed text per
/// part for a structured output.
export type RuleBuilderOutputValue =
  true | string | string[] | { [part: string]: string };

/// One action of a family whose schema declares subjects: the subject it acts
/// on, the output it declares ("" until one is picked), and the conditions
/// that apply to it alone, on top of the rule's shared conditions. A row with
/// no subject acts on the family's default subject.
export type RuleBuilderActionRow = {
  subject?: string;
  output: string;
  /// An action whose outputs differ only by a choice, picked before the
  /// choice is made: the outputs' shared `choice.actionLabelKey`. Absent
  /// once `output` names one of them.
  action?: string;
  join: RuleBuilderJoin;
  conditions: RuleBuilderCondition[];
};

/// What the server stores as an opaque JSON document next to the rule. A key
/// present in `outputs` is a chosen output. For a family with subjects,
/// `actions` lists the chosen outputs row by row, and `outputs` holds each
/// row's value under its output id.
export type RuleBuilderModel = {
  version: typeof RULE_BUILDER_MODEL_VERSION;
  family: string;
  join: RuleBuilderJoin;
  conditions: RuleBuilderCondition[];
  outputs: Record<string, RuleBuilderOutputValue>;
  actions?: RuleBuilderActionRow[];
};

// ── Schema ────────────────────────────────────────────────────────────

/// What a comparison takes as its value: nothing, a decimal number, a whole
/// number of days, free text, one of the field's known values, or a set of
/// texts (kept one per line in the condition's value).
export type RuleBuilderConditionValue =
  "none" | "number" | "days" | "text" | "choice" | "text_set";

/// One comparison. `template` is the Rego it writes, one body line per line
/// of the template: `{path}` is the field's input path and `{value}` the
/// value's literal (a number as typed, a set as a Rego set of strings,
/// anything else as a string literal).
export type RuleBuilderOperator = {
  id: string;
  labelKey: string;
  value: RuleBuilderConditionValue;
  template: string;
};

/// How fields of one kind are compared.
export type RuleBuilderKind = { operators: readonly RuleBuilderOperator[] };

export type RuleBuilderChoice = { value: string; labelKey: string };

export type RuleBuilderFieldOverride = {
  /// A kind to use instead of the one the field's contract type maps to.
  kind?: string;
  /// The values a `choice` comparison offers.
  choices?: readonly RuleBuilderChoice[];
  /// Variants whose input carries the field. Absent means every variant.
  variants?: readonly string[];
  /// A catalog the page supplies to pick a `text` comparison's value from,
  /// for a field that holds an id the operator knows by name. Without the
  /// catalog the value is typed in.
  options?: string;
};

/// One contract section a condition can read from.
export type RuleBuilderConditionSource = {
  section: string;
  /// How a field is named in the picker: by its own name, or by its path
  /// below `input.`.
  label: "field" | "path";
  /// Variants whose input carries the section. Absent means every variant.
  variants?: readonly string[];
  /// Fields of the section the builder does not offer.
  exclude?: readonly string[];
  fields?: Readonly<Record<string, RuleBuilderFieldOverride>>;
};

/// Maps a contract type to a kind. The first rule whose type matches (and
/// whose suffix the field name ends with, when it has one) wins; a type no
/// rule maps is not offered.
export type RuleBuilderTypeRule = {
  type: string;
  suffix?: string;
  kind: string;
};

/// Limits a text value must meet. `pattern` is a regular expression the whole
/// value must match; `maxBytes` counts UTF-8 bytes, as the server does.
export type RuleBuilderTextConstraints = {
  maxBytes?: number;
  pattern?: string;
};

export type RuleBuilderOutputPart =
  | ({
      id: string;
      kind: "text";
      labelKey: string;
      placeholderKey?: string;
    } & RuleBuilderTextConstraints)
  | {
      id: string;
      kind: "number";
      labelKey: string;
      placeholderKey?: string;
      min: number;
      max: number;
    };

/// One value a page supplies for an output's catalog: the literal the rule
/// writes, shown as itself, or with a label when the literal is a code.
export type RuleBuilderOptionValue = string | { value: string; label: string };

/// What an output carries. `options` names a catalog the page supplies, which
/// the builder loads only once an output that needs it is chosen. A catalog
/// the page does not supply is typed in as free text instead; the value is
/// written the same way either way.
export type RuleBuilderOutputValueSpec =
  | { kind: "flag" }
  | ({ kind: "text" } & RuleBuilderTextConstraints)
  | ({ kind: "choice"; options: string } & RuleBuilderTextConstraints)
  | { kind: "number"; min: number; max: number }
  | { kind: "number_list"; min: number; max: number; maxItems?: number }
  | ({
      kind: "text_list";
      options?: string;
      maxItems?: number;
    } & RuleBuilderTextConstraints)
  | { kind: "structured"; parts: readonly RuleBuilderOutputPart[] };

/// One output a rule can declare. `template` is the Rego it writes:
/// `{head}` and `{helper}` are the head and helper rule names, `{value}` a
/// text, choice or number value's literal, `{items}` a list's literals joined
/// by commas, `{item}` one list item (with `perItem`, the template is written
/// once per item), and `{part.<id>}` a structured part's literal.
export type RuleBuilderOutput = {
  id: string;
  head: string;
  /// Translated through the normal i18n path. Without a translation the
  /// output is shown by its head.
  labelKey: string;
  /// The action's own name, shared by the same action on every subject, such
  /// as "Delete files" for each level's delete head.
  actionLabelKey?: string;
  /// Help without a translation is left out.
  helpKey?: string | null;
  value: RuleBuilderOutputValueSpec;
  template: string;
  perItem?: boolean;
  destructive?: boolean;
  /// Variants that may declare the output. Absent means every variant.
  variants?: readonly string[];
  /// Outputs this one is never chosen with. Read in both directions.
  conflictsWith?: readonly string[];
  /// Outputs that must be chosen whenever this one is.
  requires?: readonly string[];
  /// For outputs that are one action with a required choice between them:
  /// the action's tag, shared by every output of the action, and this
  /// output's choice.
  choice?: RuleBuilderOutputChoice;
};

export type RuleBuilderOutputChoice = {
  actionLabelKey: string;
  labelKey: string;
};

/// A rule about which outputs a rule chooses. `of` absent means every output.
export type RuleBuilderOutputRule =
  | { rule: "at_least_one"; of?: readonly string[] }
  | { rule: "at_most_one"; of: readonly string[] }
  | { rule: "exactly_one"; of: readonly string[] };

export type RuleBuilderContractField = {
  field: string;
  type: string;
  descKey: string;
  /// Variants whose input carries the field. Absent means every variant.
  scopes?: readonly string[];
  /// Every value the field can hold, when the server fixes the set.
  values?: readonly string[];
  /// The form a text value takes, when the server fixes one: `date` is a
  /// calendar date written `YYYY-MM-DD`.
  format?: "date";
  /// The least and greatest number the field can hold, when it has one.
  min?: number;
  max?: number;
  /// Whether the field only ever holds whole numbers.
  whole?: boolean;
};

export type RuleBuilderContract = {
  sections: readonly {
    path: string;
    fields: readonly RuleBuilderContractField[];
  }[];
};

/// What an action row can act on. `inputPath` is where the subject's own
/// input sits (`input.season`); null for the subject the rule's input is
/// about. `outputs` are the outputs a row on this subject can pick.
export type RuleBuilderSubject = {
  id: string;
  labelKey: string;
  inputPath: string | null;
  outputs: readonly string[];
};

export type RuleBuilderSchema = {
  /// Also the family the server's `ruleBuilderSchema` query is asked for.
  family: string;
  /// Prefix of every element id the builder renders.
  idPrefix: string;
  /// The lines every generated source starts with.
  preamble: string;
  /// The helper rule holding the conditions, which every output refers to.
  helperRule: string;
  contract: RuleBuilderContract;
  conditionSources: readonly RuleBuilderConditionSource[];
  typeRules: readonly RuleBuilderTypeRule[];
  kinds: Readonly<Record<string, RuleBuilderKind>>;
  /// In the order they are listed and written.
  outputs: readonly RuleBuilderOutput[];
  outputRules: readonly RuleBuilderOutputRule[];
  /// Served by families whose actions each pick a subject. A family without
  /// subjects offers its outputs as one checklist.
  subjects?: readonly RuleBuilderSubject[];
  /// Outputs not offered as a new choice. A row that already declares one
  /// keeps it, so a saved rule still shows it and can remove it.
  withheldOutputs?: ReadonlySet<string>;
  labels: {
    outputs: string;
    outputsHelp: string;
    /// Shown on an output the rule's variant cannot declare.
    outputNotInVariant?: string;
  };
};

/// Everything about a family that is not its outputs. The outputs come from
/// the server, so a new action needs no change here.
export type RuleBuilderBaseSchema = Omit<
  RuleBuilderSchema,
  "outputs" | "outputRules" | "subjects"
>;

// ── Served outputs ────────────────────────────────────────────────────

/// The value kinds the server describes an output with. A kind this build
/// does not know is left out of the builder.
export type RuleBuilderServedValueKind =
  "FLAG" | "TEXT" | "CHOICE" | "NUMBER" | "TEXT_LIST" | "NUMBER_LIST";

/// One output as the `ruleBuilderSchema` query describes it.
export type RuleBuilderOutputDescriptor = {
  id: string;
  head: string;
  /// A translation tag, `ruleOutput.<family>.<head>`.
  labelKey: string;
  /// The base action's tag, for an output that is that action on a narrower
  /// subject.
  actionLabelKey?: string | null;
  /// `ruleOutput.<family>.<head>.help`, when the output has help.
  helpKey?: string | null;
  valueKind: string;
  options?: string | null;
  min?: number | null;
  max?: number | null;
  maxItems?: number | null;
  maxBytes?: number | null;
  pattern?: string | null;
  template: string;
  perItem: boolean;
  destructive: boolean;
  /// Null means every variant.
  variants?: readonly string[] | null;
  conflictsWith: readonly string[];
  /// Set on outputs offered as one action with a required choice.
  choice?: RuleBuilderOutputChoice | null;
};

export type RuleBuilderServedOutputRule = {
  rule: string;
  /// Null means every output.
  of?: readonly string[] | null;
};

export type RuleBuilderServedSubject = {
  id: string;
  labelKey: string;
  inputPath?: string | null;
  outputs: readonly string[];
};

/// What the `ruleBuilderSchema` query returns for one family.
export type RuleBuilderSchemaPayload = {
  family: string;
  outputs: readonly RuleBuilderOutputDescriptor[];
  outputRules: readonly RuleBuilderServedOutputRule[];
  subjects?: readonly RuleBuilderServedSubject[] | null;
};

function constraints(descriptor: RuleBuilderOutputDescriptor) {
  return {
    ...(descriptor.maxBytes != null ? { maxBytes: descriptor.maxBytes } : {}),
    ...(descriptor.pattern != null ? { pattern: descriptor.pattern } : {}),
  };
}

function servedValue(
  descriptor: RuleBuilderOutputDescriptor,
): RuleBuilderOutputValueSpec | null {
  switch (descriptor.valueKind) {
    case "FLAG":
      return { kind: "flag" };
    case "TEXT":
      return { kind: "text", ...constraints(descriptor) };
    case "CHOICE":
      // A choice without a catalog can only be typed in.
      return descriptor.options
        ? {
            kind: "choice",
            options: descriptor.options,
            ...constraints(descriptor),
          }
        : { kind: "text", ...constraints(descriptor) };
    case "NUMBER":
      return {
        kind: "number",
        min: descriptor.min ?? Number.MIN_SAFE_INTEGER,
        max: descriptor.max ?? Number.MAX_SAFE_INTEGER,
      };
    case "NUMBER_LIST":
      return {
        kind: "number_list",
        min: descriptor.min ?? Number.MIN_SAFE_INTEGER,
        max: descriptor.max ?? Number.MAX_SAFE_INTEGER,
        ...(descriptor.maxItems != null
          ? { maxItems: descriptor.maxItems }
          : {}),
      };
    case "TEXT_LIST":
      return {
        kind: "text_list",
        ...(descriptor.options ? { options: descriptor.options } : {}),
        ...(descriptor.maxItems != null
          ? { maxItems: descriptor.maxItems }
          : {}),
        ...constraints(descriptor),
      };
    default:
      return null;
  }
}

/// The builder outputs a served schema describes, in the order it lists them.
/// An output whose value kind this build does not know is left out, so a rule
/// that chooses it opens as Rego; `skipped` names those outputs.
export function ruleBuilderOutputsFromPayload(
  payload: RuleBuilderSchemaPayload,
): {
  outputs: RuleBuilderOutput[];
  outputRules: RuleBuilderOutputRule[];
  subjects: RuleBuilderSubject[];
  skipped: string[];
} {
  const outputs: RuleBuilderOutput[] = [];
  const skipped: string[] = [];
  for (const descriptor of payload.outputs) {
    const value = servedValue(descriptor);
    if (!value) {
      skipped.push(descriptor.id);
      continue;
    }
    outputs.push({
      id: descriptor.id,
      head: descriptor.head,
      labelKey: descriptor.labelKey,
      ...(descriptor.actionLabelKey
        ? { actionLabelKey: descriptor.actionLabelKey }
        : {}),
      ...(descriptor.helpKey ? { helpKey: descriptor.helpKey } : {}),
      value,
      template: descriptor.template,
      ...(descriptor.perItem ? { perItem: true } : {}),
      ...(descriptor.destructive ? { destructive: true } : {}),
      ...(descriptor.variants ? { variants: [...descriptor.variants] } : {}),
      ...(descriptor.conflictsWith.length > 0
        ? { conflictsWith: [...descriptor.conflictsWith] }
        : {}),
      ...(descriptor.choice
        ? {
            choice: {
              actionLabelKey: descriptor.choice.actionLabelKey,
              labelKey: descriptor.choice.labelKey,
            },
          }
        : {}),
    });
  }
  const ids = outputs.map((output) => output.id);
  const outputRules: RuleBuilderOutputRule[] = [];
  for (const served of payload.outputRules) {
    const of = served.of ? [...served.of] : null;
    switch (served.rule) {
      case "AT_LEAST_ONE":
        outputRules.push(
          of ? { rule: "at_least_one", of } : { rule: "at_least_one" },
        );
        break;
      case "AT_MOST_ONE":
        outputRules.push({ rule: "at_most_one", of: of ?? ids });
        break;
      case "EXACTLY_ONE":
        outputRules.push({ rule: "exactly_one", of: of ?? ids });
        break;
    }
  }
  // A subject keeps only the outputs this build can offer.
  const subjects: RuleBuilderSubject[] = (payload.subjects ?? []).map(
    (subject) => ({
      id: subject.id,
      labelKey: subject.labelKey,
      inputPath: subject.inputPath ?? null,
      outputs: subject.outputs.filter((id) => ids.includes(id)),
    }),
  );
  return { outputs, outputRules, subjects, skipped };
}

/// A family's whole schema: its own base and the outputs the server serves.
export function ruleBuilderSchemaFromPayload(
  base: RuleBuilderBaseSchema,
  payload: RuleBuilderSchemaPayload,
): RuleBuilderSchema {
  const { outputs, outputRules, subjects } =
    ruleBuilderOutputsFromPayload(payload);
  return {
    ...base,
    outputs,
    outputRules,
    ...(subjects.length > 0 ? { subjects } : {}),
  };
}

/// A translation, or `fallback` when the locale and the fallback locale have
/// none. The translate helper hands a missing key back as itself.
export function translatedOr(
  t: (key: string) => string,
  key: string,
  fallback: string,
): string {
  const text = t(key);
  return text === key ? fallback : text;
}

/// An output's label in the UI language, or its head when the tag has no
/// translation yet, so an output the server just added is still usable. An
/// output that is an action on a narrower subject falls back to the action's
/// own name.
export function ruleBuilderOutputLabel(
  t: (key: string) => string,
  output: Pick<RuleBuilderOutput, "labelKey" | "head" | "actionLabelKey">,
): string {
  const fallback = output.actionLabelKey
    ? translatedOr(t, output.actionLabelKey, output.head)
    : output.head;
  return translatedOr(t, output.labelKey, fallback);
}

/// The action an output declares, named the same on every subject.
export function ruleBuilderActionLabel(
  t: (key: string) => string,
  output: Pick<RuleBuilderOutput, "labelKey" | "head" | "actionLabelKey">,
): string {
  return output.actionLabelKey
    ? translatedOr(t, output.actionLabelKey, output.head)
    : ruleBuilderOutputLabel(t, output);
}

/// An output's help in the UI language; null when it has none translated.
export function ruleBuilderOutputHelp(
  t: (key: string) => string,
  output: Pick<RuleBuilderOutput, "helpKey">,
): string | null {
  if (!output.helpKey) return null;
  return translatedOr(t, output.helpKey, "") || null;
}

/// The placeholder of an output typed in rather than picked, when the locale
/// has one: `<labelKey>.placeholder`.
export function ruleBuilderOutputPlaceholder(
  t: (key: string) => string,
  output: Pick<RuleBuilderOutput, "labelKey">,
): string | undefined {
  return translatedOr(t, `${output.labelKey}.placeholder`, "") || undefined;
}

// ── Shared vocabulary ─────────────────────────────────────────────────

/// Labels for the comparisons every schema builds its kinds from.
export const RULE_BUILDER_OPERATOR_LABEL_KEYS = {
  IS_TRUE: "settings.ruleBuilderOpIsTrue",
  IS_FALSE: "settings.ruleBuilderOpIsFalse",
  EQUALS: "settings.ruleBuilderOpEquals",
  NOT_EQUALS: "settings.ruleBuilderOpNotEquals",
  GREATER_THAN: "settings.ruleBuilderOpGreaterThan",
  GREATER_OR_EQUAL: "settings.ruleBuilderOpGreaterOrEqual",
  LESS_THAN: "settings.ruleBuilderOpLessThan",
  LESS_OR_EQUAL: "settings.ruleBuilderOpLessOrEqual",
  CONTAINS: "settings.ruleBuilderOpContains",
  NOT_CONTAINS: "settings.ruleBuilderOpNotContains",
  IS_EMPTY: "settings.ruleBuilderOpIsEmpty",
  IS_NOT_EMPTY: "settings.ruleBuilderOpIsNotEmpty",
  MORE_THAN_DAYS_AGO: "settings.ruleBuilderOpMoreThanDaysAgo",
  LESS_THAN_DAYS_AGO: "settings.ruleBuilderOpLessThanDaysAgo",
  HAS_VALUE: "settings.ruleBuilderOpHasValue",
  HAS_NO_VALUE: "settings.ruleBuilderOpHasNoValue",
  IS_ONE_OF: "settings.ruleBuilderOpIsOneOf",
  IS_NOT_ONE_OF: "settings.ruleBuilderOpIsNotOneOf",
  CONTAINS_ANY: "settings.ruleBuilderOpContainsAny",
  CONTAINS_NONE: "settings.ruleBuilderOpContainsNone",
} as const;

export type RuleBuilderOperatorId =
  keyof typeof RULE_BUILDER_OPERATOR_LABEL_KEYS;

/// A comparison with its shared label.
export function ruleBuilderOperator(
  id: RuleBuilderOperatorId,
  value: RuleBuilderConditionValue,
  template: string,
): RuleBuilderOperator {
  return {
    id,
    labelKey: RULE_BUILDER_OPERATOR_LABEL_KEYS[id],
    value,
    template,
  };
}

// ── Fields ────────────────────────────────────────────────────────────

export type RuleBuilderField = {
  path: string;
  label: string;
  kind: string;
  descKey: string;
  choices?: readonly RuleBuilderChoice[];
  /// The catalog a `text` comparison picks its value from.
  options?: string;
  /// The field's own fixed values, which a `text` comparison picks from
  /// when the field names no catalog.
  values?: readonly string[];
  /// The form a text value compared with the field must take.
  format?: "date";
  /// The bounds a number compared with the field must stay within, and
  /// whether it must be whole.
  min?: number;
  max?: number;
  whole?: boolean;
};

const FIELD_NAME = /^[a-z_][a-z0-9_]*$/;

function availableIn(
  variants: readonly string[] | undefined,
  variant: string | null,
): boolean {
  return !variants || (variant !== null && variants.includes(variant));
}

function fieldKind(
  schema: RuleBuilderSchema,
  field: RuleBuilderContractField,
): string | null {
  for (const rule of schema.typeRules) {
    if (rule.type !== field.type) continue;
    if (rule.suffix && !field.field.endsWith(rule.suffix)) continue;
    return rule.kind;
  }
  return null;
}

const FIELD_CACHE = new WeakMap<
  RuleBuilderSchema,
  Map<string | null, RuleBuilderField[]>
>();

/// Every field a condition can read for a rule of this variant, in contract
/// order within each source.
export function ruleBuilderFields(
  schema: RuleBuilderSchema,
  variant: string | null,
): RuleBuilderField[] {
  let byVariant = FIELD_CACHE.get(schema);
  if (!byVariant) {
    byVariant = new Map();
    FIELD_CACHE.set(schema, byVariant);
  }
  const cached = byVariant.get(variant);
  if (cached) return cached;

  const fields: RuleBuilderField[] = [];
  for (const source of schema.conditionSources) {
    if (!availableIn(source.variants, variant)) continue;
    const section = schema.contract.sections.find(
      (entry) => entry.path === source.section,
    );
    for (const field of section?.fields ?? []) {
      if (!FIELD_NAME.test(field.field)) continue;
      if (source.exclude?.includes(field.field)) continue;
      if (!availableIn(field.scopes, variant)) continue;
      const override = source.fields?.[field.field];
      if (!availableIn(override?.variants, variant)) continue;
      const kind = override?.kind ?? fieldKind(schema, field);
      if (!kind || !schema.kinds[kind]) continue;
      const path = `${source.section}.${field.field}`;
      fields.push({
        path,
        label:
          source.label === "field" ? field.field : path.replace(/^input\./, ""),
        kind,
        descKey: field.descKey,
        ...(override?.choices ? { choices: override.choices } : {}),
        ...(override?.options ? { options: override.options } : {}),
        ...(field.values && !override?.options && !override?.choices
          ? { values: field.values }
          : {}),
        ...(field.format ? { format: field.format } : {}),
        ...(field.min !== undefined ? { min: field.min } : {}),
        ...(field.max !== undefined ? { max: field.max } : {}),
        ...(field.whole ? { whole: true } : {}),
      });
    }
  }
  byVariant.set(variant, fields);
  return fields;
}

export function ruleBuilderOperators(
  schema: RuleBuilderSchema,
  kind: string,
): readonly RuleBuilderOperator[] {
  return schema.kinds[kind]?.operators ?? [];
}

// ── Subjects ──────────────────────────────────────────────────────────

/// The subject a row with none acts on: the one the rule's input is about.
export function ruleBuilderDefaultSubject(
  schema: RuleBuilderSchema,
): RuleBuilderSubject | null {
  const subjects = schema.subjects ?? [];
  return (
    subjects.find((subject) => subject.inputPath === null) ??
    subjects[0] ??
    null
  );
}

/// The subject a row acts on; null when it names one the schema lacks.
export function ruleBuilderRowSubject(
  schema: RuleBuilderSchema,
  row: Pick<RuleBuilderActionRow, "subject">,
): RuleBuilderSubject | null {
  if (row.subject === undefined) return ruleBuilderDefaultSubject(schema);
  return schema.subjects?.find((subject) => subject.id === row.subject) ?? null;
}

const SUBJECT_FIELD_CACHE = new WeakMap<
  RuleBuilderSchema,
  Map<string, RuleBuilderField[]>
>();

/// The fields a row on `subject` can read: every field the rule's own input
/// offers, then, for a subject with its own input, the same facts read from
/// that input, named by their path. A subject's own document carries facts
/// and their observations, never the rule input's other sections.
export function ruleBuilderSubjectFields(
  schema: RuleBuilderSchema,
  variant: string | null,
  subject: RuleBuilderSubject | null,
): RuleBuilderField[] {
  const base = ruleBuilderFields(schema, variant);
  const inputPath = subject?.inputPath;
  if (!inputPath) return base;
  let bySubject = SUBJECT_FIELD_CACHE.get(schema);
  if (!bySubject) {
    bySubject = new Map();
    SUBJECT_FIELD_CACHE.set(schema, bySubject);
  }
  const key = `${variant ?? ""}\u0000${inputPath}`;
  const cached = bySubject.get(key);
  if (cached) return cached;
  const own = base
    .filter(
      (field) =>
        field.path.startsWith("input.facts.") ||
        field.path.startsWith("input.observations."),
    )
    .map((field) => {
      const path = `${inputPath}${field.path.slice("input".length)}`;
      return { ...field, path, label: path.replace(/^input\./, "") };
    });
  const fields = [...base, ...own];
  bySubject.set(key, fields);
  return fields;
}

function blankCondition(condition: RuleBuilderCondition): boolean {
  return !condition.field && !condition.operator && !condition.value;
}

/// The model's action rows; a family without subjects has none.
export function ruleBuilderActionRows(
  model: RuleBuilderModel,
): RuleBuilderActionRow[] {
  return model.actions ?? [];
}

/// The outputs record that matches `rows`: each row's value under its
/// output id, and nothing else.
function outputsForRows(
  rows: readonly RuleBuilderActionRow[],
  values: RuleBuilderModel["outputs"],
): RuleBuilderModel["outputs"] {
  const outputs: RuleBuilderModel["outputs"] = {};
  for (const row of rows)
    if (row.output && Object.hasOwn(values, row.output))
      outputs[row.output] = values[row.output];
  return outputs;
}

function withRows(
  model: RuleBuilderModel,
  rows: RuleBuilderActionRow[],
  values: RuleBuilderModel["outputs"] = model.outputs,
): RuleBuilderModel {
  return { ...model, actions: rows, outputs: outputsForRows(rows, values) };
}

/// Add an unfinished row on the default subject.
export function addRuleBuilderAction(
  model: RuleBuilderModel,
): RuleBuilderModel {
  return withRows(model, [
    ...ruleBuilderActionRows(model),
    { output: "", join: "ALL", conditions: [] },
  ]);
}

export function removeRuleBuilderAction(
  model: RuleBuilderModel,
  index: number,
): RuleBuilderModel {
  return withRows(
    model,
    ruleBuilderActionRows(model).filter((_, at) => at !== index),
  );
}

/// What an action picker offers for an action that is chosen through a
/// choice: this prefix and the outputs' shared `choice.actionLabelKey`.
export const RULE_BUILDER_CHOICE_ACTION_PREFIX = "choice:";

/// One entry of a row's action picker: an output, or an action with a
/// required choice standing for every output that makes that choice.
export type RuleBuilderActionEntry = {
  value: string;
  output: RuleBuilderOutput;
  /// Set for an action with a required choice: its tag.
  action?: string;
};

function rowWithOutput(
  row: RuleBuilderActionRow,
  output: string,
  action?: string,
): RuleBuilderActionRow {
  const next: RuleBuilderActionRow = { ...row, output };
  if (action) next.action = action;
  else delete next.action;
  return next;
}

/// The outputs on `subject` that make a choice of the action `action`, in
/// write order.
function choiceOutputs(
  schema: RuleBuilderSchema,
  subject: RuleBuilderSubject | null,
  action: string,
): RuleBuilderOutput[] {
  return schema.outputs.filter(
    (output) =>
      output.choice?.actionLabelKey === action &&
      !!subject?.outputs.includes(output.id),
  );
}

/// What row `index`'s action picker offers: each output on the row's subject
/// that no other row has chosen, with the outputs of an action that has a
/// required choice offered once, as that action.
export function ruleBuilderActionEntries(
  schema: RuleBuilderSchema,
  model: RuleBuilderModel,
  index: number,
): RuleBuilderActionEntry[] {
  const rows = ruleBuilderActionRows(model);
  const row = rows[index];
  if (!row) return [];
  const subject = ruleBuilderRowSubject(schema, row);
  const taken = new Set(
    rows.filter((_, at) => at !== index).map((other) => other.output),
  );
  const entries: RuleBuilderActionEntry[] = [];
  const actions = new Set<string>();
  for (const output of schema.outputs) {
    if (!subject?.outputs.includes(output.id)) continue;
    if (taken.has(output.id) && output.id !== row.output) continue;
    const action = output.choice?.actionLabelKey;
    if (
      schema.withheldOutputs?.has(output.id) &&
      output.id !== row.output &&
      !(action && action === row.action)
    )
      continue;
    if (!action) {
      entries.push({ value: output.id, output });
    } else if (!actions.has(action)) {
      actions.add(action);
      entries.push({
        value: `${RULE_BUILDER_CHOICE_ACTION_PREFIX}${action}`,
        output,
        action,
      });
    }
  }
  return entries;
}

/// The value a row's action picker shows.
export function ruleBuilderRowActionValue(
  schema: RuleBuilderSchema,
  row: RuleBuilderActionRow,
): string {
  if (!row.output)
    return row.action
      ? `${RULE_BUILDER_CHOICE_ACTION_PREFIX}${row.action}`
      : "";
  const action = schema.outputs.find((entry) => entry.id === row.output)?.choice
    ?.actionLabelKey;
  return action ? `${RULE_BUILDER_CHOICE_ACTION_PREFIX}${action}` : row.output;
}

/// The choices a row's action offers, or none when its action has no
/// required choice. Each is an output; the one chosen is the row's output.
export function ruleBuilderRowChoices(
  schema: RuleBuilderSchema,
  model: RuleBuilderModel,
  index: number,
): RuleBuilderOutput[] {
  const rows = ruleBuilderActionRows(model);
  const row = rows[index];
  if (!row) return [];
  const action =
    row.action ??
    schema.outputs.find((entry) => entry.id === row.output)?.choice
      ?.actionLabelKey;
  if (!action) return [];
  const taken = new Set(
    rows.filter((_, at) => at !== index).map((other) => other.output),
  );
  return choiceOutputs(
    schema,
    ruleBuilderRowSubject(schema, row),
    action,
  ).filter(
    (output) =>
      output.id === row.output ||
      (!taken.has(output.id) && !schema.withheldOutputs?.has(output.id)),
  );
}

/// Pick a row's action: an output, or an action with a required choice
/// (`RULE_BUILDER_CHOICE_ACTION_PREFIX` and its tag), which leaves the row
/// without an output until the choice is made. The row starts from the
/// output's initial value; the output it held before is dropped with its
/// value. Picking the action the row already has changes nothing.
export function setRuleBuilderActionOutput(
  schema: RuleBuilderSchema,
  model: RuleBuilderModel,
  index: number,
  outputId: string,
): RuleBuilderModel {
  const rows = ruleBuilderActionRows(model);
  const row = rows[index];
  if (!row) return model;
  if (outputId.startsWith(RULE_BUILDER_CHOICE_ACTION_PREFIX)) {
    const action = outputId.slice(RULE_BUILDER_CHOICE_ACTION_PREFIX.length);
    if (ruleBuilderRowActionValue(schema, row) === outputId) return model;
    if (
      !schema.outputs.some((entry) => entry.choice?.actionLabelKey === action)
    )
      return model;
    const values = { ...model.outputs };
    if (row.output) delete values[row.output];
    return withRows(
      model,
      rows.map((entry, at) =>
        at === index ? rowWithOutput(entry, "", action) : entry,
      ),
      values,
    );
  }
  const output = schema.outputs.find((entry) => entry.id === outputId);
  const values = { ...model.outputs };
  const previous = row.output;
  if (previous && previous !== outputId) delete values[previous];
  if (output && previous !== outputId)
    values[output.id] = initialRuleBuilderOutputValue(output);
  return withRows(
    model,
    rows.map((entry, at) =>
      at === index ? rowWithOutput(entry, output ? output.id : "") : entry,
    ),
    values,
  );
}

/// Make the choice of a row whose action has a required choice. The value
/// the row holds carries over, since every choice of an action takes the
/// same value.
export function setRuleBuilderActionChoice(
  schema: RuleBuilderSchema,
  model: RuleBuilderModel,
  index: number,
  outputId: string,
): RuleBuilderModel {
  const rows = ruleBuilderActionRows(model);
  const row = rows[index];
  const output = ruleBuilderRowChoices(schema, model, index).find(
    (entry) => entry.id === outputId,
  );
  if (!row || !output || row.output === output.id) return model;
  const values = { ...model.outputs };
  values[output.id] =
    (row.output ? values[row.output] : undefined) ??
    initialRuleBuilderOutputValue(output);
  if (row.output) delete values[row.output];
  return withRows(
    model,
    rows.map((entry, at) =>
      at === index ? rowWithOutput(entry, output.id) : entry,
    ),
    values,
  );
}

/// Change one row's conditions or their join.
export function setRuleBuilderActionConditions(
  model: RuleBuilderModel,
  index: number,
  change: Partial<Pick<RuleBuilderActionRow, "join" | "conditions">>,
): RuleBuilderModel {
  return withRows(
    model,
    ruleBuilderActionRows(model).map((row, at) =>
      at === index ? { ...row, ...change } : row,
    ),
  );
}

/// Move one row to another subject. The row keeps its action when the new
/// subject has the same action, with the value it holds; otherwise the
/// action is cleared. Its conditions stay as they are: one the new subject
/// cannot read is reported against the row, never dropped.
export function setRuleBuilderActionSubject(
  schema: RuleBuilderSchema,
  model: RuleBuilderModel,
  index: number,
  subjectId: string,
): RuleBuilderModel {
  const rows = ruleBuilderActionRows(model);
  const row = rows[index];
  const subject = schema.subjects?.find((entry) => entry.id === subjectId);
  if (!row || !subject) return model;
  const current = schema.outputs.find((entry) => entry.id === row.output);
  const actionKey = current
    ? (current.actionLabelKey ?? current.labelKey)
    : null;
  const taken = new Set(
    rows.filter((_, at) => at !== index).map((other) => other.output),
  );
  const match = actionKey
    ? schema.outputs.find(
        (entry) =>
          subject.outputs.includes(entry.id) &&
          (entry.actionLabelKey ?? entry.labelKey) === actionKey &&
          !taken.has(entry.id),
      )
    : undefined;
  const values = { ...model.outputs };
  if (current && match && match.id !== current.id) {
    values[match.id] =
      values[current.id] ?? initialRuleBuilderOutputValue(match);
    delete values[current.id];
  }
  // An action still waiting for its choice stays when the new subject
  // offers it.
  const pending =
    !row.output &&
    row.action &&
    choiceOutputs(schema, subject, row.action).some(
      (entry) => !taken.has(entry.id),
    )
      ? row.action
      : undefined;
  return withRows(
    model,
    rows.map((entry, at) =>
      at === index
        ? {
            ...rowWithOutput(entry, match ? match.id : "", pending),
            subject: subject.id,
          }
        : entry,
    ),
    values,
  );
}

// ── Outputs ───────────────────────────────────────────────────────────

/// The chosen outputs in the order they are written.
export function ruleBuilderChosenOutputs(
  schema: RuleBuilderSchema,
  outputs: RuleBuilderModel["outputs"],
): RuleBuilderOutput[] {
  return schema.outputs.filter((output) => Object.hasOwn(outputs, output.id));
}

export function isRuleBuilderOutputInVariant(
  output: RuleBuilderOutput,
  variant: string | null,
): boolean {
  return availableIn(output.variants, variant);
}

function conflictPartners(
  schema: RuleBuilderSchema,
  outputId: string,
): Set<string> {
  const partners = new Set<string>();
  for (const output of schema.outputs) {
    if (output.id === outputId) {
      for (const other of output.conflictsWith ?? []) partners.add(other);
    } else if (output.conflictsWith?.includes(outputId)) {
      partners.add(output.id);
    }
  }
  for (const rule of schema.outputRules) {
    if (rule.rule === "at_least_one" || !rule.of.includes(outputId)) continue;
    for (const other of rule.of) if (other !== outputId) partners.add(other);
  }
  return partners;
}

/// The chosen outputs that cannot be combined with `outputId`, in write order.
export function ruleBuilderConflicts(
  schema: RuleBuilderSchema,
  outputId: string,
  outputs: RuleBuilderModel["outputs"],
): string[] {
  const partners = conflictPartners(schema, outputId);
  return schema.outputs
    .filter(
      (output) => partners.has(output.id) && Object.hasOwn(outputs, output.id),
    )
    .map((output) => output.id);
}

/// The outputs `outputId` needs that are not chosen, in write order.
export function ruleBuilderMissingRequirements(
  schema: RuleBuilderSchema,
  outputId: string,
  outputs: RuleBuilderModel["outputs"],
): string[] {
  const output = schema.outputs.find((entry) => entry.id === outputId);
  const required = new Set(output?.requires ?? []);
  return schema.outputs
    .filter(
      (entry) => required.has(entry.id) && !Object.hasOwn(outputs, entry.id),
    )
    .map((entry) => entry.id);
}

/// The value a newly chosen output starts with.
export function initialRuleBuilderOutputValue(
  output: RuleBuilderOutput,
): RuleBuilderOutputValue {
  switch (output.value.kind) {
    case "flag":
      return true;
    case "text_list":
    case "number_list":
      return [];
    case "structured":
      return Object.fromEntries(
        output.value.parts.map((part) => [part.id, ""]),
      );
    default:
      return "";
  }
}

/// The catalog a condition on this field path picks its value from.
function conditionOptionSource(
  schema: RuleBuilderSchema,
  path: string,
): string | undefined {
  for (const source of schema.conditionSources) {
    const prefix = `${source.section}.`;
    if (!path.startsWith(prefix)) continue;
    const options = source.fields?.[path.slice(prefix.length)]?.options;
    if (options) return options;
  }
  return undefined;
}

/// The catalogs the chosen outputs and the conditions' fields need, in write
/// order without repeats.
export function ruleBuilderOptionSources(
  schema: RuleBuilderSchema,
  model: RuleBuilderModel | null,
): string[] {
  if (!model) return [];
  const sources: string[] = [];
  const conditions = [
    ...model.conditions,
    ...(model.actions ?? []).flatMap((row) => row.conditions),
  ];
  for (const condition of conditions) {
    const source = condition.field
      ? conditionOptionSource(schema, condition.field)
      : undefined;
    if (source && !sources.includes(source)) sources.push(source);
  }
  for (const output of ruleBuilderChosenOutputs(schema, model.outputs)) {
    const value = output.value;
    const source =
      value.kind === "choice" || value.kind === "text_list"
        ? value.options
        : undefined;
    if (source && !sources.includes(source)) sources.push(source);
  }
  return sources;
}

// ── Problems ──────────────────────────────────────────────────────────

/// Why the builder cannot write a source for the model yet. The builder shows
/// each one next to the row or output it names.
export const RULE_BUILDER_PROBLEM_CODES = [
  /// The rule has no condition.
  "BUILDER_NO_CONDITIONS",
  /// An action row has no action picked.
  "BUILDER_ACTION_REQUIRED",
  /// An action row's action needs a choice that is not made.
  "BUILDER_ACTION_CHOICE_REQUIRED",
  /// The rule chooses no output.
  "BUILDER_NO_OUTPUTS",
  /// The rule chooses none of the outputs it needs one of.
  "BUILDER_OUTPUT_REQUIRED",
  /// A condition has no field chosen.
  "BUILDER_FACT_REQUIRED",
  /// A condition names a field the schema does not offer for this variant.
  "BUILDER_FACT_UNKNOWN",
  /// A condition has no comparison, or one that does not fit its field.
  "BUILDER_OPERATOR_INVALID",
  /// A condition or output needs a value and has none.
  "BUILDER_VALUE_REQUIRED",
  /// A number condition's value is not a plain decimal number.
  "BUILDER_VALUE_NOT_NUMBER",
  /// A day count is not a whole number of days.
  "BUILDER_VALUE_NOT_DAYS",
  /// A number output's value is not a whole number.
  "BUILDER_VALUE_NOT_WHOLE",
  /// A number output's value is outside the range its output accepts.
  "BUILDER_VALUE_OUT_OF_RANGE",
  /// A condition's value is not one of its field's known values.
  "BUILDER_VALUE_NOT_OFFERED",
  /// A value holds characters a Rego string literal cannot carry faithfully.
  "BUILDER_VALUE_UNREPRESENTABLE",
  /// A value does not have the shape its output accepts.
  "BUILDER_VALUE_INVALID",
  /// A value is longer than its output accepts.
  "BUILDER_VALUE_TOO_LONG",
  /// A list holds more entries than its output accepts.
  "BUILDER_VALUE_TOO_MANY",
  /// A list names the same entry twice.
  "BUILDER_VALUE_DUPLICATE",
  /// The model chooses an output the schema does not know.
  "BUILDER_OUTPUT_UNKNOWN",
  /// An output is not available for the rule's variant.
  "BUILDER_OUTPUT_NOT_IN_SCOPE",
  /// Two chosen outputs are ones a rule never declares together.
  "BUILDER_OUTPUTS_CONFLICT",
  /// An output needs another output that is not chosen.
  "BUILDER_OUTPUT_NEEDS_OTHER",
  /// A picked value is not in its catalog as loaded. Shown, never blocking:
  /// the rule keeps the value.
  "BUILDER_VALUE_NOT_IN_CATALOG",
] as const;

export type RuleBuilderProblemCode =
  (typeof RULE_BUILDER_PROBLEM_CODES)[number];

export type RuleBuilderProblem = {
  code: RuleBuilderProblemCode;
  /// The action row the problem belongs to.
  actionIndex?: number;
  /// The condition row the problem belongs to: of the action row, when the
  /// problem names one.
  conditionIndex?: number;
  /// The output the problem belongs to.
  output?: string;
  /// The structured part of that output.
  part?: string;
  /// Outputs the problem refers to, for its message.
  outputs?: string[];
};

export const RULE_BUILDER_PROBLEM_KEYS: Record<RuleBuilderProblemCode, string> =
  {
    BUILDER_NO_CONDITIONS: "settings.ruleBuilderProblemNoConditions",
    BUILDER_ACTION_REQUIRED: "settings.ruleBuilderProblemActionRequired",
    BUILDER_ACTION_CHOICE_REQUIRED:
      "settings.ruleBuilderProblemActionChoiceRequired",
    BUILDER_NO_OUTPUTS: "settings.ruleBuilderProblemNoOutputs",
    BUILDER_OUTPUT_REQUIRED: "settings.ruleBuilderProblemOutputRequired",
    BUILDER_FACT_REQUIRED: "settings.ruleBuilderProblemFactRequired",
    BUILDER_FACT_UNKNOWN: "settings.ruleBuilderProblemFactUnknown",
    BUILDER_OPERATOR_INVALID: "settings.ruleBuilderProblemOperatorInvalid",
    BUILDER_VALUE_REQUIRED: "settings.ruleBuilderProblemValueRequired",
    BUILDER_VALUE_NOT_NUMBER: "settings.ruleBuilderProblemValueNotNumber",
    BUILDER_VALUE_NOT_DAYS: "settings.ruleBuilderProblemValueNotDays",
    BUILDER_VALUE_NOT_WHOLE: "settings.ruleBuilderProblemValueNotWhole",
    BUILDER_VALUE_OUT_OF_RANGE: "settings.ruleBuilderProblemValueOutOfRange",
    BUILDER_VALUE_NOT_OFFERED: "settings.ruleBuilderProblemValueNotOffered",
    BUILDER_VALUE_UNREPRESENTABLE:
      "settings.ruleBuilderProblemValueUnrepresentable",
    BUILDER_VALUE_INVALID: "settings.ruleBuilderProblemValueInvalid",
    BUILDER_VALUE_TOO_LONG: "settings.ruleBuilderProblemValueTooLong",
    BUILDER_VALUE_TOO_MANY: "settings.ruleBuilderProblemValueTooMany",
    BUILDER_VALUE_DUPLICATE: "settings.ruleBuilderProblemValueDuplicate",
    BUILDER_OUTPUT_UNKNOWN: "settings.ruleBuilderProblemOutputUnknown",
    BUILDER_OUTPUT_NOT_IN_SCOPE: "settings.ruleBuilderProblemOutputNotInScope",
    BUILDER_OUTPUTS_CONFLICT: "settings.ruleBuilderProblemOutputsConflict",
    BUILDER_OUTPUT_NEEDS_OTHER: "settings.ruleBuilderProblemOutputNeedsOther",
    BUILDER_VALUE_NOT_IN_CATALOG:
      "settings.ruleBuilderProblemValueNotInCatalog",
  };

export type RuleBuilderResult =
  { ok: true; source: string } | { ok: false; problems: RuleBuilderProblem[] };

// ── Values ────────────────────────────────────────────────────────────

/// Characters a Rego string literal cannot carry as typed: control characters,
/// line separators and lone surrogates.
function hasUnrepresentable(value: string): boolean {
  // Iterating a string yields code points, so a lone surrogate arrives alone.
  for (const char of value) {
    const code = char.codePointAt(0) ?? 0;
    if (code <= 0x1f || (code >= 0x7f && code <= 0x9f)) return true;
    if (code === 0x2028 || code === 0x2029) return true;
    if (code >= 0xd800 && code <= 0xdfff) return true;
  }
  return false;
}

const DECIMAL = /^-?(0|[1-9][0-9]*)(\.[0-9]{1,6})?$/;
const WHOLE = /^-?(0|[1-9][0-9]*)$/;
const WHOLE_DAYS = /^(0|[1-9][0-9]*)$/;
const MAX_DAYS = 100_000;

const UTF8 = new TextEncoder();

function textProblem(
  value: string,
  constraints: RuleBuilderTextConstraints = {},
): RuleBuilderProblemCode | null {
  if (value.trim() === "") return "BUILDER_VALUE_REQUIRED";
  if (hasUnrepresentable(value)) return "BUILDER_VALUE_UNREPRESENTABLE";
  if (
    constraints.maxBytes !== undefined &&
    UTF8.encode(value).length > constraints.maxBytes
  )
    return "BUILDER_VALUE_TOO_LONG";
  if (
    constraints.pattern !== undefined &&
    !new RegExp(`^(?:${constraints.pattern})$`, "u").test(value)
  )
    return "BUILDER_VALUE_INVALID";
  return null;
}

/// A Rego string literal for a value `textProblem` accepted. Rego string
/// literals use JSON's escapes, and with control characters refused the only
/// escapes left are the quote and the backslash.
function regoString(value: string): string {
  return JSON.stringify(value);
}

function decimalProblem(value: string): RuleBuilderProblemCode | null {
  if (value.trim() === "") return "BUILDER_VALUE_REQUIRED";
  if (!DECIMAL.test(value)) return "BUILDER_VALUE_NOT_NUMBER";
  const whole = value.split(".")[0].replace("-", "");
  if (!Number.isSafeInteger(Number(whole))) return "BUILDER_VALUE_NOT_NUMBER";
  return null;
}

/// Whether a number compared with `field` is one the field could hold: a
/// fact that is never negative is not compared with a negative number, nor a
/// count with a fraction.
function fieldNumberProblem(
  field: RuleBuilderField,
  value: string,
): RuleBuilderProblemCode | null {
  if (field.whole && !WHOLE.test(value)) return "BUILDER_VALUE_NOT_WHOLE";
  const number = Number(value);
  if (field.min !== undefined && number < field.min)
    return "BUILDER_VALUE_OUT_OF_RANGE";
  if (field.max !== undefined && number > field.max)
    return "BUILDER_VALUE_OUT_OF_RANGE";
  return null;
}

/// The longest text a condition compares a fact with, in UTF-8 bytes.
export const RULE_BUILDER_MAX_TEXT_BYTES = 1024;

const CALENDAR_DATE = /^([0-9]{4})-([0-9]{2})-([0-9]{2})$/;

function isCalendarDate(value: string): boolean {
  const match = CALENDAR_DATE.exec(value);
  if (!match) return false;
  const [year, month, day] = [match[1], match[2], match[3]].map(Number);
  const date = new Date(Date.UTC(year, month - 1, day));
  return (
    date.getUTCFullYear() === year &&
    date.getUTCMonth() === month - 1 &&
    date.getUTCDate() === day
  );
}

/// What a text compared with a fact must also meet: no space around it, a
/// sane length, the fact's own form, and one of its values when the server
/// fixes them.
function fieldTextProblem(
  field: RuleBuilderField,
  value: string,
): RuleBuilderProblemCode | null {
  if (value !== value.trim()) return "BUILDER_VALUE_INVALID";
  if (UTF8.encode(value).length > RULE_BUILDER_MAX_TEXT_BYTES)
    return "BUILDER_VALUE_TOO_LONG";
  if (field.format === "date" && !isCalendarDate(value))
    return "BUILDER_VALUE_INVALID";
  if (field.values && !field.values.includes(value))
    return "BUILDER_VALUE_NOT_OFFERED";
  return null;
}

function daysProblem(value: string): RuleBuilderProblemCode | null {
  if (value.trim() === "") return "BUILDER_VALUE_REQUIRED";
  if (!WHOLE_DAYS.test(value) || Number(value) > MAX_DAYS)
    return "BUILDER_VALUE_NOT_DAYS";
  return null;
}

function wholeProblem(
  value: string,
  min: number,
  max: number,
): RuleBuilderProblemCode | null {
  if (value.trim() === "") return "BUILDER_VALUE_REQUIRED";
  if (!WHOLE.test(value)) return "BUILDER_VALUE_NOT_WHOLE";
  const number = Number(value);
  if (!Number.isSafeInteger(number) || number < min || number > max)
    return "BUILDER_VALUE_OUT_OF_RANGE";
  return null;
}

/// Fill a template's placeholders in one pass, so a value that happens to
/// contain placeholder text is never read as one.
function fill(template: string, values: Readonly<Record<string, string>>) {
  return template.replace(
    /\{([a-z]+(?:\.[a-z_]+)?)\}/g,
    (whole, name: string) =>
      Object.hasOwn(values, name) ? values[name] : whole,
  );
}

// ── Conditions ────────────────────────────────────────────────────────

/// The items of a set value, one per line; blank lines are not items.
export function ruleBuilderSetItems(value: string): string[] {
  return value.split("\n").filter((item) => item.trim() !== "");
}

/// A set value holding `items`, as a condition stores it.
export function ruleBuilderSetValue(items: readonly string[]): string {
  return items.join("\n");
}

function checkCondition(
  schema: RuleBuilderSchema,
  condition: RuleBuilderCondition,
  fields: ReadonlyMap<string, RuleBuilderField>,
): { problem: RuleBuilderProblemCode } | { lines: string[] } {
  if (!condition.field) return { problem: "BUILDER_FACT_REQUIRED" };
  const field = fields.get(condition.field);
  if (!field) return { problem: "BUILDER_FACT_UNKNOWN" };
  const operator = ruleBuilderOperators(schema, field.kind).find(
    (candidate) => candidate.id === condition.operator,
  );
  if (!operator) return { problem: "BUILDER_OPERATOR_INVALID" };

  const value = condition.value;
  let literal = "";
  switch (operator.value) {
    case "none":
      break;
    case "number": {
      const problem = decimalProblem(value) ?? fieldNumberProblem(field, value);
      if (problem) return { problem };
      literal = value;
      break;
    }
    case "days": {
      const problem = daysProblem(value);
      if (problem) return { problem };
      literal = value;
      break;
    }
    case "choice": {
      if (value === "") return { problem: "BUILDER_VALUE_REQUIRED" };
      if (!field.choices?.some((choice) => choice.value === value))
        return { problem: "BUILDER_VALUE_NOT_OFFERED" };
      literal = regoString(value);
      break;
    }
    case "text": {
      const problem = textProblem(value) ?? fieldTextProblem(field, value);
      if (problem) return { problem };
      literal = regoString(value);
      break;
    }
    case "text_set": {
      const items = ruleBuilderSetItems(value);
      if (items.length === 0) return { problem: "BUILDER_VALUE_REQUIRED" };
      for (const item of items) {
        const problem = textProblem(item) ?? fieldTextProblem(field, item);
        if (problem) return { problem };
      }
      if (new Set(items).size !== items.length)
        return { problem: "BUILDER_VALUE_DUPLICATE" };
      literal = `{${items.map(regoString).join(", ")}}`;
      break;
    }
  }
  return {
    lines: fill(operator.template, { path: field.path, value: literal }).split(
      "\n",
    ),
  };
}

// ── Outputs ───────────────────────────────────────────────────────────

type Checked =
  { problem: RuleBuilderProblemCode; part?: string } | { blocks: string[] };

function outputBlocks(
  schema: RuleBuilderSchema,
  output: RuleBuilderOutput,
  value: RuleBuilderOutputValue | undefined,
  helper: string = schema.helperRule,
): Checked {
  const base = { head: output.head, helper };
  const spec = output.value;
  switch (spec.kind) {
    case "flag":
      if (value !== true) return { problem: "BUILDER_VALUE_REQUIRED" };
      return { blocks: [fill(output.template, base)] };
    case "text":
    case "choice": {
      const text = typeof value === "string" ? value : "";
      const problem = textProblem(text, spec);
      if (problem) return { problem };
      return {
        blocks: [fill(output.template, { ...base, value: regoString(text) })],
      };
    }
    case "number": {
      const text = typeof value === "string" ? value : "";
      const problem = wholeProblem(text, spec.min, spec.max);
      if (problem) return { problem };
      return { blocks: [fill(output.template, { ...base, value: text })] };
    }
    case "text_list": {
      const items = Array.isArray(value) ? value : [];
      if (items.length === 0) return { problem: "BUILDER_VALUE_REQUIRED" };
      if (spec.maxItems !== undefined && items.length > spec.maxItems)
        return { problem: "BUILDER_VALUE_TOO_MANY" };
      for (const item of items) {
        const problem = textProblem(item, spec);
        if (problem) return { problem };
      }
      if (new Set(items).size !== items.length)
        return { problem: "BUILDER_VALUE_DUPLICATE" };
      const literals = items.map(regoString);
      if (output.perItem) {
        return {
          blocks: literals.map((item) =>
            fill(output.template, { ...base, item }),
          ),
        };
      }
      return {
        blocks: [
          fill(output.template, { ...base, items: literals.join(", ") }),
        ],
      };
    }
    case "number_list": {
      // Typed as comma-separated text, so each item keeps its spacing.
      const items = (Array.isArray(value) ? value : []).map((item) =>
        item.trim(),
      );
      if (items.length === 0) return { problem: "BUILDER_VALUE_REQUIRED" };
      if (spec.maxItems !== undefined && items.length > spec.maxItems)
        return { problem: "BUILDER_VALUE_TOO_MANY" };
      for (const item of items) {
        const problem = wholeProblem(item, spec.min, spec.max);
        if (problem) return { problem };
      }
      if (new Set(items.map(Number)).size !== items.length)
        return { problem: "BUILDER_VALUE_DUPLICATE" };
      return {
        blocks: [
          fill(output.template, {
            ...base,
            items: items.map((item) => String(Number(item))).join(", "),
          }),
        ],
      };
    }
    case "structured": {
      const parts =
        typeof value === "object" && value !== null && !Array.isArray(value)
          ? value
          : {};
      const values: Record<string, string> = { ...base };
      for (const part of spec.parts) {
        const text = parts[part.id] ?? "";
        const problem =
          part.kind === "number"
            ? wholeProblem(text, part.min, part.max)
            : textProblem(text, part);
        if (problem) return { problem, part: part.id };
        values[`part.${part.id}`] =
          part.kind === "number" ? text : regoString(text);
      }
      return { blocks: [fill(output.template, values)] };
    }
  }
}

// ── Generation ────────────────────────────────────────────────────────

/// Write the Rego source for a model: one helper rule holding the conditions
/// (one body for ALL, one body per condition for ANY), then each chosen
/// output in the schema's order. The same schema, model and variant always
/// give the same bytes; a model that cannot be written gives its problems
/// instead of a source.
export function generateRuleSource(
  schema: RuleBuilderSchema,
  model: RuleBuilderModel,
  variant: string | null,
): RuleBuilderResult {
  if (schema.subjects && schema.subjects.length > 0)
    return generateRowSource(schema, model, variant);
  const problems: RuleBuilderProblem[] = [];
  const fields = new Map(
    ruleBuilderFields(schema, variant).map((field) => [field.path, field]),
  );

  if (model.conditions.length === 0)
    problems.push({ code: "BUILDER_NO_CONDITIONS" });
  const bodies: string[][] = [];
  model.conditions.forEach((condition, conditionIndex) => {
    const checked = checkCondition(schema, condition, fields);
    if ("problem" in checked)
      problems.push({ code: checked.problem, conditionIndex });
    else bodies.push(checked.lines);
  });

  const chosen = ruleBuilderChosenOutputs(schema, model.outputs);
  const chosenIds = new Set(chosen.map((output) => output.id));
  for (const rule of schema.outputRules) {
    if (rule.rule === "at_most_one") continue;
    const of = rule.of ?? schema.outputs.map((output) => output.id);
    if (of.some((id) => chosenIds.has(id))) continue;
    problems.push(
      rule.of
        ? { code: "BUILDER_OUTPUT_REQUIRED", outputs: [...rule.of] }
        : { code: "BUILDER_NO_OUTPUTS" },
    );
  }
  const known = new Set(schema.outputs.map((output) => output.id));
  for (const id of Object.keys(model.outputs).sort()) {
    if (!known.has(id))
      problems.push({ code: "BUILDER_OUTPUT_UNKNOWN", output: id });
  }

  const blocks: string[] = [];
  for (const output of chosen) {
    if (!isRuleBuilderOutputInVariant(output, variant)) {
      problems.push({ code: "BUILDER_OUTPUT_NOT_IN_SCOPE", output: output.id });
      continue;
    }
    const conflicts = ruleBuilderConflicts(schema, output.id, model.outputs);
    if (conflicts.length > 0) {
      problems.push({
        code: "BUILDER_OUTPUTS_CONFLICT",
        output: output.id,
        outputs: conflicts,
      });
      continue;
    }
    const missing = ruleBuilderMissingRequirements(
      schema,
      output.id,
      model.outputs,
    );
    if (missing.length > 0) {
      problems.push({
        code: "BUILDER_OUTPUT_NEEDS_OTHER",
        output: output.id,
        outputs: missing,
      });
      continue;
    }
    const checked = outputBlocks(schema, output, model.outputs[output.id]);
    if ("problem" in checked)
      problems.push({
        code: checked.problem,
        output: output.id,
        ...(checked.part ? { part: checked.part } : {}),
      });
    else blocks.push(...checked.blocks);
  }

  if (problems.length > 0) return { ok: false, problems };

  const helper = schema.helperRule;
  const joined =
    model.join === "ALL" ? [bodies.flat()] : bodies.map((lines) => lines);
  const helperBlocks = joined.map(
    (lines) =>
      `${helper} if {\n${lines.map((line) => `\t${line}`).join("\n")}\n}`,
  );
  return {
    ok: true,
    source: `${schema.preamble}${[...helperBlocks, ...blocks].join("\n\n")}\n`,
  };
}

function helperBlock(helper: string, lines: readonly string[]): string {
  return `${helper} if {\n${lines.map((line) => `\t${line}`).join("\n")}\n}`;
}

/// The source for a family with subjects. The shared conditions are the
/// helper rule and read only the rule's own input. A row with conditions of
/// its own gets a helper of its own, `<helper>_<row>`, that requires the
/// shared helper (when there are shared conditions) and then its own, read
/// from its subject; its action is written against that helper. Outputs are
/// still written in the schema's order.
function generateRowSource(
  schema: RuleBuilderSchema,
  model: RuleBuilderModel,
  variant: string | null,
): RuleBuilderResult {
  const problems: RuleBuilderProblem[] = [];
  const sharedFields = new Map(
    ruleBuilderFields(schema, variant).map((field) => [field.path, field]),
  );
  const sharedBodies: string[][] = [];
  model.conditions.forEach((condition, conditionIndex) => {
    const checked = checkCondition(schema, condition, sharedFields);
    if ("problem" in checked)
      problems.push({ code: checked.problem, conditionIndex });
    else sharedBodies.push(checked.lines);
  });
  const shared = model.conditions.length > 0;

  const rows = ruleBuilderActionRows(model);
  const known = new Set(schema.outputs.map((output) => output.id));
  const rowOf = new Map<string, number>();
  const helperOf = new Map<string, string>();
  const rowBlocks: string[] = [];
  const unconditioned = rows.filter((row) => row.conditions.length === 0);
  if (!shared && unconditioned.length === rows.length)
    problems.push({ code: "BUILDER_NO_CONDITIONS" });

  rows.forEach((row, actionIndex) => {
    const subject = ruleBuilderRowSubject(schema, row);
    if (!subject) {
      problems.push({ code: "BUILDER_OUTPUT_NOT_IN_SCOPE", actionIndex });
    } else if (!row.output) {
      problems.push({
        code: row.action
          ? "BUILDER_ACTION_CHOICE_REQUIRED"
          : "BUILDER_ACTION_REQUIRED",
        actionIndex,
      });
    } else if (!known.has(row.output)) {
      problems.push({
        code: "BUILDER_OUTPUT_UNKNOWN",
        output: row.output,
        actionIndex,
      });
    } else if (!subject.outputs.includes(row.output)) {
      problems.push({
        code: "BUILDER_OUTPUT_NOT_IN_SCOPE",
        output: row.output,
        actionIndex,
      });
    } else if (rowOf.has(row.output)) {
      problems.push({
        code: "BUILDER_OUTPUTS_CONFLICT",
        output: row.output,
        outputs: [row.output],
        actionIndex,
      });
    } else {
      rowOf.set(row.output, actionIndex);
    }

    if (
      !shared &&
      row.conditions.length === 0 &&
      unconditioned.length < rows.length
    )
      problems.push({ code: "BUILDER_NO_CONDITIONS", actionIndex });
    const fields = new Map(
      ruleBuilderSubjectFields(schema, variant, subject).map((field) => [
        field.path,
        field,
      ]),
    );
    const bodies: string[][] = [];
    row.conditions.forEach((condition, conditionIndex) => {
      const checked = checkCondition(schema, condition, fields);
      if ("problem" in checked)
        problems.push({ code: checked.problem, actionIndex, conditionIndex });
      else bodies.push(checked.lines);
    });
    let helper = schema.helperRule;
    if (row.conditions.length > 0) {
      helper = `${schema.helperRule}_${actionIndex + 1}`;
      const requires = shared ? [schema.helperRule] : [];
      const joined = row.join === "ALL" ? [bodies.flat()] : bodies;
      for (const lines of joined)
        rowBlocks.push(helperBlock(helper, [...requires, ...lines]));
    }
    if (rowOf.get(row.output) === actionIndex) helperOf.set(row.output, helper);
  });

  for (const rule of schema.outputRules) {
    if (rule.rule === "at_most_one") continue;
    const of = rule.of ?? schema.outputs.map((output) => output.id);
    if (of.some((id) => rowOf.has(id))) continue;
    problems.push(
      rule.of
        ? { code: "BUILDER_OUTPUT_REQUIRED", outputs: [...rule.of] }
        : { code: "BUILDER_NO_OUTPUTS" },
    );
  }

  const chosen = outputsForRows(rows, model.outputs);
  const blocks: string[] = [];
  for (const output of schema.outputs) {
    const actionIndex = rowOf.get(output.id);
    if (actionIndex === undefined) continue;
    const conflicts = ruleBuilderConflicts(schema, output.id, chosen);
    if (conflicts.length > 0) {
      problems.push({
        code: "BUILDER_OUTPUTS_CONFLICT",
        output: output.id,
        outputs: conflicts,
        actionIndex,
      });
      continue;
    }
    const missing = ruleBuilderMissingRequirements(schema, output.id, chosen);
    if (missing.length > 0) {
      problems.push({
        code: "BUILDER_OUTPUT_NEEDS_OTHER",
        output: output.id,
        outputs: missing,
        actionIndex,
      });
      continue;
    }
    const checked = outputBlocks(
      schema,
      output,
      chosen[output.id],
      helperOf.get(output.id),
    );
    if ("problem" in checked)
      problems.push({
        code: checked.problem,
        output: output.id,
        actionIndex,
        ...(checked.part ? { part: checked.part } : {}),
      });
    else blocks.push(...checked.blocks);
  }

  if (problems.length > 0) return { ok: false, problems };

  const sharedBlocks = shared
    ? (model.join === "ALL" ? [sharedBodies.flat()] : sharedBodies).map(
        (lines) => helperBlock(schema.helperRule, lines),
      )
    : [];
  return {
    ok: true,
    source: `${schema.preamble}${[...sharedBlocks, ...rowBlocks, ...blocks].join("\n\n")}\n`,
  };
}

/// True when `source` is what the builder writes for this model, either as
/// generated or as the API hands a stored source back to the editor, with the
/// preamble removed.
export function isRuleBuilderSource(
  schema: RuleBuilderSchema,
  model: RuleBuilderModel,
  variant: string | null,
  source: string,
): boolean {
  const result = generateRuleSource(schema, model, variant);
  if (!result.ok) return false;
  return (
    source === result.source ||
    source === result.source.slice(schema.preamble.length)
  );
}

// ── Model documents ───────────────────────────────────────────────────

/// A new rule's starting point: one unfinished condition and no output.
export function emptyRuleBuilderModel(
  schema: RuleBuilderSchema,
): RuleBuilderModel {
  return {
    version: RULE_BUILDER_MODEL_VERSION,
    family: schema.family,
    join: "ALL",
    conditions: [{ field: "", operator: "", value: "" }],
    outputs: {},
    ...(schema.subjects && schema.subjects.length > 0 ? { actions: [] } : {}),
  };
}

/// Nothing has been chosen yet, so leaving the builder loses nothing.
export function isBlankRuleBuilderModel(model: RuleBuilderModel): boolean {
  return (
    Object.keys(model.outputs).length === 0 &&
    model.conditions.every(blankCondition) &&
    (model.actions ?? []).every(
      (row) =>
        !row.output && !row.action && row.conditions.every(blankCondition),
    )
  );
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isStringList(value: unknown): value is string[] {
  return (
    Array.isArray(value) && value.every((item) => typeof item === "string")
  );
}

function parseOutputValue(
  output: RuleBuilderOutput,
  value: unknown,
): RuleBuilderOutputValue | null {
  switch (output.value.kind) {
    case "flag":
      return value === true ? true : null;
    case "text_list":
    case "number_list":
      return isStringList(value) ? [...value] : null;
    case "structured": {
      if (!isRecord(value)) return null;
      const ids = output.value.parts.map((part) => part.id);
      if (Object.keys(value).some((key) => !ids.includes(key))) return null;
      const parts: Record<string, string> = {};
      for (const id of ids) {
        if (typeof value[id] !== "string") return null;
        parts[id] = value[id];
      }
      return parts;
    }
    default:
      return typeof value === "string" ? value : null;
  }
}

/// Read a stored model document for this schema. Anything that is not the
/// current version of this family, or that this build does not recognise, is
/// null: the rule then opens as Rego.
export function parseRuleBuilderModel(
  schema: RuleBuilderSchema,
  document: unknown,
): RuleBuilderModel | null {
  if (!isRecord(document)) return null;
  if (
    document.version !== RULE_BUILDER_MODEL_VERSION ||
    document.family !== schema.family
  )
    return null;
  const value = document;
  if (value.join !== "ALL" && value.join !== "ANY") return null;
  if (!Array.isArray(value.conditions)) return null;

  const operators = new Set(
    Object.values(schema.kinds).flatMap((kind) =>
      kind.operators.map((operator) => operator.id),
    ),
  );
  const parseConditions = (
    entries: unknown[],
  ): RuleBuilderCondition[] | null => {
    const parsed: RuleBuilderCondition[] = [];
    for (const entry of entries) {
      if (!isRecord(entry)) return null;
      const { field, operator, value: text } = entry;
      if (typeof field !== "string" || typeof text !== "string") return null;
      if (typeof operator !== "string") return null;
      if (operator !== "" && !operators.has(operator)) return null;
      parsed.push({ field, operator, value: text });
    }
    return parsed;
  };
  const conditions = parseConditions(value.conditions);
  if (!conditions) return null;

  if (!isRecord(value.outputs)) return null;
  const outputs: Record<string, RuleBuilderOutputValue> = {};
  for (const [id, entry] of Object.entries(value.outputs)) {
    const output = schema.outputs.find((candidate) => candidate.id === id);
    if (!output) return null;
    const parsed = parseOutputValue(output, entry);
    if (parsed === null) return null;
    outputs[id] = parsed;
  }

  const model: RuleBuilderModel = {
    version: RULE_BUILDER_MODEL_VERSION,
    family: schema.family,
    join: value.join,
    conditions,
    outputs,
  };
  if (!schema.subjects || schema.subjects.length === 0) {
    return value.actions === undefined ? model : null;
  }
  if (!Array.isArray(value.actions)) return null;
  const actions: RuleBuilderActionRow[] = [];
  for (const entry of value.actions) {
    if (!isRecord(entry)) return null;
    const { subject, output, join, action } = entry;
    if (subject !== undefined) {
      if (typeof subject !== "string") return null;
      if (!schema.subjects.some((candidate) => candidate.id === subject))
        return null;
    }
    if (typeof output !== "string") return null;
    if (
      output !== "" &&
      !schema.outputs.some((candidate) => candidate.id === output)
    )
      return null;
    if (action !== undefined) {
      // Only an action still waiting for its choice names one.
      if (typeof action !== "string" || output !== "") return null;
      if (
        !schema.outputs.some(
          (candidate) => candidate.choice?.actionLabelKey === action,
        )
      )
        return null;
    }
    if (join !== "ALL" && join !== "ANY") return null;
    if (!Array.isArray(entry.conditions)) return null;
    const rowConditions = parseConditions(entry.conditions);
    if (!rowConditions) return null;
    actions.push({
      ...(subject !== undefined ? { subject } : {}),
      output,
      ...(action !== undefined ? { action } : {}),
      join,
      conditions: rowConditions,
    });
  }
  // Every chosen value belongs to a row.
  if (
    Object.keys(outputs).some((id) => !actions.some((row) => row.output === id))
  )
    return null;
  return { ...model, actions };
}
