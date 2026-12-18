import type { ConsoleEntry } from "./console-buffer";

/** `HH:MM:SS` of a Unix millisecond time in the reader's zone; the console renders only in the browser. */
export function clockTime(at: number): string {
  const date = new Date(at);
  const two = (n: number) => String(n).padStart(2, "0");
  return `${two(date.getHours())}:${two(date.getMinutes())}:${two(date.getSeconds())}`;
}

/** A duration as its two largest units: `1d 2h`, `3h 4m`, `5m 6s`. */
export function formatUptime(ms: number): string {
  const total = Math.max(0, Math.floor(ms / 1000));
  const days = Math.floor(total / 86400);
  const hours = Math.floor((total % 86400) / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  const seconds = total % 60;
  if (days > 0) return `${days}d ${hours}h`;
  if (hours > 0) return `${hours}h ${minutes}m`;
  return `${minutes}m ${seconds}s`;
}

/** Levels the level chips group together. */
export type LevelFilter = "all" | "warnings" | "errors";

const ERRORS = new Set(["ERROR", "SEVERE", "FATAL"]);

/** Whether an entry passes the level chips; only output lines carry a level. */
export function passesLevel(entry: ConsoleEntry, filter: LevelFilter): boolean {
  if (filter === "all") return true;
  const level = entry.parsed.level;
  if (!level) return false;
  return filter === "errors" ? ERRORS.has(level) : level === "WARN" || ERRORS.has(level);
}

/** The pill colours of a level: blue info, amber warnings, red errors, grey for the rest. */
export function levelTone(level: string): string {
  if (level === "INFO") return "bg-info/15 text-info";
  if (level === "WARN") return "bg-warning/15 text-warning";
  if (ERRORS.has(level)) return "bg-danger/15 text-danger";
  return "bg-muted-foreground/15 text-muted-foreground";
}

/** Saves `text` as a file through a temporary link. */
export function saveText(name: string, text: string) {
  const url = URL.createObjectURL(new Blob([text], { type: "text/plain;charset=utf-8" }));
  const link = document.createElement("a");
  link.href = url;
  link.download = name;
  link.click();
  URL.revokeObjectURL(url);
}
