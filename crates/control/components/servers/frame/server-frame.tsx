import type { EggForm, ServerView } from "@volt/api";
import { useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { useTranslations } from "use-intl";
import { useNavigationPending, useRouter, useSearchParams, useSelectedLayoutSegment } from "volt-rs/navigation";

import { Page } from "@/components/app/page";
import { HEARTBEAT_SECONDS, useAutoRefresh } from "@/components/machines/use-auto-refresh";
import { ServerHeader } from "@/components/servers/frame/server-header";
import { ServerTabs } from "@/components/servers/frame/server-tabs";
import { TabPanels } from "@/components/servers/frame/tab-panels";
import { rowTab, tabOfSegment, visibleTabs, type ServerTab, type TabLink } from "@/components/servers/frame/tabs";
import { MinecraftPlayers } from "@/components/servers/players/player-head";
import { isTransitional, runLabel } from "@/components/servers/run-badge";
import { useLeaveGuard } from "@/lib/use-leave-guard";

/** How often a server's pages reload while it installs, starts or stops. */
const BUSY_REFRESH_SECONDS = 3;

interface ServerFrameProps {
  server: ServerView;
  egg: EggForm | null | undefined;
  children: ReactNode;
}

/** What all tabs of a server share: its header, the row of tabs, and the opened tabs below it. It stays mounted between them. */
export function ServerFrame({ server, egg, children }: ServerFrameProps) {
  const t = useTranslations("servers.detail");
  useAutoRefresh(isTransitional(runLabel(server)) ? BUSY_REFRESH_SECONDS : HEARTBEAT_SECONDS);
  const active = tabOfSegment(useSelectedLayoutSegment());
  const properties = egg?.properties ?? false;
  const voice = egg?.voice ?? false;
  const allowed = server.capabilities.join();
  const tabs = useMemo(() => visibleTabs({ java: properties, voice }, server.capabilities), [properties, voice, allowed]);

  const loading = useNavigationPending();
  const [next, setNext] = useState<ServerTab | null>(null);
  useEffect(() => {
    if (!loading) setNext(null);
  }, [loading, active]);

  const [unsaved, setUnsaved] = useState<ReadonlySet<ServerTab>>(new Set());
  const onUnsaved = useCallback((tab: ServerTab, dirty: boolean) => {
    setUnsaved((shown) => {
      if (shown.has(tab) === dirty) return shown;
      const changed = new Set(shown);
      if (dirty) changed.add(tab);
      else changed.delete(tab);
      return changed;
    });
  }, []);
  const base = `/servers/${server.id}`;
  useLeaveGuard(unsaved.size > 0, t("leave"), base);

  // A tab opens where it was left, such as a folder of the files.
  const search = useSearchParams().toString();
  const places = useRef(new Map<ServerTab, string>());
  places.current.set(active, search);
  const hrefOf = ({ id, path }: TabLink) => {
    const query = places.current.get(id);
    return `${base}${path}${query ? `?${query}` : ""}`;
  };

  const router = useRouter();
  const open = (tab: TabLink) => {
    setNext(tab.id);
    void router.push(hrefOf(tab), { scroll: false });
  };

  return (
    <Page fill>
      <ServerHeader server={server} voice={voice} />
      <ServerTabs tabs={tabs} active={rowTab(next ?? active)} content={server.content} unsaved={unsaved} hrefOf={hrefOf} onOpen={setNext} />
      <MinecraftPlayers value={properties}>
        <TabPanels tabs={tabs} active={active} next={next} onUnsaved={onUnsaved} onOpen={open}>
          {children}
        </TabPanels>
      </MinecraftPlayers>
    </Page>
  );
}
