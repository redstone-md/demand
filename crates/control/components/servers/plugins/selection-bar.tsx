import type { CatalogHit } from "@volt/api";
import { useState } from "react";
import { useTranslations } from "use-intl";

import { ProjectIcon } from "@/components/servers/plugins/project-icon";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";
import { Button } from "@/components/ui/button";

interface SelectionBarProps {
  selected: CatalogHit[];
  onClear: () => void;
  onInstall: (hits: CatalogHit[]) => void;
}

/** The sticky bar of a bulk install, with its confirmation. */
export function SelectionBar({ selected, onClear, onInstall }: SelectionBarProps) {
  const t = useTranslations("plugins.catalog");
  const [confirming, setConfirming] = useState(false);
  if (selected.length === 0) return null;
  return (
    <>
      <div className="sticky bottom-4 z-10 mx-auto flex w-full max-w-xl items-center justify-between gap-3 rounded-xl border bg-popover px-4 py-3 shadow-lg">
        <span className="text-sm font-medium" role="status">
          {t("selected", { count: selected.length })}
        </span>
        <span className="flex flex-wrap gap-2">
          <Button size="sm" variant="ghost" onClick={onClear}>
            {t("clear")}
          </Button>
          <Button size="sm" onClick={() => setConfirming(true)}>
            {t("installSelected")}
          </Button>
        </span>
      </div>
      <AlertDialog open={confirming} onOpenChange={setConfirming}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>{t("confirmTitle", { count: selected.length })}</AlertDialogTitle>
            <AlertDialogDescription>{t("confirmText")}</AlertDialogDescription>
          </AlertDialogHeader>
          <ul className="flex max-h-64 flex-col gap-2 overflow-y-auto">
            {selected.map((hit) => (
              <li key={hit.projectId} className="flex items-center gap-3 text-sm">
                <ProjectIcon title={hit.title} iconUrl={hit.iconUrl} color={hit.color} className="size-7" />
                <span className="truncate">{hit.title}</span>
              </li>
            ))}
          </ul>
          <AlertDialogFooter>
            <AlertDialogCancel>{t("cancel")}</AlertDialogCancel>
            <AlertDialogAction onClick={() => onInstall(selected)}>{t("installSelected")}</AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </>
  );
}
