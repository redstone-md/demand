import type { PageProps } from "@volt/api";
import { Boxes, Plus, SearchX } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { Page } from "@/components/app/page";
import { Pager } from "@/components/app/pager";
import { RoomStrip } from "@/components/room/room-strip";
import { ServerCard } from "@/components/servers/server-card";
import { isFiltered, ServerFilters, serversHref } from "@/components/servers/server-filters";
import { Button } from "@/components/ui/button";
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";

export const metadata = { title: "Servers" };

/** Fewer servers than this need no search. */
const FEW = 4;

/** The servers the viewer reaches, newest first: for an admin those of everyone. */
export default function ServersPage({ data }: PageProps<"/servers">) {
  const t = useTranslations("servers");
  const newServer = (
    <Button asChild>
      <Link href="/servers/new">
        <Plus /> {t("newServer")}
      </Link>
    </Button>
  );
  const filtered = isFiltered(data.filter);
  const searchable = filtered || data.others > 0 || data.total >= FEW;
  const hints = new Map(data.hints.map((hint) => [hint.serverId, hint]));
  return (
    <Page title={t("title")} description={t("lead")} actions={data.total > 0 ? newServer : undefined}>
      <RoomStrip rooms={data.rooms} />
      {searchable && <ServerFilters filter={data.filter} games={data.games} others={data.others > 0} />}
      {filtered && (
        <p role="status" className="-mt-3 flex items-center gap-2 text-sm text-muted-foreground">
          {t("search.found", { found: data.found, total: data.total })}
          {data.found > 0 && (
            <Link href="/servers" className="text-link underline-offset-4 hover:underline">
              {t("search.reset")}
            </Link>
          )}
        </p>
      )}
      {data.servers.length > 0 ? (
        <ul data-reveal-group className="grid gap-4 @xl:grid-cols-2 @4xl:grid-cols-3">
          {data.servers.map((server) => (
            <ServerCard key={server.id} server={server} hint={hints.get(server.id)} />
          ))}
        </ul>
      ) : filtered ? (
        <Empty className="border border-dashed">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <SearchX />
            </EmptyMedia>
            <EmptyTitle>{t("search.none")}</EmptyTitle>
            <EmptyDescription>{t("search.noneText")}</EmptyDescription>
          </EmptyHeader>
          <EmptyContent>
            <Button asChild variant="outline">
              <Link href="/servers">{t("search.reset")}</Link>
            </Button>
          </EmptyContent>
        </Empty>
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
      <Pager page={data.page} pages={data.pages} href={(page) => serversHref(data.filter, page)} />
    </Page>
  );
}
