import type { PageProps } from "@volt/api";
import { Gamepad2, Search } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { PageHeader } from "@/components/app/page-header";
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
    <div className="flex flex-col gap-6">
      <PageHeader
        title={t("title")}
        description={t("lead")}
        actions={<Badge variant="secondary">{t("count", { count: data.total })}</Badge>}
      />
      {data.canManage && <ImportPanel />}
      <form method="get" role="search" className="flex max-w-md gap-2">
        <Input name="q" defaultValue={data.query} placeholder={t("search")} aria-label={t("search")} />
        <Button type="submit" variant="outline">
          <Search /> {t("searchButton")}
        </Button>
      </form>
      {data.eggs.length > 0 ? (
        <ul className="grid gap-3.5 sm:grid-cols-2 xl:grid-cols-3">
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
      {data.pages > 1 && (
        <nav aria-label={t("page", { page: data.page, pages: data.pages })} className="flex items-center justify-end gap-2 text-sm">
          <span className="text-muted-foreground">{t("page", { page: data.page, pages: data.pages })}</span>
          {data.page > 1 && (
            <Button asChild variant="outline" size="sm">
              <Link href={pageHref(data.page - 1)}>{t("previous")}</Link>
            </Button>
          )}
          {data.page < data.pages && (
            <Button asChild variant="outline" size="sm">
              <Link href={pageHref(data.page + 1)}>{t("next")}</Link>
            </Button>
          )}
        </nav>
      )}
    </div>
  );
}
