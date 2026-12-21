import { deleteEgg, type PageProps } from "@volt/api";
import { Gamepad2, Trash2 } from "lucide-react";
import { useTranslations } from "use-intl";
import Form from "volt-rs/form";

import { Page } from "@/components/app/page";
import { Pager } from "@/components/app/pager";
import { GameSearch } from "@/components/games/game-search";
import { GameShelf } from "@/components/games/game-shelf";
import { ImportDialog } from "@/components/games/import-dialog";
import { OriginBadge } from "@/components/games/origin-badge";
import { Button } from "@/components/ui/button";
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";

export const metadata = { title: "Games" };

/** The library of games: covers by genre, a search, and for admins the import of an egg. */
export default function GamesPage({ data }: PageProps<"/games">) {
  const t = useTranslations("games");
  const search = <GameSearch query={data.query} path="/games" label={t("search")} />;
  return (
    <Page title={t("title")} description={t("lead")} actions={data.canManage ? <ImportDialog /> : undefined}>
      {data.eggs.length > 0 ? (
        <GameShelf
          eggs={data.eggs}
          href={(egg) => `/games/${egg.id}`}
          detail={(egg) => t("variables", { count: egg.variables })}
          badge={(egg) => (egg.origin === "builtin" ? null : <OriginBadge origin={egg.origin} />)}
          corner={(egg) =>
            data.canManage && egg.origin !== "builtin" ? (
              <Form action={deleteEgg}>
                <input type="hidden" name="id" value={egg.id} />
                <Button
                  type="submit"
                  size="icon"
                  className="size-8 bg-black/60 text-white backdrop-blur hover:bg-destructive"
                  aria-label={t("remove", { name: egg.name })}
                  title={t("remove", { name: egg.name })}
                >
                  <Trash2 />
                </Button>
              </Form>
            ) : null
          }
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
