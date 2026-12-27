import { useLocale } from "volt-rs/navigation";

/** Returns a function that writes a Unix time in seconds as a date and time in UTC, the same on server and client. */
export function useUtcTime(): (seconds: number) => string {
  const locale = useLocale();
  return (seconds) =>
    new Date(seconds * 1000).toLocaleString(locale, { dateStyle: "medium", timeStyle: "short", timeZone: "UTC" });
}
