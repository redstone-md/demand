import type { Capability, ContentKind } from "@volt/api";
import { DatabaseBackup, FileCog, FolderOpen, Gamepad2, LayoutDashboard, Puzzle, SlidersHorizontal, SquareTerminal, Users } from "lucide-react";
import { useEffect, useRef } from "react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { useGlide } from "@/lib/motion/use-glide";
import { cn } from "@/lib/utils";

export type ServerTab = "overview" | "console" | "players" | "files" | "properties" | "plugins" | "backups" | "settings" | "game";

/** Each tab with the capability its page needs. */
const TABS = [
  { id: "overview", path: "", icon: LayoutDashboard, needs: "server.view" },
  { id: "console", path: "/console", icon: SquareTerminal, needs: "server.console" },
  { id: "players", path: "/players", icon: Users, needs: "server.view" },
  { id: "files", path: "/files", icon: FolderOpen, needs: "server.files" },
  { id: "properties", path: "/properties", icon: FileCog, needs: "server.settings" },
  { id: "plugins", path: "/plugins", icon: Puzzle, needs: "server.files" },
  { id: "backups", path: "/backups", icon: DatabaseBackup, needs: "server.backups" },
  { id: "settings", path: "/settings", icon: SlidersHorizontal, needs: "server.settings" },
  { id: "game", path: "/game", icon: Gamepad2, needs: "server.settings" },
] as const satisfies readonly { id: ServerTab; path: string; icon: unknown; needs: Capability }[];

/**
 * The sections of a server's page, as links so each tab has its own address and works without JavaScript.
 * Properties is there only for Minecraft Java servers; the extensions tab is called Mods on mod loaders. Tabs
 * the viewer has no capability for are left out.
 */
export function ServerTabs(props: {
  id: string;
  active: ServerTab;
  properties: boolean;
  content?: ContentKind | null;
  capabilities: Capability[];
}) {
  const { id, active, properties, content, capabilities } = props;
  const t = useTranslations("servers.tabs");
  const row = useRef<HTMLElement>(null);
  const marker = useGlide(row, `server:${id}`, active);
  // On a phone the row scrolls sideways: bring the open tab into view without moving the page.
  useEffect(() => {
    const nav = row.current;
    const open = nav?.querySelector<HTMLElement>("[aria-current=page]");
    if (nav && open) nav.scrollLeft = open.offsetLeft - nav.offsetLeft - (nav.clientWidth - open.offsetWidth) / 2;
  }, [active]);
  return (
    <nav ref={row} aria-label={t("label")} className="relative -mx-1 flex gap-0.5 overflow-x-auto py-1.5 [scrollbar-width:none]">
      <span ref={marker} aria-hidden="true" className="invisible absolute top-0 left-0 rounded-lg bg-accent" />
      {TABS.filter((tab) => (properties || tab.id !== "properties") && capabilities.includes(tab.needs)).map(({ id: tab, path, icon: Icon }) => (
        <Link
          key={tab}
          href={`/servers/${id}${path}`}
          aria-current={tab === active ? "page" : undefined}
          className={cn(
            "relative flex shrink-0 items-center gap-2 rounded-lg px-3 py-1.5 text-sm font-medium transition-colors focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none",
            tab === active
              ? "text-foreground [&_svg]:text-link"
              : "text-muted-foreground hover:text-foreground",
          )}
        >
          <Icon className="size-4" aria-hidden="true" />
          {tab === "plugins" && content === "mods" ? t("mods") : t(tab)}
        </Link>
      ))}
    </nav>
  );
}
