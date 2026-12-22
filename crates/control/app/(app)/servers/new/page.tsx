import type { PageProps } from "@volt/api";
import { Gamepad2 } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { Page } from "@/components/app/page";
import { Pager } from "@/components/app/pager";
import { GameSearch } from "@/components/games/game-search";
import { GameShelf } from "@/components/games/game-shelf";
import { Button } from "@/components/ui/button";
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";

export const metadata = { title: "New server" };

/** Step one of a new server: pick its game from the library. */
export default function NewServerPage({ data }: PageProps<"/servers/new">) {
  const t = useTranslations("servers.new");
  const editions = useTranslations("games.editions");
  const search = <GameSearch query={data.query} path="/servers/new" label={t("search")} />;
  return (
    <Page title={t("title")} description={t("lead")}>
      {data.games.length > 0 ? (
        <GameShelf
          games={data.games}
          href={(game) => (game.family ? `/servers/new/in/${game.id}` : `/servers/new/${encodeURIComponent(game.id)}`)}
          detail={(game) => (game.family ? editions("count", { count: game.editions.length }) : undefined)}
          controls={search}
        />
      ) : (
        <>
          {data.query && search}
          <Empty className="border border-dashed">
            <EmptyHeader>
              <EmptyMedia variant="icon">
                <Gamepad2 />
              </EmptyMedia>
              <EmptyTitle>{data.query ? t("noMatch", { query: data.query }) : t("noGames")}</EmptyTitle>
              {!data.query && <EmptyDescription>{t("noGamesText")}</EmptyDescription>}
            </EmptyHeader>
            {!data.query && (
              <EmptyContent>
                <Button asChild variant="outline">
                  <Link href="/games">{t("openCatalogue")}</Link>
                </Button>
              </EmptyContent>
            )}
          </Empty>
        </>
      )}
      <Pager
        page={data.page}
        pages={data.pages}
        href={(page) => `/servers/new?${new URLSearchParams({ ...(data.query ? { q: data.query } : {}), page: String(page) })}`}
      />
    </Page>
  );
}
