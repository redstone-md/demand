import type { VoiceBan, VoiceRoom } from "@volt/api";
import { Ban, KeyRound, Lock, LockOpen, Pencil, ShieldAlert, X } from "lucide-react";
import { useTranslations } from "use-intl";

import { BentoTile, TileEmpty } from "@/components/app/bento-tile";
import { Ticker } from "@/components/motion/ticker";
import type { VoiceDialog } from "@/components/servers/voice/dialogs";
import { Button } from "@/components/ui/button";
import { Progress } from "@/components/ui/progress";

/** The voice server itself: its banner, how full it is and how people join. */
export function ServerTile({ room, onOpen }: { room: VoiceRoom; onOpen?: (dialog: VoiceDialog) => void }) {
  const t = useTranslations("voice");
  const online = room.people.length;
  const Join = room.locked ? Lock : LockOpen;
  return (
    <section data-reveal className="shrink-0 overflow-hidden rounded-2xl border bg-card">
      {room.banner && <img src={room.banner} alt="" referrerPolicy="no-referrer" className="aspect-[4/1] w-full object-cover" />}
      <div className="grid gap-3.5 p-5">
        <h2 className="min-w-0 truncate text-base font-semibold" title={room.name}>
          {room.name}
        </h2>
        <div className="grid gap-2.5">
          <p className="text-4xl font-semibold tracking-tight tabular-nums">
            <Ticker value={String(online)} />
            <span className="text-lg font-normal text-muted-foreground"> / {room.slots}</span>
          </p>
          <Progress value={Math.min(100, (online / Math.max(1, room.slots)) * 100)} aria-label={t("online", { online, slots: room.slots })} />
        </div>
        <p className="flex items-center gap-2 text-sm text-muted-foreground">
          <Join className="size-4 shrink-0" aria-hidden="true" /> {t(room.locked ? "server.closed" : "server.open")}
        </p>
        {onOpen && (
          <div className="flex flex-wrap gap-2">
            <Button size="sm" variant="outline" onClick={() => onOpen({ kind: "server" })}>
              <Pencil /> {t("server.edit")}
            </Button>
            {room.groups.length > 0 && (
              <Button size="sm" variant="outline" onClick={() => onOpen({ kind: "key" })}>
                <KeyRound /> {t("server.key")}
              </Button>
            )}
          </div>
        )}
      </div>
    </section>
  );
}

/** Who is banned; a ban by address gets a warning, since everyone shares one. */
export function BansTile({ bans, pending, onLift }: { bans: VoiceBan[]; pending: boolean; onLift: (ban: VoiceBan) => void }) {
  const t = useTranslations("voice.bans");
  return (
    <BentoTile title={t("title")} icon={Ban} className="@4xl:min-h-0">
      {bans.length === 0 ? (
        <TileEmpty>{t("none")}</TileEmpty>
      ) : (
        <ul className="-mr-2 grid min-h-0 content-start gap-2 overflow-y-auto overscroll-contain pr-2">
          {bans.map((ban) => (
            <li key={ban.id} className="flex min-w-0 items-center gap-2 rounded-lg border py-1.5 pr-1.5 pl-3">
              <div className="min-w-0 flex-1">
                <p className="truncate text-sm font-medium">{ban.name}</p>
                <p className="truncate text-xs text-muted-foreground">{[t("lasts", { seconds: ban.seconds }), ban.reason].filter(Boolean).join(" · ")}</p>
                {ban.byAddress && (
                  <p className="flex items-center gap-1.5 text-xs text-danger">
                    <ShieldAlert className="size-3.5 shrink-0" aria-hidden="true" /> {t("address")}
                  </p>
                )}
              </div>
              <Button size="icon" variant="ghost" className="size-8 shrink-0" disabled={pending} onClick={() => onLift(ban)} aria-label={t("lift", { name: ban.name })}>
                <X />
              </Button>
            </li>
          ))}
        </ul>
      )}
    </BentoTile>
  );
}
