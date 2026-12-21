import type { PageProps } from "@volt/api";
import { ArrowLeft } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { Page } from "@/components/app/page";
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
    <Page>
      <BannerHeader
        game={{ name: egg.name, seed: egg.id, art: egg.art }}
        title={t("formTitle", { game: egg.name })}
        subtitle={t("formLead")}
        actions={
          <Button asChild variant="outline">
            <Link href="/servers/new">
              <ArrowLeft /> {t("change")}
            </Link>
          </Button>
        }
      >
        {egg.description && (
          <div className="pb-5">
            <p className="line-clamp-2 max-w-3xl text-sm leading-relaxed text-muted-foreground">{egg.description}</p>
          </div>
        )}
      </BannerHeader>
      <OwnerSwitcher owners={data.owners} current={data.owner} path={`/servers/new/${encodeURIComponent(egg.id)}`} />
      <div data-reveal className="@container rounded-2xl border bg-card p-5 @xl:p-6">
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
    </Page>
  );
}
