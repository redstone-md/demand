import type { Capability } from "@volt/api";
import { DatabaseBackup, Earth, FileCog, FolderOpen, Gamepad2, LayoutDashboard, Puzzle, Rocket, SlidersHorizontal, SquareTerminal, Users } from "lucide-react";

export type ServerTab = "overview" | "console" | "players" | "files" | "properties" | "plugins" | "saves" | "launcher" | "backups" | "settings" | "game" | "packs";

/** Each tab with the capability its page needs. */
const TABS = [
  { id: "overview", path: "", icon: LayoutDashboard, needs: "server.view" },
  { id: "console", path: "/console", icon: SquareTerminal, needs: "server.console" },
  { id: "players", path: "/players", icon: Users, needs: "server.view" },
  { id: "files", path: "/files", icon: FolderOpen, needs: "server.files" },
  { id: "properties", path: "/properties", icon: FileCog, needs: "server.settings" },
  { id: "plugins", path: "/plugins", icon: Puzzle, needs: "server.files" },
  { id: "saves", path: "/saves", icon: Earth, needs: "server.files" },
  { id: "launcher", path: "/launcher", icon: Rocket, needs: "server.settings" },
  { id: "backups", path: "/backups", icon: DatabaseBackup, needs: "server.backups" },
  { id: "settings", path: "/settings", icon: SlidersHorizontal, needs: "server.settings" },
  { id: "game", path: "/game", icon: Gamepad2, needs: "server.settings" },
] as const satisfies readonly { id: ServerTab; path: string; icon: unknown; needs: Capability }[];

export type TabLink = (typeof TABS)[number];

/** Tabs only Minecraft Java servers have. */
const JAVA: ReadonlySet<ServerTab> = new Set(["properties", "launcher"]);

/** The tabs a viewer sees; `java` tells a Minecraft Java server. */
export const visibleTabs = (java: boolean, capabilities: Capability[]): TabLink[] =>
  TABS.filter((tab) => (java || !JAVA.has(tab.id)) && capabilities.includes(tab.needs));

/** The tab that stands for a page without one: the catalogue of modpacks belongs to the mods. */
export const rowTab = (tab: ServerTab): ServerTab => (tab === "packs" ? "plugins" : tab);

/** The tab a route segment below `/servers/<id>` opens. */
export const tabOfSegment = (segment: string | null): ServerTab =>
  segment === "packs" ? "packs" : (TABS.find((tab) => tab.path === `/${segment}`)?.id ?? "overview");
