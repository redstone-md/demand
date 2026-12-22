import { ArrowUpRight, Globe, LockKeyhole, ShieldAlert, ShieldX } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { cn } from "@/lib/utils";

import { Tile } from "../controls/tile";
import { ToggleTile } from "../controls/toggle-tile";
import { useEditor, useSetting } from "../editor-context";

/** Who gets in, by the two switches that decide it: accounts checked, then only the whitelist. */
const DOORS = {
  everyone: { icon: Globe, look: "border-primary/50 bg-primary/10", mark: "bg-primary/25 text-link" },
  listed: { icon: LockKeyhole, look: "border-primary/50 bg-primary/10", mark: "bg-primary/25 text-link" },
  anyoneListed: { icon: ShieldAlert, look: "border-warning/40 bg-warning/5", mark: "bg-warning/15 text-warning" },
  anyone: { icon: ShieldX, look: "border-danger/40 bg-destructive/15", mark: "bg-destructive/40 text-danger" },
} as const;

/** The answer to "who can join", then the switches that make it, each with what it means now. */
export function AccessSection() {
  const t = useTranslations("properties");
  const { server } = useEditor();
  const online = useSetting("online-mode");
  const whitelist = useSetting("white-list");
  const door = online.on ? (whitelist.on ? "listed" : "everyone") : whitelist.on ? "anyoneListed" : "anyone";
  const { icon: Icon, look, mark } = DOORS[door];
  return (
    <div className="grid gap-3.5">
      <section aria-live="polite" className={cn("flex flex-wrap items-center gap-x-5 gap-y-4 rounded-2xl border p-5 transition-colors duration-300", look)}>
        <span key={door} className={cn("grid size-14 shrink-0 animate-in place-items-center rounded-2xl duration-300 zoom-in-75", mark)}>
          <Icon className="size-7" aria-hidden="true" />
        </span>
        <div className="min-w-0 flex-1 basis-56 space-y-1">
          <h2 className="text-xs font-medium text-muted-foreground">{t("access.title")}</h2>
          <p className="text-xl font-semibold tracking-tight">{t(`access.${door}`)}</p>
          <p className="text-sm leading-relaxed text-muted-foreground">{t(`access.${door}Text`)}</p>
        </div>
        <Link href={`/servers/${server.id}/players`} className="flex shrink-0 items-center gap-1 text-sm text-link underline-offset-4 hover:underline">
          {t("access.players")} <ArrowUpRight className="size-4" aria-hidden="true" />
        </Link>
      </section>
      <Tile>
        <div className="grid gap-2.5 @2xl:grid-cols-2">
          <ToggleTile name="online-mode">{online.locked ? undefined : t(online.on ? "access.onlineOn" : "access.onlineOff")}</ToggleTile>
          <ToggleTile name="white-list">{t(whitelist.on ? "access.listOn" : "access.listOff")}</ToggleTile>
          {whitelist.on && <ToggleTile name="enforce-whitelist" />}
          <ToggleTile name="enforce-secure-profile" />
          <ToggleTile name="prevent-proxy-connections" />
        </div>
      </Tile>
    </div>
  );
}
