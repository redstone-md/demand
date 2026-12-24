import { readPack, type PackCard, type PackDetails, type PackVersion } from "@volt/api";
import { ArrowRight, Download, ExternalLink } from "lucide-react";
import { useEffect, useState } from "react";
import { useLocale, useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { OwnPack, OwnPackActions } from "@/components/packs/own-pack";
import { PackArt, PackBadges } from "@/components/packs/pack-card";
import { RichText } from "@/components/packs/rich-text";
import { packHref, SOURCE_NAMES, SourceIcon } from "@/components/packs/source";
import { usePackVersions } from "@/components/packs/use-pack-versions";
import { VersionPicker } from "@/components/packs/version-picker";
import { compactNumber, shortDate } from "@/components/servers/plugins/format";
import { ProjectIcon } from "@/components/servers/plugins/project-icon";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogTitle } from "@/components/ui/dialog";
import { Skeleton } from "@/components/ui/skeleton";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { useActionMessage } from "@/lib/i18n/server-text/use-action-message";
import { cn } from "@/lib/utils";

type OnPick = (pack: PackCard, version?: PackVersion) => void;

interface PackDialogProps {
  pack: PackCard | null;
  onClose: () => void;
  /** After one of the reader's own packs is gone. */
  onDeleted: () => void;
  onPick?: OnPick;
}

/** A pack in full: what it is, how it looks and its versions, with the way to a server of it. */
export function PackDialog({ pack, onClose, onDeleted, onPick }: PackDialogProps) {
  // The last pack stays while the dialog closes.
  const [shown, setShown] = useState(pack);
  useEffect(() => {
    if (pack) setShown(pack);
  }, [pack]);
  return (
    <Dialog open={pack !== null} onOpenChange={(open) => !open && onClose()}>
      <DialogContent className={cn("flex max-h-[88dvh] flex-col gap-0 overflow-hidden p-0", (pack ?? shown)?.source === "file" ? "sm:max-w-2xl" : "sm:max-w-4xl md:h-[min(50rem,88dvh)]")}>
        {(pack ?? shown) && <Pack key={(pack ?? shown)?.id} pack={(pack ?? shown) as PackCard} onPick={onPick} onDeleted={onDeleted} />}
      </DialogContent>
    </Dialog>
  );
}

function Pack({ pack, onDeleted, onPick }: Omit<PackDialogProps, "onClose"> & { pack: PackCard }) {
  const t = useTranslations("packs");
  const own = pack.source === "file";
  const locale = useLocale();
  const actionMessage = useActionMessage();
  const [details, setDetails] = useState<PackDetails>();
  const [error, setError] = useState<string>();
  const [version, setVersion] = useState<PackVersion>();
  const list = usePackVersions(pack.source, pack.id);
  useEffect(() => {
    let live = true;
    readPack({ source: pack.source, project: pack.id })
      .then((found) => live && setDetails(found))
      .catch((failure) => live && setError(actionMessage(failure)));
    return () => {
      live = false;
    };
  }, [pack.source, pack.id]);
  const chosen = version ?? list.versions?.[0];
  const art = pack.art ?? details?.card.art ?? null;
  return (
    <>
      <header className="relative isolate shrink-0 overflow-hidden border-b">
        <PackArt pack={{ icon: pack.icon, art }} className="absolute! inset-0 -z-20" />
        <div aria-hidden="true" className="absolute inset-0 -z-10 bg-linear-to-t from-background via-background/85 to-background/40" />
        <div className={cn("flex items-end gap-4 px-5 pb-4 sm:px-6", own ? "pt-6" : "pt-14 sm:pt-20")}>
          <ProjectIcon title={pack.title} iconUrl={pack.icon} className="size-16 rounded-2xl shadow-lg sm:size-20" />
          <div className="min-w-0 flex-1">
            <DialogTitle className="line-clamp-2 text-xl leading-tight">{pack.title}</DialogTitle>
            <DialogDescription className="mt-1 flex flex-wrap items-center gap-x-3 gap-y-1 text-foreground/75">
              {own ? (
                <span>{pack.author ? t("own.from", { server: pack.author }) : t("own.uploaded")}</span>
              ) : (
                <>
                  <span>{t("by", { author: pack.author })}</span>
                  <span className="flex items-center gap-1 tabular-nums">
                    <Download className="size-3.5" aria-hidden="true" />
                    {t("downloads", { count: compactNumber(pack.downloads, locale) })}
                  </span>
                </>
              )}
              {pack.updated && <span className="max-sm:hidden">{own ? shortDate(pack.updated, locale) : t("updated", { date: shortDate(pack.updated, locale) })}</span>}
            </DialogDescription>
            <p className="mt-2 flex flex-wrap gap-1.5">
              <PackBadges pack={pack} />
            </p>
          </div>
        </div>
      </header>
      {own ? (
        <OwnPack id={pack.id} about={details?.body} />
      ) : (
        <Tabs defaultValue="about" className="min-h-0 flex-1 gap-0">
          <div className="shrink-0 border-b px-5 py-2.5 sm:px-6">
            <TabsList aria-label={t("details.tabs")}>
              <TabsTrigger value="about">{t("details.about")}</TabsTrigger>
              <TabsTrigger value="versions">{t("details.versions")}</TabsTrigger>
            </TabsList>
          </div>
          <TabsContent value="about" className="min-h-0 overflow-y-auto px-5 py-5 sm:px-6">
            {error ? (
              <p role="alert" className="text-sm text-danger">
                {error}
              </p>
            ) : details ? (
              <div className="grid gap-5">
                {details.gallery.length > 0 && <Pictures pictures={details.gallery} />}
                {details.body.trim() ? <RichText html={details.body} /> : <p className="text-sm text-muted-foreground">{t("details.noAbout")}</p>}
              </div>
            ) : (
              <div role="status" className="grid gap-3">
                <span className="sr-only">{t("loading")}</span>
                <Skeleton className="h-44 rounded-xl" />
                <Skeleton className="h-4 w-3/4" />
                <Skeleton className="h-4" />
                <Skeleton className="h-4 w-5/6" />
              </div>
            )}
          </TabsContent>
          <TabsContent value="versions" className="min-h-0 overflow-y-auto px-5 py-5 sm:px-6">
            <VersionPicker source={pack.source} project={pack.id} list={list} selected={version?.id} onSelect={setVersion} />
          </TabsContent>
        </Tabs>
      )}
      <footer className="flex shrink-0 flex-wrap items-center gap-3 border-t px-5 py-3.5 sm:px-6">
        {own ? (
          <OwnPackActions pack={pack} onDeleted={onDeleted} />
        ) : (
          <a href={pack.url} target="_blank" rel="noreferrer" className="flex items-center gap-2 text-sm text-muted-foreground outline-none hover:text-foreground focus-visible:underline">
            <SourceIcon source={pack.source} />
            <span className="max-sm:sr-only">{t("details.open", { source: SOURCE_NAMES[pack.source] })}</span>
            <ExternalLink className="size-3.5" aria-hidden="true" />
          </a>
        )}
        <div className="ml-auto flex min-w-0 items-center gap-3">
          {pack.installable ? (
            <>
              {chosen && !own && <span className="max-w-52 truncate text-sm text-muted-foreground max-sm:hidden">{t("details.selected", { version: chosen.name })}</span>}
              {onPick ? (
                <Button size="lg" onClick={() => onPick(pack, chosen)}>
                  {t("details.pick")} <ArrowRight />
                </Button>
              ) : (
                <Button asChild size="lg">
                  <Link href={packHref(pack.source, pack.id, version?.id)}>
                    {t("details.create")} <ArrowRight />
                  </Link>
                </Button>
              )}
            </>
          ) : (
            <p className="text-right text-sm text-muted-foreground">
              <span className="block font-medium text-foreground">{t("appOnly")}</span>
              {t("appOnlyText")}
            </p>
          )}
        </div>
      </footer>
    </>
  );
}

function Pictures({ pictures }: { pictures: PackDetails["gallery"] }) {
  const t = useTranslations("packs.details");
  return (
    <ul aria-label={t("pictures")} className="-mx-5 flex snap-x snap-mandatory gap-3 overflow-x-auto px-5 pb-2 [scrollbar-width:thin] sm:-mx-6 sm:px-6">
      {pictures.map((picture) => (
        <li key={picture.url} className="shrink-0 snap-center">
          <a href={picture.url} target="_blank" rel="noreferrer" className="block overflow-hidden rounded-xl outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50">
            <img src={picture.url} alt={picture.title} title={picture.title} loading="lazy" className="h-44 w-auto min-w-40 bg-muted object-cover sm:h-52" />
          </a>
        </li>
      ))}
    </ul>
  );
}
