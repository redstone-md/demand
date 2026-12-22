import type { ServerView } from "@volt/api";
import { createContext, useContext, useId } from "react";
import { useTranslations } from "use-intl";

import { isAbsent, isChanged, named, numberError, setValue, valueOf, type Draft, type Saved } from "./draft";
import { FIELDS, messageId, type FieldDef } from "./schema";

export interface Editor {
  server: ServerView;
  saved: Saved;
  draft: Draft;
  /** Keys the egg writes before every start. */
  managed: ReadonlySet<string>;
  /** Show errors of untouched fields too, after an attempt to save. */
  showErrors: boolean;
  edit: (draft: Draft) => void;
}

const EditorContext = createContext<Editor | null>(null);
export const EditorProvider = EditorContext.Provider;

export function useEditor(): Editor {
  const editor = useContext(EditorContext);
  if (!editor) throw new Error("useEditor needs an EditorProvider");
  return editor;
}

/** One typed key, ready for any control. */
export interface Setting {
  field: FieldDef;
  /** For the control's `id`; `${id}-hint` is the element that explains it. */
  id: string;
  value: string;
  /** The value as a switch. */
  on: boolean;
  /** The value as a number; the default while the text is none. */
  number: number;
  label: string;
  hint: string;
  changed: boolean;
  /** Demand writes this key before every start. */
  locked: boolean;
  /** This server's version does not read the key. */
  absent: boolean;
  error?: string;
  set: (value: string | number | boolean) => void;
}

export function useSetting(key: string): Setting {
  const t = useTranslations("properties");
  const id = `${useId()}-${key}`;
  const { saved, draft, managed, showErrors, edit } = useEditor();
  const field = FIELDS.get(key);
  if (!field) throw new Error(`${key} has no typed field`);
  const value = named(key, valueOf(draft, saved, key) ?? "");
  const changed = isChanged(draft, key);
  const locked = managed.has(key);
  const problem = field.kind === "number" && changed ? numberError(field, value) : null;
  // A half-typed number is no mistake yet, but one out of range is worth a word at once.
  const error = problem && (showErrors || problem === "range") ? t(`errors.${problem}`, { min: field.min ?? 0, max: field.max ?? 0 }) : undefined;
  return {
    field,
    id,
    value,
    on: value.trim().toLowerCase() === "true",
    number: /^-?\d+$/.test(value.trim()) ? Number(value) : Number(field.fallback),
    label: t(`fields.${messageId(key)}.label`),
    hint: locked ? t("managed") : t(`fields.${messageId(key)}.hint`),
    changed,
    locked,
    absent: isAbsent(field, saved),
    error,
    set: (next) => edit(setValue(draft, saved, key, String(next))),
  };
}
