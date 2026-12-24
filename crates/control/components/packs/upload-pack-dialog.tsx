import { FileUp } from "lucide-react";
import { useState } from "react";
import { useTranslations } from "use-intl";
import { useRouter } from "volt-rs/navigation";

import { PackUpload } from "@/components/packs/pack-upload";
import { packHref } from "@/components/packs/source";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger } from "@/components/ui/dialog";

/** The way to a server from the reader's own .mrpack. */
export function UploadPackDialog() {
  const t = useTranslations("packs.upload");
  const router = useRouter();
  const [open, setOpen] = useState(false);
  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogTrigger asChild>
        <Button type="button" variant="outline">
          <FileUp /> {t("open")}
        </Button>
      </DialogTrigger>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>{t("title")}</DialogTitle>
          <DialogDescription>{t("text")}</DialogDescription>
        </DialogHeader>
        <PackUpload onDone={(id) => router.push(packHref("file", id))} />
      </DialogContent>
    </Dialog>
  );
}
