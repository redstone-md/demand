import type { PageProps } from "@volt/api";
import { Boxes, Plus } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { Page } from "@/components/app/page";
import { Pager } from "@/components/app/pager";
import { RoomStrip } from "@/components/room/room-strip";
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
  const hints = new Map(data.hints.map((hint) => [hint.serverId, hint]));
  return (
    <Page title={t("title")} description={t("lead")} actions={data.servers.length > 0 ? newServer : undefined}>
      <RoomStrip rooms={data.rooms} />
      {data.servers.length > 0 ? (
        <ul data-reveal-group className="grid gap-4 @xl:grid-cols-2 @4xl:grid-cols-3">
          {data.servers.map((server) => (
            <ServerCard key={server.id} server={server} hint={hints.get(server.id)} />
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
    </Page>
  );
}
