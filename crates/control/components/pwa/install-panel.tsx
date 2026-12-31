import { CircleCheck, Download, Share } from "lucide-react";
import { useTranslations } from "use-intl";

import { Button } from "@/components/ui/button";
import { install, useInstall } from "@/lib/pwa/install";

/** Installs the panel as an app, or says how where the browser leaves that to its own menu. */
export function InstallPanel() {
  const t = useTranslations("pwa");
  const state = useInstall();
  if (state === "ready") {
    return (
      <Button onClick={install} className="justify-self-start">
        <Download aria-hidden="true" />
        {t("install")}
      </Button>
    );
  }
  const Icon = state === "installed" ? CircleCheck : state === "ios" ? Share : Download;
  return (
    <p className="flex items-start gap-3 rounded-lg border p-4 text-sm text-pretty">
      <Icon className="mt-0.5 size-4 shrink-0 text-link" aria-hidden="true" />
      {t(state === "installed" ? "installed" : state === "ios" ? "ios" : "manual")}
    </p>
  );
}
