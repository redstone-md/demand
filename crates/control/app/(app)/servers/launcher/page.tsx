import type { PageProps } from "@volt/api";
import { useTranslations } from "use-intl";

import { Page } from "@/components/app/page";
import { Studio } from "@/components/launcher/studio";
import { MinecraftPlayers } from "@/components/servers/players/player-head";
import { Toasts } from "@/components/servers/plugins/toasts";

export const metadata = { title: "Launcher" };

/** The players' launcher: who may play, how it looks and what it tells. */
export default function LauncherStudioPage({ data }: PageProps<"/servers/launcher">) {
  const t = useTranslations("launcher.studio");
  return (
    <Page fill title={t("title")} description={t("text")}>
      <MinecraftPlayers.Provider value>
        <Toasts>
          <Studio initial={data} />
        </Toasts>
      </MinecraftPlayers.Provider>
    </Page>
  );
}
