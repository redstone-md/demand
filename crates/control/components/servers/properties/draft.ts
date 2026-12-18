import { FIELDS, LEGACY_DIFFICULTY, TAB_IDS, tabOf, type FieldDef, type TabId } from "./schema";

/** `server.properties` as last read from the machine. */
export interface Saved {
  exists: boolean;
  values: ReadonlyMap<string, string>;
  hash: string;
  icon?: string;
}

/** Unsaved edits layered over `Saved`: new values of changed or added keys, and keys to delete. */
export interface Draft {
  changes: Readonly<Record<string, string>>;
  removed: readonly string[];
}

export const EMPTY_DRAFT: Draft = { changes: {}, removed: [] };

/** What a key reads as before any edit: its saved value, or the vanilla default of a typed key. */
export function baseline(saved: Saved, key: string): string | undefined {
  return saved.values.get(key) ?? FIELDS.get(key)?.field.fallback;
}

/** Equal for the game: a legacy difficulty number and its name are the same setting. */
function same(key: string, a: string | undefined, b: string) {
  if (a === b) return true;
  return key === "difficulty" && a !== undefined && LEGACY_DIFFICULTY[a.trim()] === b;
}

/** The value a key has with the draft applied; `undefined` for an untyped key the file lacks. */
export function valueOf(draft: Draft, saved: Saved, key: string): string | undefined {
  return key in draft.changes ? draft.changes[key] : baseline(saved, key);
}

/** Sets `key`; setting it back to the saved value drops it from the draft. A removed key comes back. */
export function setValue(draft: Draft, saved: Saved, key: string, value: string): Draft {
  const changes = { ...draft.changes };
  const removed = draft.removed.filter((item) => item !== key);
  if (same(key, baseline(saved, key), value)) delete changes[key];
  else changes[key] = value;
  return { changes, removed };
}

/** Removes a saved key; a key only added in this draft is just dropped. */
export function removeKey(draft: Draft, saved: Saved, key: string): Draft {
  const changes = { ...draft.changes };
  delete changes[key];
  const removed = saved.values.has(key) && !draft.removed.includes(key) ? [...draft.removed, key] : draft.removed;
  return { changes, removed };
}

export function restoreKey(draft: Draft, key: string): Draft {
  return { changes: draft.changes, removed: draft.removed.filter((item) => item !== key) };
}

export const isChanged = (draft: Draft, key: string) => key in draft.changes || draft.removed.includes(key);

/** Unsaved changes per sub-tab, and in all. */
export function counts(draft: Draft): { tabs: Record<TabId, number>; total: number } {
  const tabs = Object.fromEntries(TAB_IDS.map((tab) => [tab, 0])) as Record<TabId, number>;
  for (const key of [...Object.keys(draft.changes), ...draft.removed]) tabs[tabOf(key)] += 1;
  return { tabs, total: Object.values(tabs).reduce((sum, count) => sum + count, 0) };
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
      const field = FIELDS.get(key)?.field;
      return (field?.kind === "number" && numberError(field, value) !== null) || /[\r\n]/.test(key);
    })
    .map(([key]) => key);
}

/** Keys every game version writes on start; a file without them was written by hand or not yet by the game. */
const GAME_WRITTEN = ["level-name", "gamemode", "difficulty", "max-players"];

/** A key the running version moved to a game rule: a file the game has written lacks it. A sparse or
 * never-written file lacks keys for other reasons, so nothing counts as moved then. */
export const movedToGamerule = (field: FieldDef, saved: Saved) =>
  field.gamerule !== undefined &&
  GAME_WRITTEN.every((key) => saved.values.has(key)) &&
  !saved.values.has(field.key);

export interface DiffLine {
  tab: TabId;
  key: string;
  kind: "changed" | "added" | "removed";
  before?: string;
  after?: string;
}

/** Every change of the draft, by sub-tab and key. */
export function diff(draft: Draft, saved: Saved): DiffLine[] {
  const lines: DiffLine[] = [
    ...Object.entries(draft.changes).map(([key, after]): DiffLine => {
      const before = saved.values.get(key);
      return { tab: tabOf(key), key, kind: before === undefined ? "added" : "changed", before, after };
    }),
    ...draft.removed.map((key): DiffLine => ({ tab: tabOf(key), key, kind: "removed", before: saved.values.get(key) })),
  ];
  return lines.sort((a, b) => TAB_IDS.indexOf(a.tab) - TAB_IDS.indexOf(b.tab) || a.key.localeCompare(b.key));
}

/** Text inputs hold one line: a line break shows as `\n`, the spelling the file uses. */
export const toInput = (value: string) => value.replace(/\r?\n/g, "\\n");
export const fromInput = (text: string) => text.replace(/\\n/g, "\n");
