import type { ListEntry } from "@volt/api";

/** Whether `name` is on `list`; the game ignores letter case in names. */
export const listed = (list: ListEntry[] | undefined, name: string): boolean =>
  list?.some((entry) => entry.name.toLowerCase() === name.toLowerCase()) ?? false;
