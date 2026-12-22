import { FIELDS, NUMBERED, SECTIONS, sectionOf, type FieldDef, type SectionId } from "./schema";

/** `server.properties` as last read from the machine. */
export interface Saved {
  exists: boolean;
  values: ReadonlyMap<string, string>;
  hash: string;
  /** `server-icon.png` as a data URL. */
  icon?: string;
}

/** Unsaved edits layered over `Saved`: new values of changed or added keys, and keys to delete. */
export interface Draft {
  changes: Readonly<Record<string, string>>;
  removed: readonly string[];
  /** A new icon as a data URL, `null` to remove the saved one. */
  icon?: string | null;
}

export const EMPTY_DRAFT: Draft = { changes: {}, removed: [] };

/** What a key reads as before any edit: its saved value, or the vanilla default of a typed key. */
export function baseline(saved: Saved, key: string): string | undefined {
  return saved.values.get(key) ?? FIELDS.get(key)?.fallback;
}

/** The name of a choice an old file holds as a number; any other value as it is. */
export const named = (key: string, value: string) => NUMBERED[key]?.[Number(value.trim() || Number.NaN)] ?? value;

/** Equal for the game: an old file's number and the name it stands for are the same setting. */
const same = (key: string, a: string | undefined, b: string) => a === b || (a !== undefined && named(key, a) === b);

/** The value a key has with the draft applied; `undefined` for an untyped key the file lacks. */
export function valueOf(draft: Draft, saved: Saved, key: string): string | undefined {
  return Object.hasOwn(draft.changes, key) ? draft.changes[key] : baseline(saved, key);
}

/** Sets `key`; setting it back to the saved value drops it from the draft. A removed key comes back. */
export function setValue(draft: Draft, saved: Saved, key: string, value: string): Draft {
  const changes = { ...draft.changes };
  const removed = draft.removed.filter((item) => item !== key);
  if (same(key, baseline(saved, key), value)) delete changes[key];
  else changes[key] = value;
  return { ...draft, changes, removed };
}

/** Removes a saved key; a key only added in this draft is just dropped. */
export function removeKey(draft: Draft, saved: Saved, key: string): Draft {
  const changes = { ...draft.changes };
  delete changes[key];
  const removed = saved.values.has(key) && !draft.removed.includes(key) ? [...draft.removed, key] : draft.removed;
  return { ...draft, changes, removed };
}

export function restoreKey(draft: Draft, key: string): Draft {
  return { ...draft, removed: draft.removed.filter((item) => item !== key) };
}

export const isChanged = (draft: Draft, key: string) => Object.hasOwn(draft.changes, key) || draft.removed.includes(key);

/** Puts in another icon; the saved one, or none when there is none, is no change. */
export function setIcon(draft: Draft, saved: Saved, icon: string | null): Draft {
  return { ...draft, icon: icon === (saved.icon ?? null) ? undefined : icon };
}

export const iconOf = (draft: Draft, saved: Saved) => (draft.icon === undefined ? saved.icon : (draft.icon ?? undefined));

/** Unsaved changes per section, and in all. */
export function counts(draft: Draft): { sections: Partial<Record<SectionId, number>>; total: number } {
  const sections: Partial<Record<SectionId, number>> = draft.icon === undefined ? {} : { listing: 1 };
  for (const key of [...Object.keys(draft.changes), ...draft.removed]) sections[sectionOf(key)] = (sections[sectionOf(key)] ?? 0) + 1;
  return { sections, total: Object.values(sections).reduce((sum, count) => sum + count, 0) };
}

/** Why a number field's text is not acceptable, if it is not. */
export function numberError(field: FieldDef, raw: string): "number" | "range" | null {
  const text = raw.trim();
  if (!/^-?\d+$/.test(text)) return "number";
  const value = Number(text);
  if ((field.min !== undefined && value < field.min) || (field.max !== undefined && value > field.max)) return "range";
  return null;
}

/** Keys whose drafted value cannot be saved. Saved values are not judged: they stay as they are. */
export function invalidKeys(draft: Draft): string[] {
  return Object.entries(draft.changes)
    .filter(([key, value]) => {
      const field = FIELDS.get(key);
      return (field?.kind === "number" && numberError(field, value) !== null) || /[\r\n]/.test(key);
    })
    .map(([key]) => key);
}

/** Keys every game version writes on start; a file without them was written by hand or not yet by the game. */
const GAME_WRITTEN = ["level-name", "gamemode", "difficulty", "max-players"];

/** Whether the game has written the file; a sparse one lacks keys for other reasons than the version. */
const gameWritten = (saved: Saved) => GAME_WRITTEN.every((key) => saved.values.has(key));

/** A key this server's version does not read: its file, written by the game, lacks it. */
export const isAbsent = (field: FieldDef, saved: Saved) =>
  (field.gamerule !== undefined || field.versioned === true) && gameWritten(saved) && !saved.values.has(field.key);

export interface DiffLine {
  section: SectionId;
  key: string;
  kind: "changed" | "added" | "removed";
  before?: string;
  after?: string;
}

/** Every change of the draft, by section and key. */
export function diff(draft: Draft, saved: Saved): DiffLine[] {
  const lines: DiffLine[] = [
    ...Object.entries(draft.changes).map(([key, after]): DiffLine => {
      const before = saved.values.get(key);
      return { section: sectionOf(key), key, kind: before === undefined ? "added" : "changed", before, after };
    }),
    ...draft.removed.map((key): DiffLine => ({ section: sectionOf(key), key, kind: "removed", before: saved.values.get(key) })),
  ];
  const place = (line: DiffLine) => SECTIONS.findIndex(({ id }) => id === line.section);
  return lines.sort((a, b) => place(a) - place(b) || a.key.localeCompare(b.key));
}

/** Text inputs hold one line: a line break shows as `\n`, the spelling the file uses. */
export const toInput = (value: string) => value.replace(/\r?\n/g, "\\n");
export const fromInput = (text: string) => text.replace(/\\n/g, "\n");
