import type { EggForm, SettingGroup, VariableField, Words } from "@volt/api";

import type { Field } from "@/components/forms/use-action-form";

/** What a server of this game needs to know from its owner, before anything it can live without. */
const FIRST: SettingGroup[] = ["main", "access", "world", "rules"];

/** The order of the sections. */
export const SETTING_GROUPS: SettingGroup[] = [...FIRST, "network", "updates", "advanced"];

/** A setting as a field with the control that fits its values. */
export function settingField(variable: VariableField, words: (words: Words) => string): Field {
  const { control } = variable;
  const field: Field = {
    name: variable.field,
    label: words(variable.label),
    hint: variable.hint ? words(variable.hint) : undefined,
    defaultValue: variable.value,
    required: variable.required,
  };
  const options = "options" in control ? control.options.map((option) => ({ value: option.value, label: words(option.label) })) : undefined;
  switch (control.kind) {
    case "switch":
      return { ...field, type: "switch", values: { on: control.on, off: control.off }, required: false };
    case "select":
      // A value saved before the game's list changed stays until its owner picks another.
      return { ...field, options: options?.some((option) => option.value === variable.value) ? options : [{ value: variable.value, label: variable.value || "—" }, ...(options ?? [])] };
    case "suggest":
      return { ...field, suggestions: options };
    case "number":
      return { ...field, type: "range", min: control.min ?? undefined, max: control.max ?? undefined, step: control.whole ? undefined : "any" };
    case "secret":
      return { ...field, type: "secret", maxLength: control.max ?? undefined, autoComplete: "off" };
    case "long":
      return { ...field, type: "textarea", rows: 4, maxLength: control.max ?? undefined, wide: true };
    default:
      return { ...field, maxLength: control.max ?? undefined };
  }
}

/** The settings of the game its owner may change. */
export const editableSettings = (egg: EggForm) => egg.variables.filter((variable) => variable.editable);

/** Whether a new server asks for this setting: the everyday ones, and any it cannot start without. */
export function asksFirst(variable: VariableField): boolean {
  return FIRST.includes(variable.group) || (variable.required && !variable.value);
}
