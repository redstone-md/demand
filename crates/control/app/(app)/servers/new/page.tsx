import type { PageProps } from "@volt/api";
import { ChevronRight, Gamepad2, Search } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { GameIcon } from "@/components/games/game-art";
import { Pager } from "@/components/app/pager";
import { PageHeader } from "@/components/app/page-header";
import { Button } from "@/components/ui/button";
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { Input } from "@/components/ui/input";

export const metadata = { title: "New server" };

/** Step one of a new server: pick its game from the catalogue. */
export default function NewServerPage({ data }: PageProps<"/servers/new">) {
  const t = useTranslations("servers.new");
  return (
    <div className="flex flex-col gap-6">
      <PageHeader title={t("title")} description={t("lead")} />
      <form method="get" role="search" className="flex max-w-md gap-2">
        <Input name="q" defaultValue={data.query} placeholder={t("search")} aria-label={t("search")} />
        <Button type="submit" variant="outline">
          <Search /> {t("searchButton")}
        </Button>
      </form>
      {data.eggs.length > 0 ? (
        <ul className="grid gap-3.5 sm:grid-cols-2 xl:grid-cols-3">
          {data.eggs.map((egg) => (
            <li key={egg.id} className="min-w-0">
              <Link
                href={`/servers/new/${encodeURIComponent(egg.id)}`}
                className="group flex h-full flex-col gap-3 rounded-2xl border bg-card p-5 transition-colors hover:border-primary/50 focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none"
              >
                <span className="flex items-center gap-3">
                  <GameIcon name={egg.name} seed={egg.id} />
                  <span className="min-w-0 flex-1">
                    <span className="block truncate font-medium">{egg.name}</span>
                    <span className="block truncate text-sm text-muted-foreground">{egg.author}</span>
                  </span>
                  <ChevronRight
                    className="size-4 shrink-0 text-muted-foreground transition-transform group-hover:translate-x-0.5"
                    aria-hidden="true"
                  />
                </span>
                {egg.description && (
                  <span className="line-clamp-2 text-sm leading-relaxed text-muted-foreground">{egg.description}</span>
                )}
              </Link>
            </li>
          ))}
        </ul>
      ) : (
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
      )}
      <Pager
        page={data.page}
        pages={data.pages}
        href={(page) => `/servers/new?${new URLSearchParams({ ...(data.query ? { q: data.query } : {}), page: String(page) })}`}
      />
    </div>
  );
}
