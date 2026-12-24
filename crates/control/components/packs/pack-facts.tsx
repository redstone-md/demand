import type { PackPreview } from "@volt/api";
import { Boxes, Coffee, Download, Gamepad2, Hammer, type LucideIcon } from "lucide-react";
import { useTranslations } from "use-intl";

import { formatBytes } from "@/components/machines/format";
import { Skeleton } from "@/components/ui/skeleton";
import { cn } from "@/lib/utils";

/** The game, loader, Java, mods and size of a pack's version; a column in a wide `@container`, else in a row. */
export function PackFacts({ plan, className }: { plan?: PackPreview; className?: string }) {
  const t = useTranslations("packs");
  const facts: { icon: LucideIcon; label: string; value?: string | null }[] = [
    { icon: Gamepad2, label: t("new.game"), value: plan?.gameVersion },
    { icon: Hammer, label: t("new.loader"), value: plan && (plan.loader ? `${t(`loaders.${plan.loader}`)} ${plan.loaderVersion}` : t("new.ownLoader")) },
    { icon: Coffee, label: t("new.java"), value: plan && String(plan.java) },
    { icon: Boxes, label: t("new.mods"), value: plan && (plan.mods == null ? null : String(plan.mods)) },
    { icon: Download, label: t("new.size"), value: plan && (plan.size == null ? null : formatBytes(plan.size)) },
  ];
  // What only the installed pack tells has no line.
  const known = facts.filter((fact) => fact.value !== null);
  return (
    <dl className={cn("grid gap-3 text-sm @max-5xl:grid-cols-[repeat(auto-fit,minmax(8.5rem,1fr))]", className)} aria-busy={!plan}>
      {!plan && (
        <span role="status" className="sr-only">
          {t("new.checking")}
        </span>
      )}
      {known.map(({ icon, icon: Icon, label, value }) => (
        <div key={label} className="flex h-5 items-center gap-2.5">
          <Icon className="size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
          <dt className={cn("text-muted-foreground", (icon === Hammer || icon === Download) && "@max-5xl:sr-only")}>{label}</dt>
          <dd className="min-w-0 truncate font-medium tabular-nums @5xl:ml-auto">{value ?? <Skeleton className="h-4 w-20" />}</dd>
        </div>
      ))}
    </dl>
  );
}
