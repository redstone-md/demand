import type { MachineRoom, RoomServer } from "@volt/api";
import { useTranslations } from "use-intl";

import { formatBytes } from "@/components/machines/format";

/** One stretch of the bar. */
export interface RoomPart {
  id: string;
  /** The server, or what else holds the memory. */
  name: string;
  memoryMb: number;
  kind: RoomServer["state"] | "system" | "others";
  /** What it does, in words. */
  detail?: string;
  /** Opens the server. */
  href?: string;
}

/** Memory of a machine in MiB as people read it, such as `2.3 GB`. */
export function formatRoom(mb: number): string {
  return mb === 0 ? "0 GiB" : formatBytes(mb * 1024 * 1024);
}

/** The parts of a machine's memory that are taken, the servers first, with the words for each. */
export function useRoomParts() {
  const t = useTranslations("room");
  const detail = (server: RoomServer): string => {
    if (server.state !== "kept") return t(`state.${server.state}`);
    return server.players == null ? t("state.unknown") : t("state.kept", { count: server.players });
  };
  return (room: MachineRoom): RoomPart[] => {
    const parts: RoomPart[] = room.servers.map((server) => ({
      id: server.id,
      name: server.name,
      memoryMb: server.memoryMb,
      kind: server.state,
      detail: detail(server),
      href: `/servers/${server.id}`,
    }));
    if (room.hiddenMb > 0) parts.push({ id: "others", name: t("others"), memoryMb: room.hiddenMb, kind: "others" });
    parts.push({ id: "system", name: t("system"), memoryMb: room.systemMb, kind: "system" });
    return parts;
  };
}
