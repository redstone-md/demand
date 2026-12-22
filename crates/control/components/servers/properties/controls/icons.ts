import {
  Ban, BadgeCheck, Castle, DoorOpen, Drama, EyeOff, Feather, FileCheck2, Flame, ListChecks, MessageSquareLock, PackageCheck, PawPrint, Radio, Search, Skull,
  SlidersHorizontal, SquareTerminal, Swords, SquareCode, UserRound, UserX, type LucideIcon,
} from "lucide-react";

const ICONS: Record<string, LucideIcon> = {
  "enable-status": Radio,
  "hide-online-players": EyeOff,
  hardcore: Flame,
  pvp: Swords,
  "force-gamemode": Drama,
  "allow-flight": Feather,
  "enable-command-block": SquareCode,
  "generate-structures": Castle,
  "allow-nether": DoorOpen,
  "spawn-animals": PawPrint,
  "spawn-monsters": Skull,
  "spawn-npcs": UserRound,
  "online-mode": BadgeCheck,
  "white-list": ListChecks,
  "enforce-whitelist": UserX,
  "enforce-secure-profile": MessageSquareLock,
  "prevent-proxy-connections": Ban,
  "enable-query": Search,
  "enable-rcon": SquareTerminal,
  "require-resource-pack": PackageCheck,
  "resource-pack": FileCheck2,
};

export const iconFor = (key: string): LucideIcon => ICONS[key] ?? SlidersHorizontal;
