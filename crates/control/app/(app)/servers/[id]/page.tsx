import { deleteServer, type PageProps } from "@volt/api";
import { Trash2 } from "lucide-react";
import { useTranslations } from "use-intl";
import Form from "volt-rs/form";

import { BentoTile, TileEmpty } from "@/components/app/bento-tile";
import { PageHeader } from "@/components/app/page-header";
import { formatMemory } from "@/components/servers/memory";
import { ServerForm } from "@/components/servers/server-form";
import { StateBadge } from "@/components/servers/state-badge";
import { Button } from "@/components/ui/button";

export const metadata = { title: "Server" };

/** One server: its state, its settings and deletion. */
export default function ServerPage({ data }: PageProps<"/servers/[id]">) {
  const t = useTranslations("servers.detail");
  const { server, egg } = data;
  const facts = [
    [t("game"), server.eggName],
    [t("memory"), formatMemory(server.memoryMb)],
    [t("image"), server.image],
  ];
  return (
    <div className="flex flex-col gap-6">
      <PageHeader title={server.name} description={server.eggName} actions={<StateBadge state={server.state} />} />
      <div className="grid items-start gap-3.5 lg:grid-cols-3">
        <BentoTile title={t("settings")} className="lg:col-span-2">
          {egg ? <ServerForm egg={egg} memory={data.memory} server={server} /> : <TileEmpty>{t("eggGone")}</TileEmpty>}
        </BentoTile>
        <div className="grid gap-3.5">
          <BentoTile title={t("startTitle")} tone="hero">
            <TileEmpty>{t("startText")}</TileEmpty>
            <dl className="grid gap-2 text-sm">
              {facts.map(([label, value]) => (
                <div key={label} className="flex justify-between gap-3">
                  <dt className="text-muted-foreground">{label}</dt>
                  <dd className="min-w-0 truncate text-right font-medium" title={value}>
                    {value}
                  </dd>
                </div>
              ))}
            </dl>
          </BentoTile>
          <BentoTile title={t("deleteTitle")}>
            <TileEmpty>{t("deleteText")}</TileEmpty>
            <Form action={deleteServer}>
              <input type="hidden" name="id" value={server.id} />
              <Button type="submit" variant="outline" className="text-danger">
                <Trash2 /> {t("delete")}
              </Button>
            </Form>
          </BentoTile>
        </div>
      </div>
    </div>
  );
}
