import { useFormatter, useLocale } from "use-intl";

const DAY_MS = 24 * 3600 * 1000;

/** Words Unix seconds as "5 minutes ago" on the same day and as "yesterday" or "3 days ago" later. */
export function useDaysAgo(): (seconds: number) => string {
  const format = useFormatter();
  const locale = useLocale();
  return (seconds) => {
    const now = new Date();
    const at = new Date(seconds * 1000);
    const days = Math.round((new Date(now).setHours(0, 0, 0, 0) - new Date(at).setHours(0, 0, 0, 0)) / DAY_MS);
    if (days <= 0) return format.relativeTime(at, now);
    return new Intl.RelativeTimeFormat(locale, { numeric: "auto" }).format(-days, "day");
  };
}
