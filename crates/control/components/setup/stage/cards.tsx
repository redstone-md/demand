import type { AccountView, MachineView, TargetView } from "@volt/api";
import { Cloud, Globe, HardDrive, UserRound } from "lucide-react";
import type { ReactNode } from "react";
import { useTranslations } from "use-intl";

import { UserAvatar } from "@/components/app/user-avatar";
import { presetIcon } from "@/components/games/presets";
import { formatBytes } from "@/components/machines/format";
import { Ticker } from "@/components/motion/ticker";
import { cn } from "@/lib/utils";

/** Dark glass over the scene, so words stay readable on any picture. */
export function Glass({ className, children }: { className?: string; children: ReactNode }) {
  return <div className={cn("w-full max-w-md rounded-3xl border border-white/15 bg-black/55 p-3 px-4 text-white shadow-2xl backdrop-blur-xl @4xl/setup:p-6", className)}>{children}</div>;
}

/** The account as it is typed. */
export function PlayerCard({ name }: { name: string }) {
  const t = useTranslations("setup.account");
  return (
    <Glass className="flex max-w-sm items-center gap-4">
      {name.trim() ? (
        <span className="origin-left scale-125 pr-2">
          <UserAvatar user={{ name, image: null }} size="lg" />
        </span>
      ) : (
        <span className="grid size-12 shrink-0 place-items-center rounded-full border border-dashed border-white/40">
          <UserRound className="size-5 text-white/60" />
        </span>
      )}
      <span className="min-w-0">
        <span className={cn("block truncate text-xl font-semibold", !name.trim() && "text-white/50")}>{name.trim() || t("plate")}</span>
        <span className="mt-1 inline-block rounded-full bg-ring/20 px-2.5 py-0.5 text-xs font-medium text-ring">{t("role")}</span>
      </span>
    </Glass>
  );
}

/** Everything the machines bring together, growing as they connect. */
export function PoolCard({ machines, accounts }: { machines: MachineView[]; accounts: AccountView[] }) {
  const t = useTranslations("setup.machine");
  const online = machines.filter((machine) => machine.online);
  const total = online.reduce((sum, machine) => sum + machine.facts.memoryBytes, 0);
  return (
    <Glass>
      <p className="text-sm text-white/70">{total > 0 ? t("pool") : t("poolEmpty")}</p>
      <p className="mt-0.5 text-4xl font-semibold tracking-tight tabular-nums @4xl/setup:text-6xl">
        <Ticker value={total > 0 ? formatBytes(total) : "0 GiB"} />
      </p>
      <div aria-hidden="true" className="mt-3 flex h-2.5 gap-1 overflow-hidden rounded-full bg-white/10 @4xl/setup:mt-6 @4xl/setup:h-4">
        {online.map((machine) => (
          <span key={machine.id} style={{ flexGrow: machine.facts.memoryBytes / total }} className="basis-0 animate-in rounded-full bg-ring fade-in zoom-in-50 duration-700 even:bg-chart-5" />
        ))}
      </div>
      <ul className="mt-5 grid gap-2.5 max-@4xl/setup:hidden">
        {online.slice(0, 5).map((machine) => (
          <li key={machine.id} className="flex items-center gap-3 text-sm">
            <span className="size-2 rounded-full bg-ring" />
            <span className="min-w-0 flex-1 truncate">{machine.name}</span>
            <span className="text-white/70 tabular-nums">{formatBytes(machine.facts.memoryBytes)}</span>
          </li>
        ))}
        {accounts.map((account) => (
          <li key={account.id} className="flex items-center gap-3 text-sm">
            <Cloud className="size-4 text-info" />
            <span className="min-w-0 flex-1 truncate">{account.name}</span>
          </li>
        ))}
      </ul>
    </Glass>
  );
}

/** A world on its way into each chosen place. */
export function VaultCard({ targets }: { targets: TargetView[] }) {
  return (
    <div className="flex w-full max-w-md items-center justify-center gap-4 @4xl/setup:gap-8">
      <img src={presetIcon("snow")} alt="" className="size-20 animate-bounce object-contain drop-shadow-2xl [animation-duration:2.4s] motion-reduce:animate-none @4xl/setup:size-36" />
      <span aria-hidden="true" className="flex gap-1.5">
        {[0, 1, 2].map((dot) => (
          <span key={dot} style={{ animationDelay: `${dot * 200}ms` }} className="size-2 animate-pulse rounded-full bg-white motion-reduce:animate-none" />
        ))}
      </span>
      <Glass className={cn("grid w-auto min-w-0 place-items-center gap-2 text-center", targets.length === 0 && "border-dashed")}>
        <HardDrive className={cn("size-8 @4xl/setup:size-12", targets.length > 0 ? "text-ring" : "text-white/50")} />
        {targets.length > 0 && <span className="max-w-36 truncate text-sm font-medium">{targets.map((target) => target.name).join(", ")}</span>}
      </Glass>
    </div>
  );
}

/** What friends type to join. */
export function AddressCard({ address, name }: { address: string; name?: string }) {
  const t = useTranslations("setup.extras");
  return (
    <Glass className="text-center">
      <Globe className="mx-auto size-7 text-ring @4xl/setup:size-10" />
      <p className="mt-2 text-sm text-white/70 @4xl/setup:mt-4">{name ?? t("plate")}</p>
      <p className="mt-1 font-mono text-lg font-medium break-all @4xl/setup:text-3xl">{address}</p>
    </Glass>
  );
}
