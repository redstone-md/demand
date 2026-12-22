import { useTranslations } from "use-intl";

import { presetIcon, type Preset } from "@/components/games/presets";
import { cn } from "@/lib/utils";

import type { Beat } from "./beats";

const FRIENDS: Preset[] = ["cherry", "desert", "snow"];

/** The server of the story as friends see it: its name, its address that never changes, and who is in. */
export function Plate({ beat }: { beat: Beat }) {
  const t = useTranslations("setup.story");
  const status = beat.status === "playing" ? t("status.playing", { count: beat.friends }) : t(`status.${beat.status}`);
  return (
    <div aria-hidden="true" className="flex items-center gap-3 rounded-2xl border border-white/10 bg-black/45 p-3 pr-4 text-white backdrop-blur-md">
      <span className="relative flex size-3 shrink-0">
        {beat.scene !== "asleep" && <span className="absolute inline-flex size-full animate-ping rounded-full bg-ring/60 motion-reduce:animate-none" />}
        <span className={cn("relative inline-flex size-3 rounded-full transition-colors duration-500", beat.scene === "online" ? "bg-ring" : beat.scene === "busy" ? "bg-warning" : "bg-white/35")} />
      </span>
      <span className="min-w-0 flex-1">
        <span className="block truncate text-sm font-semibold">{t("server")}</span>
        <span className="block truncate text-xs text-white/70">
          <span className="font-mono">play.example.com</span>
          {" · "}
          {status}
        </span>
      </span>
      <span className="flex -space-x-2">
        {FRIENDS.map((friend, index) => (
          <span
            key={friend}
            className={cn(
              "grid size-8 place-items-center rounded-full border-2 border-black/60 bg-neutral-800 transition-[scale,opacity] duration-500 ease-out motion-reduce:transition-none",
              index < beat.friends ? "scale-100 opacity-100" : "scale-0 opacity-0",
            )}
            style={{ transitionDelay: `${index * 120}ms` }}
          >
            <img src={presetIcon(friend)} alt="" className="size-5 object-contain" />
          </span>
        ))}
      </span>
    </div>
  );
}
