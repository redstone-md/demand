import type { PackCard } from "@volt/api";
import { Download } from "lucide-react";
import { useLocale, useTranslations } from "use-intl";

import { SOURCE_NAMES, SourceIcon } from "@/components/packs/source";
import { compactNumber } from "@/components/servers/plugins/format";
import { ProjectIcon } from "@/components/servers/plugins/project-icon";
import { Badge } from "@/components/ui/badge";
import { cn } from "@/lib/utils";

/** A pack's picture of the game; packs without one show their icon, blurred to fill the space. */
export function PackArt({ pack, className }: { pack: Pick<PackCard, "art" | "icon">; className?: string }) {
  const image = pack.art ?? pack.icon;
  return (
    <div className={cn("relative overflow-hidden bg-muted", className)} aria-hidden="true">
      {image && (
        <img
          key={image}
          src={image}
          alt=""
          loading="lazy"
          onError={(event) => event.currentTarget.remove()}
          className={cn("size-full object-cover", pack.art ? "transition-transform duration-500 group-hover:scale-105 motion-reduce:transition-none" : "scale-150 opacity-60 blur-2xl")}
        />
      )}
    </div>
  );
}

/** The loaders a pack is made for and its newest game version. */
export function PackBadges({ pack }: { pack: Pick<PackCard, "loaders" | "gameVersions"> }) {
  const t = useTranslations("packs");
  const older = pack.gameVersions.length - 1;
  return (
    <>
      {pack.loaders.map((loader) => (
        <Badge key={loader} variant="secondary">
          {t(`loaders.${loader}`)}
        </Badge>
      ))}
      {pack.gameVersions[0] && (
        <Badge variant="outline" className="font-mono font-normal" title={pack.gameVersions.join(", ")}>
          {pack.gameVersions[0]}
          {older > 0 && <span className="text-muted-foreground">+{older}</span>}
        </Badge>
      )}
    </>
  );
}

/** A pack in the catalogue; the whole card opens its details. */
export function PackTile({ pack, onOpen }: { pack: PackCard; onOpen: (pack: PackCard) => void }) {
  const t = useTranslations("packs");
  const own = pack.source === "file";
  const locale = useLocale();
  return (
    <article className="group relative flex h-full min-w-0 flex-col overflow-hidden rounded-2xl border bg-muted/20 transition-colors focus-within:ring-[3px] focus-within:ring-ring/50 hover:border-primary/60">
      {!own && <PackArt pack={pack} className="h-28" />}
      <span className="absolute top-2.5 right-2.5 grid size-7 place-items-center rounded-full bg-background/80 text-foreground backdrop-blur-sm" title={SOURCE_NAMES[pack.source]}>
        <SourceIcon source={pack.source} className="size-3.5" />
        <span className="sr-only">{SOURCE_NAMES[pack.source]}</span>
      </span>
      <div className={cn("flex min-w-0 flex-1 flex-col gap-2 px-4 pb-4", own && "pt-4")}>
        <ProjectIcon title={pack.title} iconUrl={pack.icon} className={cn("relative size-14 rounded-xl shadow-lg", !own && "-mt-9")} />
        <div className="min-w-0">
          <h3 className="truncate leading-tight font-semibold">
            <button type="button" onClick={() => onOpen(pack)} className="max-w-full cursor-pointer truncate text-left outline-none after:absolute after:inset-0">
              {pack.title}
            </button>
          </h3>
          <p className="mt-0.5 flex items-center gap-1.5 text-xs text-muted-foreground">
            {own ? (
              <span className="truncate">{pack.author ? t("own.from", { server: pack.author }) : t("own.uploaded")}</span>
            ) : (
              <>
                <span className="truncate">{t("by", { author: pack.author })}</span>
                <span aria-hidden="true">·</span>
                <span className="flex shrink-0 items-center gap-1 tabular-nums" title={t("downloads", { count: compactNumber(pack.downloads, locale) })}>
                  <Download className="size-3" aria-hidden="true" />
                  {compactNumber(pack.downloads, locale)}
                </span>
              </>
            )}
          </p>
        </div>
        <p className="line-clamp-2 text-sm leading-snug text-muted-foreground">{pack.summary}</p>
        <div className="mt-auto flex flex-wrap items-center gap-1.5 pt-1">
          {pack.installable ? <PackBadges pack={pack} /> : <Badge variant="outline">{t("appOnly")}</Badge>}
        </div>
      </div>
    </article>
  );
}
