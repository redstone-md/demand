import type { EggForm, ServerView } from "@volt/api";
import { Container, MemoryStick, Power } from "lucide-react";
import type { ReactNode } from "react";
import { useTranslations } from "use-intl";

import { FactList, type Fact } from "@/components/app/fact-list";
import { BannerHeader } from "@/components/games/banner-header";
import { formatMemory } from "@/components/servers/memory";
import { ServerTabs, type ServerTab } from "@/components/servers/server-tabs";
import { StateBadge } from "@/components/servers/state-badge";
import { highlights, imageLabel } from "@/components/servers/variables";
import { Button } from "@/components/ui/button";

interface ServerShellProps {
  server: ServerView;
  egg: EggForm | null | undefined;
  tab: ServerTab;
  children: ReactNode;
}

/** The frame of every tab of a server: the game's banner, name, a short summary, the tabs, then the tab. */
export function ServerShell({ server, egg, tab, children }: ServerShellProps) {
  const t = useTranslations("servers.detail");
  const facts: Fact[] = [
    { id: "memory", icon: MemoryStick, label: t("memory"), value: formatMemory(server.memoryMb) },
    { id: "image", icon: Container, label: t("image"), value: imageLabel(egg, server.image) },
    ...highlights(egg?.variables ?? []).map((variable) => ({
      id: variable.field,
      label: variable.name,
      value: variable.value,
    })),
  ];
  return (
    <div className="flex w-full max-w-6xl flex-col gap-6">
      <BannerHeader
        game={{ name: server.eggName, seed: server.eggId }}
        title={server.name}
        subtitle={server.eggName}
        badges={<StateBadge state={server.state} />}
        actions={
          <Button disabled title={t("startText")} className="max-sm:w-full">
            <Power /> {t("start")}
          </Button>
        }
      >
        {egg?.description && (
          <p className="line-clamp-2 max-w-3xl text-sm leading-relaxed text-muted-foreground">{egg.description}</p>
        )}
        <FactList facts={facts} />
        <div className="border-t">
          <ServerTabs id={server.id} active={tab} />
        </div>
      </BannerHeader>
      {children}
    </div>
  );
}
