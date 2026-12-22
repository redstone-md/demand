import type { PageProps } from "@volt/api";
import { Gamepad2 } from "lucide-react";
import { useTranslations } from "use-intl";

import { Page } from "@/components/app/page";
import { Pager } from "@/components/app/pager";
import { DeleteEgg } from "@/components/games/delete-egg";
import { GameSearch } from "@/components/games/game-search";
import { GameShelf } from "@/components/games/game-shelf";
import { ImportDialog } from "@/components/games/import-dialog";
import { OriginBadge } from "@/components/games/origin-badge";
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";

export const metadata = { title: "Games" };

/** The library of games: covers by genre, a search, and for admins the import of an egg. */
export default function GamesPage({ data }: PageProps<"/games">) {
  const t = useTranslations("games");
  const search = <GameSearch query={data.query} path="/games" label={t("search")} />;
  return (
    <Page title={t("title")} description={t("lead")} actions={data.canManage ? <ImportDialog /> : undefined}>
      {data.games.length > 0 ? (
        <GameShelf
          games={data.games}
          href={(game) => (game.family ? `/games/in/${game.id}` : `/games/${game.id}`)}
          detail={(game) => (game.family ? t("editions.count", { count: game.editions.length }) : t("variables", { count: game.editions[0].egg.variables }))}
          badge={(game) => (game.family || game.editions[0].egg.origin === "builtin" ? null : <OriginBadge origin={game.editions[0].egg.origin} />)}
          corner={(game) => (data.canManage && !game.family ? <DeleteEgg egg={game.editions[0].egg} /> : null)}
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
              <EmptyTitle>{data.query ? t("noMatch", { query: data.query }) : t("emptyTitle")}</EmptyTitle>
              {!data.query && <EmptyDescription>{t("emptyText")}</EmptyDescription>}
            </EmptyHeader>
          </Empty>
        </>
      )}
      <Pager page={data.page} pages={data.pages} href={(page) => `/games?${new URLSearchParams({ q: data.query, page: String(page) })}`} />
    </Page>
  );
}
