import type { MachineRoom } from "@volt/api";
import { MemoryStick } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { BentoTile } from "@/components/app/bento-tile";
import { PART_COLOURS, RoomBar, RoomLeft } from "@/components/room/room-bar";
import { formatRoom, useRoomParts, type RoomPart } from "@/components/room/room-parts";
import { cn } from "@/lib/utils";

function Part({ part }: { part: RoomPart }) {
  const row = (
    <>
      <span className={cn("size-2.5 shrink-0 rounded-full", PART_COLOURS[part.kind])} aria-hidden="true" />
      <span className="min-w-0 truncate font-medium">{part.name}</span>
      {part.detail && <span className="min-w-0 truncate text-muted-foreground">{part.detail}</span>}
      <span className="ml-auto shrink-0 pl-2 tabular-nums text-muted-foreground">{formatRoom(part.memoryMb)}</span>
    </>
  );
  const frame = "-mx-2 flex min-w-0 items-center gap-2 rounded-lg px-2 py-1.5 text-sm";
  return (
    <li className="min-w-0">
      {part.href ? (
        <Link href={part.href} className={cn(frame, "outline-none transition-colors hover:bg-accent/50 focus-visible:ring-[3px] focus-visible:ring-ring/50 motion-reduce:transition-none")}>
          {row}
        </Link>
      ) : (
        <span className={frame}>{row}</span>
      )}
    </li>
  );
}

/** The memory of one machine: the bar, and every server that holds some with why it keeps it or could give it up. */
export function RoomTile({ room }: { room: MachineRoom }) {
  const t = useTranslations("room");
  const parts = useRoomParts()(room);
  const asleep = room.asleep > 0 ? t("asleep", { count: room.asleep }) : null;
  return (
    <BentoTile title={t("machine")} icon={MemoryStick} controls={<RoomLeft room={room} className="text-sm text-muted-foreground" />}>
      <RoomBar room={room} className="h-3.5" />
      <ul className="grid gap-x-8 @2xl:grid-cols-2">
        {parts.map((part) => (
          <Part key={part.id} part={part} />
        ))}
      </ul>
      <p className="text-sm text-muted-foreground">{[asleep && `${asleep}.`, t("auto")].filter(Boolean).join(" ")}</p>
    </BentoTile>
  );
}
