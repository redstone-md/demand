import { checkServerPack, type PackVersion, type ServerPackNews, type ServerPackView } from "@volt/api";
import { ArrowUpCircle, CheckCircle2, ExternalLink, PackageSearch, Replace } from "lucide-react";
import { useEffect, useState } from "react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { CubeSpinner } from "@/components/motion/cube-loader";
import { SOURCE_NAMES, SourceIcon } from "@/components/packs/source";
import { UpdatePackDialog } from "@/components/packs/update-pack-dialog";
import { ProjectIcon } from "@/components/servers/plugins/project-icon";
import { ToneBadge } from "@/components/servers/plugins/tone-badge";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";

/** The pack of a server: its version, whether a newer one is out, and the way to change it. */
export function ServerPack({ serverId, pack }: { serverId: string; pack: ServerPackView }) {
  const t = useTranslations("packs");
  const [news, setNews] = useState<ServerPackNews | null>();
  const [target, setTarget] = useState<PackVersion | "choose" | null>(null);
  useEffect(() => {
    let live = true;
    checkServerPack({ id: serverId })
      .then((found) => live && setNews(found))
      .catch(() => live && setNews(null));
    return () => {
      live = false;
    };
  }, [serverId, pack.version]);
  const latest = news?.latest;
  return (
    <div className="@container min-w-0">
      <div className="flex flex-wrap items-center gap-x-4 gap-y-3">
        <ProjectIcon title={pack.title} iconUrl={news?.icon} className="size-12 rounded-xl" />
        <div className="min-w-0 flex-1 basis-52">
          <p className="truncate leading-tight font-semibold">{pack.title}</p>
          <p className="mt-1 flex flex-wrap items-center gap-1.5 text-sm text-muted-foreground">
            <span className="min-w-0 truncate" title={pack.versionName}>
              {pack.versionName}
            </span>
            {pack.loader && <Badge variant="secondary">{t(`loaders.${pack.loader}`)}</Badge>}
            <Badge variant="outline" className="font-mono font-normal">
              {pack.gameVersion}
            </Badge>
          </p>
        </div>
        <p role="status" className="flex min-w-0 items-center gap-2 text-sm">
          {pack.source === "file" ? (
            <span className="flex items-center gap-2 text-muted-foreground">
              <SourceIcon source="file" /> {t("upload.origin")}
            </span>
          ) : news === undefined ? (
            <span className="flex items-center gap-2 text-muted-foreground">
              <CubeSpinner /> {t("installed.checking")}
            </span>
          ) : news === null ? (
            <span className="text-muted-foreground">{t("installed.unknown")}</span>
          ) : latest ? (
            <ToneBadge tone="warn" className="max-w-full">
              <ArrowUpCircle /> <span className="truncate">{t("installed.available", { version: latest.name })}</span>
            </ToneBadge>
          ) : (
            <ToneBadge tone="good">
              <CheckCircle2 /> {t("installed.latest")}
            </ToneBadge>
          )}
        </p>
        <div className="flex flex-wrap items-center gap-2">
          {news?.url && (
            <Button asChild size="icon" variant="ghost">
              <a
                href={news.url}
                target="_blank"
                rel="noreferrer"
                aria-label={t("installed.open", { source: SOURCE_NAMES[pack.source] })}
                title={t("installed.open", { source: SOURCE_NAMES[pack.source] })}
              >
                <ExternalLink />
              </a>
            </Button>
          )}
          {pack.canChange && (
            <Button asChild size="sm" variant="ghost">
              <Link href={`/servers/${serverId}/packs`}>
                <PackageSearch /> {t("installed.other")}
              </Link>
            </Button>
          )}
          {pack.canChange && (
            <Button size="sm" variant="outline" onClick={() => setTarget("choose")}>
              <Replace /> {t("installed.change")}
            </Button>
          )}
          {pack.canChange && latest && (
            <Button size="sm" onClick={() => setTarget(latest)}>
              <ArrowUpCircle /> {t("installed.update")}
            </Button>
          )}
        </div>
      </div>
      {!pack.installed && <p className="mt-3 text-sm text-muted-foreground">{t("installed.pending")}</p>}
      <UpdatePackDialog serverId={serverId} pack={pack} target={target} canSnapshot={news?.canSnapshot ?? false} onClose={() => setTarget(null)} />
    </div>
  );
}
