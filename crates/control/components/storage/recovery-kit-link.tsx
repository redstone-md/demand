import { FileDown } from "lucide-react";
import { useTranslations } from "use-intl";

import { Button } from "@/components/ui/button";

/** Downloads the recovery kit JSON from `href`, with the hint on why to keep it. */
export function RecoveryKitLink({ href, id }: { href: string; id: string }) {
  const t = useTranslations("storage.kit");
  const hintId = `${id}-kit-hint`;
  return (
    <div className="grid gap-1.5">
      <Button asChild size="sm" variant="outline" className="justify-self-start">
        <a href={href} download aria-describedby={hintId}>
          <FileDown aria-hidden="true" /> {t("download")}
        </a>
      </Button>
      <p id={hintId} className="text-xs leading-relaxed text-muted-foreground">
        {t("hint")}
      </p>
    </div>
  );
}
