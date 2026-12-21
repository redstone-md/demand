import { ArrowRight, Boxes, Check, Cpu, HardDrive, type LucideIcon } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { BentoTile } from "@/components/app/bento-tile";
import { cn } from "@/lib/utils";

type StepKey = "machine" | "storage" | "server";

/** Setup order: a server needs a machine, and backups need storage before the first stop. */
const steps: { key: StepKey; href: string; icon: LucideIcon }[] = [
  { key: "machine", href: "/machines/new", icon: Cpu },
  { key: "storage", href: "/storage", icon: HardDrive },
  { key: "server", href: "/servers/new", icon: Boxes },
];

/** The setup steps, shown until the account has its first server; finished ones carry a check mark. */
export function HeroTile({ done }: { done: Record<StepKey, boolean> }) {
  const t = useTranslations("dashboard");
  return (
    <BentoTile tone="hero" title={t("stepsTitle")}>
      <ol className="grid gap-3 @3xl:grid-cols-3">
        {steps.map(({ key, href, icon: Icon }, index) => (
          <li key={key} className="min-w-0">
            <Link
              href={href}
              className={cn(
                "group flex h-full items-start gap-3 rounded-xl border border-primary/30 bg-background/40 p-4 transition-colors hover:bg-background/70 focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none",
                done[key] && "opacity-70",
              )}
            >
              <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-primary/25">
                {done[key] ? <Check className="size-4 text-link" aria-hidden="true" /> : <Icon className="size-4 text-link" aria-hidden="true" />}
              </span>
              <span className="flex min-w-0 flex-1 flex-col gap-1">
                <span className="text-sm font-semibold">
                  <span className="mr-1.5 text-muted-foreground tabular-nums">{index + 1}.</span>
                  {t(`steps.${key}.title`)}
                  {done[key] && <span className="sr-only"> ({t("stepDone")})</span>}
                </span>
                <span className="text-xs leading-relaxed text-muted-foreground">{t(`steps.${key}.text`)}</span>
              </span>
              <ArrowRight
                className="mt-0.5 size-4 shrink-0 text-muted-foreground transition-transform group-hover:translate-x-0.5 motion-reduce:transition-none"
                aria-hidden="true"
              />
            </Link>
          </li>
        ))}
      </ol>
    </BentoTile>
  );
}
