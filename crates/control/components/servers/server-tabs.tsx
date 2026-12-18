import type { ContentKind } from "@volt/api";
import { DatabaseBackup, FileCog, FolderOpen, Gamepad2, LayoutDashboard, Puzzle, SlidersHorizontal, SquareTerminal } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { cn } from "@/lib/utils";

export type ServerTab = "overview" | "console" | "files" | "properties" | "plugins" | "backups" | "settings" | "game";

const TABS = [
  { id: "overview", path: "", icon: LayoutDashboard },
  { id: "console", path: "/console", icon: SquareTerminal },
  { id: "files", path: "/files", icon: FolderOpen },
  { id: "properties", path: "/properties", icon: FileCog },
  { id: "plugins", path: "/plugins", icon: Puzzle },
  { id: "backups", path: "/backups", icon: DatabaseBackup },
  { id: "settings", path: "/settings", icon: SlidersHorizontal },
  { id: "game", path: "/game", icon: Gamepad2 },
] as const;

/**
 * The sections of a server's page, as links so each tab has its own address and works without JavaScript.
 * Properties is there only for Minecraft Java servers; the extensions tab is called Mods on mod loaders.
 */
export function ServerTabs(props: { id: string; active: ServerTab; properties: boolean; content?: ContentKind | null }) {
  const { id, active, properties, content } = props;
  const t = useTranslations("servers.tabs");
  return (
    <nav aria-label={t("label")} className="-mb-px flex gap-1 overflow-x-auto">
      {TABS.filter((tab) => properties || tab.id !== "properties").map(({ id: tab, path, icon: Icon }) => (
        <Link
          key={tab}
          href={`/servers/${id}${path}`}
          aria-current={tab === active ? "page" : undefined}
          className={cn(
            "flex shrink-0 items-center gap-2 border-b-2 px-3 py-3 text-sm font-medium transition-colors focus-visible:rounded-md focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none",
            tab === active
              ? "border-primary text-foreground"
              : "border-transparent text-muted-foreground hover:text-foreground",
          )}
        >
          <Icon className="size-4" aria-hidden="true" />
          {tab === "plugins" && content === "mods" ? t("mods") : t(tab)}
        </Link>
      ))}
    </nav>
  );
}
