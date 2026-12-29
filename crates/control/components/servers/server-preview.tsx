import type { CloudPlan, EggForm, MachineChoice } from "@volt/api";
import { Cpu, MemoryStick, Moon } from "lucide-react";
import { useTranslations } from "use-intl";

import { useFormValues } from "@/components/forms/use-form-values";
import { GameBanner, GameIcon } from "@/components/games/game-art";
import { bestOwn, cheapest } from "@/components/clouds/money";
import { formatMemory } from "@/components/servers/memory";

interface ServerPreviewProps {
  egg: EggForm;
  machines: MachineChoice[];
  cloud?: CloudPlan | null;
  /** The values the form starts with. */
  initial: { name: string; memory: string; machine: string; idleAfter: string; market: string };
}

/** Inside the new-server form: the server as it will look, following what is typed. */
export function ServerPreview({ egg, machines, cloud, initial }: ServerPreviewProps) {
  const t = useTranslations("servers");
  const [anchor, values] = useFormValues(initial);
  const game = { name: egg.name, seed: egg.id, art: egg.art };
  const memory = Number(values.memory) || 0;
  const own = cloud && values.machine === "auto" ? bestOwn(cloud.own, memory)?.name : undefined;
  const picked = cloud ? (own ?? cheapest(cloud.quotes, memory, cloud.overheadMb, values.market === "spot" ? "spot" : "ondemand")?.accountName) : undefined;
  const machine = ["auto", "cloud"].includes(values.machine) ? picked : machines.find((choice) => choice.id === values.machine)?.name;
  const idle = Number(values.idleAfter) || 0;
  const facts = [
    { icon: MemoryStick, label: t("detail.memory"), value: memory ? formatMemory(memory) : "—" },
    { icon: Cpu, label: t("detail.place"), value: machine ?? t(values.machine === "cloud" ? "form.cloudOnly" : "detail.placeAuto") },
    ...(egg.countsPlayers ? [{ icon: Moon, label: t("detail.sleep"), value: idle ? t("detail.sleepAfter", { minutes: idle }) : t("detail.never") }] : []),
  ];
  return (
    <div ref={anchor} data-reveal className="flex h-full min-h-0 flex-col overflow-hidden rounded-2xl border bg-card">
      <GameBanner {...game} slot="cover" className="flex min-h-60 flex-1 flex-col justify-end p-5">
        <div aria-hidden="true" className="absolute inset-0 -z-10 bg-linear-to-t from-card via-card/50 via-35% to-transparent" />
        <GameIcon {...game} className="mb-3 size-14 rounded-2xl shadow-lg ring-1 ring-white/10" />
        <p className="line-clamp-2 text-xl leading-tight font-semibold break-words">{values.name.trim() || egg.name}</p>
        <p className="truncate text-sm text-foreground/75">{egg.game}</p>
      </GameBanner>
      <dl className="grid shrink-0 gap-3 border-t px-5 py-4 text-sm">
        {facts.map(({ icon: Icon, label, value }) => (
          <div key={label} className="flex items-center gap-2.5">
            <Icon className="size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
            <dt className="text-muted-foreground">{label}</dt>
            <dd className="ml-auto min-w-0 truncate font-medium tabular-nums" title={value}>
              {value}
            </dd>
          </div>
        ))}
      </dl>
    </div>
  );
}
