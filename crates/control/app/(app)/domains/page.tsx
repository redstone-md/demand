import type { PageProps } from "@volt/api";
import { Globe } from "lucide-react";
import { useTranslations } from "use-intl";

import { PageHeader } from "@/components/app/page-header";
import { ConnectZoneTile } from "@/components/domains/connect-zone-tile";
import { ZoneCard } from "@/components/domains/zone-card";
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";

export const metadata = { title: "Domains" };

/** The owner's DNS zones, and connecting one. Optional: servers work without a domain. */
export default function DomainsPage({ data }: PageProps<"/domains">) {
  const t = useTranslations("domains");
  return (
    <div className="flex w-full max-w-6xl flex-col gap-6">
      <PageHeader title={t("title")} description={t("lead")} />
      {data.disabled ? (
        <p role="alert" className="rounded-md border border-destructive/40 p-3 text-sm text-danger">
          {t("disabled")}
        </p>
      ) : (
        <div className="grid items-start gap-3.5 lg:grid-cols-3">
          <section className="grid gap-3.5 lg:col-span-2" aria-labelledby="dns-zones">
            <h2 id="dns-zones" className="font-semibold">
              {t("zones")}
            </h2>
            {data.zones.length === 0 ? (
              <Empty className="border border-dashed">
                <EmptyHeader>
                  <EmptyMedia variant="icon">
                    <Globe />
                  </EmptyMedia>
                  <EmptyTitle>{t("emptyTitle")}</EmptyTitle>
                  <EmptyDescription>{t("emptyText")}</EmptyDescription>
                </EmptyHeader>
              </Empty>
            ) : (
              <ul className="grid gap-3.5 xl:grid-cols-2">
                {data.zones.map((zone) => (
                  <ZoneCard key={zone.id} zone={zone} />
                ))}
              </ul>
            )}
          </section>
          <ConnectZoneTile owners={data.owners} />
        </div>
      )}
    </div>
  );
}
