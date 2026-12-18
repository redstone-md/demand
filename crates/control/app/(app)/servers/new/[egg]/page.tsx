import type { PageProps } from "@volt/api";
import { ArrowLeft } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { BannerHeader } from "@/components/games/banner-header";
import { NewServerForm } from "@/components/servers/server-form";
import { OwnerSwitcher } from "@/components/team/owners";
import { Button } from "@/components/ui/button";

export const metadata = { title: "New server" };

/** Step two of a new server: its settings for the chosen game, by category. */
export default function NewServerFormPage({ data }: PageProps<"/servers/new/[egg]">) {
  const t = useTranslations("servers.new");
  const { egg } = data;
  return (
    <div className="flex w-full max-w-5xl flex-col gap-6">
      <BannerHeader
        game={{ name: egg.name, seed: egg.id }}
        title={t("formTitle", { game: egg.name })}
        subtitle={t("formLead")}
        size="sm"
        actions={
          <Button asChild variant="outline">
            <Link href="/servers/new">
              <ArrowLeft /> {t("change")}
            </Link>
          </Button>
        }
      >
        {egg.description && (
          <p className="line-clamp-2 pb-5 text-sm leading-relaxed text-muted-foreground">{egg.description}</p>
        )}
      </BannerHeader>
      <OwnerSwitcher owners={data.owners} current={data.owner} path={`/servers/new/${encodeURIComponent(egg.id)}`} />
      <div className="rounded-2xl border bg-card p-5 sm:p-6">
        <NewServerForm
          key={data.owner}
          owner={data.owner}
          egg={egg}
          memory={data.memory}
          ports={data.ports}
          idle={data.idle}
          machines={data.machines}
          cloud={data.cloud}
        />
      </div>
    </div>
  );
}
