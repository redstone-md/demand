import type { MachineRoom } from "@volt/api";
import { useTranslations } from "use-intl";

import { formatRoom, useRoomParts, type RoomPart } from "@/components/room/room-parts";
import { cn } from "@/lib/utils";

/** Solid is kept, pale can go to sleep, moving is on its way; what nobody can free is grey. */
export const PART_COLOURS: Record<RoomPart["kind"], string> = {
  kept: "bg-link",
  empty: "bg-link/45",
  starting: "bg-link/70 animate-pulse motion-reduce:animate-none",
  stopping: "bg-link/20 animate-pulse motion-reduce:animate-none",
  others: "bg-muted-foreground/60",
  system: "bg-muted-foreground/25",
};

/** Who holds how much of a machine's memory, as one line; the empty end is free. */
export function RoomBar({ room, className }: { room: MachineRoom; className?: string }) {
  const t = useTranslations("room");
  const parts = useRoomParts()(room);
  const label = parts.map((part) => `${part.name} ${formatRoom(part.memoryMb)}`).join(", ");
  // Servers that were started before may hold more than there is; the bar is then full.
  const scale = Math.max(room.totalMb, parts.reduce((sum, part) => sum + part.memoryMb, 0));
  return (
    <div role="img" aria-label={t("bar", { machine: room.name, servers: label })} className={cn("flex h-2.5 gap-0.5 overflow-hidden rounded-full bg-muted", className)}>
      {parts.map((part) => (
        <span
          key={part.id}
          title={[part.name, formatRoom(part.memoryMb), part.detail].filter(Boolean).join(" · ")}
          className={cn("h-full min-w-1 rounded-[3px] transition-[width,background-color] duration-500 first:rounded-l-full motion-reduce:transition-none", PART_COLOURS[part.kind])}
          style={{ width: `${(part.memoryMb / scale) * 100}%` }}
        />
      ))}
    </div>
  );
}

/** The free memory of a machine in words. */
export function RoomLeft({ room, className }: { room: MachineRoom; className?: string }) {
  const t = useTranslations("room");
  return <span className={cn("tabular-nums", className)}>{t("free", { free: formatRoom(room.freeMb), total: formatRoom(room.totalMb) })}</span>;
}
