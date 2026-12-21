import type { PageProps } from "@volt/api";
import { Gamepad2, Info } from "lucide-react";
import { useLocale, useTranslations } from "use-intl";

import { BentoTile, TileEmpty } from "@/components/app/bento-tile";
import { ValueGrid } from "@/components/app/value-grid";
import { CrashTile, hasCrashNews } from "@/components/servers/crash-tile";
import { OnDemandTile } from "@/components/servers/on-demand-tile";
import { joined } from "@/components/servers/bridge-form";
import { PowerTile } from "@/components/servers/power-tile";
import { runLabel } from "@/components/servers/run-badge";
import { ServerShell } from "@/components/servers/server-shell";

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
  const crash = hasCrashNews(server, data.crashes) && <CrashTile server={server} panel={data.crashes} />;
  const failed = runLabel(server) === "failed";
  const variables = (egg?.variables ?? []).slice(0, VISIBLE_VARIABLES);
  return (
    <ServerShell server={server} egg={egg} tab="overview">
      <div className="grid items-start gap-3.5 @4xl:grid-cols-3">
        {failed && crash}
        <PowerTile
          server={server}
          machines={data.machines}
          connect={data.domain?.connect ?? (data.bridge.address ? joined(data.bridge.address) : null)}
          explained={data.crashes.crashes.length > 0}
        />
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
        <OnDemandTile panel={data.onDemand} />
        {!failed && crash}
        <BentoTile
          title={t("gameTitle")}
          icon={Gamepad2}
          action={
            egg && server.capabilities.includes("server.settings")
              ? { href: `/servers/${server.id}/game`, label: t("edit") }
              : undefined
          }
          className="@4xl:col-span-3"
        >
          {variables.length > 0 ? (
            <ValueGrid
              className="@5xl:grid-cols-4"
              values={variables.map((v) => ({ id: v.field, label: v.name, value: v.value }))}
            />
          ) : (
            <TileEmpty>{egg ? t("noVariables") : t("eggGone")}</TileEmpty>
          )}
        </BentoTile>
      </div>
    </ServerShell>
  );
}
