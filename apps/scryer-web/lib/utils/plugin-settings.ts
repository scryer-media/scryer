import type {
  ConditionOpValue,
  ConfigFieldTypeValue,
  FieldCondition,
} from "../types/indexers.ts";

/** Field types as a plugin's descriptor spells them. */
const FIELD_TYPES_BY_WIRE: Record<string, ConfigFieldTypeValue> = {
  string: "STRING",
  password: "PASSWORD",
  multiline: "MULTILINE",
  bool: "BOOL",
  select: "SELECT",
  filtered_select: "FILTERED_SELECT",
  number: "NUMBER",
  path: "PATH",
  tag: "TAG",
  info: "INFO",
};

const CONDITION_OPS_BY_WIRE: Record<string, ConditionOpValue> = {
  eq: "EQ",
  ne: "NE",
  in: "IN",
  not_in: "NOT_IN",
  non_empty: "NON_EMPTY",
};

function lookup<T>(table: Record<string, T>, value: string): T | null {
  return Object.hasOwn(table, value) ? table[value] : null;
}

/** A field type, or null for one this build does not know. */
export function pluginFieldType(value: string): ConfigFieldTypeValue | null {
  return lookup(FIELD_TYPES_BY_WIRE, value);
}

/** A condition operator, or null for one this build does not know. */
export function pluginConditionOp(value: string): ConditionOpValue | null {
  return lookup(CONDITION_OPS_BY_WIRE, value);
}

type WireSettingCondition = { key: string; op: string; values?: string[] };

type SettingState = {
  sensitive: boolean;
  isSet: boolean;
  hasDefault: boolean;
  visible: boolean;
  required: boolean;
  visibleWhenReset: boolean;
  requiredWhenReset: boolean;
  value: string | null;
};

/** One entry of the `installedPluginSettings` response, as sent. */
export type WirePluginSetting = SettingState & {
  definition: {
    key: string;
    label: string;
    field_type: string;
    required: boolean;
    default_value?: string;
    visible_when?: WireSettingCondition;
    required_when?: WireSettingCondition;
    help_text?: string;
    options?: { value: string; label: string }[];
  };
};

/** A field's condition; a null `op` is one this build cannot evaluate. */
export type PluginSettingCondition = Omit<FieldCondition, "op"> & {
  op: ConditionOpValue | null;
};

export type PluginSetting = SettingState & {
  definition: {
    key: string;
    label: string;
    /** Null for a type this build does not know: a plain text field. */
    fieldType: ConfigFieldTypeValue | null;
    required: boolean;
    defaultValue: string | null;
    visibleWhen: PluginSettingCondition | null;
    requiredWhen: PluginSettingCondition | null;
    helpText: string | null;
    options: { value: string; label: string }[];
  };
};

function readCondition(
  condition: WireSettingCondition | undefined,
): PluginSettingCondition | null {
  return condition
    ? {
        key: condition.key,
        op: pluginConditionOp(condition.op),
        values: condition.values ?? [],
      }
    : null;
}

/** Converts the settings response once; nothing after reads its wire names. */
export function readPluginSettings(
  fields: readonly WirePluginSetting[],
): PluginSetting[] {
  return fields.map(({ definition, ...state }) => ({
    ...state,
    definition: {
      key: definition.key,
      label: definition.label,
      fieldType: pluginFieldType(definition.field_type),
      required: definition.required,
      defaultValue: definition.default_value ?? null,
      visibleWhen: readCondition(definition.visible_when),
      requiredWhen: readCondition(definition.required_when),
      helpText: definition.help_text ?? null,
      options: definition.options ?? [],
    },
  }));
}
