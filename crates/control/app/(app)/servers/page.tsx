import type { PageProps } from "@volt/api";
import { Boxes, Plus } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { PageHeader } from "@/components/app/page-header";
import { Pager } from "@/components/app/pager";
import { ServerCard } from "@/components/servers/server-card";
import { Button } from "@/components/ui/button";
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";

export const metadata = { title: "Servers" };

/** The viewer's servers, newest first. */
export default function ServersPage({ data }: PageProps<"/servers">) {
  const t = useTranslations("servers");
  const newServer = (
    <Button asChild>
      <Link href="/servers/new">
        <Plus /> {t("newServer")}
      </Link>
    </Button>
  );
  return (
    <div className="flex flex-col gap-6">
      <PageHeader title={t("title")} description={t("lead")} actions={data.servers.length > 0 ? newServer : undefined} />
      {data.servers.length > 0 ? (
        <ul className="grid gap-3.5 sm:grid-cols-2 xl:grid-cols-3">
          {data.servers.map((server) => (
            <ServerCard key={server.id} server={server} />
          ))}
        </ul>
      ) : (
        <Empty className="border border-dashed">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <Boxes />
            </EmptyMedia>
            <EmptyTitle>{t("emptyTitle")}</EmptyTitle>
            <EmptyDescription>{t("emptyText")}</EmptyDescription>
          </EmptyHeader>
          <EmptyContent>{newServer}</EmptyContent>
        </Empty>
      )}
      <Pager page={data.page} pages={data.pages} href={(page) => `/servers?page=${page}`} />
    </div>
  );
}
