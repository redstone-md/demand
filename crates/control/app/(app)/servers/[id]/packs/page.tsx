import type { PageProps } from "@volt/api";
import { ArrowLeft } from "lucide-react";
import { useState } from "react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { PackCatalogue } from "@/components/packs/pack-catalogue";
import { SwitchPackDialog, type PickedPack } from "@/components/packs/switch-pack-dialog";
import { UploadPackDialog } from "@/components/packs/upload-pack-dialog";
import { Button } from "@/components/ui/button";

export const metadata = { title: "Modpacks" };

/** The modpacks an existing server can be moved to. */
export default function ServerPacksPage({ data }: PageProps<"/servers/[id]/packs">) {
  const t = useTranslations("packs.switch");
  const [picked, setPicked] = useState<PickedPack | null>(null);
  const { detail, shelf } = data;
  const { server, pack } = detail;
  return (
    <section className="@container flex min-h-0 flex-1 flex-col rounded-2xl border bg-card">
      <header className="flex flex-wrap items-center gap-x-3 gap-y-3 border-b px-4 py-4 @4xl:px-6">
        <Button asChild size="icon" variant="ghost">
          <Link href={`/servers/${server.id}/${server.capabilities.includes("server.files") ? "plugins" : "settings"}`} aria-label={t("back")} title={t("back")}>
            <ArrowLeft />
          </Link>
        </Button>
        <div className="min-w-0 flex-1 basis-52">
          <h2 className="truncate text-lg leading-tight font-semibold">{t("title", { server: server.name })}</h2>
          <p className="truncate text-sm text-muted-foreground">{pack ? t("now", { pack: `${pack.title} ${pack.versionName}` }) : t("lead")}</p>
        </div>
        <UploadPackDialog onUploaded={(project) => setPicked({ source: "file", project })} />
      </header>
      <PackCatalogue shelf={shelf} onPick={(card, version) => setPicked({ source: card.source, project: card.id, card, version })} />
      <SwitchPackDialog detail={detail} picked={picked} onClose={() => setPicked(null)} />
    </section>
  );
}
