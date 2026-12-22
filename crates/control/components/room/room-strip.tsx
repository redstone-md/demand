import type { MachineRoom } from "@volt/api";
import { Cpu } from "lucide-react";
import { useTranslations } from "use-intl";

import { PART_COLOURS, RoomBar, RoomLeft } from "@/components/room/room-bar";
import { formatRoom, useRoomParts } from "@/components/room/room-parts";
import { cn } from "@/lib/utils";

/** What holds the memory in one line of names, the largest first. */
export function RoomNames({ room, className }: { room: MachineRoom; className?: string }) {
  const t = useTranslations("room");
  const taken = useRoomParts()(room).filter((part) => part.kind !== "system");
  const asleep = room.asleep > 0 ? t("asleep", { count: room.asleep }) : null;
  if (taken.length === 0) return <p className={cn("truncate text-xs text-muted-foreground", className)}>{[t("nothing"), asleep].filter(Boolean).join(" · ")}</p>;
  return (
    <ul className={cn("flex min-w-0 items-center gap-x-3 overflow-hidden text-xs text-muted-foreground", className)}>
      {taken.map((part) => (
        <li key={part.id} title={part.detail} className="flex min-w-0 items-center gap-1.5">
          <span className={cn("size-2 shrink-0 rounded-full", PART_COLOURS[part.kind])} aria-hidden="true" />
          <span className="truncate text-foreground">{part.name}</span>
          <span className="shrink-0 tabular-nums">{formatRoom(part.memoryMb)}</span>
        </li>
      ))}
    </ul>
  );
}

/** The viewer's connected machines as one pool: what is free in all of them, then each with who holds its memory. */
export function RoomStrip({ rooms }: { rooms: MachineRoom[] }) {
  const t = useTranslations("room");
  if (rooms.length === 0) return null;
  const sum = (of: (room: MachineRoom) => number) => formatRoom(rooms.reduce((total, room) => total + of(room), 0));
  return (
    <section aria-label={t("title")} data-reveal className="grid gap-3 rounded-2xl border bg-card px-4 py-3">
      {rooms.length > 1 && (
        <header className="flex min-w-0 items-center justify-between gap-3 text-sm">
          <h2 className="truncate font-medium">{t("title")}</h2>
          <span className="shrink-0 tabular-nums">{t("free", { free: sum((room) => room.freeMb), total: sum((room) => room.totalMb) })}</span>
        </header>
      )}
      <ul className={cn("grid gap-x-6 gap-y-3", rooms.length > 1 && "@xl:grid-cols-2", rooms.length > 2 && "@4xl:grid-cols-3")}>
        {rooms.map((room) => (
          <li key={room.machineId} className="grid min-w-0 gap-2">
            <div className="flex min-w-0 items-center justify-between gap-3 text-sm">
              <span className="flex min-w-0 items-center gap-2 font-medium">
                <Cpu className="size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
                <span className="truncate">{room.name}</span>
              </span>
              <RoomLeft room={room} className="shrink-0 text-xs text-muted-foreground" />
            </div>
            <RoomBar room={room} />
            <RoomNames room={room} />
          </li>
        ))}
      </ul>
    </section>
  );
}
