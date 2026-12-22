import { useSyncExternalStore } from "react";

/** A phone by its width, a tablet by the finger: a large tablet held sideways is as wide as a laptop. */
const TOUCH_SCREEN = "(max-width: 47.99rem), (pointer: coarse)";

function subscribe(changed: () => void) {
  const query = window.matchMedia(TOUCH_SCREEN);
  query.addEventListener("change", changed);
  return () => query.removeEventListener("change", changed);
}

/** Whether the page is on a phone or a tablet. The server does not know and says no. */
export function useTouchScreen(): boolean {
  return useSyncExternalStore(
    subscribe,
    () => window.matchMedia(TOUCH_SCREEN).matches,
    () => false,
  );
}
