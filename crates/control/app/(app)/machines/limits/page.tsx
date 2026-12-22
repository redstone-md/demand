import type { PageProps } from "@volt/api";
import { Gauge, Plus } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { Page } from "@/components/app/page";
import { HEARTBEAT_SECONDS, useAutoRefresh } from "@/components/machines/use-auto-refresh";
import { LimitCard } from "@/components/room/limit-card";
import { Button } from "@/components/ui/button";
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";

export const metadata = { title: "Limits" };

/** The viewer's limits and those they see servers of. Nobody needs one, so the empty page says why. */
export default function LimitsPage({ data }: PageProps<"/machines/limits">) {
  const t = useTranslations("room.limits");
  useAutoRefresh(HEARTBEAT_SECONDS);
  const add = (variant: "default" | "outline") => (
    <Button asChild variant={variant}>
      <Link href="/machines/limits/new">
        <Plus /> {t("add")}
      </Link>
    </Button>
  );
  return (
    <Page title={t("title")} description={t("lead")} actions={data.limits.length > 0 ? add("default") : undefined}>
      {data.limits.length > 0 ? (
        <ul data-reveal-group className="grid gap-3.5 @xl:grid-cols-2 @4xl:grid-cols-3">
          {data.limits.map((limit) => (
            <LimitCard key={limit.id} limit={limit} />
          ))}
        </ul>
      ) : (
        <Empty className="border border-dashed">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <Gauge />
            </EmptyMedia>
            <EmptyTitle>{t("emptyTitle")}</EmptyTitle>
            <EmptyDescription>{t("emptyText")}</EmptyDescription>
          </EmptyHeader>
          <EmptyContent>{add("outline")}</EmptyContent>
        </Empty>
      )}
    </Page>
  );
}
