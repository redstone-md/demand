import type { EggForm, ServerView } from "@volt/api";
import { Container, MemoryStick } from "lucide-react";
import type { ReactNode } from "react";
import { useTranslations } from "use-intl";

import { FactList, type Fact } from "@/components/app/fact-list";
import { BannerHeader } from "@/components/games/banner-header";
import { HEARTBEAT_SECONDS, useAutoRefresh } from "@/components/machines/use-auto-refresh";
import { formatMemory } from "@/components/servers/memory";
import { PowerButtons } from "@/components/servers/power-buttons";
import { isTransitional, RunBadge, runLabel } from "@/components/servers/run-badge";
import { ServerTabs, type ServerTab } from "@/components/servers/server-tabs";
import { highlights, imageLabel } from "@/components/servers/variables";
import { OwnerBadge } from "@/components/team/owner-badge";

/** How often a server's pages reload while it installs, starts or stops. */
const BUSY_REFRESH_SECONDS = 3;

interface ServerShellProps {
  server: ServerView;
  egg: EggForm | null | undefined;
  tab: ServerTab;
  children: ReactNode;
}

/** The frame of every tab of a server: the game's banner, name, a short summary, the tabs, then the tab. */
export function ServerShell({ server, egg, tab, children }: ServerShellProps) {
  const t = useTranslations("servers.detail");
  useAutoRefresh(isTransitional(runLabel(server)) ? BUSY_REFRESH_SECONDS : HEARTBEAT_SECONDS);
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
        badges={
          <>
            <RunBadge server={server} />
            <OwnerBadge owner={server.owner} />
          </>
        }
        actions={<PowerButtons server={server} />}
      >
        {egg?.description && (
          <p className="line-clamp-2 max-w-3xl text-sm leading-relaxed text-muted-foreground">{egg.description}</p>
        )}
        <FactList facts={facts} />
        <div className="border-t">
          <ServerTabs
            id={server.id}
            active={tab}
            properties={egg?.properties ?? false}
            content={server.content}
            capabilities={server.capabilities}
          />
        </div>
      </BannerHeader>
      {children}
    </div>
  );
}
