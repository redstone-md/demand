import type { InstalledItem } from "@volt/api";
import { Loader2 } from "lucide-react";
import { useTranslations } from "use-intl";

import { jarTitle } from "@/components/servers/plugins/format";
import { ProjectIcon } from "@/components/servers/plugins/project-icon";
import {
  AlertDialog,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/components/ui/alert-dialog";
import { Button } from "@/components/ui/button";

interface RemoveDialogProps {
  item: InstalledItem | null;
  pending: boolean;
  error?: string;
  onClose: () => void;
  onConfirm: (item: InstalledItem) => void;
}

/** Confirms removing a jar, naming the project, its version and the file. */
export function RemoveDialog({ item, pending, error, onClose, onConfirm }: RemoveDialogProps) {
  const t = useTranslations("plugins.remove");
  const title = item ? (item.project?.title ?? jarTitle(item.fileName)) : "";
  return (
    <AlertDialog open={item !== null} onOpenChange={(open) => !open && !pending && onClose()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <div className="flex items-center gap-3">
            <ProjectIcon title={title} iconUrl={item?.project?.iconUrl} color={item?.project?.color} />
            <div className="min-w-0 text-left">
              <AlertDialogTitle className="truncate">{t("title", { name: title })}</AlertDialogTitle>
              {item?.version && <p className="font-mono text-xs text-muted-foreground">{item.version.number}</p>}
            </div>
          </div>
          <AlertDialogDescription>{t("text", { file: item?.fileName ?? "" })}</AlertDialogDescription>
        </AlertDialogHeader>
        {error && <p className="text-sm text-danger">{error}</p>}
        <AlertDialogFooter>
          <AlertDialogCancel disabled={pending}>{t("cancel")}</AlertDialogCancel>
          <Button variant="destructive" disabled={pending} onClick={() => item && onConfirm(item)}>
            {pending && <Loader2 className="animate-spin motion-reduce:animate-none" aria-hidden="true" />}
            {pending ? t("removing") : t("confirm")}
          </Button>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
