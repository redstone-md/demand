import type { MapHit } from "@volt/api";
import { CheckCircle2, Download, Map as MapIcon } from "lucide-react";
import { useState } from "react";
import { useLocale, useTranslations } from "use-intl";

import { CubeSpinner } from "@/components/motion/cube-loader";
import { compactNumber } from "@/components/servers/plugins/format";
import { cn } from "@/lib/utils";

/** A picture from the catalogue, or a drawn tile while there is none. */
export function MapPicture({ src, className }: { src?: string | null; className?: string }) {
  const [failed, setFailed] = useState(false);
  return (
    <span aria-hidden="true" className={cn("relative grid place-items-center overflow-hidden bg-linear-to-br from-primary/25 to-muted", className)}>
      <MapIcon className="size-8 text-foreground/25" />
      {src && !failed && (
        <img src={src} alt="" loading="lazy" decoding="async" referrerPolicy="no-referrer" onError={() => setFailed(true)} className="absolute inset-0 size-full object-cover" />
      )}
    </span>
  );
}

interface MapCardProps {
  map: MapHit;
  /** The version the catalogue is filtered by; empty for any. */
  gameVersion: string;
  here: boolean;
  installing: boolean;
  onOpen: (map: MapHit) => void;
}

/** A map of the catalogue; the whole card opens it. */
export function MapCard({ map, gameVersion, here, installing, onOpen }: MapCardProps) {
  const t = useTranslations("saves.maps");
  const locale = useLocale();
  // The version searched for tells more than the newest one.
  const version = map.gameVersions.includes(gameVersion) ? gameVersion : map.gameVersions[0];
  return (
    <article className="group relative flex min-w-0 flex-col overflow-hidden rounded-xl border bg-background/40 transition-colors focus-within:ring-[3px] focus-within:ring-ring/50 hover:border-primary/40">
      <MapPicture src={map.picture} className="aspect-[16/9] [&_img]:transition-transform [&_img]:duration-500 [&_img]:ease-out group-hover:[&_img]:scale-105 motion-reduce:[&_img]:transition-none" />
      {(here || installing) && (
        <span className="absolute top-2 left-2 flex items-center gap-1.5 rounded-full bg-background/85 px-2.5 py-1 text-xs font-medium text-link">
          {installing ? <CubeSpinner /> : <CheckCircle2 className="size-3.5" aria-hidden="true" />}
          {installing ? t("installing") : t("here")}
        </span>
      )}
      <div className="flex min-w-0 flex-1 flex-col gap-1 p-3">
        <h3 className="truncate text-sm font-medium">
          <button type="button" onClick={() => onOpen(map)} aria-label={t("open", { name: map.name })} className="max-w-full truncate outline-none after:absolute after:inset-0">
            {map.name}
          </button>
        </h3>
        <p className="line-clamp-2 text-xs leading-relaxed text-muted-foreground">{map.summary}</p>
        <p className="mt-auto flex items-center justify-between gap-2 pt-1.5 text-xs text-muted-foreground tabular-nums">
          <span className="flex items-center gap-1">
            <Download className="size-3.5" aria-hidden="true" />
            <span className="sr-only">{t("downloads")}</span>
            {compactNumber(map.downloads, locale)}
          </span>
          {version && (
            <span className="font-mono">
              {version}
              {map.gameVersions.length > 1 && ` +${map.gameVersions.length - 1}`}
            </span>
          )}
        </p>
      </div>
    </article>
  );
}
