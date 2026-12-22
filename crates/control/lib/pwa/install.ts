import { useSyncExternalStore } from "react";

/** Chromium's offer to install the page; other browsers have no such event. */
interface InstallPrompt extends Event {
  prompt(): Promise<{ outcome: "accepted" | "dismissed" }>;
}

/** `ready`: the browser can install now. `ios`: only the Share menu does. `installed`: the panel runs as an app. */
export type InstallState = "unknown" | "ready" | "ios" | "installed";

let offer: InstallPrompt | null = null;
let state: InstallState = "unknown";
const listeners = new Set<() => void>();

function set(next: InstallState) {
  state = next;
  for (const listener of listeners) listener();
}

function isIos(): boolean {
  // An iPad calls itself a Mac, but no Mac has a touch screen.
  return /iPhone|iPad|iPod/.test(navigator.userAgent) || (navigator.userAgent.includes("Macintosh") && navigator.maxTouchPoints > 1);
}

let started = false;

/** Registers the service worker and keeps the browser's offer, which comes once and early. */
export function startPwa() {
  if (started) return;
  started = true;
  // Without it the panel works as before, only not as an app: private windows and plain HTTP refuse it.
  navigator.serviceWorker?.register("/sw.js").catch(() => {});
  if (matchMedia("(display-mode: standalone)").matches) set("installed");
  else if (isIos()) set("ios");
  addEventListener("beforeinstallprompt", (event) => {
    event.preventDefault();
    offer = event as InstallPrompt;
    set("ready");
  });
  addEventListener("appinstalled", () => {
    offer = null;
    set("installed");
  });
}

/** Shows the browser's install dialog; an offer can be used once. */
export async function install() {
  const current = offer;
  if (!current) return;
  offer = null;
  // `appinstalled` follows if the person agrees.
  set("unknown");
  await current.prompt();
}

function subscribe(listener: () => void) {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

export function useInstall(): InstallState {
  return useSyncExternalStore(subscribe, () => state, () => "unknown");
}
