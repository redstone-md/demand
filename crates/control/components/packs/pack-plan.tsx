import type { PackCard, PackPreview } from "@volt/api";
import { Boxes, Coffee, Download, ExternalLink, Gamepad2, Hammer, TriangleAlert, type LucideIcon } from "lucide-react";
import { useTranslations } from "use-intl";

import { formatBytes } from "@/components/machines/format";
import { PackArt } from "@/components/packs/pack-card";
import { ProjectIcon } from "@/components/servers/plugins/project-icon";
import { Skeleton } from "@/components/ui/skeleton";
import { cn } from "@/lib/utils";

/** Blocked mods listed by name. */
const NAMED = 8;

interface PackPlanProps {
  card?: PackCard;
  version?: string;
  plan?: PackPreview;
  error?: string;
}

/** What a server of a pack gets: its picture, then loader, game, Java and mods, or why it cannot be installed. */
export function PackPlan({ card, version, plan, error }: PackPlanProps) {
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
    <aside data-reveal className="flex min-h-0 min-w-0 flex-col overflow-hidden rounded-2xl border bg-card @max-5xl:order-first">
      <div className="relative isolate flex min-h-32 flex-1 flex-col justify-end p-5 @5xl:min-h-56">
        {card && <PackArt pack={card} className="absolute! inset-0 -z-20" />}
        <div aria-hidden="true" className="absolute inset-0 -z-10 bg-linear-to-t from-card via-card/60 to-transparent" />
        {card ? (
          <>
            <ProjectIcon title={card.title} iconUrl={card.icon} className="mb-3 size-14 rounded-2xl shadow-lg" />
            <p className="line-clamp-2 text-xl leading-tight font-semibold">{card.title}</p>
            <p className="truncate text-sm text-foreground/75">{version}</p>
          </>
        ) : (
          <Skeleton className="h-14 w-2/3" />
        )}
      </div>
      {error ? (
        <p role="alert" className="border-t px-5 py-4 text-sm text-danger">
          {error}
        </p>
      ) : (
        <dl className="grid shrink-0 gap-3 border-t @max-5xl:grid-cols-[repeat(auto-fit,minmax(8.5rem,1fr))] px-5 py-4 text-sm" aria-busy={!plan}>
          {!plan && (
            <span role="status" className="sr-only">
              {t("new.checking")}
            </span>
          )}
          {known.map(({ icon, icon: Icon, label, value }) => (
            <div key={label} className="flex h-5 items-center gap-2.5">
              <Icon className="size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
              <dt className={cn("text-muted-foreground", (icon === Hammer || icon === Download) && "@max-5xl:sr-only")}>{label}</dt>
              <dd className="min-w-0 @5xl:ml-auto truncate font-medium tabular-nums">{value ?? <Skeleton className="h-4 w-20" />}</dd>
            </div>
          ))}
        </dl>
      )}
      {plan && plan.blocked.length > 0 && <Blocked plan={plan} />}
      {plan && plan.blocked.length === 0 && (plan.serverPack || plan.leftOut.length > 0) && (
        <div className="grid shrink-0 gap-2 border-t px-5 py-4 text-sm text-muted-foreground">
          {plan.serverPack && <p>{t("new.serverPack")}</p>}
          {plan.leftOut.length > 0 && (
            <details className="group">
              <summary className="cursor-pointer leading-snug outline-none hover:text-foreground focus-visible:underline">{t("new.leftOut", { count: plan.leftOut.length })}</summary>
              <ul className="mt-2 max-h-28 overflow-y-auto font-mono text-xs">
                {plan.leftOut.map((file) => (
                  <li key={file} className="truncate" title={file}>
                    {file}
                  </li>
                ))}
              </ul>
            </details>
          )}
        </div>
      )}
    </aside>
  );
}

/** Why a version cannot be installed, with the mods' pages. */
function Blocked({ plan }: { plan: PackPreview }) {
  const t = useTranslations("packs.new");
  const more = plan.blocked.length - NAMED;
  return (
    <section role="alert" className="grid shrink-0 gap-2 border-t bg-destructive/15 px-5 py-4 text-sm">
      <h2 className="flex items-center gap-2 font-semibold">
        <TriangleAlert className="size-4 shrink-0 text-danger" aria-hidden="true" /> {t("blockedTitle")}
      </h2>
      <p className="text-muted-foreground">{t("blockedText")}</p>
      <ul className="grid gap-1">
        {plan.blocked.slice(0, NAMED).map((mod) => (
          <li key={mod.name} className="min-w-0 truncate">
            {mod.url ? (
              <a href={mod.url} target="_blank" rel="noreferrer" className="inline-flex max-w-full items-center gap-1.5 text-link hover:underline">
                <span className="truncate">{mod.name}</span>
                <ExternalLink className="size-3 shrink-0" aria-hidden="true" />
              </a>
            ) : (
              mod.name
            )}
          </li>
        ))}
        {more > 0 && <li className="text-muted-foreground">{t("moreBlocked", { count: more })}</li>}
      </ul>
    </section>
  );
}
