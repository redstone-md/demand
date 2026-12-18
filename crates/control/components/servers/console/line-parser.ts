/** A console line split into the parts the view styles separately. */
export interface ParsedLine {
  /** `HH:MM:SS` as the game printed it. */
  time?: string;
  /** Upper-cased; `WARNING` becomes `WARN`. */
  level?: string;
  message: string;
}

/** Levels with a tone of their own; anything else renders grey. */
export const KNOWN_LEVELS = ["TRACE", "DEBUG", "INFO", "WARN", "ERROR", "SEVERE", "FATAL"] as const;

// Each shape yields [time, level, message]; the first that matches wins.
const SHAPES: { pattern: RegExp; pick: (m: RegExpExecArray) => [string, string, string] }[] = [
  // Vanilla, Paper and Fabric: `[14:03:22] [Server thread/INFO]: …`, Forge adds ` [logger]` before the colon.
  {
    pattern: /^\[(\d{1,2}:\d{2}:\d{2})\] \[[^\]]*\/([A-Za-z]+)\](?: \[[^\]]*\])?:? ?(.*)$/,
    pick: (m) => [m[1], m[2], m[3]],
  },
  // Spigot and the Paper console: `[14:03:22 INFO]: …`.
  { pattern: /^\[(\d{1,2}:\d{2}:\d{2}) ([A-Za-z]+)\]:? ?(.*)$/, pick: (m) => [m[1], m[2], m[3]] },
  // Proxies and launchers: `[2026-03-09 15:45:12:865 INFO] …`.
  {
    pattern: /^\[\d{4}-\d{2}-\d{2}[ T](\d{2}:\d{2}:\d{2})[.,:]\d{1,3} ([A-Za-z]+)\]:? ?(.*)$/,
    pick: (m) => [m[1], m[2], m[3]],
  },
  // ISO-ish: `2026-03-09 15:45:12,865 INFO …`.
  {
    pattern: /^\d{4}-\d{2}-\d{2}[ T](\d{2}:\d{2}:\d{2})[.,:]\d{1,3} ([A-Za-z]+):? (.*)$/,
    pick: (m) => [m[1], m[2], m[3]],
  },
];

// Escape sequences in front of the time, which some servers colour.
const LEADING_ESCAPES = /^(?:\x1b\[[0-?]*[ -/]*[@-~])+/;

/** Applies carriage returns (only the text after the last one stays) and backspaces, and drops trailing
 * whitespace, as a terminal would before showing the line. */
export function settleLine(raw: string): string {
  let text = raw.replace(/[\s\r]+$/, "");
  const cr = text.lastIndexOf("\r");
  if (cr >= 0) text = text.slice(cr + 1);
  if (!text.includes("\b")) return text;
  const out: string[] = [];
  for (const char of text) {
    if (char === "\b") out.pop();
    else out.push(char);
  }
  return out.join("");
}

/** Splits a settled line into time, level and message; unknown shapes keep the whole line as the message. */
export function parseLine(line: string): ParsedLine {
  const head = line.replace(LEADING_ESCAPES, "");
  for (const { pattern, pick } of SHAPES) {
    const match = pattern.exec(head);
    if (!match) continue;
    const [time, level, message] = pick(match);
    const upper = level.toUpperCase();
    return { time: time.padStart(8, "0"), level: upper === "WARNING" ? "WARN" : upper, message };
  }
  return { message: line };
}
