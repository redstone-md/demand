const UNITS = ["B", "KiB", "MiB", "GiB", "TiB"];

/** `17179869184` → `16 GiB`; one decimal under 10 units unless `digits` says otherwise. */
export function formatBytes(bytes: number, digits?: number): string {
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < UNITS.length - 1) {
    value /= 1024;
    unit += 1;
  }
  const places = digits ?? (value < 10 && unit > 0 ? 1 : 0);
  return `${value.toFixed(places)} ${UNITS[unit]}`;
}

/** Unix seconds as a short date and time in UTC, so the server and the browser render the same text. */
export function formatMoment(seconds: number, locale: string): string {
  return new Date(seconds * 1000).toLocaleString(locale, {
    year: "numeric",
    month: "short",
    day: "numeric",
    hour: "numeric",
    minute: "2-digit",
    timeZone: "UTC",
    timeZoneName: "short",
  });
}

/** `273600` → `3d 4h` in the locale's short units; minutes under an hour. */
export function formatDuration(seconds: number, locale: string): string {
  const unit = (value: number, name: "day" | "hour" | "minute") =>
    new Intl.NumberFormat(locale, { style: "unit", unit: name, unitDisplay: "narrow" }).format(value);
  const days = Math.floor(seconds / 86400);
  const hours = Math.floor((seconds % 86400) / 3600);
  if (days > 0) return `${unit(days, "day")} ${unit(hours, "hour")}`;
  if (hours > 0) return `${unit(hours, "hour")} ${unit(Math.floor((seconds % 3600) / 60), "minute")}`;
  return unit(Math.max(1, Math.floor(seconds / 60)), "minute");
}

/** A share from 0 to 1 as a percentage; one decimal under 10%, so small loads do not read as zero. */
export function formatShare(share: number): string {
  const percent = share * 100;
  if (percent > 0 && percent < 0.1) return "<0.1%";
  return `${percent > 0 && percent < 10 ? percent.toFixed(1) : Math.round(percent)}%`;
}
