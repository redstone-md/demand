import { stripCodes } from "./colour-codes";
import type { ConsoleEntry } from "./console-buffer";

/** Who is online, as far as the console shows; `max` is known once `list` was answered. */
export interface Roster {
  names: string[];
  max?: number;
}

const JOINED = /^(\w{1,16}) joined the game/;
const LEFT = /^(\w{1,16}) left the game/;
const LIST = /There are (\d+) of a max(?: of)? (\d+) players online:?\s*(.*)$/;

/** Reads joins, leaves and answers to `list` from the console, for games the agent does not count and for
 * names beyond the sample it reports. A start, stop or crash empties the list. */
export function rosterOf(entries: readonly ConsoleEntry[]): Roster {
  const names = new Set<string>();
  let max: number | undefined;
  for (const entry of entries) {
    if (entry.kind === "system") {
      if (entry.event !== "online") names.clear();
      continue;
    }
    if (entry.kind !== "output") continue;
    const message = stripCodes(entry.parsed.message);
    const list = LIST.exec(message);
    if (list) {
      max = Number(list[2]);
      names.clear();
      for (const name of list[3].split(/,\s*/)) if (/^\w{1,16}$/.test(name)) names.add(name);
      continue;
    }
    const joined = JOINED.exec(message);
    if (joined) names.add(joined[1]);
    const left = LEFT.exec(message);
    if (left) names.delete(left[1]);
  }
  return { names: [...names].sort((a, b) => a.localeCompare(b)), max };
}
