import { importEggFile, importEggUrl } from "@volt/api";
import { FileDown } from "lucide-react";
import { useTranslations } from "use-intl";

import { ActionForm } from "@/components/forms/action-form";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger } from "@/components/ui/dialog";

/** Admin-only: import an egg by URL or as an uploaded file. A known egg is replaced by the new version. */
export function ImportDialog() {
  const t = useTranslations("games");
  return (
    <Dialog>
      <DialogTrigger asChild>
        <Button variant="outline">
          <FileDown /> {t("importTitle")}
        </Button>
      </DialogTrigger>
      <DialogContent className="sm:max-w-lg">
        <DialogHeader>
          <DialogTitle>{t("importTitle")}</DialogTitle>
          <DialogDescription>{t("importLead")}</DialogDescription>
        </DialogHeader>
        <ActionForm action={importEggUrl} fields={[{ name: "url", label: t("url"), type: "url" }]} submit={t("importUrl")} />
        <div className="border-t pt-4">
          <ActionForm
            action={importEggFile}
            fields={[{ name: "file", label: t("file"), type: "file", accept: ".json,.yaml,.yml" }]}
            submit={t("importFile")}
            variant="outline"
          />
        </div>
      </DialogContent>
    </Dialog>
  );
}
