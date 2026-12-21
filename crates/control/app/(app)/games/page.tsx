import type { PageProps } from "@volt/api";
import { Gamepad2, Search } from "lucide-react";
import { useTranslations } from "use-intl";

import { Page } from "@/components/app/page";
import { Pager } from "@/components/app/pager";
import { EggCard } from "@/components/games/egg-card";
import { ImportPanel } from "@/components/games/import-panel";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { Input } from "@/components/ui/input";

export const metadata = { title: "Games" };

/** The egg catalogue: search, admin import, and a grid of eggs sorted by name. */
export default function GamesPage({ data }: PageProps<"/games">) {
  const t = useTranslations("games");
  const pageHref = (page: number) => `/games?${new URLSearchParams({ q: data.query, page: String(page) })}`;
  return (
    <Page
      title={t("title")}
      description={t("lead")}
      actions={<Badge variant="secondary">{t("count", { count: data.total })}</Badge>}
    >
      {data.canManage && <ImportPanel />}
      <form method="get" role="search" className="flex max-w-md gap-2">
        <Input name="q" defaultValue={data.query} placeholder={t("search")} aria-label={t("search")} />
        <Button type="submit" variant="outline">
          <Search /> {t("searchButton")}
        </Button>
      </form>
      {data.eggs.length > 0 ? (
        <ul className="grid gap-3.5 @xl:grid-cols-2 @4xl:grid-cols-3">
          {data.eggs.map((egg) => (
            <EggCard key={egg.id} egg={egg} canManage={data.canManage} />
          ))}
        </ul>
      ) : (
        <Empty className="border border-dashed">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <Gamepad2 />
            </EmptyMedia>
            <EmptyTitle>{data.query ? t("noMatch", { query: data.query }) : t("emptyTitle")}</EmptyTitle>
            {!data.query && <EmptyDescription>{t("emptyText")}</EmptyDescription>}
          </EmptyHeader>
        </Empty>
      )}
      <Pager page={data.page} pages={data.pages} href={pageHref} />
    </Page>
  );
}
