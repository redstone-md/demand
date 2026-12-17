import type { PageProps } from "@volt/api";
import { Gamepad2, Info, Power } from "lucide-react";
import { useLocale, useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { BentoTile, TileEmpty } from "@/components/app/bento-tile";
import { ServerShell } from "@/components/servers/server-shell";
import { Button } from "@/components/ui/button";

export const metadata = { title: "Server" };

const VISIBLE_VARIABLES = 8;

/** A server's overview: how it starts, its details and its game settings at a glance. */
export default function ServerOverviewPage({ data }: PageProps<"/servers/[id]">) {
  const t = useTranslations("servers.detail");
  const locale = useLocale();
  const { server, egg } = data;
  const date = (seconds: number) =>
    new Date(seconds * 1000).toLocaleDateString(locale, { dateStyle: "medium", timeZone: "UTC" });
  const details = [
    [t("game"), server.eggName],
    [t("created"), date(server.createdAt)],
    [t("updated"), date(server.updatedAt)],
  ];
  const variables = (egg?.variables ?? []).slice(0, VISIBLE_VARIABLES);
  return (
    <ServerShell server={server} egg={egg} tab="overview">
      <div className="grid items-start gap-3.5 lg:grid-cols-3">
        <BentoTile title={t("startTitle")} icon={Power} tone="hero" className="lg:col-span-2">
          <TileEmpty>{t("startText")}</TileEmpty>
          <Button asChild variant="outline" className="self-start">
            <Link href="/machines">{t("machines")}</Link>
          </Button>
        </BentoTile>
        <BentoTile title={t("details")} icon={Info}>
          <dl className="grid gap-2.5 text-sm">
            {details.map(([label, value]) => (
              <div key={label} className="flex justify-between gap-3">
                <dt className="text-muted-foreground">{label}</dt>
                <dd className="min-w-0 truncate text-right font-medium" title={value}>
                  {value}
                </dd>
              </div>
            ))}
            <div className="grid gap-1 border-t pt-2.5">
              <dt className="text-muted-foreground">{t("id")}</dt>
              <dd className="truncate font-mono text-xs" title={server.id}>
                {server.id}
              </dd>
            </div>
          </dl>
        </BentoTile>
        <BentoTile
          title={t("gameTitle")}
          icon={Gamepad2}
          action={egg ? { href: `/servers/${server.id}/game`, label: t("edit") } : undefined}
          className="lg:col-span-3"
        >
          {variables.length > 0 ? (
            <dl className="grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
              {variables.map((variable) => (
                <div key={variable.field} className="min-w-0 rounded-lg border bg-muted/40 px-3 py-2">
                  <dt className="truncate text-xs text-muted-foreground">{variable.name}</dt>
                  <dd className="truncate font-mono text-sm" title={variable.value}>
                    {variable.value || "—"}
                  </dd>
                </div>
              ))}
            </dl>
          ) : (
            <TileEmpty>{egg ? t("noVariables") : t("eggGone")}</TileEmpty>
          )}
        </BentoTile>
      </div>
    </ServerShell>
  );
}
