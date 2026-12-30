import type { InstalledItem } from "@volt/api";

/** `1532000` → `1.5M` in the locale's compact notation. */
export function compactNumber(value: number, locale: string): string {
  return new Intl.NumberFormat(locale, { notation: "compact", maximumFractionDigits: 1 }).format(value);
}

/** An ISO date or Unix seconds as a short date in UTC, so the server and the browser render the same text. */
export function shortDate(value: string | number, locale: string): string {
  const date = typeof value === "number" ? new Date(value * 1000) : new Date(value);
  if (Number.isNaN(date.getTime())) return "";
  return date.toLocaleDateString(locale, { year: "numeric", month: "short", day: "numeric", timeZone: "UTC" });
}

/** The newest of Modrinth's game versions, which come oldest first. */
export function newestGameVersion(versions: string[]): string | undefined {
  return versions[versions.length - 1];
}

/** The newest few game versions, newest first, and how many more there are. */
export function versionBadges(versions: string[], shown = 3): { badges: string[]; more: number } {
  // Snapshots and pre-releases only clutter the badges when releases exist.
  const releases = versions.filter((version) => /^\d+(\.\d+)+$/.test(version));
  const newest = [...(releases.length > 0 ? releases : versions)].reverse();
  return { badges: newest.slice(0, shown), more: Math.max(0, newest.length - shown) };
}

/** What to call an installed file: its project's title, what its source says, or its name without the ending. */
export function itemTitle(item: InstalledItem): string {
  return item.project?.title || item.source?.title || item.fileName.replace(/\.(jar|cs)(\.disabled)?$/, "");
}
