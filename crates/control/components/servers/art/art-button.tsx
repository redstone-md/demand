import type { ServerView } from "@volt/api";
import { Pencil } from "lucide-react";
import { useTranslations } from "use-intl";

import { GameIcon } from "@/components/games/game-art";
import { ArtPicker } from "@/components/servers/art/art-picker";
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger } from "@/components/ui/dialog";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";

/** The server's icon. For those who may change settings it opens the choice of its banner and icon. */
export function ArtButton({ server }: { server: ServerView }) {
  const t = useTranslations("servers.art");
  const icon = <GameIcon name={server.eggName} seed={server.eggId} art={server.art} className="size-14 rounded-2xl shadow-lg ring-1 ring-white/10 @3xl:size-16" />;
  if (!server.capabilities.includes("server.settings")) return icon;
  return (
    <Dialog>
      <DialogTrigger asChild>
        <button
          type="button"
          aria-label={t("change")}
          title={t("change")}
          className="group/art relative shrink-0 rounded-2xl transition-transform outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50 active:scale-95 motion-reduce:transition-none"
        >
          {icon}
          <span className="absolute -right-1.5 -bottom-1.5 grid size-6 place-items-center rounded-full border bg-popover text-muted-foreground shadow-md transition-colors group-hover/art:bg-primary group-hover/art:text-primary-foreground">
            <Pencil className="size-3" aria-hidden="true" />
          </span>
        </button>
      </DialogTrigger>
      <DialogContent className="max-h-[calc(100dvh-2rem)] overflow-y-auto sm:max-w-3xl">
        <DialogHeader>
          <DialogTitle>{t("title")}</DialogTitle>
          <DialogDescription>{t("lead")}</DialogDescription>
        </DialogHeader>
        <Tabs defaultValue="banner" className="gap-4">
          <TabsList>
            <TabsTrigger value="banner">{t("banner")}</TabsTrigger>
            <TabsTrigger value="icon">{t("icon")}</TabsTrigger>
          </TabsList>
          <TabsContent value="banner">
            <ArtPicker server={server} slot="banner" />
          </TabsContent>
          <TabsContent value="icon">
            <ArtPicker server={server} slot="icon" />
          </TabsContent>
        </Tabs>
      </DialogContent>
    </Dialog>
  );
}
