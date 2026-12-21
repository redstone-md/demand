import type { ServerView } from "@volt/api";
import { ImagePlus } from "lucide-react";
import { useTranslations } from "use-intl";

import { ArtPicker } from "@/components/servers/art/art-picker";
import { Button } from "@/components/ui/button";
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger } from "@/components/ui/dialog";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";

/** Opens the choice of a server's banner and icon: the game's own, one of Demand's scenes, or an own picture. */
export function ArtButton({ server }: { server: ServerView }) {
  const t = useTranslations("servers.art");
  return (
    <Dialog>
      <DialogTrigger asChild>
        <Button size="sm" className="bg-black/55 text-white backdrop-blur hover:bg-black/75">
          <ImagePlus /> {t("change")}
        </Button>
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
