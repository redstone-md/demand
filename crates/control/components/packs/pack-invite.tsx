import { Package, PackageSearch } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { Button } from "@/components/ui/button";

/** For a server without a modpack that could run one: the way to the catalogue. */
export function PackInvite({ serverId }: { serverId: string }) {
  const t = useTranslations("packs.invite");
  return (
    <div className="flex flex-wrap items-center gap-x-4 gap-y-3">
      <span className="grid size-12 shrink-0 place-items-center rounded-xl bg-primary/15 text-link">
        <Package className="size-6" aria-hidden="true" />
      </span>
      <div className="min-w-0 flex-1 basis-52">
        <p className="leading-tight font-semibold">{t("title")}</p>
        <p className="mt-1 text-sm text-muted-foreground">{t("text")}</p>
      </div>
      <PackLink serverId={serverId} />
    </div>
  );
}

/** The button to the catalogue. */
export function PackLink({ serverId }: { serverId: string }) {
  const t = useTranslations("packs.invite");
  return (
    <Button asChild size="sm" variant="outline">
      <Link href={`/servers/${serverId}/packs`}>
        <PackageSearch /> {t("open")}
      </Link>
    </Button>
  );
}
