import { useEffect } from "react";
import { useRouter } from "volt-rs/navigation";

/** How often agents report; refreshing faster shows nothing new. Matches the gateway's `HEARTBEAT_SECONDS`. */
export const HEARTBEAT_SECONDS = 30;

/** Reloads the route's data every `seconds` while the tab is visible, so live figures stay current. */
export function useAutoRefresh(seconds: number) {
  const router = useRouter();
  useEffect(() => {
    const timer = setInterval(() => {
      if (document.visibilityState === "visible") router.refresh();
    }, seconds * 1000);
    return () => clearInterval(timer);
  }, [router, seconds]);
}
