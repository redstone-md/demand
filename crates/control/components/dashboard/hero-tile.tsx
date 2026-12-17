import type { ReactNode } from "react";
import { ArrowRight, Boxes, Cpu, HardDrive, Plus, type LucideIcon } from "lucide-react";
import { useTranslations } from "use-intl";
import Link from "volt-rs/link";

import { BentoTile } from "@/components/app/bento-tile";
import { Button } from "@/components/ui/button";

/** Setup order: a server needs a machine, and backups need storage before the first stop. */
const steps: { key: "machine" | "storage" | "server"; href: string; icon: LucideIcon }[] = [
  { key: "machine", href: "/machines", icon: Cpu },
  { key: "storage", href: "/storage", icon: HardDrive },
  { key: "server", href: "/servers", icon: Boxes },
];

/** The wide tile of the overview. With no servers yet it walks through the setup steps; `children` is a notice under the lead. */
export function HeroTile({ name, children }: { name: string; children?: ReactNode }) {
  const t = useTranslations("dashboard");
  return (
    <BentoTile tone="hero" className="justify-between gap-6 md:col-span-2">
      <div className="flex flex-col gap-2">
        <span className="text-sm font-semibold text-link">{t("stepsTitle")}</span>
        <h1 className="text-3xl font-semibold tracking-tight">{t("title", { name })}</h1>
        <p className="max-w-xl text-sm text-muted-foreground">{t("lead")}</p>
      </div>
      {children}
      <ol className="flex flex-col gap-2">
        {steps.map(({ key, href, icon: Icon }, index) => (
          <li key={key}>
            <Link
              href={href}
              className="group flex items-center gap-3 rounded-xl border border-primary/30 bg-background/40 px-3.5 py-3 transition-colors hover:bg-background/70"
            >
              <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-primary/25">
                <Icon className="size-4 text-link" aria-hidden="true" />
              </span>
              <span className="flex min-w-0 flex-1 flex-col">
                <span className="text-sm font-semibold">
                  <span className="mr-1.5 text-muted-foreground tabular-nums">{index + 1}.</span>
                  {t(`steps.${key}.title`)}
                </span>
                <span className="text-xs leading-relaxed text-muted-foreground">{t(`steps.${key}.text`)}</span>
              </span>
              <ArrowRight className="size-4 shrink-0 text-muted-foreground transition-transform group-hover:translate-x-0.5" aria-hidden="true" />
            </Link>
          </li>
        ))}
      </ol>
      <div className="flex flex-wrap gap-2">
        <Button asChild>
          <Link href="/servers">
            <Plus /> {t("newServer")}
          </Link>
        </Button>
        <Button asChild variant="outline">
          <Link href="/machines">
            <Cpu /> {t("addMachine")}
          </Link>
        </Button>
      </div>
    </BentoTile>
  );
}
