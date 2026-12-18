/** Commands kept per server. */
export const HISTORY_LIMIT = 20;

const storageKey = (serverId: string) => `demand.console.history.${serverId}`;

/** The commands sent to one server, newest first, kept in local storage so they survive reloads. */
export class CommandHistory {
  private constructor(
    private readonly serverId: string,
    readonly entries: readonly string[],
    private readonly limit: number,
  ) {}

  /** The stored history of `serverId`; empty on the server, where there is no storage. */
  static load(serverId: string, limit = HISTORY_LIMIT): CommandHistory {
    let entries: string[] = [];
    try {
      const stored: unknown = JSON.parse(window.localStorage.getItem(storageKey(serverId)) ?? "[]");
      if (Array.isArray(stored)) entries = stored.filter((item): item is string => typeof item === "string");
    } catch {
      // No storage (server render, private mode) or a damaged entry: start empty.
    }
    return new CommandHistory(serverId, entries.slice(0, limit), limit);
  }

  static empty(serverId: string): CommandHistory {
    return new CommandHistory(serverId, [], HISTORY_LIMIT);
  }

  /** A history with `command` first; sending a known command again moves it to the front. */
  add(command: string): CommandHistory {
    const entries = [command, ...this.entries.filter((entry) => entry !== command)].slice(0, this.limit);
    try {
      window.localStorage.setItem(storageKey(this.serverId), JSON.stringify(entries));
    } catch {
      // A full or blocked storage keeps the history for this page only.
    }
    return new CommandHistory(this.serverId, entries, this.limit);
  }
}
