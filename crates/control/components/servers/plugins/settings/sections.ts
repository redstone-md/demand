import type { SettingField } from "@volt/api";

/** Values that share a parent in the file, under its keys. */
export interface Section {
  key: string;
  /** Keys from the top; empty for values at the top of the file. */
  path: string[];
  fields: SettingField[];
}

export const keyOf = (path: string[]) => JSON.stringify(path);

/** The file's fields as flat sections in the file's order: a deep group becomes one with a longer name. */
export function sections(fields: SettingField[]): Section[] {
  const found = new Map<string, Section>();
  for (const field of fields) {
    if (field.kind === "group") continue;
    const path = field.path.slice(0, -1);
    const key = keyOf(path);
    const section = found.get(key) ?? { key, path, fields: [] };
    section.fields.push(field);
    found.set(key, section);
  }
  return [...found.values()];
}

/** The sections with only the fields whose keys or value contain `query`. */
export function matching(all: Section[], query: string): Section[] {
  const needle = query.trim().toLowerCase();
  if (!needle) return all;
  return all.flatMap((section) => {
    const fields = section.fields.filter((field) => [...field.path, field.value].some((text) => text.toLowerCase().includes(needle)));
    return fields.length > 0 ? [{ ...section, fields }] : [];
  });
}

/** A key as people read it: a place in a list counts from 1, `MaxPlayers` gets its space back. */
export function keyLabel(key: string): string {
  if (/^\d+$/.test(key)) return `#${Number(key) + 1}`;
  if (/\s/.test(key)) return key;
  return key.replace(/_/g, " ").replace(/([a-z\d])([A-Z])/g, "$1 $2");
}
