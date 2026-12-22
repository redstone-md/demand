import type { EggForm, ServerView } from "@volt/api";
import type { ReactNode } from "react";
import { useTranslations } from "use-intl";

import { Page } from "@/components/app/page";
import { BannerHeader } from "@/components/games/banner-header";
import { HEARTBEAT_SECONDS, useAutoRefresh } from "@/components/machines/use-auto-refresh";
import { ArtButton } from "@/components/servers/art/art-button";
import { formatMemory } from "@/components/servers/memory";
import { ConnectBar } from "@/components/servers/overview/connect-bar";
import { PowerButtons } from "@/components/servers/power-buttons";
import { isTransitional, RunBadge, runLabel } from "@/components/servers/run-badge";
import { ServerTabs, type ServerTab } from "@/components/servers/server-tabs";
import { OwnerBadge } from "@/components/team/owner-badge";
import { cn } from "@/lib/utils";

/** How often a server's pages reload while it installs, starts or stops. */
const BUSY_REFRESH_SECONDS = 3;

/** Tabs whose content sizes itself to the space left and scrolls inside, instead of scrolling as a whole. */
const FIXED: ReadonlySet<ServerTab> = new Set(["overview", "console", "files", "settings", "game", "backups"]);

interface ServerShellProps {
  server: ServerView;
  egg: EggForm | null | undefined;
  tab: ServerTab;
  children: ReactNode;
}

/**
 * The frame of every tab of a server: its artwork, name, state and power buttons, then the tabs. The frame stays in
 * place and the tab scrolls below it. The overview shows the artwork large; the other tabs keep to one row.
 */
export function ServerShell({ server, egg, tab, children }: ServerShellProps) {
  const t = useTranslations("servers.detail");
  useAutoRefresh(isTransitional(runLabel(server)) ? BUSY_REFRESH_SECONDS : HEARTBEAT_SECONDS);
  const overview = tab === "overview";
  const editable = server.capabilities.includes("server.settings");
  const facts = [server.game, formatMemory(server.memoryMb)];
  if (server.players) facts.push(t("playersNow", { online: server.players.online, max: server.players.max ?? 0 }));
  return (
    <Page fill>
      <BannerHeader
        size={overview ? "hero" : "bar"}
        game={{ name: server.eggName, seed: server.eggId, art: server.art }}
        title={server.name}
        subtitle={facts.join(" · ")}
        badges={
          <>
            <RunBadge server={server} />
            <OwnerBadge owner={server.owner} />
          </>
        }
        actions={<PowerButtons server={server} />}
        corner={overview && editable ? <ArtButton server={server} /> : undefined}
        below={overview ? <ConnectBar server={server} /> : undefined}
      >
        <ServerTabs
          id={server.id}
          active={tab}
          properties={egg?.properties ?? false}
          content={server.content}
          capabilities={server.capabilities}
        />
      </BannerHeader>
      {/* The negative margin puts the scrollbar in the page's gutter, so it does not narrow the tab. */}
      <div
        data-reveal
        className={cn(
          "flex-1",
          // Below this height the page scrolls instead of squeezing the tab.
          FIXED.has(tab)
            ? "flex min-h-0 flex-col tall:min-h-[25rem]"
            : "min-h-0 tall:-mr-3 tall:overflow-y-auto tall:overscroll-contain tall:pr-3 tall:pb-2 tall:[scrollbar-gutter:stable]",
        )}
      >
        {children}
      </div>
    </Page>
  );
}
