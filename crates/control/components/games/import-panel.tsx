import { importEggFile, importEggUrl } from "@volt/api";
import { useTranslations } from "use-intl";

import { BentoTile } from "@/components/app/bento-tile";
import { ActionForm } from "@/components/forms/action-form";

/** Admin-only: import an egg by URL or as an uploaded file. A known egg is replaced by the new version. */
export function ImportPanel() {
  const t = useTranslations("games");
  return (
    <BentoTile title={t("importTitle")} tone="hero">
      <p className="-mt-2 text-sm text-muted-foreground">{t("importLead")}</p>
      <div className="grid gap-6 @xl:grid-cols-2">
        <ActionForm
          action={importEggUrl}
          fields={[{ name: "url", label: t("url"), type: "url" }]}
          submit={t("importUrl")}
        />
        <ActionForm
          action={importEggFile}
          fields={[{ name: "file", label: t("file"), type: "file", accept: ".json,.yaml,.yml" }]}
          submit={t("importFile")}
          variant="outline"
        />
      </div>
    </BentoTile>
  );
}
