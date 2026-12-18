/** One entry of the prompt's dropdown. */
export interface Suggestion {
  kind: "history" | "player" | "command";
  /** What the entry shows. */
  label: string;
  /** The whole input after choosing it. */
  value: string;
}

/** Commands most servers know, offered after history and players. */
const COMMON_COMMANDS = [
  "say",
  "tp",
  "gamemode",
  "whitelist add",
  "op",
  "kick",
  "ban",
  "stop",
  "save-all",
  "time set",
  "weather",
  "gamerule",
  "list",
];

/** Suggestions for `input`: history that starts with it (replaces the line), online players that start with
 * its last word (replace that word), then common commands. An empty input lists the whole history. */
export function suggest(input: string, history: readonly string[], players: readonly string[]): Suggestion[] {
  const lower = input.toLowerCase();
  const found: Suggestion[] = history
    .filter((entry) => entry.toLowerCase().startsWith(lower))
    .map((entry) => ({ kind: "history", label: entry, value: entry }));
  if (input === "") return found;
  const cut = input.lastIndexOf(" ") + 1;
  const word = input.slice(cut).toLowerCase();
  // A player name is only useful as an argument, after the command.
  if (cut > 0) {
    for (const name of players) {
      if (name.toLowerCase().startsWith(word)) found.push({ kind: "player", label: name, value: input.slice(0, cut) + name });
    }
  }
  for (const command of COMMON_COMMANDS) {
    if (command.startsWith(lower) && command !== lower) found.push({ kind: "command", label: command, value: `${command} ` });
  }
  const seen = new Set<string>();
  return found.filter((item) => {
    const key = item.value.trim();
    if (seen.has(key) || key === input.trim()) return false;
    seen.add(key);
    return true;
  });
}
