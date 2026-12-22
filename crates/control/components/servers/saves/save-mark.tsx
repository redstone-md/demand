import type { SaveView, ServerView } from "@volt/api";

import { GameIcon } from "@/components/games/game-art";
import { cn } from "@/lib/utils";

/** The world's own picture, or the game's icon. */
export function SaveMark({ save, server, className }: { save: SaveView; server: ServerView; className?: string }) {
  if (save.icon) {
    return <img src={save.icon} alt="" className={cn("size-12 shrink-0 rounded-xl border object-cover [image-rendering:pixelated]", className)} />;
  }
  return <GameIcon name={server.eggName} seed={save.id} art={server.art} className={cn("size-12", className)} />;
}
