import type { ConsoleEvent, ConsoleLine, LineKind } from "@volt/api";

import { stripCodes } from "./colour-codes";
import { parseLine, settleLine, type ParsedLine } from "./line-parser";

/** Lines kept in the browser per open server; the oldest go first. */
export const BUFFER_LIMIT = 5000;

/** A console line ready to show: parsed once when it arrives, not on every render. */
export interface ConsoleEntry {
  /** Unique within the buffer, for list keys. */
  key: number;
  /** Unix milliseconds. */
  at: number;
  kind: LineKind;
  /** The settled text with its colour codes. */
  text: string;
  /** The text without codes, for search and downloads. */
  plain: string;
  parsed: ParsedLine;
  event?: ConsoleEvent | null;
  actor?: string | null;
}

/** The lines of one server's console. Appends in place and bumps `version`, so a view subscribed through
 * `useSyncExternalStore` re-renders without copying thousands of entries per poll. */
export class ConsoleBuffer {
  readonly entries: ConsoleEntry[] = [];
  private version = 0;
  private nextKey = 0;
  private readonly listeners = new Set<() => void>();

  constructor(private readonly limit = BUFFER_LIMIT) {}

  /** Adds lines after the ones shown. */
  append(lines: ConsoleLine[]) {
    if (lines.length === 0) return;
    for (const line of lines) this.entries.push(this.entry(line));
    const overflow = this.entries.length - this.limit;
    if (overflow > 0) this.entries.splice(0, overflow);
    this.changed();
  }

  /** Shows `lines` instead of everything shown so far. */
  replace(lines: ConsoleLine[]) {
    this.entries.length = 0;
    this.append(lines.slice(-this.limit));
    if (lines.length === 0) this.changed();
  }

  get full(): boolean {
    return this.entries.length >= this.limit;
  }

  get capacity(): number {
    return this.limit;
  }

  subscribe = (listener: () => void) => {
    this.listeners.add(listener);
    return () => {
      this.listeners.delete(listener);
    };
  };

  getVersion = () => this.version;

  private entry(line: ConsoleLine): ConsoleEntry {
    const text = line.kind === "output" ? settleLine(line.text) : line.text;
    const plain = stripCodes(text);
    return {
      key: this.nextKey++,
      at: line.at,
      kind: line.kind,
      text,
      plain,
      parsed: line.kind === "output" ? parseLine(text) : { message: text },
      event: line.event,
      actor: line.actor,
    };
  }

  private changed() {
    this.version++;
    for (const listener of this.listeners) listener();
  }
}
