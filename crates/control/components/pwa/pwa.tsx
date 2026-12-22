import { WifiOff } from "lucide-react";
import { useEffect, useSyncExternalStore } from "react";
import { useTranslations } from "use-intl";

import { startPwa } from "@/lib/pwa/install";

function subscribe(listener: () => void) {
  addEventListener("online", listener);
  addEventListener("offline", listener);
  return () => {
    removeEventListener("online", listener);
    removeEventListener("offline", listener);
  };
}

/** Starts the installable app and says when the device is offline, as the page then shows old numbers. */
export function Pwa() {
  const t = useTranslations("pwa");
  const online = useSyncExternalStore(subscribe, () => navigator.onLine, () => true);
  useEffect(startPwa, []);
  return (
    <div role="status" className="pointer-events-none fixed inset-x-0 bottom-4 z-50 flex justify-center px-4">
      {!online && (
        <p className="flex items-center gap-2 rounded-full border bg-popover px-4 py-2 text-sm text-foreground shadow-lg">
          <WifiOff className="size-4 shrink-0 text-danger" aria-hidden="true" />
          {t("offline")}
        </p>
      )}
    </div>
  );
}
